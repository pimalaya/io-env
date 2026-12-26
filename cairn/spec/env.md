---
cairn: spec
capability: env
status: current
---

# Environment

The environment requests of io-env, how a coroutine asks them, how they fail and how they pass through a layer. A host performs them (io-env-std), a layer may answer them as a coroutine (a canned environment); io-free knows none of them.

### Requirement: The requests live at the crate root

`EnvGet`, `EnvHomeGet`, `EnvHostnameGet`, `EnvPidGet`, the error `EnvGetError`, the `Env` group with its `env_group!` macro, the `EnvIo` capability and `EnvSlot` SHALL live at the crate root. A coroutine SHALL ask them through `EnvAsk` (`env_get`, `env_home_get`, `env_hostname_get`, `env_pid_get`), implemented for every `io_free::io::Io`, bound by `EnvIo` or by `io_free::vocab::Yields` of the requests it asks. `EnvIo` SHALL hold every request of the group. Every request SHALL route to `EnvSlot`, so one module serves the environment, and the group SHALL embed in a vocabulary as `Env(group io_env::env_group)`. A module serving `EnvGet` alone SHALL still fill the slot. No module SHALL re-export another's items.

#### Scenario: A variable read
- GIVEN a coroutine reading `HOME`
- WHEN it imports the request
- THEN it names `io_env::EnvGet`, and `env_get` comes with `io_env::EnvAsk` in scope

### Requirement: The environment is asked of the host

`EnvGet` SHALL ask the value of one environment variable, answered `Ok(None)` when unset and `Err(EnvGetError::NotUnicode)` when set to a value that is not valid Unicode. `EnvGet` SHALL implement `io_free::vocab::Fallible` with `EnvGetError`, so a host fails it with `Answer::fail`. Coroutines SHALL read no environment of their own.

#### Scenario: A proxy named by the environment
- GIVEN a net module's front deciding a connection's route
- WHEN it connects
- THEN it asks the proxy variable through `EnvGet` before opening any stream

#### Scenario: A value that is not valid Unicode
- GIVEN a host whose variable holds bytes that are not UTF-8
- WHEN a coroutine asks it through `EnvGet`
- THEN it gets `EnvGetError::NotUnicode`, never `None`

#### Scenario: A variable unset
- GIVEN a host where a variable is unset
- WHEN a coroutine asks it through `EnvGet`
- THEN it gets `Ok(None)`, no error

### Requirement: The home directory is asked of the host

`EnvHomeGet` SHALL ask the user's home directory, answered never empty, `Ok(None)` when the host knows none, and `Err(EnvGetError::NotUnicode)` when it is not valid Unicode; it SHALL implement `io_free::vocab::Fallible` with `EnvGetError`. A coroutine looking for the user's files SHALL ask it rather than the `HOME` variable, which a service or a cleared environment does not hold.

#### Scenario: A service with no HOME
- GIVEN a host whose environment holds no `HOME`, the system naming the user's home `/var/lib/alice`
- WHEN a coroutine asks `EnvHomeGet`
- THEN it gets `/var/lib/alice`

### Requirement: The host's identity is asked of the host

`EnvHostnameGet` SHALL answer the host's name as a `String`, an empty one when the name is not valid Unicode, and `EnvPidGet` the id of the host's current process as a `u32`. Neither SHALL fail. Both SHALL be read when the host answers, so a coroutine asks them where it uses them, never takes them as parameters (owner ruling of 2026-12-18, io-free cairn/changes/family-migration).

#### Scenario: A unique file name
- GIVEN a coroutine naming a Maildir file after the host and the process
- WHEN it asks `EnvHostnameGet` and `EnvPidGet` of a host `alice-laptop` running process 4242
- THEN it gets `alice-laptop` and `4242`

### Requirement: Every environment request forwards

`EnvGet`, `EnvHomeGet`, `EnvHostnameGet` and `EnvPidGet` SHALL implement `io_free::forward::Forward`, their replies going up as is, so the group's sum forwards from any vocabulary embedding it.

#### Scenario: A layer over a coroutine reading the environment
- GIVEN a layer answering requests of its own and forwarding `EnvGet` below
- WHEN its inner coroutine reads a variable set, one not valid Unicode and one unset
- THEN each name reaches the host below, and each reply, the error included, the inner coroutine as the host gave it

#### Scenario: A layer forwarding the group
- GIVEN a layer answering requests of its own and forwarding the `Env` group below
- WHEN its inner coroutine asks the host's name, the process's id and a variable
- THEN each request reaches the host below, and each reply the inner coroutine as the host gave it
