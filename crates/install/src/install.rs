//! `luana-install`: from a file to an installed app (`docs/pak-format.md` section 6).

use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use pak::{FileSource, Pak, PakError, Policy};

use crate::decision::{AppState, Decision, SecurityLevel, decide};
use crate::manifest::Manifest;
use crate::store::{Record, Store};

/// The keys the system trusts as its own (section 5.4), from the signed system image.
#[derive(Debug, Clone, Default)]
pub struct Trust {
    /// Public keys of the project.
    pub project_keys: Vec<[u8; 32]>,
}

/// What the user is told before consenting (medium level).
#[derive(Debug, Clone)]
pub struct ConsentRequest {
    /// App id.
    pub id: String,
    /// Name to show.
    pub name: String,
    /// `Unsigned` or `Altered`.
    pub state: AppState,
    /// Whether to use the stronger warning.
    pub strong: bool,
}

/// Why an installation did not happen.
#[derive(Debug)]
pub enum InstallError {
    /// The package failed the reader.
    Pak(PakError),
    /// `package.json` failed the checks.
    BadManifest(String),
    /// The security level does not allow this state.
    Refused(AppState, SecurityLevel),
    /// The user did not consent.
    ConsentDenied,
    /// The app id is bound to another key.
    Conflict,
    /// The version is lower than the installed one.
    Rollback,
    /// The store could not be read or written.
    Io(io::Error),
}

impl fmt::Display for InstallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pak(err) => write!(f, "{err}"),
            Self::BadManifest(why) => write!(f, "bad package.json: {why}"),
            Self::Refused(state, level) => {
                write!(
                    f,
                    "a {} app is refused at the {level:?} level",
                    state.as_str()
                )
            }
            Self::ConsentDenied => write!(f, "the user did not consent"),
            Self::Conflict => write!(f, "the app id is bound to another key"),
            Self::Rollback => write!(f, "the version is lower than the installed one"),
            Self::Io(err) => write!(f, "store error: {err}"),
        }
    }
}

impl std::error::Error for InstallError {}

impl From<io::Error> for InstallError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<PakError> for InstallError {
    fn from(err: PakError) -> Self {
        Self::Pak(err)
    }
}

/// The result of a successful installation.
#[derive(Debug, Clone)]
pub struct Installed {
    /// The record written to the store.
    pub record: Record,
    /// App id.
    pub id: String,
    /// Name to show.
    pub name: String,
}

/// Removes the private copy unless it was moved into the store.
struct TempGuard(PathBuf);

impl Drop for TempGuard {
    fn drop(&mut self) {
        // After a successful rename the path is gone and this does nothing.
        let _ = std::fs::remove_file(&self.0);
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Copies the file into a private file, so what is checked is what is kept.
fn private_copy(store: &Store, source: &Path) -> Result<(TempGuard, u64), InstallError> {
    let limit = Policy::default().max_pak_size;
    let (path, mut destination) = store.new_temp()?;
    let guard = TempGuard(path);
    let mut input = File::open(source)?.take(limit + 1);
    let size = io::copy(&mut input, &mut destination)?;
    if size > limit {
        return Err(PakError::LimitExceeded("archive size").into());
    }
    destination.sync_all()?;
    Ok((guard, size))
}

/// Installs or updates the app in `source`.
///
/// `consent` is called, with nothing of the app having run, when the medium level needs
/// the user's consent; it must show the system dialog and return the user's answer.
pub fn install(
    store: &Store,
    source: &Path,
    trust: &Trust,
    level: SecurityLevel,
    consent: &dyn Fn(&ConsentRequest) -> bool,
) -> Result<Installed, InstallError> {
    let (guard, size) = private_copy(store, source)?;
    let pak = Pak::open(FileSource::new(File::open(&guard.0)?)?)?;

    // 1. The state of the package, from its signature.
    let (mut state, signer_key) = match pak.verify() {
        Ok(signer) => {
            let system = trust.project_keys.contains(&signer.public_key);
            (
                if system {
                    AppState::System
                } else {
                    AppState::Signed
                },
                Some(signer.key_id_hex()),
            )
        }
        Err(PakError::NoSignature) => (AppState::Unsigned, None),
        Err(PakError::BadSignature(_)) => (AppState::Altered, None),
        Err(err) => return Err(err.into()),
    };
    let digest = hex(&pak.digest()?);

    // 2. The manifest.
    let manifest = Manifest::parse(&pak.manifest()?).map_err(InstallError::BadManifest)?;

    // 3. The binding of the id to the key holds at every level (D-068).
    if let Some(bound) = store.binding(&manifest.id)?
        && bound != signer_key
    {
        state = AppState::Conflict;
    }

    // 4. The security level.
    let mut consented = false;
    match decide(state, level) {
        Decision::Run => {}
        Decision::Refuse if state == AppState::Conflict => return Err(InstallError::Conflict),
        Decision::Refuse => return Err(InstallError::Refused(state, level)),
        Decision::AskConsent { strong } => {
            consented = true;
            if !store.has_consent(&manifest.id, &digest)? {
                let request = ConsentRequest {
                    id: manifest.id.clone(),
                    name: manifest.name.clone(),
                    state,
                    strong,
                };
                if !consent(&request) {
                    return Err(InstallError::ConsentDenied);
                }
            }
        }
    }

    // 5. No rollback of an app.
    if let Some(installed) = store.record(&manifest.id)?
        && manifest.version < installed.version
    {
        return Err(InstallError::Rollback);
    }

    let record = Record {
        key_id: signer_key,
        version: manifest.version,
        size,
        digest,
        state,
    };
    store.commit(&guard.0, &manifest.id, &record, consented)?;
    Ok(Installed {
        record,
        id: manifest.id,
        name: manifest.name,
    })
}
