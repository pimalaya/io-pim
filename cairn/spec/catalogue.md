---
cairn: spec
capability: catalogue
status: current
---

# Catalogue

The capabilities an application asks of its backends, named as pimdir names them, and the one trait a backend implements to serve them.

### Requirement: A catalogue of capabilities

io-pim SHALL name each capability as a `const` string pimdir STORAGE.md Annex B defines, and SHALL expose one trait `Pim` holding a method per capability, every method defaulting to `PimError::Unsupported` having done nothing the request asked. No method SHALL name a protocol, a session or an io-free `Io`. Generated code SHALL call every method by its full path.

#### Scenario: A capability added
- GIVEN a backend implementing `Pim` before a capability was added, and an application with a trait of its own holding a method of the new name
- WHEN io-pim adds the capability in a 0.1.z release
- THEN both compile unchanged, and the backend answers the new capability `Unsupported`

### Requirement: A backend states what it implements

A backend written through `pim_impl!` SHALL state, through `capabilities()`, exactly the capabilities the macro lists: each mapped to a function of the backend, or, listed without one, stated only, as a capability served through another method's params (`mail_submit_copy` through `mail_submit`). The macro checks no mapping: listing a capability the backend does not serve is the author's error.

#### Scenario: SMTP states submission only
- GIVEN io-smtp's backend mapping `mail_submit` only
- WHEN an application reads its capabilities
- THEN it gets `["mail.submit"]`, and `mail_message_add` answers `Unsupported`

### Requirement: Params borrowing what they carry

The params type of every method of the catalogue SHALL take exactly one lifetime, that of the data it borrows. The catalogue SHALL name each params type without it, `Pim`, `pim_impl!` and `pim_backend!` writing it themselves. A backend keeping something of the params past the call SHALL copy it.

#### Scenario: A backend recording what it served
- GIVEN a backend keeping the submissions it served
- WHEN it is handed the params of one
- THEN it copies the fields it keeps, the params ending with the call
