//! What a backend states and serves through `pim_impl!`, and what an
//! application's enum of backends does through `pim_backend!`.

mod common;

use io_pim::{
    capability::{MAIL_MESSAGE_ADD, MAIL_SUBMIT, MAIL_SUBMIT_COPY},
    error::PimError,
    mail::{
        message_add::{PimMailMessageAddOutput, PimMailMessageAddParams},
        submit::{PimMailSubmitOutput, PimMailSubmitParams},
    },
    pim::Pim,
    pim_backend, pim_impl,
};

use crate::common::{assert_send, run_pure};

/// A backend submitting only, recording what it submitted.
#[derive(Default)]
struct Submitter {
    submitted: Vec<Vec<u8>>,
}

async fn submitter_submit(
    backend: &mut Submitter,
    params: &PimMailSubmitParams<'_>,
) -> Result<PimMailSubmitOutput, PimError> {
    backend.submitted.push(params.message.to_vec());
    Ok(PimMailSubmitOutput::default())
}

pim_impl! {
    impl[] for Submitter {
        mail_submit => submitter_submit,
    }
}

/// A backend generic over a type, submitting and filing its copy, and
/// adding messages.
struct Store<T> {
    added: Vec<T>,
}

async fn store_submit<T: Send>(
    _backend: &mut Store<T>,
    params: &PimMailSubmitParams<'_>,
) -> Result<PimMailSubmitOutput, PimError> {
    Ok(PimMailSubmitOutput {
        copy_id: params.copy.clone(),
    })
}

async fn store_add<T: From<Vec<u8>> + Send>(
    backend: &mut Store<T>,
    params: &PimMailMessageAddParams<'_>,
) -> Result<PimMailMessageAddOutput, PimError> {
    backend.added.push(T::from(params.message.to_vec()));
    Ok(PimMailMessageAddOutput {
        id: Some(String::from("1")),
    })
}

pim_impl! {
    impl[T] for Store<T> where [T: From<Vec<u8>> + Send] {
        mail_submit => store_submit,
        mail_submit_copy,
        mail_message_add => store_add,
    }
}

/// A backend written by hand, serving nothing.
struct Nothing;

impl Pim for Nothing {}

pim_backend! {
    /// The backends of a test application.
    enum Backend {
        Submitter(Submitter),
        Store(Store<Vec<u8>>),
        #[cfg(any())]
        Missing(Nothing),
    }
}

pim_backend! {
    /// An application whose every backend is compiled out.
    enum Empty {
        #[cfg(any())]
        Submitter(Submitter),
    }
}

/// A trait of the application's own, holding a method named after a
/// capability.
trait AppOwn {
    fn mail_message_add(&self) -> bool {
        true
    }
}

impl AppOwn for Backend {}

#[test]
fn a_backend_states_the_capabilities_it_maps() {
    assert_eq!(Submitter::default().capabilities(), [MAIL_SUBMIT]);

    let store = Store::<Vec<u8>> { added: Vec::new() };
    let expected = [MAIL_SUBMIT, MAIL_SUBMIT_COPY, MAIL_MESSAGE_ADD];
    assert_eq!(store.capabilities(), expected);

    assert!(Nothing.capabilities().is_empty());
    assert!(().capabilities().is_empty());
}

#[test]
fn a_capability_not_mapped_is_unsupported_without_io() {
    let mut submitter = Submitter::default();
    let add = PimMailMessageAddParams::default();

    let added = run_pure(submitter.mail_message_add(&add));
    assert!(matches!(added, Err(PimError::Unsupported)));

    let submitted = run_pure(Nothing.mail_submit(&PimMailSubmitParams::default()));
    assert!(matches!(submitted, Err(PimError::Unsupported)));
}

#[test]
fn an_enum_of_backends_goes_to_the_variant() {
    let mut backend = Backend::Store(Store { added: Vec::new() });
    assert_eq!(backend.capabilities().len(), 3);
    assert!(AppOwn::mail_message_add(&backend));

    let add = PimMailMessageAddParams {
        message: b"hello",
        ..Default::default()
    };
    let added = run_pure(assert_send(Pim::mail_message_add(&mut backend, &add))).unwrap();
    assert_eq!(added.id.as_deref(), Some("1"));

    let Backend::Store(store) = &backend else {
        unreachable!();
    };
    assert_eq!(store.added, [b"hello".to_vec()]);

    let mut backend = Backend::Submitter(Submitter::default());
    assert_eq!(backend.capabilities(), [MAIL_SUBMIT]);
    assert!(matches!(
        run_pure(Pim::mail_message_add(&mut backend, &add)),
        Err(PimError::Unsupported)
    ));

    run_pure(assert_send(
        backend.mail_submit(&PimMailSubmitParams::default()),
    ))
    .unwrap();
    run_pure(backend.close());

    let Backend::Submitter(submitter) = &backend else {
        unreachable!();
    };
    assert_eq!(submitter.submitted.len(), 1);
}

#[test]
fn an_enum_with_every_backend_compiled_out_builds() {
    fn states(empty: &Empty) -> usize {
        empty.capabilities().len()
    }

    let _ = states;
}
