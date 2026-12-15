#[deny(missing_docs)]
///! A simple key-value store


mod errors;
mod kv;
mod buffer;
mod command;


pub use errors::{KvsError, Result};
pub use kv::KvStore;
