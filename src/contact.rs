//! # Contact
//!
//! The contact capabilities: the address books, listed
//! ([`PimAddressbookList`]), created ([`PimAddressbookCreate`]), updated
//! ([`PimAddressbookUpdate`]) and deleted ([`PimAddressbookDelete`]); the
//! cards, listed ([`PimCardList`]), read ([`PimCardGet`]), searched
//! ([`PimCardSearch`]), added ([`PimCardAdd`]), updated
//! ([`PimCardUpdate`]) and deleted ([`PimCardDelete`]). They exchange the
//! types of [`collection`](crate::collection), a card being an item whose
//! contents are a vCard, which io-pim does not parse.

use alloc::{string::String, vec::Vec};

use io_free::io::Io;

use crate::{
    collection::{
        PimCollectionCreateParams, PimCollectionCreated, PimCollectionDeleteParams,
        PimCollectionDeleted, PimCollectionListParams, PimCollectionUpdateParams,
        PimCollectionUpdated, PimCollections, PimItemAddParams, PimItemAdded, PimItemDeleteParams,
        PimItemDeleted, PimItemGetParams, PimItemHits, PimItemListParams, PimItemRead,
        PimItemSearchParams, PimItemUpdateParams, PimItemUpdated, PimItems,
    },
    error::{PimError, PimErrorCode, Result},
};

pim_capability! {
    /// The address books of an account, unsupported by default.
    PimAddressbookList, PimAddressbookListLocal {
        /// Lists the address books.
        fn addressbook_list(PimCollectionListParams) -> PimCollections = "addressbook list";
    }
}

pim_capability! {
    /// The creation of an address book, unsupported by default.
    PimAddressbookCreate, PimAddressbookCreateLocal {
        /// Creates an address book.
        fn addressbook_create(PimCollectionCreateParams<'_>) -> PimCollectionCreated
            = "addressbook create";
    }
}

pim_capability! {
    /// The update of what an address book shows, unsupported by default.
    PimAddressbookUpdate, PimAddressbookUpdateLocal {
        /// Updates an address book.
        fn addressbook_update(PimCollectionUpdateParams<'_>) -> PimCollectionUpdated
            = "addressbook update";
    }
}

pim_capability! {
    /// The deletion of an address book and its cards, unsupported by
    /// default.
    PimAddressbookDelete, PimAddressbookDeleteLocal {
        /// Deletes an address book.
        fn addressbook_delete(PimCollectionDeleteParams<'_>) -> PimCollectionDeleted
            = "addressbook delete";
    }
}

pim_capability! {
    /// The cards of an address book, unsupported by default.
    PimCardList, PimCardListLocal {
        /// Lists a page of cards.
        fn card_list(PimItemListParams<'_>) -> PimItems = "card list";
    }
}

pim_capability! {
    /// The read of a card, unsupported by default.
    PimCardGet, PimCardGetLocal {
        /// Reads a card.
        fn card_get(PimItemGetParams<'_>) -> PimItemRead = "card get";
    }
}

pim_capability! {
    /// The add of a card, unsupported by default.
    PimCardAdd, PimCardAddLocal {
        /// Adds a card to an address book.
        fn card_add(PimItemAddParams<'_>) -> PimItemAdded = "card add";
    }
}

pim_capability! {
    /// The update of a card, unsupported by default.
    PimCardUpdate, PimCardUpdateLocal {
        /// Replaces the contents of a card.
        fn card_update(PimItemUpdateParams<'_>) -> PimItemUpdated = "card update";
    }
}

pim_capability! {
    /// The deletion of a card, unsupported by default.
    PimCardDelete, PimCardDeleteLocal {
        /// Deletes a card.
        fn card_delete(PimItemDeleteParams<'_>) -> PimItemDeleted = "card delete";
    }
}

pim_capability! {
    /// The search of the cards of an address book, or of every one,
    /// unsupported by default.
    PimCardSearch, PimCardSearchLocal {
        /// Searches a page of cards.
        fn card_search(PimCardSearchParams<'_>) -> PimItemHits = "card search";
    }
}

/// What a card search asks.
#[derive(Clone, Copy, Debug)]
pub struct PimCardSearchParams<'a> {
    /// The query, its scope and its page.
    pub search: PimItemSearchParams<'a>,
    /// The order of the cards.
    pub sort: PimCardSearchSort,
}

/// The order of a card search.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PimCardSearchSort {
    /// By full name, A to Z.
    #[default]
    Title,
    /// The best match first, for a backend serving `card.search.sort`.
    Relevance,
}

/// What a store keeps of a card beside its body.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimCardSummary {
    /// The `UID`, as written.
    pub uid: Option<String>,
    /// The `FN`, empty when the card has none.
    pub full_name: String,
    /// The address of every `EMAIL`, in the order of the card.
    pub emails: Vec<String>,
}
