---
cairn: tasks
change: borrow-the-message
---

- [x] Prototype over the four repositories, report to the owner (2026-12-06)
- [x] Owner: accepted (2026-12-06)
- [x] Test seen failing on the previous code: `a_send_hands_each_backend_the_bytes_of_the_caller` (tests/send.rs)
- [x] The three params types borrow the message
- [x] `pim_mail_send` clones no message
- [x] The catalogue and its macros write the lifetime of the params
- [x] Tests of the catalogue and of the send keep what they record in types of their own
- [x] Spec folded (mail, catalogue), log written
- [x] Gate: fmt, clippy on all targets with and without `std`, tests with and without `std`
