---
cairn: change
id: two-level-tests
status: active
created: 2026-12-14
---

# Tests on two levels (GUIDELINES tests-002)

## Why

GUIDELINES tests-002 and the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) leave a crate two levels of tests: unit tests in src/, no network, a coroutine driven by hand; integration tests in tests/, production code through the public interface against real implementations. This proposal is the inventory; it changes no code.

io-env holds one request only: no host, no I/O. Its integration level lives in io-env-std, whose tests read the process's real variables. The tests of tests/env.rs drive a `Pump` by hand, each yield answered in process from a table (`host`, `lookup`): hand drivers, not fakes. Their place is the family's open question Q6.

## Summary

Pure unit tests in src/: 0.

Classified: 7 tests, all in tests/.

| Category | Count | Where |
| --- | --- | --- |
| D, duplicate | 1 | env.rs 1 |
| U, unit | 1 | readme.rs 1 |
| H, hand driver in tests/ | 5 | env.rs 5 |
| F, fake module | 0 | |
| C, O, P, G | 0 | |
| I, integration | 0 | |
| K, keep otherwise | 0 | |

Per test binary today (test attributes counted, no build): lib 0, env 6, readme 1. After, Q6 answered "stay": lib 1, env 5, readme gone. Q6 answered "move": lib 6, the env and readme binaries gone.

## Tables

### tests/env.rs

The driver is `host` (lines 59-85) with `lookup` (lines 49-57): 37 lines, a `Pump` over `Host` resumed by the test, failures answered through `Answer::fail`.

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| the_variable_asked_reaches_the_host_and_its_value_the_coroutine | H | `env_get` over `Host`, answered by `host`. | Q6 |
| an_unset_variable_is_no_error | D | io-env makes no decision on the value: an unset variable is the host's `Ok(None)` passed up, the same path as the test above. the_request_forwards_through_a_layer asserts `unset == Ok(None)` as well; io-env-std's a_variable_reads_as_the_process_has_it pins the real behaviour. | delete |
| a_value_not_unicode_reaches_the_coroutine_as_its_error | H | The `Answer::fail` path (`Fallible`), and `EnvGetError`'s message and source. | Q6 |
| a_request_alone_is_its_own_vocabulary | H | `EnvGet` as its own vocabulary, an inline `Pump` loop. | Q6 |
| the_request_forwards_through_a_layer | H | The `counter` layer (lines 128-149) forwarding `EnvGet` by `EnvGet::forward`, under `host`. | Q6 |
| the_vocabulary_forwards_the_request | H | The vocabulary's own `forward`, an inline relay under `host`. | Q6 |

### tests/readme.rs

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| readme_shows_the_hello_example | U | A text check of README.md against examples/hello.rs, no I/O. | src/lib.rs test module; family question Q2 |

## Test-only code

Production code: none. No `#[cfg(test)]` item, no test-only constructor or constant in src/lib.rs.

Fakes in tests/: none. `host` is a hand driver; `counter` and the inline relay are layers, the code under test.

## Integration gaps

None in this crate: it holds no I/O. The request against a real environment is io-env-std's tests/env.rs.

## Questions for the owner

- Q1 (family Q6): the 5 H tests stay in tests/env.rs, or move to the test module of src/lib.rs with `host` and `lookup` copied there.
- Q2 (family-wide, the 12 io-free crates): tests/readme.rs becomes a unit test closing src/lib.rs, or is deleted as a lint rather than a test.
- Q3: the D row deletes an_unset_variable_is_no_error on the reading that a request crate only passes replies up; confirm, or keep it as the documented contract of `EnvGet` (unset is `Ok(None)`, no error).
