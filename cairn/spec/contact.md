---
cairn: spec
capability: contact
status: current
---

# Contacts

The address books of an account and their cards.

### Requirement: Contact capabilities

io-pim SHALL declare, in its `contact` module, `PimAddressbookList`, `PimAddressbookCreate`, `PimAddressbookUpdate`, `PimAddressbookDelete`, `PimCardList`, `PimCardGet`, `PimCardAdd`, `PimCardUpdate`, `PimCardDelete` and `PimCardSearch`, each in a `Send` and a local variant over the `collection` types, each refusing with `Unsupported` by default. A card's contents SHALL be a vCard. A card search SHALL take an order, by title or by relevance, the second for a backend serving `card.search.sort`. The summary of a card SHALL give its `UID`, its full name and its addresses.

#### Scenario: A capability left to its default
- GIVEN a contacts binding implementing `PimCardAdd` empty
- WHEN `card_add` runs on it
- THEN it fails coded `Unsupported`
