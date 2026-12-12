# ROADMAP.md — Project status

Steps done and steps to do, to give an overall and per-phase status.
Update rules in `AGENTS.md` §3: this file describes only the current state.

**Phase states:** `proposed` → `approved` → `in progress` → `completed` (or `suspended`).
Work happens only on `approved` or `in progress` phases.

## Overall status

Order **from the bottom up** (D-022): first the system, then what runs on top of it.
Phases are carried out **one at a time**, in order (D-021).

| Phase | Title | Status |
|---|---|---|
| 0 | Foundations and decisions | `in progress` |
| 1 | Base system: Yocto, kernel, boot | `completed` |
| 2 | Graphics stack: EGL/GLES, compositor, WPE WebKit from the fork | `in progress` |
| 3 | Broker, permissions and `.pak` packages (in the image) | `in progress` |
| 4 | App runtime: web app host, `system` object, `app://`, memory manager, Electron wrapper | `proposed` |
| 5 | Shell, visual style and system dialogs | `proposed` |
| 6 | System applications | `proposed` |
| 7 | Android-based arm64 mobile (Pixel 6a, then Oppo A74) | `proposed` |
| 8 | Installation, setup, updates and release images | `proposed` |
| 9 | Ecosystem: interoperability between devices | `proposed` |
| 10 | Tests on real hardware (last) | `approved` |

**Next step:** Phase 1 is completed (2026-12-09); the checks on real hardware are in
Phase 10, at the end (the user's choice). Next: Phase 3, approved by the user
(2026-12-09), starting with the specification of the permission model.
One step at a time, with the user's confirmation. The application model is decided and
approved (2026-12-08); WebKit is built on the current PC (D-034), with the free disk
space as the limit to watch.

---

## Open decisions

To be settled with the user before starting the phases indicated. Once decided, they
move to `MEMORY.md` as a `confirmed` entry and leave this list.

- [ ] **DA-12 — Ecosystem between devices** *(blocks Phase 9; affects Phases 3, 4, 6)*
  Decided (2026-12-09, D-076): local network and Bluetooth only, with the design ready
  for external networks. Still to decide: (b) network discovery with mDNS (re-enabling
  `zeroconf`) or with an own announcement; (c) compatibility with devices that do not
  run Luana (e.g. the KDE Connect protocol) or an ecosystem reserved to Luana only;
  (d) order of the features listed in D-033.

---

## Phase 0 — Foundations and decisions · `in progress`

- [x] Repository `luana` with main branch `main`, GPL-3.0 license (D-020)
- [x] Final name **Luana** (2026-12-08, replacing Luán), logo unchanged, a crescent
      moon with two stars; every name in the repository updated, image built and
      tested in QEMU (D-062)
- [x] GitHub repository renamed to `adrianptr/luana` by the user (2026-12-08); the
      `HOMEPAGE` check of `tools/lint.sh` passes
- [ ] The user renames the local folder to `luana`; after moving it, delete
      `build/tmp` once (BitBake refuses a moved `TMPDIR`; `sstate-cache` is kept) and
      copy the keys from `~/.config/luan` to `~/.config/luana` on the other build hosts
- [x] Governance documents: `AGENTS.md`, `MEMORY.md`, `ROADMAP.md`
- [x] Architecture decided and approved: system built from source with Yocto, Rust,
      own compositor, mediated operations without root (D-005, D-080), immutable A/B
      updates (D-005…D-022)
- [x] Repository in English: code, documentation and commits (D-037)
- [x] Code style rule in `AGENTS.md` §7, checks in `tools/lint.sh`, existing code
      reviewed (D-046)
- [x] Web application model chosen by the user (2026-12-08): every app is a web app in
      JavaScript on WPE WebKit, no Lua, no Electron; the global `system` object,
      `include()`/`includeAsync()`, `app://`, folder and `.pak` apps; shell, dialogs
      and setup as web apps (R-29…R-31, R-37…R-41, D-029…D-031, D-049…D-055,
      D-066). Electron's architecture, `file://`, asar and TypeScript were considered
      the same day and set aside by the user
- [x] Memory model of web apps (R-43, D-063), Electron wrapper with Node.js native
      modules (R-44, D-064), permissions at first launch (R-45, D-065), system shell
      (D-067); `README.md` updated
- [x] `AGENTS.md` v1.9 (the user's authorizations, 2026-12-08): name, §1, §5.1, §7
      (JavaScript, global `system` object, Electron wrapper); `tools/lint.sh` checks
      JavaScript, HTML and CSS (D-046)
- [x] Approval of D-029, D-030, D-031, D-049 and D-053, with callbacks next to
      promises (the user, 2026-12-08)
- [x] Approval of D-050 and D-052, which closes DA-05 (the user, 2026-12-08)
- [x] Approval of D-055 and D-065 (the user, 2026-12-08)
- [x] Approval of D-063, D-064 and D-066 (the user, 2026-12-08); the memory budgets of
      D-063 are fixed after the measurements of Phases 2 and 4
- [x] Approval of D-042 (details), D-043, D-044 and D-046 (details), already in use and
      tested in QEMU (the user, 2026-12-08)
- [x] Approval of D-045: `systemui` built from JavaScript classes, no custom HTML
      elements, `destroy()` (the user, 2026-12-08)
- [x] Luana folder apps without packaging, the same as packaged apps (D-068, the
      user's choice, 2026-12-08); Electron apps get their own development stack in the
      wrapper
- [x] Build host: the current PC stays, WebKit is tried on it at the start of Phase 2
      (the user's choice, 2026-12-09, D-034; closes DA-11)
- [x] Reference mobile devices: Pixel 6a, then Oppo A74 (the user's choice, 2026-12-09,
      D-075; closes DA-03)

## Phase 1 — Base system: Yocto, kernel, boot · `completed` (2026-12-09)

Goal: an amd64 image built from source that boots in QEMU from UEFI and from BIOS, with
boot menu, A/B partitions and the drivers for modern hardware; what needs real devices
is in Phase 10.

**Steps:**
- [x] 1. Configure Yocto 6.0 "Wrynose" (LTS) with kas and create the
      `meta-luana` and `meta-luana-desktop` layers (D-012, D-024); bitbake
      reads the configuration without errors. Confirmed by the first full build
      (2026-11-11).
- [x] 2. Minimal image: Linux 6.18 LTS kernel, glibc, systemd; boot in QEMU/UEFI up to a
      text terminal (D-015, D-016)
  - [x] 2a. Image recipe, machine and partition layout written
  - [x] 2b. First build and boot in QEMU on the build host (D-034)
- [x] 3. Kernel configuration for modern hardware (audio, Bluetooth, Wi‑Fi, Intel/AMD
      GPU) and firmware from linux-firmware, each with its reason (R-04, D-025); the
      services that make it usable
  - [x] 3a. Intel SOF audio firmware recipe (`sof-bin` 2026.09.2, D-039); listening
        test in Phase 10
  - [x] 3b. Intel microcode recipe, early microcode loading (with step 4c.1, D-043);
        real check in Phase 10, check 10.17
  - [x] 3c. Hardware services (the user's request: before the hardware session):
        NetworkManager with wpa_supplicant and ModemManager (wired, Wi‑Fi, mobile
        broadband, phone tethering), BlueZ, PipeWire with WirePlumber; command-line
        test tools in development images; sound card in `tools/run-qemu.sh` (D-061);
        built and tested in QEMU (2026-11-22)
- [x] 4. A/B partition layout with dm-verity, encrypted data partition, RAUC (D-018, D-026)
  - [x] 4a. Disk layout: ESP, A/B slots, BIOS space, encrypted data partition created on
        first boot
  - [x] 4b. Slot selection in GRUB and signed RAUC updates
  - [x] 4c. erofs + dm-verity system, systemd initramfs, unified kernel image (UKI) per
        slot, persistent `/etc` (plan in D-042)
    - [x] 4c.1 systemd initramfs with early Intel and AMD microcode (together with 3b,
          D-043)
    - [x] 4c.2 persistent `/etc`: overlay on the data partition, update conflicts
          reported (D-044)
    - [x] 4c.3 erofs system verified by dm-verity: root hash per slot on the EFI
          partition, written by the bundle hook; a corrupted block stops the boot
          (D-047)
    - [x] 4c.4 UKI per slot on the EFI partition (two profiles, @0 slot A and @1 slot
          B), plus separate kernel + initramfs for BIOS boot; lz4hc slots (D-048)
  - [x] 4d. Data unlocking: password and recovery key (without TPM, R-27), set with
        `luana-data-key`; memory of the key derivation limited for old PCs; 3
        boot attempts per slot, so a PC switched off at the password prompt does not
        fall back (D-058). TPM as an extra method in Phase 8
  - [x] 4e. BIOS boot with GRUB in the same image (R-26): `boot.img` and `core.img`
        written after wic, same menu and slots as UEFI, `tools/run-qemu.sh --bios`
        (D-059); real BIOS and CSM firmwares in Phase 10, check 10.2
- [x] 5. GRUB boot menu (D-009):
  - [x] 5a. Logo and theme in `branding/`, with preview (D-023; final logo D-062)
  - [x] 5b. Theme in the image: `luana-grub-theme` recipe with the Inter `.pf2`
        fonts, graphical menu from UEFI and BIOS; Windows and other systems found by
        GRUB at every boot, without `os-prober` (the user's choice); no decompressor
        messages on BIOS (D-060)
- [x] 6. The checks that need real hardware moved to Phase 10, at the end of the roadmap
      (the user's choice, 2026-12-09); every step that leaves one adds a row there (D-040)

**Next steps:**
- [x] Guide and scripts for the build host and the emulator (`docs/development.md`,
      `tools/setup-host.sh`, `tools/build.sh`, `tools/run-qemu.sh`, D-028)
- [x] One-command setup of a new build host (the user's request, 2026-11-14, D-057):
      `tools/setup-host.sh` installs every dependency (Yocto, emulator, kas, style
      tools, branding), checks the result and the file system; dependencies and build
      steps in `README.md`
  - [x] Script and documentation written; checked with ShellCheck and a run with
        stubbed `sudo`/`pipx`
  - [x] Real run on the build host (Debian 13),
        then full build there (2026-11-14): every check of the script passed,
        `tools/lint.sh` clean, build and full QEMU test of this branch passed
- [x] First full build and boot in QEMU on the build host
  - [x] First full build (2026-11-11)
  - [x] Boot in QEMU with `tools/run-qemu.sh` (2026-11-12): login, encrypted data
        partition, slot A confirmed by RAUC, data persistent after reboot
- [x] Test in QEMU of an A/B update with a RAUC bundle and of the automatic rollback to
      the previous version (2026-11-12)
- [x] Dual boot test in QEMU with Windows installed (UEFI, Windows 10 on a GPT disk):
      menu entry found and Windows booted from it (2026-12-09, D-060)
- [x] Dual boot test from BIOS in QEMU with a Windows installed in legacy mode: GRUB made
      no entry from BIOS, now it does (`ntfs`, `chain`, `drivemap`, D-074); Windows 10
      booted from the menu (2026-12-09)
- [x] Every component with its reason recorded (AGENTS.md §5.5): inventory of the
      current image and removal of the superfluous packages (2026-11-12, D-038); to be
      kept up to date at every new package
- [x] Check of the EFI partition at every boot (`fsck.vfat`, D-038)
- [x] The PC restarts by itself (`systemd.crash_action=reboot`) when a corrupted
      system block stops the boot, so the rollback needs no manual reset (the user's
      choice, D-047; tested in QEMU 2026-11-12)
- [x] `do_kernel_configcheck` warning on `USB_SERIAL_FTDI_SIO`: `wwan.cfg` lowered the
      USB serial core to a module; now built in as in `common-pc` (2026-12-08, D-041)
- [x] `dbus-daemon` "Failed to drop supplementary groups" message understood: harmless,
      dbus already runs as `messagebus` and only warns; left as it is (2026-12-08,
      D-038)
- [x] Swap decided (2026-12-09, D-070): zram only, no disk swap; kernel fragment,
      `luana-memory` package and sysctl written, options checked against Kconfig
  - [x] Build and QEMU test: `/dev/zram0` active with zstd, PSI files in
        `/proc/pressure`, no failed units (2026-12-09)
- [ ] Vulnerability monitoring process for the components (D-012, D-072)
  - [x] `tools/build.sh --cve-check` and `kas/cve-check.yml`, off by default; the
        fragment is parsed by BitBake (2026-12-09)
  - [ ] First report: needs the download of the CVE databases (about 8 GB), when the user
        decides
  - [x] Process written in D-072 approved (2026-12-09)
- [x] Remove from the slot the unused GRUB packages: `grub-efi`, `grub-bootconf`,
      `grub-common`, about 25 MB (2026-12-08, D-048); full QEMU test passed
- [x] Update GRUB, `grub.cfg`, the theme and GRUB's BIOS code (`boot.img`, `core.img`)
      with the update bundle, only when they change, new name then swap, two areas in
      `bios_grub` (2026-12-08, D-069)
- [x] Size budget: NVIDIA firmware kept to the GSP version the kernel loads, slot from
      522 MB to 480 MB (2026-12-09, D-071)
- [x] Size budget, initramfs: 19.1 MiB to 13.3 MiB with zstd level 19; files left in
      place (2026-12-09, D-073)
- [x] Measure image size and idle memory; recorded in `MEMORY.md` (QEMU, 2026-12-09:
      slot 480 MB, 81 MiB of RAM, D-038); on real hardware in Phase 10, check 10.19
- [x] Regenerate `branding/previews/grub-menu.png` with the English menu texts
      (2026-11-12, Inter 4.1 from the official release, D-046)

## Phase 2 — Graphics stack: EGL/GLES, compositor, WPE WebKit from the fork · `in progress`

Approved by the user on 2026-12-10, in this order (each step needs the previous one; each
is proven in the image in QEMU, D-083):

- [x] Fork `adrianptr/WebKit` with work branch `project-os/2.54` from
      `webkitglib/2.54` (D-019); aligned with the official branch on 2026-12-10 (2.54.4)
- [x] 1. Mesa (EGL, OpenGL ES 2/3) in the image (2026-12-10: `kmscube` draws in QEMU with
      llvmpipe, OpenGL ES 3.2, Mesa 26.0.5; in `tools/test-image.sh`); without a usable GPU, WebKit's CPU
      drawing into shared-memory buffers, Smithay's pixman renderer, llvmpipe only as a
      fallback for WebGL (D-050); a test program draws through EGL in QEMU
- [x] 2. WPE WebKit recipe that builds from the fork (`-DPORT=WPE`, D-051), pinned to the
      2.54.4 release commit; built and installed in the image, library check in
      `tools/test-image.sh` (the media, ATK and other options left out are listed in D-051)
- [ ] 3. Minimal Rust/Smithay compositor (D-007, D-013), tested in the image: protocol, window
      list and the DRM output (CPU drawing, one frame shown in QEMU) are done, with the unit;
      the windows are drawn from their shared-memory buffers (cascade layout, code written
      and clippy-clean, not yet proven in QEMU: needs a client window in `tools/test-image.sh`);
      the input layer is left
- [ ] 4. A Rust test host that shows a local page in a window, first with the Wayland
      platform that WPE includes (only to prove the stack): in QEMU
- [ ] 5. Own WPEPlatform implementation (`WPEDisplay`, `WPEView`, `WPEToplevel`) set as the
      primary display, `linux-dmabuf` for GPU buffers and shared memory without a GPU
      (D-050, D-055); built-in Wayland and DRM platforms left out of the fork's build;
      in QEMU and on real hardware (Phase 10)
- [ ] 6. Finishing: inventory of the known vulnerabilities of the starting version and
      check that they are all fixed in the fork; documented procedure for each official
      security release (re-apply our patches, new tag of the fork); hardening (unneeded
      WebKit features disabled, restrictive build options, which also saves memory, D-063);
      `tools/measure-memory.sh` (PSS per process and per cgroup) and first measurement of
      the test host against an Electron "hello" app (D-063)

## Phase 3 — Broker, permissions and `.pak` packages (in the image) · `in progress`

Goal: the decision-making core of the system (permissions, operations, packages, audit),
proven inside the Luana image (D-083). What needs an app process to exist (sandbox,
descriptors, the APIs that call the broker) is in Phase 4, where the app host creates those
processes; the order follows what each step needs (changed 2026-12-09).

- [x] Specification of the permission model (`docs/permissions.md`, D-065, D-077):
      version 0 approved by the user (2026-12-09)
- [ ] Broker: granted permissions per app, checked at every call; a revocation takes
      effect at once in running apps (D-005, D-065)
  - [x] Permission logic in `crates/permissions`: ids and scopes, states and transitions,
        two-refusal rule, decision of a request, store file
- [ ] **Components proven in the Luana image (D-083):** what the Phase 3 crates need to run
      in our system and be tested there, before the sandbox
  - [x] Yocto recipe for the Cargo workspace (`cargo` class, crates fetched with checksums,
        Rust 1.94.1 as in `rust-toolchain.toml`); `luana-broker` in the image; broker service
        and `luana.slice` active in QEMU (2026-12-10)
  - [x] systemd units: `luana.slice` and the broker service. The scopes `luana-app-<id>.scope`
        are transient units created by the app host, and `luana-host.service` arrives with
        the host program (Phase 4); the check below starts stand-ins with `systemd-run`
  - [x] Tests run inside the image in QEMU with `ptest-runner luana-broker` (development
        image): all crates pass, 0 failures (2026-12-10)
  - [x] Development tools in the image (`luana-devctl`, package `luana-broker-devtools`):
        end-to-end check `luana-e2e-broker` passes in QEMU (install a signed `.pak`, app in
        its scope, host, stranger, refused operation, audit log) (2026-12-10)
  - [x] One command from the build host, `tools/test-image.sh`: boots QEMU headless, runs
        the ptests and the check, exit status 0/1/2 (about 1 minute, 2026-12-10)
  - [ ] End-to-end check in QEMU: install a `.pak`, start it in its scope, call the broker
        through the socket, see the audit log
- [ ] Broker daemon in Rust with authenticated IPC
  - [x] `crates/broker`: Unix socket, caller from `SO_PEERCRED` and the whole cgroup path,
        line-delimited JSON, permission and operation requests, built-in operations
        (`set-security-level`, `set-app-permission`, `remove-app`), audit log with rotation,
        refusal when the store is damaged; `luana-broker` binary with no dialogs yet
- [ ] System operations, no root for anyone (R-13, R-47, D-080): `docs/operations.md`
      with the fixed catalog and the policy of each operation; `system.operations`;
      confirmation and audit log
  - [x] Specification `docs/operations.md` version 0 written (2026-12-09); waiting for the
        user's review and its section 9
  - [x] Catalog as code (`crates/operations`) with the checks of a call, rate limits, audit
        entry and a test that keeps the table in the document and the code identical
- [ ] Security levels (R-46, D-079, `docs/security-levels.md`): setting in the broker store,
      state of an app, table of the three levels, consent records, change of the level
      through an operation; tests for every cell of the table, for `.pak` and for folders
- [ ] `.pak` format (D-052, D-078): reader in place, entry name and size checks,
      signature over the whole file, unsigned folder apps (D-068), `.node`
      files of wrapped Electron apps written at installation; tests with malformed
      archives (path traversal, duplicates, zip bombs, mismatched headers)
  - [x] Specification `docs/pak-format.md` version 0 written (2026-12-09); waiting for the
        user's review and the six open points of its section 12
  - [x] Rust toolchain on the build host (installed by `tools/setup-host.sh`) and Cargo
        workspace with the `pak` crate
  - [x] Reader (`crates/pak`): structure, names, limits, in-place access; tests with the
        hostile corpus and a byte-mutation test
  - [x] Signature check in `crates/pak` (`digest`, `verify`, Ed25519, chunked SHA-256)
  - [x] Installation logic and key binding in `crates/install` (private copy, state, security
        level table, consent record, binding, no rollback, store); the broker calls it
        when the broker exists (see below); manifest checks are provisional until
        `docs/manifest.md` (Phase 4)

## Phase 4 — App runtime: web app host, `system` object, `app://`, memory manager, Electron wrapper · `proposed`

Goal: the application model (R-09, R-29…R-31, R-37, R-43…R-45) on top of broker and
compositor.

- [ ] Cargo workspace with the app host and the WPE bindings
- [ ] JavaScript, HTML and CSS tools (ESLint, Prettier) installed by
      `tools/setup-host.sh` (D-046)
- [ ] v0 specification of the `package.json` format (`docs/manifest.md`): `system`
      namespaces and permissions, network hosts, `background`, `webview`, `systemui`
- [ ] Specification of the `system` object APIs (`docs/api/`, D-029), with the class and
      event model (R-35, D-045), error-first callbacks and promises (D-053)
- [ ] System API developer guide (R-36): `docs/api/` indexed by namespace, one page per
      namespace (classes, methods, events, permission in `package.json`, errors,
      examples), written together with each API
- [ ] Isolation and brokered access (moved from Phase 3, 2026-12-09: they need the app
      host that creates the processes):
  - [ ] systemd transient scopes `luana-app-<id>.scope` under `luana.slice`, created by the
        app host (`luana-host.service`)
  - [ ] Per-process sandbox (namespaces + seccomp), deny by default (D-005)
  - [ ] Descriptor passing (`SCM_RIGHTS`) for files and devices
  - [ ] Basic APIs: filesystem, devices, windows, system services (R-12)
  - [ ] `system.operations` API; revocation closing what a running app holds (D-080)
  - [ ] Installation through the broker (`install-package` with a descriptor) and the
        executors of the operations that need helper programs
  - [ ] Security tests with a Rust client: a process does not exceed the granted
        permissions
- [ ] App host: one process per app, WPE views, related views per app window, cache
      model and memory pressure settings (D-049, D-063)
- [ ] `app://` scheme handler bound to the app folder or `.pak`, path checks (D-031,
      D-052)
- [ ] Folder apps (D-068): run and install from a folder, read-only files, id
      checks; tests: a folder app and its `.pak` behave the same
- [ ] Default content security policy of app pages; network hosts from `package.json`
      (D-049)
- [ ] `system` bridge: injected only into frames of the app's own origin, only the
      declared namespaces, every call checked against the granted permissions,
      `PermissionDenied` and asking again after a user action (D-029, D-049, D-065);
      tests: remote pages, iframes and web views never see it
- [ ] `include()` and `includeAsync()`: own scope, exports, cache, cycle error with the
      chain (D-030); tests of the edge cases (synchronous and asynchronous cycles,
      errors halfway through loading)
- [ ] `luana-pack` (D-066): manifest checks, include graph with cycles reported,
      ES-module libraries turned into `exports` scripts, signed `.pak`
- [ ] Every UI request of WebKit answered with system dialogs and `systemui`
      components, never WebKit defaults (D-055)
- [ ] Guard test: every `WebKitWebView` signal that can ask for UI is handled; test pages
      for each request; run at every rebase of the fork (D-055)
- [ ] Memory manager in the broker: app slices with `MemoryHigh`/`MemoryMax`, PSI,
      visible / hidden / frozen / discarded lifecycle, `suspend` and `restore` events,
      zram (D-063)
- [ ] Memory budgets per app fixed from the measurements and recorded in D-063; a test
      that fails when the sample app goes over its budget
- [ ] Connection of the system APIs to the broker, according to the granted permissions
- [ ] Definitions of `system` and `systemui` for editors in `sdk/` (D-066)
- [ ] Sample "hello" app with two windows, as a folder and as a `.pak`
- [ ] Electron wrapper (D-064): main script in a JavaScriptCore context of the host,
      `electron` module, Node core modules and CommonJS `require()` on `system.*`,
      preload scripts with `contextBridge`, mapping of each API to its permission
      (D-065)
- [ ] Addresses of Electron apps (D-064): `file://` inside the app translated to
      `app://`, other `file://` refused; schemes registered with `protocol.handle`;
      development stack of the wrapper, `http://localhost` included
- [ ] Node-API on JavaScriptCore: `.node` modules built for Linux load with the "Native
      code" permission; tests with popular native modules (D-064)
- [ ] Mediated replacements in Rust of the most used native modules (`sqlite3`,
      `better-sqlite3`, `keytar`, `node-pty`…), list chosen from the apps tested
- [ ] `luana-port` porting tool: report of supported, emulated, replaced and missing APIs
      and modules, asar converted to a signed `.pak`, generated `package.json`; tested
      on a set of open-source Electron apps, with their memory measured against
      Electron (D-063)

## Phase 5 — Shell, visual style and system dialogs · `proposed`

- [ ] Define the visual style, a Windows 11 / macOS Big Sur / MIUI hybrid (D-032), and
      record it in `MEMORY.md` §3
- [ ] Later, after version 0 of the dialogs works: the grant "only this time" for camera,
      microphone and location, as a fifth state `once` (the user's request, 2026-12-09)
- [ ] `systemui` built-in components as JavaScript classes (buttons, headers,
      footers, text fields, lists…) with the system style, reached as `system.ui`;
      custom components; tests of `destroy()` (no leaks) (R-34, D-045)
- [ ] `systemui` developer guide (R-36, D-045): a `docs/systemui/` folder of Markdown
      pages, indexed and organized by component (one page per component: purpose,
      constructor options, properties, methods, events, examples), plus getting started,
      custom components and lifecycle pages; written together with each component, not
      at the end
- [ ] Shell as a web app (D-054, D-067): panel, launcher, window management,
      notifications and control center in one process of related views, restarted by
      systemd; never frozen, strict memory budget (D-063); one adaptive layout for
      desktop and phone
- [ ] Lock screen as a separate app on `ext-session-lock-v1`; test: stopping it keeps
      the screen locked (D-067)
- [ ] Window animations in the compositor, curves and durations set by the shell
      through the private protocol (D-007, D-067)
- [ ] `system.shell` namespace, only for the system apps signed by the project (D-067)
- [ ] First-launch permission dialog: entries by area and scope, each one deselectable;
      dialog to ask again after a user action (D-065)
- [ ] Consent dialog for an app without a valid signature, medium level (D-079)
- [ ] Library of predefined system dialogs (R-10), built with `systemui`, opened as
      views of the running dialog service (D-054)
- [ ] `xdg-desktop-portal` backend and polkit agent with system dialogs (D-006)
- [ ] Decide whether to restyle WebKit's in-page controls (buttons, check boxes, scroll
      bars, media controls) to the system style with a patch of the fork (D-055)
- [ ] Adaptive desktop ↔ mobile layout, touch input

## Phase 6 — System applications · `proposed`

All system apps are web apps built with `systemui` (R-34, R-37).

- [ ] Settings: security level (high, medium, low, with the list of apps a higher level
      would block) and, on each app's page, the consent for an unverified app (D-079)
- [ ] Settings (network, Bluetooth, audio, display); app permissions page: every
      permission of every app, revocable and grantable at any time (D-065)
- [ ] File manager
- [ ] Terminal
- [ ] App manager (`.pak` installation and removal)
- [ ] Web browser on WPE WebKit (R-41, D-051)
- [ ] "Devices" panel in Settings: pairing, list, revocation (D-033)

## Phase 7 — Android-based arm64 mobile · `proposed`

- [ ] **Feasibility check (to be brought forward as soon as possible):** WPE WebKit
      on EGL through libhybris on the Pixel 6a; it is the main
      technical risk on the mobile side (D-014). Fallback for web views: Igalia's WPE
      port for Android (D-051)
- [ ] Same user space compiled for arm64, without changes
- [ ] `meta-luana-mobile` layer: Halium/libhybris
- [ ] Pixel 6a: vendor kernel and firmware, GPU, touch, audio, Wi‑Fi, Bluetooth
- [ ] Pixel 6a: modem (calls, text messages, data), sensors, camera
- [ ] Pixel release files (D-011, D-056): fastboot package with flashing script and
      `vbmeta`, project key as custom verified-boot key so the bootloader can be locked
      again; recovery zip where a custom recovery exists
- [ ] Oppo A74 (4G): assessment (bootloader, recovery), then porting (D-075). Real tests
      on the phones in Phase 10
- [ ] Touch gestures, on-screen keyboard, rotation, power management

## Phase 8 — Installation, setup, updates and release images · `proposed`

- [ ] Release images without root: no root login, no `su`, no setuid programs (BusyBox
      links included), checked by a test of the image (R-47, D-080)
- [ ] Desktop installation image: hybrid `.iso` (USB and DVD, UEFI and BIOS) made with
      `xorriso`, boots straight into the wizard (a web app on the same host and
      engine), no live mode (D-010, D-056, R-19); tested in QEMU (UEFI and BIOS) and
      in the hardware session
- [ ] The wizard writes slot A from the same signed system image as the update bundle,
      after checking its signature (D-056)
- [ ] Setup app with per-platform steps (D-017, D-054):
  - [ ] desktop: language, keyboard, time zone, network, partitioning and formatting
        (next to Windows too), encryption, user, installation with GRUB
  - [ ] mobile (first boot after the recovery): language, Wi‑Fi/SIM, time zone, user
        and unlock code, permissions, preferences
- [ ] Data partition created by the setup with the password and the recovery key, so
      it is never unprotected; then `crypttab` stops trying the empty key (about 2 s
      at every boot, D-058); the keyboard layout chosen in the setup reaches the
      initramfs for the password prompt
- [ ] Secure Boot with Luana keys enrolled by the user (D-009)
- [ ] TPM 2.0 as an extra unlock method of the data partition, with a policy that
      survives A/B updates; password and recovery key always kept (D-058)
- [ ] Signing of packages and images; keys outside the repository
- [ ] Signed A/B updates with automatic rollback to the previous version (D-018), on
      desktop and mobile
- [ ] Release process (R-42, D-056): build of the `.iso` and of the phone packages,
      `SHA256SUMS` signed with the release key, publication on GitHub Releases;
      installation guide for desktop and for each phone

## Phase 9 — Ecosystem: interoperability between devices · `proposed`

Goal: the same user's Luana devices, desktop and mobile, work together as a single
ecosystem (R-33, D-033, D-076). Requires the open points of DA-12.

- [ ] Plan the ecosystem APIs (`devices.*`, D-033) in the permission model
- [ ] Protocol specification (`docs/continuity.md`): pairing, keys, end-to-end
      encrypted channel, discovery, revocation, versions
- [ ] Continuity daemon in Rust, integrated with the broker
- [ ] Pairing with a QR or numeric code; optional step in the setup (D-017)
- [ ] Sending files and links between nearby devices
- [ ] Shared clipboard
- [ ] The phone's notifications, calls and text messages on the desktop
- [ ] App continuity API (*handoff*) in the `system` object, with a permission in the
      manifest
- [ ] Sync of settings, contacts, calendar, passwords and Wi‑Fi networks
- [ ] Instant hotspot and unlocking the desktop with the phone
- [ ] Security tests: an unpaired or revoked device accesses nothing
- [ ] Later: tablet as a second screen, shared keyboard and mouse

---

## Phase 10 — Tests on real hardware · `approved`

Goal: everything that QEMU cannot prove, checked on real devices, kept apart from the
implementation phases so that the physical tests are scheduled together (D-040, the
user's choice, 2026-12-09). It starts when the implementation phases are done, not
before.

**Rules:**
- Every step of another phase that leaves something to check on real hardware adds a row
  to the table below (check, hardware, origin) and says so in its own entry; that step is
  closed when its QEMU checks pass.
- The same image is tested on every device, and the result of each row is written in
  `MEMORY.md` next to the decision it checks.
- Checks for other platforms (phones, Phase 7) are added here when their phase defines
  them.

**Steps:**
- [ ] 1. **Desktop PCs session** (the checks that QEMU cannot do, done together on real
      PCs):

      | # | Check | Hardware | From |
      |---|---|---|---|
      | 10.1 | UEFI boot from the PC's own firmware, GRUB menu and automatic slot choice | any UEFI PC | D-026 |
      | 10.2 | BIOS boot with the same image | PC with legacy BIOS (or CSM) | step 4e, R-26 |
      | 10.3 | Dual boot: Windows found by GRUB and bootable from the menu (UEFI, and from BIOS with Windows on a second disk), theme on the PC's own screen | PC with Windows | step 5b, D-060, D-074 |
      | 10.4 | Encrypted data partition: creation, unlocking with password and recovery key, without TPM | PC without TPM | steps 4a, 4d, R-27 |
      | 10.5 | TPM as an extra unlock method | PC with TPM 2.0 | Phase 8, D-058 |
      | 10.6 | A/B update and automatic rollback, EFI partition check after a power cut | any PC | D-026, D-038 |
      | 10.7 | Graphics: Intel (i915/xe), AMD (amdgpu/radeon), NVIDIA (nouveau), screen from the first moment, laptop brightness | PCs with each GPU | D-025 |
      | 10.8 | Intel audio with SOF: speakers, headphones, microphones | Intel laptop, 11th generation or later | step 3a, D-039 |
      | 10.9 | AMD audio: does the laptop need SOF firmware (not available today)? | recent AMD laptop | D-039 |
      | 10.10 | HD Audio and HDMI/DisplayPort audio on desktops | desktop PC | D-025 |
      | 10.11 | Wi‑Fi (Intel, Realtek, MediaTek, Atheros, Broadcom) and regulatory database: connection with `nmcli` | PCs/adapters available | D-025, D-061 |
      | 10.12 | Bluetooth: pairing a keyboard/mouse and headphones (`bluetoothctl`), audio to the headphones | PCs/adapters available | D-025, D-061 |
      | 10.13 | Wired network (Intel, Realtek, USB adapters) | PCs/adapters available | D-025, D-061 |
      | 10.14 | Input: keyboard, I2C touchpad and touchscreen (DesignWare I2C, GPIO interrupts), laptop buttons, USB devices, USB 4/Thunderbolt | Intel and AMD laptops | D-025, D-041 |
      | 10.15 | Laptop platform: battery, AC adapter, buttons, fans, temperatures, CPU frequency | laptop | D-025 |
      | 10.16 | Disks: NVMe, SATA, USB sticks, SD card reader, NTFS and exFAT partitions | PCs available | D-025 |
      | 10.17 | Early microcode loading (Intel and AMD) | Intel and AMD PCs | step 3b |
      | 10.18 | Baseline x86-64: boot on an old 64-bit processor (before 2008) | old PC, if available | D-027, R-28 |
      | 10.19 | Measurements: image size, idle memory, boot time | every PC tested | D-034 |
      | 10.20 | Boot and display as a guest of VMware and Hyper‑V (Generation 2), and of VirtualBox | the three hypervisors | D-041 |
      | 10.21 | Mobile data: internet shared by a phone over USB; a USB or built-in modem, if available | phone, modem | D-061 |
