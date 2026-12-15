use std::collections::{BTreeMap, HashMap};
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Deserializer;

use crate::buffer::{BufReaderWithPos, BufWriterWithPos};
use crate::command::{Command, CommandPosition};
use crate::{KvsError, Result};

const COMPACTION_THRESHOLD: u64 = 1024 * 1024;

#[derive(Default)]
/// A simple in-memory key-value store
pub struct KvStore {
    /// directory for the log and other database data
    path: PathBuf,

    /// Map of the generation log numbers to the file readers
    readers: HashMap<u64, BufReaderWithPos<File>>,

    /// Writer of the current log
    ///
    /// A default implementation for [`File`] is provided for [`BufWriterWithPos`] where a
    /// default file [`DEFAULT_FILE_NAME`](const@DEFAULT_FILE_NAME) is created
    writer: BufWriterWithPos<File>,

    /// Current generation of log file
    current_generation: u64,

    /// Map of index position of commands to the command position info
    index: BTreeMap<String, CommandPosition>,

    /// The number of bytes representing stale commands that could be deleted
    /// during a compaction
    uncompacted: u64,
}

impl KvStore {
    /// Opens a [`KvStore`] with the given path.
    ///
    /// This creates a new directory for the logs if one does not exist
    pub fn open<T: Into<PathBuf>>(path: T) -> Result<KvStore> {
        let path_buf = path.into();

        fs::create_dir_all(&path_buf)?;

        let mut readers = HashMap::new();
        let mut index = BTreeMap::new();

        // All the generated logs
        let generation_list = sorted_gen_list(&path_buf)?;
        let mut uncompacted = 0;

        for &gen_log_num in &generation_list {
            let log_path = log_path(&path_buf, gen_log_num);

            let mut reader = BufReaderWithPos::new(File::open(log_path)?)?;
            uncompacted += load(gen_log_num, &mut reader, &mut index)?;

            readers.insert(gen_log_num, reader);
        }

        let current_gen = generation_list.last().unwrap_or(&0) + 1;
        let writer = new_log_file(&path_buf, current_gen, &mut readers)?;

        Ok(KvStore {
            path: path_buf,
            readers,
            writer,
            current_generation: current_gen,
            index,
            uncompacted,
        })
    }

    /// Sets the value of a string key. If a value exists for the key, it will be overwritten.
    pub fn set(&mut self, key: String, value: String) -> Result<()> {
        let mut is_set = false;

        let cmd = Command::set(key, value);
        let pos = self.writer.position;

        // Write command to log file
        serde_json::to_writer(&mut self.writer, &cmd)?;

        self.writer.flush()?;

        if let Command::Set { key, .. } = cmd {
            if let Some(old_cmd) = self.index.insert(
                key,
                (self.current_generation, pos..self.writer.position).into(),
            ) {
                self.uncompacted += old_cmd.length;
            }
        }

        if self.uncompacted > COMPACTION_THRESHOLD {
            self.compact()?;
        }

        Ok(())
    }

    pub fn get(&mut self, key: String) -> Result<Option<String>> {
        if let Some(cmd_pos) = self.index.get(&key) {
            match self.readers.get_mut(&cmd_pos.generation) {
                Some(reader) => {
                    reader.seek(SeekFrom::Start(cmd_pos.position))?;

                    let cmd_reader = reader.take(cmd_pos.length);

                    if let Command::Set { value, .. } = serde_json::from_reader(cmd_reader)? {
                        Ok(Some(value))
                    } else {
                        Err(KvsError::UnexpectedCommandType)
                    }
                }
                None => Err(KvsError::StoreError(String::from(
                    "Could not find log reader",
                ))),
            }
        } else {
            Ok(None)
        }
    }

    /// Removes a given key from the index map, and prepares the new free space for compaction
    pub fn remove(&mut self, key: String) -> Result<()> {
        if self.index.contains_key(&key) {
            let cmd = Command::remove(key);

            serde_json::to_writer(&mut self.writer, &cmd)?;
            self.writer.flush()?;

            if let Command::Remove { key } = cmd {
                let old_cmd = self.index.remove(&key).expect("Key Not Found");

                self.uncompacted += old_cmd.length;
            }

            Ok(())
        } else {
            Err(KvsError::KeyNotFound)
        }
    }

    pub fn compact(&mut self) -> Result<()> {
        // for the compaction file, increase the current gen_log_num by 1
        let compaction_gen = self.current_generation + 1;
        let mut compaction_writer = self.new_log_file(compaction_gen)?;

        // for the new log file, current gen_log_num is increased by 2. One more than the compaction file
        self.current_generation += 2;
        self.writer = self.new_log_file(self.current_generation)?;

        // position in the new compacted log file
        let mut new_pos = 0;

        println!("{} == {}", compaction_gen, self.writer.position,);

        // for pos in self.index.values().map(|v| v.to_owned()) {
        //     println!(
        //         "gen: {}\tlen: {}\tpos: {}",
        //         pos.generation, pos.length, pos.position
        //     )
        // }

        for cmd_pos in self.index.values_mut() {
            // println!(
            //     "gen: {}\tlen: {}\tpos: {}",
            //     cmd_pos.generation, cmd_pos.length, cmd_pos.position
            // );
            println!("pos: {:?}", cmd_pos);
            let reader = self
                .readers
                .get_mut(&cmd_pos.position)
                .expect("Log reader should be available");

            if reader.position != cmd_pos.position {
                reader.seek(SeekFrom::Start(cmd_pos.position))?;
            }

            let mut entry_reader = reader.take(cmd_pos.length);
            let len_bytes_copied = io::copy(&mut entry_reader, &mut compaction_writer)?;

            *cmd_pos = (compaction_gen, new_pos..new_pos + len_bytes_copied).into();

            new_pos += len_bytes_copied;
        }

        compaction_writer.flush()?;

        // remove stale log files
        let stale_readers_keys: Vec<u64> = self
            .readers
            .keys()
            .filter(|&&gen_num| gen_num < compaction_gen)
            .map(|&gen_num| gen_num)
            .collect();

        for key in stale_readers_keys {
            self.readers.remove(&key);
            fs::remove_file(log_path(&self.path, key))?;
        }

        self.uncompacted = 0;

        Ok(())
    }

    fn new_log_file(&mut self, gen_log_num: u64) -> Result<BufWriterWithPos<File>> {
        new_log_file(&self.path, gen_log_num, &mut self.readers)
    }
}

fn new_log_file(
    path: &Path,
    gen_log_num: u64,
    readers: &mut HashMap<u64, BufReaderWithPos<File>>,
) -> Result<BufWriterWithPos<File>> {
    let path = log_path(path, gen_log_num);

    let writer = BufWriterWithPos::new(
        OpenOptions::new()
            .create(true)
            .write(true)
            .append(true)
            .open(&path)?,
    )?;

    readers.insert(gen_log_num, BufReaderWithPos::new(File::open(&path)?)?);

    Ok(writer)
}

/// Loads a log file and stores value locations in the index btree map
fn load(
    gen_log_num: u64,
    reader: &mut BufReaderWithPos<File>,
    index: &mut BTreeMap<String, CommandPosition>,
) -> Result<u64> {
    let mut reader_pos = reader.seek(SeekFrom::Start(0))?;
    let mut read_stream = Deserializer::from_reader(reader).into_iter::<Command>();

    // number of bytes that can be saved after a compaction
    let mut uncompacted = 0;

    while let Some(cmd) = read_stream.next() {
        let new_pos = read_stream.byte_offset() as u64;

        match cmd? {
            Command::Set { key, .. } => {
                if let Some(old_cmd) = index.insert(key, (gen_log_num, reader_pos..new_pos).into())
                {
                    uncompacted += old_cmd.length;
                }
            }
            Command::Remove { key, .. } => {
                if let Some(curr_cmd) = index.remove(&key) {
                    uncompacted += curr_cmd.length;
                }

                // the "remove" command itself can be deleted in the next compaction that will occur,
                // so we add its length to `uncompacted
                uncompacted += new_pos - reader_pos;
            }
        }

        reader_pos = new_pos;
    }

    Ok(uncompacted)
}

fn log_path(dir: &Path, gen_log_num: u64) -> PathBuf {
    dir.join(format!("{}.log", gen_log_num))
}

/// Returns sorted generation numbers (of log files) in the given directory
fn sorted_gen_list(path: &Path) -> Result<Vec<u64>> {
    let log_ext_slice: (&str, &str) = (".", "log");

    let (dot, name) = log_ext_slice;
    let full_log_ext = String::from(dot) + name;

    let mut generation_list: Vec<u64> = fs::read_dir(&path)?
        .flat_map(|res| -> Result<_> { Ok(res?.path()) })
        .filter(|path| path.is_file() && path.extension().unwrap_or_else(|| OsStr::new("")) == name)
        .flat_map(|path| {
            path.file_name()
                .and_then(OsStr::to_str)
                .map(|s| s.trim_end_matches(full_log_ext.as_str()))
                .map(str::parse::<u64>)
        })
        .flatten()
        .collect();

    generation_list.sort_unstable();

    Ok(generation_list)
}
