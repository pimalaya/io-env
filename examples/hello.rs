//! # Hello
//!
//! A coroutine greeting the user the environment names, run on an
//! application whose env module answers from a canned environment.
//! README.md shows this file as is.

use io_env::{EnvAsk, EnvGet, EnvGetError};
use io_free::{app, io::Io, run::Run, vocab::Yields};

/// The protocol: no environment, no runtime, only requests.
async fn hello<V: Yields<EnvGet>>(io: Io<V>) -> Result<String, EnvGetError> {
    let user = io.env_get(String::from("USER")).await?;
    let user = user.unwrap_or_else(|| String::from("stranger"));
    Ok(format!("Hello, {user}!"))
}

/// The env module: a canned environment here, `std::env::var_os`
/// (io-env-std) elsewhere.
mod canned {
    use io_env::{EnvGet, EnvSlot};
    use io_free::{
        app::{self, Serve},
        buffer::HostBuffers,
        pump::Answer,
        vocab::Yields,
    };

    pub struct Canned(&'static [(&'static str, &'static str)]);

    impl app::Module<'_> for Canned {
        type Vocab = EnvGet;
        type View = ();

        fn new((): ()) -> Self {
            Self(&[("HOME", "/home/alice"), ("USER", "alice")])
        }
    }

    impl<V: Yields<EnvGet>> Serve<EnvGet, V> for Canned {
        fn serve<B: HostBuffers>(&mut self, name: String, answer: Answer<'_, V, B>) {
            println!("> {name}");
            let value = self.0.iter().find(|(key, _)| *key == name);
            let value = value.map(|(_, value)| String::from(*value));
            answer.reply(V::reply(Ok(value)));
        }
    }

    pub type Module<'a> = Canned;
    pub type Slot = EnvSlot;
}

app! {
    env: canned;
}

fn main() {
    let mut app = App::new(&());
    let greeting = app.run(hello);
    println!("< {}", greeting.unwrap());
}
