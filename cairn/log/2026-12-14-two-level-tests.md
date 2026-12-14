---
cairn: log
change: two-level-tests
landed: 2026-12-14
---

# Tests on two levels

GUIDELINES tests-002 and the family rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) read against this crate, the change left active on two owner questions. No code changed.

- The 5 hand-driven tests of tests/env.rs stay there on their one driver `host` (family ruling 10).
- Left for the owner: the deletion of an_unset_variable_is_no_error (Q3) and tests/readme.rs (family-wide question Q2).
- No inline-qualified macro or item path was found in the Rust code (GUIDELINES crate-004).

Counts per binary, unchanged: lib 0, env 6, readme 1.
