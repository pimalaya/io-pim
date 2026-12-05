//! Sending a message end to end, as an application would: an account
//! read from TOML, bindings built from the application's preference,
//! the user's override and the backends the account configures, and a
//! host answering the transport, the layers' configuration and session
//! requests, with pimalaya-stream's `NetHost` against a loopback SMTP
//! server.
//!
//! The backends live in tests/backend, written as their crates would
//! ship them. Everything else in this file is what the application
//! writes.

mod backend;

use std::{
    collections::HashMap,
    future::Future,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    pin::pin,
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
};

use io_free::{
    buffer::*,
    io::Io,
    net::{NetClose, NetConnect, NetRead, NetTlsUpgrade, NetWrite, NetYield},
    process::*,
    pump::*,
    vocab,
    vocab::*,
};
use io_pim::{
    binding::{PimBackend, PimBindError},
    error::PimError,
    mail::{
        PimMail,
        bound::{PimMailBindings, PimMailLayers, pim_mail_bound},
        send::{PimMailSendCopy, pim_mail_send},
        submit::PimMailSubmitParams,
    },
    secret::PimSecret,
};
use io_smtp::session::SmtpSessionTransport;
use pimalaya_stream::{net::NetHost, proxy::Proxy, tls::Tls};
use serde::Deserialize;

use crate::backend::{
    fake::{broken_submit, gmail_submit, jmap_submit, store_add},
    sendmail::{SendmailPimConfig, SendmailPimConfigGet, sendmail_pim_submit},
    smtp::{
        SmtpPimConfig, SmtpPimConfigGet, SmtpPimSession, SmtpPimSessionPut, SmtpPimSessionTake,
        smtp_pim_session_close, smtp_pim_submit,
    },
};

vocab! {
    App, AppYield, AppReply {
        Net(group io_free::net_group),
        Exec(ProcessExec),
        SmtpConfig(SmtpPimConfigGet),
        SmtpTake(SmtpPimSessionTake),
        SmtpPut(SmtpPimSessionPut),
        SendmailConfig(SendmailPimConfigGet),
    }
}

/// The layers the application compiles in, one entry per backend kind.
fn registry() -> Vec<PimMailLayers<App>> {
    vec![
        PimMailLayers {
            kind: "smtp",
            submit: Some(smtp_pim_submit::<App>),
            add: None,
        },
        PimMailLayers {
            kind: "sendmail",
            submit: Some(sendmail_pim_submit::<App>),
            add: None,
        },
        PimMailLayers {
            kind: "gmail",
            submit: Some(gmail_submit::<App>),
            add: Some(store_add::<App>),
        },
        PimMailLayers {
            kind: "jmap",
            submit: Some(jmap_submit::<App>),
            add: Some(store_add::<App>),
        },
        PimMailLayers {
            kind: "broken",
            submit: Some(broken_submit::<App>),
            add: None,
        },
        PimMailLayers {
            kind: "store",
            submit: None,
            add: Some(store_add::<App>),
        },
    ]
}

/// The application's preference for `mail.submit`, when the user states
/// none.
const SUBMIT: &[&str] = &["gmail", "jmap", "smtp", "sendmail", "broken"];

/// The application's preference for `mail.message.add`.
const ADD: &[&str] = &["gmail", "jmap", "store"];

/// An account table, shaped as Himalaya's: one optional block per
/// backend.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct AccountConfig {
    #[serde(default)]
    message: MessageConfig,
    smtp: Option<SmtpConfig>,
    sendmail: Option<SendmailConfig>,
    gmail: Option<FakeConfig>,
    jmap: Option<FakeConfig>,
    broken: Option<FakeConfig>,
    store: Option<FakeConfig>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct MessageConfig {
    #[serde(default)]
    send: MessageSendConfig,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct MessageSendConfig {
    save_copy: Option<String>,
    backends: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct SmtpConfig {
    host: String,
    port: u16,
    #[serde(default)]
    tls: bool,
    login: Option<String>,
    password: Option<SecretConfig>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum SecretConfig {
    Raw(String),
    Command(Vec<String>),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct SendmailConfig {
    command: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FakeConfig {}

impl From<&SmtpConfig> for SmtpPimConfig {
    fn from(config: &SmtpConfig) -> Self {
        Self {
            transport: match config.tls {
                true => SmtpSessionTransport::Tls {
                    host: config.host.clone(),
                    port: config.port,
                },
                false => SmtpSessionTransport::Tcp {
                    host: config.host.clone(),
                    port: config.port,
                },
            },
            domain: String::from("localhost"),
            login: config.login.clone(),
            password: config.password.as_ref().map(Into::into),
        }
    }
}

impl From<&SecretConfig> for PimSecret {
    fn from(config: &SecretConfig) -> Self {
        match config {
            SecretConfig::Raw(secret) => Self::Raw(secret.clone()),
            SecretConfig::Command(argv) => Self::Command(argv.clone()),
        }
    }
}

impl From<&SendmailConfig> for SendmailPimConfig {
    fn from(config: &SendmailConfig) -> Self {
        Self {
            command: config.command.clone(),
        }
    }
}

impl AccountConfig {
    /// The backend kinds this account configures.
    fn backends(&self) -> Vec<&'static str> {
        [
            ("smtp", self.smtp.is_some()),
            ("sendmail", self.sendmail.is_some()),
            ("gmail", self.gmail.is_some()),
            ("jmap", self.jmap.is_some()),
            ("broken", self.broken.is_some()),
            ("store", self.store.is_some()),
        ]
        .into_iter()
        .filter_map(|(kind, configured)| configured.then_some(kind))
        .collect()
    }

    /// Binds the account's mail requests: the user's list for sending
    /// if any, else the application's preference, kept to the backends
    /// the account configures.
    fn bindings(&self) -> Result<PimMailBindings<App>, PimBindError> {
        let configured = self.backends();
        let backend = |kind| PimBackend { id: kind, kind };
        let preferred = |preference: &[&'static str]| {
            preference
                .iter()
                .filter(|kind| configured.contains(kind))
                .map(|kind| backend(*kind))
                .collect::<Vec<_>>()
        };

        let submit = match &self.message.send.backends {
            Some(kinds) => kinds.iter().map(|kind| backend(kind.as_str())).collect(),
            None => preferred(SUBMIT),
        };

        PimMailBindings::new(&registry(), &submit, &preferred(ADD))
    }
}

/// The application's host: its account, its sockets, the read buffers
/// they fill, and the sessions it keeps between sends.
struct Host {
    account: AccountConfig,
    net: NetHost,
    buffers: ReadBuffers,
    smtp: HashMap<String, SmtpPimSession>,
    runs: Vec<ProcessCommand>,
    live: bool,
}

impl Host {
    fn new(toml: &str) -> Self {
        Self::from_account(toml::from_str(toml).unwrap())
    }

    fn from_account(account: AccountConfig) -> Self {
        Self {
            account,
            net: NetHost::new(Tls::default(), Proxy::None),
            buffers: ReadBuffers::new(1024, 64 * 1024),
            smtp: HashMap::new(),
            runs: Vec::new(),
            live: false,
        }
    }

    /// Sends a message the way a `message send` command would.
    fn send(&mut self, rcpt: &str) -> Result<PimMailSendCopy, PimError> {
        let params = PimMailSubmitParams {
            from: "alice@localhost".into(),
            rcpts: vec![rcpt.into()],
            message: MESSAGE.to_vec(),
            copy: self.account.message.send.save_copy.clone(),
        };

        self.submit(params)
    }

    fn submit(&mut self, params: PimMailSubmitParams) -> Result<PimMailSendCopy, PimError> {
        let bindings = self.account.bindings().unwrap();

        self.run(async {
            let inner = pin!(pim_mail_send(Io::<PimMail>::new(), params));
            pim_mail_bound(Io::<App>::new(), &bindings, inner).await
        })
    }

    /// Ends every session the host keeps.
    fn close(&mut self) {
        let sessions: Vec<_> = self.smtp.drain().map(|(_, session)| session).collect();

        self.run(async {
            for session in sessions {
                smtp_pim_session_close(Io::<App>::new(), session).await;
            }
        })
    }

    /// The application's whole I/O: one match over its transport
    /// vocabulary.
    fn run<F: Future>(&mut self, coroutine: F) -> F::Output {
        let coroutine = pin!(coroutine);
        let mut pump = Pump::<App, _, _>::new(coroutine, &mut self.buffers);

        while let Some((ask, answer)) = pump.resume() {
            match ask {
                AppYield::Net(ask) => answer_net(&mut self.net, ask, answer),
                AppYield::Exec(command) => {
                    let output = match self.live {
                        true => exec_live(&command),
                        false => exec(&command),
                    };
                    answer.reply(AppReply::Exec(output));
                    self.runs.push(command);
                }
                AppYield::SmtpConfig(_) => {
                    let config = self.account.smtp.as_ref().map(Into::into);
                    answer.reply(AppReply::SmtpConfig(config));
                }
                AppYield::SmtpTake(id) => {
                    answer.reply(AppReply::SmtpTake(self.smtp.remove(&id)));
                }
                AppYield::SmtpPut((id, session)) => {
                    self.smtp.insert(id, session);
                    answer.reply(AppReply::SmtpPut(()));
                }
                AppYield::SendmailConfig(_) => {
                    let config = self.account.sendmail.as_ref().map(Into::into);
                    answer.reply(AppReply::SendmailConfig(config));
                }
            }
        }

        pump.output()
    }

    fn argv(&self) -> Vec<Vec<&str>> {
        self.runs
            .iter()
            .map(|run| run.argv.iter().map(String::as_str).collect())
            .collect()
    }

    fn count_runs(&self, program: &str) -> usize {
        self.runs
            .iter()
            .filter(|run| run.argv[0] == program)
            .count()
    }
}

/// Answers one network request with the `NetHost` method matching it.
fn answer_net<B: HostBuffers>(net: &mut NetHost, ask: NetYield, mut answer: Answer<'_, App, B>) {
    match ask {
        NetYield::Connect(endpoint) => match net.connect(endpoint) {
            Ok(handle) => answer.reply(<App as Yields<NetConnect>>::reply(Ok(handle))),
            Err(err) => answer.fail::<NetConnect>(err),
        },
        NetYield::TlsUpgrade((handle, host, alpn)) => match net.tls_upgrade(handle, &host, alpn) {
            Ok(()) => answer.reply(<App as Yields<NetTlsUpgrade>>::reply(Ok(()))),
            Err(err) => answer.fail::<NetTlsUpgrade>(err),
        },
        NetYield::Read((handle, timeout)) => {
            let read = match answer.spare(handle) {
                Ok(spare) => net.read(handle, spare, timeout),
                Err(err) => Err(err.into()),
            };

            match read {
                Ok(n) => answer.filled(handle, n),
                Err(err) => answer.fail::<NetRead>(err),
            }
        }
        NetYield::Write((handle, bytes)) => {
            let written = net.write(handle, &bytes);
            answer.reply(<App as Yields<NetWrite>>::reply(written));
        }
        NetYield::Close(handle) => {
            let closed = net.close(handle);
            answer.buffers().remove(handle);
            answer.reply(<App as Yields<NetClose>>::reply(closed));
        }
    }
}

/// The programs the tests run, recorded rather than spawned.
fn exec(command: &ProcessCommand) -> ProcessOutput {
    let argv: Vec<&str> = command.argv.iter().map(String::as_str).collect();

    let (status, stdout): (i32, &[u8]) = match argv.as_slice() {
        ["pass", "show", "smtp"] => (0, b"s3cret\nlogin: alice\n"),
        ["pass", ..] => (1, b""),
        ["broken-send", ..] => (1, b""),
        ["store", "Missing", ..] => (1, b""),
        _ => (0, b""),
    };

    ProcessOutput {
        status: Some(status),
        stdout: stdout.to_vec(),
        stderr: Vec::new(),
    }
}

/// Runs a program for real, feeding it its standard input.
fn exec_live(command: &ProcessCommand) -> ProcessOutput {
    let spawned = Command::new(&command.argv[0])
        .args(&command.argv[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();

    let mut child = match spawned {
        Ok(child) => child,
        Err(err) => {
            return ProcessOutput {
                status: None,
                stdout: Vec::new(),
                stderr: err.to_string().into_bytes(),
            };
        }
    };

    child
        .stdin
        .take()
        .unwrap()
        .write_all(&command.stdin)
        .unwrap();
    let output = child.wait_with_output().unwrap();

    ProcessOutput {
        status: output.status.code(),
        stdout: output.stdout,
        stderr: output.stderr,
    }
}

const MESSAGE: &[u8] = b"Subject: hi\r\n\r\nHello.\r\n";

/// The PLAIN response for alice and s3cret.
const PLAIN: &str = "AGFsaWNlAHMzY3JldA==";

/// Serves SMTP on loopback, accepting everything, and sends back the
/// lines of each connection when it ends. With `drop_after_data`, a
/// connection ends right after its first message, as an idle server
/// would end it before the next.
fn smtp_server(drop_after_data: bool) -> (u16, Receiver<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        for tcp in listener.incoming() {
            let mut tcp = tcp.unwrap();
            let mut reader = BufReader::new(tcp.try_clone().unwrap());
            let mut lines = Vec::new();
            let mut data = false;
            let mut auth = false;

            tcp.write_all(b"220 localhost ready\r\n").unwrap();

            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                lines.push(line.clone());

                let reply: &[u8] = match line.as_str() {
                    ".\r\n" if data => {
                        data = false;
                        tcp.write_all(b"250 queued\r\n").unwrap();
                        if drop_after_data {
                            break;
                        }
                        continue;
                    }
                    _ if data => continue,
                    _ if auth => {
                        auth = false;
                        b"235 ok\r\n"
                    }
                    "AUTH PLAIN\r\n" => {
                        auth = true;
                        b"334 \r\n"
                    }
                    l if l.starts_with("AUTH PLAIN ") => b"235 ok\r\n",
                    l if l.starts_with("EHLO") => b"250-localhost\r\n250 AUTH PLAIN\r\n",
                    l if l.starts_with("DATA") => {
                        data = true;
                        b"354 go\r\n"
                    }
                    l if l.starts_with("QUIT") => {
                        tcp.write_all(b"221 bye\r\n").unwrap();
                        break;
                    }
                    _ => b"250 ok\r\n",
                };
                tcp.write_all(reply).unwrap();
            }

            if tx.send(lines).is_err() {
                break;
            }
        }
    });

    (port, rx)
}

/// An account sending through SMTP, its password from a command, its
/// copies filed in a store.
fn smtp_account(port: u16) -> String {
    format!(
        "message.send.save-copy = \"Sent\"\n\
         smtp.host = \"127.0.0.1\"\n\
         smtp.port = {port}\n\
         smtp.login = \"alice\"\n\
         smtp.password.command = [\"pass\", \"show\", \"smtp\"]\n\
         store = {{}}\n"
    )
}

fn count(lines: &[String], prefix: &str) -> usize {
    lines.iter().filter(|line| line.starts_with(prefix)).count()
}

#[test]
fn smtp_authenticates_with_a_password_from_a_command_then_the_copy_is_added() {
    let (port, server) = smtp_server(false);
    let mut host = Host::new(&smtp_account(port));

    assert_eq!(format!("{:?}", host.send("bob@localhost")), "Ok(Filed)");
    host.close();

    assert_eq!(
        host.argv(),
        [
            vec!["pass", "show", "smtp"],
            vec!["store", "Sent", "\\Seen"]
        ]
    );
    assert_eq!(host.runs[1].stdin, MESSAGE);

    let lines = server.recv().unwrap();
    assert!(lines.iter().any(|line| line.contains(PLAIN)), "{lines:?}");
    assert!(lines.contains(&"MAIL FROM:<alice@localhost>\r\n".into()));
    assert!(lines.contains(&"RCPT TO:<bob@localhost>\r\n".into()));
    assert!(lines.contains(&"Hello.\r\n".into()), "{lines:?}");
    assert_eq!(lines.last().unwrap(), "QUIT\r\n");
}

#[test]
fn two_sends_share_the_session_the_host_keeps() {
    let (port, server) = smtp_server(false);
    let mut host = Host::new(&smtp_account(port));

    assert_eq!(format!("{:?}", host.send("bob@localhost")), "Ok(Filed)");
    assert_eq!(host.smtp.len(), 1);
    assert_eq!(format!("{:?}", host.send("carol@localhost")), "Ok(Filed)");
    host.close();

    let lines = server.recv().unwrap();
    assert_eq!(count(&lines, "EHLO"), 1, "{lines:?}");
    assert_eq!(count(&lines, "AUTH"), 1, "{lines:?}");
    assert_eq!(count(&lines, "RSET"), 1, "{lines:?}");
    assert_eq!(count(&lines, "MAIL FROM"), 2, "{lines:?}");
    assert!(lines.contains(&"RCPT TO:<carol@localhost>\r\n".into()));
    assert_eq!(lines.last().unwrap(), "QUIT\r\n");
    assert_eq!(host.count_runs("pass"), 1);
}

#[test]
fn a_session_the_server_dropped_is_reopened() {
    let (port, server) = smtp_server(true);
    let mut host = Host::new(&smtp_account(port));

    assert_eq!(format!("{:?}", host.send("bob@localhost")), "Ok(Filed)");
    assert_eq!(format!("{:?}", host.send("carol@localhost")), "Ok(Filed)");

    let first = server.recv().unwrap();
    let second = server.recv().unwrap();
    assert!(first.contains(&"RCPT TO:<bob@localhost>\r\n".into()));
    assert!(second.contains(&"RCPT TO:<carol@localhost>\r\n".into()));
    assert!(second.iter().any(|line| line.contains(PLAIN)), "{second:?}");
    assert_eq!(host.count_runs("pass"), 2);
}

#[test]
fn a_failing_secret_command_fails_before_connecting() {
    let toml = "smtp.host = \"127.0.0.1\"\n\
                smtp.port = 1\n\
                smtp.login = \"alice\"\n\
                smtp.password.command = [\"pass\", \"show\", \"missing\"]\n";
    let mut host = Host::new(toml);

    assert_eq!(
        format!("{:?}", host.send("bob@localhost")),
        "Err(Refused(Command { program: \"pass\", reason: \"exit status 1\" }))"
    );
    assert_eq!(host.argv(), [["pass", "show", "missing"]]);
}

#[test]
fn the_first_configured_backend_of_the_preference_is_taken() {
    let (port, server) = smtp_server(false);
    let toml = format!("{}sendmail.command = [\"msmtp\"]\n", smtp_account(port));
    let mut host = Host::new(&toml);

    assert_eq!(format!("{:?}", host.send("bob@localhost")), "Ok(Filed)");
    host.close();

    assert!(server.recv().unwrap().contains(&"QUIT\r\n".into()));
    assert_eq!(host.count_runs("msmtp"), 0);
}

#[test]
fn the_user_list_overrides_the_preference() {
    let toml = format!(
        "message.send.backends = [\"sendmail\", \"smtp\"]\n\
         sendmail.command = [\"msmtp\", \"-t\"]\n{}",
        smtp_account(1)
    );
    let mut host = Host::new(&toml);

    assert_eq!(format!("{:?}", host.send("bob@localhost")), "Ok(Filed)");
    assert_eq!(
        host.argv()[0],
        [
            "msmtp",
            "-t",
            "-f",
            "alice@localhost",
            "--",
            "bob@localhost"
        ]
    );
    assert!(host.smtp.is_empty());
}

#[test]
fn an_unconfigured_backend_is_left_out() {
    let host = Host::new("sendmail.command = [\"msmtp\"]\nstore = {}\n");
    let bindings = host.account.bindings().unwrap();

    let submit: Vec<_> = bindings.submit.iter().map(|b| b.backend.as_str()).collect();
    let add: Vec<_> = bindings.add.iter().map(|b| b.backend.as_str()).collect();
    assert_eq!(submit, ["sendmail"]);
    assert_eq!(add, ["store"]);
}

#[test]
fn a_backend_filing_its_copy_skips_the_add() {
    let mut host = Host::new("message.send.save-copy = \"Sent\"\ngmail = {}\nstore = {}\n");

    assert_eq!(format!("{:?}", host.send("bob@localhost")), "Ok(Filed)");
    assert_eq!(host.argv(), [["gmail-send"]]);
}

#[test]
fn an_unsupported_backend_passes_to_the_next() {
    let mut host = Host::new("jmap = {}\nsendmail.command = [\"msmtp\"]\n");

    assert_eq!(format!("{:?}", host.send("bob@localhost")), "Ok(NotAsked)");
    assert_eq!(host.argv().len(), 1);
    assert_eq!(host.argv()[0][0], "msmtp");
}

#[test]
fn a_failure_never_passes_to_the_next() {
    let toml = "message.send.backends = [\"broken\", \"sendmail\"]\n\
                broken = {}\n\
                sendmail.command = [\"msmtp\"]\n";
    let mut host = Host::new(toml);

    assert_eq!(
        format!("{:?}", host.send("bob@localhost")),
        "Err(Failed(TestError(\"Connection reset after DATA\")))"
    );
    assert_eq!(host.argv(), [["broken-send"]]);
}

#[test]
fn a_failed_copy_after_a_send_is_unfiled() {
    let toml = "message.send.save-copy = \"Missing\"\n\
                sendmail.command = [\"msmtp\"]\n\
                store = {}\n";
    let mut host = Host::new(toml);

    assert_eq!(
        format!("{:?}", host.send("bob@localhost")),
        "Ok(Unfiled(Refused(TestError(\"No collection Missing\"))))"
    );
    assert_eq!(host.runs.len(), 2);
}

#[test]
fn no_serving_backend_is_unsupported() {
    let mut host = Host::new("jmap = {}\n");

    assert_eq!(
        format!("{:?}", host.send("bob@localhost")),
        "Err(Unsupported)"
    );
    assert!(host.runs.is_empty());
}

#[test]
fn binding_refuses_a_backend_no_layer_serves() {
    let host = Host::new("message.send.backends = [\"store\"]\nstore = {}\n");

    assert_eq!(
        host.account.bindings().err(),
        Some(PimBindError::Unserved {
            backend: "store".into(),
            kind: "store".into(),
            capability: "mail.submit",
        })
    );
}

#[test]
fn the_bound_send_is_send() {
    fn assert_send<T: Send>(_: &T) {}

    let host = Host::new(&smtp_account(1));
    let bindings = host.account.bindings().unwrap();
    let params = PimMailSubmitParams::default();

    let send = async {
        let inner = pin!(pim_mail_send(Io::<PimMail>::new(), params));
        pim_mail_bound(Io::<App>::new(), &bindings, inner).await
    };

    assert_send(&send);
}

/// Sends two messages to the account itself through a real SMTP server
/// over implicit TLS, on one session, the password from a real command.
///
/// Reads `IO_PIM_LIVE_SMTP_HOST`, `IO_PIM_LIVE_SMTP_LOGIN`, and
/// `IO_PIM_LIVE_SMTP_PASSWORD_COMMAND` (split on whitespace).
#[test]
#[ignore = "talks to a real SMTP server"]
fn live_smtp_sends_twice_on_one_session() {
    let var = |name: &str| std::env::var(name).unwrap();
    let login = var("IO_PIM_LIVE_SMTP_LOGIN");
    let command = var("IO_PIM_LIVE_SMTP_PASSWORD_COMMAND");

    let mut host = Host::from_account(AccountConfig {
        message: MessageConfig::default(),
        smtp: Some(SmtpConfig {
            host: var("IO_PIM_LIVE_SMTP_HOST"),
            port: 465,
            tls: true,
            login: Some(login.clone()),
            password: Some(SecretConfig::Command(
                command.split_whitespace().map(String::from).collect(),
            )),
        }),
        sendmail: None,
        gmail: None,
        jmap: None,
        broken: None,
        store: None,
    });
    host.live = true;

    for n in 1..=2 {
        let message = format!(
            "From: {login}\r\n\
             To: {login}\r\n\
             Subject: io-pim end-to-end {n}/2\r\n\
             Date: Fri, 04 Dec 2026 12:00:00 +0000\r\n\
             \r\n\
             Sent by io-pim tests/send.rs through bound layers.\r\n"
        );
        let params = PimMailSubmitParams {
            from: login.clone(),
            rcpts: vec![login.clone()],
            message: message.into_bytes(),
            copy: None,
        };

        assert_eq!(format!("{:?}", host.submit(params)), "Ok(NotAsked)");
        assert_eq!(host.smtp.len(), 1);
    }

    host.close();
    assert_eq!(host.runs.len(), 1);
}
