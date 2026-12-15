use std::ops::Range;

use serde::{Deserialize, Serialize};

/// Represents a command
#[derive(Serialize, Deserialize, Debug)]
pub enum Command {
    Set { key: String, value: String },
    Remove { key: String },
}

impl Command {
    pub fn set(key: String, value: String) -> Command {
        Command::Set { key, value }
    }

    pub fn remove(key: String) -> Command {
        Command::Remove { key }
    }
}

#[derive(Debug)]
/// Represents the position and length of a json-serialized command in the log file
pub struct CommandPosition {
    /// The generation of the log
    pub generation: u64,
    pub position: u64,
    pub length: u64,
}

impl From<(u64, Range<u64>)> for CommandPosition {
    fn from((generation, range): (u64, Range<u64>)) -> Self {
        CommandPosition {
            generation,
            position: range.start,
            length: range.end - range.start,
        }
    }
}
