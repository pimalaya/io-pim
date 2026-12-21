//! # Backends
//!
//! The backends an application runs its capabilities on, in the order it
//! prefers them, each under an id of its choosing ([`PimBackends`],
//! [`BackendId`]). A capability runs on the backend the caller names for
//! it, else on the first one serving it.

use alloc::{string::String, vec::Vec};
use core::fmt;

use crate::{
    capability::PimCapability,
    endpoint::{PimMemo, PimSupports},
    error::{PimError, PimErrorCode, Result},
};

/// The id of a backend, chosen by the user.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BackendId(pub String);

impl fmt::Display for BackendId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for BackendId {
    fn from(id: &str) -> Self {
        Self(String::from(id))
    }
}

impl From<String> for BackendId {
    fn from(id: String) -> Self {
        Self(id)
    }
}

/// Backends in the order of preference, each under its id, and the
/// backend named for some capabilities.
pub struct PimBackends<B> {
    entries: Vec<(BackendId, B)>,
    overrides: Vec<(PimCapability, BackendId)>,
    memo: PimMemo,
}

impl<B> Default for PimBackends<B> {
    fn default() -> Self {
        Self::new()
    }
}

impl<B> PimBackends<B> {
    /// No backend.
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            overrides: Vec::new(),
            memo: PimMemo::new(),
        }
    }

    /// Adds `backend` under `id` after the others, replacing the one
    /// already under `id` in its place.
    pub fn push(&mut self, id: impl Into<BackendId>, backend: B) {
        let id = id.into();
        match self.entries.iter_mut().find(|(known, _)| *known == id) {
            Some((_, known)) => *known = backend,
            None => self.entries.push((id, backend)),
        }
    }

    /// Runs `capability` on the backend under `id`, refused when it does not
    /// serve it, no other backend tried.
    pub fn set_override(&mut self, capability: PimCapability, id: impl Into<BackendId>) {
        let id = id.into();
        match self
            .overrides
            .iter_mut()
            .find(|(known, _)| *known == capability)
        {
            Some((_, known)) => *known = id,
            None => self.overrides.push((capability, id)),
        }
    }

    /// The backend under `id`.
    pub fn get(&self, id: &str) -> Option<&B> {
        let entry = self.entries.iter().find(|(known, _)| known.0 == id);
        entry.map(|(_, backend)| backend)
    }

    /// The backend under `id`, mutably.
    pub fn get_mut(&mut self, id: &str) -> Option<&mut B> {
        let entry = self.entries.iter_mut().find(|(known, _)| known.0 == id);
        entry.map(|(_, backend)| backend)
    }

    /// The backends with their ids, in the order of preference.
    pub fn iter(&self) -> impl Iterator<Item = (&BackendId, &B)> {
        self.entries.iter().map(|(id, backend)| (id, backend))
    }

    /// The backends with their ids, mutably.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&BackendId, &mut B)> {
        self.entries.iter_mut().map(|(id, backend)| (&*id, backend))
    }

    /// Whether there is no backend.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The secrets resolved by command, shared by the backends.
    pub fn memo(&self) -> &PimMemo {
        &self.memo
    }

    /// The secrets resolved by command, mutably: for a caller lending them
    /// to an endpoint of its own, or keeping them across clients.
    pub fn memo_mut(&mut self) -> &mut PimMemo {
        &mut self.memo
    }
}

impl<B: PimSupports> PimBackends<B> {
    /// The position of the backend running a capability served by one of
    /// `capabilities`: the one named for the first, else the first
    /// backend serving any; fails coded
    /// [`Unsupported`](PimErrorCode::Unsupported), nothing opened, without
    /// one, or when the one named serves none of them.
    pub fn position(&self, capabilities: &[PimCapability]) -> Result<usize> {
        let Some(&first) = capabilities.first() else {
            return Err(PimError::new(PimErrorCode::Unsupported, "no capability"));
        };

        let serves = |backend: &B| {
            let mut capabilities = capabilities.iter();
            capabilities.any(|capability| backend.supports(*capability))
        };

        if let Some((_, id)) = self.overrides.iter().find(|(known, _)| *known == first) {
            let position = self.entries.iter().position(|(known, _)| known == id);
            let refusal = match position {
                Some(position) if serves(&self.entries[position].1) => return Ok(position),
                Some(_) => alloc::format!("backend {id} does not serve {first}"),
                None => alloc::format!("backend {id} not found for {first}"),
            };
            return Err(PimError::new(PimErrorCode::Unsupported, refusal));
        }

        let mut entries = self.entries.iter();
        let position = entries.position(|(_, backend)| serves(backend));
        position.ok_or_else(|| PimError::new(PimErrorCode::Unsupported, first))
    }

    /// The backend running a capability served by one of `capabilities`,
    /// as [`Self::position`] finds it, with the secrets to lend it.
    pub fn route(&mut self, capabilities: &[PimCapability]) -> Result<(&mut B, &mut PimMemo)> {
        let position = self.position(capabilities)?;
        Ok((&mut self.entries[position].1, &mut self.memo))
    }

    /// The backend at `position`, as [`Self::position`] gives it, with the
    /// secrets to lend it.
    pub fn at(&mut self, position: usize) -> Option<(&mut B, &mut PimMemo)> {
        let entry = self.entries.get_mut(position);
        entry.map(|(_, backend)| (backend, &mut self.memo))
    }

    /// The id of the backend running `capability`.
    pub fn id_of(&self, capability: PimCapability) -> Option<&BackendId> {
        let position = self.position(&[capability]).ok()?;
        Some(&self.entries[position].0)
    }

    /// Whether a backend runs `capability`.
    pub fn supports(&self, capability: PimCapability) -> bool {
        match self.position(&[capability]) {
            Ok(position) => self.entries[position].1.supports(capability),
            Err(_) => false,
        }
    }
}

/// Declares an enum of backends, one endpoint (or enum of them) per
/// variant, and delegates every capability, the session and the support
/// of the enum to the variant it holds.
///
/// ```ignore
/// io_pim::pim_backend! {
///     pub enum Backend {
///         #[cfg(feature = "imap")]
///         Imap(PimEndpoint<ImapConfig>),
///         #[cfg(feature = "maildir")]
///         Maildir(PimEndpoint<MaildirConfig>),
///     }
/// }
/// ```
///
/// A variant compiled out still names its type in the bounds of the
/// delegation, attributes in `where` clauses being unstable: alias that
/// type to [`PimNone`](crate::endpoint::PimNone) when its feature is off
/// (`#[cfg(not(feature = "imap"))] type ImapConfig = PimNone;`).
///
/// A variant delegates the capabilities of the domains named after its
/// type, separated by spaces, of mail alone when it names none; those of
/// another domain are refused, declared by its binding or not, before its
/// session opens. A binding thus implements the traits of the domains its
/// variant names, not the others:
///
/// ```ignore
/// Carddav(PimEndpoint<CarddavConfig>: contact),
/// Jmap(PimEndpoint<JmapConfig>: mail contact calendar),
/// ```
#[macro_export]
macro_rules! pim_backend {
    (
        $(#[$attr:meta])*
        $vis:vis enum $name:ident {
            $(
                $(#[$vattr:meta])*
                $variant:ident($ty:ty $(: $($domain:ident)+)?)
            ),* $(,)?
        }
    ) => {
        $(#[$attr])*
        $vis enum $name {
            $(
                $(#[$vattr])*
                $variant($ty),
            )*
        }

        impl $crate::endpoint::PimSupports for $name {
            #[allow(unused_doc_comments)]
            fn supports(&self, capability: $crate::capability::PimCapability) -> bool {
                match self {
                    $(
                        $(#[$vattr])*
                        Self::$variant(backend) => {
                            let named = match capability.domain() {
                                $crate::capability::PimDomain::Mail => {
                                    $crate::__pim_if_domain!(mail [$($($domain)+)?] { true } { false })
                                }
                                $crate::capability::PimDomain::Contact => {
                                    $crate::__pim_if_domain!(contact [$($($domain)+)?] { true } { false })
                                }
                                $crate::capability::PimDomain::Calendar => {
                                    $crate::__pim_if_domain!(calendar [$($($domain)+)?] { true } { false })
                                }
                            };
                            named && $crate::endpoint::PimSupports::supports(backend, capability)
                        }
                    )*
                }
            }
        }

        impl<V> $crate::endpoint::PimEndpointSession<V> for $name
        where
            $($ty: $crate::endpoint::PimEndpointSession<V>,)*
        {
            #[allow(unused_doc_comments)]
            fn open(
                &mut self,
                io: ::io_free::io::Io<V>,
                memo: &mut $crate::endpoint::PimMemo,
            ) -> impl ::core::future::Future<Output = $crate::error::Result<()>> + Send {
                async move {
                    match self {
                        $(
                            $(#[$vattr])*
                            Self::$variant(backend) => {
                                $crate::endpoint::PimEndpointSession::open(backend, io, memo).await
                            }
                        )*
                    }
                }
            }

            #[allow(unused_doc_comments)]
            fn close(
                &mut self,
                io: ::io_free::io::Io<V>,
            ) -> impl ::core::future::Future<Output = $crate::error::Result<()>> + Send {
                async move {
                    match self {
                        $(
                            $(#[$vattr])*
                            Self::$variant(backend) => {
                                $crate::endpoint::PimEndpointSession::close(backend, io).await
                            }
                        )*
                    }
                }
            }

            #[allow(unused_doc_comments)]
            fn keep(
                &mut self,
                io: ::io_free::io::Io<V>,
            ) -> impl ::core::future::Future<Output = $crate::error::Result<()>> + Send {
                async move {
                    match self {
                        $(
                            $(#[$vattr])*
                            Self::$variant(backend) => {
                                $crate::endpoint::PimEndpointSession::keep(backend, io).await
                            }
                        )*
                    }
                }
            }
        }

        impl<V> $crate::endpoint::PimEndpointSessionLocal<V> for $name
        where
            $($ty: $crate::endpoint::PimEndpointSessionLocal<V>,)*
        {
            #[allow(unused_doc_comments)]
            async fn open(
                &mut self,
                io: ::io_free::io::Io<V>,
                memo: &mut $crate::endpoint::PimMemo,
            ) -> $crate::error::Result<()> {
                match self {
                    $(
                        $(#[$vattr])*
                        Self::$variant(backend) => {
                            $crate::endpoint::PimEndpointSessionLocal::open(backend, io, memo).await
                        }
                    )*
                }
            }

            #[allow(unused_doc_comments)]
            async fn close(&mut self, io: ::io_free::io::Io<V>) -> $crate::error::Result<()> {
                match self {
                    $(
                        $(#[$vattr])*
                        Self::$variant(backend) => {
                            $crate::endpoint::PimEndpointSessionLocal::close(backend, io).await
                        }
                    )*
                }
            }

            #[allow(unused_doc_comments)]
            async fn keep(&mut self, io: ::io_free::io::Io<V>) -> $crate::error::Result<()> {
                match self {
                    $(
                        $(#[$vattr])*
                        Self::$variant(backend) => {
                            $crate::endpoint::PimEndpointSessionLocal::keep(backend, io).await
                        }
                    )*
                }
            }
        }

        $crate::__pim_capabilities!(__pim_delegate {
            $name [$([$(#[$vattr])* $variant ($ty) [$($($domain)+)?]])*]
        });
    };
}

/// Expands to the first braces when `$domain` is one of the domains a
/// variant names, to the second otherwise; a variant naming none serves
/// mail.
#[doc(hidden)]
#[macro_export]
macro_rules! __pim_if_domain {
    (mail [] { $($yes:tt)* } $no:tt) => { $($yes)* };
    ($domain:ident [] $yes:tt { $($no:tt)* }) => { $($no)* };
    (mail [mail $($rest:ident)*] { $($yes:tt)* } $no:tt) => { $($yes)* };
    (contact [contact $($rest:ident)*] { $($yes:tt)* } $no:tt) => { $($yes)* };
    (calendar [calendar $($rest:ident)*] { $($yes:tt)* } $no:tt) => { $($yes)* };
    ($domain:ident [mail] $yes:tt { $($no:tt)* }) => { $($no)* };
    ($domain:ident [contact] $yes:tt { $($no:tt)* }) => { $($no)* };
    ($domain:ident [calendar] $yes:tt { $($no:tt)* }) => { $($no)* };
    ($domain:ident [mail $($rest:ident)+] $yes:tt $no:tt) => {
        $crate::__pim_if_domain! { $domain [$($rest)+] $yes $no }
    };
    ($domain:ident [contact $($rest:ident)+] $yes:tt $no:tt) => {
        $crate::__pim_if_domain! { $domain [$($rest)+] $yes $no }
    };
    ($domain:ident [calendar $($rest:ident)+] $yes:tt $no:tt) => {
        $crate::__pim_if_domain! { $domain [$($rest)+] $yes $no }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pim_delegate {
    (
        { $name:ident $variants:tt }
        $([
            $domain:ident $ep:ident $epl:ident $cap:ident $capl:ident $method:ident
            [$first:ident $($route:ident)*] ($params:ty) ($out:ty)
        ])*
    ) => {
        $(
            $crate::__pim_delegate_one! {
                $name $variants $domain $first $ep $epl $method ($params) ($out)
            }
        )*
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pim_delegate_one {
    (
        $name:ident [$([$(#[$vattr:meta])* $variant:ident ($ty:ty) $domains:tt])*]
        $domain:ident $first:ident $ep:ident $epl:ident $method:ident ($params:ty) ($out:ty)
    ) => {
        impl<V> $crate::endpoint::$ep<V> for $name
        where
            $(
                $crate::__pim_if_domain!(
                    $domain $domains { $ty } { $crate::endpoint::PimEndpoint<$crate::endpoint::PimNone> }
                ): $crate::endpoint::$ep<V>,
            )*
        {
            #[allow(unused_doc_comments, unused_variables)]
            fn $method(
                &mut self,
                io: ::io_free::io::Io<V>,
                memo: &mut $crate::endpoint::PimMemo,
                params: &$params,
            ) -> impl ::core::future::Future<Output = $crate::error::Result<$out>> + Send {
                async move {
                    match self {
                        $(
                            $(#[$vattr])*
                            Self::$variant(backend) => $crate::__pim_if_domain! {
                                $domain $domains
                                { $crate::endpoint::$ep::$method(backend, io, memo, params).await }
                                { $crate::backends::pim_unserved(
                                    backend,
                                    $crate::capability::PimCapability::$first,
                                ) }
                            },
                        )*
                    }
                }
            }
        }

        impl<V> $crate::endpoint::$epl<V> for $name
        where
            $(
                $crate::__pim_if_domain!(
                    $domain $domains { $ty } { $crate::endpoint::PimEndpoint<$crate::endpoint::PimNone> }
                ): $crate::endpoint::$epl<V>,
            )*
        {
            #[allow(unused_doc_comments, unused_variables)]
            async fn $method(
                &mut self,
                io: ::io_free::io::Io<V>,
                memo: &mut $crate::endpoint::PimMemo,
                params: &$params,
            ) -> $crate::error::Result<$out> {
                match self {
                    $(
                        $(#[$vattr])*
                        Self::$variant(backend) => $crate::__pim_if_domain! {
                            $domain $domains
                            { $crate::endpoint::$epl::$method(backend, io, memo, params).await }
                            { $crate::backends::pim_unserved(
                                backend,
                                $crate::capability::PimCapability::$first,
                            ) }
                        },
                    )*
                }
            }
        }
    };
}

/// The refusal of `capability` by a variant whose domains leave it out,
/// nothing asked of its endpoint.
#[doc(hidden)]
pub fn pim_unserved<B, T>(_backend: &B, capability: PimCapability) -> Result<T> {
    Err(PimError::new(PimErrorCode::Unsupported, capability))
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use crate::{
        backends::PimBackends,
        capability::PimCapability,
        endpoint::{PimEndpoint, PimNone, PimSupports},
        error::PimErrorCode,
    };

    /// A backend serving the capabilities it lists.
    struct Serves(Vec<PimCapability>);

    impl PimSupports for Serves {
        fn supports(&self, capability: PimCapability) -> bool {
            self.0.contains(&capability)
        }
    }

    fn backends() -> PimBackends<Serves> {
        use PimCapability::*;
        let mut backends = PimBackends::new();
        backends.push("imap", Serves(Vec::from([EnvelopeList, MessageAdd])));
        backends.push("maildir", Serves(Vec::from([EnvelopeList, MessageTrash])));
        backends.push("smtp", Serves(Vec::from([Submit])));
        backends
    }

    #[test]
    fn a_capability_runs_on_the_first_backend_serving_it() {
        let backends = backends();
        assert_eq!(
            0,
            backends.position(&[PimCapability::EnvelopeList]).unwrap()
        );
        assert_eq!(2, backends.position(&[PimCapability::Submit]).unwrap());
        let delete = [PimCapability::MessageTrash, PimCapability::MessageRemove];
        assert_eq!(1, backends.position(&delete).unwrap());
        let vacation = backends.position(&[PimCapability::Vacation]);
        assert!(matches!(vacation, Err(err) if matches!(err.code, PimErrorCode::Unsupported)));
    }

    #[test]
    fn a_capability_runs_on_the_backend_named_for_it() {
        let mut backends = backends();
        backends.set_override(PimCapability::EnvelopeList, "maildir");
        assert_eq!(
            1,
            backends.position(&[PimCapability::EnvelopeList]).unwrap()
        );
        backends.set_override(PimCapability::Submit, "sendmail");
        assert!(backends.position(&[PimCapability::Submit]).is_err());
        assert!(!backends.supports(PimCapability::Submit));
    }

    #[test]
    fn a_backend_pushed_again_keeps_its_place() {
        let mut backends = backends();
        backends.push("imap", Serves(Vec::from([PimCapability::Vacation])));
        assert_eq!(0, backends.position(&[PimCapability::Vacation]).unwrap());
        assert!(backends.position(&[PimCapability::MessageAdd]).is_err());
    }

    type Compiled = PimNone;

    crate::pim_backend! {
        /// Two backends, the second compiled out.
        enum Backend {
            /// The first.
            First(PimEndpoint<PimNone>),
            #[cfg(any())]
            Second(PimEndpoint<Compiled>),
        }
    }

    #[test]
    fn an_enum_of_backends_delegates_to_its_variant() {
        let backend = Backend::First(PimEndpoint::new(PimNone, None));
        assert!(!backend.supports(PimCapability::EnvelopeList));
        let mut backends = PimBackends::new();
        backends.push("none", backend);
        assert!(backends.route(&[PimCapability::EnvelopeList]).is_err());
    }
}
