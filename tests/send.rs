//! Sending a message through bound layers, as an application would: a
//! transport vocabulary answered by pimalaya-stream's `NetHost` and a
//! recorded process runner, a registry of the layers its features
//! compile in, and per-account bindings in order of preference.
//!
//! The SMTP layer runs io-smtp's real coroutines against a loopback
//! server; the other backends run a program each, which the host
//! records, so that every test sees which backend acted.

use std::{
    future::Future,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    pin::pin,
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
    binding::{PimBindError, PimFuture},
    error::PimError,
    mail::{
        PimMail,
        add::PimMailAddParams,
        bound::{PimMailBindings, PimMailLayers, pim_mail_bound},
        send::{PimMailSendCopy, pim_mail_send},
        submit::{PimMailSubmitOutput, PimMailSubmitParams},
    },
};
use io_sasl::mechanism::Sasl;
use io_smtp::{
    coroutine::SmtpSessionIo,
    message::smtp_message_send,
    rfc5321::{SmtpEhloDomain, SmtpForwardPath, SmtpMailbox, SmtpReversePath, quit::smtp_quit},
    session::{SmtpSessionOpenOptions, SmtpSessionTransport, smtp_session_open},
};
use pimalaya_stream::{net::NetHost, proxy::Proxy, tls::Tls};

vocab! {
    App, AppYield, AppReply {
        Net(group io_free::net_group),
        Exec(ProcessExec),
    }
}

const MESSAGE: &[u8] = b"Subject: hi\r\n\r\nHello.\r\n";

/// The layers this application compiles in, one entry per backend.
fn registry() -> Vec<PimMailLayers<App>> {
    vec![
        PimMailLayers {
            schemes: &["smtp"],
            submit: Some(smtp_submit::<App>),
            add: None,
        },
        PimMailLayers {
            schemes: &["sendmail"],
            submit: Some(sendmail_submit::<App>),
            add: None,
        },
        PimMailLayers {
            schemes: &["gmail"],
            submit: Some(gmail_submit::<App>),
            add: Some(store_add::<App>),
        },
        PimMailLayers {
            schemes: &["jmap"],
            submit: Some(unsupported_submit::<App>),
            add: Some(store_add::<App>),
        },
        PimMailLayers {
            schemes: &["broken"],
            submit: Some(broken_submit::<App>),
            add: None,
        },
        PimMailLayers {
            schemes: &["store"],
            submit: None,
            add: Some(store_add::<App>),
        },
    ]
}

fn params(copy: Option<&str>) -> PimMailSubmitParams {
    PimMailSubmitParams {
        from: "alice@localhost".into(),
        rcpts: vec!["bob@localhost".into()],
        message: MESSAGE.to_vec(),
        copy: copy.map(String::from),
    }
}

/// Sends `params` through `submit` and `add`, returning the outcome and
/// every program the host ran.
fn send(
    submit: &[&str],
    add: &[&str],
    params: PimMailSubmitParams,
) -> (Result<PimMailSendCopy, PimError>, Vec<ProcessCommand>) {
    let bindings = PimMailBindings::new(&registry(), submit, add).unwrap();
    let mut net = NetHost::new(Tls::default(), Proxy::None);
    let mut runs = Vec::new();

    let sent = run(&mut net, &mut runs, async {
        let inner = pin!(pim_mail_send(Io::<PimMail>::new(), params));
        pim_mail_bound(Io::<App>::new(), &bindings, inner).await
    });

    (sent, runs)
}

/// The application's whole I/O: one match over its transport
/// vocabulary.
fn run<F: Future>(net: &mut NetHost, runs: &mut Vec<ProcessCommand>, coroutine: F) -> F::Output {
    let coroutine = pin!(coroutine);
    let mut pump = Pump::<App, _, _>::new(coroutine, ReadBuffers::new(1024, 64 * 1024));

    while let Some((ask, answer)) = pump.resume() {
        match ask {
            AppYield::Net(ask) => answer_net(net, ask, answer),
            AppYield::Exec(command) => {
                let status = match command.argv.first().map(String::as_str) {
                    Some("broken-send") => Some(1),
                    Some("store") if command.argv.get(1).is_some_and(|c| c == "Missing") => Some(1),
                    _ => Some(0),
                };
                runs.push(command);
                answer.reply(AppReply::Exec(ProcessOutput {
                    status,
                    ..Default::default()
                }));
            }
        }
    }

    pump.output()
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

/// Serves one SMTP session on loopback, accepting everything, and sends
/// back each line the client wrote.
fn smtp_server() -> (u16, Receiver<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let (mut tcp, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(tcp.try_clone().unwrap());
        let mut lines = Vec::new();
        let mut data = false;

        tcp.write_all(b"220 localhost ready\r\n").unwrap();

        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap() == 0 {
                break;
            }
            lines.push(line.clone());

            let reply: &[u8] = match line.as_str() {
                ".\r\n" if data => {
                    data = false;
                    b"250 queued\r\n"
                }
                _ if data => continue,
                l if l.starts_with("EHLO") => b"250-localhost\r\n250 8BITMIME\r\n",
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

        tx.send(lines).unwrap();
    });

    (port, rx)
}

/// The SMTP layer, as io-smtp would provide it behind a `pim` feature.
fn smtp_submit<'a, V: SmtpSessionIo + 'static>(
    io: Io<V>,
    endpoint: &'a str,
    params: &'a PimMailSubmitParams,
) -> PimFuture<'a, Result<PimMailSubmitOutput, PimError>> {
    Box::pin(async move {
        let failed = |err: String| PimError::Failed(err);

        let address = endpoint.strip_prefix("smtp://").unwrap_or(endpoint);
        let (host, port) = address
            .rsplit_once(':')
            .ok_or_else(|| failed(format!("No port in {endpoint}")))?;
        let transport = SmtpSessionTransport::Tcp {
            host: host.into(),
            port: port
                .parse()
                .map_err(|_| failed(format!("Bad port {port}")))?,
        };
        let domain = SmtpEhloDomain::try_from("localhost").unwrap();
        let opts = SmtpSessionOpenOptions::default();

        let (handle, _) = smtp_session_open(io, &transport, &domain, None::<Sasl>, &opts)
            .await
            .map_err(|err| failed(err.to_string()))?;

        let from = SmtpMailbox::try_from(params.from.as_str())
            .map_err(|err| PimError::Refused(format!("{err:?}")))?;
        let from = SmtpReversePath::SmtpMailbox(from);
        let mut to = Vec::new();
        for rcpt in &params.rcpts {
            let rcpt = SmtpMailbox::try_from(rcpt.as_str())
                .map_err(|err| PimError::Refused(format!("{err:?}")))?;
            to.push(SmtpForwardPath(rcpt));
        }

        smtp_message_send(io, handle, &from, &to, &params.message, &Default::default())
            .await
            .map_err(|err| failed(err.to_string()))?;
        smtp_quit(io, handle)
            .await
            .map_err(|err| failed(err.to_string()))?;

        Ok(PimMailSubmitOutput { copied: false })
    })
}

/// The sendmail layer: the configured program, the envelope as
/// arguments, the message on its standard input.
fn sendmail_submit<'a, V: Yields<ProcessExec> + 'static>(
    io: Io<V>,
    endpoint: &'a str,
    params: &'a PimMailSubmitParams,
) -> PimFuture<'a, Result<PimMailSubmitOutput, PimError>> {
    Box::pin(async move {
        let program = endpoint.strip_prefix("sendmail:").unwrap_or_default();
        let mut argv: Vec<String> = program.split_whitespace().map(String::from).collect();
        argv.extend(["-f".into(), params.from.clone(), "--".into()]);
        argv.extend(params.rcpts.iter().cloned());

        let output = io
            .exec(ProcessCommand {
                argv,
                stdin: params.message.clone(),
            })
            .await;

        match output.status {
            Some(0) => Ok(PimMailSubmitOutput { copied: false }),
            _ => Err(PimError::Failed("sendmail exited with an error".into())),
        }
    })
}

/// A backend filing its own copy, as Gmail and Microsoft Graph do.
fn gmail_submit<'a, V: Yields<ProcessExec> + 'static>(
    io: Io<V>,
    _endpoint: &'a str,
    params: &'a PimMailSubmitParams,
) -> PimFuture<'a, Result<PimMailSubmitOutput, PimError>> {
    Box::pin(async move {
        io.exec(ProcessCommand {
            argv: vec!["gmail-send".into()],
            stdin: params.message.clone(),
        })
        .await;

        Ok(PimMailSubmitOutput { copied: true })
    })
}

/// A backend whose session states no submission, as a JMAP server
/// without `urn:ietf:params:jmap:submission`: no I/O, unsupported.
fn unsupported_submit<'a, V: 'static>(
    _io: Io<V>,
    _endpoint: &'a str,
    _params: &'a PimMailSubmitParams,
) -> PimFuture<'a, Result<PimMailSubmitOutput, PimError>> {
    Box::pin(async { Err(PimError::Unsupported) })
}

/// A backend failing after it acted: whether the message left is
/// unknown.
fn broken_submit<'a, V: Yields<ProcessExec> + 'static>(
    io: Io<V>,
    _endpoint: &'a str,
    params: &'a PimMailSubmitParams,
) -> PimFuture<'a, Result<PimMailSubmitOutput, PimError>> {
    Box::pin(async move {
        io.exec(ProcessCommand {
            argv: vec!["broken-send".into()],
            stdin: params.message.clone(),
        })
        .await;

        Err(PimError::Failed("Connection reset after DATA".into()))
    })
}

/// A store adding messages, refusing the collection `Missing`.
fn store_add<'a, V: Yields<ProcessExec> + 'static>(
    io: Io<V>,
    _endpoint: &'a str,
    params: &'a PimMailAddParams,
) -> PimFuture<'a, Result<(), PimError>> {
    Box::pin(async move {
        let mut argv = vec!["store".into(), params.collection.clone()];
        argv.extend(params.flags.iter().cloned());

        let output = io
            .exec(ProcessCommand {
                argv,
                stdin: params.message.clone(),
            })
            .await;

        match output.status {
            Some(0) => Ok(()),
            _ => Err(PimError::Refused(format!(
                "No collection {}",
                params.collection
            ))),
        }
    })
}

fn argv(runs: &[ProcessCommand]) -> Vec<Vec<&str>> {
    runs.iter()
        .map(|run| run.argv.iter().map(String::as_str).collect())
        .collect()
}

#[test]
fn smtp_submits_then_the_copy_is_added() {
    let (port, transcript) = smtp_server();
    let smtp = format!("smtp://127.0.0.1:{port}");

    let (sent, runs) = send(&[&smtp], &["store:"], params(Some("Sent")));

    assert_eq!(sent, Ok(PimMailSendCopy::Filed));
    assert_eq!(argv(&runs), [["store", "Sent", "\\Seen"]]);
    assert_eq!(runs[0].stdin, MESSAGE);

    let lines = transcript.recv().unwrap();
    assert!(
        lines.contains(&"MAIL FROM:<alice@localhost>\r\n".into()),
        "{lines:?}"
    );
    assert!(
        lines.contains(&"RCPT TO:<bob@localhost>\r\n".into()),
        "{lines:?}"
    );
    assert!(lines.contains(&"Hello.\r\n".into()), "{lines:?}");
    assert_eq!(lines.last().unwrap(), "QUIT\r\n");
}

#[test]
fn sendmail_runs_with_the_envelope_and_no_copy() {
    let (sent, runs) = send(&["sendmail:msmtp -t"], &[], params(None));

    assert_eq!(sent, Ok(PimMailSendCopy::NotAsked));
    assert_eq!(
        argv(&runs),
        [[
            "msmtp",
            "-t",
            "-f",
            "alice@localhost",
            "--",
            "bob@localhost"
        ]]
    );
    assert_eq!(runs[0].stdin, MESSAGE);
}

#[test]
fn a_backend_filing_its_copy_skips_the_add() {
    let (sent, runs) = send(&["gmail:"], &["store:"], params(Some("Sent")));

    assert_eq!(sent, Ok(PimMailSendCopy::Filed));
    assert_eq!(argv(&runs), [["gmail-send"]]);
}

#[test]
fn an_unsupported_backend_passes_to_the_next() {
    let (sent, runs) = send(&["jmap:", "sendmail:msmtp"], &[], params(None));

    assert_eq!(sent, Ok(PimMailSendCopy::NotAsked));
    assert_eq!(argv(&runs)[0][0], "msmtp");
    assert_eq!(runs.len(), 1);
}

#[test]
fn a_failure_never_passes_to_the_next() {
    let (sent, runs) = send(&["broken:", "sendmail:msmtp"], &[], params(None));

    assert_eq!(
        sent,
        Err(PimError::Failed("Connection reset after DATA".into()))
    );
    assert_eq!(argv(&runs), [["broken-send"]]);
}

#[test]
fn a_failed_copy_after_a_send_is_unfiled() {
    let (sent, runs) = send(&["sendmail:msmtp"], &["store:"], params(Some("Missing")));

    assert_eq!(
        sent,
        Ok(PimMailSendCopy::Unfiled(PimError::Refused(
            "No collection Missing".into()
        )))
    );
    assert_eq!(runs.len(), 2);
}

#[test]
fn no_serving_backend_is_unsupported() {
    let (sent, runs) = send(&["jmap:"], &[], params(None));

    assert_eq!(sent, Err(PimError::Unsupported));
    assert!(runs.is_empty());
}

#[test]
fn binding_refuses_an_endpoint_no_layer_serves() {
    let registry = registry();

    let smtp_as_store = PimMailBindings::new(&registry, &[], &["smtp://127.0.0.1:25"]);
    assert_eq!(
        smtp_as_store.err(),
        Some(PimBindError::Unserved {
            endpoint: "smtp://127.0.0.1:25".into(),
            capability: "mail.message.add",
        })
    );

    let unknown = PimMailBindings::new(&registry, &["pigeon:coop"], &[]);
    assert_eq!(
        unknown.err(),
        Some(PimBindError::Unserved {
            endpoint: "pigeon:coop".into(),
            capability: "mail.submit",
        })
    );
}
