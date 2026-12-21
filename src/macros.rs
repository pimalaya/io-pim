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
/// after `$args`: per capability, its domain, the endpoint trait and its
/// local variant, the capability trait and its local variant, the method, the
/// capabilities routing it (the first naming its override), the params
/// and the output.
#[doc(hidden)]
#[macro_export]
macro_rules! __pim_capabilities {
    ($callback:ident $args:tt) => {
        $crate::$callback! {
            $args
            [mail PimEndpointMailboxList PimEndpointMailboxListLocal PimMailboxList PimMailboxListLocal
                mailbox_list [MailboxList]
                ($crate::mail::mailbox::PimMailboxListParams<'_>)
                ($crate::mail::mailbox::PimMailboxes)]
            [mail PimEndpointMailboxCreate PimEndpointMailboxCreateLocal PimMailboxCreate PimMailboxCreateLocal
                mailbox_create [MailboxCreate]
                ($crate::mail::mailbox::PimMailboxCreateParams<'_>)
                ($crate::mail::mailbox::PimMailboxCreated)]
            [mail PimEndpointMailboxRename PimEndpointMailboxRenameLocal PimMailboxRename PimMailboxRenameLocal
                mailbox_rename [MailboxRename]
                ($crate::mail::mailbox::PimMailboxRenameParams<'_>)
                ($crate::mail::mailbox::PimMailboxRenamed)]
            [mail PimEndpointMailboxDelete PimEndpointMailboxDeleteLocal PimMailboxDelete PimMailboxDeleteLocal
                mailbox_delete [MailboxDelete]
                ($crate::mail::mailbox::PimMailboxDeleteParams<'_>)
                ($crate::mail::mailbox::PimMailboxDeleted)]
            [mail PimEndpointEnvelopeList PimEndpointEnvelopeListLocal PimEnvelopeList PimEnvelopeListLocal
                envelope_list [EnvelopeList]
                ($crate::mail::envelope::PimEnvelopeListParams<'_>)
                ($crate::mail::envelope::PimEnvelopes)]
            [mail PimEndpointEnvelopeSearch PimEndpointEnvelopeSearchLocal PimEnvelopeSearch PimEnvelopeSearchLocal
                envelope_search [EnvelopeSearch]
                ($crate::mail::search::PimEnvelopeSearchParams<'_>)
                ($crate::mail::envelope::PimEnvelopes)]
            [mail PimEndpointMessageGet PimEndpointMessageGetLocal PimMessageGet PimMessageGetLocal
                message_get [MessageRead]
                ($crate::mail::message::PimMessageGetParams<'_>)
                ($crate::mail::message::PimMessage)]
            [mail PimEndpointSubmit PimEndpointSubmitLocal PimSubmit PimSubmitLocal
                submit [Submit]
                ($crate::mail::message::PimSubmitParams<'_>)
                ($crate::mail::message::PimSubmitOutput)]
            [mail PimEndpointMessageAdd PimEndpointMessageAddLocal PimMessageAdd PimMessageAddLocal
                message_add [MessageAdd]
                ($crate::mail::message::PimMessageAddParams<'_>)
                ($crate::mail::message::PimMessageAdded)]
            [mail PimEndpointMessageFile PimEndpointMessageFileLocal PimMessageAdd PimMessageAddLocal
                message_file [MessageFile]
                ($crate::mail::message::PimMessageFileParams<'_>)
                ($crate::mail::message::PimMessageAdded)]
            [mail PimEndpointMessageCopy PimEndpointMessageCopyLocal PimMessageCopy PimMessageCopyLocal
                message_copy [MessageCopy]
                ($crate::mail::message::PimMessageCopyParams<'_>)
                ($crate::mail::message::PimMessagesDone)]
            [mail PimEndpointMessageMove PimEndpointMessageMoveLocal PimMessageMove PimMessageMoveLocal
                message_move [MessageMove]
                ($crate::mail::message::PimMessageCopyParams<'_>)
                ($crate::mail::message::PimMessagesDone)]
            [mail PimEndpointMessageDelete PimEndpointMessageDeleteLocal PimMessageDelete PimMessageDeleteLocal
                message_delete [MessageTrash MessageRemove]
                ($crate::mail::message::PimMessageDeleteParams<'_>)
                (::core::option::Option<$crate::mail::message::PimMessagesDeleted>)]
            [mail PimEndpointFlagWrite PimEndpointFlagWriteLocal PimFlagWrite PimFlagWriteLocal
                flag_write [FlagsSeen FlagsAnswered FlagsFlagged FlagsDraft FlagsImportant FlagsJunk]
                ($crate::mail::flag::PimFlagWriteParams<'_>)
                ($crate::mail::flag::PimFlagged)]
            [mail PimEndpointVacationGet PimEndpointVacationGetLocal PimVacationGet PimVacationGetLocal
                vacation_get [Vacation]
                ($crate::mail::vacation::PimVacationGetParams)
                ($crate::mail::vacation::PimVacation)]
            [mail PimEndpointVacationSet PimEndpointVacationSetLocal PimVacationSet PimVacationSetLocal
                vacation_set [Vacation]
                ($crate::mail::vacation::PimVacationSetParams<'_>)
                ($crate::mail::vacation::PimVacation)]
            [contact PimEndpointAddressbookList PimEndpointAddressbookListLocal PimAddressbookList PimAddressbookListLocal
                addressbook_list [AddressbookList]
                ($crate::collection::PimCollectionListParams)
                ($crate::collection::PimCollections)]
            [contact PimEndpointAddressbookCreate PimEndpointAddressbookCreateLocal PimAddressbookCreate PimAddressbookCreateLocal
                addressbook_create [AddressbookCreate]
                ($crate::collection::PimCollectionCreateParams<'_>)
                ($crate::collection::PimCollectionCreated)]
            [contact PimEndpointAddressbookUpdate PimEndpointAddressbookUpdateLocal PimAddressbookUpdate PimAddressbookUpdateLocal
                addressbook_update [AddressbookUpdate]
                ($crate::collection::PimCollectionUpdateParams<'_>)
                ($crate::collection::PimCollectionUpdated)]
            [contact PimEndpointAddressbookDelete PimEndpointAddressbookDeleteLocal PimAddressbookDelete PimAddressbookDeleteLocal
                addressbook_delete [AddressbookDelete]
                ($crate::collection::PimCollectionDeleteParams<'_>)
                ($crate::collection::PimCollectionDeleted)]
            [contact PimEndpointCardList PimEndpointCardListLocal PimCardList PimCardListLocal
                card_list [CardList]
                ($crate::collection::PimItemListParams<'_>)
                ($crate::collection::PimItems)]
            [contact PimEndpointCardGet PimEndpointCardGetLocal PimCardGet PimCardGetLocal
                card_get [CardRead]
                ($crate::collection::PimItemGetParams<'_>)
                ($crate::collection::PimItemRead)]
            [contact PimEndpointCardAdd PimEndpointCardAddLocal PimCardAdd PimCardAddLocal
                card_add [CardAdd]
                ($crate::collection::PimItemAddParams<'_>)
                ($crate::collection::PimItemAdded)]
            [contact PimEndpointCardUpdate PimEndpointCardUpdateLocal PimCardUpdate PimCardUpdateLocal
                card_update [CardUpdate]
                ($crate::collection::PimItemUpdateParams<'_>)
                ($crate::collection::PimItemUpdated)]
            [contact PimEndpointCardDelete PimEndpointCardDeleteLocal PimCardDelete PimCardDeleteLocal
                card_delete [CardDelete]
                ($crate::collection::PimItemDeleteParams<'_>)
                ($crate::collection::PimItemDeleted)]
            [contact PimEndpointCardSearch PimEndpointCardSearchLocal PimCardSearch PimCardSearchLocal
                card_search [CardSearch]
                ($crate::contact::PimCardSearchParams<'_>)
                ($crate::collection::PimItemHits)]
            [calendar PimEndpointCalendarList PimEndpointCalendarListLocal PimCalendarList PimCalendarListLocal
                calendar_list [CalendarList]
                ($crate::collection::PimCollectionListParams)
                ($crate::collection::PimCollections)]
            [calendar PimEndpointCalendarCreate PimEndpointCalendarCreateLocal PimCalendarCreate PimCalendarCreateLocal
                calendar_create [CalendarCreate]
                ($crate::collection::PimCollectionCreateParams<'_>)
                ($crate::collection::PimCollectionCreated)]
            [calendar PimEndpointCalendarUpdate PimEndpointCalendarUpdateLocal PimCalendarUpdate PimCalendarUpdateLocal
                calendar_update [CalendarUpdate]
                ($crate::collection::PimCollectionUpdateParams<'_>)
                ($crate::collection::PimCollectionUpdated)]
            [calendar PimEndpointCalendarDelete PimEndpointCalendarDeleteLocal PimCalendarDelete PimCalendarDeleteLocal
                calendar_delete [CalendarDelete]
                ($crate::collection::PimCollectionDeleteParams<'_>)
                ($crate::collection::PimCollectionDeleted)]
            [calendar PimEndpointEventList PimEndpointEventListLocal PimEventList PimEventListLocal
                event_list [EventList]
                ($crate::calendar::PimEventListParams<'_>)
                ($crate::collection::PimItems)]
            [calendar PimEndpointEventGet PimEndpointEventGetLocal PimEventGet PimEventGetLocal
                event_get [EventRead]
                ($crate::collection::PimItemGetParams<'_>)
                ($crate::collection::PimItemRead)]
            [calendar PimEndpointEventAdd PimEndpointEventAddLocal PimEventAdd PimEventAddLocal
                event_add [EventAdd]
                ($crate::calendar::PimEventAddParams<'_>)
                ($crate::collection::PimItemAdded)]
            [calendar PimEndpointEventUpdate PimEndpointEventUpdateLocal PimEventUpdate PimEventUpdateLocal
                event_update [EventUpdate]
                ($crate::calendar::PimEventUpdateParams<'_>)
                ($crate::collection::PimItemUpdated)]
            [calendar PimEndpointEventDelete PimEndpointEventDeleteLocal PimEventDelete PimEventDeleteLocal
                event_delete [EventDelete]
                ($crate::calendar::PimEventDeleteParams<'_>)
                ($crate::collection::PimItemDeleted)]
            [calendar PimEndpointEventSearch PimEndpointEventSearchLocal PimEventSearch PimEventSearchLocal
                event_search [EventSearch]
                ($crate::calendar::PimEventSearchParams<'_>)
                ($crate::collection::PimItemHits)]
        }
    };
}
