---
cairn: log
change: bootstrap
landed: 2026-12-13
---

# Bootstrap

Carved out of io-free's env module (io-free 6888fc1, master), whose history holds this code's past. io-free's change the-core-knows-no-request (rulings of 2026-12-13) leaves the core naming no request: each domain becomes a crate of its own, `io-<id>`, and each host one more, `io-<id>-<host>`. This is the environment domain, in a new repository.

The request, its parameter, reply and error came over unchanged in behaviour. What changed is the shape around it:

- paths: `io_free::env::*` became `io_env::*`, everything at the crate root;
- the `Io` method `env_get` became the extension trait `EnvAsk`: io-free can no longer hold it as an inherent method; `EnvYielding` names its future;
- `EnvGet` implements io-free's `Fallible` (`type Error = EnvGetError`), new: a host fails it with `Answer::fail`, as any fallible request of the family;
- `io_free::slot::Env` became `EnvSlot`.

io-free had no environment tests of its own beyond the catalogue's; the suite here is new: the request through `EnvAsk`, a variable unset, a value not valid Unicode, the request forwarded alone and through its vocabulary.

Capabilities recorded: env.
