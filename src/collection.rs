//! # Collection
//!
//! What the domains of raw items exchange, whatever the items are: the
//! collection ([`PimCollection`]) with its creation, update and
//! deletion; the item ([`PimItem`]) with its listing, search, read, add,
//! update and deletion. The [`contact`](crate::contact) and
//! [`calendar`](crate::calendar) capabilities run on them.
//!
//! A binding carries the contents of an item (a vCard, an iCalendar) as
//! they are, parsing them being the application's. What a backend did
//! beside what was asked comes back as data ([`PimNote`]), the
//! application wording it.

use core::{error::Error, fmt};

use alloc::{boxed::Box, string::String, vec::Vec};

use crate::{calendar::PimEventSummary, contact::PimCardSummary, error::PimError};

/// A collection of items: an address book, a calendar.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimCollection {
    /// The id the backend names it by.
    pub id: String,
    /// The name it shows.
    pub name: String,
    /// What it holds, in words.
    pub description: Option<String>,
    /// Its colour, as the backend spells it.
    pub color: Option<String>,
    /// Whether it is the account's default one.
    pub default: bool,
}

/// What a listing of the collections asks: nothing, every one being
/// listed.
#[derive(Clone, Copy, Debug, Default)]
pub struct PimCollectionListParams;

/// The collections of an account, in the order the backend lists them.
#[derive(Clone, Debug, Default)]
pub struct PimCollections {
    /// The collections.
    pub collections: Vec<PimCollection>,
}

/// What the creation of a collection asks.
#[derive(Clone, Copy, Debug)]
pub struct PimCollectionCreateParams<'a> {
    /// Its id, for a backend taking one, which names it itself without.
    pub id: Option<&'a str>,
    /// Its name.
    pub name: &'a str,
    /// What it holds, in words.
    pub description: Option<&'a str>,
    /// Its colour.
    pub color: Option<&'a str>,
}

/// A collection created.
#[derive(Clone, Debug, Default)]
pub struct PimCollectionCreated {
    /// The id the backend gave it, which may not be the one asked.
    pub id: String,
    /// What the backend did beside.
    pub notes: Vec<PimNote>,
}

/// What the update of a collection asks: each field `None` to keep it,
/// `Some(None)` to clear it.
#[derive(Clone, Copy, Debug)]
pub struct PimCollectionUpdateParams<'a> {
    /// The collection, by id.
    pub id: &'a str,
    /// Its new name, never cleared.
    pub name: Option<&'a str>,
    /// Its new description.
    pub description: Option<Option<&'a str>>,
    /// Its new colour.
    pub color: Option<Option<&'a str>>,
}

/// A collection updated.
#[derive(Clone, Copy, Debug, Default)]
pub struct PimCollectionUpdated;

/// What the deletion of a collection asks.
#[derive(Clone, Copy, Debug)]
pub struct PimCollectionDeleteParams<'a> {
    /// The collection, by id.
    pub id: &'a str,
}

/// A collection deleted, with the items it held.
#[derive(Clone, Copy, Debug, Default)]
pub struct PimCollectionDeleted;

/// An item: a card, a calendar resource.
///
/// One whose body is not local, or could not be read, has no contents; a
/// store then gives what it keeps of it beside the body, as its summary.
/// A search gives the summary beside the contents too, for a caller whose
/// parser refuses them.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimItem {
    /// The id the backend names it by, within its collection.
    pub id: String,
    /// The id of the collection holding it.
    pub collection: String,
    /// The version of its contents, which a write can be gated on, `None`
    /// from a backend versioning none.
    pub etag: Option<String>,
    /// Its bytes, exactly as the backend stores them.
    pub contents: Option<Vec<u8>>,
    /// What a store keeps of it beside its body.
    pub summary: Option<PimItemSummary>,
}

/// What a store keeps of an item beside its body.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PimItemSummary {
    /// Of a card.
    Card(PimCardSummary),
    /// Of an event.
    Event(Box<PimEventSummary>),
}

/// What a listing of items asks: those of `collection` past the first
/// `skip`, `take` at most.
#[derive(Clone, Copy, Debug)]
pub struct PimItemListParams<'a> {
    /// The collection, by id.
    pub collection: &'a str,
    /// The places passed over.
    pub skip: usize,
    /// The places listed at most, every one without it.
    pub take: Option<usize>,
}

/// A listing of items, or a page of one.
///
/// A page is cut over the places of the listing. A backend paging at its
/// server gives an item that could not be read a place: a page may hold
/// fewer items than asked and be followed by another. One reading the
/// whole collection to page it itself names them all with the first page,
/// as any backend does an error of the whole listing.
#[derive(Debug, Default)]
pub struct PimItems {
    /// The items, in the order the backend lists them.
    pub items: Vec<PimItem>,
    /// Whether places follow the page.
    pub more: bool,
    /// The error of each item that could not be read, by id (`None` when
    /// the backend could not name it, or for the listing itself, cut short
    /// by the server), in the order met.
    pub errors: Vec<(Option<String>, PimError)>,
    /// What the backend did beside.
    pub notes: Vec<PimNote>,
}

/// What the read of an item asks.
#[derive(Clone, Copy, Debug)]
pub struct PimItemGetParams<'a> {
    /// The collection, by id.
    pub collection: &'a str,
    /// The item, by id.
    pub id: &'a str,
}

/// An item read, always with its contents: one whose body is not local
/// fails coded
/// [`BodyPending`](crate::error::PimErrorCode::BodyPending).
#[derive(Clone, Debug, Default)]
pub struct PimItemRead {
    /// The item.
    pub item: PimItem,
    /// What the backend did beside.
    pub notes: Vec<PimNote>,
}

/// What the add of an item asks.
#[derive(Clone, Copy, Debug)]
pub struct PimItemAddParams<'a> {
    /// The collection, by id.
    pub collection: &'a str,
    /// The bytes of the item.
    pub contents: &'a [u8],
}

/// An item added.
#[derive(Clone, Debug, Default)]
pub struct PimItemAdded {
    /// The id the backend gave it, its key in a store queueing the add.
    pub id: String,
    /// Its version, when the backend gives it.
    pub etag: Option<String>,
    /// What the backend did beside.
    pub notes: Vec<PimNote>,
}

/// What the update of an item asks: its contents replaced.
#[derive(Clone, Copy, Debug)]
pub struct PimItemUpdateParams<'a> {
    /// The collection, by id.
    pub collection: &'a str,
    /// The item, by id.
    pub id: &'a str,
    /// Its new bytes.
    pub contents: &'a [u8],
    /// The version it must still have, any without one.
    pub if_match: Option<&'a str>,
    /// The bytes `if_match` was read with, when the caller holds them: a
    /// server moving a version by itself is then told from someone else's
    /// change.
    pub read: Option<&'a [u8]>,
}

/// An item updated.
#[derive(Clone, Debug, Default)]
pub struct PimItemUpdated {
    /// Its new version, when the backend gives it.
    pub etag: Option<String>,
    /// What the backend did beside.
    pub notes: Vec<PimNote>,
}

/// What the deletion of an item asks.
#[derive(Clone, Copy, Debug)]
pub struct PimItemDeleteParams<'a> {
    /// The collection, by id.
    pub collection: &'a str,
    /// The item, by id.
    pub id: &'a str,
    /// The version it must still have, any without one.
    pub if_match: Option<&'a str>,
}

/// An item deleted.
#[derive(Clone, Debug, Default)]
pub struct PimItemDeleted {
    /// What the backend did beside.
    pub notes: Vec<PimNote>,
}

/// What a search of items asks: the page after `token` when given, else
/// the page numbered `page`.
#[derive(Clone, Copy, Debug)]
pub struct PimItemSearchParams<'a> {
    /// The query as the user wrote it, in the language of the application;
    /// a clause the backend cannot search fails coded
    /// [`SearchUnsupported`](crate::error::PimErrorCode::SearchUnsupported).
    pub query: &'a str,
    /// The collection searched, by id, every one of the account's without.
    pub collection: Option<&'a str>,
    /// The items per page, every one without a size.
    pub size: Option<usize>,
    /// The page, from 1, read without a token alone.
    pub page: usize,
    /// The token the page before gave; one the backend does not read fails
    /// coded
    /// [`PageTokenInvalid`](crate::error::PimErrorCode::PageTokenInvalid).
    pub token: Option<&'a str>,
}

/// A page of the items a search keeps.
#[derive(Debug, Default)]
pub struct PimItemHits {
    /// The items, in the order asked.
    pub items: Vec<PimItem>,
    /// The number of the page, `None` for one a token reached that has
    /// none.
    pub page: Option<usize>,
    /// The token of the next page, `None` on the last one.
    pub next: Option<String>,
    /// Whether the backend saw every item it searched.
    pub complete: bool,
    /// The error of each item that could not be read, as
    /// [`PimItems::errors`] gives it.
    pub errors: Vec<(Option<String>, PimError)>,
}

/// What a backend did beside what was asked, as data the application
/// words, or ignores.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PimNote {
    /// Left out, the backend having no place for it: a line of the
    /// contents, or lines that go together, joined by a space.
    LeftOut(String),
    /// Left out, too long for the backend: a property, by name.
    TooLong(String),
    /// Kept, the backend refusing to drop it though the new contents do: a
    /// property, by name.
    Kept(String),
    /// The server refused the member of its own format holding what that
    /// format has no place for, and the write went without it.
    MemberRefused {
        /// The member.
        member: String,
        /// What it held, by name, empty when the backend cannot tell.
        lost: Vec<String>,
    },
    /// The server did not keep the colour of a new collection.
    ColorDropped,
    /// Whether the server kept the colour of a new collection could not be
    /// read, for the failure given.
    ColorUnread(String),
    /// The exceptions of the series under this id were skipped, its range
    /// not reading.
    ExceptionsSkipped(String),
    /// A series half created could not be deleted again.
    SeriesLeft {
        /// The id of the series.
        id: String,
        /// Why it is still there.
        error: String,
    },
    /// The writes a store queues do not decode, for the failure given, so
    /// every body was read.
    QueueUnread(String),
    /// Whoever performs a queued write does it in part, as the store words
    /// it.
    Partial(String),
}

/// The origin of a failure carrying what the backend did before it, as
/// [`PimError::noted`] makes it.
#[derive(Debug)]
pub struct PimNoted {
    /// What the backend did.
    pub notes: Vec<PimNote>,
    /// The origin the failure had, if any.
    pub origin: Option<Box<dyn Error + Send + Sync>>,
}

impl fmt::Display for PimNoted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.origin {
            Some(origin) => origin.fmt(f),
            None => f.write_str("failed after changes"),
        }
    }
}

impl Error for PimNoted {}

impl PimError {
    /// This failure carrying `notes`, what the backend did before it,
    /// which [`Self::notes`] reads back: a create leaving a series behind.
    /// It is left as it is without notes.
    pub fn noted(mut self, notes: Vec<PimNote>) -> Self {
        if !notes.is_empty() {
            let origin = self.origin.take();
            self.origin = Some(Box::new(PimNoted { notes, origin }));
        }

        self
    }

    /// What the backend did before this failure.
    pub fn notes(&self) -> &[PimNote] {
        let origin = self.origin.as_ref();
        let noted = origin.and_then(|origin| origin.downcast_ref::<PimNoted>());
        noted.map_or(&[], |noted| &noted.notes)
    }
}

#[cfg(test)]
mod tests {
    use alloc::{string::String, vec};

    use crate::{
        collection::*,
        error::{PimError, PimErrorCode},
    };

    /// A create leaving a series behind says so, through the texts the
    /// binding then wraps it in.
    #[test]
    fn a_failure_carries_what_was_done_before_it() {
        let left = PimNote::SeriesLeft {
            id: String::from("e1"),
            error: String::from("HTTP 500"),
        };
        let err = PimError::new(PimErrorCode::RateLimited, "slow down");
        let err = err.noted(vec![left.clone()]);
        let err = err.wrap(PimErrorCode::RateLimited, "Cannot create the occurrences");

        assert_eq!([left], *err.notes());
        assert_eq!(vec!["slow down"], err.sources);
    }

    #[test]
    fn a_failure_without_notes_keeps_its_origin() {
        let cause = PimError::new(PimErrorCode::Busy, "locked");
        let err = PimError::originated(PimErrorCode::Backend, cause).noted(vec![]);

        assert!(err.notes().is_empty());
        assert!(err.origin.unwrap().is::<PimError>());
    }

    #[test]
    fn notes_keep_the_origin_they_join() {
        let cause = PimError::new(PimErrorCode::Busy, "locked");
        let err = PimError::originated(PimErrorCode::Backend, cause);
        let err = err.noted(vec![PimNote::ColorDropped]);

        let noted = err.origin.unwrap().downcast::<PimNoted>().unwrap();
        assert_eq!(vec![PimNote::ColorDropped], noted.notes);
        assert!(noted.origin.unwrap().is::<PimError>());
    }
}
