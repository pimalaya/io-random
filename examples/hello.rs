//! # Hello
//!
//! A coroutine drawing a nonce, run on an application whose random module
//! answers from canned bytes. README.md shows this file as is.

use io_free::{app, io::Io, run::Run};
use io_random::{RandomAsk, RandomError, RandomIo};

/// The protocol: no source of its own, no runtime, only requests.
async fn nonce<V: RandomIo>(io: Io<V>) -> Result<String, RandomError> {
    let bytes = io.random_bytes(8).await?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// The random module: canned bytes here, the operating system's secure
/// source (io-random-std) elsewhere. Never canned bytes in production.
mod canned {
    use io_free::{
        app::{self, Serve},
        buffer::HostBuffers,
        pump::Answer,
        vocab::Yields,
    };
    use io_random::{RandomBytes, RandomSlot};

    pub struct Canned(u8);

    impl app::Module<'_> for Canned {
        type Vocab = RandomBytes;
        type View = ();

        fn new((): ()) -> Self {
            Self(0x2a)
        }
    }

    impl<V: Yields<RandomBytes>> Serve<RandomBytes, V> for Canned {
        fn serve<B: HostBuffers>(&mut self, len: usize, answer: Answer<'_, V, B>) {
            println!("> {len} bytes");
            let bytes = (0..len).map(|i| self.0.wrapping_add(i as u8)).collect();
            answer.reply(V::reply(Ok(bytes)));
        }
    }

    pub type Module<'a> = Canned;
    pub type Slot = RandomSlot;
}

app! {
    random: canned;
}

fn main() {
    let mut app = App::new(&());
    let nonce = app.run(nonce);
    println!("< {}", nonce.unwrap());
}
