---
cairn: log
change: host-identity
landed: 2026-12-18
---

# The host's identity is a request

The owner's ruling of 2026-12-18 (P3 revised, io-free cairn/changes/family-migration/proposal.md) makes the host's name and the process's id requests of io-env, asked where they are used (io-maildir's file names, which read `gethostname` and `std::process::id` under its `std` feature). No change folder: the ruling is the owner's, recorded in io-free.

- `EnvHostnameGet`, `Params = ()`, answers the host's name as `String`, empty when it is not valid Unicode (io-maildir's `gethostname().into_string().unwrap_or_default()`, kept so Maildir file names do not change). `EnvPidGet`, `Params = ()`, answers the process's id as `u32` (`std::process::id`'s type). Neither fails, so neither is `Fallible`.
- io-env had one request and no group: a slot holds one module, and a module serves one vocabulary, so the three requests now form the `Env` group (`EnvYield`, `EnvOutput`, the `env_group!` macro) with the `EnvIo` capability, as io-time's `Time` and `TimeIo`. `EnvAsk` gains `env_hostname_get` and `env_pid_get`; every request routes to `EnvSlot` and forwards as is.
- A module serving `EnvGet` alone still fills the slot (examples/hello.rs is left as it is); coroutines bound by `Yields<EnvGet>` are unchanged. A host serving the group (io-env-std, moved in the same round) changes its module's vocabulary from `EnvGet` to `Env`, so an `AppYield::env` of its catalogue now holds an `EnvYield`.
- Spec: the requests requirement names the group, the capability and the new methods; a requirement for the host's identity and a scenario for the group forwarding added.

Counts per binary, before and after: lib 0 to 1 (every_request_routes_to_the_env_slot), env 6 to 8 (the_name_and_the_pid_reach_the_coroutine, the_group_forwards_from_a_vocabulary_embedding_it), readme 1 to 1.
