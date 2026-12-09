# The `.pak` package format

Specification of the file an app is published and installed as. It implements D-052 (folders
and `.pak` packages), D-066 (`luana-pack`), D-068 (folder apps) and the signature rules
that D-065 (system apps) relies on.

**Status:** version 0, proposed (D-078); changed on 2026-12-09 for the security levels
(R-46). It is a proposal until the user approves it; the
points that need a decision are in section 12.

## 1. What a `.pak` is

A `.pak` is a **ZIP archive** with a **signature block** placed before the central
directory, in the style of Android's APK Signature Scheme v2. Three rules shape
everything else:

1. **Read in place.** The archive is never extracted: the `app://` resolver (D-031) finds
   an entry in an index kept in memory and reads it from the file. A stored entry can be
   mapped as it is; a deflated one is decompressed on the fly.
2. **One signature over the whole file**, not one per entry: nothing in the file can change
   without the signature failing, and no part of the file is left unsigned. (Per-entry
   signing left room for the flaws known as "Janus" on Android.)
3. **One reading.** A file that can be read in two ways is refused: the parser accepts
   only archives where the central directory, the local headers and the signature agree
   (section 4).

A folder app (D-068) has the same layout without being an archive, without a signature,
and always counts as a third-party app.

## 2. Layout of the file

```
+---------------------------+
| local file entries        |  ZIP local headers and data, one per file
+---------------------------+
| signing block             |  section 5
+---------------------------+
| central directory         |  ZIP central directory
+---------------------------+
| end of central directory  |  ZIP EOCD, no comment
+---------------------------+
```

At the root of the archive there must be a file `package.json` (R-11): the manifest, data
and never code, read without running any script (format in `docs/manifest.md`, Phase 4).
Every other file is the app's own resource, reached with `app://` followed by its name.

## 3. Limits and what is not accepted

Everything below is checked at installation and again every time the archive is opened.
A failed check refuses the whole archive, with the error of section 9.

**ZIP features:**

| Allowed | Not accepted |
|---|---|
| methods *stored* (0) and *deflate* (8) | any other method, including encryption |
| UTF-8 names (general purpose bit 11 set or plain ASCII) | other name encodings |
| a single disk | multi-disk archives |
| sizes and offsets below 4 GiB | ZIP64 records |
| sizes written in the headers | data descriptors (general purpose bit 3) |
| no archive comment | a comment after the EOCD |
| extra fields of at most 64 bytes in total, of the types in section 4 | other extra fields |

**Entry names:**

- valid UTF-8, no NUL or other control characters, at most 255 bytes per name and 1024 in
  all the path;
- relative to the root: no leading `/`, no `\`, no empty segment (`//`), no `.` or `..`
  segment, no drive letter;
- no symbolic links (the external attributes must not mark a link, a device or a pipe);
- **no duplicates**, and no two names that differ only in upper and lower case (so the
  archive means the same on every file system and for every developer's tool);
- a name ending in `/` is a directory entry: size zero, method stored; directories do not
  need entries.

**Size limits** (the first values to try; they can be raised by a new version of the
format):

| What | Limit |
|---|---|
| entries in the archive | 20 000 |
| size of one entry, uncompressed | 512 MiB |
| size of the archive | 2 GiB |
| total uncompressed size | 4 GiB |
| compression ratio of one deflated entry | 100 to 1, checked while decompressing |
| total compression ratio | 50 to 1 |
| ratio checks | skipped for entries up to 64 KiB and archives up to 1 MiB uncompressed |

The declared sizes are **never trusted**: decompression stops as soon as it would go past the
declared uncompressed size, or past the limits, and the size produced must equal the declared
one at the end.

## 4. One reading of the archive

The parser reads the archive from the end and checks that the structure closes without
gaps or overlaps:

1. The last 22 bytes are the EOCD (signature `PK\5\6`, no comment, one disk). The same four
   bytes must not appear again in the last 64 KiB, so a second EOCD cannot hide earlier.
2. The central directory starts where the EOCD says, **ends exactly where the EOCD
   starts**, and holds exactly the declared number of entries.
3. The signing block (section 5) ends exactly where the central directory starts.
4. The local entries run from the start of the file up to the start of the signing block
   **with no gap and no overlap**: the entries sorted by offset must follow one another,
   each local header followed by its data and nothing else. Bytes that no entry claims
   are an error: they could hold a second archive or data that is never signed by a
   reader that skips them.
5. For each entry the **local header agrees with the central directory**: signature, method,
   flags, CRC-32, compressed and uncompressed sizes, name and extra field length, and the
   name byte for byte. The data starts right after the local header, as the local header
   says.
6. The CRC-32 of every entry is checked when it is read to the end.

Extra fields: only the "extended timestamp" (`0x5455`) and "Unix extra" (`0x7875`)
are tolerated and ignored; they carry nothing the system uses.

## 5. The signature

### 5.1 The signing block

```
size of block, u64        (everything after this field, magic included: the block is size + 8)
repeated:  length of the pair, u64 | id, u32 | value, (length - 4) bytes
size of block, u64        (the same number)
magic, 16 bytes           "LUANA PAK SIG 01"
```

Numbers are little-endian. The two sizes must be equal and the block must end right at
the central directory. Pair id `0x4C534731` ("LSG1") holds the signature of this
version; unknown ids are ignored (so later versions can add data), but `0x4C534731` must
be present exactly once.

### 5.2 What is signed

The digest covers **everything in the file but the signing block**, in three parts:

1. the local entries (from the start of the file to the start of the signing block);
2. the central directory;
3. the EOCD, in which the "offset of the central directory" is replaced by the offset of the
   signing block, so that the block can be inserted or taken out without changing the
   digest.

Each part is cut in chunks of 1 MiB (the last one shorter). The digest of a chunk is
`SHA-256(0xA5 || length of the chunk as u32 || chunk)`. The digest of the file is
`SHA-256(0x5A || number of chunks as u32 || the digests of all the chunks, in order)`.
Hashing in chunks lets a reader work in parallel and tell where a mismatch is.

### 5.3 What the block contains

The value of pair `0x4C534731`:

```
version, u8                 1
algorithm, u8               1 = Ed25519 over the digest of 5.2
public key, 32 bytes        the signer's Ed25519 public key
signature, 64 bytes         over:  "LUANA PAK SIGNED DATA 01" || digest of the file (32 bytes)
```

There is **one signer** in version 0. The public key identifies the signer: its **key id** is
the first 16 bytes of `SHA-256(public key)`, shown in hexadecimal.

### 5.4 Who is trusted

- **Project keys.** The system image carries the public keys of the project (a list, so a key
  can be retired and replaced). A package signed by one of them is a **system app**: it gets
  the permissions it declares without the dialog (D-065) and may use `system.shell`
  (D-067). The list of project keys is part of the signed system image (D-026) and changes
  only with an update of the system.
- **Developer keys.** Any other valid signature makes a third-party app: it is installed and
  its permissions follow the dialog (D-065, `docs/permissions.md`).
- **Binding of the id to the key (D-068).** The first time an app id is installed, the id is
  bound to the key id of the signer. An app with the same id and another key is
  **refused**, so one app cannot take the place of another and reach its data or its
  permissions. An update must be signed by the same key (key rotation is not in version 0,
  section 12).
- **Missing or invalid signature: the security level decides** (R-46, D-079,
  `docs/security-levels.md`). An unsigned `.pak` or a folder app is refused at the high level,
  needs the user's consent at the medium level and runs at the low level; a `.pak` whose
  signature does not verify is treated the same way, with a stronger warning. The binding of
  the id to the key holds at every level.

A signature proves who published the package and that it has not changed; it does not say
the app is safe. What an app may do is decided by its permissions.

## 6. Installation

`luana-install` (a function of the broker, Phase 3) does the following; any failure stops it
and leaves nothing behind:

1. Open the file read-only and **copy it into a private file** of the broker, so the file
   that is checked is the file that is kept (the source can change while it is read).
2. Parse and check the structure (sections 3 and 4).
3. Verify the signature (section 5.2), find the signer (5.4) and apply the security level
   to the result: refuse, ask the user to consent, or go on (`docs/security-levels.md`).
4. Read `package.json` and run the same manifest checks as `luana-pack`: fields, declared
   permissions (`docs/permissions.md`, section 4), declared network hosts.
5. Check the binding of the id to the key; for an update, check that the version is not
   lower than the installed one (no rollback of an app).
6. Compare the declared permissions with the installed ones and prepare the dialog for the
   new ones (`docs/permissions.md`, section 5.3).
7. Write the native modules, if any (section 7), then move the private file to
   `/var/lib/luana/apps/<id>/app.pak` with a rename, and record the key id, the version,
   the file size and the file digest of 5.2 in the broker's store.

The file belongs to the broker and is read-only to everybody else; an app can read its own
archive only through `app://`.

**At every launch** the host compares the size and the modification time of the file with
the record of the store; if they differ it recomputes the digest and verifies the
signature again, and refuses to run on a mismatch. A full verification is also done at
every update and when the user asks for a check from Settings.

## 7. Native modules of wrapped Electron apps

A `.node` file cannot be loaded from inside an archive (D-052, D-064). At installation,
after the signature check, the entries the manifest lists under `native` are written into
`/var/lib/luana/apps/<id>/native/`, owned by the broker and read-only to every app, with
the name of the entry as the file name and the same path rules as section 3. The files are
checked against the digest of their entry when they are written, and removed with the
app. Loading one needs the `native-code` permission (`docs/permissions.md`).

## 8. What the reader offers

The reader is a Rust library (`pak`, a crate of the Cargo workspace of Phase 3), written
with no `unsafe` code. Its contract:

| Function | Result |
|---|---|
| `Pak::open(file, policy)` | checks the structure and the limits and builds the index; does not verify the signature |
| `Pak::verify()` | computes the digest and verifies the signature; returns the signer |
| `Pak::manifest()` | the bytes of `package.json` |
| `Pak::entry(name)` | the entry, if the name is in the index (an exact match of the normalized name) |
| `Entry::reader()` | a reader of the entry's bytes, with the limits of section 3 |
| `Entry::stored_range()` | the byte range of a stored entry, for mapping and for range requests |

`app://` resolves a request by normalizing the path (the rules of section 3), looking the name
up in the index and answering with the entry; a name that is not in the index is `NotFound`,
whatever it looks like. There is no path that reaches outside the archive, as there is no
file system path involved.

The writer (in `luana-pack`, D-066) makes **reproducible archives**: entries sorted by name,
fixed time stamps, fixed permissions, a fixed deflate level, so that the same folder gives
the same bytes and the same digest.

## 9. Errors

| Error | Cause |
|---|---|
| `Malformed` | a structure that does not close (section 4) or a ZIP feature that is not accepted |
| `UnsafeName` | a name that breaks the rules of section 3 |
| `Duplicate` | a repeated name, or two names that differ only in case |
| `LimitExceeded` | a limit of section 3, with the limit that was passed |
| `HeaderMismatch` | local header and central directory disagree |
| `CrcMismatch` | the CRC-32 of an entry does not match |
| `NoSignature`, `BadSignature` | the block is missing or malformed, or the signature does not verify |
| `IdKeyMismatch` | the app id is bound to another key (section 5.4) |
| `NoManifest`, `BadManifest` | no `package.json` at the root, or it fails the checks |

## 10. Tests

The reader and the installer are tested with archives made to break them, in a corpus kept
in the repository and grown at every flaw found:

- names with `..`, absolute, with `\`, with an empty segment, with control characters, too
  long, in another case, duplicated;
- symbolic links, devices and entries with unknown methods or encryption;
- zip bombs: tiny deflate data that expands past the limits, wrong declared sizes, a ratio
  past the limit, nested overlapping entries;
- two readings: a second EOCD hidden in the last 64 KiB, an archive appended before or after
  the real one, bytes between the entries, an entry that overlaps another, a local header
  that disagrees with the central directory in any field;
- signatures: a changed byte in an entry, in the central directory, in the EOCD, in the
  signing block; the block moved, copied, duplicated or taken out; another key with the
  same app id;
- manifest: missing, invalid, with a permission that is not in the catalog.

Every case must be refused with the error expected, never with a crash, and the parser runs
under a fuzzer on every change of the reader.

## 11. Compatibility

The format has a version in the signing block (5.3). A reader refuses a version it does
not know; a package built for a newer reader says so (`BadSignature` with the reason
"version"). The reader of a newer system keeps reading the older versions as long as they
are not found unsafe.

## 12. Points to decide

The proposal is in brackets:

1. ~~An unsigned `.pak` is refused~~ **Decided by the user (R-46):** what happens to an
   unsigned or altered package depends on the security level (D-079).
2. **Ed25519 with SHA-256**, one signer. (Yes: small keys, fast, one well tested
   implementation; SHA-256 because it is everywhere, including in hardware.)
3. **No key rotation in version 0.** A developer who loses a key publishes under a new id.
   (Yes for now; a proof of rotation signed by the old key can be added in a later version,
   as Android did in scheme v3.)
4. **Limits** of section 3: are 20 000 entries, 512 MiB per entry and 2 GiB per archive
   enough? (Yes for web apps; a game with large assets can ask for a new version of the
   format.)
5. **Full verification at launch** only when the size or the time of the file changed.
   (Yes: a hash of the whole file at every launch would slow large apps; the file belongs
   to the broker and is on the encrypted data partition.)
6. **The project key list in the system image** (section 5.4) and how a project key is
   retired: the procedure is written in Phase 8 together with the update keys.
