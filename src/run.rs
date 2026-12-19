//! # Run
//!
//! The capabilities run on an io-free app over [`PimBackends`], each
//! routed to its backend: [`PimRun`] for a blocking app, [`PimRunAsync`]
//! for an async one. Beside one method per capability, the sending of a
//! message with its copy filed ([`PimRun::send`]), and the closing and
//! keeping alive of every session kept.

use io_free::run::{Run, RunAsync};

use crate::{
    backends::PimBackends,
    capability::PimCapability,
    endpoint::{
        PimEndpointMessageFile, PimEndpointMessageFileLocal, PimEndpointSession,
        PimEndpointSessionLocal, PimEndpointSubmit, PimEndpointSubmitLocal, PimSupports,
    },
    error::{PimError, Result},
    mail::message::{PimMessageAddParams, PimMessageFileParams, PimSubmitParams},
};

/// What a send did with its copy.
#[derive(Debug)]
pub enum PimSent {
    /// Sent, no copy asked.
    Sent,
    /// Sent and its copy filed, under the id the backend names.
    Filed(Option<alloc::string::String>),
    /// Sent, its copy not filed for the error given.
    Unfiled(PimError),
}

/// The backends a send runs on: the sender, and the backend filing the
/// copy when one is asked, the sender first when it files.
fn send_positions<B: PimSupports>(
    backends: &PimBackends<B>,
    copy: bool,
) -> Result<(usize, Option<usize>)> {
    let sender = backends.position(&[PimCapability::Submit])?;

    if !copy {
        return Ok((sender, None));
    }

    let mut entries = backends.iter();
    let sender_files = entries
        .nth(sender)
        .is_some_and(|(_, backend)| backend.supports(PimCapability::MessageFile));

    let storage = match sender_files {
        true => sender,
        false => backends.position(&[PimCapability::MessageFile])?,
    };

    Ok((sender, Some(storage)))
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pim_run_traits {
    (
        {}
        $([
            $ep:ident $epl:ident $cap:ident $capl:ident $method:ident
            [$($route:ident)+] ($params:ty) ($out:ty)
        ])*
    ) => {
        /// The capabilities run on a blocking io-free app, each on the
        /// backend routing it.
        pub trait PimRun: Run {
            $(
                #[doc = concat!(
                    "Runs `", stringify!($cap), "` on the backend routing it."
                )]
                fn $method<B>(
                    &mut self,
                    backends: &mut PimBackends<B>,
                    params: &$params,
                ) -> Result<$out>
                where
                    B: PimSupports + $crate::endpoint::$epl<Self::Vocab>,
                {
                    let route = [$(PimCapability::$route),+];
                    let (backend, memo) = backends.route(&route)?;
                    self.run(|io| $crate::endpoint::$epl::$method(backend, io, memo, params))
                }
            )*

            /// Sends `message`, then files its copy as `copy` asks when
            /// given; refused before sending when no backend sends or none
            /// files the copy asked.
            fn send<B>(
                &mut self,
                backends: &mut PimBackends<B>,
                message: &[u8],
                copy: Option<PimMessageAddParams<'_>>,
            ) -> Result<PimSent>
            where
                B: PimSupports
                    + PimEndpointSubmitLocal<Self::Vocab>
                    + PimEndpointMessageFileLocal<Self::Vocab>,
            {
                let (sender, storage) = send_positions(backends, copy.is_some())?;
                let params = PimSubmitParams { message };
                let Some((backend, memo)) = backends.at(sender) else {
                    return Err(PimError::new(PimErrorCode::Unsupported, PimCapability::Submit));
                };
                let sent = self.run(|io| PimEndpointSubmitLocal::submit(backend, io, memo, &params))?;

                let (Some(add), Some(storage)) = (copy, storage) else {
                    return Ok(PimSent::Sent);
                };

                let params = PimMessageFileParams { add, sent: &sent };
                let Some((backend, memo)) = backends.at(storage) else {
                    return Ok(PimSent::Sent);
                };
                let filed = self.run(|io| {
                    PimEndpointMessageFileLocal::message_file(backend, io, memo, &params)
                });

                match filed {
                    Ok(added) => Ok(PimSent::Filed(added.id)),
                    Err(err) => Ok(PimSent::Unfiled(err)),
                }
            }

            /// Opens, as a call would, the session of the backend routing
            /// one of `capabilities`.
            fn open<B>(
                &mut self,
                backends: &mut PimBackends<B>,
                capabilities: &[PimCapability],
            ) -> Result<()>
            where
                B: PimSupports + PimEndpointSessionLocal<Self::Vocab>,
            {
                let (backend, memo) = backends.route(capabilities)?;
                self.run(|io| PimEndpointSessionLocal::open(backend, io, memo))
            }

            /// Closes every session kept, the first failure given back
            /// once all are closed.
            fn close<B>(&mut self, backends: &mut PimBackends<B>) -> Result<()>
            where
                B: PimEndpointSessionLocal<Self::Vocab>,
            {
                let mut closed = Ok(());
                for (_, backend) in backends.iter_mut() {
                    let result = self.run(|io| PimEndpointSessionLocal::close(backend, io));
                    closed = closed.and(result);
                }
                closed
            }

            /// Keeps every session kept alive, the first failure given
            /// back once all are tried.
            fn keep<B>(&mut self, backends: &mut PimBackends<B>) -> Result<()>
            where
                B: PimEndpointSessionLocal<Self::Vocab>,
            {
                let mut kept = Ok(());
                for (_, backend) in backends.iter_mut() {
                    let result = self.run(|io| PimEndpointSessionLocal::keep(backend, io));
                    kept = kept.and(result);
                }
                kept
            }
        }

        impl<R: Run> PimRun for R {}

        /// The capabilities run on an async io-free app, each on the
        /// backend routing it; every future is `Send`.
        pub trait PimRunAsync: RunAsync + Send {
            $(
                #[doc = concat!(
                    "Runs `", stringify!($cap), "` on the backend routing it."
                )]
                fn $method<B>(
                    &mut self,
                    backends: &mut PimBackends<B>,
                    params: &$params,
                ) -> impl Future<Output = Result<$out>> + Send
                where
                    B: PimSupports + $crate::endpoint::$ep<Self::Vocab>,
                {
                    async move {
                        let route = [$(PimCapability::$route),+];
                        let (backend, memo) = backends.route(&route)?;
                        self.run(|io| $crate::endpoint::$ep::$method(backend, io, memo, params)).await
                    }
                }
            )*

            /// Sends `message`, then files its copy, as [`PimRun::send`]
            /// does.
            fn send<B>(
                &mut self,
                backends: &mut PimBackends<B>,
                message: &[u8],
                copy: Option<PimMessageAddParams<'_>>,
            ) -> impl Future<Output = Result<PimSent>> + Send
            where
                B: PimSupports
                    + PimEndpointSubmit<Self::Vocab>
                    + PimEndpointMessageFile<Self::Vocab>,
            {
                async move {
                    let (sender, storage) = send_positions(backends, copy.is_some())?;
                    let params = PimSubmitParams { message };
                    let Some((backend, memo)) = backends.at(sender) else {
                        return Err(PimError::new(PimErrorCode::Unsupported, PimCapability::Submit));
                    };
                    let sent = self.run(|io| PimEndpointSubmit::submit(backend, io, memo, &params));
                    let sent = sent.await?;

                    let (Some(add), Some(storage)) = (copy, storage) else {
                        return Ok(PimSent::Sent);
                    };

                    let params = PimMessageFileParams { add, sent: &sent };
                    let Some((backend, memo)) = backends.at(storage) else {
                        return Ok(PimSent::Sent);
                    };
                    let filed = self.run(|io| {
                        PimEndpointMessageFile::message_file(backend, io, memo, &params)
                    });

                    match filed.await {
                        Ok(added) => Ok(PimSent::Filed(added.id)),
                        Err(err) => Ok(PimSent::Unfiled(err)),
                    }
                }
            }

            /// Opens the session of the backend routing one of
            /// `capabilities`, as [`PimRun::open`] does.
            fn open<B>(
                &mut self,
                backends: &mut PimBackends<B>,
                capabilities: &[PimCapability],
            ) -> impl Future<Output = Result<()>> + Send
            where
                B: PimSupports + PimEndpointSession<Self::Vocab>,
            {
                async move {
                    let (backend, memo) = backends.route(capabilities)?;
                    self.run(|io| PimEndpointSession::open(backend, io, memo)).await
                }
            }

            /// Closes every session kept, as [`PimRun::close`] does.
            fn close<B>(
                &mut self,
                backends: &mut PimBackends<B>,
            ) -> impl Future<Output = Result<()>> + Send
            where
                B: PimEndpointSession<Self::Vocab>,
            {
                async move {
                    let mut closed = Ok(());
                    for (_, backend) in backends.iter_mut() {
                        let result = self.run(|io| PimEndpointSession::close(backend, io));
                        closed = closed.and(result.await);
                    }
                    closed
                }
            }

            /// Keeps every session kept alive, as [`PimRun::keep`] does.
            fn keep<B>(
                &mut self,
                backends: &mut PimBackends<B>,
            ) -> impl Future<Output = Result<()>> + Send
            where
                B: PimEndpointSession<Self::Vocab>,
            {
                async move {
                    let mut kept = Ok(());
                    for (_, backend) in backends.iter_mut() {
                        let result = self.run(|io| PimEndpointSession::keep(backend, io));
                        kept = kept.and(result.await);
                    }
                    kept
                }
            }
        }

        impl<R: RunAsync + Send> PimRunAsync for R {}
    };
}

use crate::error::PimErrorCode;

crate::__pim_capabilities!(__pim_run_traits {});

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use crate::{
        backends::PimBackends, capability::PimCapability, endpoint::PimSupports,
        run::send_positions,
    };

    struct Serves(Vec<PimCapability>);

    impl PimSupports for Serves {
        fn supports(&self, capability: PimCapability) -> bool {
            self.0.contains(&capability)
        }
    }

    #[test]
    fn a_copy_is_filed_by_the_sender_when_it_files() {
        use PimCapability::*;
        let mut backends = PimBackends::new();
        backends.push("imap", Serves(Vec::from([MessageFile])));
        backends.push("graph", Serves(Vec::from([Submit, MessageFile])));
        assert_eq!((1, Some(1)), send_positions(&backends, true).unwrap());
        assert_eq!((1, None), send_positions(&backends, false).unwrap());
    }

    #[test]
    fn a_copy_is_filed_by_the_first_filing_backend_else_refused() {
        use PimCapability::*;
        let mut backends = PimBackends::new();
        backends.push("imap", Serves(Vec::from([MessageFile])));
        backends.push("smtp", Serves(Vec::from([Submit])));
        assert_eq!((1, Some(0)), send_positions(&backends, true).unwrap());
        let mut backends = PimBackends::new();
        backends.push("smtp", Serves(Vec::from([Submit])));
        assert!(send_positions(&backends, true).is_err());
        assert_eq!((0, None), send_positions(&backends, false).unwrap());
    }
}
