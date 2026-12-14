---
cairn: tasks
change: two-level-tests
---

# Tasks

- [x] Owner ruling on Q1 (family Q6): answered by family ruling 10, the 5 H tests stay in tests/env.rs on `host`.
- [ ] Owner rulings on Q2 (tests/readme.rs, family-wide) and Q3 (the D row): open.
- [ ] Delete an_unset_variable_is_no_error as ruled in Q3: left as it is until then.
- [ ] Move readme_shows_the_hello_example as ruled in Q2; delete tests/readme.rs.
- [x] The 5 H tests and `host` as ruled in Q1: kept.
- [x] Gate: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` default and all features, `cargo test` default and all features, `cargo deny check`, cairn/verify.sh; counts per binary before (lib 0, env 6, readme 1) and after (unchanged).
- [x] Log 2026-12-14-two-level-tests.md.
- [ ] Archive the change once Q2 and Q3 are ruled and carried out.
