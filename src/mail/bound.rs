//! # Bound
//!
//! Running a mail coroutine against the layers an account binds.

use core::{future::Future, pin::Pin};

use alloc::vec::Vec;

use io_free::{buffer::ReadBuffer, io::Io, pump::Pump};

use crate::{
    binding::{PimBackend, PimBindError, PimBound, pim_bound_ask},
    mail::{
        PimMail, PimMailReply, PimMailYield,
        add::{PimMailAddLayer, PimMailAddParams},
        submit::{PimMailSubmitLayer, PimMailSubmitOutput, PimMailSubmitParams},
    },
};

/// The mail layers one backend kind provides.
///
/// An application lists one per backend kind its cargo features compile
/// in.
pub struct PimMailLayers<V> {
    /// The backend kind, such as `smtp` or `sendmail`.
    pub kind: &'static str,
    /// The layer serving `mail.submit`, if the backend submits.
    pub submit: Option<PimMailSubmitLayer<V>>,
    /// The layer serving `mail.message.add`, if the backend stores.
    pub add: Option<PimMailAddLayer<V>>,
}

/// The mail requests of one account, each bound to its backends in
/// order of preference.
pub struct PimMailBindings<V> {
    /// Where messages are submitted.
    pub submit: Vec<PimBound<V, PimMailSubmitParams, PimMailSubmitOutput>>,
    /// Where messages are added.
    pub add: Vec<PimBound<V, PimMailAddParams, ()>>,
}

impl<V> PimMailBindings<V> {
    /// Binds each request to its backends through `registry`, refusing a
    /// backend no layer serves before any I/O.
    pub fn new(
        registry: &[PimMailLayers<V>],
        submit: &[PimBackend<'_>],
        add: &[PimBackend<'_>],
    ) -> Result<Self, PimBindError> {
        let find = |kind: &str| registry.iter().find(|layers| layers.kind == kind);

        Ok(Self {
            submit: PimBound::resolve(submit, "mail.submit", |kind| {
                find(kind).and_then(|layers| layers.submit)
            })?,
            add: PimBound::resolve(add, "mail.message.add", |kind| {
                find(kind).and_then(|layers| layers.add)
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
