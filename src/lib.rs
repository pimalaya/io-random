#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-random
//!
//! The random request of [io-free] coroutines: bytes drawn by the host from
//! a cryptographically secure source ([`RandomBytes`]), so a coroutine
//! needs no source of its own and stays `no_std`: a nonce, a boundary or a
//! unique name is drawn by the host. The request only: a host performs it
//! (io-random-std, say), a layer may answer it as a coroutine (fixed bytes
//! in a test).
//!
//! The request routes to the slot [`RandomSlot`]. A coroutine asks it
//! through [`RandomAsk`] on its [`Io`] token, bound by [`RandomIo`] or
//! [`Yields<RandomBytes>`].
//!
//! ## Bytes asked, bytes given
//!
//! The host replies with exactly the number of bytes asked, or a
//! [`RandomError`]: a host without a secure source answers
//! [`RandomError::Unavailable`], never bytes from a weaker one.
//! [`RandomAsk::random_bytes`] fails with [`RandomError::Length`] when the
//! host gave another number, so a short reply never passes for the bytes
//! asked.
//!
//! ## Hosts
//!
//! A host matches the request, alone or in a vocabulary, and answers with
//! [`Answer::reply`], or fails it with [`Answer::fail`] ([`RandomBytes`]
//! is [`Fallible`] with [`RandomError`]).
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
//! [`Yields<RandomBytes>`]: io_free::vocab::Yields

extern crate alloc;

use core::{error::Error, fmt, future::Future};

use alloc::{sync::Arc, vec::Vec};

use io_free::{
    buffer::HostBuffers,
    driver::Yielding,
    forward::{Forward, owned},
    io::Io,
    pump::Answer,
    slot::Route,
    vocab::{Fallible, Request, Vocab, Yields},
};

/// The slot of the random request: the host's secure source.
pub enum RandomSlot {}

/// Why random bytes could not be had.
///
/// A release may add a variant: match it with a wildcard arm.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum RandomError {
    /// The host has no cryptographically secure source of random bytes.
    Unavailable,
    /// The host gave another number of bytes than asked, which
    /// [`RandomAsk::random_bytes`] raises itself.
    Length {
        /// How many bytes the coroutine asked.
        asked: usize,
        /// How many the host gave.
        given: usize,
    },
    /// The host's own error, whole: it is this error's source.
    Failed(Arc<dyn Error + Send + Sync>),
}

impl RandomError {
    /// Wraps the host's own error, keeping its source chain.
    pub fn failed(err: impl Error + Send + Sync + 'static) -> Self {
        Self::Failed(Arc::new(err))
    }
}

impl fmt::Display for RandomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => f.write_str("No secure source of random bytes on the host"),
            Self::Length { asked, given } => {
                write!(f, "Host gave {given} random bytes for {asked} asked")
            }
            Self::Failed(_) => f.write_str("Random bytes request failed"),
        }
    }
}

impl Error for RandomError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Failed(err) => Some(&**err),
            _ => None,
        }
    }
}

/// Asks a number of random bytes; replies with exactly that many, from a
/// cryptographically secure source of the host's.
///
/// A host without one answers [`RandomError::Unavailable`], never bytes from
/// a weaker one: coroutines build nonces and keys from them.
pub enum RandomBytes {}

impl Request for RandomBytes {
    type Params = usize;
    type Output<'a> = Result<Vec<u8>, RandomError>;
}

/// A draw fails with a [`RandomError`].
impl Fallible for RandomBytes {
    type Error = RandomError;

    fn fail<'a>(err: RandomError) -> Self::Output<'a> {
        Err(err)
    }
}

/// The random request goes to [`RandomSlot`].
impl Route for RandomBytes {
    type Slot = RandomSlot;
}

/// The reply owns its bytes: it goes up as is.
impl Forward for RandomBytes {
    fn forward<V, W, B>(io: Io<V>, ask: usize, answer: Answer<'_, W, B>) -> impl Future<Output = ()>
    where
        V: Yields<Self>,
        W: Yields<Self>,
        B: HostBuffers,
    {
        owned::<Self, _, _, _, _>(io, ask, answer)
    }
}

/// Every random request: what a host with a secure source answers.
pub trait RandomIo: Yields<RandomBytes> {}

impl<V> RandomIo for V where V: Yields<RandomBytes> {}

/// The random request, asked through the [`Io`] token.
///
/// Implemented for every `Io`: bring it in scope (`use io_random::RandomAsk`)
/// and ask `io.random_bytes(...)`, which holds when the vocabulary yields
/// [`RandomBytes`].
pub trait RandomAsk: Copy {
    /// The vocabulary the token asks over.
    type Vocab: Vocab;

    /// Asks the host `len` random bytes, from a cryptographically secure
    /// source.
    ///
    /// Fails with [`RandomError::Length`] when the host gave another number,
    /// so a short reply never passes for the bytes asked.
    fn random_bytes(self, len: usize) -> impl Future<Output = Result<Vec<u8>, RandomError>>
    where
        Self::Vocab: Yields<RandomBytes>;
}

impl<V: Vocab> RandomAsk for Io<V> {
    type Vocab = V;

    fn random_bytes(self, len: usize) -> impl Future<Output = Result<Vec<u8>, RandomError>>
    where
        V: Yields<RandomBytes>,
    {
        let then = move |reply: Result<Vec<u8>, RandomError>| {
            let bytes = reply?;

            match bytes.len() {
                given if given == len => Ok(bytes),
                given => Err(RandomError::Length { asked: len, given }),
            }
        };

        Yielding::<V, RandomBytes, _>::new(len, then)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use core::error::Error;

    use alloc::string::ToString;
    use std::io;

    use crate::RandomError;

    #[test]
    fn a_failed_source_keeps_the_host_error_whole() {
        let err = io::Error::new(io::ErrorKind::WouldBlock, "pool not seeded");
        let err = RandomError::failed(err);

        assert!(matches!(err, RandomError::Failed(_)));
        assert_eq!(err.to_string(), "Random bytes request failed");

        let source = err.source().unwrap().downcast_ref::<io::Error>().unwrap();
        assert_eq!(source.kind(), io::ErrorKind::WouldBlock);
        assert_eq!(source.to_string(), "pool not seeded");
    }
}
