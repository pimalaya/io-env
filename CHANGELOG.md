# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added the environment request, carved out of io-free's `env` module: `EnvGet`, failing with `EnvGetError`, routed to the `EnvSlot` slot.

  Paths `io_free::env::*` become `io_env::*`, and `io_free::slot::Env` becomes `io_env::EnvSlot`. The `Io` method `env_get` comes with the `EnvAsk` trait, `EnvYielding` names its future, and `EnvGet` implements io-free's `Fallible`, so a host fails it with `Answer::fail`.

- Added the host's identity requests `EnvHostnameGet` (the host's name, empty when not valid Unicode) and `EnvPidGet` (the current process's id), asked with `EnvAsk::env_hostname_get` and `EnvAsk::env_pid_get`. The three requests form the new `Env` group, with its `env_group!` macro and the `EnvIo` capability; a module serving `EnvGet` alone still fills `EnvSlot`.

- Added `EnvHomeGet`, the user's home directory as the host knows it, asked with `EnvAsk::env_home_get`: a service or a cleared environment has no `HOME` variable, where the system still knows the directory. It joins the `Env` group, so a host serving the group answers it too.
