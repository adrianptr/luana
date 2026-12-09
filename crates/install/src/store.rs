//! The broker's store of installed apps, on the data partition (`docs/pak-format.md`
//! section 6). Everything here belongs to the broker's user; no app can read it.
//!
//! ```text
//! <root>/apps/<id>/app.pak        the package, read-only
//! <root>/apps/<id>/record.json    key id, version, size, digest, state
//! <root>/bindings/<id>            key id the app id is bound to, or "none" (D-068)
//! <root>/consents/<id>            digests the user consented to at the medium level
//! <root>/tmp/                     private copies being checked
//! ```

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::decision::AppState;
use crate::manifest::{Version, valid_id};

/// What is remembered of an installed app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// Key id of the signer, in hexadecimal; none for unsigned and altered packages.
    pub key_id: Option<String>,
    /// Installed version.
    pub version: Version,
    /// Size of the file, to notice a change at launch.
    pub size: u64,
    /// Digest of section 5.2, in hexadecimal.
    pub digest: String,
    /// State at installation.
    pub state: AppState,
}

impl Record {
    fn to_json(&self) -> String {
        serde_json::json!({
            "key_id": self.key_id,
            "version": self.version.to_string(),
            "size": self.size,
            "digest": self.digest,
            "state": self.state.as_str(),
        })
        .to_string()
    }

    fn from_json(bytes: &[u8]) -> Option<Self> {
        let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
        Some(Self {
            key_id: value.get("key_id")?.as_str().map(str::to_owned),
            version: Version::parse(value.get("version")?.as_str()?)?,
            size: value.get("size")?.as_u64()?,
            digest: value.get("digest")?.as_str()?.to_owned(),
            state: AppState::parse(value.get("state")?.as_str()?)?,
        })
    }
}

/// The store.
#[derive(Debug, Clone)]
pub struct Store {
    root: PathBuf,
}

fn invalid_id() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "not a valid app id")
}

impl Store {
    /// Opens the store at `root`, creating its directories (private to the broker).
    pub fn open(root: impl Into<PathBuf>) -> io::Result<Self> {
        let store = Self { root: root.into() };
        for dir in ["apps", "bindings", "consents", "tmp"] {
            fs::create_dir_all(store.root.join(dir))?;
        }
        fs::set_permissions(&store.root, fs::Permissions::from_mode(0o700))?;
        Ok(store)
    }

    /// Where the package of an installed app is kept.
    pub fn pak_path(&self, id: &str) -> io::Result<PathBuf> {
        if !valid_id(id) {
            return Err(invalid_id());
        }
        Ok(self.root.join("apps").join(id).join("app.pak"))
    }

    /// The record of an installed app.
    pub fn record(&self, id: &str) -> io::Result<Option<Record>> {
        let path = self.pak_path(id)?.with_file_name("record.json");
        match fs::read(path) {
            Ok(bytes) => Record::from_json(&bytes)
                .map(Some)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "damaged record")),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err),
        }
    }

    /// The key id the app id is bound to: `Some(None)` means bound to no key.
    pub fn binding(&self, id: &str) -> io::Result<Option<Option<String>>> {
        if !valid_id(id) {
            return Err(invalid_id());
        }
        match fs::read_to_string(self.root.join("bindings").join(id)) {
            Ok(text) => Ok(Some((text != "none").then_some(text))),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err),
        }
    }

    /// Whether the user consented to this digest of this app.
    pub fn has_consent(&self, id: &str, digest: &str) -> io::Result<bool> {
        if !valid_id(id) {
            return Err(invalid_id());
        }
        match fs::read_to_string(self.root.join("consents").join(id)) {
            Ok(text) => Ok(text.lines().any(|line| line == digest)),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(err) => Err(err),
        }
    }

    /// Removes an app with its binding and consents, so the id can be installed again
    /// with another key (D-068).
    pub fn remove(&self, id: &str) -> io::Result<()> {
        if !valid_id(id) {
            return Err(invalid_id());
        }
        for path in [
            self.root.join("bindings").join(id),
            self.root.join("consents").join(id),
        ] {
            match fs::remove_file(path) {
                Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
                _ => {}
            }
        }
        match fs::remove_dir_all(self.root.join("apps").join(id)) {
            Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
            _ => Ok(()),
        }
    }

    /// A new private file for a copy being checked.
    pub(crate) fn new_temp(&self) -> io::Result<(PathBuf, File)> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let name = format!(
            "{}-{}-{nanos}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let path = self.root.join("tmp").join(name);
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)?;
        Ok((path, file))
    }

    /// Puts a checked private copy in place, then writes the binding, the record and the
    /// consent. The rename is last for the file, so a crash leaves the old app whole.
    pub(crate) fn commit(
        &self,
        temp: &Path,
        id: &str,
        record: &Record,
        consent: bool,
    ) -> io::Result<()> {
        let pak_path = self.pak_path(id)?;
        let dir = pak_path.parent().ok_or_else(invalid_id)?;
        fs::create_dir_all(dir)?;
        fs::set_permissions(temp, fs::Permissions::from_mode(0o400))?;
        fs::rename(temp, &pak_path)?;
        if self.binding(id)?.is_none() {
            let bound = record.key_id.as_deref().unwrap_or("none");
            self.write_atomic(&self.root.join("bindings").join(id), bound.as_bytes())?;
        }
        if consent {
            let path = self.root.join("consents").join(id);
            let mut file = OpenOptions::new()
                .append(true)
                .create(true)
                .mode(0o600)
                .open(path)?;
            writeln!(file, "{}", record.digest)?;
        }
        self.write_atomic(&dir.join("record.json"), record.to_json().as_bytes())
    }

    fn write_atomic(&self, target: &Path, bytes: &[u8]) -> io::Result<()> {
        let (temp, mut file) = self.new_temp()?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(temp, target)
    }
}
