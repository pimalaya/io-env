---
cairn: log
change: the-home-directory-is-asked
landed: 2026-12-26
---

# The home directory is asked

The audit before the merge ran each application with no `HOME`, as a system service or `env -i` does: the releases took the home directory from the system (the dirs crate), the ported loader read the variable alone, so `~/mail` stayed as written and a directory named `~` was created where the program ran. `HOME` itself is still `EnvGet`'s: only the host can ask the system, so the directory is a request of its own.

Capabilities touched: env.
