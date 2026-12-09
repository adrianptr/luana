//! The audit log: append-only, rotated by size (`docs/permissions.md`, section 11).

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// Size at which the file is rotated.
const MAX_SIZE: u64 = 10 * 1024 * 1024;
/// Files kept, the current one included.
const FILES: u32 = 5;

/// The log file and its rotations.
#[derive(Debug)]
pub struct AuditLog {
    path: PathBuf,
    file: File,
    size: u64,
    max_size: u64,
}

impl AuditLog {
    /// Opens (or creates) the log; only the broker can read or write it.
    pub fn open(path: impl Into<PathBuf>) -> io::Result<Self> {
        Self::open_with(path, MAX_SIZE)
    }

    /// Like [`AuditLog::open`], with another size to rotate at (for tests).
    pub fn open_with(path: impl Into<PathBuf>, max_size: u64) -> io::Result<Self> {
        let path = path.into();
        let (file, size) = Self::open_file(&path)?;
        Ok(Self {
            path,
            file,
            size,
            max_size,
        })
    }

    fn open_file(path: &Path) -> io::Result<(File, u64)> {
        let file = OpenOptions::new()
            .append(true)
            .create(true)
            .mode(0o600)
            .open(path)?;
        let size = file.metadata()?.len();
        Ok((file, size))
    }

    fn numbered(&self, number: u32) -> PathBuf {
        let mut name = self.path.clone().into_os_string();
        name.push(format!(".{number}"));
        PathBuf::from(name)
    }

    fn rotate(&mut self) -> io::Result<()> {
        for number in (1..FILES - 1).rev() {
            let from = self.numbered(number);
            if from.exists() {
                fs::rename(from, self.numbered(number + 1))?;
            }
        }
        fs::rename(&self.path, self.numbered(1))?;
        (self.file, self.size) = Self::open_file(&self.path)?;
        Ok(())
    }

    /// Writes one line and makes it durable before returning.
    pub fn append(&mut self, line: &str) -> io::Result<()> {
        let length = line.len() as u64 + 1;
        if self.size > 0 && self.size + length > self.max_size {
            self.rotate()?;
        }
        writeln!(self.file, "{line}")?;
        self.file.sync_data()?;
        self.size += length;
        Ok(())
    }
}
