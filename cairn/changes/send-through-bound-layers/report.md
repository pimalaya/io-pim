---
cairn: change
id: send-through-bound-layers
part: report
---

# Report, 2026-12-04

## Answers

1. The domain loop runs over a real protocol and a real host. `pim_mail_bound` is a pump inside an `async fn`, the layer pattern io-free already tests (tests/layers.rs). io-smtp's coroutines ran unchanged as a layer, against a loopback server, through pimalaya-stream's `NetHost`.
2. A registry of function pointers carries the binding. The pointers are monomorphised on the application's transport vocabulary, so the application has no match on backends. Its only matches are on request kinds: the transport arms in its host, and `pim_mail_bound`'s two arms, written once in io-pim.
3. The test's application side is about 115 lines:
   - the vocabulary, 6 lines;
   - the registry, 35 lines;
   - the run loop, 25 lines;
   - the network answers, 35 lines (they belong in pimalaya-stream as `NetHost::answer`);
   - one call per send.

   The layers (SMTP, sendmail, the fakes) take about 170 lines, which protocol crates would provide.

## Tests

tests/send.rs, 8 tests, all passing:
- SMTP over loopback, then the copy added;
- sendmail with the envelope;
- a backend filing its own copy;
- fallback on `Unsupported`;
- no fallback after a failure;
- a failed copy after a send;
- nothing serving;
- refused bindings.

Mutation check: `pim_bound_ask` falling back on any error fails two tests.

## Open points

- **No state per endpoint.** A layer is a function pointer with the endpoint string, so every request opens its own session. A JMAP endpoint bound to both `mail.submit` and `mail.message.add` would open two sessions. Sessions, resolved credentials and server capabilities need a place keyed by endpoint.
- **Endpoints are strings.** Real configuration (credentials, TLS, proxy) does not fit in a URI. A typed configuration per backend makes the registry generic over the application's configuration, or puts it behind the transport.
- **Not `Send`.** `PimFuture` is not `Send`, so a host spawning on a multi-threaded runtime needs a `Send` twin.
- **One allocation per request** for the boxed layer future.
- **sendmail has no crate home.** Its layer is one `ProcessExec`, kept in the test for now.
