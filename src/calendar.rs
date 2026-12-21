//! # Calendar
//!
//! The calendar capabilities: the calendars, listed
//! ([`PimCalendarList`]), created ([`PimCalendarCreate`]), updated
//! ([`PimCalendarUpdate`]) and deleted ([`PimCalendarDelete`]); the
//! events, listed ([`PimEventList`]), read ([`PimEventGet`]), searched
//! ([`PimEventSearch`]), added ([`PimEventAdd`]), updated
//! ([`PimEventUpdate`]) and deleted ([`PimEventDelete`]). They exchange
//! the types of [`collection`](crate::collection), the calendar's own
//! params carrying the shared ones.
//!
//! An item is a calendar object resource (RFC 4791 section 4.1), its
//! contents an iCalendar io-pim does not parse. It may hold a to-do or a
//! journal entry: a listing names the kind it wants
//! ([`PimComponentKind`]), and a read answers any.
//! [`pim_component_kind`] and [`pim_component_kind_may_hold`] tell the
//! kind of a resource off its lines, for a binding filtering by itself.

use alloc::{string::String, vec::Vec};

use chrono::{DateTime, Utc};
use io_free::io::Io;

use crate::{
    collection::{
        PimCollectionCreateParams, PimCollectionCreated, PimCollectionDeleteParams,
        PimCollectionDeleted, PimCollectionListParams, PimCollectionUpdateParams,
        PimCollectionUpdated, PimCollections, PimItemAddParams, PimItemAdded, PimItemDeleteParams,
        PimItemDeleted, PimItemGetParams, PimItemHits, PimItemRead, PimItemSearchParams,
        PimItemUpdateParams, PimItemUpdated, PimItems,
    },
    error::{PimError, PimErrorCode, Result},
};

pim_capability! {
    /// The calendars of an account, unsupported by default.
    PimCalendarList, PimCalendarListLocal {
        /// Lists the calendars.
        fn calendar_list(PimCollectionListParams) -> PimCollections = "calendar list";
    }
}

pim_capability! {
    /// The creation of a calendar, unsupported by default.
    PimCalendarCreate, PimCalendarCreateLocal {
        /// Creates a calendar.
        fn calendar_create(PimCollectionCreateParams<'_>) -> PimCollectionCreated
            = "calendar create";
    }
}

pim_capability! {
    /// The update of what a calendar shows, unsupported by default.
    PimCalendarUpdate, PimCalendarUpdateLocal {
        /// Updates a calendar.
        fn calendar_update(PimCollectionUpdateParams<'_>) -> PimCollectionUpdated
            = "calendar update";
    }
}

pim_capability! {
    /// The deletion of a calendar and its items, unsupported by default.
    PimCalendarDelete, PimCalendarDeleteLocal {
        /// Deletes a calendar.
        fn calendar_delete(PimCollectionDeleteParams<'_>) -> PimCollectionDeleted
            = "calendar delete";
    }
}

pim_capability! {
    /// The items of a calendar, unsupported by default.
    PimEventList, PimEventListLocal {
        /// Lists the items of a calendar.
        fn event_list(PimEventListParams<'_>) -> PimItems = "event list";
    }
}

/// What a listing of events asks: the items of `calendar` holding a
/// component of `kind`, those of `scope`.
#[derive(Clone, Copy, Debug)]
pub struct PimEventListParams<'a> {
    /// The calendar, by id.
    pub calendar: &'a str,
    /// The kind of component listed, any without one. It is read before a
    /// page is cut, so that a page counts items of that kind alone; an
    /// item whose contents do not read is kept, for the caller to name.
    pub kind: Option<PimComponentKind>,
    /// Which of them.
    pub scope: PimEventScope<'a>,
}

/// The items a listing of events asks for: a page, or a window of time,
/// or an event, never several at once.
#[derive(Clone, Copy, Debug)]
pub enum PimEventScope<'a> {
    /// Those past the first `skip` places, `take` places at most, as
    /// [`PimItemListParams`](crate::collection::PimItemListParams) reads
    /// them.
    Page {
        /// The places passed over.
        skip: usize,
        /// The places listed at most, every one without it.
        take: Option<usize>,
    },
    /// Those of a window of time.
    Window(PimEventWindow<'a>),
    /// Those that may hold the event of this `UID`. It is a hint: a
    /// backend may answer more, up to every item, the caller comparing.
    Uid(&'a str),
}

/// A window of time: the items with an event starting in it, or an
/// occurrence overlapping it.
///
/// A backend may answer items outside of it, the caller expanding and
/// comparing the events, except those it lists without contents, which no
/// caller can compare, and those it lists as errors.
#[derive(Clone, Copy, Debug, Default)]
pub struct PimEventWindow<'a> {
    /// Its first instant, unbounded without one.
    pub start: Option<DateTime<Utc>>,
    /// The instant it stops before, unbounded without one.
    pub end: Option<DateTime<Utc>>,
    /// The IANA name of the zone the user reads dates and floating times
    /// in, UTC without one, for a backend comparing them itself.
    pub zone: Option<&'a str>,
}

/// The kind of a component of a calendar.
///
/// Refs: <https://datatracker.ietf.org/doc/html/rfc5545#section-3.6>
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PimComponentKind {
    /// An event, `VEVENT`.
    Event,
    /// A to-do, `VTODO`.
    Todo,
    /// A journal entry, `VJOURNAL`.
    Journal,
    /// Any other, such as `VFREEBUSY`.
    Other,
}

pim_capability! {
    /// The read of an item of a calendar, whatever its kind, unsupported
    /// by default.
    PimEventGet, PimEventGetLocal {
        /// Reads an item.
        fn event_get(PimItemGetParams<'_>) -> PimItemRead = "event get";
    }
}

pim_capability! {
    /// The add of an event, unsupported by default.
    PimEventAdd, PimEventAddLocal {
        /// Adds an event to a calendar.
        fn event_add(PimEventAddParams<'_>) -> PimItemAdded = "event add";
    }
}

/// What the add of an event asks. The ask for an online meeting is in the
/// contents (`X-PIMDIR-ONLINE-MEETING:TRUE`), for a backend serving
/// `event.add.online-meeting`.
#[derive(Clone, Copy, Debug)]
pub struct PimEventAddParams<'a> {
    /// The calendar and the contents.
    pub item: PimItemAddParams<'a>,
    /// The name of the resource created, for a backend addressing items by
    /// a name the client chooses (CalDAV), which makes one up without.
    pub name: Option<&'a str>,
    /// Whom the server mails, its own choice without; read by a backend
    /// serving `event.update.send-updates` alone.
    pub send_updates: Option<PimSendUpdates>,
}

pim_capability! {
    /// The update of an event, unsupported by default.
    PimEventUpdate, PimEventUpdateLocal {
        /// Replaces the contents of an event.
        fn event_update(PimEventUpdateParams<'_>) -> PimItemUpdated = "event update";
    }
}

/// What the update of an event asks.
#[derive(Clone, Copy, Debug)]
pub struct PimEventUpdateParams<'a> {
    /// The event, its new contents and the version it must have.
    pub item: PimItemUpdateParams<'a>,
    /// Whom the server mails, as [`PimEventAddParams::send_updates`] says.
    pub send_updates: Option<PimSendUpdates>,
}

pim_capability! {
    /// The deletion of an event, unsupported by default.
    PimEventDelete, PimEventDeleteLocal {
        /// Deletes an event.
        fn event_delete(PimEventDeleteParams<'_>) -> PimItemDeleted = "event delete";
    }
}

/// What the deletion of an event asks.
#[derive(Clone, Copy, Debug)]
pub struct PimEventDeleteParams<'a> {
    /// The event and the version it must have.
    pub item: PimItemDeleteParams<'a>,
    /// Whom the server mails, as [`PimEventAddParams::send_updates`] says.
    pub send_updates: Option<PimSendUpdates>,
}

/// The guests a server mails about a write.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PimSendUpdates {
    /// Every guest.
    All,
    /// The guests outside the server's own calendars.
    ExternalOnly,
    /// Nobody.
    None,
}

pim_capability! {
    /// The search of the events of a calendar, or of every one,
    /// unsupported by default.
    PimEventSearch, PimEventSearchLocal {
        /// Searches a page of events.
        fn event_search(PimEventSearchParams<'_>) -> PimItemHits = "event search";
    }
}

/// What an event search asks.
#[derive(Clone, Copy, Debug)]
pub struct PimEventSearchParams<'a> {
    /// The query, its scope and its page.
    pub search: PimItemSearchParams<'a>,
    /// The order of the events.
    pub sort: PimEventSearchSort,
    /// The IANA name of the zone the days of the query are read in, UTC
    /// without one.
    pub zone: Option<&'a str>,
}

/// The order of an event search, a series standing at its first
/// occurrence.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PimEventSearchSort {
    /// The latest first.
    #[default]
    NewestFirst,
    /// The earliest first.
    OldestFirst,
    /// By summary, A to Z.
    Title,
    /// The best match first.
    Relevance,
}

/// What a store keeps of an event beside its body: its master when it is a
/// series, which its occurrences cannot be told from.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimEventSummary {
    /// The `UID`, as written.
    pub uid: Option<String>,
    /// The `SUMMARY`, empty when the event has none.
    pub summary: String,
    /// The `LOCATION`.
    pub location: Option<String>,
    /// The `DTSTART`.
    pub start: Option<PimEventTime>,
    /// The value of the `DTEND`, as written, in the form of the start.
    pub end: Option<String>,
    /// Whether it is a series.
    pub recurring: bool,
    /// The `ORGANIZER`.
    pub organizer: Option<PimEventPerson>,
}

/// A time of an event, as its iCalendar writes it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimEventTime {
    /// The value: `20261221`, `20261221T090000Z`.
    pub value: String,
    /// The `TZID` it is local to.
    pub zone: Option<String>,
    /// Whether it is a date, without a time.
    pub date: bool,
}

/// A person an event names.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimEventPerson {
    /// The address, `mailto:` removed.
    pub email: String,
    /// The name.
    pub name: Option<String>,
}

/// The kind of the calendar resource `contents`: that of its first
/// component other than a time zone, `None` when it holds none or does not
/// read as an iCalendar.
///
/// Only the lines opening and closing a component are read, nothing of
/// what they hold.
pub fn pim_component_kind(contents: &[u8]) -> Option<PimComponentKind> {
    component_kinds(contents)?.first().copied()
}

/// Whether the calendar resource `contents` holds a component of `kind`,
/// among several maybe, or does not read as an iCalendar: a listing keeps
/// it then, for the caller to name what it could not read.
pub fn pim_component_kind_may_hold(contents: &[u8], kind: PimComponentKind) -> bool {
    component_kinds(contents).is_none_or(|kinds| kinds.contains(&kind))
}

/// The kinds of the components of `contents` directly under its calendars,
/// time zones left out; `None` without a calendar, or when a component is
/// not closed by its own name.
fn component_kinds(contents: &[u8]) -> Option<Vec<PimComponentKind>> {
    let mut open: Vec<&[u8]> = Vec::new();
    let mut kinds = Vec::new();
    let mut calendar = false;

    for line in contents.split(|byte| *byte == b'\n') {
        let Some(colon) = line.iter().position(|byte| *byte == b':') else {
            continue;
        };
        let (property, name) = (&line[..colon], line[colon + 1..].trim_ascii());

        if property.eq_ignore_ascii_case(b"END") {
            let opened = open.pop()?;
            if !opened.eq_ignore_ascii_case(name) {
                return None;
            }
        }

        if !property.eq_ignore_ascii_case(b"BEGIN") {
            continue;
        }

        match open.as_slice() {
            [] if name.eq_ignore_ascii_case(b"VCALENDAR") => calendar = true,
            [] => return None,
            [_] if !name.eq_ignore_ascii_case(b"VTIMEZONE") => kinds.push(component_kind(name)),
            _ => {}
        }
        open.push(name);
    }

    (calendar && open.is_empty()).then_some(kinds)
}

/// The kind a component of this name is of.
fn component_kind(name: &[u8]) -> PimComponentKind {
    let is = |known: &[u8]| name.eq_ignore_ascii_case(known);
    match () {
        _ if is(b"VEVENT") => PimComponentKind::Event,
        _ if is(b"VTODO") => PimComponentKind::Todo,
        _ if is(b"VJOURNAL") => PimComponentKind::Journal,
        _ => PimComponentKind::Other,
    }
}

#[cfg(test)]
mod tests {
    use alloc::{string::String, vec::Vec};

    use crate::calendar::*;

    /// An iCalendar of the components `names`, each holding `lines`.
    fn calendar(names: &[&str], lines: &str) -> Vec<u8> {
        let mut text = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n");
        for name in names {
            text.push_str(&alloc::format!("BEGIN:{name}\r\n{lines}END:{name}\r\n"));
        }
        text.push_str("END:VCALENDAR\r\n");
        text.into_bytes()
    }

    #[test]
    fn the_kind_is_the_first_component_past_the_time_zones() {
        let zone = "BEGIN:STANDARD\r\nTZOFFSETTO:+0100\r\nEND:STANDARD\r\n";
        let todo = calendar(&["VTIMEZONE", "VTODO"], zone);
        assert_eq!(Some(PimComponentKind::Todo), pim_component_kind(&todo));
        let busy = calendar(&["VFREEBUSY"], "");
        assert_eq!(Some(PimComponentKind::Other), pim_component_kind(&busy));
        let event = b"begin:vcalendar\nbegin:vevent\nend:vevent\nend:vcalendar";
        assert_eq!(Some(PimComponentKind::Event), pim_component_kind(event));
        assert_eq!(None, pim_component_kind(&calendar(&["VTIMEZONE"], "")));
    }

    /// An alarm nested in a to-do, and a folded description spelling the
    /// opening of an event, open no component of the calendar.
    #[test]
    fn what_a_component_holds_is_not_its_kind() {
        let lines = "BEGIN:VEVENT\r\nEND:VEVENT\r\nDESCRIPTION:see\r\n BEGIN:VEVENT\r\n";
        let todo = calendar(&["VTODO"], lines);
        assert_eq!(Some(PimComponentKind::Todo), pim_component_kind(&todo));
        let event = PimComponentKind::Event;
        assert!(!pim_component_kind_may_hold(&todo, event));
    }

    #[test]
    fn a_resource_holding_several_kinds_is_kept_for_each() {
        let mixed = calendar(&["VTODO", "VEVENT"], "");
        assert!(pim_component_kind_may_hold(&mixed, PimComponentKind::Event));
        assert!(pim_component_kind_may_hold(&mixed, PimComponentKind::Todo));
        let journal = PimComponentKind::Journal;
        assert!(!pim_component_kind_may_hold(&mixed, journal));
    }

    /// Kept whatever the kind, so that the listing names it.
    #[test]
    fn a_resource_that_does_not_read_may_hold_any_kind() {
        let cut = b"BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nSUMMARY:cut".as_slice();
        let crossed = b"BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nEND:VCALENDAR\r\n".as_slice();
        for contents in [b"".as_slice(), b"not a calendar", cut, crossed] {
            assert_eq!(None, pim_component_kind(contents));
            let event = PimComponentKind::Event;
            assert!(pim_component_kind_may_hold(contents, event));
        }
    }
}
