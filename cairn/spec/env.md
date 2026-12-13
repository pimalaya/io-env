---
cairn: spec
capability: env
status: current
---

# Environment

The environment request of io-env, how a coroutine asks it, how it fails and how it passes through a layer. A host performs it (io-env-std), a layer may answer it as a coroutine (a canned environment); io-free knows none of it.

### Requirement: The request lives at the crate root

`EnvGet`, its error `EnvGetError` and `EnvSlot` SHALL live at the crate root. A coroutine SHALL ask it through `EnvAsk::env_get`, implemented for every `io_free::io::Io`, bound by `io_free::vocab::Yields<EnvGet>`. The request SHALL route to `EnvSlot`. No module SHALL re-export another's items.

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

### Requirement: The request forwards

`EnvGet` SHALL implement `io_free::forward::Forward`, its reply going up as is.

#### Scenario: A layer over a coroutine reading the environment
- GIVEN a layer answering requests of its own and forwarding `EnvGet` below
- WHEN its inner coroutine reads a variable set, one not valid Unicode and one unset
- THEN each name reaches the host below, and each reply, the error included, the inner coroutine as the host gave it
