//! # Bound
//!
//! Running a mail coroutine against the layers an account binds.

use core::{future::Future, pin::Pin};

use alloc::vec::Vec;

use io_free::{buffer::ReadBuffer, io::Io, pump::Pump};

use crate::{
    binding::{PimBindError, PimBound, pim_bound_ask},
    mail::{
        PimMail, PimMailReply, PimMailYield,
        add::{PimMailAddLayer, PimMailAddParams},
        submit::{PimMailSubmitLayer, PimMailSubmitOutput, PimMailSubmitParams},
    },
};

/// The mail layers one backend provides, for the schemes it answers.
///
/// An application lists one per backend its cargo features compile in.
pub struct PimMailLayers<V> {
    /// The endpoint schemes, such as `smtp` and `smtps`.
    pub schemes: &'static [&'static str],
    /// The layer serving `mail.submit`, if the backend submits.
    pub submit: Option<PimMailSubmitLayer<V>>,
    /// The layer serving `mail.message.add`, if the backend stores.
    pub add: Option<PimMailAddLayer<V>>,
}

/// The mail requests of one account, each bound to its endpoints in
/// order of preference.
pub struct PimMailBindings<V> {
    /// Where messages are submitted.
    pub submit: Vec<PimBound<V, PimMailSubmitParams, PimMailSubmitOutput>>,
    /// Where messages are added.
    pub add: Vec<PimBound<V, PimMailAddParams, ()>>,
}

impl<V> PimMailBindings<V> {
    /// Binds each request to its endpoints through `registry`, refusing
    /// an endpoint no layer serves before any I/O.
    pub fn new(
        registry: &[PimMailLayers<V>],
        submit: &[&str],
        add: &[&str],
    ) -> Result<Self, PimBindError> {
        let find = |scheme: &str| {
            registry.iter().find(|layers| {
                layers
                    .schemes
                    .iter()
                    .any(|known| known.eq_ignore_ascii_case(scheme))
            })
        };

        Ok(Self {
            submit: PimBound::resolve(submit, "mail.submit", |scheme| {
                find(scheme).and_then(|layers| layers.submit)
            })?,
            add: PimBound::resolve(add, "mail.message.add", |scheme| {
                find(scheme).and_then(|layers| layers.add)
            })?,
        })
    }
}

/// Runs `inner`, a mail coroutine pinned by the caller, answering each
/// of its requests with the first layer of `bindings` serving it, over
/// the transport vocabulary `V`.
pub async fn pim_mail_bound<V, F: Future + ?Sized>(
    io: Io<V>,
    bindings: &PimMailBindings<V>,
    inner: Pin<&mut F>,
) -> F::Output {
    let mut pump = Pump::<PimMail, _, _>::new(inner, ReadBuffer::new(1, 1));

    while let Some((ask, answer)) = pump.resume() {
        match ask {
            PimMailYield::Submit(params) => {
                let reply = pim_bound_ask(io, &bindings.submit, &params).await;
                answer.reply(PimMailReply::Submit(reply));
            }
            PimMailYield::Add(params) => {
                let reply = pim_bound_ask(io, &bindings.add, &params).await;
                answer.reply(PimMailReply::Add(reply));
            }
        }
    }

    pump.output()
}
