//! # Pim
//!
//! The trait every backend implements, one method per capability of the
//! catalogue, and the macros writing it: [`pim_impl!`](crate::pim_impl)
//! for a backend of a protocol library, [`pim_backend!`](crate::pim_backend)
//! for an application's enum of backends.
//!
//! Both macros and the trait are written from one list of capabilities,
//! so that a capability added to the list reaches all three at once.
//! The generated code calls every method by its full path, so that a
//! trait of the application's own holding a method of the same name
//! never makes a call ambiguous.

use core::future::Future;

use crate::{capability::PimCapability, error::PimError};

/// Hands the list of capabilities to `$callback`, after `$args`.
///
/// Methods are listed with their docs, params, output and capability;
/// states are capabilities a backend states without a method of their
/// own, served through another method's params. The params are named in
/// brackets, without the lifetime of what they borrow, which each macro
/// writes itself.
#[doc(hidden)]
#[macro_export]
macro_rules! __pim_catalogue {
    ($callback:path [$($args:tt)*]) => {
        $callback! {
            [$($args)*]
            methods {
                (
                    #[doc = "Submits a message for delivery (`mail.submit`), naming the"]
                    #[doc = "collection its copy belongs in only to a backend stating"]
                    #[doc = "`mail.submit.copy`."]
                    mail_submit,
                    [$crate::mail::submit::PimMailSubmitParams],
                    $crate::mail::submit::PimMailSubmitOutput,
                    $crate::capability::MAIL_SUBMIT
                )
                (
                    #[doc = "Adds a message to a collection (`mail.message.add`)."]
                    mail_message_add,
                    [$crate::mail::message_add::PimMailMessageAddParams],
                    $crate::mail::message_add::PimMailMessageAddOutput,
                    $crate::capability::MAIL_MESSAGE_ADD
                )
            }
            states {
                (mail_submit_copy, $crate::capability::MAIL_SUBMIT_COPY)
            }
        }
    };
}

macro_rules! __pim_trait {
    (
        []
        methods { $(($(#[$doc:meta])* $method:ident, [$($params:tt)+], $output:ty, $capability:path))* }
        states { $(($state:ident, $state_capability:path))* }
    ) => {
        /// What [`pim_impl!`](crate::pim_impl) reads of each capability, by
        /// the name of its method.
        #[doc(hidden)]
        pub mod __by_method {
            $(
                #[allow(missing_docs)]
                pub mod $method {
                    pub type Params<'a> = $($params)+<'a>;
                    pub type Output = $output;
                    pub const NAME: $crate::capability::PimCapability = $capability;
                }
            )*
            $(
                #[allow(missing_docs)]
                pub mod $state {
                    pub const NAME: $crate::capability::PimCapability = $state_capability;
                }
            )*
        }

        /// A backend, serving the capabilities it states.
        ///
        /// Every method refuses with [`PimError::Unsupported`] unless the
        /// backend serves it. The trait is not dyn-compatible: an
        /// application dispatches through the enum
        /// [`pim_backend!`](crate::pim_backend) writes.
        pub trait Pim: Send {
            /// The capabilities this backend states.
            fn capabilities(&self) -> &[PimCapability] {
                &[]
            }

            $(
                $(#[$doc])*
                fn $method(
                    &mut self,
                    params: &$($params)+<'_>,
                ) -> impl Future<Output = Result<$output, PimError>> + Send {
                    let _ = params;
                    async { Err(PimError::Unsupported) }
                }
            )*

            /// Releases what the backend holds, such as an open session.
            fn close(&mut self) -> impl Future<Output = ()> + Send {
                async {}
            }
        }
    };
}

__pim_catalogue!(__pim_trait []);

/// The backend serving nothing, for a role an application leaves empty.
impl Pim for () {}

/// Implements [`Pim`] for a backend, mapping each capability it serves
/// to an async function of its own taking the backend and the params.
///
/// A capability listed without a function is stated only, served
/// through another method's params (`mail_submit_copy`). The list
/// [`Pim::capabilities`] returns is written from the same lines. A
/// trailing `close => function` releases what the backend holds.
///
/// ```ignore
/// use io_pim::pim_impl;
///
/// pim_impl! {
///     impl[S, V] for SmtpPimBackend<S, V> where [S: PimSecret<V>, V: SmtpPimVocab] {
///         mail_submit => smtp_pim_submit,
///     }
///     close => smtp_pim_close
/// }
/// ```
#[macro_export]
macro_rules! pim_impl {
    (
        impl[$($generics:tt)*] for $ty:ty $(where [$($bounds:tt)*])? {
            $($method:ident $(=> $function:path)?),* $(,)?
        }
        $(close => $close:path)?
    ) => {
        impl<$($generics)*> $crate::pim::Pim for $ty $(where $($bounds)*)? {
            fn capabilities(&self) -> &[$crate::capability::PimCapability] {
                &[$($crate::pim::__by_method::$method::NAME),*]
            }

            $($(
                fn $method(
                    &mut self,
                    params: &$crate::pim::__by_method::$method::Params<'_>,
                ) -> impl ::core::future::Future<
                    Output = ::core::result::Result<
                        $crate::pim::__by_method::$method::Output,
                        $crate::error::PimError,
                    >,
                > + Send {
                    $function(self, params)
                }
            )?)*

            $(
                fn close(&mut self) -> impl ::core::future::Future<Output = ()> + Send {
                    $close(self)
                }
            )?
        }
    };
}

/// Declares an application's enum of backends and implements
/// [`Pim`] for it, each method going to the backend of the variant.
///
/// A variant may be gated by `#[cfg]`; an enum whose variants are all
/// compiled out still builds.
///
/// ```ignore
/// use io_pim::pim_backend;
///
/// pim_backend! {
///     pub enum AppBackend {
///         #[cfg(feature = "smtp")]
///         Smtp(SmtpPimBackend<AppSecret, App>),
///     }
/// }
/// ```
#[macro_export]
macro_rules! pim_backend {
    (
        $(#[$attr:meta])*
        $vis:vis enum $name:ident {
            $($(#[$variant_attr:meta])* $variant:ident($ty:ty)),* $(,)?
        }
    ) => {
        $(#[$attr])*
        $vis enum $name {
            $($(#[$variant_attr])* $variant($ty)),*
        }

        $crate::__pim_catalogue!(
            $crate::__pim_backend [$name { $($(#[$variant_attr])* $variant($ty)),* }]
        );
    };
}

/// Implements [`Pim`] for an enum declared by
/// [`pim_backend!`](crate::pim_backend).
#[doc(hidden)]
#[macro_export]
macro_rules! __pim_backend {
    (
        [$name:ident $variants:tt]
        methods { $(($(#[$doc:meta])* $method:ident, [$($params:tt)+], $output:ty, $capability:path))* }
        states { $($states:tt)* }
    ) => {
        impl $crate::pim::Pim for $name {
            fn capabilities(&self) -> &[$crate::capability::PimCapability] {
                $crate::__pim_arm!(self, $variants, ref backend => {
                    $crate::pim::Pim::capabilities(backend)
                })
            }

            $(
                async fn $method(
                    &mut self,
                    params: &$($params)+<'_>,
                ) -> ::core::result::Result<$output, $crate::error::PimError> {
                    $crate::__pim_arm!(self, $variants, ref mut backend => {
                        $crate::pim::Pim::$method(backend, params).await
                    })
                }
            )*

            async fn close(&mut self) {
                $crate::__pim_arm!(self, $variants, ref mut backend => {
                    $crate::pim::Pim::close(backend).await
                })
            }
        }
    };
}

/// Matches `self` against every variant, binding each backend.
#[doc(hidden)]
#[macro_export]
macro_rules! __pim_arm {
    (
        $self:ident,
        { $($(#[$attr:meta])* $variant:ident($ty:ty)),* },
        ref mut $backend:ident => $body:block
    ) => {
        match *$self {
            $($(#[$attr])* Self::$variant(ref mut $backend) => $body,)*
        }
    };
    (
        $self:ident,
        { $($(#[$attr:meta])* $variant:ident($ty:ty)),* },
        ref $backend:ident => $body:block
    ) => {
        match *$self {
            $($(#[$attr])* Self::$variant(ref $backend) => $body,)*
        }
    };
}
