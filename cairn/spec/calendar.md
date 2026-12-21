---
cairn: spec
capability: calendar
status: current
---

# Calendars

The calendars of an account and the events they hold.

### Requirement: Calendar capabilities

io-pim SHALL declare, in its `calendar` module, `PimCalendarList`, `PimCalendarCreate`, `PimCalendarUpdate`, `PimCalendarDelete`, `PimEventList`, `PimEventGet`, `PimEventAdd`, `PimEventUpdate`, `PimEventDelete` and `PimEventSearch`, each in a `Send` and a local variant over the `collection` types, each refusing with `Unsupported` by default. An event's contents SHALL be an iCalendar. A read SHALL answer the item whatever its kind. An add SHALL take the name of the resource or none, a backend addressing items by a name the client chooses making one up without, another ignoring it. The writes of an event SHALL take `send_updates`, which a binding not declaring `event.update.send-updates` ignores. An event search SHALL take an order (newest first, oldest first, title, relevance) and the zone its days are read in.

#### Scenario: A to-do read
- GIVEN a calendar holding a to-do
- WHEN `event_get` runs with its id
- THEN it answers the to-do, the application saying it is no event

### Requirement: A listing of one kind

`event_list` SHALL take the kind of component it lists, or none for every one, and keep the items of that kind before cutting a page.

#### Scenario: A calendar holding a to-do
- GIVEN a CalDAV calendar holding one VTODO then one VEVENT
- WHEN `event_list` runs for events with a `take` of one
- THEN it lists the VEVENT alone, and `more` is false

#### Scenario: Every kind
- GIVEN the same calendar
- WHEN `event_list` runs without a kind
- THEN it lists both

### Requirement: A page, a window or an event

`event_list` SHALL take one scope: a page, a window or a `UID`, never two. A window SHALL be two instants in UTC, each optional, the end excluded, with the zone the user reads dates and floating times in; it keeps the items with an event starting in it or an occurrence overlapping it. A backend MAY answer items outside of the window or of another `UID`, the caller comparing, except the items it lists without contents and those it lists as errors, which it SHALL compare itself.

#### Scenario: An evening event of the last day
- GIVEN a user in New York listing the events up to 2026-12-21, and one starting that day at 21:00 there
- WHEN `event_list` runs with a window ending on 2026-12-22T05:00:00Z
- THEN the event is listed

### Requirement: A kind read off the lines

io-pim SHALL tell the kind of a calendar resource without parsing it, from the lines opening and closing its components: `pim_component_kind`, that of the first component directly under the calendar other than a time zone; `pim_component_kind_may_hold`, whether one of them is of a kind, also true for contents that do not read as an iCalendar, so that a listing keeps them for the caller to name.

#### Scenario: A resource cut short
- GIVEN a resource whose VTODO is never closed
- WHEN a binding filters it for events
- THEN `pim_component_kind_may_hold` answers true
