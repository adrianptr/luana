//! Size limits of section 3 of `docs/pak-format.md`.

/// The limits a package must stay within; [`Policy::default`] is the specification.
///
/// Tests use smaller values to reach a limit without building a huge archive.
#[derive(Debug, Clone)]
pub struct Policy {
    /// Most entries in an archive.
    pub max_entries: usize,
    /// Largest entry, uncompressed, in bytes.
    pub max_entry_size: u64,
    /// Largest archive file, in bytes.
    pub max_pak_size: u64,
    /// Largest total uncompressed size, in bytes.
    pub max_total_size: u64,
    /// Largest compression ratio of one entry (uncompressed to compressed).
    pub max_entry_ratio: u64,
    /// Largest compression ratio of the whole archive.
    pub max_total_ratio: u64,
    /// Entries (and archives) at or below this uncompressed size escape the ratio checks:
    /// a small file cannot hurt, and tiny files of zeros compress very well.
    pub ratio_floor: u64,
}

impl Default for Policy {
    fn default() -> Self {
        const MIB: u64 = 1024 * 1024;
        Self {
            max_entries: 20_000,
            max_entry_size: 512 * MIB,
            max_pak_size: 2048 * MIB,
            max_total_size: 4096 * MIB,
            max_entry_ratio: 100,
            max_total_ratio: 50,
            ratio_floor: 64 * 1024,
        }
    }
}
