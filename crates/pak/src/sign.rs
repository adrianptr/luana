//! Digest and signature of a package (section 5 of `docs/pak-format.md`).

use ed25519_dalek::{Signature, VerifyingKey};
use sha2::{Digest, Sha256};

use crate::error::PakError;
use crate::source::Source;
use crate::zip::Pak;

/// Size of the chunks the digest is computed on.
const CHUNK: u64 = 1024 * 1024;
const SIGNED_DATA_PREFIX: &[u8] = b"LUANA PAK SIGNED DATA 01";
const VERSION: u8 = 1;
const ALGORITHM_ED25519: u8 = 1;
const VALUE_SIZE: u64 = 1 + 1 + 32 + 64;

/// The signer of a package whose signature verified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signer {
    /// The Ed25519 public key.
    pub public_key: [u8; 32],
    /// The digest of the file that was signed (section 5.2).
    pub digest: [u8; 32],
}

impl Signer {
    /// The first 16 bytes of `SHA-256(public key)`: what an app id is bound to.
    pub fn key_id(&self) -> [u8; 16] {
        let hash = Sha256::digest(self.public_key);
        let mut id = [0_u8; 16];
        id.copy_from_slice(&hash[..16]);
        id
    }

    /// The key id in lowercase hexadecimal.
    pub fn key_id_hex(&self) -> String {
        self.key_id()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

impl<S: Source> Pak<S> {
    /// The digest of section 5.2: everything but the signing block, in chunks of 1 MiB.
    ///
    /// Works with or without a signing block, so a signer can compute it before signing.
    pub fn digest(&self) -> Result<[u8; 32], PakError> {
        let source = self.source();
        let total = source.size();
        let directory = self.directory_offset();
        let entries_end = self.entries_end();
        let eocd_start = total - 22;

        let mut chunk_digests = Vec::new();
        let mut buffer = vec![0_u8; CHUNK as usize];
        for (start, end) in [(0, entries_end), (directory, eocd_start)] {
            let mut at = start;
            while at < end {
                let len = (end - at).min(CHUNK) as usize;
                source.read_at(at, &mut buffer[..len])?;
                chunk_digests.push(chunk_digest(&buffer[..len]));
                at += len as u64;
            }
        }
        // The end record names the start of the signing block (or of the directory, when
        // there is none), so that inserting or removing the block keeps the digest.
        let mut eocd = [0_u8; 22];
        source.read_at(eocd_start, &mut eocd)?;
        eocd[16..20].copy_from_slice(&(entries_end as u32).to_le_bytes());
        chunk_digests.push(chunk_digest(&eocd));

        let mut top = Sha256::new();
        top.update([0x5A]);
        top.update((chunk_digests.len() as u32).to_le_bytes());
        for digest in &chunk_digests {
            top.update(digest);
        }
        Ok(top.finalize().into())
    }

    /// Checks the signature: returns who signed, or why the signature does not hold.
    ///
    /// This does not say whether the signer is trusted nor whether the id is bound to
    /// that key; the caller decides with the security level (section 5.4).
    pub fn verify(&self) -> Result<Signer, PakError> {
        let block = self.signing_block().ok_or(PakError::NoSignature)?;
        let (offset, length) = block.signature;
        if length != VALUE_SIZE {
            return Err(PakError::BadSignature("signature pair has the wrong size"));
        }
        let mut value = [0_u8; VALUE_SIZE as usize];
        self.source().read_at(offset, &mut value)?;
        if value[0] != VERSION {
            return Err(PakError::BadSignature("unknown signature version"));
        }
        if value[1] != ALGORITHM_ED25519 {
            return Err(PakError::BadSignature("unknown signature algorithm"));
        }
        let mut public_key = [0_u8; 32];
        public_key.copy_from_slice(&value[2..34]);
        let mut raw_signature = [0_u8; 64];
        raw_signature.copy_from_slice(&value[34..]);

        let digest = self.digest()?;
        let key = VerifyingKey::from_bytes(&public_key)
            .map_err(|_| PakError::BadSignature("invalid public key"))?;
        let signature = Signature::from_bytes(&raw_signature);
        let mut signed = SIGNED_DATA_PREFIX.to_vec();
        signed.extend_from_slice(&digest);
        // `verify_strict` also refuses weak keys and malleable signatures.
        key.verify_strict(&signed, &signature)
            .map_err(|_| PakError::BadSignature("the signature does not match the contents"))?;
        Ok(Signer { public_key, digest })
    }
}

/// The bytes a signer signs for a given file digest.
pub fn signed_data(digest: &[u8; 32]) -> Vec<u8> {
    let mut signed = SIGNED_DATA_PREFIX.to_vec();
    signed.extend_from_slice(digest);
    signed
}

/// The value of the signature pair for a public key and its signature.
pub fn signature_pair_value(public_key: &[u8; 32], signature: &[u8; 64]) -> Vec<u8> {
    let mut value = vec![VERSION, ALGORITHM_ED25519];
    value.extend_from_slice(public_key);
    value.extend_from_slice(signature);
    value
}

fn chunk_digest(chunk: &[u8]) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update([0xA5]);
    hash.update((chunk.len() as u32).to_le_bytes());
    hash.update(chunk);
    hash.finalize().into()
}
