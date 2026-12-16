use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Result as IOResult, Seek, SeekFrom, Write},
};

use crate::Result;

#[derive(Debug)]
/// A representation of a [`BufReader`] with position
pub struct BufReaderWithPos<R: Read + Seek> {
    pub reader: BufReader<R>,
    pub position: u64,
}

impl<R: Read + Seek> BufReaderWithPos<R> {
    pub fn new(mut inner: R) -> Result<Self> {
        let position = inner.seek(SeekFrom::Current(0))?;

        Ok(BufReaderWithPos {
            reader: BufReader::new(inner),
            position,
        })
    }
}

impl<R: Read + Seek> Read for BufReaderWithPos<R> {
    fn read(&mut self, buf: &mut [u8]) -> IOResult<usize> {
        let num_read_bytes = self.reader.read(buf)?;

        self.position += num_read_bytes as u64;

        Ok(num_read_bytes)
    }
}

impl<R: Read + Seek> Seek for BufReaderWithPos<R> {
    fn seek(&mut self, pos: SeekFrom) -> IOResult<u64> {
        self.position = self.reader.seek(pos)?;

        Ok(self.position)
    }
}

/// A representation of a [`BufWriter`] with position
pub struct BufWriterWithPos<R: Write + Seek> {
    writer: BufWriter<R>,
    pub position: u64,
}

pub const DEFAULT_FILE_NAME: &str = "default_kvs.log";

impl Default for BufWriterWithPos<File> {
    fn default() -> Self {
        let file = File::create(DEFAULT_FILE_NAME).expect("Failed to create file");

        Self {
            writer: BufWriter::new(file),
            position: 0,
        }
    }
}

impl<R: Write + Seek> BufWriterWithPos<R> {
    pub fn new(mut inner: R) -> Result<Self> {
        let position = inner.seek(SeekFrom::Current(0))?;

        Ok(BufWriterWithPos {
            writer: BufWriter::new(inner),
            position,
        })
    }
}

impl<R: Write + Seek> Write for BufWriterWithPos<R> {
    fn write(&mut self, buf: &[u8]) -> IOResult<usize> {
        let num_written_bytes = self.writer.write(buf)?;

        self.position += num_written_bytes as u64;

        Ok(num_written_bytes)
    }

    fn flush(&mut self) -> IOResult<()> {
        self.writer.flush()
    }
}

impl<R: Write + Seek> Seek for BufWriterWithPos<R> {
    fn seek(&mut self, pos: SeekFrom) -> IOResult<u64> {
        self.position = self.writer.seek(pos)?;

        Ok(self.position)
    }
}
