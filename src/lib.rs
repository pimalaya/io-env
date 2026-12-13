#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-env
//!
//! The environment request of [io-free] coroutines: one variable of the
//! host's environment ([`EnvGet`]), so a coroutine reads none of its own
//! and stays `no_std`. The request only: a host performs it (io-env-std,
//! say), a layer may answer it as a coroutine (a canned environment in a
//! test).
//!
//! The request routes to the slot [`EnvSlot`]. A coroutine asks it through
//! [`EnvAsk`] on its [`Io`] token, bound by [`Yields<EnvGet>`].
//!
//! ## Values
//!
//! A variable unset is `Ok(None)`, never an error; one set to a value that
//! is not valid Unicode is [`EnvGetError::NotUnicode`], never `None`. A
//! coroutine reading such a value as unset takes `.ok().flatten()` of the
//! reply.
//!
//! ## Hosts
//!
//! A host matches the request, alone or in a vocabulary, and answers with
//! [`Answer::reply`], or fails it with [`Answer::fail`] ([`EnvGet`] is
//! [`Fallible`] with [`EnvGetError`]).
//!
//! ## Layers
//!
//! The request passes one level down ([`Forward`]), its reply going up as
//! is.
//!
//! [io-free]: https://docs.rs/io-free
//! [`Answer::fail`]: io_free::pump::Answer::fail
//! [`Answer::reply`]: io_free::pump::Answer::reply
//! [`Fallible`]: io_free::vocab::Fallible
//! [`Forward`]: io_free::forward::Forward
//! [`Io`]: io_free::io::Io
//! [`Yields<EnvGet>`]: io_free::vocab::Yields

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
    vocab::{Fallible, Request, Vocab, Yields},
};

/// The future of an environment request whose reply is handed over as is.
pub type EnvYielding<V, Q, T> = Yielding<V, Q, AsIs<Result<T, EnvGetError>>>;

/// The slot of the environment request.
pub enum EnvSlot {}

/// Why an environment variable set on the host could not be read.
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

/// The environment request goes to [`EnvSlot`].
impl Route for EnvGet {
    type Slot = EnvSlot;
}

/// The reply owns its data: it goes up as is.
impl Forward for EnvGet {
    fn forward<V, W, B>(
        io: Io<V>,
        ask: String,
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

/// The environment request, asked through the [`Io`] token.
///
/// Implemented for every `Io`: bring it in scope (`use io_env::EnvAsk`) and
/// ask `io.env_get(...)`, which holds when the vocabulary yields
/// [`EnvGet`].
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
}

impl<V: Vocab> EnvAsk for Io<V> {
    type Vocab = V;

    fn env_get(self, name: String) -> EnvYielding<V, EnvGet, Option<String>>
    where
        V: Yields<EnvGet>,
    {
        Yielding::new(name, |value| value)
    }
}
