//! Reader of Luana `.pak` packages (`docs/pak-format.md`, decision D-078).
//!
//! A `.pak` is a ZIP archive read in place, never extracted before it is checked. The
//! reader is strict on purpose: an archive must have exactly one reading, so the bytes
//! that are checked are the bytes that will be installed. Anything ambiguous (two end
//! records, gaps between entries, names that differ only in case, local headers that
//! disagree with the central directory) is refused with a [`PakError`].

mod error;
mod limits;
mod name;
mod reader;
mod sign;
mod source;
mod zip;

pub use error::PakError;
pub use limits::Policy;
pub use reader::EntryReader;
pub use sign::{Signer, signature_pair_value, signed_data};
pub use source::{FileSource, Source};
pub use zip::{Entry, Pak, SIGNATURE_PAIR_ID, SigningBlock};
