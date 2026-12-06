//! Sending a message through the backends of an application, its copy
//! filed with the submission or added once sent, and the check of what a
//! send needs before any I/O.

mod common;

use std::{error::Error, fmt};

use io_pim::{
    capability::{MAIL_MESSAGE_ADD, MAIL_SUBMIT, PimCapability},
    error::PimError,
    mail::{
        message_add::{PimMailMessageAddOutput, PimMailMessageAddParams},
        send::{
            PimMailSendCopy, PimMailSendMissing, PimMailSendOutput, PimMailSendParams,
            pim_mail_send, pim_mail_send_check,
        },
        submit::{PimMailSubmitOutput, PimMailSubmitParams},
    },
    pim_backend, pim_impl,
};

use crate::common::{assert_send, run_pure};

#[derive(Debug)]
struct Refusal;

/// A submission as a backend of the tests keeps it, its message owned.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Submitted {
    from: String,
    rcpts: Vec<String>,
    message: Vec<u8>,
    copy: Option<String>,
}

impl From<&PimMailSubmitParams<'_>> for Submitted {
    fn from(params: &PimMailSubmitParams<'_>) -> Self {
        Self {
            from: params.from.clone(),
            rcpts: params.rcpts.clone(),
            message: params.message.to_vec(),
            copy: params.copy.clone(),
        }
    }
}

/// An addition as a backend of the tests keeps it, its message owned.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Added {
    collection: String,
    message: Vec<u8>,
    flags: Vec<String>,
}

impl From<&PimMailMessageAddParams<'_>> for Added {
    fn from(params: &PimMailMessageAddParams<'_>) -> Self {
        Self {
            collection: params.collection.clone(),
            message: params.message.to_vec(),
            flags: params.flags.clone(),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Refused")
    }
}

impl Error for Refusal {}

/// A sender recording its submissions, failing them when told.
#[derive(Default)]
struct Sender {
    submitted: Vec<Submitted>,
    fail: bool,
}

async fn sender_submit(
    sender: &mut Sender,
    params: &PimMailSubmitParams<'_>,
) -> Result<PimMailSubmitOutput, PimError> {
    if sender.fail {
        return Err(PimError::failed(Refusal));
    }

    sender.submitted.push(params.into());
    Ok(PimMailSubmitOutput::default())
}

pim_impl! {
    impl[] for Sender {
        mail_submit => sender_submit,
    }
}

/// A sender filing the copy itself, naming its id.
#[derive(Default)]
struct FilingSender {
    submitted: Vec<Submitted>,
}

async fn filing_submit(
    sender: &mut FilingSender,
    params: &PimMailSubmitParams<'_>,
) -> Result<PimMailSubmitOutput, PimError> {
    sender.submitted.push(params.into());
    Ok(PimMailSubmitOutput {
        copy_id: Some(String::from("sent-1")),
    })
}

pim_impl! {
    impl[] for FilingSender {
        mail_submit => filing_submit,
        mail_submit_copy,
    }
}

/// A store recording its additions, failing them when told.
#[derive(Default)]
struct Store {
    added: Vec<Added>,
    fail: bool,
}

async fn store_add(
    store: &mut Store,
    params: &PimMailMessageAddParams<'_>,
) -> Result<PimMailMessageAddOutput, PimError> {
    if store.fail {
        return Err(PimError::failed(Refusal));
    }

    store.added.push(params.into());
    Ok(PimMailMessageAddOutput {
        id: Some(String::from("42")),
    })
}

pim_impl! {
    impl[] for Store {
        mail_message_add => store_add,
    }
}

/// A backend submitting and adding alike, as JMAP does, filing nothing
/// with its submission.
#[derive(Default)]
struct Both {
    submitted: Vec<Submitted>,
    added: Vec<Added>,
}

async fn both_submit(
    both: &mut Both,
    params: &PimMailSubmitParams<'_>,
) -> Result<PimMailSubmitOutput, PimError> {
    both.submitted.push(params.into());
    Ok(PimMailSubmitOutput::default())
}

async fn both_add(
    both: &mut Both,
    params: &PimMailMessageAddParams<'_>,
) -> Result<PimMailMessageAddOutput, PimError> {
    both.added.push(params.into());
    Ok(PimMailMessageAddOutput {
        id: Some(String::from("7")),
    })
}

pim_impl! {
    impl[] for Both {
        mail_submit => both_submit,
        mail_message_add => both_add,
    }
}

/// A backend submitting and adding, keeping where the bytes of each
/// message it was handed live.
#[derive(Default)]
struct Witness {
    submitted: Vec<usize>,
    added: Vec<usize>,
}

async fn witness_submit(
    witness: &mut Witness,
    params: &PimMailSubmitParams<'_>,
) -> Result<PimMailSubmitOutput, PimError> {
    witness.submitted.push(params.message.as_ptr() as usize);
    Ok(PimMailSubmitOutput::default())
}

async fn witness_add(
    witness: &mut Witness,
    params: &PimMailMessageAddParams<'_>,
) -> Result<PimMailMessageAddOutput, PimError> {
    witness.added.push(params.message.as_ptr() as usize);
    Ok(PimMailMessageAddOutput::default())
}

pim_impl! {
    impl[] for Witness {
        mail_submit => witness_submit,
        mail_message_add => witness_add,
    }
}

pim_backend! {
    /// The backends of the tests, as an application declares its own.
    enum Backend {
        Sender(Sender),
        Filing(FilingSender),
        Store(Store),
        Both(Both),
    }
}

fn params(copy: bool) -> PimMailSendParams<'static> {
    PimMailSendParams {
        from: String::from("alice@localhost"),
        rcpts: vec![String::from("bob@localhost")],
        message: b"Subject: hello\r\n\r\nhello\r\n",
        copy: copy.then(|| PimMailSendCopy {
            collection: String::from("Sent"),
            flags: vec![String::from("\\Seen")],
        }),
    }
}

fn submitted(backend: &Backend) -> &[Submitted] {
    match backend {
        Backend::Sender(sender) => &sender.submitted,
        Backend::Filing(sender) => &sender.submitted,
        Backend::Both(both) => &both.submitted,
        Backend::Store(_) => &[],
    }
}

fn added(backend: &Backend) -> &[Added] {
    match backend {
        Backend::Store(store) => &store.added,
        Backend::Both(both) => &both.added,
        Backend::Sender(_) | Backend::Filing(_) => &[],
    }
}

fn missing(capability: PimCapability) -> Result<(), PimMailSendMissing> {
    Err(PimMailSendMissing { capability })
}

#[test]
fn a_send_without_copy_submits_only() {
    let mut backends = [
        Backend::Sender(Sender::default()),
        Backend::Store(Store::default()),
    ];

    let sent = run_pure(assert_send(pim_mail_send(&mut backends, &params(false))));

    assert!(matches!(sent, Ok(PimMailSendOutput::Sent)));
    assert_eq!(submitted(&backends[0]).len(), 1);
    assert_eq!(submitted(&backends[0])[0].copy, None);
    assert!(added(&backends[1]).is_empty());
}

#[test]
fn a_backend_filing_copies_gets_the_collection_and_no_one_adds() {
    let mut backends = [
        Backend::Store(Store::default()),
        Backend::Filing(FilingSender::default()),
    ];

    let sent = run_pure(pim_mail_send(&mut backends, &params(true)));

    assert!(matches!(sent, Ok(PimMailSendOutput::Filed(Some(ref id))) if id == "sent-1"));
    assert_eq!(submitted(&backends[1])[0].copy.as_deref(), Some("Sent"));
    assert!(added(&backends[0]).is_empty());
}

#[test]
fn a_copy_not_filed_by_the_submission_is_added_once_sent() {
    let mut backends = [
        Backend::Sender(Sender::default()),
        Backend::Store(Store::default()),
    ];

    let sent = run_pure(pim_mail_send(&mut backends, &params(true)));

    assert!(matches!(sent, Ok(PimMailSendOutput::Filed(Some(ref id))) if id == "42"));
    assert_eq!(submitted(&backends[0])[0].copy, None);
    let added = added(&backends[1]);
    assert_eq!(added.len(), 1);
    assert_eq!(added[0].collection, "Sent");
    assert_eq!(added[0].flags, ["\\Seen"]);
    assert_eq!(added[0].message, params(true).message);
}

/// One backend stating both capabilities submits, then adds the copy.
#[test]
fn one_backend_may_submit_and_add_the_copy() {
    let mut backends = [Backend::Both(Both::default())];

    let sent = run_pure(pim_mail_send(&mut backends, &params(true)));

    assert!(matches!(sent, Ok(PimMailSendOutput::Filed(Some(ref id))) if id == "7"));
    assert_eq!(submitted(&backends[0]).len(), 1);
    assert_eq!(added(&backends[0]).len(), 1);
}

/// Of two backends stating the same capability, the first given serves.
#[test]
fn the_order_of_the_backends_decides_between_two_alike() {
    let mut backends = [
        Backend::Both(Both::default()),
        Backend::Sender(Sender::default()),
        Backend::Store(Store::default()),
    ];

    let sent = run_pure(pim_mail_send(&mut backends, &params(true)));

    assert!(matches!(sent, Ok(PimMailSendOutput::Filed(Some(ref id))) if id == "7"));
    assert_eq!(submitted(&backends[0]).len(), 1);
    assert_eq!(added(&backends[0]).len(), 1);
    assert!(submitted(&backends[1]).is_empty());
    assert!(added(&backends[2]).is_empty());
}

/// A backend filing the copy with its submission serves a copy before
/// an earlier one that would need a second request.
#[test]
fn a_filing_backend_serves_a_copy_before_an_earlier_submitter() {
    let mut backends = [
        Backend::Sender(Sender::default()),
        Backend::Filing(FilingSender::default()),
    ];

    let sent = run_pure(pim_mail_send(&mut backends, &params(true)));

    assert!(matches!(sent, Ok(PimMailSendOutput::Filed(Some(ref id))) if id == "sent-1"));
    assert!(submitted(&backends[0]).is_empty());
}

#[test]
fn a_copy_failing_after_the_send_is_reported_never_sent_again() {
    let mut backends = [
        Backend::Sender(Sender::default()),
        Backend::Store(Store {
            fail: true,
            ..Default::default()
        }),
    ];

    let sent = run_pure(pim_mail_send(&mut backends, &params(true)));

    assert!(matches!(
        sent,
        Ok(PimMailSendOutput::Unfiled(PimError::Failed(_)))
    ));
    assert_eq!(submitted(&backends[0]).len(), 1);
}

#[test]
fn a_copy_nobody_serves_is_reported_unfiled() {
    let mut backends = [Backend::Sender(Sender::default())];

    let sent = run_pure(pim_mail_send(&mut backends, &params(true)));

    assert!(matches!(
        sent,
        Ok(PimMailSendOutput::Unfiled(PimError::Unsupported))
    ));
    assert_eq!(submitted(&backends[0]).len(), 1);
}

#[test]
fn a_failed_submission_files_no_copy() {
    let mut backends = [
        Backend::Sender(Sender {
            fail: true,
            ..Default::default()
        }),
        Backend::Store(Store::default()),
    ];

    let sent = run_pure(pim_mail_send(&mut backends, &params(true)));

    assert!(matches!(sent, Err(PimError::Failed(_))));
    assert!(added(&backends[1]).is_empty());
}

#[test]
fn a_send_without_a_submitting_backend_is_unsupported() {
    let mut backends = [Backend::Store(Store::default())];

    let sent = run_pure(pim_mail_send(&mut backends, &params(true)));

    assert!(matches!(sent, Err(PimError::Unsupported)));
    assert!(added(&backends[0]).is_empty());
}

#[test]
fn a_send_needs_a_backend_stating_submission() {
    let backends = [Backend::Store(Store::default())];

    assert_eq!(
        pim_mail_send_check(&backends, &params(false)),
        missing(MAIL_SUBMIT)
    );
    assert_eq!(
        pim_mail_send_check::<Backend>(&[], &params(false)),
        missing(MAIL_SUBMIT)
    );
}

#[test]
fn a_copy_needs_a_filing_submitter_or_an_adding_backend() {
    let sender = || Backend::Sender(Sender::default());

    assert_eq!(
        pim_mail_send_check(&[sender()], &params(true)),
        missing(MAIL_MESSAGE_ADD)
    );
    assert_eq!(pim_mail_send_check(&[sender()], &params(false)), Ok(()));
    assert_eq!(
        pim_mail_send_check(&[sender(), Backend::Store(Store::default())], &params(true)),
        Ok(())
    );
    assert_eq!(
        pim_mail_send_check(&[Backend::Filing(FilingSender::default())], &params(true)),
        Ok(())
    );
    assert_eq!(
        pim_mail_send_check(&[Backend::Both(Both::default())], &params(true)),
        Ok(())
    );
}

/// The submission and the copy are handed the bytes the caller holds: a
/// send makes no copy of the message.
#[test]
fn a_send_hands_each_backend_the_bytes_of_the_caller() {
    let params = params(true);
    let message = params.message.as_ptr() as usize;
    let mut backends = [Witness::default()];

    let sent = run_pure(pim_mail_send(&mut backends, &params));

    assert!(matches!(sent, Ok(PimMailSendOutput::Filed(None))));
    assert_eq!(backends[0].submitted, [message]);
    assert_eq!(backends[0].added, [message]);
}
