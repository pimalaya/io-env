#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-env
//!
//! The environment requests of [io-free] coroutines: one variable of the
//! host's environment ([`EnvGet`]), the user's home directory
//! ([`EnvHomeGet`]), the host's name ([`EnvHostnameGet`]) and the current
//! process's id ([`EnvPidGet`]), so a coroutine reads none of its own and
//! stays `no_std`. The requests only: a host performs them (io-env-std,
//! say), a layer may answer them as a coroutine (a canned environment in a
//! test).
//!
//! The requests belong to the [`Env`] group and to the slot [`EnvSlot`],
//! so one module serves the environment. A coroutine asks them through
//! [`EnvAsk`] on its [`Io`] token, bound by the requests it needs
//! ([`EnvIo`], or [`Yields`]).
//!
//! ## Values
//!
//! A variable unset is `Ok(None)`, never an error; one set to a value that
//! is not valid Unicode is [`EnvGetError::NotUnicode`], never `None`. A
//! coroutine reading such a value as unset takes `.ok().flatten()` of the
//! reply.
//!
//! The home directory is the one the host knows for the user, which a
//! service or a cleared environment leaves out of the `HOME` variable: a
//! coroutine looking for the user's files asks [`EnvHomeGet`], never that
//! variable.
//!
//! The host's name and the process's id never fail: a host whose name is
//! not valid Unicode answers an empty name. Both are read when the request
//! is answered, so a coroutine asks them where it uses them.
//!
//! ## Hosts
//!
//! A host matches the group's sum ([`EnvYield`]), a request alone or a
//! vocabulary embedding them, and answers with [`Answer::reply`], or fails
//! a read with [`Answer::fail`] ([`EnvGet`] and [`EnvHomeGet`] are
//! [`Fallible`] with [`EnvGetError`]).
//!
//! ## Layers
//!
//! Every request passes one level down ([`Forward`]), its reply going up
//! as is.
//!
//! [io-free]: https://docs.rs/io-free
//! [`Answer::fail`]: io_free::pump::Answer::fail
//! [`Answer::reply`]: io_free::pump::Answer::reply
//! [`Fallible`]: io_free::vocab::Fallible
//! [`Forward`]: io_free::forward::Forward
//! [`Io`]: io_free::io::Io
//! [`Yields`]: io_free::vocab::Yields

extern crate alloc;

use core::{error::Error, fmt, future::Future};

use alloc::string::String;

use io_free::{
    buffer::HostBuffers,
    driver::Yielding,
    forward::{Forward, owned},
    io::{AsIs, Io},
    pump::Answer,
    slot::Route,
    vocab,
    vocab::{Fallible, Request, Vocab, Yields},
};

/// The future of an environment request whose reply is handed over as is.
pub type EnvYielding<V, Q, T> = Yielding<V, Q, AsIs<Result<T, EnvGetError>>>;

/// The slot of every environment request: one module serves the
/// environment.
pub enum EnvSlot {}

/// Why an environment variable set on the host, or the user's home
/// directory, could not be read.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum EnvGetError {
    /// The value is not valid Unicode.
    NotUnicode,
}

impl fmt::Display for EnvGetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotUnicode => f.write_str("Environment variable is not valid Unicode"),
        }
    }
}

impl Error for EnvGetError {}

/// Reads one environment variable of the host: `None` when unset, an
/// [`EnvGetError`] when set to a value that is not valid Unicode.
pub enum EnvGet {}

impl Request for EnvGet {
    type Params = String;
    type Output<'a> = Result<Option<String>, EnvGetError>;
}

/// A read fails with an [`EnvGetError`].
impl Fallible for EnvGet {
    type Error = EnvGetError;

    fn fail<'a>(err: EnvGetError) -> Self::Output<'a> {
        Err(err)
    }
}

/// Reads the user's home directory, never empty: `None` when the host
/// knows none, an [`EnvGetError`] when it is not valid Unicode.
pub enum EnvHomeGet {}

impl Request for EnvHomeGet {
    type Params = ();
    type Output<'a> = Result<Option<String>, EnvGetError>;
}

/// A read fails with an [`EnvGetError`].
impl Fallible for EnvHomeGet {
    type Error = EnvGetError;

    fn fail<'a>(err: EnvGetError) -> Self::Output<'a> {
        Err(err)
    }
}

/// Reads the host's name, when the request is answered.
///
/// A name that is not valid Unicode answers an empty string.
pub enum EnvHostnameGet {}

impl Request for EnvHostnameGet {
    type Params = ();
    type Output<'a> = String;
}

/// Reads the id of the host's current process, when the request is
/// answered.
pub enum EnvPidGet {}

impl Request for EnvPidGet {
    type Params = ();
    type Output<'a> = u32;
}

/// Every environment request: what a host with an environment answers.
pub trait EnvIo:
    Yields<EnvGet> + Yields<EnvHomeGet> + Yields<EnvHostnameGet> + Yields<EnvPidGet>
{
}

impl<V> EnvIo for V where
    V: Yields<EnvGet> + Yields<EnvHomeGet> + Yields<EnvHostnameGet> + Yields<EnvPidGet>
{
}

vocab! {
    Env, EnvYield, EnvOutput {
        Get(EnvGet),
        HomeGet(EnvHomeGet),
        HostnameGet(EnvHostnameGet),
        PidGet(EnvPidGet),
    }
}

/// The [`Env`] group of requests, for a vocabulary entry: the variables,
/// the home directory, the host's name and the process's id.
///
/// Embedded by an entry written `Env(group io_env::env_group)`.
#[macro_export]
macro_rules! env_group {
    (@yield) => { $crate::EnvYield };
    (@output $a:lifetime) => { $crate::EnvOutput<$a> };
    (@embed $io:tt, $($args:tt)*) => {
        $io::vocab!(@embed $crate::Env, [
            $crate::EnvGet,
            $crate::EnvHomeGet,
            $crate::EnvHostnameGet,
            $crate::EnvPidGet,
        ], $($args)*);
    };
}

/// Every environment request goes to [`EnvSlot`].
macro_rules! env_route {
    ($($q:ty),* $(,)?) => {
        $(
            impl Route for $q {
                type Slot = EnvSlot;
            }
        )*
    };
}

env_route!(EnvGet, EnvHomeGet, EnvHostnameGet, EnvPidGet);

/// Environment replies own their data: they go up as is.
macro_rules! forward_owned {
    ($($q:ty),* $(,)?) => {
        $(
            impl Forward for $q {
                fn forward<V, W, B>(
                    io: Io<V>,
                    ask: Self::Params,
                    answer: Answer<'_, W, B>,
                ) -> impl Future<Output = ()>
                where
                    V: Yields<Self>,
                    W: Yields<Self>,
                    B: HostBuffers,
                {
                    owned::<Self, _, _, _, _>(io, ask, answer)
                }
            }
        )*
    };
}

forward_owned!(EnvGet, EnvHomeGet, EnvHostnameGet, EnvPidGet);

/// The environment requests, asked through the [`Io`] token.
///
/// Implemented for every `Io`: bring it in scope (`use io_env::EnvAsk`) and
/// ask `io.env_get(...)`, `io.env_home_get()`, `io.env_hostname_get()` or
/// `io.env_pid_get()`; each holds when the vocabulary yields its request.
pub trait EnvAsk: Copy {
    /// The vocabulary the token asks over.
    type Vocab: Vocab;

    /// Reads the environment variable `name`, `None` when unset.
    ///
    /// A coroutine reading a value that is not valid Unicode as unset takes
    /// `.ok().flatten()` of the reply.
    fn env_get(self, name: String) -> EnvYielding<Self::Vocab, EnvGet, Option<String>>
    where
        Self::Vocab: Yields<EnvGet>;

    /// Reads the user's home directory, `None` when the host knows none.
    fn env_home_get(self) -> EnvYielding<Self::Vocab, EnvHomeGet, Option<String>>
    where
        Self::Vocab: Yields<EnvHomeGet>;

    /// Reads the host's name, empty when it is not valid Unicode.
    fn env_hostname_get(self) -> Yielding<Self::Vocab, EnvHostnameGet, AsIs<String>>
    where
        Self::Vocab: Yields<EnvHostnameGet>;

    /// Reads the id of the host's current process.
    fn env_pid_get(self) -> Yielding<Self::Vocab, EnvPidGet, AsIs<u32>>
    where
        Self::Vocab: Yields<EnvPidGet>;
}

impl<V: Vocab> EnvAsk for Io<V> {
    type Vocab = V;

    fn env_get(self, name: String) -> EnvYielding<V, EnvGet, Option<String>>
    where
        V: Yields<EnvGet>,
    {
        Yielding::new(name, |value| value)
    }

    fn env_home_get(self) -> EnvYielding<V, EnvHomeGet, Option<String>>
    where
        V: Yields<EnvHomeGet>,
    {
        Yielding::new((), |home| home)
    }

    fn env_hostname_get(self) -> Yielding<V, EnvHostnameGet, AsIs<String>>
    where
        V: Yields<EnvHostnameGet>,
    {
        Yielding::new((), |hostname| hostname)
    }

    fn env_pid_get(self) -> Yielding<V, EnvPidGet, AsIs<u32>>
    where
        V: Yields<EnvPidGet>,
    {
        Yielding::new((), |pid| pid)
    }
}

#[cfg(test)]
mod tests {
    use io_free::{
        slot::Route,
        vocab,
        vocab::{Request, Yields},
    };

    use crate::{Env, EnvGet, EnvHomeGet, EnvHostnameGet, EnvIo, EnvPidGet, EnvSlot};

    /// A request of this test alone, beside the embedded group.
    enum Mark {}

    impl Request for Mark {
        type Params = &'static str;
        type Output<'a> = ();
    }

    vocab! {
        App, AppYield, AppOutput {
            Env(group env_group),
            Mark(Mark),
        }
    }

    /// Every environment request routes to the one env slot.
    #[test]
    fn every_request_routes_to_the_env_slot() {
        fn slot<Q: Route<Slot = EnvSlot>>() {}

        slot::<EnvGet>();
        slot::<EnvHomeGet>();
        slot::<EnvHostnameGet>();
        slot::<EnvPidGet>();

        fn group<V>()
        where
            V: Yields<EnvGet> + Yields<EnvHomeGet> + Yields<EnvHostnameGet> + Yields<EnvPidGet>,
        {
        }

        group::<Env>();
        group::<App>();

        fn capability<V: EnvIo>() {}

        capability::<Env>();
        capability::<App>();
    }
}
