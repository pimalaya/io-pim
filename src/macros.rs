//! The macros declaring a capability: its trait whose futures are
//! `Send`, the local variant every implementer of the first gets, and the
//! blanket impl between them.

macro_rules! pim_capability {
    (
        $(#[$doc:meta])*
        $name:ident, $local:ident {
            $(#[$mdoc:meta])*
            fn $method:ident($params:ty) -> $output:ty = $what:literal;
        }
    ) => {
        $(#[$doc])*
        ///
        #[doc = concat!(
            "Its futures are `Send`; [`",
            stringify!($local),
            "`] is the variant for a backend whose are not, which every \
             implementer of this one gets."
        )]
        pub trait $name<V>: $crate::session::PimBackend<Session: Send> + Send + Sync {
            $(#[$mdoc])*
            fn $method(
                &self,
                _io: Io<V>,
                _session: &mut Self::Session,
                _params: &$params,
            ) -> impl Future<Output = Result<$output>> + Send {
                async { Err(PimError::new(PimErrorCode::Unsupported, $what)) }
            }
        }

        #[doc = concat!(
            "[`",
            stringify!($name),
            "`] for a backend whose futures are not `Send`, run by blocking \
             hosts only."
        )]
        #[allow(async_fn_in_trait)]
        pub trait $local<V>: $crate::session::PimBackend {
            $(#[$mdoc])*
            async fn $method(
                &self,
                _io: Io<V>,
                _session: &mut Self::Session,
                _params: &$params,
            ) -> Result<$output> {
                Err(PimError::new(PimErrorCode::Unsupported, $what))
            }
        }

        impl<V, T: $name<V>> $local<V> for T {
            async fn $method(
                &self,
                io: Io<V>,
                session: &mut Self::Session,
                params: &$params,
            ) -> Result<$output> {
                $name::$method(self, io, session, params).await
            }
        }
    };
}

/// The list of the capabilities an endpoint runs, handed to `$callback`
/// after `$args`: per capability, the endpoint trait and its local
/// variant, the capability trait and its local variant, the method, the
/// capabilities routing it (the first naming its override), the params
/// and the output.
#[doc(hidden)]
#[macro_export]
macro_rules! __pim_capabilities {
    ($callback:ident $args:tt) => {
        $crate::$callback! {
            $args
            [PimEndpointMailboxList PimEndpointMailboxListLocal PimMailboxList PimMailboxListLocal
                mailbox_list [MailboxList]
                ($crate::mail::mailbox::PimMailboxListParams<'_>)
                ($crate::mail::mailbox::PimMailboxes)]
            [PimEndpointMailboxCreate PimEndpointMailboxCreateLocal PimMailboxCreate PimMailboxCreateLocal
                mailbox_create [MailboxCreate]
                ($crate::mail::mailbox::PimMailboxCreateParams<'_>)
                ($crate::mail::mailbox::PimMailboxCreated)]
            [PimEndpointMailboxRename PimEndpointMailboxRenameLocal PimMailboxRename PimMailboxRenameLocal
                mailbox_rename [MailboxRename]
                ($crate::mail::mailbox::PimMailboxRenameParams<'_>)
                ($crate::mail::mailbox::PimMailboxRenamed)]
            [PimEndpointMailboxDelete PimEndpointMailboxDeleteLocal PimMailboxDelete PimMailboxDeleteLocal
                mailbox_delete [MailboxDelete]
                ($crate::mail::mailbox::PimMailboxDeleteParams<'_>)
                ($crate::mail::mailbox::PimMailboxDeleted)]
            [PimEndpointEnvelopeList PimEndpointEnvelopeListLocal PimEnvelopeList PimEnvelopeListLocal
                envelope_list [EnvelopeList]
                ($crate::mail::envelope::PimEnvelopeListParams<'_>)
                ($crate::mail::envelope::PimEnvelopes)]
            [PimEndpointEnvelopeSearch PimEndpointEnvelopeSearchLocal PimEnvelopeSearch PimEnvelopeSearchLocal
                envelope_search [EnvelopeSearch]
                ($crate::mail::search::PimEnvelopeSearchParams<'_>)
                ($crate::mail::envelope::PimEnvelopes)]
            [PimEndpointMessageGet PimEndpointMessageGetLocal PimMessageGet PimMessageGetLocal
                message_get [MessageRead]
                ($crate::mail::message::PimMessageGetParams<'_>)
                ($crate::mail::message::PimMessage)]
            [PimEndpointSubmit PimEndpointSubmitLocal PimSubmit PimSubmitLocal
                submit [Submit]
                ($crate::mail::message::PimSubmitParams<'_>)
                ($crate::mail::message::PimSubmitOutput)]
            [PimEndpointMessageAdd PimEndpointMessageAddLocal PimMessageAdd PimMessageAddLocal
                message_add [MessageAdd]
                ($crate::mail::message::PimMessageAddParams<'_>)
                ($crate::mail::message::PimMessageAdded)]
            [PimEndpointMessageFile PimEndpointMessageFileLocal PimMessageAdd PimMessageAddLocal
                message_file [MessageFile]
                ($crate::mail::message::PimMessageFileParams<'_>)
                ($crate::mail::message::PimMessageAdded)]
            [PimEndpointMessageCopy PimEndpointMessageCopyLocal PimMessageCopy PimMessageCopyLocal
                message_copy [MessageCopy]
                ($crate::mail::message::PimMessageCopyParams<'_>)
                ($crate::mail::message::PimMessagesDone)]
            [PimEndpointMessageMove PimEndpointMessageMoveLocal PimMessageMove PimMessageMoveLocal
                message_move [MessageMove]
                ($crate::mail::message::PimMessageCopyParams<'_>)
                ($crate::mail::message::PimMessagesDone)]
            [PimEndpointMessageDelete PimEndpointMessageDeleteLocal PimMessageDelete PimMessageDeleteLocal
                message_delete [MessageTrash MessageRemove]
                ($crate::mail::message::PimMessageDeleteParams<'_>)
                (::core::option::Option<$crate::mail::message::PimMessagesDeleted>)]
            [PimEndpointFlagWrite PimEndpointFlagWriteLocal PimFlagWrite PimFlagWriteLocal
                flag_write [FlagsSeen FlagsAnswered FlagsFlagged FlagsDraft FlagsImportant FlagsJunk]
                ($crate::mail::flag::PimFlagWriteParams<'_>)
                ($crate::mail::flag::PimFlagged)]
            [PimEndpointVacationGet PimEndpointVacationGetLocal PimVacationGet PimVacationGetLocal
                vacation_get [Vacation]
                ($crate::mail::vacation::PimVacationGetParams)
                ($crate::mail::vacation::PimVacation)]
            [PimEndpointVacationSet PimEndpointVacationSetLocal PimVacationSet PimVacationSetLocal
                vacation_set [Vacation]
                ($crate::mail::vacation::PimVacationSetParams<'_>)
                ($crate::mail::vacation::PimVacation)]
        }
    };
}
