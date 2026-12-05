//! Sending a message through a sender, its copy filed by the sender or
//! by a store, and the check of what a send needs before any I/O.

mod common;

use std::{error::Error, fmt};

use io_pim::{
    capability::{MAIL_MESSAGE_ADD, MAIL_SUBMIT},
    error::PimError,
    mail::{
        message_add::{PimMailMessageAddOutput, PimMailMessageAddParams},
        send::{
            PimMailSendCopy, PimMailSendMissing, PimMailSendOutput, PimMailSendParams,
            PimMailSendRole, pim_mail_send, pim_mail_send_check,
        },
        submit::{PimMailSubmitOutput, PimMailSubmitParams},
    },
    pim_impl,
};

use crate::common::{assert_send, run_pure};

#[derive(Debug)]
struct Refusal;

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Refused")
    }
}

impl Error for Refusal {}

/// A sender recording its submissions, failing them when told.
#[derive(Default)]
struct Sender {
    submitted: Vec<PimMailSubmitParams>,
    fail: bool,
}

async fn sender_submit(
    sender: &mut Sender,
    params: &PimMailSubmitParams,
) -> Result<PimMailSubmitOutput, PimError> {
    if sender.fail {
        return Err(PimError::failed(Refusal));
    }

    sender.submitted.push(params.clone());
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
    submitted: Vec<PimMailSubmitParams>,
}

async fn filing_submit(
    sender: &mut FilingSender,
    params: &PimMailSubmitParams,
) -> Result<PimMailSubmitOutput, PimError> {
    sender.submitted.push(params.clone());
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
    added: Vec<PimMailMessageAddParams>,
    fail: bool,
}

async fn store_add(
    store: &mut Store,
    params: &PimMailMessageAddParams,
) -> Result<PimMailMessageAddOutput, PimError> {
    if store.fail {
        return Err(PimError::failed(Refusal));
    }

    store.added.push(params.clone());
    Ok(PimMailMessageAddOutput {
        id: Some(String::from("42")),
    })
}

pim_impl! {
    impl[] for Store {
        mail_message_add => store_add,
    }
}

fn params(copy: bool) -> PimMailSendParams {
    PimMailSendParams {
        from: String::from("alice@localhost"),
        rcpts: vec![String::from("bob@localhost")],
        message: b"Subject: hello\r\n\r\nhello\r\n".to_vec(),
        copy: copy.then(|| PimMailSendCopy {
            collection: String::from("Sent"),
            flags: vec![String::from("\\Seen")],
        }),
    }
}

#[test]
fn a_send_without_copy_submits_only() {
    let mut sender = Sender::default();
    let mut store = Store::default();

    let sent = run_pure(assert_send(pim_mail_send(
        &mut sender,
        &mut store,
        &params(false),
    )));

    assert!(matches!(sent, Ok(PimMailSendOutput::Sent)));
    assert_eq!(sender.submitted.len(), 1);
    assert_eq!(sender.submitted[0].copy, None);
    assert!(store.added.is_empty());
}

#[test]
fn a_sender_filing_copies_gets_the_collection_and_the_store_nothing() {
    let mut sender = FilingSender::default();
    let mut store = Store::default();

    let sent = run_pure(pim_mail_send(&mut sender, &mut store, &params(true)));

    assert!(matches!(sent, Ok(PimMailSendOutput::Filed(Some(ref id))) if id == "sent-1"));
    assert_eq!(sender.submitted[0].copy.as_deref(), Some("Sent"));
    assert!(store.added.is_empty());
}

#[test]
fn a_sender_filing_nothing_leaves_the_copy_to_the_store() {
    let mut sender = Sender::default();
    let mut store = Store::default();

    let sent = run_pure(pim_mail_send(&mut sender, &mut store, &params(true)));

    assert!(matches!(sent, Ok(PimMailSendOutput::Filed(Some(ref id))) if id == "42"));
    assert_eq!(sender.submitted[0].copy, None);
    assert_eq!(store.added.len(), 1);
    assert_eq!(store.added[0].collection, "Sent");
    assert_eq!(store.added[0].flags, ["\\Seen"]);
    assert_eq!(store.added[0].message, params(true).message);
}

#[test]
fn a_copy_failing_after_the_send_is_reported_never_sent_again() {
    let mut sender = Sender::default();
    let mut store = Store {
        fail: true,
        ..Default::default()
    };

    let sent = run_pure(pim_mail_send(&mut sender, &mut store, &params(true)));

    assert!(matches!(
        sent,
        Ok(PimMailSendOutput::Unfiled(PimError::Failed(_)))
    ));
    assert_eq!(sender.submitted.len(), 1);
}

#[test]
fn a_copy_nobody_serves_is_reported_unfiled() {
    let mut sender = Sender::default();

    let sent = run_pure(pim_mail_send(&mut sender, &mut (), &params(true)));

    assert!(matches!(
        sent,
        Ok(PimMailSendOutput::Unfiled(PimError::Unsupported))
    ));
}

#[test]
fn a_failed_submission_files_no_copy() {
    let mut sender = Sender {
        fail: true,
        ..Default::default()
    };
    let mut store = Store::default();

    let sent = run_pure(pim_mail_send(&mut sender, &mut store, &params(true)));

    assert!(matches!(sent, Err(PimError::Failed(_))));
    assert!(store.added.is_empty());
}

#[test]
fn a_send_needs_a_sender_stating_submission() {
    let missing = pim_mail_send_check(&Store::default(), &Store::default(), &params(false));

    let expected = PimMailSendMissing {
        role: PimMailSendRole::Sender,
        capability: MAIL_SUBMIT,
    };
    assert_eq!(missing, Err(expected));
}

#[test]
fn a_copy_needs_a_filing_sender_or_an_adding_store() {
    let sender = Sender::default();

    let missing = pim_mail_send_check(&sender, &(), &params(true));
    let expected = PimMailSendMissing {
        role: PimMailSendRole::Store,
        capability: MAIL_MESSAGE_ADD,
    };
    assert_eq!(missing, Err(expected));

    assert_eq!(pim_mail_send_check(&sender, &(), &params(false)), Ok(()));
    assert_eq!(
        pim_mail_send_check(&sender, &Store::default(), &params(true)),
        Ok(())
    );
    assert_eq!(
        pim_mail_send_check(&FilingSender::default(), &(), &params(true)),
        Ok(())
    );
}
