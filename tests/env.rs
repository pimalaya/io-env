//! # Environment request
//!
//! The variable asked reaches the host and its value the coroutine, an
//! unset variable is no error, a value that is not valid Unicode reaches
//! the coroutine as its error, and the request forwards through a layer.

use std::{
    error::Error,
    future::Future,
    pin::{Pin, pin},
};

use io_env::*;
use io_free::{
    buffer::ReadBufferNone,
    forward::Forward,
    io::Io,
    pump::{Pump, PumpState},
    vocab,
    vocab::{Request, Yields},
};

/// Counts, a request of this test alone.
pub enum Count {}

impl Request for Count {
    type Params = ();
    type Output<'a> = usize;
}

vocab! {
    App, AppYield, AppOutput {
        Env(EnvGet),
        Count(Count),
    }
}

vocab! {
    Host, HostYield, HostOutput {
        Env(EnvGet),
    }
}

/// Reads `name` through a vocabulary bound by the request only.
async fn get<V: Yields<EnvGet>>(io: Io<V>, name: &str) -> Result<Option<String>, EnvGetError> {
    io.env_get(String::from(name)).await
}

/// An environment holding `HOME`, and `RAW` set to bytes that are not
/// UTF-8.
fn lookup(name: &str) -> Result<Option<String>, EnvGetError> {
    match name {
        "HOME" => Ok(Some(String::from("/home/alice"))),
        "RAW" => Err(EnvGetError::NotUnicode),
        _ => Ok(None),
    }
}

/// Runs `coroutine` over [`Host`], answering from [`lookup`], failures
/// through `Answer::fail`, and records the names asked.
fn host<F: Future>(coroutine: F) -> (F::Output, Vec<String>) {
    let coroutine = pin!(coroutine);
    let mut pump = Pump::<Host, _, _>::new(coroutine, ReadBufferNone::default());
    let mut asked = Vec::new();

    let output = loop {
        match pump.resume() {
            PumpState::Yielded {
                request: HostYield::Env(name),
                answer,
            } => {
                let value = lookup(&name);
                asked.push(name);

                match value {
                    Ok(value) => answer.reply(HostOutput::Env(Ok(value))),
                    Err(err) => answer.fail::<EnvGet>(err),
                }
            }
            PumpState::Complete(output) => break output,
        }
    };

    (output, asked)
}

#[test]
fn the_variable_asked_reaches_the_host_and_its_value_the_coroutine() {
    let (output, asked) = host(get(Io::<Host>::new(), "HOME"));

    assert_eq!(output, Ok(Some(String::from("/home/alice"))));
    assert_eq!(asked, ["HOME"]);
}

#[test]
fn an_unset_variable_is_no_error() {
    let (output, asked) = host(get(Io::<Host>::new(), "UNSET"));

    assert_eq!(output, Ok(None));
    assert_eq!(asked, ["UNSET"]);
}

#[test]
fn a_value_not_unicode_reaches_the_coroutine_as_its_error() {
    let (output, _) = host(get(Io::<Host>::new(), "RAW"));

    let err = output.unwrap_err();
    assert_eq!(err, EnvGetError::NotUnicode);
    assert_eq!(err.to_string(), "Environment variable is not valid Unicode");
    assert!(err.source().is_none());
}

#[test]
fn a_request_alone_is_its_own_vocabulary() {
    let coroutine = pin!(get(Io::<EnvGet>::new(), "HOME"));
    let mut pump = Pump::<EnvGet, _, _>::new(coroutine, ReadBufferNone::default());

    let output = loop {
        match pump.resume() {
            PumpState::Yielded { request, answer } => answer.reply(lookup(&request)),
            PumpState::Complete(output) => break output,
        }
    };

    assert_eq!(output, Ok(Some(String::from("/home/alice"))));
}

/// A layer over `App` answering the counts itself and passing the
/// environment request down, `inner` pinned by the caller.
async fn counter<F: Future>(inner: Pin<&mut F>) -> F::Output {
    let mut pump = Pump::<App, _, _>::new(inner, ReadBufferNone::default());
    let mut count = 0;

    loop {
        match pump.resume() {
            PumpState::Yielded {
                request: ask,
                answer,
            } => match ask {
                AppYield::Env(name) => EnvGet::forward(Io::<Host>::new(), name, answer).await,
                AppYield::Count(()) => {
                    count += 1;
                    answer.reply(AppOutput::Count(count));
                }
            },
            PumpState::Complete(output) => break output,
        }
    }
}

#[test]
fn the_request_forwards_through_a_layer() {
    let inner = async {
        let io = Io::<App>::new();
        let home = get(io, "HOME").await;
        let raw = get(io, "RAW").await;
        let unset = get(io, "UNSET").await;
        let count = io.r#yield::<Count, _, _>((), |count| count).await;
        (home, raw, unset, count)
    };

    let inner = pin!(inner);
    let ((home, raw, unset, count), asked) = host(counter(inner));

    assert_eq!(home, Ok(Some(String::from("/home/alice"))));
    assert_eq!(raw, Err(EnvGetError::NotUnicode));
    assert_eq!(unset, Ok(None));
    assert_eq!(count, 1);
    assert_eq!(asked, ["HOME", "RAW", "UNSET"]);
}

/// The vocabulary's own `forward` passes the request down too.
#[test]
fn the_vocabulary_forwards_the_request() {
    let relay = async |inner: Pin<&mut _>| {
        let mut pump = Pump::<Host, _, _>::new(inner, ReadBufferNone::default());

        loop {
            match pump.resume() {
                PumpState::Yielded {
                    request: ask,
                    answer,
                } => ask.forward(Io::<Host>::new(), answer).await,
                PumpState::Complete(output) => break output,
            }
        }
    };

    let inner = pin!(get(Io::<Host>::new(), "HOME"));
    let (output, asked) = host(relay(inner));

    assert_eq!(output, Ok(Some(String::from("/home/alice"))));
    assert_eq!(asked, ["HOME"]);
}
