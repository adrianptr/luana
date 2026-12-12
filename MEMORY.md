# MEMORY.md — Choices, style and conventions

Current state of the project decisions and their reasons, of the visual style, of the
code structure and of the syntax conventions. Update rules in `AGENTS.md` §3: this file
describes only the current state; the history of each choice is in the git commits.

**Decision states:** `requirement` (set by the user) · `confirmed` (approved) ·
`proposed` (awaiting approval).

---

## 1. Basic requirements

Set by the user (2026-11-11 to 2026-11-13; application model changed on 2026-12-08:
R-34, R-37, R-38, R-40, R-41, R-43…R-45).

| ID | Requirement |
|---|---|
| R-02 | System reduced to the essentials: no superfluous packages, clean and light. |
| R-03 | **Wayland** for video and input devices. |
| R-04 | Keep support for the main modern hardware (audio, Bluetooth, Wi‑Fi, GPU, etc.) in the kernel and firmware. |
| R-05 | Architectures: **mobile ARM** (smartphones, tablets) and **Intel/AMD desktop**. |
| R-09 | Each application is a process that can have subprocesses; its windows belong to its own process (shell and panels included). |
| R-10 | All system dialogs are replaced by predefined dialogs of the system, built with `systemui`. |
| R-11 | Each application declares in its `package.json` name, metadata and the native APIs it requires, also as an extra security layer; the user then grants them one by one (R-45). |
| R-12 | Each application has basic system APIs: filesystem, devices, windows, system services. |
| R-13 | An application can ask for the operations that need privileges, declared in its `package.json` and requested through dedicated APIs; they are **named operations** performed by the system, never root access (changed on 2026-12-09, R-47, D-080). |
| R-14 | The system must be **secure**. |
| R-15 | Main branch of the repository: `main`. |
| R-16 | **Mobile:** installation by flashing a published image (fastboot package, or zip from the device recovery where one exists); the setup continues on first boot with a graphical interface. |
| R-17 | **Desktop:** installation with a wizard application in Windows/Debian style, built like all the other apps. |
| R-18 | **Desktop:** boot menu with centered entries and the system logo (a generic logo at first), allowing dual boot with Windows or other systems. |
| R-19 | No live mode for now. |
| R-20 | **No starting distribution:** start from Linux (the kernel) and build every package on top. |
| R-21 | **One system, two bases:** with few changes, the Android-based mobile version (vendor kernel and drivers) and the desktop one; both on Linux. |
| R-22 | Native components in **Rust**. |
| R-23 | First mobile device: a **Google Pixel**, the **Pixel 6a**; then an older **Oppo**, the **Oppo A74** (4G version). Other makers, Samsung included, are not planned for now (D-075). |
| R-24 | **Differentiated setup:** on desktop it includes disk formatting, keyboard layout and basic configuration; on mobile it asks for other data or starts from later steps (the system is already installed from the recovery). |
| R-25 | **Backward compatibility at every level and in every context of the project**: hardware, boot, formats, APIs, data, updates. |
| R-26 | **Desktop:** boot from both UEFI and legacy BIOS, with the same image. |
| R-27 | **Encryption without TPM:** the data partition must work on older PCs without a TPM chip too. |
| R-28 | **Desktop processors:** all 64-bit x86 processors (baseline x86-64 instructions). |
| R-29 | **App APIs as objects in the script context**, like the `chrome.*` APIs of extensions: apps reach them from a global object, without importing them. |
| R-30 | **Dynamic script loading with `include("url")`** and its counterpart **`includeAsync("url")`**, not with the language's own module system. Each included script exposes its symbols to the includer through its exports; included scripts are cached; cyclic imports are prevented. |
| R-31 | **Isolated root for each app:** scripts, images and other resources are loaded only from there, with a dedicated protocol (`app://`), and only the app itself can access its own resources. External files only through the filesystem system APIs. |
| R-32 | **Design:** a hybrid of Windows 11, macOS Big Sur and Xiaomi MIUI. |
| R-33 | **Interoperability between devices:** the devices running Luana, desktop and mobile, cooperate as a single ecosystem, on the model of Apple's. |
| R-34 | **UI library `systemui`:** our own library of interface components (buttons, headers, footers, text fields and everything an interface needs) with the system style, usable as HTML tags and reached as `system.ui` like the other APIs (R-29). An app that wants it declares `systemui` in its `package.json`. Developers can create their own custom components. Class and event model; the library owns the lifecycle of its components and their removal. |
| R-35 | **Class and event model for the APIs:** the system APIs (`system.*`) also follow the class and event model, like `system.ui`. |
| R-36 | **Developer guides:** a documentation folder of indexed Markdown pages for `systemui`, organized by component, written as a real guide for programmers on how to build interfaces with the library; the same kind of guide for all the system APIs (`system.*`), organized by namespace. |
| R-37 | **Web applications:** every app, shell, system dialogs and setup included, is a **web app** written in JavaScript, HTML and CSS and run by **WPE WebKit** from the project's fork, with our own APIs (the global `system` object, R-29) in place of Node.js and Electron; we manage the engine ourselves. Lua is no longer used (the user's choice, 2026-12-08). |
| R-38 | **Graphics on EGL**, the same on desktop and mobile: WebKit draws every app with the GPU through EGL and OpenGL ES. |
| R-39 | **App formats:** an app is a **folder** whose resources are reached with `app://` (R-31), or a **`.pak` package** (a zip archive with the `.pak` extension). |
| R-40 | **Interfaces described in HTML and CSS**, with the `systemui` components as tags; no layout language of our own. |
| R-42 | **Release images:** besides being buildable, the project publishes ready-to-use files: an installation image for desktops and a flashable image for each supported mobile device (D-056). |
| R-41 | **WebKit** is the base for every app, for web views and for the web browser; on mobile another library may be used if needed, but the goal is a single system on both kinds of device (WPE WebKit chosen, D-051). |
| R-43 | **Memory: close the gap with Electron.** Web apps must use much less memory than the same app on Electron: one engine shared by all apps, no Node.js, apps in the background frozen and their memory given back; measured, with a budget per app (D-063). |
| R-44 | **Electron apps without Electron:** existing Electron apps run through a **wrapper component** that re-implements the Electron and Node.js APIs on top of `system.*`, with a porting tool; Node's native modules are emulated too; Luana's own apps do not use it (the user's choice, 2026-12-08, D-064). |
| R-45 | **Permissions granted by the user:** at an app's first launch the system shows the permissions it asks for (its own, and those behind the Node.js and Electron APIs it uses); the user can deselect each one, and revoke any of them at any time from the system settings (D-065). |
| R-46 | **Three security levels for apps (the user's requirement, 2026-12-09):** a system setting that applies to `.pak` packages and to folder apps alike. **High:** a signature is mandatory. **Medium:** if the signature is missing or cannot be identified, the user is told and must consent. **Low:** the app runs without a signature and without the user's consent (D-079). |
| R-47 | **No root for users and applications (the user's requirement, 2026-12-09):** no root privileges exist at user or application level; there are only operations that are allowed and operations that are not (D-080). |

---

## 2. Decision log

### D-005 — Security: permission broker and per-app sandbox · `confirmed` (2026-11-11)
- **What:**
  - a system daemon (*broker*) is the only one exposing native APIs; apps talk to it
    through authenticated IPC (Unix socket, process identity checked with
    `SO_PEERCRED`);
  - each app runs in a sandbox (`bubblewrap` + `seccomp` filter), with filesystem,
    network and devices denied by default;
  - the permissions declared in `package.json` are an **upper bound**: the broker
    grants only those the user approved at the app's first launch, and stops
    granting one as soon as it is revoked (R-45, D-065);
  - nobody gets root, neither the user nor an app (R-47, D-080): the broker performs
    **named operations** from a fixed catalog on their behalf, each one allowed or
    refused, and records them in the audit log.
- **Why:** R-13 and R-14 are in tension; an app with full root would cancel every other
  protection. Operations keep the functionality with a controlled risk.

### D-006 — System dialogs through portals · `confirmed` (2026-11-11)
- **What:** our own `xdg-desktop-portal` backend and polkit agent show the requests
  (file selection, permissions, password, authentication) as system dialogs of the
  shell, built with `systemui` (D-054).
- **Why:** R-10. It is the point where toolkits and the system services already ask for
  an interaction; replacing it there also covers software not written for Luana.

### D-007 — Own Wayland compositor · `confirmed` (2026-11-11)
- **What:** a minimal compositor written for Luana, in Rust on Smithay (D-013).
  Each app window is a separate Wayland surface; the shell (a web app like the
  others, D-054) draws panels and decorations through *layer-shell* and decides
  window layout and animations through a private compositor ↔ shell protocol.
- **Why:** R-14 and the system animations (D-050): windows isolated per
  process, animations under the control of the shell.
- **Discarded alternatives:** a single process drawing every app (weak isolation), an
  existing compositor (little control over animations).
- **Implementation (Phase 2):** crate `compositor`, binary `luana-compositor`, package
  `luana-compositor` with its systemd unit (not enabled until the shell exists). The
  protocol part (`wl_compositor`, `wl_shm`, `xdg_shell`, the window list) is a library
  tested on the host; the screen part opens the DRM device, takes the first connected
  connector with its preferred mode and draws with Smithay's pixman renderer into dumb
  buffers, so it needs no GPU (D-050); `tools/test-image.sh` checks in QEMU that a frame
  reaches the display. Windows are drawn by Smithay's surface render elements (the committed
  buffer is kept by `on_commit_buffer_handler`), cascaded until the shell sets the layout.
  A frame is drawn when an app commits, and only when none is in flight (no vertical blank
  comes after an empty frame); `tools/test-image.sh` runs `luana-test-window` (package
  devtools) against the compositor and checks that a frame holding the window is shown.
  Left for the next slices: input (libinput and
  a seat: today the unit runs as root so that it can be the DRM master), the Wayland socket
  in the event loop instead of the 5 ms poll, the GPU path (GBM + GLES), the private
  protocol with the shell.

### D-009 — Desktop boot menu: GRUB 2 with own theme · `confirmed` (2026-11-11)
- **What:** GRUB 2 (UEFI, and BIOS with the same disk, D-059) with a Luana theme:
  centered menu, logo at the top, own background and fonts (D-023, in the image since
  D-060). Windows and other systems are found by GRUB itself at every boot (D-060).
- **Secure Boot:** with no upstream distribution there is no `shim` already signed by
  Microsoft. Initial phase: Luana keys enrolled by the user
  (MOK) during installation; getting a shim signed by Microsoft is a long-term goal.
- **Logo:** the Luana logo (D-062), an SVG exported to PNG for the theme.
- **Why:** R-18. GRUB supports graphical themes, multiboot and Secure Boot.
- **Discarded alternatives:** systemd-boot (no graphical theme); rEFInd (to be
  re-evaluated if GRUB turns out awkward to integrate).

### D-010 — Desktop installation medium · `confirmed` (2026-11-11)
- **What:** a hybrid `.iso` installation image (D-056), for USB sticks and DVDs, that starts only the bare minimum (kernel,
  compositor, app host with WPE WebKit, broker) and opens the installation wizard
  directly (a web app like the others, D-054); no user session or other apps.
- **Why:** R-17 and R-19. The wizard needs the graphics stack running, so the
  installation environment has to boot; it stays a closed environment dedicated to
  installation, not a usable live system.
- **The wizard handles:** language, keyboard, disk and partitions (next to an existing
  Windows too, without touching its boot), disk encryption, user, GRUB installation.

### D-011 — Mobile installation: fastboot package and recovery zip · `confirmed` (the user's choice, 2026-11-13)
- **What:** for each supported model, a **fastboot package** (images plus a flashing
  script, like Google's factory images) that works with an unlocked bootloader alone,
  and, where the model has a custom recovery, a **zip** to install from it. Both come
  from the same build and carry the same signed system image (D-056). On first boot
  the setup app starts (see D-017 for the steps).
- **Why:** R-16. Fastboot works on every model with an unlockable bootloader, recent
  Pixels included, which often have no custom recovery; the recovery zip is the usual
  method where one exists.
- **Discarded alternatives:** recovery zip only (it needs a custom recovery for each
  model); fastboot only (less comfortable where a recovery is already installed).

### D-012 — System built from source with Yocto/OpenEmbedded · `confirmed` (2026-11-11)
- **What:** every component (toolchain, libc, libraries, WebKit, kernel) is compiled
  from source with Yocto/OpenEmbedded, on the current LTS branch. Our code lives in own
  layers: `meta-luana` (common user space, the same on all platforms),
  `meta-luana-desktop` and `meta-luana-mobile` (hardware layer, D-014), plus
  one layer for each mobile device.
- **Discarded alternatives:** Buildroot (struggles with WebKit and with many
  devices), own tool in Rust (all to be written and maintained).
- **Why:** R-20. Full control over what goes into the system and reproducible builds.
- **Important consequence:** **update security** becomes the project's responsibility.
  Without an upstream distribution, every known flaw (WebKit in particular, which has
  many every year) has to be tracked and fixed by us. A vulnerability monitoring
  process is needed from Phase 1. For WebKit see D-019.

### D-013 — Native components in Rust · `confirmed` (2026-11-11)
- **What:** compositor (on Smithay), app host (D-049, D-050), broker, memory manager
  (D-063), system daemons and own build tools in Rust. External C/C++ libraries
  (WPE WebKit with its JavaScriptCore, Mesa) are used through bindings.
- **Why:** R-22; memory safety in the most exposed components (R-14).
- **Discarded alternatives:** C with wlroots.

### D-014 — Single user space, per-platform hardware layer · `confirmed` (2026-11-11)
- **What:** everything above the kernel (libc, compositor, app host, WebKit, shell,
  apps) is identical on desktop and mobile. Only the **hardware layer** changes:
  - **desktop (amd64):** mainline Linux kernel, Mesa for the GPU, linux-firmware
    firmware;
  - **mobile (arm64, Android base):** the phone vendor's kernel and firmware, Android
    drivers (GPU, modem, sensors, camera) reached through Halium/libhybris; where a model
    has good mainline support, that can be used.
- **Why:** R-21. The differences stay confined in one folder per platform and device;
  the rest is compiled twice (amd64, arm64) without changes.
- **Constraints:**
  - libhybris requires glibc (D-015);
  - WPE WebKit (D-050, D-051) must work with EGL through libhybris:
    to be checked early, it is the main technical risk on the mobile side;
  - most phones do not boot a mainline kernel: a per-device kernel or the vendor's
    Android kernel through Halium/libhybris is needed, so phones are supported only from
    an explicit list of models (R-23), chosen one by one;
  - bootloader unlocking varies: generally possible on Pixels not tied to a carrier,
    limited or absent on several Samsung, Xiaomi and Oppo models.

### D-015 — C library: glibc · `confirmed` (2026-11-11)
- **Why:** needed for libhybris (Android drivers, D-014) and the best tested with WebKit.
- **Discarded alternatives:** musl (incompatible with libhybris, less tested with WebKit).

### D-016 — Init: systemd · `confirmed` (2026-11-11)
- **What:** systemd as init, with udev, logind and journald.
- **Why:** session and device management (logind/udev) is needed by the compositor;
  built-in service sandboxing; existing Halium support.
- **Alternatives:** lightweight inits (s6, dinit) or an own init in Rust: fewer
  dependencies, but udev/sessions/seats to be rebuilt.

### D-017 — Differentiated desktop / mobile setup · `confirmed` (2026-11-11)
- **What:** a single setup app (a web app, D-054) with steps enabled according to
  the platform (R-24).
  - **Desktop (from the USB image, D-010):** language → keyboard layout → time zone →
    network (optional) → disk: partitioning/formatting, next to Windows too → disk
    encryption → user and password → summary and installation (with GRUB and
    detection of other systems) → reboot → first boot: preferences.
  - **Mobile (first boot after the recovery):** language → Wi‑Fi/SIM network (PIN) →
    automatic time zone → user and unlock code (PIN/password, fingerprint if any) →
    system permissions (location, notifications) → preferences. No disk or physical
    keyboard step.
- **Why:** on mobile the system is already written by the recovery; on desktop the
  setup is also the installation.

### D-018 — Immutable system with A/B updates · `confirmed` (2026-11-11)
- **What:** read-only system partition, verified with dm-verity and signed; two slots
  (A/B): the update is written to the inactive slot and, if the boot fails, the system
  automatically goes back to the previous one. User data and apps on a separate
  (encrypted) partition. Apps are installed as signed packages (D-052), outside the
  image. Candidate tool: RAUC (integrated in Yocto).
- **Why:** R-14 (the system cannot be altered at runtime) and atomic updates, the same
  on desktop and mobile, like Android and ChromeOS. Even the mediated "root" (D-005)
  cannot modify the system partition.
- **Discarded alternatives:** traditional package manager (less secure and predictable).

### D-019 — WebKit fork maintained by the project · `confirmed` (2026-11-11)
- **What (decided by the user):** WebKit is compiled from a fork of the project, on
  which we fix vulnerabilities ourselves. It is built as **WPE WebKit** (D-051).
- **Approach:** an *aligned* fork, not a diverging one:
  - the fork follows the official stable branch (`webkitglib/<version>`, shared by the
    WPE and GTK ports) and receives every official security release as soon as it
    comes out (WSA advisories);
  - our changes are in separate, documented commits, re-applied on top of each new
    stable version;
  - our own fixes: for known vulnerabilities without an official fix, for hardening
    (unneeded features disabled, more restrictive build options) and for the
    integration with the app host (D-050, D-055) and the broker;
  - each fix of ours, when of general interest, is proposed upstream.
- **Why:** a diverging fork loses the official fixes, which are the vast majority of
  those available (WebKit is a project of millions of lines with a dedicated security
  team); an aligned one adds a layer of ours without giving them up.
- **In Yocto:** the `wpewebkit` recipe of `meta-luana` points to the fork and to
  the tag released by us.
- **Repository:** `adrianptr/WebKit`, fork of `WebKit/WebKit` with all branches.
  - `main`: copy of the official one, without our changes;
  - `luana/<version>`: our work branch, created from the stable branch
    `webkitglib/<version>`; at each new stable release the next branch is created and
    our patches are re-applied;
  - first branch: `project-os/2.54`, from `webkitglib/2.54` (commit `2b614de`, created
    on 2026-11-11; latest official release at that date: 2.54.2). It keeps the
    project's former name (D-062): renaming it would break the clones and links that
    already point to it; the next branches follow `luana/<version>`.

### D-020 — GPL-3.0 license · `confirmed` (2026-11-11)
- **What:** the Luana code is released under the GNU GPL v3 license (`LICENSE`
  file). The WebKit fork keeps WebKit's original licenses (LGPL/BSD).
- **Why:** the user's choice; whoever modifies and distributes the system must publish
  its code, avoiding closed forks.

### D-021 — Phases in sequence, not in parallel · `confirmed` (2026-11-11)
- **What:** work happens on one phase at a time, in roadmap order.
- **Why:** the user's request.

### D-022 — Bottom-up development · `confirmed` (2026-11-11)
- **What:** phase order: base system (Yocto, kernel, boot) → graphics stack → broker →
  app runtime → shell → system apps → mobile → installation.
- **Why:** the user's choice: each level is built and tested on the real system below
  it.
- **Accepted cost:** the application model (the newest part) is checked later; Yocto
  builds take hours (the build host is described in D-034).
- **Discarded alternative:** starting from the runtime prototype on an existing
  distribution.

### D-023 — Logo images and GRUB theme · `confirmed` (2026-11-11)
- **What:**
  - the logo (D-062) in `branding/logo/luana-logo.svg`, **monochrome white** on a dark
    background, in the style of the elementary OS boot screen, as asked by the user;
    exported to `luana-logo-{256,96}.png` and, in night blue for light backgrounds such
    as the README on GitHub, to `luana-logo-dark-256.png`;
  - GRUB theme in `branding/grub-theme/`: logo and name at the top, centered entries
    520 px wide, selected entry highlighted by a light semi-transparent box, countdown
    and key help at the bottom;
  - all images are regenerated with `branding/tools/render.py` (SVG → PNG with
    `rsvg-convert`, background and boxes with Pillow/NumPy); `branding/previews/`
    holds an approximate preview, which does not go into the image.
- **Font:** Inter (OFL‑1.1 license). The `.pf2` files for GRUB are not in the
  repository: the `luana-grub-theme` recipe downloads Inter from the official
  project and makes them with `grub-mkfont` (Regular 14 and 18, Medium 18, SemiBold 28;
  D-060).
- **Background:** ordered dithering instead of noise, to avoid color banding with a
  light PNG (224 KB against 1.6 MB).
- **Menu texts:** English (D-037); the localization of the boot menu is to be decided
  later.
- **Why:** R-18; the theme lives in `branding/` as the single source, and the recipe
  will copy it into the image.

### D-024 — Yocto build configuration · `confirmed` (2026-11-11)
- **Pinned versions:** Yocto 6.0 "Wrynose" (LTS), OpenEmbedded-Core `2285da0`, bitbake
  2.18 `6e260eb`. They are updated only with a dedicated commit.
- **Tool:** [kas](https://kas.readthedocs.io): YAML files in `kas/` that describe
  repositories, versions, layers, machine and distribution; the build is recreated with
  a single command (`kas build kas/desktop-amd64.yml`). `kas/dev.yml` adds the
  development settings (passwordless root, testing in QEMU): **never** for released
  images. Discarded alternative: `bitbake-setup` (new in Yocto 6.0, still poorly
  documented).
- **Sources without poky:** OpenEmbedded-Core and bitbake directly, with our
  `luana` distribution (`layers/meta-luana/conf/distro/luana.conf`).
- **`luana-amd64` machine:** baseline x86-64 instructions (D-027); `linux-yocto` 6.18 LTS
  kernel with the reference configuration for 64-bit PCs (`common-pc-64`), UEFI boot
  with GRUB.
- **Excluded distribution features** (reasons in the distribution file): x11,
  pulseaudio, nfs, zeroconf, 3g, nfc, ptest, multiarch, debuginfod.
- **Check done:** bitbake reads configuration, image and kernel without errors or
  warnings (read-only check, no compilation). To check at the first build: download,
  compilation, `wic` partition layout, syntax of the kas files: all confirmed by the
  first full build (2026-11-11) and the QEMU tests (D-026).

### D-025 — Kernel and firmware for desktop hardware · `confirmed` (2026-11-11)
- **Configuration fragments** in
  `layers/meta-luana-desktop/recipes-kernel/linux/files/`, one per area: disks and
  file systems, graphics, audio, Bluetooth, Wi‑Fi, wired network, input and platform.
  147 options, all checked against the Kconfig files of Linux 6.18.
- **Built in (=y) only the boot drivers** (NVMe, SATA, ext4, FAT, UEFI framebuffer,
  keyboard, USB 3): the initramfs carries no kernel modules (D-043), so the system disk
  must be readable before loading modules. Everything else is a module, loaded only if the hardware is there.
- **Graphics:** Intel (i915, xe), AMD (amdgpu, the first GCN too, and radeon), NVIDIA
  only with the free nouveau driver; drivers for virtual machines (QEMU, VirtualBox,
  VMware, Hyper‑V).
- **Firmware:** `packagegroup-luana-desktop-hw`, 27 `linux-firmware` packages plus
  the Wi‑Fi frequency database; compressed with zstd.
- **Own recipes** for what OpenEmbedded-Core does not have: Intel SOF audio firmware
  (D-039) and Intel microcode, loaded early (D-043).
- **Tool:** `tools/check-kernel-fragments.py` checks that each option exists in the
  kernel version and that the value is allowed by the type; it already found an error
  (`TG3` instead of `TIGON3`). Options dropped for a missing dependency are caught by
  the build, which compares the fragments with the final configuration (D-041).
- **Checks done:** bitbake resolves the image dependency graph without errors;
  firmware, regdb and fragments enter the build; the kernel compiles and
  `do_kernel_configcheck` reports nothing (`MMC_SDHCI_ACPI` and `MMC_SDHCI_PLTFM` are
  declared `=m` in `storage.cfg`, as our `MMC=m` requires, D-038).
- **Base image:** includes `MACHINE_EXTRA_RRECOMMENDS`, otherwise the machine's modules
  and firmware would be left out.

### D-026 — A/B partitions, boot and data partition · `confirmed` (2026-11-12)
- **Disk layout (GPT)**, in `files/wic/luana-ab.wks.in` (`.in` extension: bitbake
  substitutes variables such as `${EFI_PROVIDER}` in it):
  | # | Name | Size | Contents |
  |---|---|---|---|
  | 1 | `bios_grub` | 1 MiB | GRUB for BIOS boot (step 4e) |
  | 2 | `esp` | 512 MiB | EFI partition: GRUB, menu, theme, slot state (`grubenv`), boot files of each slot (D-048); mounted on `/efi`, root-only access |
  | 3 | `root_a` | 4 GiB | system, copy A: erofs verified by dm-verity, read-only (D-047) |
  | 4 | `root_b` | 4 GiB | system, copy B, written by updates |
  | 5 | `data` | rest | data, created on first boot, encrypted, mounted on `/var` (`/home` → `/var/home`) by the initramfs (D-044) |
- **Slot selection:** GRUB (`files/wic/luana-grub.cfg`) boots the first valid slot
  of `ORDER` that has not been given up; every slot has 3 boot attempts (D-058), and
  `rauc-mark-good` gives them back once the system is up. After 3 boots that did not
  complete, it switches to the other slot. In the menu the active slot is called "Luana", the other one
  "Luana (previous version)". `grubenv` values are `1`/`0`, like RAUC's reference
  layout: RAUC writes them that way, and `true`/`false` made every slot unbootable after
  the first update (found in QEMU).
- **Updates:** RAUC (`recipes-core/rauc/files/system.conf`); bundles signed in *verity*
  format, zstd-compressed (`luana-bundle`). The CA certificate goes into the
  image; keys outside the repository (`LUANA_KEYS`, `tools/gen-dev-keys.sh`).
- **Data partition:** created by `systemd-repart` on the free space, LUKS2, works
  without TPM (R-27). Until step 4d the key is **empty** (placeholder, data not
  protected): the setup will enroll password and recovery key, and the TPM as an extra
  method where present (step 4d and Phase 8). `e2fsprogs-mke2fs` is needed: repart
  creates and encrypts the partition but formats it with `mkfs.ext4`.
- **EFI partition mount:** `efi.mount` (`luana-storage`) mounts it by the GPT label
  `esp`, like the slots and the data partition, so every slot mounts it the same way;
  the `/efi` directory is created at build time (`luana_efi_mountpoint`, 0700),
  because the read-only system cannot create it. Discarded: an fstab line written by
  wic (it is only on the first-installation disk, not in the slot image that updates
  write) or by the recipe (the FAT serial number changes at every build).
- **Kernel:** dm-crypt, dm-verity, AES-XTS, SHA-256, loop and zstd squashfs built in
  (`ab-crypt.cfg`).
- **Related decisions:** `systemd.gpt_auto=0` (partitions are mounted only as
  described, never by type); `/home` on the data partition; packages that put files in
  `/var` at build time are covered by the data partition mounted on top (the slot has
  only empty `/var/lib/{dbus,misc,systemd}` and base-files symlinks; systemd recreates
  what is needed).
- **Still open:** BIOS boot (OpenEmbedded does not install GRUB for BIOS in images; step
  4e); data unlocking (step 4d).
- **Checks done (QEMU):** first boot from a new disk, data persistent after reboot,
  signed A/B update to B confirmed by `rauc-mark-good`, interrupted boot of B →
  automatic rollback to A. Repeated for every change to the boot chain (§5).

### D-027 — Processors: baseline x86-64 · `confirmed` (2026-11-11)
- **What:** `DEFAULTTUNE = "x86-64"`: all 64-bit processors (Athlon 64, 64-bit Pentium
  4, Core 2 and later).
- **Why:** R-25, R-28. Accepted cost: slightly lower performance on modern processors.
- **Discarded alternatives:** x86-64-v2 (excludes PCs from before about 2008); 32-bit
  (WebKit on 32-bit is less and less supported, cost too high).

### D-028 — Tools for the build host and the emulator · `confirmed` (2026-11-12)
- **Guide:** `docs/development.md`, for whoever builds from their own PC.
- **Scripts:** `tools/setup-host.sh` (programs for Yocto, kas through pipx, QEMU, OVMF,
  development keys; asks for confirmation before touching AppArmor), `tools/build.sh`
  (development build, update, bitbake shell), `tools/run-qemu.sh` (emulator).
- **Emulator:** QEMU `q35` with OVMF UEFI firmware; **NVMe** disk; copy of the image with
  16 GB free for the data partition; KVM if available, otherwise the `qemu64`
  processor (baseline x86-64, D-027).
- **Recommended build host:** Ubuntu Server 24.04/26.04 LTS. On Ubuntu 24.04 and later
  bitbake needs user namespaces, restricted by AppArmor: the script explains the change
  and asks for confirmation.
- **Snap environments:** started from a snap app (e.g. VS Code installed as a snap),
  QEMU inherits the snap's GTK/GIO variables and does not open its window;
  `tools/run-qemu.sh` removes them when `SNAP` is set.
- **Checks done:** script syntax; run on the build host; window opening checked with
  and without snap variables.

### D-029 — System APIs in the global `system` object · `confirmed` (the user's approval, 2026-12-08)
- **What (R-29):** in the JavaScript context of every app page there is a global
  **`system`** object (only in pages of the app's own `app://` origin, D-049), with
  one sub-object per area, like `chrome.*` in extensions. Initial proposal of the
  namespaces:
  | Namespace | Contents |
  |---|---|
  | `system.runtime` | information about the app, lifecycle events (`suspend`, `restore`, D-063), workers |
  | `system.windows` | create, close, move the app's windows |
  | `system.ui` | the `systemui` component library (R-34, D-045) |
  | `system.process` | the app's subprocesses (R-09) |
  | `system.fs` | files outside the app folder, within the granted limits (R-31) |
  | `system.storage` | private, persistent app data |
  | `system.devices` | devices (camera, audio, USB, Bluetooth…) |
  | `system.services` | system services (network, notifications, power…) |
  | `system.dialogs` | system dialogs (R-10, D-054) |
  | `system.permissions` | state of the app's permissions, asking again for a denied one (D-065) |
  | `system.operations` | named operations that need privileges, performed by the broker (R-13, D-005, D-080) |
  | `system.shell` | window list, launching apps, notification center: only for the shell and the system apps signed by the project (D-067) |
- **Security rules:**
  - a namespace exists in the `system` object only if the app declared it in
    `package.json`; otherwise it is `undefined`, like the `chrome.*` APIs not declared
    in the manifest (AGENTS.md §5.1);
  - a namespace declared but whose permission the user deselected or revoked exists,
    and its calls fail with `PermissionDenied`, so the app can explain and ask again
    (D-065);
  - web content in web views, remote pages and iframes from the network never see
    `system` (AGENTS.md §5.4, D-049, D-051);
  - since the pages themselves hold the APIs, the default content security policy
    (D-049) keeps foreign code out of them: no inline scripts, no `eval`, scripts only
    from the app's own root through `include()`.
- **Style:** the class and event model (R-35, D-045), with waiting calls that take a
  callback or return a promise (D-053); errors thrown with a code (`PermissionDenied`, `NotFound`…).
- **Why `system`:** the user's choice; independent of the name of the system.
- **Discarded alternatives (considered on 2026-12-08, the user chose the global
  object):** modules imported by the pages (`system:fs`, a protocol of our own for the
  APIs); Electron's architecture for every app (a main script holding the APIs and
  pages without them, more code for every app; Electron apps get it through their
  wrapper, D-064).
- **To be defined in Phase 4:** full list of functions, in `docs/api/`.

### D-030 — `include()` and `includeAsync()` · `confirmed` (the user's approval, 2026-12-08)
- **What (R-30), in JavaScript (D-053):**
  - `include(url)` loads and runs a script and **returns its exports** (the `exports`
    object the script fills); `includeAsync(url, callback)` does the same and calls
    `callback(error, exports)`, or returns a promise of the exports when no callback
    is given (D-053); `include` reads synchronously, which is acceptable only because
    the address is always local and read-only (`app://`);
  - the included script runs in its own scope (it does not pollute the includer's
    variables) and sees `exports`, `include`, `includeAsync` and `system`;
  - **cache:** each script is run only once per page; later inclusions of the same
    address return the same exports;
  - **cycles:** if a script includes another one that is still loading along the same
    chain, the inclusion fails with an `IncludeCycleError` that shows the chain (e.g.
    `app://a.js → app://b.js → app://a.js`). This also applies to `includeAsync`:
    the chain of whoever requested the load is checked, so two asynchronous loads do
    not stay stuck waiting for each other (the user's choice: an error, not partial
    exports as in Node.js).
  ```js
  // app://lib/config.js
  exports.MAX_ITEMS = 50;
  exports.readConfig = async () => JSON.parse(await system.storage.readText("config"));

  // app://main.js
  const { readConfig, MAX_ITEMS } = include("app://lib/config.js");
  const { Chart } = await includeAsync("app://lib/chart.js"); // only when needed
  ```
- **Allowed addresses (proposed):** only `app://`, i.e. the app folder or `.pak` (R-31,
  D-052); relative addresses are resolved against the including script. No scripts
  from the network: remote code must not be able to reach the native APIs (AGENTS.md
  §5.4).
- **Libraries published as ES modules** (most of today's web libraries): the language's
  own `import` is not used for app scripts (R-30); `luana-pack` turns a library into a
  plain script that fills `exports` when it packages the app (D-066).

### D-031 — App folder and `app://` protocol · `confirmed` (the user's approval, 2026-12-08)
- **What (R-31):** each app has an isolated root, a folder or a `.pak` file (D-052); its
  resources are reached with **`app://` followed by the path inside it**, for example
  `app://img/logo.png` or `app://lib/utils.js`.
- **Only the app accesses its own resources (the user's choice):** the same address in
  two apps points to two different roots; an app has no way to refer to another one's
  resources. Implementation (proposed): the `app://` resolver lives in the host of
  each app and is bound to its root; WebKit reaches it through a URI scheme handler of
  the app's own WebKit context (D-049, D-051).
- **Security rules (proposed):**
  - normalized paths: no `..` or symbolic links that leave the root;
  - app root read-only (it is the installed package); the data the app writes lives
    elsewhere, through `system.storage` or `system.fs`;
  - no `file://`; external files only through `system.fs`, within the permission
    limits (Electron apps' `file://` addresses are translated by their wrapper,
    D-064);
  - `app://` is registered as a secure context, so the web APIs that require it work.
- **Discarded alternative:** `file://` addresses as in Electron (considered on
  2026-12-08; the user chose to keep `app://`).

### D-032 — Windows 11, macOS Big Sur, Xiaomi MIUI hybrid design · `confirmed` (requirement), details in Phase 5
- **What (R-32):** the visual style combines the three references; it is defined in
  Phase 5 and recorded in §3.
- **Inspiration, not copying:** visual language and behaviors are taken up, not icons,
  logos, wallpapers or other protected graphic elements of the three systems.

### D-033 — Ecosystem of Luana devices · `proposed` (2026-11-11)
- **What:** a system service in Rust (*continuity daemon*) that connects the devices of
  the same user. Planned features, in priority order (to be confirmed, DA-12 (d)):
  1. **pairing** of devices with a QR code or a numeric code; a key pair per device;
     list of trusted devices in Settings;
  2. **sending files and links** between nearby devices;
  3. **shared clipboard**;
  4. the phone's **notifications, calls and text messages** shown and handled on the
     desktop;
  5. **app continuity** (*handoff*): an app picks up on the desktop what was being done
     on the phone and vice versa, through a `system` namespace (D-029);
  6. **sync** of settings, contacts, calendar, passwords and Wi‑Fi networks;
  7. **instant hotspot** from the phone and **unlocking** the desktop with the phone
     nearby;
  8. later: tablet as a second screen, shared keyboard and mouse.
- **Principles (from the security constraints, AGENTS.md §5):**
  - end-to-end encryption between devices, on a channel authenticated by the pairing
    keys (candidate protocol: Noise); no data in the clear outside the device;
  - **no mandatory cloud**: everything works on the local network and Bluetooth; for now
    there is no relay service for distant devices, but the design leaves room for one
    (D-076);
  - apps reach the ecosystem **only through the broker** and only with the permission
    declared in `package.json` (e.g. `devices.handoff`, `devices.share`);
  - every device can be revoked; revocation invalidates its keys on all the others;
  - protocol with a version number and negotiation, so that devices with different
    Luana versions keep talking to each other (backward compatibility, R-25).
- **Device discovery:** Bluetooth LE for proximity, then local network. Today the
  distribution excludes `zeroconf` (Avahi): to decide whether to re-enable mDNS only for
  this service or to use an own announcement (DA-12 (b), open).
- **Why:** R-33. It makes sense only with working desktop and mobile, so the phase comes
  after Phase 7; the earlier phases must however plan for it: broker permissions
  (Phase 3), runtime APIs (Phase 4), "Devices" panel in Settings (Phase 6).
- **References to study:** KDE Connect / GSConnect (open protocol with similar
  features), Apple Continuity, Google Quick Share.

### D-034 — A PC with few resources as build host · `confirmed` (2026-11-12)
- **What:** until the full build host exists (DA-11), Phase 1 is built on a PC with
  few resources (4 cores, about 8 GB of RAM, 40-75 GB of free disk, Debian 13), meant
  to stay for a long time (the user's choice). The user's own computers are never
  described or named in the repository (the user's rule): only the resources a build
  needs. `kas/low-resources.yml` sets 2 bitbake tasks and `make -j 3` (at most 6
  compilations together, so RAM does not run out), `rm_work` (deletes the work files
  of each finished recipe) and a clean stop of the build below 5 GB free. Enabled with `--low-resources` (D-036).
- **Why:** the Phase 1 image should fit in about 30-40 GB with `rm_work` (estimate, to
  be measured at the first build); the first build is long, later ones reuse the
  `sstate` cache.
- **Measured at the first build (2026-11-11):** about 3 hours and 45 minutes of actual
  build, `build/` 26 GB and `sources/` 0.4 GB; RAM never below 3 GB available; `wic`
  image of 8.6 GB nominal (4 GB slots A and B) and 695 MB actually used.
- **Measured in QEMU (2026-11-12):** system 612 MB used in the slot; idle memory in use
  about 70 MB out of 2 GB. Incremental build after a fix: 2-3 minutes.
- **WPE WebKit (Phase 2), decided 2026-12-09 (closes DA-11):** this PC stays the build
  host. The estimate "not enough" came from the usual advice (2 GB of RAM per
  compilation process, 16 GB in all); a WebKit build on a laptop with fewer resources
  has been done before, only much slower. So WebKit is tried here at the start of
  Phase 2 with the low-resources settings: 2 or 3 compilations at once, no debug
  information (`-g0`), `rm_work`, swap on the disk of the host for the final link, and the
  time and memory measured and written here. The limit to watch is free disk space:
  at least 80 GB free before the first WebKit build (76 GB on 2026-12-09, after removing
  the Windows test disks; the CVE databases of D-072 take more if downloaded). If the
  measured build does not fit, a second build
  host is chosen then, from the numbers (the user's choice, 2026-12-09).
- **Discarded alternative:** a separate preparation script for small hosts:
  `tools/setup-host.sh` already covers Debian 13.

### D-035 — Downloads from the Yocto mirror, no QEMU built by Yocto · `confirmed` (2026-11-12)
- **Problem (first build, 2026-11-11):**
  - the `git.yoctoproject.org` git server serves clones at about 17 KB/s, even those
    reduced to the last commit: the `linux-yocto` kernel (several GB) would have taken
    days. The connection is not the cause: from kernel.org downloads run at 13 MB/s,
    from the Yocto HTTP mirror at about 3 MB/s;
  - the `qemuboot` class (included by the machine through `qemuboot-x86.inc` and by
    `kas/dev.yml`) and the `ovmf` recipe made bitbake build QEMU with graphics, hence
    Mesa, LLVM and Clang: hours of compilation and a risk of running out of RAM, for
    tools we do not use.
- **What:**
  - `kas/base.yml`: `PREMIRRORS` maps the `git.yoctoproject.org` repositories to the
    archives of the official mirror `downloads.yoctoproject.org/mirror/sources/`. The
    commit stays the one pinned in the recipe, verified by git; if the archive is older,
    bitbake fetches only the missing commits from the git server;
  - machine and `kas/dev.yml` without `qemuboot` and without `ovmf`: testing uses
    `tools/run-qemu.sh` with the QEMU and OVMF of the build host. The `QB_*` variables,
    which served only `runqemu`, are gone too.
- **Effect:** compilation tasks go from about 838 to 682; `qemu-native` (small, needed
  by the package installation scripts) and `qemuwrapper-cross` remain.
- **Discarded alternatives:** shallow clone (`BB_GIT_SHALLOW`), which stays slow on the
  same server; keeping `runqemu`, which is not needed because there is
  `tools/run-qemu.sh`.

### D-036 — Two build modes: full-performance default, low resources on request · `confirmed` (2026-11-12)
- **What (user's request):** `tools/build.sh` builds by default at full performance
  (`kas/desktop-amd64.yml:kas/dev.yml`, bitbake settings: all cores, work files kept).
  The low-resources mode (`kas/low-resources.yml`, D-034) stays as a second choice and
  is enabled only explicitly with `tools/build.sh --low-resources` or
  `LUANA_LOW_RESOURCES=1`.
- **Resource check:** the script measures RAM and free space. In default mode it warns
  below 15 GB of RAM (a 16 GB PC shows a bit less) and, at the first build, below
  100 GB free (estimate: without `rm_work`; to be measured on the build host); with
  `--low-resources`, below 45 GB free (about 27 GB measured, D-034). From a terminal it
  asks for confirmation, from scripts (CI) it warns and continues.
- **Why:** the repository is public and anyone must be able to reproduce the build
  without help: the recommended configuration is the default, the choices are explicit
  and documented (`docs/development.md` §3, with the equivalent kas commands), errors
  say what to do. A hidden automatic switch made the build less predictable and did not
  reflect the reference machine.
- **Discarded alternatives:** two separate scripts (duplicated checks and keys); a
  dedicated kas file for the default mode (not needed: they are bitbake's settings);
  stopping the build below the threshold (whoever knows what they are doing must be
  able to go on).
- **Checks done:** syntax; with a fake `kas`, all cases (help, unknown option, default,
  update, shell, `--low-resources`, variable, terminal confirmation answered yes and no,
  RAM and disk warnings at the first build); real incremental build in low-resources
  mode.

### D-037 — Repository in English · `requirement` (2026-11-12)
- **What (user's request, AGENTS.md §6):** everything in the repository is written in
  **English**: identifiers, comments, script options and messages, recipes,
  configurations, systemd units, GRUB menu and theme texts, documentation and commit
  messages. Italian only where it is needed for the user's language, that is in
  translation files (language packs) and in the locale lists of the distribution. No
  Italian aliases of options or commands.
- **Why:** the repository is public and must be readable and reproducible by anyone.

### D-038 — Phase 1 cleanup: package inventory, trimming, EFI partition check · `confirmed` (2026-11-12)
- **Why:** AGENTS.md §5.5 requires a recorded reason for every package in the image;
  before it only kernel modules and firmware (D-025) had one. The review also closed
  the checks left open "for the first build" (D-024, D-025, D-026).
- **Removed** (each one checked with a build and a full QEMU test):
  - `busybox-syslog`: second system log next to systemd-journald
    (`VIRTUAL-RUNTIME_base-utils-syslog = ""` in the distribution);
  - `busybox-udhcpc`: second DHCP client, systemd-networkd already does DHCP
    (`BAD_RECOMMENDATIONS`);
  - `kbd-keymaps-pine`: keyboard layouts for Pine64 devices only (`BAD_RECOMMENDATIONS`);
  - `libssh`, `libgcrypt`, `libgpg-error`: pulled only by cryptsetup's LUKS2 SSH token
    plugin, which keeps unlock keys on a remote SSH server (`PACKAGECONFIG:remove =
    "ssh-token"`);
  - volatile bind mounts: `VOLATILE_BINDS = ""`. The `volatile-binds` package stays
    (systemd depends on it) but installs no units; before, its units for `/var/lib`,
    `/var/cache`, `/var/spool` were inactive only because `/var` was already writable,
    and `/srv` was bound to a tmpfs;
  - `/var/volatile` tmpfs line removed from fstab (`base-files` bbappend) and OE's
    `00-create-volatile.conf` masked (`/etc/tmpfiles.d/… → /dev/null`): it made
    `/var/tmp` a link into `/var/volatile` while `/var/log` was already a real
    directory. Both are real directories on the data partition.
- **Added:** `dosfstools` (`fsck.vfat`): `efi.mount` requires
  `systemd-fsck@dev-disk-by\x2dpartlabel-esp.service`, so the EFI partition is checked
  and repaired at every boot before being mounted. GRUB writes `grubenv` there at every
  boot: a power loss can leave the FAT file system dirty (seen during the QEMU tests).
- **Kernel:** `CONFIG_MMC_SDHCI_ACPI=m` and `CONFIG_MMC_SDHCI_PLTFM=m` in `storage.cfg`;
  `do_kernel_configcheck` reports nothing.
- **Inventory of the image** (816 packages: 552 kernel modules and 121 firmware
  packages, reasons in D-025; the other 143 below, grouped by purpose; `-locale-it`
  packages are the Italian translations of each program, installed by
  `IMAGE_LINGUAS`):
  | Purpose | Packages | Reason |
  |---|---|---|
  | Kernel | `kernel-base`, `kernel-modules` (meta-package of the modules) | the Linux kernel's modules; the kernel itself is on the EFI partition, in each slot's boot files (D-014, D-048) |
  | Hardware | `packagegroup-luana-desktop-hw`, `wireless-regdb-static` | firmware group and Wi‑Fi regulatory database (D-025) |
  | Boot | `grub-editenv`, `grub-locale-it` | `grub-editenv` for RAUC (D-026), with its translation; GRUB itself is on the EFI partition, not in the slot (D-048) |
  | Init and devices | `systemd`, `systemd-conf`, `systemd-extra-utils`, `systemd-udev-rules`, `systemd-vconsole-setup`, `systemd-serialgetty`, `systemd-mime`, `udev`, `udev-hwdb`, `kmod`, `libkmod2`, `libsystemd0`, `libsystemd-shared`, `libudev1`, `libseccomp`, `libnss-myhostname2`, `libnss-resolve2`, `libnss-systemd2`, `volatile-binds` | systemd as init (D-016) and its direct dependencies; `systemd-serialgetty` for the serial console |
  | Network | `systemd-networkd`, `netbase` | network configuration (DHCP included); protocol and service tables |
  | IPC | `dbus-1`, `dbus-common`, `dbus-tools`, `libdbus-1-3`, `libexpat1` | D-Bus, needed by systemd and by RAUC's service |
  | Encryption and storage | `cryptsetup`, `systemd-crypt`, `libdevmapper`, `luana-storage`, `e2fsprogs-mke2fs`, `e2fsprogs-e2fsck`, `libext2fs2`, `libe2p2`, `libcom-err2`, `dosfstools`, `util-linux-fsck`, `util-linux-mount`, `util-linux-umount`, `libmount1`, `libblkid1`, `libfdisk1`, `libsmartcols1`, `libuuid1` | LUKS2 data partition, repart, mounts and file system checks (D-026, D-038) |
  | Updates | `rauc`, `rauc-conf`, `rauc-service`, `rauc-mark-good`, `libglib-2.0-0`, `libjson-glib-1.0-0`, `libnl-3-200`, `libnl-genl-3-200`, `libcurl4`, `libnghttp2-14`, `libidn2-0`, `libunistring5`, `libffi8`, `libpcre2`, `shared-mime-info`, `shared-mime-info-data`, `libxml2` | signed A/B updates (D-018, D-026). `libcurl` (with `nghttp2`, `idn2`) and `libnl` come from RAUC's default `network` and `streaming` features: kept for installing updates directly over HTTPS (Phase 8); `shared-mime-info` and `libxml2` are required by GLib |
  | Crypto and certificates | `libssl3`, `libcrypto3`, `openssl`, `openssl-bin`, `openssl-conf`, `ca-certificates` | bundle signature checking (RAUC), HTTPS for updates; certificate authorities for HTTPS |
  | Login and accounts | `libpam`, `libpam-runtime`, `pam-plugin-*` (deny, env, faildelay, group, keyinit, limits, loginuid, mail, motd, namespace, nologin, permit, rootok, securetty, shells, umask, unix, warn), `shadow-base`, `shadow-securetty`, `util-linux-agetty`, `util-linux-sulogin`, `libcrypt2` | authentication (`pam` distribution feature, logind), text login, emergency shell |
  | Console | `kbd`, `kbd-keymaps`, `kbd-consolefonts`, `keymaps` | keyboard layouts and fonts of the text console |
  | Base system | `base-files`, `busybox`, `os-release`, `ldconfig`, `libc6`, `libgcc1`, `libstdc++6`, `libacl1`, `libattr1`, `libz1`, `libzstd1`, `liblzma5`, `libpopt0`, `libjson-c5`, `util-linux-flock`, `packagegroup-core-boot` | file system layout and basic tools (BusyBox, until our own shell exists), C/C++ runtime, compression libraries, dependencies of the packages above |
  | Swap | `luana-memory`, `util-linux-mkswap`, `util-linux-swapon`, `util-linux-swapoff`, `util-linux-swaponoff` | `luana-memory` sets up the compressed swap in RAM (D-070); the `util-linux` tools are hard dependencies of systemd and are the ones it uses |
  | Locales | `locale-base-it-it`, `locale-base-en-us`, `glibc-locale-it` | Italian and English for the users (§6 of AGENTS.md allows Italian here) |
- **Measured (QEMU, 2026-12-09):** system 480 MB in the slot (458 MiB, erofs lz4hc; 610 MB
  on 2026-11-12, then the GRUB packages, D-048, and the NVIDIA firmware, D-071, left);
  whole disk image 8.7 GiB (A and B slots, EFI partition, free space for the data
  partition); idle memory in use 81 MiB out of 2 GiB (`free`, after boot, with zram
  active and empty, D-070). On real hardware: Phase 10, check 10.19.
- **Checks done:** three builds (low-resources mode), full QEMU test from a new disk:
  first boot (`running`, no failed units, EFI partition checked, data partition
  created), A/B update to B confirmed by `rauc-mark-good`, boot of B interrupted by a
  reset → automatic rollback to A, EFI partition clean after the reset.
- **`dbus-daemon: Failed to drop supplementary groups: Operation not permitted`** at
  every boot (understood 2026-12-08, left as it is): dbus 1.16's unit already starts
  the daemon as `messagebus` (`User=messagebus`), and `system.conf` still asks it to
  become `messagebus` (`<user>`); without libaudit, dbus then calls `setgroups()`,
  which an unprivileged process may not do, and only warns. `setgid`/`setuid` to its
  own ids succeed and the daemon has no supplementary groups anyway, so nothing is
  lost. Upstream code unchanged (dbus `main`, checked 2026-12-08). Discarded: a patch
  to dbus (code to maintain for a log line), running dbus as root so it drops
  privileges itself (more privilege at start).
- **Seen, expected:** RAUC's "No bootable
  slot found" message during `rauc-mark-good`, expected (the slot is marked as tried
  until it is confirmed); the kernel warns that the GPT backup header is not at the end
  of the disk on the first boot in QEMU (the emulator disk is enlarged after the image
  is written).

### D-039 — Intel SOF audio firmware from sof-bin · `confirmed` (2026-11-12)
- **What:** own recipe `sof-bin` (`layers/meta-luana-desktop/recipes-bsp/sof-bin/`),
  version 2026.09.2, from the official releases of the SOF project
  (`github.com/thesofproject/sof-bin`), added to `packagegroup-luana-desktop-hw`.
  The tarball is pinned by SHA-256, the same digest GitHub publishes for the release
  asset. Installed in `/lib/firmware/intel` with the upstream layout (`sof`,
  `sof-ipc4`, `sof-ipc4-lib`, `sof-ipc4-tplg`, `sof-tplg`, `sof-ace-tplg` link).
- **Why:** R-04. Internal speakers and microphones of most Intel laptops from the 11th
  generation on go through the audio DSP, which needs this firmware; the kernel drivers
  were already enabled (D-025). linux-firmware 20260410 contains only the older `avs`
  firmware, not SOF.
- **Left out (R-02):** the debugging tools (`tools/`: sof-logger and others), the
  debug-log dictionaries (`*.ldc`, read only by sof-logger), the topologies for NXP
  i.MX and MediaTek ARM DSPs and the AMD topologies (the AMD driver looks in `amd/`, and
  sof-bin has no AMD firmware). Only the Intel licence remains (BSD-3-Clause with
  Intel's patent grant); the NXP licence covered only the i.MX files.
- **Compression:** every file compressed with zstd like the rest of the firmware
  (D-025); symbolic links re-pointed to the `.zst` names, repeating until nothing
  changes because some links point to other links (e.g. `arl` → `mtl`); the build
  stops if a broken link remains. Result: 570 files and 70 links, 17 MB installed
  (about 57 MB uncompressed), 12.7 MB package.
- **AMD:** the kernel also enables SOF for recent AMD laptops (Rembrandt, ACP 6.3/7.0),
  but neither linux-firmware 20260410 nor sof-bin ships AMD SOF firmware. Most AMD
  laptops use the ACP drivers without SOF; to be checked on real hardware.
- **Updates:** a new sof-bin release is a new recipe version with its new digest; the
  release notes of the SOF project are part of vulnerability monitoring (D-012).
- **Discarded alternatives:** using upstream `install.sh` (it installs the tools and
  needs rsync); installing only the platforms enabled in the kernel (saves little and
  is easy to get wrong when new platforms are enabled).
- **Checks done:** package contents (all files compressed and valid zstd, no broken
  links, no `.ldc` or ARM files); image boots in QEMU (`running`, no failed units) with
  the firmware in `/lib/firmware/intel`; system 627 MB in the slot (610 MB before),
  idle memory unchanged (about 76 MB). Real
  check on an Intel laptop in the hardware test session (ROADMAP Phase 10, check 10.8, D-040; QEMU
  has no audio DSP).

### D-040 — Real hardware checks in one test session · `requirement` (2026-11-12)
- **What (user's request):** the checks that need real PCs (QEMU cannot do them: audio
  DSP, Wi‑Fi, Bluetooth, GPUs, laptop platform, BIOS and Windows dual boot, TPM…) are
  not done step by step: they are gathered in a list, Phase 10 in `ROADMAP.md` (a phase
  of its own at the end of the roadmap, the user's choice of 2026-12-09, so the real
  tests stay apart from the implementation), and done all together in one session.
- **How to apply:** every step that leaves something to check on real hardware adds a
  row to the Phase 10 table (check, hardware needed, originating step or decision) and
  says so in its own entry; the step itself is closed when its QEMU checks pass.
- **Why:** fewer sessions on physical machines, the same image tested on all of them,
  and a single place to see what is still unproven.

### D-041 — Kernel options checked against the final configuration; VM guests and laptop GPIO/I2C · `confirmed` (2026-11-12)
- **Problem (found while reviewing the video drivers):** some options of our fragments
  never reached the kernel, and no check noticed:
  - `DRM_VMWGFX` (VMware) and `DRM_HYPERV` (Hyper‑V) depend on `HYPERVISOR_GUEST`,
    which was off;
  - `I2C_DESIGNWARE_PLATFORM`, the I2C controller of the touchpads and touchscreens of
    most recent laptops, depends on `I2C_DESIGNWARE_CORE`, which was off; on top of
    that `GPIOLIB` and every Intel/AMD pin-control driver were off, so touchpad
    interrupts, buttons and sensors on GPIO lines could not work.
  `do_kernel_configcheck` does not report options dropped for a missing dependency, and
  `tools/check-kernel-fragments.py` checks only names and types (D-025).
- **What:**
  - new task `do_luana_configcheck` in the kernel bbappend, after
    `do_kernel_configcheck` and before `do_compile`: every `CONFIG_…` line (and every
    "is not set") of our fragments must be in the final `.config` with the same
    value, otherwise the build stops listing file, line, requested and actual value;
  - new fragment `virt-guest.cfg`: `HYPERVISOR_GUEST`, paravirtualization and KVM guest
    support; Hyper‑V core, VMBus and synthetic disk built in (`=y`: Generation 2 VMs
    boot from it and there is no initramfs), network, integration services, balloon,
    mouse and keyboard; VMware paravirtual SCSI built in, vmxnet3, VMCI, balloon;
  - `input-platform.cfg`: DesignWare I2C core, platform and PCI front ends, Intel LPSS
    (PCI and ACPI, plus the LPSS clocks of older Atom devices), `GPIOLIB` and the
    pin-control drivers built in (`=y`, so GPIO interrupts exist when I2C-HID devices
    are probed) for AMD and for consumer Intel platforms from Haswell/Bay Trail to
    Meteor Lake and the generic platform driver of newer ones; server platforms left
    out.
- **Checks done:** `tools/check-kernel-fragments.py`: 200 options, 0 errors; the new
  task finds all of them in the final configuration; `do_kernel_configcheck` reports
  nothing. QEMU: system `running`, no failed units, "Hypervisor detected: KVM" and
  kvm-clock in use, the new modules (`vmwgfx`, `hyperv_drm`, DesignWare I2C, Intel
  LPSS) in the image; system 629 MB, idle memory about 76 MB after a normal boot
  (104 MB right after the first boot, which creates and encrypts the data partition).
  Touchpads, buttons and VMware/Hyper‑V are checked in the hardware test
  session (ROADMAP Phase 10, checks 10.14 and 10.20, D-040).
- **Discarded alternatives:** raising `KCONF_AUDIT_LEVEL` of linux-yocto (it reports
  many options of yocto-kernel-cache that are not ours, and only as warnings); a
  separate script to run by hand (it would be forgotten, like the dependency check).
- **Our fragments never lower an option of the reference configuration (2026-12-08):**
  `wwan.cfg` had `CONFIG_USB_SERIAL=m` while Yocto's `common-pc` sets it to `y`; as a
  module, the USB serial core turned common-pc's built-in FTDI and PL2303 drivers into
  modules too, and `do_kernel_configcheck` warned about `USB_SERIAL_FTDI_SIO`. Now
  `wwan.cfg` keeps it built in (`y`), and the modem drivers (`option`, `qcserial`) stay
  modules. Checked: no warning in the build, `usbserial` and `ftdi_sio` built in.

### D-042 — Plan of step 3b + 4c: initramfs, persistent /etc, erofs + dm-verity, UKI · `confirmed` (choices of the user, 2026-11-12; details approved 2026-12-08)
- **Sub-steps**, each tested in QEMU with boot, A/B update and rollback:
  1. **4c.1** systemd initramfs, with Intel (new recipe, from Intel's official files)
     and AMD microcode loaded early (**3b**);
  2. **4c.2** persistent `/etc`;
  3. **4c.3** erofs system verified by dm-verity (a corrupted block stops the boot);
  4. **4c.4** unified kernel image (UKI) per slot.
- **`/etc` (user's choice):** an **overlay** — the `/etc` of the image stays read-only
  as the lower layer, changes go to an upper layer on the encrypted data partition,
  mounted by the initramfs. Against the known risk (a modified file hides the new
  version brought by an update), every update compares the changed files with the new
  image and reports the conflicts. Discarded: stateless `/etc` (every program that
  writes to `/etc` would need its own configuration).
- **UKI and BIOS (user's choice):** for each slot the EFI partition holds both a UKI
  (UEFI, ready for Secure Boot in Phase 8) and separate kernel + initramfs (used by
  GRUB when the PC boots from BIOS, R-26); RAUC updates them together with the slot.
  Cost: about 2 × 40 MB more on the 512 MB EFI partition. Discarded: separate kernel
  only until Phase 8 (the UKI would come later, with a second change of the boot
  chain).

### D-043 — systemd initramfs and early microcode (steps 4c.1 and 3b) · `confirmed` (the user's approval, 2026-12-08)
- **initramfs** (`luana-initramfs`, in `meta-luana`): systemd in initrd mode
  (`/init` → systemd, `/etc/initrd-release` from `os-release`). It opens the slot with
  dm-verity (D-047), checks and mounts it on `/sysroot`, prepares the data partition and
  the `/etc` overlay (D-044) and switches to it. Packages: `systemd`, `udev`, udev
  rules, `mount`, `fsck`, `e2fsck`, `os-release`, BusyBox, without recommendations;
  systemd's hard dependencies (PAM, D-Bus, OpenSSL, kbd, cryptsetup libraries…) come
  along. `cpio.zst`: 13.3 MiB, with zstd level 19 (D-073).
- **Microcode** (`luana-microcode`, in `meta-luana-desktop`): builds
  `microcode.cpio`, an uncompressed archive with `kernel/x86/microcode/GenuineIntel.bin`
  (all of `intel-ucode/` from Intel's official release `microcode-20261110`, pinned to
  the commit of its tag; `intel-ucode-with-caveats/` left out, as Intel advises) and
  `AuthenticAMD.bin` (the `amd-ucode` containers of linux-firmware 20260410, the same
  file and digest as OE-Core's recipe). Reproducible: fixed times and owner, sorted
  entries. 19.5 MB.
- **Boot:** the machine lists early archives in `LUANA_EARLY_INITRD`; they are put
  uncompressed and first, before the initramfs, in each slot's UKI and in the BIOS boot
  files on the EFI partition (D-048): the kernel finds the microcode at the start of
  the first archive, as early loading requires.
- **Not in the image:** `linux-firmware-microcode-amd` (late loading is not needed).
- **Why:** microcode loaded early fixes processor bugs and vulnerabilities before any
  code runs (late loading is unsafe on many processors); the initramfs is needed for
  the encrypted `/etc` overlay and dm-verity.
- **Discarded alternatives:** OE's shell-based `initramfs-framework` (a second init
  system to maintain, while systemd already handles fsck, crypttab and veritysetup);
  `iucode-tool` to build the Intel file (concatenation is what the kernel loader
  expects, no extra tool needed); microcode built into the kernel
  (`CONFIG_EXTRA_FIRMWARE`, it would tie every microcode update to a kernel rebuild).
- **Checks done (QEMU):** boot through the initramfs ("Switching root" at about 2 s),
  system `running`, no failed units; A/B update and rollback. In a virtual machine the
  kernel skips microcode updates (the hypervisor handles them): the real check is in
  the hardware test session (ROADMAP Phase 10, check 10.17, D-040).

### D-044 — Persistent /etc overlay, data partition handled by the initramfs (step 4c.2) · `confirmed` (the user's approval, 2026-12-08)
- **Data partition in the initramfs:** `/etc` is needed before the system starts, so
  creation, unlocking and mounting of the data partition move from the system to the
  initramfs (package `luana-storage-initrd`, added by the machine through
  `LUANA_INITRD_INSTALL`):
  - `luana-repart.service`: after `/sysroot` is mounted, `systemd-repart
    --root=/sysroot` reads the partition definition of the system
    (`/usr/lib/repart.d/50-data.conf`, which stays in one place) and works on the disk
    of the slot. systemd's own initrd repart service looks inside the initramfs and
    runs before `/sysroot`, so it does nothing here; on the system it is masked;
  - `crypttab` in the initramfs, `systemd-cryptsetup@data` after repart;
  - `sysroot-var.mount`: fsck of the data partition, then mount on `/sysroot/var`; the
    mount stays after the switch as `/var`. The system itself has no `crypttab` or
    `var.mount`.
- **`/etc` overlay** (`luana-etc-overlay.service`, before `initrd-fs.target`):
  lower layer the read-only `/etc` of the slot, upper and work directories in
  `/var/lib/luana/etc-overlay/` on the encrypted data partition. Kernel:
  `CONFIG_OVERLAY_FS=y` (built in, no modules in the initramfs). BusyBox added to the
  initramfs (`mkdir`, and `/bin/sh` for the emergency shell).
- **Update conflicts** (`/usr/lib/luana/etc-overlay-conflicts`, RAUC
  post-install handler): mounts the booted slot without the overlay (non-recursive
  bind mount of `/`) and the new slot read-only, and for every file changed or deleted
  locally (upper layer) checks whether the update changes it; the list goes to
  `/var/lib/luana/etc-conflicts` and to RAUC's log. The local version is kept; the
  update never fails because of it.
- **`ldconfig.service` masked:** with a writable `/etc` it wrote `ld.so.cache` into the
  overlay, a copy that could go stale after an update and hide the cache of the new
  slot. The image already has the right cache. systemd's other "needs update" services
  stay (e.g. `systemd-sysusers` adds new system users after an update even if
  `/etc/passwd` was changed locally).
- **Checks done (QEMU, new disk):** first boot creates, unlocks, checks and mounts the
  data partition and the overlay before the switch, system `running`; host name, a new
  user, a network file and an edit of `/etc/issue` survive a reboot; RAUC runs the
  handler during the update (empty report, no differences in a same-build bundle); a
  change to `/etc/issue` written into slot B is reported as a conflict; slot B boots
  with all local changes and keeps the local `/etc/issue`; interrupted boot of B →
  rollback to A with all changes. Slot 665 MB, initramfs 19.3 MB, idle memory about
  81 MB.
- **Memory of the key derivation:** the empty key that systemd-repart creates uses
  Argon2i with up to 893 MB of RAM (2 GB VM); it is removed when the password is set,
  and the password's derivation has a memory limit for old PCs (R-25, D-058).
- **Discarded alternatives:** keeping repart and unlocking in the system and mounting
  the overlay later (programs read `/etc` from the first moment); one mount unit for
  the overlay (its directories must exist first, a mount unit cannot create them).

### D-045 — `systemui` component library and class/event model of the APIs · `requirement` (R-34, R-35, R-36), `confirmed` (the user's approval, 2026-12-08)
- **What the user fixed:** `systemui` is our UI component library (R-34), written in
  JavaScript, HTML and CSS (R-37, R-40) and reached as `system.ui`; an app declares
  `systemui` in `package.json` to use it; built-in components (buttons, headers,
  footers, text fields…) plus custom components; classes and events. The other
  `system` APIs use the same class and event model (R-35).
- **Design (the user's choices, 2026-12-08):**
  - **no custom HTML elements** (no `<sys-button>`, no `customElements`): an app's
    HTML holds only plain containers, and the interface is **built from JavaScript**
    with the classes of `system.ui`:
    ```js
    const header = new system.ui.Header({ title: "Documents" });
    const saveButton = new system.ui.Button({ text: "Save" });
    saveButton.on("click", (event) => { … });
    app.append(header.element, saveButton.element);
    ```
    each component builds standard HTML elements and exposes the outer one as
    `element`;
  - one plain JavaScript base class, `system.ui.Component` (not an `HTMLElement`),
    extended by built-in and custom components alike;
  - **lifecycle: `destroy()`**, called by the app, releases the component's listeners
    and resources and removes its element; destroying a component destroys the
    components inside it; there is no automatic cleanup, so the guide shows where to
    call it;
  - events with one uniform interface on components and APIs (`on(name, handler)` /
    `off(name, handler)`); waiting calls take an error-first callback or return a
    promise (D-053); the guide's examples use callbacks;
  - the visual style of Phase 5 (D-032) applied by default, so apps look like the
    system without styling code; themes and light/dark from the system; the library's
    CSS styles only the elements it builds, never the app's own elements;
  - **one copy for all apps:** the library is served read-only from the system image
    (`/usr/share/luana/ui`, injected by the host like `system`), not bundled in each
    app, so its files are shared in memory and on disk (D-063);
  - security rule of D-029: `system.ui` exists only if `systemui` is declared in
    `package.json`; it is interface code only and gives no native access.
- **Consequences:** the system dialogs (R-10), the shell (Phase 5) and the system apps
  (Phase 6) are built with `systemui` (D-054); so the library comes before the shell.
- **Developer guide (R-36):** `docs/systemui/`, in English (AGENTS.md §6): an index
  (`README.md`) linking every page; getting started (declaring `systemui` in
  `package.json`, first window); one page per component with purpose, constructor
  options, properties, methods, events and examples; pages on custom components and on the
  component lifecycle. Each component ships with its page, so code and guide stay in
  step. The other `system` APIs get the same kind of guide in `docs/api/` (the
  user's choice, R-36): one page per namespace (`system.fs`, `system.windows`…) with
  its classes, methods, events, the permission to declare in `package.json`, errors
  and examples.
- **Why:** the user's choice; a single way to build interfaces for us and for
  third-party developers, consistent look; the components are plain JavaScript
  classes over standard HTML elements, so they work next to any web library.
- **Discarded alternatives:** web components with custom tags such as `<sys-button>`
  (proposed, refused by the user); standard elements turned into components by a CSS
  class or a `data-ui` attribute; automatic cleanup of the components removed from the
  page (the user chose `destroy()` only).

### D-046 — Code style checked by standard tools · `requirement` (AGENTS.md §7, 2026-11-12), details `confirmed` (the user's approval, 2026-12-08)
- **What (user's request):** standard naming and style conventions of every language,
  readable layout, comments that explain the why, written into `AGENTS.md` §7 as a fixed
  rule; all the code written so far reviewed against them.
- **Tools** (run together by `tools/lint.sh`, installed by `tools/setup-host.sh` through
  pipx, no root needed): ShellCheck (`shellcheck-py`, `.shellcheckrc`), ruff for PEP 8
  and PEP 257 (`ruff.toml`), oelint-adv for the OpenEmbedded style guide
  (`tools/oelint-constants.json` declares the RAUC and Luana variables it does not
  know). Rust (`cargo fmt`, `clippy`) and JavaScript, HTML and CSS
  (ESLint, Prettier) are run as soon as the repository has code in that language
  (AGENTS.md §7), with the tools of the repository's own `package.json`. The Luau and
  XML layout checks were removed with AGENTS.md v1.9 (2026-12-08, the user's
  authorization).
  `tools/lint.sh` checks the files tracked by git: new files are added (`git add`)
  before running it, otherwise they are skipped (a ShellCheck finding in a new script
  of step 4d was found only in step 4e this way).
- **oelint-adv rules left out**, each with its reason in `tools/lint.sh`:
  `suggestedvar.SECTION/BUGTRACKER/CVE_PRODUCT` and `bbclassextend` (meant for
  recipes of software published elsewhere), `licenseremotefile` (our recipes have no
  upstream license file). Single exceptions are marked in the recipe with
  `# nooelint:` and the reason (bundle without sources, generated `grubenv`, two
  download sources of the microcode, kernel check task without override).
- **Review of the existing code (2026-11-12):**
  - shell: ShellCheck clean; script-level variables that change renamed to
    `lower_snake_case` (`reset`, `text_mode`, `userns_restriction`);
  - Python: descriptive names instead of one-letter ones, PEP 257 docstrings, ruff
    formatting; `branding/tools/render.py` checked by regenerating the theme images:
    all 19 identical, pixel by pixel;
  - BitBake: multi-line values without leading space (except `:append`, where it is
    needed), descriptions within 88 columns, `HOMEPAGE`, alphabetical dependencies,
    `DEPENDS +=`, `${localstatedir}`, `[doc]` for every custom task and function,
    recipe files with a version (`luana-storage_1.0.bb`,
    `luana-boot-config_1.0.bb`); **bbappends limited to our distribution or
    machine** (`:luana`, `:luana-amd64`), so the layers stay usable next to
    others ("Yocto Project compatible" rule). Final values of 23 affected variables
    compared before and after: same effect (only order and wording differ).
- **Why:** the repository is public and must be understandable by any developer; tools
  make the rule checkable instead of a matter of taste.

### D-047 — erofs system verified by dm-verity (step 4c.3) · `confirmed` (2026-11-12, on the `build/verified-boot` branch)
- **Slot image:** the system is an **erofs** image (lz4hc, D-048) with the **dm-verity
  hash tree appended** (`erofs-lz4hc.verity`), made by meta-oe's `image_types_verity`
  (no verity superblock, salt fixed in the machine as `VERITY_SALT`: the same system
  always gives the same root hash). wic copies that file into slot A (`rawcopy`), and
  the update bundle writes the same file into the inactive slot (RAUC slot
  `type=raw`). Kernel: `CONFIG_EROFS_FS=y`.
- **Root hash:** in the kernel command line of each slot's boot files on the EFI
  partition (the UKI and `boot.env`, D-048), generated at build time by
  `luana_slot_boot.bbclass` from the parameters of `image_types_verity`.
- **Kernel command line:** `root=/dev/mapper/root rootfstype=erofs roothash=…
  systemd.verity_root_data=PARTLABEL=root_x systemd.verity_root_hash=PARTLABEL=root_x
  systemd.verity_root_options=…`: systemd-veritysetup-generator in the initramfs
  (already there with systemd's `cryptsetup` feature) opens the slot before mounting
  it.
- **Updates:** the bundle hook (`luana-bundle-hook`, `slot-post-install`) writes the
  slot's boot files (D-048). RAUC runs slot hooks after writing the slot and **before**
  marking it bootable, while the system post-install handler runs only after the
  marking (checked in RAUC 1.15.2's source): if the hook fails, the slot stays not
  bootable. The `/etc` conflict handler mounts the new slot with `-t erofs`, without
  dm-verity (just written from the signed bundle).
- **Corrupted block:** dm-verity's default answer, a read error. A system file that
  does not match the tree is not run; the boot stops, and `systemd.crash_action=reboot`
  (the user's choice) restarts the PC after 10 s when PID 1 cannot go on, so GRUB moves
  to the other slot by itself after the slot's 3 attempts (D-058). Discarded: staying frozen with
  the message on screen (a PC far from its user would wait forever).
- **Boot menu tracked by the build:** `grub.cfg` reaches wic only through the
  `bootloader --configfile` line, which bitbake does not track; the machine adds the
  file to `do_image_wic[file-checksums]`, through `LUANA_DESKTOP_LAYERDIR` set in
  `layer.conf`.
- **Discarded alternatives:** ext4 with dm-verity (it works only if ext4 never tries
  to write, e.g. no journal replay; erofs is read-only by design and has no unused
  free space in the image); separate hash partitions per slot (a different partition
  layout and a tree over the whole partition, not just over the image); root hash in
  `grubenv` (it would mix RAUC's state with the slot's data, and GRUB rewrites
  `grubenv` at every boot); writing boot data from the system post-install handler (it
  runs after RAUC has already marked the slot bootable); `panic-on-corruption` /
  `restart-on-corruption` (with a corrupted block read only later, after
  `rauc-mark-good`, the PC would restart over and over).
- **Not covered yet:** the root hash and the boot files on the EFI partition are
  protected only by root-only access, like `grubenv` and `grub.cfg`: the chain is
  trusted only from Secure Boot on (Phase 8).
- **Checks done (QEMU, new disk):** host check of the tree (`veritysetup verify`); boot
  of A with `/dev/mapper/root` *verified*, A/B update to B verified and confirmed,
  interrupted boot of B → A; one corrupted block in B (inside
  `/usr/lib/systemd/systemd`), one `reboot` and no other action: B stops, the PC
  restarts twice by itself and A reaches the login; a new installation of the bundle
  repairs B.

### D-048 — Unified kernel image per slot on the EFI partition, lz4hc slots (step 4c.4) · `confirmed` (2026-11-12, on the `build/verified-boot` branch)
- **Boot files out of the slot:** each slot's boot files live on the EFI partition, in
  `EFI/luana/A` and `EFI/luana/B`, built by `luana_slot_boot.bbclass`
  as `<image>.slot-boot/`:
  - `luana.efi`: **unified kernel image (UKI)** made with `ukify` (systemd 259):
    systemd-boot stub, kernel, CPU microcode then initramfs (the microcode must be
    first and uncompressed), `os-release`, and the kernel command line with the
    dm-verity root hash. GRUB starts it with `chainloader … @0` (slot A) or `@1`;
  - `bzImage`, `microcode.cpio`, `initramfs.cpio.zst` and `boot.env` (GRUB
    environment block, 2048 bytes, with `cmdline_a` and `cmdline_b`): the same as
    separate files, for GRUB when the PC boots from BIOS (step 4e, R-26).
  The slot holds no kernel (`kernel-image` removed from the image; the machine drops
  `kernel-base`'s recommendation of it, which the modules brought in).
- **Two profiles in one UKI (multi-profile, systemd-stub 257+):** the same system can
  be installed in either slot, and the command line must name the slot's partition
  (`PARTLABEL=root_a`/`root_b`, `rauc.slot`). The UKI itself is profile 0, slot A (its
  own `.cmdline`), and the profile of slot B is joined as profile 1. The stub reads the
  `@N` argument even with Secure Boot, where any other argument from the loader is
  ignored, so the line that runs is always the one in the (future signed) UKI.
  Profile 0 is also what runs if the UKI is started with no argument. Found while
  building: joining both slots as separate profiles makes `ukify` add an empty base
  profile (`ID=main`, no command line) as `@0`.
- **One command line, from the build:** `LUANA_KERNEL_CMDLINE` in the machine, with
  the reason of each option; the class adds root hash, tree parameters and the slot's
  part. `grub.cfg` composes no kernel options: it reads `cmdline_x` from each slot's `boot.env` (only that name) and never chooses a
  slot without it.
- **GRUB reads only the EFI partition:** no `erofs` or `regexp` module in
  `GRUB_BUILDIN`; wic puts no kernel at the root of the EFI partition (`install-kernel-into-boot-dir=false`).
- **Updates:** the bundle carries the `slot-boot` directory; the hook (slot
  post-install, before RAUC marks the slot bootable) removes the old files of that
  slot, copies the new ones to `<bootname>.new` and renames it. Removing first keeps
  the EFI partition at two sets of boot files plus the one being written.
- **lz4hc erofs (the user's choice, 2026-11-12):** GRUB does not read the slot (its
  erofs driver refuses compressed images), so the slot can be compressed. Measured on the system without `/boot`: uncompressed
  600 MB, lz4hc 472–483 MB, lzma 444 MB (397 MB are firmware already compressed with
  zstd). lz4hc: fast decompression even on old processors (R-25), the usual choice of
  erofs (Android); lzma discarded (10–20 times slower to decompress), zstd not
  available in the erofs-utils of the build. Default 4 KiB clusters (483 MB against
  472 MB with 64 KiB): a random read decompresses one block at most. Kernel:
  `CONFIG_EROFS_FS_ZIP=y`. The decompressor only reads data already verified by
  dm-verity.
- **Discarded alternatives:** one UKI per slot built twice (two signed files of 52 MB
  in every bundle instead of one); root partition found from the root hash (systemd's
  convention: GPT partition UUID = first half of the hash; it would mean editing the
  partition table at every update, and two slots with the same system would share a
  UUID); OE's `uki` class (a single initrd, so no early microcode, and a single
  command line); GRUB passing the slot's options to the UKI (ignored with Secure
  Boot).
- **Sizes:** slot 512 MB (507 MB erofs + tree); UKI 52 MB; boot files per slot 104 MB;
  EFI partition with both slots 199 MB of 511 MB; bundle 584 MB (system and boot
  files).
- **No GRUB package in the slot (2026-12-08):** `packagegroup-core-boot` installed
  `grub-efi` (an unused `/boot/EFI/BOOT/bootx64.efi`, its `grub.cfg` from
  `grub-bootconf`, GRUB's modules) and `grub-common` (GRUB's tools), about 25 MB in
  all, while GRUB on the EFI partition is written by wic from GRUB's deployed files.
  A bbappend of `packagegroup-core-boot`, limited to our machine, removes
  `EFI_PROVIDER` from it; `WKS_FILE_DEPENDS` still builds GRUB for wic, and RAUC
  keeps `grub-editenv`. Checked in QEMU (full test, new disk, A/B update, rollback):
  no `/boot/EFI` and no `/usr/lib/grub` in the slot.
- **GRUB updated by the bundle** when it changes (D-069).
- **Still open:** signing of UKI and GRUB with Secure Boot in Phase 8.
- **Checks done (QEMU, new disk, 2026-11-12):** UKI sections checked (base `.cmdline`
  slot A, profiles `slot-a` and `slot-b`, the second with its own `.cmdline`). Slot A
  boots through the UKI (no `BOOT_IMAGE=` from GRUB), `/dev/mapper/root` verified on
  `nvme0n1p3`, erofs lz4hc, system `running`, no failed units, free memory as before
  (about 1.87 GB of 2 GB). A/B update: the hook writes `EFI/luana/B`, B boots with
  profile `@1` of its own UKI (`root_b`, `rauc.slot=B`) and is confirmed. Interrupted
  boot of B → A. One corrupted block in B (block 119138, the first compressed block of
  `/usr/lib/systemd/systemd`), B re-armed, one `reboot`: the firmware starts twice by
  itself and A is at the login in 42 s; from A, `veritysetup verify` of B fails
  exactly at that block. BIOS path tried from GRUB's command line on UEFI
  (`linux …/A/bzImage $A_CMDLINE`, `initrd` microcode + initramfs): boots, verified,
  `running`.

### D-049 — Web application model: JavaScript, HTML and CSS on WPE WebKit · `requirement` (R-37), `confirmed` (the user's approval, 2026-12-08)
- **What:** every app, shell and system interfaces included, is a web app: JavaScript,
  HTML and CSS from its own root (`app://`, D-031), run by **WPE WebKit** from the
  project's fork (D-019, D-051), with the global `system` object (D-029) in place of
  Node.js. We build and patch the engine ourselves, and adapt its APIs where needed;
  no Electron, no Chromium.
- **Process model (proposed, R-09):** one **app host** process per app, a small Rust
  program that is WebKit's "UI process": it creates the app's windows, answers every
  UI request of the engine (D-055) and implements the `system` APIs by talking to the
  broker (D-005). WebKit adds, per app, a **web process** (HTML, CSS, JavaScript; all
  the app's windows are related views that share it) and a **network process**. Every
  process of the app lives in the app's own cgroup (D-063). Background work runs in
  web workers.
- **The `system` bridge (proposed):** the host injects `system` with a user script and
  a script message handler (`WebKitUserContentManager`) only into frames whose origin
  is the app's own `app://` origin; each call is a message checked by the host against
  the granted permissions, never a direct native call from the page. Remote pages,
  iframes from the network and web views never see `system` (AGENTS.md §5.4).
- **Default content security policy of app pages (proposed):** scripts only from
  `app://` (`script-src 'self'`), no inline scripts or event attributes, no `eval` or
  `new Function`, network requests only to the hosts declared in `package.json`, like
  the extensions of the Chrome Manifest V3. Remote content goes into web views (D-051).
- **JavaScriptCore JIT:** on, since web apps need it; JavaScriptCore keeps its JIT
  memory write-protected while code runs. A lower-memory profile with fewer JIT tiers
  is part of D-063.
- **Why:** the user's choice (2026-12-08): developers find far more web apps than Lua
  apps, and the web is the most widespread way to write interfaces; the memory cost of
  web apps is addressed by D-063 and existing Electron apps by their wrapper (D-064).
- **Discarded alternatives:** Lua apps on our own framework (the first model: few
  developers and apps would have had to adapt to it); Electron's architecture for every
  app and TypeScript (both considered on 2026-12-08, the user chose to keep the
  original model in plain JavaScript); Electron or Chromium per app (the memory and
  update problem we want to avoid, R-43); Node.js next to WebKit (a second JavaScript
  engine, V8, more memory and more surface).

### D-050 — No drawing framework of our own: WebKit draws, the compositor composes · `requirement` (R-38), `confirmed` (the user's approval, 2026-12-08)
- **What:** WebKit draws every app with the GPU through **EGL + OpenGL ES 2.0/3.x**
  (Mesa on desktop, the Android drivers through libhybris on mobile, D-014); since
  WebKit 2.46 its 2D drawing uses the Skia copy bundled in WebKit's own tree, with a
  CPU path when there is no usable GPU (virtual machines, old PCs, R-25).
- **Presentation:** the host's own WPE platform (D-055) receives each frame as a GPU
  buffer (`WPEBufferDMABuf`) and attaches it **unchanged** to the window's Wayland
  surface through `linux-dmabuf`: no extra copy and no second full-window texture in
  the host (D-063).
- **Without a usable GPU** (virtual machines without 3D acceleration, very old GPUs
  without OpenGL ES 2.0, missing or broken drivers), chosen by the system at start:
  - **apps:** WebKit in non-accelerated mode draws with Skia on the CPU into
    shared-memory buffers (`WPEBufferSHM`, `wl_shm`), the lightest path without a GPU;
  - **compositor:** Smithay's CPU renderer (pixman);
  - **Mesa's llvmpipe** (OpenGL ES emulated on the CPU) stays only as a fallback for
    what needs OpenGL itself, such as WebGL in a page: it works, but emulating OpenGL
    costs more than drawing on the CPU directly.
- **Why:** with web-only apps there is nothing left for a framework of our own to
  draw; letting WebKit draw and the compositor compose is the shortest path, with the
  least memory and the least code to maintain.
- **Discarded alternatives:** our own framework on Skia (`skia-safe`) drawing WebKit
  as a texture inside its scene (the previous model: a second Skia, a separate large
  build and one more copy of every frame); WebKit's built-in Wayland platform (it opens
  windows of its own, D-055).
- **Compositor (D-007):** the shell is a web app (D-054) that draws panels and
  decorations through *layer-shell*, and the private compositor ↔ shell protocol
  stays.

- **Implementation (2026-12-10):** the distribution has the `opengl` and `wayland` features;
  Mesa is built with the default x86-64 gallium drivers (llvmpipe, Intel, AMD, nouveau, virtio,
  svga: R-04 asks for varied PC hardware), EGL, GLES 2/3 and GBM, and without desktop OpenGL
  (`libGL`) and X11. `packagegroup-luana-graphics` puts the libraries and `mesa-megadriver` in
  the image. The check is `kmscube` (dev image), run by `tools/test-image.sh`; `mesa-demos` was
  discarded because it requires desktop OpenGL.

### D-051 — WPE WebKit for every app, web view and the browser, on both targets · `confirmed` (the user's choice, 2026-11-13; for every app since 2026-12-08)
- **What (R-37, R-41):** WPE WebKit, the WebKit port made for embedding without GTK,
  runs every app (D-049), the web views of the apps and the browser. Through its
  platform API (WPEPlatform, the stable default since 2.54) it hands its frames to the
  host as GPU buffers (`WPEBufferDMABuf` on desktop, `WPEBufferAndroid` on Android),
  which the host shows in its Wayland surfaces (D-050). How WPE is kept from showing UI
  of its own: D-055.
- **Same fork:** WPE and WebKitGTK are built from the same WebKit tree, from the same
  `webkitglib/<version>` stable branches and with the same security advisories, so the
  fork `adrianptr/WebKit` and its `project-os/2.54` branch (D-019) stay valid; only
  the build changes (`-DPORT=WPE`).
- **Web views:** an app can show remote content (a site, a login page) in a web view,
  a separate view with its own WebKit context (storage, cookies) and **no** `system`
  object; the app talks to it only through a message channel it declares (`webview`
  permission in `package.json`).
- **Mobile:** the same WPE on the libhybris EGL path; fallback if that fails: Igalia's
  WPE port for Android (to be evaluated in the Phase 7 feasibility check). Chromium/CEF
  and Android's WebView were set aside: another engine to maintain, or one that needs
  Android's Java runtime.
- **Why:** one engine, one build and one set of fixes for apps, web views and browser
  on desktop and mobile; GTK 4 only to host a widget would be a large extra surface
  (AGENTS.md §5.5).
- **Discarded alternatives:** WebKitGTK (GTK 4 in the image); WebKitGTK on desktop and
  another library on mobile (two engines); Servo (embeddable and in Rust, but not yet
  mature enough for full apps; to be watched).
- **Implementation (Phase 2):** recipe `wpewebkit_2.54.4.bb`, built from the fork
  (`webkitglib/2.54`, pinned to the 2.54.4 release commit, not yet to a Luana tag). Port WPE
  with WPEPlatform on and the legacy libwpe API off; options `gbm gpu-process jit dfg-jit
  remote-inspector wpe-platform`. Left out for now, to be turned on when an app needs
  them: GStreamer and everything that depends on it (video, audio, web audio, media
  source and stream, web codecs, media recorder), ATK accessibility, AVIF, JPEG XL, WOFF2
  (no recipe yet), hyphenation, speech, spell checking, bubblewrap (the sandbox is the
  cgroup and process isolation of the broker). Two build fixes are carried as patches:
  libpas C build without `stdatomic` (submitted upstream) and the missing
  `AXObjectCacheInlines.h` include in `AXTextMarker.cpp` (not yet submitted). Compile time
  is about 9 hours at `-j2` on 7.6 GB of RAM; the result is kept in sstate, and any edit to
  the recipe or its patches discards it, so those files are final before a build starts.
  `tools/test-image.sh` checks that the library is installed and its dependencies resolve.

### D-052 — App folders and `.pak` packages · `requirement` (R-39), `confirmed` (the user's approval, 2026-12-08)
- **What:** an app is either a folder or a `.pak` file; in both cases its resources
  are reached with `app://` (R-31, D-031) and the manifest is `package.json` at the
  root (R-11, data and not code: it is read without running any script).
- **`.pak` format (proposed):** a zip archive read **in place**, never extracted: the
  `app://` resolver opens entries directly (stored or deflate only). Rules checked at
  installation and when the package is opened:
  - entry names normalized: no `..`, no absolute paths, no backslashes, no symbolic
    links, no duplicate names, no encrypted entries;
  - central directory and local headers must agree (no two readings of the same
    archive);
  - limits on number of entries, size and compression ratio (no zip bombs);
  - **signature over the whole file**, in a block placed before the central directory,
    like Android's APK signature scheme v2, not per entry like JAR signing (per-entry
    signing left room for flaws such as Android's "Janus"). Closes DA-05.
- **Folders:** a folder app runs and installs like a `.pak`, without a signature and
  without a developer mode (D-068).
- **Native modules of wrapped Electron apps (D-064):** `.node` files cannot be loaded
  from inside an archive; they are written at installation into a read-only folder of
  the app, after the signature check.
- **Why:** R-39; reading in place keeps the app read-only (D-031) and avoids a second
  copy on disk.
- **Discarded alternative:** Electron's asar format (considered on 2026-12-08; the user
  chose `.pak`; the wrapper's porting tool converts asar archives, D-064).

### D-053 — JavaScript programming model: classes, events, callbacks and promises, `include` · `requirement` (R-30, R-35, R-40), `confirmed` (the user's approval, 2026-12-08)
- **Language:** JavaScript (the user's choice, 2026-12-08, after considering
  TypeScript); editors can get the `system` and `systemui` definitions from `sdk/`
  for autocompletion, but apps need no build step.
- **Classes:** the language's own `class` syntax; the objects of `system.*` and the
  `systemui` components are classes with `on`/`off`/`emit` events (R-35).
- **Asynchronous calls, two styles (the user's choice, 2026-12-08):** every `system`
  function that waits (files, network, dialogs), and `includeAsync`, accepts an
  optional **callback** as its last argument, in Node.js's error-first form; without
  it, the function returns a **promise**:
  ```js
  system.fs.readText(path, (error, text) => { … }); // callback: no promise returned
  const text = await system.fs.readText(path);       // promise, for those who prefer it
  ```
  The callback is called exactly once, always asynchronously (never before the
  function returns), with `error` set to `null` on success; an exception thrown inside
  it is reported to the app's error handler, not passed back as `error`. Neither style
  blocks the interface.
- **Our own code uses callbacks:** the shell, the system apps, `systemui` and our
  examples and guides use the callback style (the user's preference); promises stay
  available to third-party developers and to the libraries they bring.
- **Scripts (R-30, D-030):** `include()` and `includeAsync()`, with `exports`, cache
  and `IncludeCycleError`.
- **Interfaces (R-40):** HTML and CSS, with the `systemui` components as tags; any web
  library (or none) may be used on top.
- **Why:** the user's requirements; callbacks are the style the user prefers for the
  project's code, promises are what most of today's web libraries and developers
  expect, and supporting both costs little in the bridge; standard HTML keeps existing
  web code and skills usable.
- **Discarded alternatives:** promises only (the previous text; the user does not like
  them for the project's code); callbacks only (third-party code and libraries written
  with `await` would need wrappers).

### D-054 — Shell, system dialogs and setup as web apps · `confirmed` (the user's choice, 2026-11-13; web apps since 2026-12-08)
- **What:** the shell (Phase 5), the system dialogs (R-10, D-006: the portal backend
  and polkit agent show them), the desktop installation wizard (D-010) and the
  first-boot setup (D-017) are web apps built with `systemui`, like every other app.
- **Memory:** the shell and the dialog service are always running, so they get the
  strictest budget of D-063 and are never frozen; a dialog opens as a view of the
  already running dialog service, not as a new process.
- **Why:** a single model for everything; the installation medium (D-010) needs the
  same host and engine as the installed system, nothing more.

### D-055 — WebKit shows only our system UI · `requirement` (the user, 2026-11-13), `confirmed` (the user's approval, 2026-12-08)
- **What (the user's requirement):** WPE WebKit must never show dialogs, menus or windows
  of its own: every request of a web page for UI goes through the system dialogs (R-10)
  and the components of `systemui`.
- **Why it is possible:** unlike WebKitGTK, which builds GTK dialogs and menus by itself
  when a signal is not handled, WPE has no toolkit and passes these requests to the
  embedder through signals of `WebKitWebView`; WebKit's Wayland, DRM and headless
  outputs are only *platform implementations* of WPEPlatform, and an embedder can
  provide its own by subclassing `WPEDisplay`, `WPEView` and `WPEToplevel`.
- **How:**
  1. **Own WPE platform:** the app host implements `WPEDisplay`, `WPEView` and
     `WPEToplevel` (Rust, through bindings) and sets it as the primary display, so the
     web process renders off-screen and WPE never opens a Wayland window or talks to the
     compositor: its frames reach the host as `WPEBuffer`s (shown as in D-050), and
     input comes only from the host's windows. The built-in Wayland and DRM platforms
     are left out of the build in the fork (headless kept only for tests), so no code
     path can create a window of its own.
  2. **Every UI request handled** by the app host, which answers it and
     stops the default handler (the signal returns `TRUE`):
     | WebKit signal | Shown with |
     |---|---|
     | `script-dialog` (`alert`, `confirm`, `prompt`, leave-page confirmation) | system dialog (`system.dialogs`) |
     | `show-option-menu` (`<select>` lists) | `systemui` popup menu, in a popup surface of the app drawn by its own web process |
     | `context-menu` | `systemui` context menu, drawn the same way |
     | `run-file-chooser` | system file dialog through the broker (D-005, D-006); the page receives only the chosen files |
     | `permission-request` (location, notifications, camera, microphone, clipboard, pointer lock…) | system permission dialog; denied when unanswered, as WebKit's own default |
     | `authenticate` (HTTP login, client certificates) | system credentials dialog |
     | `load-failed-with-tls-errors` | system error page; no bypass by default (AGENTS.md §5.6) |
     | `show-notification` | system notifications |
     | `create`, `ready-to-show`, `close` (`window.open`), `enter-fullscreen`, `leave-fullscreen` | windows of the app host, decided by the app |
     | `decide-policy` (downloads, new windows, navigation) | the app, then the system download and permission rules |
  3. **Portal requests:** whatever WebKit asks through `xdg-desktop-portal` (e.g. the
     file chooser from its sandbox) reaches our portal backend, which shows the same
     native dialogs (D-006).
  4. **Guard for new WebKit versions:** a test lists the signals of `WebKitWebView`
     and fails if one that can ask for UI is not handled by the host; it runs at
     every rebase of the fork (D-019), so a new kind of request cannot slip through
     with WebKit's default. A set of test pages triggers each request and checks that
     our handler answers and that the app has no surface other than its own windows.
- **Inside the page:** buttons, check boxes, scroll bars and media controls are drawn
  by WebKit in the page itself, with its own theme; they are not dialogs. Restyling
  them to the system style (D-032) is a patch of the fork's theme, to be decided in
  Phase 5. `<input type=color>` has no picker in WPE today; if enabled, it uses ours.
- **Discarded alternatives:** WebKit's built-in Wayland platform (it creates its own
  toplevel windows on the compositor); leaving signals to their defaults (behaviour
  that changes between WebKit versions, and outside our style and permission model).

### D-056 — Published release images · `requirement` (R-42, 2026-11-13), formats `confirmed` (the user's choice), details `proposed`
- **What gets published at every release:**
  | Target | File | Use |
  |---|---|---|
  | Desktop amd64 | `luana-<version>-amd64.iso` | installer (D-010): **hybrid ISO**, boots from USB stick and DVD, UEFI and BIOS (R-26); written with Rufus, Etcher, Ventoy or `dd` |
  | Each phone model | `luana-<version>-<device>-fastboot.zip` | images plus flashing script (D-011) |
  | Each phone model with a custom recovery | `luana-<version>-<device>-recovery.zip` | install from the recovery (D-011) |
  | All | `SHA256SUMS` and its signature | integrity of every file, signed with the project's release key |
  No ready-made virtual machine images (the user's choice): in a VM the system is
  installed from the `.iso`, like on a PC. The `.wic` image stays a development output
  for QEMU (D-028), not a release file.
- **One signed system, every path (proposed):** the installer and the phone packages
  carry the same signed system image as the RAUC update bundle (D-026, D-047), and the
  installer checks its signature before writing slot A. Installing and updating write
  the same verified file, so the installation is tested by the same checks as the
  updates.
- **Desktop ISO (proposed):** GRUB for both UEFI (an EFI system partition image inside
  the ISO) and BIOS (El Torito), MBR and GPT for USB booting, made with `xorriso`; the
  medium starts only what the wizard needs (D-010) and no live session (R-19). Secure
  Boot with Luana keys in Phase 8 (D-009).
- **Phones (proposed):** the fastboot package flashes the boot images with the vendor
  kernel (D-014), the system image and the verified-boot metadata (`vbmeta`); on models
  that allow a custom verified-boot key (Pixels: `avb_custom_key`), the package installs
  the project's key, so the bootloader can be locked again with Luana on it. The
  flashing script is POSIX `sh` (Linux and macOS); for Windows, the plain `fastboot`
  commands in the guide, or a script if a language for it is added to AGENTS.md §7.
- **Where:** GitHub Releases of `adrianptr/luana` (proposed); the release key
  stays outside the repository (AGENTS.md §4).
- **Why:** R-42: users must be able to install Luana without building it.

### D-057 — One-command setup of a build host · `confirmed` (the user's request and approval, 2026-11-14)
- **What:** `tools/setup-host.sh` (D-028) is the only command a developer runs on a new
  Debian 13 or Ubuntu 24.04/26.04 machine to install everything the repository needs:
  - apt: the Yocto 6.0 host packages (Reference Manual list, `lz4` for
    `liblz4-tool`), QEMU and OVMF, `pipx`/`python3-venv`, `openssl`,
    `ca-certificates`, `curl`, and for `branding/tools/render.py` `librsvg2-bin`,
    `python3-pil`, `python3-numpy`, `fonts-inter`;
  - pipx: kas and the style tools of `tools/lint.sh` (D-046);
  - development keys, `en_US.UTF-8`, `kvm` group, AppArmor user namespaces (as before).
- **Checks added:**
  - **file system of the repository**, from `findmnt` (`stat` reports NTFS through
    ntfs-3g only as `fuse`): NTFS, FAT, exFAT, FUSE and network shares are reported
    with the command to clone into a Linux file system. The setup goes on, because the
    packages are needed anyway. Found on a build host where the repository was
    on an NTFS disk shared with Windows;
  - **git "dubious ownership"** (repository owned by another user, as on that NTFS
    disk): the script offers `safe.directory` for that path only, after asking;
  - **final verification** of every command, Python module, locale, OVMF, font and
    key, with the list of what is missing and a non-zero exit; RAM and free space
    compared with the two build modes (D-036), suggesting `--low-resources`.
- **`--yes`:** answers every question, for unattended setups; it includes the AppArmor
  change, so it is documented in the help and in the README.
- **Discarded:** a second script next to `setup-host.sh` (two entry points for the same
  job); `sudo VAR=value` (refused by the default sudo policy, `sudo env` is used);
  stopping on an unsuitable file system (the packages would still be missing after
  cloning elsewhere).
- **Why:** other developers must be able to prepare a machine without help; the
  dependencies were partly implicit (branding tools, `python3-venv`) and an NTFS
  checkout failed only hours into the build.
- **Checks done (2026-11-14), on the build host** (Debian 13, repository cloned
  again on ext4):
  - the script installed everything; its final checks all pass (19 commands, Python
    modules, `en_US.UTF-8`, OVMF, Inter, keys); `tools/lint.sh` clean;
  - first build from zero there, of `main` (before the script was run): 3809 tasks,
    about 3 hours in low-resources mode, no errors; then the build of this branch
    reused 3647 of its 3966 tasks (about 50 minutes, mostly the kernel) and the
    update bundle;
  - full QEMU test (§5), with the window visible: new disk on slot A (erofs root
    verified by dm-verity, `/etc` overlay, UKI with the slot's profile, system
    `running`, no failed units, about 81 MB of RAM in use), update to slot B
    confirmed by `rauc-mark-good`, a file written in `/etc` on A still there on B,
    boot of B interrupted by a reset 3 s after GRUB started it → automatic rollback
    to A (B marked bad), EFI partition clean;
  - seen on a new disk only: `rauc` logs "No bootable slot found in ORDER 'A B'"
    until the first update, because slot B is still empty (`B_OK=0`); expected, not
    an error.


### D-058 — Data unlocking with password and recovery key, 3 boot attempts per slot (step 4d) · `confirmed` (the user's choices and approval, 2026-11-14)
- **What the user chose:** the password is set **by a command after the first boot**,
  until the setup of Phase 8 exists; the **TPM is postponed to Phase 8**, together with
  Secure Boot; the **development image behaves like the release** (it asks the
  password too); every slot gets **3 boot attempts**, given back at every boot that
  completes.
- **`luana-data-key`** (`luana-storage`, POSIX sh): `status`, `setup`,
  `password`, `recovery-key`.
  - `setup`: recovery key from `systemd-cryptenroll --recovery-key` (unlocking with the
    empty key), shown and typed back to confirm it was saved (dashes, spaces and case
    ignored); password asked twice, at least 8 characters, added with
    `cryptsetup luksAddKey` (Argon2id, memory a quarter of the RAM, at most 1 GiB:
    505 MB in a 2 GB VM instead of up to 893 MB, D-044); both keys checked with
    `cryptsetup open --test-passphrase`, **then** the empty key is removed. If the setup
    stops before that, the new recovery key is removed, so it can be run again.
  - `password` accepts the current password or the recovery key; `recovery-key` asks
    the password. The new key is checked before the old one is removed.
  - Secrets only in a private directory in `/run` (RAM), removed on exit; key files
    without a final newline (a key file is used byte by byte: the recovery key printed
    with its newline was refused).
  - Why the checks before every removal: `systemd-cryptenroll --wipe-slot` removed the
    empty key even with a wrong unlock key (seen in QEMU), which would leave the data
    with keys nobody knows.
- **At boot:** unchanged `crypttab` in the initramfs (`try-empty-password=yes`, then
  `systemd-ask-password` on the screen console): the prompt accepts the password or
  the recovery key and asks again after a wrong one. Keyboard layout: US, like the
  system's console (`/etc/vconsole.conf` is on the encrypted partition, so the
  initramfs cannot read a local choice); the recovery key types the same on every
  layout. The layout chosen in the setup (Phase 8) must reach the initramfs.
- **Cost of the empty-key try:** after the setup, trying the empty key costs one
  Argon2id derivation of the password slot, about 1.9 s at every boot (QEMU). Kept
  while the partition is created with an empty key; to be removed when the setup of
  Phase 8 creates it with the password.
- **3 boot attempts per slot** (`luana-grub.cfg`, `X_LEFT` in `grubenv`): GRUB uses
  one attempt at every boot of a slot; the third sets `X_TRY=1` and the slot is given
  up after it. `rauc-mark-good` clears `X_TRY` and `luana-boot-attempts`
  (`ExecStartPost`, `rauc-conf`) puts `X_LEFT` back to 3. An empty or `0` count with
  `X_TRY=0`, as after an installation, counts as 3. Why: with one attempt, a PC
  switched off at the password prompt fell back to the previous version and the
  newer slot was never tried again (seen in QEMU); a corrupted slot still falls back,
  after 3 restarts (D-047). Like systemd-boot's boot counting.
- **Discarded:** asking the password in the initramfs on first boot, before the data
  partition is created (the user chose the command); TPM unlocking now (without Secure
  Boot the boot chain is not signed end to end); an empty key only in development
  images (the release path would be tested less); counting attempts only for slots
  not yet confirmed (a corrupted confirmed slot would restart forever, against D-047);
  confirming the slot in the initramfs before the password (failures after the
  password would no longer roll back); re-encrypting the partition at setup (data
  written before the setup stays readable to whoever copied the disk in that time:
  hours of rewriting for a case the Phase 8 setup removes).
- **Checks done (QEMU, 2026-11-14, window visible; the password prompt is on the screen
  console, so the tests type on it with QEMU's `sendkey`):**
  - new disk: `status` reports the partition not protected; `setup` refuses a wrong
    recovery key, a password shorter than 8 characters and two different passwords,
    then leaves one password (Argon2id, 505 MB) and one recovery key (PBKDF2, as
    systemd-cryptenroll sets it for a random key); a second `setup` is refused;
    nothing left in `/run`;
  - boot: a wrong password and then the right one; the recovery key at the prompt;
    `password` with the recovery key as the current key, `recovery-key` refusing the
    old password: afterwards the old password and the old recovery key no longer
    open the partition, the new ones do;
  - boot attempts: a reset at the password prompt keeps the slot (A again at the next
    boot, `A_LEFT` back to 3 after the login); update to B, B confirmed with
    `B_LEFT=3`; B interrupted at the prompt 3 times → A at the fourth boot (`B_TRY=1`,
    `B_LEFT=0`), system `running`, EFI partition clean.

### D-059 — BIOS boot with GRUB in the same disk image (step 4e) · `confirmed` (the user's approval, 2026-11-14)
- **What:** the disk that boots from UEFI also boots from a legacy BIOS (R-26), with the
  same `grub.cfg`, `grubenv`, slots and boot files on the EFI partition.
  `luana_bootloader.bbclass` (until 2026-12-08 `luana_bios_boot`) runs
  `files/bios/luana-bios-boot` at the end of
  `IMAGE_CMD:wic`, before the `.wic.bmap` map is made:
  - `core.img` built with `grub-mkimage -O i386-pc` (modules of `grub-native`) with only
    the modules the menu needs on BIOS: `biosdisk part_gpt fat normal configfile echo
    test loadenv linux minicmd search` (148 KB, 290 sectors), prefix
    `(,gpt2)/EFI/BOOT` (the EFI partition of the disk the BIOS booted from), written into
    the 1 MiB `bios_grub` partition;
  - `boot.img` into the protective MBR, keeping the BPB area and, from 0x1b8, the disk
    signature, the protective partition entry and `0x55aa`; then the sector of
    `core.img` (0x5c), boot drive 0xff (0x64), NOPs over the drive check (0x66), and
    the blocklist of `core.img` (sector after the first, count), as GRUB 2.14's
    `util/setup.c` does for a `bios_grub` partition.
  - On BIOS `grub.cfg` loads `bzImage`, `microcode.cpio` and `initramfs.cpio.zst` of the
    slot with the command line of its `boot.env` (prepared in step 4c.4, D-048); the
    update bundle already writes them for the slot it installs.
- **`tools/run-qemu.sh --bios`:** the same disk with QEMU's SeaBIOS instead of OVMF. On
  BIOS, GRUB and the kernel write only on the screen: automated tests check every boot
  with a screenshot.
- **Discarded:** `grub-bios-setup` and `grub-install` (they look for the real disk of
  their working directory and fail on an image file in the build: "failed to get
  canonical path", "disk does not exist"); a wic source plugin (more code bound to wic
  internals for the same few writes); copying the i386-pc module directory to the EFI
  partition (about 600 files; built-in modules are enough, the theme's ones too,
  D-060); the work in the class
  itself (BitBake's shell parser does not accept arithmetic expansion: the build stopped
  at parsing). Reed-Solomon codes left out (`--no-rs-codes` behaviour): they only help
  recover a `core.img` damaged on disk.
- **Updates** rewrite `core.img` and `boot.img` when they change, in the other half of
  `bios_grub` (D-069).
- **Still open:** real BIOS and CSM firmwares in the
  hardware session (Phase 10, check 10.2): some old BIOSes boot a GPT disk only if the protective
  MBR entry is marked active.
- **Checks done (QEMU, 2026-11-14, window visible):** new disk from SeaBIOS: no EFI
  firmware (`/sys/firmware/efi` missing), GRUB menu without the UEFI entry, slot A from
  `/EFI/luana/A/bzImage`, dm-verity root, encrypted data and `/etc` overlay,
  system `running`, `grubenv` written by GRUB on BIOS (`A_LEFT` back to 3); keys set up,
  update to B, slot B from its own `bzImage` and confirmed; B interrupted 3 times at the
  password prompt (screenshots) → A at the fourth boot, `B_TRY=1`, EFI partition clean.
  Then a new disk of the same image from UEFI: slot A, system `running`. The disk made
  by the script is identical, byte for byte, to the one first tested by hand.
### D-060 — Boot menu theme in the image, other systems found by GRUB (step 5b) · `confirmed` (the user's approval, 2026-11-14)
- **What:**
  - `luana-grub-theme` recipe: the theme of `branding/grub-theme` (D-023, single
    source, read from outside the layer) with the Inter 4.1 fonts of the official
    release converted to `.pf2` by `grub-mkfont` (Regular 14 and 18, Medium 18,
    SemiBold 28), only ASCII, Latin-1, Latin Extended-A, punctuation and arrows;
    Inter's OFL license next to them. Deployed and copied by wic to
    `EFI/BOOT/themes/luana` on the EFI partition, where `grub.cfg` already looked.
  - `grub-mkfont` enabled only in `grub-native` (bbappend, with `freetype-native`): the
    GRUB of the image does not change, nothing is added to the system.
  - `grub-mkfont` names a font "<name> <style> <size>" and reads the style only from the
    bold and italic flags, so the Medium and SemiBold files are named "Inter Medium
    Regular 18" and "Inter SemiBold Regular 28" in `theme.txt`.
  - `grub.cfg` loads the four fonts by name (the old `*.pf2` loop would have loaded
    nothing: GRUB expands `*` in file names only with the `regexp` module).
  - Video through the firmware only: `efi_gop` and `efi_uga` on UEFI, `vbe` in the BIOS
    `core.img` (with `font gfxterm gfxterm_background gfxmenu png`), so the menu looks
    the same from both. Not `all_video`: it also brings `video_bochs` and
    `video_cirrus`, which program QEMU's video card directly; under OVMF the screen
    became 8x32 pixels and `gfxterm` failed ("glyphs too large to fit on screen").
  - **Other systems (the user's choice):** at every boot from UEFI GRUB looks on all the
    partitions for the boot loader of known systems and adds an entry that chainloads
    it: Windows (`/EFI/Microsoft/Boot/bootmgfw.efi`), Ubuntu, Debian, Fedora, openSUSE
    (their shim), systemd-boot, and GRUB installed as `EFI/GRUB`. A system installed
    later shows up with nothing to update.
    - The search is `for loader in (*)/path` with the `regexp` module built in: `(*)`
      expands only to the partitions that have the file, then `[ -f ]` checks it.
      `search --file` prints an error on the screen for every loader it does not find.
      `regexp` changes nothing else in `grub.cfg`: only words with `*` or `?` expand.
    - The entry sets `root` to the loader's partition before `chainloader`: GRUB's EFI
      chainloader tells the started loader that it comes from the root device, and
      Windows looks for its boot configuration there. Without it the loaders found
      started as if from our own EFI partition.
    - Only FAT is built into GRUB, so it reads only EFI partitions, never the file
      systems of the other systems.
  - No decompressor messages on the screen from BIOS: `CONFIG_X86_VERBOSE_BOOTUP` off
    (`input-platform.cfg`). GRUB starts the kernel from BIOS through its 32-bit entry,
    which skips the setup code that reads `quiet`.
  - `tools/run-qemu.sh --with-disk=FILE` attaches a second disk, to see another system
    in the menu.
- **Discarded:** `os-prober` (planned in D-009): no recipe in our layers, it would be a
  package in the system run as root that mounts the file systems of other systems, and
  its entries go stale until it runs again; `os-prober` only in the installer (Phase 8),
  for the same staleness; the whole Inter font (each `.pf2` ten times bigger, slower to
  load); `.pf2` files made on the host and kept in the repository (D-023: generated
  files are not kept, and the build would depend on the host's GRUB version).
- **Still open:** from BIOS only Windows is found (D-074), no other system; with Secure Boot (Phase 8) the chainloaded loaders must pass shim's checks
  (Microsoft's and the distributions' are signed); localized menu texts (D-023).
- **Checks done (QEMU, 2026-11-14, window visible):**
  - Build: four `.pf2` fonts with the names of `theme.txt` (53 KB in all); BIOS
    `core.img` 353 sectors of 2048; kernel fragments in the final configuration.
  - UEFI with a second disk (`--with-disk`) holding two FAT partitions with fake loaders
    (copies of systemd-boot at the Windows and systemd-boot paths): themed menu with
    "Windows" and "Linux (systemd-boot)"; each entry started the loader of its own
    partition (systemd-boot found `bootmgfw.efi` only when started from the "Windows"
    one); no GRUB errors; normal boot to `running`, theme and fonts on the EFI
    partition.
  - BIOS: same themed menu, without the UEFI entry; black screen while the kernel
    starts and a clean password prompt (no decompressor messages); `running`.
  - Full test (new disk from SeaBIOS): keys set up, update to B, B confirmed with
    `B_LEFT=3`, B interrupted 3 times at the password prompt (screenshots) → A at the
    fourth boot (`B_TRY=1`, `B_LEFT=0`), EFI partition clean; then a new disk of the same
    image from UEFI: slot A, `running`.
  - Real Windows 10 (2026-12-09, QEMU/UEFI): installed from the official ISO with an
    unattended answer file on a GPT disk (EFI, MSR, NTFS), attached with
    `--with-disk` (qcow2 accepted, format read with `qemu-img info`). GRUB showed the
    "Windows" entry next to the two Luana slots; choosing it started Windows up to the
    sign-in screen. Not tested: the same on real hardware (Phase 10, check 10.3).

### D-061 — Hardware services: NetworkManager, ModemManager, BlueZ, PipeWire (step 3c) · `confirmed` (the user's approval, 2026-11-22)
- **What (the user's request: the hardware side complete before the hardware
  session, now Phase 10):** the services that make network, Bluetooth and audio usable,
  in `packagegroup-luana-services` (`meta-luana`, shared with mobile); their
  build options in the distribution configuration, trimmed to what is used.
  - **Network: NetworkManager** for wired, Wi‑Fi and mobile networks, with
    **wpa_supplicant** for Wi‑Fi and **ModemManager** (MBIM and QMI) for mobile
    broadband, plus the provider database for the APN. DNS goes to
    `systemd-resolved`, already in the system. `systemd-networkd` is turned off in
    systemd: two managers on the same interfaces would fight over them. No polkit:
    only root (later the broker, D-005) changes the network. No `dnsmasq`, PPP,
    `ifupdown`, Bluetooth tethering, and no `nftables` (NetworkManager's firewall for
    sharing a connection): not used yet.
  - **Bluetooth: BlueZ** with the profiles for keyboards, mice, audio and LE Audio;
    without OBEX file transfer, PAN networking and the deprecated tools.
  - **Audio: PipeWire with WirePlumber**, started by systemd for each user session (no
    system-wide service), with ALSA devices, Bluetooth audio (SBC; AAC needs a
    commercial license) and the ALSA plugin that routes ALSA programs to PipeWire;
    `alsa-ucm-conf` for the laptops with an audio DSP (Intel SOF, AMD ACP). No
    GStreamer, JACK, camera, Avahi, Flatpak, FFmpeg: they come with the phases that
    use them. The recipes install the user units without enabling them, so the
    `pipewire` and `wireplumber` bbappends list `pipewire.socket`, `pipewire.service`
    and `wireplumber.service` in `SYSTEMD_SERVICE`, and `systemd.bbclass` enables them
    with `systemctl --global`: PipeWire and WirePlumber start at every user login.
    **PipeWire never runs for root** (upstream `ConditionUser=!root`): audio is used
    and tested by normal users in the `audio` group, or with the seat's device access
    once there is a graphical session.
  - **Kernel:** `wwan.cfg` (desktop): USB modems (MBIM, QMI, NCM, serial AT ports), M.2
    modems on PCIe (Qualcomm MHI, Intel XMM7360, MediaTek T7xx), internet shared by a
    phone over USB (Android RNDIS and NCM, iPhone).
  - **Layers:** `meta-networking` (NetworkManager) and `meta-multimedia` (PipeWire,
    WirePlumber) of meta-openembedded, and `meta-python` because both depend on it.
  - **Build trimming:** PipeWire's recipe sets its defaults with the `class-target`
    override, which wins over a `pn-pipewire` assignment (the first build compiled
    Vulkan, Wayland, X11 and GStreamer tools): the unused options are removed with
    `:remove` instead, checked with `bitbake -e` and the dependency graph.
    `gobject-introspection-data` is opted out of the distribution (bindings for other
    languages, unused, made by running each library under emulation); the BlueZ
    bbappend drops the run-time dependencies of the never-installed Python test
    scripts, which made the build compile PyGObject.
  - **Development images only** (`kas/dev.yml`): `packagegroup-luana-dev-tools`
    with `nmcli`, `iw`, `speaker-test`/`aplay`/`amixer`, `lspci`, `lsusb`, to test the
    hardware by hand; `bluetoothctl` and `wpctl` come with their services.
  - **`tools/run-qemu.sh --audio-file=FILE`:** an HD Audio sound card whose output is
    recorded into a WAV file, to check the audio chain in the emulator.
- **Why NetworkManager (the user left the choice, asking to consider wired and mobile
  networks on every platform):** it covers wired, Wi‑Fi, mobile broadband, VPN and
  hotspot with one D-Bus API, which the shell and the settings will use (Phases 5–6);
  the Halium-based phone systems (Ubuntu Touch, Droidian) use it too, so desktop and
  mobile (D-014) share it; ModemManager is its standard companion for modems.
- **Discarded:** iwd with systemd-networkd (lighter, but no mobile broadband or VPN,
  and iwd does not work with many Android vendor Wi‑Fi drivers); NetworkManager with
  iwd (the same driver problem on phones; one Wi‑Fi backend everywhere); ConnMan with
  oFono (smaller community, oFono is fading out in favor of ModemManager); a
  system-wide PipeWire (one audio server for all users, against the isolation of
  D-005).
- **Still open:** hotspot and connection sharing (`dnsmasq`, `nftables`) and the
  firewall; captive-portal detection (it contacts a server: to be decided); on mobile,
  the modem through Halium (oFono or ModemManager, Phase 7); PipeWire for apps
  (PulseAudio compatibility, GStreamer) with WebKit (Phase 2).
- **Checks done:** dependency graph and effective build options (2026-11-14). Build
  and QEMU test (2026-11-22, `tools/run-qemu.sh --audio-file`, steps in
  `docs/development.md`): NetworkManager connects `eth0` with name resolution;
  ModemManager runs and finds no modem; `bluetooth.service` waits for an adapter;
  for a user in the `audio` group, PipeWire and WirePlumber start, `wpctl` lists the
  HD Audio card and a 440 Hz tone from `speaker-test` reaches the WAV file on both
  channels. The test found two faults, fixed: the `alsa-utils-speaker-test` package
  name and the user units never enabled. Real hardware in Phase 10 (10.8–10.13, 10.21).
- **Still open, outside this step:** udev in the initramfs prints "Failed to flush
  ACLs: Operation not supported" for the sound card and the optical drive at every
  boot; harmless today (no user session in the initramfs, the system's udev sets the
  ACLs without errors), to be understood before the graphical session (Phase 2).

### D-062 — Final name Luana and logo · `confirmed` (the user's choice; Luán on 2026-11-22, Luana on 2026-12-08)
- **What:**
  - the system is called **Luana** (the user's choice of 2026-12-08, replacing Luán;
    "project-os" was the working name). Text for people (documentation, comments, boot
    menu, `DISTRO_NAME`, UKI titles, systemd unit descriptions) writes **Luana**;
  - every technical name uses the lowercase form **`luana`**: layers `meta-luana` and
    `meta-luana-desktop`, distribution `luana`, machine `luana-amd64`, recipes and
    files `luana-*`, paths such as `/var/lib/luana` and `/EFI/luana`, variables
    `LUANA_*`, BitBake functions and classes `luana_*` (AGENTS.md §7), host name
    `luana`, repository `adrianptr/luana`; messages printed by scripts start with
    `luana:`, and the development certificates use `O=Luana`;
  - **logo (unchanged with the new name, the user's choice):** a crescent moon with two
    four-pointed stars in its hollow, a large one and a small one above it, **white** on
    night blue, night blue `#1B2559` on light backgrounds. The final file is
    `branding/logo/luana-logo.svg`: the crescent is one path (outer circle minus the
    bite circle) instead of an SVG mask, so `rsvg-convert` and any other renderer draw
    it the same way;
  - **concept:** the design canvas the logo was chosen on is kept in
    `branding/concept/` (`canvas.json` and one `.dc.html` file per artboard: main
    logo with the wordmark, and dark, light, monochrome and app icon variants). Its
    wordmark uses the Outfit font (light weight); the boot menu keeps Inter (D-023)
    until the visual style of Phase 5 decides the system fonts. On the smallest app
    icons the small stars are dropped (one star at 48 px, the crescent alone at
    24 px), so the mark stays readable.
- **Why:** the user's choice. Luana is plain ASCII, so the name for people and the
  technical name differ only in case.
- **Not renamed:** the `project-os/2.54` branch of the WebKit fork (D-019), which
  already exists; the next branches follow `luana/<version>`.
- **Effects of the rename (nothing is installed anywhere yet, so no migration of
  installed systems is needed):** the development keys move from
  `~/.config/luan/keys` to `~/.config/luana/keys`; on a build host prepared before the
  rename, `tools/setup-host.sh` installs `/etc/sysctl.d/60-luana-bitbake.conf` and the
  old `60-luan-bitbake.conf` can be deleted; a build directory made before the rename
  rebuilds the recipes whose names, distribution or machine changed. The GitHub
  repository and the local folder are renamed by the user.
- **Discarded alternatives:** `luana-os` as the technical name (longer, and the project
  needs no suffix to be told apart); a new logo (the crescent and the stars fit the new
  name too, the user's choice).

### D-063 — Memory model of web apps: closing the gap with Electron · `requirement` (R-43), `confirmed` (the user's approval, 2026-12-08); budgets after the measurements
- **The problem:** an Electron app carries its own copy of Chromium and Node.js, which
  are not shared with other apps (each app ships its own version), and runs at least a
  browser process with Node, a GPU process, a network service and one renderer per
  window, with two JavaScript heaps (Node in the main process, V8 in the page). Ten
  Electron apps are ten browsers.
- **Where the memory goes, and what we do about each part (proposed):**
  | Cost in Electron | In Luana |
  |---|---|
  | One Chromium + Node.js per app, not shared | **One engine for all:** `libWPEWebKit` and JavaScriptCore are in the read-only system image (D-047); every app maps the same pages, counted once in the page cache |
  | Main process with Node.js and its heap | **No Node.js:** the app host is a small Rust program; the `system` APIs are native code in it (D-029, D-049). The Electron layer runs its main script without Node (D-064) |
  | GPU process + compositor copy of each frame | WebKit buffers attached unchanged to the Wayland surfaces, **no extra copy** (D-050); WebKit's GPU process left off where WPE allows it |
  | A renderer per window | The app's windows are **related views sharing one web process** (D-049) |
  | UI library and fonts bundled in each app | **`systemui` installed once in the system image** and shared by every app (D-045); fonts from the system through fontconfig; shared read-only files |
  | Default caches sized for a browser | **Cache model `document-viewer`** for apps (small memory cache, no back/forward page cache); `web-browser` only in the browser |
  | Apps keep running when hidden | **Lifecycle with freezing and discarding** (below) |
- **Engine settings per app (proposed):** WebKit's memory pressure settings
  (`WebKitMemoryPressureSettings`: memory limit, conservative and strict thresholds,
  kill threshold) set by the host for the app's web process and network process, so
  WebKit itself drops caches and runs the garbage collector before the limit; a
  **low-memory profile** for devices with little RAM (fewer JavaScriptCore JIT tiers,
  smaller caches), to be measured before it is chosen; features the apps do not need
  left out of the fork's build (D-019 hardening), which also saves memory.
- **Lifecycle of an app (proposed, as on Android and iOS):**
  1. **visible:** full speed;
  2. **hidden** (minimized, other workspace, phone screen off): the page sees
     `visibilitychange`, WebKit throttles timers and stops animation frames;
  3. **frozen** after a short delay (proposed 30 s, measured in Phase 4): every process
     of the app is stopped with the cgroup freezer (`cgroup.freeze`); zero CPU, and its
     memory can be compressed;
  4. **discarded** under memory pressure: the app received a `suspend` event before
     freezing (to save its state with `system.storage`) and the host saved its session
     (`webkit_web_view_get_session_state`); its processes are ended, the window keeps
     its last image, and reopening it restarts the app with a `restore` event.
  Apps that must keep working in the background (music, downloads, calls) declare it
  in `package.json` (`background` permission, granted by the user) and are never
  frozen, only limited; the shell and the dialog service are never frozen (D-054).
- **Memory manager (proposed):** a small Rust service, part of the broker (D-005),
  that knows which apps are visible (from the compositor) and reads memory pressure
  from the kernel (PSI); it freezes hidden apps and, under pressure, discards the
  least recently used frozen ones. Each app runs in its own systemd slice with
  `MemoryHigh` (the budget, slows the app down) and `MemoryMax` (hard limit);
  `systemd-oomd` stays as the last line. **zram** (compressed swap in RAM) holds the
  memory of frozen apps, which compresses well (closes the swap question of Phase 1 if
  approved).
- **Measuring (proposed):** `tools/measure-memory.sh` reports the PSS (proportional
  set size: shared pages split among their users) of every process of each app and of
  its cgroup; the same sample app is measured on Luana and on Electron on the same
  machine. Budgets per app (normal, shell, low-memory profile) are fixed in this entry
  after the first measurements (Phase 2 test client, then Phase 4), not before.
- **Limits, said plainly:** the system can share the engine and reclaim what an app no
  longer uses, but not shrink what the app itself keeps alive (its JavaScript heap and
  DOM): a heavy app stays heavy; budgets and freezing stop it from weighing on the
  others.
- **Discarded alternatives:** one shared host process for all apps, to share a single
  network process too (it saves memory but one crash or exploit reaches every app,
  against R-09 and AGENTS.md §5.2); a prestarted "zygote" web process cloned for each
  app (fast and shared, but every app would have the same memory layout, which weakens
  ASLR; to be reconsidered only with re-randomization); killing hidden apps without
  freezing first (loses work and makes switching slow).

### D-064 — Electron wrapper component · `requirement` (R-44), `confirmed` (the user's approval, 2026-12-08)
- **What:** existing Electron apps run on Luana **without Electron**, Chromium or
  Node.js, inside a **wrapper component** that recreates the environment they expect
  (a main process with Node.js, renderer pages, preloads and IPC) on top of the app
  host and of `system.*`; **Node's native modules are emulated too** (the user's
  choice). Luana's own apps do not use the wrapper (D-049).
- **How an Electron app is made, and where each part goes (proposed):**
  | Electron | In the wrapper |
  |---|---|
  | Main script (Node.js): windows, menus, IPC, files | Runs in a separate **JavaScriptCore context inside the app host** (JavaScriptCore's GLib API, part of WPE): no Node, no extra process |
  | `require("electron")` / `import … from "electron"` | Our implementation: `app`, `BrowserWindow`, `ipcMain`/`ipcRenderer`, `contextBridge`, `dialog`, `shell`, `clipboard`, `Notification`, `Menu`, `Tray`, `nativeTheme`, `screen`, `webContents`… |
  | Node core modules (`fs`, `node:fs`…), CommonJS `require()` | Re-implemented on `system.*`: `fs` (only the folders granted through `system.fs`), `path`, `events`, `url`, `util`, `buffer`, `timers`, `stream`, `crypto`, `os`, `process`, `child_process` (with the `system.process` permission), `net`/`http` (with the network permission)… |
  | npm packages in JavaScript | Work when bundled in the `.pak` |
  | **Native modules (`.node`)** | **Node-API on JavaScriptCore:** we implement Node-API, Node's stable C interface for native modules, on top of JavaScriptCore's C API (the approach of the Bun runtime), so a `.node` file built for Linux on the same processor loads as it is. In addition, **mediated replacements in Rust** of the most used native modules (`sqlite3`/`better-sqlite3`, `keytar`, `node-pty`…), with the same API, that go through the broker |
  | Preload scripts with `contextBridge` | Supported, in an isolated script world (`WebKitScriptWorld`) of the page |
  | Renderer pages | Web pages on WPE (D-049), without the `system` object |
  | Pages loaded with `file://` (`win.loadFile()`), also inside `app.asar` | `file://` addresses inside the app (`__dirname`, `app.asar`) translated by the wrapper to `app://`; any other `file://` refused (external files go through `fs`, i.e. `system.fs` and its permissions) |
  | `.asar` archives | Converted into a signed `.pak` by `luana-port` (D-052): the device reads only one archive format |
  | Schemes registered by the app (`protocol.registerSchemesAsPrivileged`, `protocol.handle`, e.g. `app://-/` of `electron-serve`) | Registered as URI schemes of the app's WebKit context and answered by the app's main script; an app registering `app` itself is served from its own root |
  | Development server (`http://localhost`) | Part of the wrapper's own development stack, defined in Phase 4 (D-068 does not apply) |
  | `nodeIntegration: true` | **Not supported**: it would give web content native access (AGENTS.md §5.4) |
- **Native code and security:** a `.node` module is machine code: it does not go
  through `system.*`, so the only barrier is the app's sandbox (namespaces and seccomp,
  D-005). Therefore:
  - loading a third-party `.node` needs the **"Native code" permission**, asked at the
    first launch like the others (D-065) and explained to the user;
  - when a mediated replacement exists, it is used instead of the original module, and
    the permission is not needed;
  - `.node` files are built for one processor: a module built only for x86-64 does
    not run on arm64 phones; the porting tool reports it.
- **Permissions:** the Node.js and Electron APIs an app uses are mapped to the same
  permissions as `system.*` (D-065): `fs.readFile` on the Documents folder asks for
  "Files: read Documents", `child_process` for "Run programs"; the user sees and
  deselects them at the first launch like for any app.
- **Porting tool (proposed):** `luana-port` reads an Electron project, lists the APIs and
  modules it uses, what is supported, emulated, replaced or missing, writes the
  `package.json` with the permissions those APIs need and builds the signed `.pak`
  with the packager (D-066).
- **Engine differences:** Electron apps are tested only on Chromium; the APIs that
  exist only in Chromium are listed in the tool's report, with polyfills where they
  are simple.
- **Why:** R-44; most desktop web apps today are Electron apps, and the wrapper brings
  them over without bringing Electron's memory cost (R-43), while Luana's own apps keep
  the simpler model of D-029.
- **Discarded alternatives:** running real Electron (Chromium per app, the very problem
  of R-43); shipping Node.js for the main scripts (a second engine, V8, plus more
  memory and surface); porting only by hand (the user chose the wrapper); refusing
  native modules (many popular apps need one: the user chose to emulate them);
  Electron's architecture for every app (considered on 2026-12-08, the user chose a
  separate wrapper).

### D-065 — Permissions granted at first launch, deselectable and revocable · `requirement` (R-45), `confirmed` (the user's approval, 2026-12-08)
- **What:**
  - at an app's **first launch**, before its first page loads, a system dialog lists
    the permissions it asks for in `package.json`, including those behind the Node.js
    and Electron APIs it uses (D-064); each one is ticked and **can be deselected on
    its own**; the app starts with what the user left ticked;
  - every permission can be **revoked at any time** from the system settings (the app's
    page in Settings), and given back from there; a revoked permission stops working
    at once, also in a running app;
  - **system apps signed with the project's key** (shell, Settings, file manager,
    terminal…) get the permissions they need without the dialog, since they are part
    of the system (the user's choice); they are still listed in Settings, and their
    privileged operations still go through the broker and its audit log (D-005).
- **Level of a permission (the user's choice): an area with its scope**, written for
  people, e.g. "Files: read Documents", "Files: write Documents", "Run programs",
  "Network: api.example.com", "Camera", "Microphone", "Notifications", "Run in the
  background", "Native code". The `system` APIs, the Node.js APIs and the Electron
  APIs are all mapped to these entries, so the list stays short and understandable.
- **When a permission is denied (the user's choice):**
  - the API throws `PermissionDenied`, which the app must handle;
  - the app can ask again through `system.permissions`, which shows the system dialog
    **only after a user action** (a click, a key) and never by itself;
  - after **two refusals** of the same permission, the app can no longer ask: the user
    can give it back only from Settings.
- **Where it lives:** the broker keeps the granted permissions per app and checks every
  call (D-005); the dialogs are system dialogs (R-10); the specification is
  `docs/permissions.md` (Phase 3), the dialog is built in Phase 5 and the Settings page
  in Phase 6.
- **Why:** R-45; the user decides, piece by piece, and can change idea later.
- **Discarded alternatives:** one entry per API function (too many entries to
  understand); one entry per module (too coarse: reading and writing files would be
  one permission); permissions approved at installation as a whole (the previous
  model: all or nothing); asking every time a denied API is used (an app could flood
  the user with requests).

### D-066 — `luana-pack`, the packager · `confirmed` (the user's approval, 2026-12-08)
- **What:** `luana-pack`, part of the SDK, runs on the developer's machine and builds
  an app's `.pak`:
  - checks `package.json` (fields, permissions, declared network hosts);
  - follows the `include()` calls with a literal address and reports cycles with
    their chain before the app runs (the host still checks at run time, D-030);
  - turns libraries published as ES modules into plain scripts that fill `exports`
    (D-030);
  - builds and signs the `.pak` (D-052).
  Apps are plain JavaScript: nothing is compiled, and a folder app runs as it is
  (D-068).
- **SDK (`sdk/`):** `luana-pack`, `luana-port` (D-064) and the definitions of `system`
  and `systemui` for editors' autocompletion.
- **Why:** catching cycles and manifest errors before installation; one tool for Luana
  apps and wrapped Electron apps.
- **Discarded alternative:** TypeScript compiled at packaging (chosen in the morning
  of 2026-12-08, then dropped by the user in favour of plain JavaScript).

### D-067 — System shell · `confirmed` (the user's approval, 2026-12-08), details in Phase 5
- **What:**
  1. **one process** for panel, launcher, notifications and control center: related
     views sharing one web process (D-049, D-063); if it stops, systemd restarts it in
     under a second and the apps stay open, since their windows belong to the
     compositor;
  2. **lock screen as a separate app** using the standard `ext-session-lock-v1`
     protocol: if it stops, the compositor keeps the screen locked, so an error in the
     shell can never unlock the device;
  3. **window animations in the compositor** (Rust), with curves and durations chosen
     by the shell through the private protocol (D-007); the shell animates only its
     own panels, since a web page cannot move other apps' windows smoothly;
  4. **`system.shell` namespace** (window list, launching apps, notification center)
     only for the system apps signed with the project's key (D-029, D-065);
  5. **one shell for desktop and phone**, which adapts its layout to the screen and to
     touch (bar and windows on PCs, gestures and control center on phones, D-014).
- **Why:** low memory for the always-running part (R-43), a lock that does not depend on
  the shell staying alive (R-14), smooth animations, one codebase for both devices.

### D-068 — Folder apps, the same as packaged apps · `requirement` (R-39), `confirmed` (the user's choices, 2026-12-08)
- **Scope:** Luana apps, the ones written for the `system` object. Electron apps live
  in the wrapper (D-064) and get a development stack of their own, more specific to
  them, defined with the wrapper in Phase 4 (the user's choice).
- **What the user fixed:**
  - an app does not have to be packaged: a folder with `package.json` at its root runs
    **always**, with no developer mode to switch on, and can be **installed** (icon in
    the launcher, entry in Settings) like a `.pak`;
  - a folder app and a `.pak` are **the same app in two formats**: the same `app://`
    resolver (D-031), manifest checks, content security policy, sandbox and broker
    (D-005, D-049), first-launch permission dialog and Settings page (D-065), memory
    lifecycle (D-063); no rule, tool, check or message reserved to folders.
- **How:** the folder is read in place, like a `.pak` (D-052): files saved in it are
  used at the next load of a page or script, which is what makes it useful during
  development; `luana-pack` turns the same folder into a `.pak` when the app is
  published (D-066).
- **Rules that hold for every app, in both formats:**
  - the app sees its own files **read-only** (D-031): it cannot change its own code;
  - an app cannot be installed under the **id of an installed app signed by another
    key**, so it cannot reach that app's data or permissions;
  - the permissions of system apps (pre-granted, `system.shell`) depend only on the
    **project's signature** (D-065, D-067); only `.pak` files are signed (the user's
    choice), so a folder is always a third-party app, and system apps are tried
    packaged.
- **Why:** the user's choices; developing an app needs no packaging step, and an app
  tried from its folder behaves as it will once packaged.
- **Discarded alternatives:** a developer mode switched on in Settings with the
  administrator's password; folder apps that run only for the session; tools reserved
  to folder apps (automatic reload, inspector); a check at every launch that the
  folder belongs to the user; a warning at installation; signing folders with a file
  of hashes (all considered on 2026-12-08 and declined by the user).

### D-069 — GRUB updated by the update bundle · `confirmed` (the user's choice of the protection, 2026-12-08)
- **What:** the update bundle carries GRUB, its menu, its theme and its BIOS code, and
  writes to the PC only what differs from what is installed. Until now an update wrote
  only the slot and its boot files, so the GRUB of the first installation stayed
  forever. The state of the slots (`grubenv`) is never touched.
- **One set of files for disk and bundle:** `luana_bootloader.bbclass` (which replaces
  `luana_bios_boot`) builds `<image>.bootloader/`: `EFI/BOOT/bootx64.efi`,
  `EFI/BOOT/grub.cfg`, `EFI/BOOT/themes/luana/`, `bios/core.img`, `bios/boot.img` and
  the `luana-bios-boot` script; wic and `luana-bios-boot image` write the new disk from
  the same sources, the bundle carries the directory.
- **Protection against a power cut (the user's choice): new name, then swap.**
  - EFI partition: in the bundle's hook, after the slot's boot files, each file that
    differs is written as `<name>.new` and renamed over the old one, with a `sync`
    before and after; order: GRUB, theme, menu (the old GRUB is never left with the
    new menu); theme files the new theme no longer has are removed last. FAT has no
    atomic rename, but the window is one directory entry, and the EFI partition is
    checked at every boot (D-038).
  - BIOS: the 1 MiB `bios_grub` partition has **two areas**, its two halves (1024
    sectors each; `core.img` is 353). `luana-bios-boot device` writes the new
    `core.img` into the area sector 0 does not point to, then rewrites sector 0
    (`boot.img` with the new pointer) **in one 512-byte write**; a power cut before it
    leaves the old GRUB in use. Nothing is written when the area in use and sector 0
    are already the new ones. Disks that do not have 512-byte sectors are skipped
    (GRUB's BIOS code cannot boot them).
  - If the hook fails, RAUC stops and the new slot stays not bootable.
- **Tools on the PC:** the scripts use only BusyBox applets. OE's BusyBox is built
  without `CONFIG_DESKTOP` (plain `od`, so the pointer in sector 0 is read with `dd`,
  `od -d` and `awk`) and without `CONFIG_FEATURE_DD_IBS_OBS` (no `conv=` in `dd`): a
  config fragment of `meta-luana-desktop` (`dd-conv.cfg`, limited to our machine)
  turns the latter on, since `conv=notrunc` is needed to patch files and the disk in
  place. Found by the first QEMU test: the hook stopped at the unsupported `od`
  options and RAUC left the new slot not bootable, as designed.
- **A GRUB that boots both slots:** after a rollback, the GRUB installed by an update
  boots the old slot. `luana_slot_boot` writes the version of the layout of the slot
  boot files (`LUANA_SLOT_BOOT_FORMAT`, today 1) into each slot's `format` file;
  `grub.cfg` names the version it reads (`# Slot boot files format: 1`). The build
  fails if they differ, and the hook refuses, before writing anything, a menu that
  does not read both the new slot and the booted one (boot files without `format`
  are version 1). A layout the previous menu cannot read needs a new number and a
  migration plan.
- **Checks done (QEMU, 2026-12-08):**
  - GRUB update test: new disk with `core.img` in area A (sector 2048); an older
    GRUB simulated (menu and `theme.txt` changed, an obsolete theme file, one byte
    changed in area A); the update rewrote only the menu and `theme.txt`, removed the
    obsolete file, left `bootx64.efi` alone, wrote `core.img` at sector 3072 and
    pointed sector 0 to it; slot B booted from UEFI with the new GRUB; a second
    update of the same GRUB wrote nothing ("GRUB for BIOS unchanged"); the disk then
    booted from SeaBIOS through area B, system `running`. The files wic writes to a
    new disk are the same as the bundle's.
  - Full test: new disk, A/B update to B, B interrupted 3 times, rollback to A.
- **Why:** GRUB fixes (security included) and menu changes must reach installed PCs;
  GRUB has no A/B copy like the system, so a half-written GRUB would leave the PC
  without boot.
- **Discarded alternatives:** a second GRUB for UEFI with its own firmware boot entry
  (`efibootmgr`), the old one kept as a fallback (one more package, and firmwares
  handle boot entries unevenly); overwriting the files in place (a power cut at the
  wrong moment leaves no boot); rewriting GRUB at every update (more writes and more
  risk for nothing).

### D-070 — Swap: compressed RAM (zram) only, no disk swap · `confirmed` (delegated by the user, 2026-12-09)
- **What:** the image has swap on `/dev/zram0` and nowhere else.
  - Kernel (`memory.cfg`): `ZRAM` built in with the zstd backend as the default
    algorithm, and `PSI` (pressure stall information), which the memory manager and
    `systemd-oomd` of D-063 read. `SWAP` was already on.
  - `luana-memory` package: `luana-zram.service` runs `/usr/lib/luana/luana-zram` at
    every boot (before `swap.target`, only if `/sys/block/zram0` exists). The device holds
    up to half of the RAM, at most 4 GiB, with priority 100; `stop` frees it.
  - `60-luana-memory.conf` (sysctl): `vm.swappiness = 100`, `vm.page-cluster = 0`.
- **Why:**
  - The memory of frozen apps compresses well (D-063): swapping it to RAM gives back
    real memory without a disk.
  - No disk swap: swap on disk would write the memory of apps (passwords, documents,
    keys) outside the encrypted data partition or force swap onto it, wears flash
    drives and slows a PC with a hard disk. A swap file or partition is never created
    (AGENTS.md §5, least exposure).
  - zstd and not lz4: about 3 to 1 against 2 to 1 on app memory, at a CPU cost that
    every x86-64 PC can afford; Android and Fedora made the same choice.
  - Half of the RAM, at most 4 GiB: the size is the data before compression, the RAM
    taken is what it compresses to; the cap keeps the bookkeeping small on big PCs.
  - Own unit and script (about 30 lines) and not `zram-generator`: that is a Rust
    program with no recipe in our layers, a package more to keep up to date for what a
    few `sysfs` writes do.
- **Discarded alternatives:** `zswap` (a compressed cache in front of a disk swap: it
  needs the disk swap we do not want); `zram` as a module (it would have to be found and
  loaded first; built in it costs a few kilobytes); no swap at all (frozen apps would
  stay in RAM at full size, and discarding them under pressure would be the only
  remedy); hibernation (it needs disk swap, and the data partition is unlocked by the
  user, D-058).
- **To measure (Phase 4):** compression ratio and CPU cost with real apps, the best
  `swappiness`, and whether half of the RAM is the right size; the numbers go here.
- **Checks done:** the options exist in the Kconfig of Linux 6.18
  (`tools/check-kernel-fragments.py`); `tools/lint.sh` passes; full build (low-resources
  mode, 2026-12-09) with `do_luana_configcheck` passed; QEMU test from a new disk with
  2 GB of RAM: `/dev/zram0` of 987 MB (half of the RAM), zstd, priority 100, `/proc/pressure`
  present, `vm.swappiness = 100` and `vm.page-cluster = 0` applied, no failed units;
  `systemctl restart luana-zram` stops and starts it again cleanly.

### D-071 — NVIDIA firmware: only the GSP version the kernel loads · `confirmed` (the plan approved by the user, 2026-12-09)
- **What:** `linux-firmware_%.bbappend` removes the GSP firmware 535.113.01 of the
  NVIDIA cards (Turing, Ampere, Ada) from the image and keeps 570.144. The build fails
  if no 535.113.01 file is found, or if the 570.144 files of Ampere and Turing are
  missing, so a new `linux-firmware` release cannot undo the saving unnoticed.
- **Why:** nouveau of Linux 6.18 tries one list of versions per chip, 570.144 first, and
  goes to 535.113.01 only if the 570.144 files are not there. Every chip family with GSP
  (Turing, Ampere, Ada, Hopper, Blackwell) lists 570.144, so the older files are never
  read. They were 62 MB of the 153 MB of NVIDIA firmware in the `linux-firmware`
  release 20260410.
- **Measured (2026-12-09):** system slot (erofs, lz4hc) from 522 MB to 480 MB, 42 MB less;
  `/usr/lib/firmware/nvidia` is 70 MB in the image. QEMU boot to `running`, no failed
  units.
- **Not tested:** a real NVIDIA card (hardware session, Phase 10, check 10.7): QEMU has none. If a
  card fails to start with 570.144, the bbappend is the first place to look.
- **Discarded alternatives:** dropping the 570.144 files and keeping 535.113.01 (older,
  and the one the kernel does not prefer); dropping the firmware of Turing and
  Ampere (a GSP-less fallback exists only for older cards, those PCs would show no
  picture on nouveau); a package split by chip family (a recipe to keep up to date for
  a few MB more).

### D-072 — Vulnerability monitoring: sbom-cve-check on request, a process for the rest · `confirmed` (the tool and the process, 2026-12-09)
- **What (confirmed, the user's choice):** `tools/build.sh --cve-check` adds
  `kas/cve-check.yml`: the `sbom-cve-check` fragment of OpenEmbedded Core (Yocto 6.0), which
  compares the SBOM of the image with the NVD and CVE List databases and writes
  `<image>.cve.txt`, a JSON in the format of the old `cve-check` and the SBOM with the CVE
  annotations next to the image. **Off by default:** the first run downloads about 8 GB
  of git history (NVD 4.7 GB, CVE List 3.5 GB), kept in `build/cve-databases`, outside
  `build/tmp`, so the documented `rm -rf build/tmp` does not mean downloading them again.
  The databases follow the latest revision (AUTOREV): a report is as fresh as its run.
- **Why:** AGENTS.md and D-012 make update security our responsibility; the tool is the
  one the Yocto project itself maintains, it works on the SBOM that the build already
  produces, and it adds nothing to the image. On request and not in every build because
  of the size and time (the build host has 43 GB of free disk space at this point).
- **Process (confirmed):**
  1. Run the report before every release image and at least once a month; keep the
     `.cve.txt` of each release with the release notes.
  2. Every CVE found gets one of three answers, written down: **fixed** (the recipe is
     updated to a release that has the fix, or a patch is added), **not affected** (with
     the reason, for example the vulnerable code is not compiled), or **accepted** for a
     time, with the reason and the date to look at it again.
  3. Components Yocto's report cannot see are followed by hand, on their own sources:
     WPE WebKit and our fork (D-019: the WebKit security advisories, at every official
     release), Intel and AMD microcode advisories (D-043), the SOF and `linux-firmware`
     releases (D-039), GRUB (D-069) and the Linux LTS stable releases (D-015).
  4. A fix for a critical flaw (remote code execution or sandbox escape, R-14) is built
     and published as an update bundle (Phase 8) without waiting for the next release.
- **Discarded alternatives:** the old `cve-check` class (removed from Yocto, replaced by
  this tool); the report in every build (8 GB and minutes on every run, for a result that
  changes every day anyway); a hosted scanner (it would need the SBOM of an unreleased
  system sent to a third party); doing nothing until Phase 8 (the starting versions of
  the components would pile up flaws that nobody had looked at, D-012).
- **Checks done:** BitBake parses the fragment (`IMAGE_CLASSES` has `sbom-cve-check`,
  three reports exported, databases in `build/cve-databases`); `tools/lint.sh` passes.
  **Not run:** the first report, that is the 8 GB download, waits for the user to ask.

### D-073 — Initramfs size: zstd level 19, nothing removed · `confirmed` (the user's approval of the size budget, 2026-12-09)
- **What:** `luana-initramfs` is compressed with zstd level 19 (`ZSTD_COMPRESSION_LEVEL`,
  OpenEmbedded's default is 3): **19.1 MiB to 13.3 MiB**. The initramfs is 52 MB unpacked
  and is stored three times on the EFI partition: in the UKI of each slot and in the BIOS
  boot files (D-048).
- **Why:** the saving is free: the kernel decompresses with the same code at any level;
  on the build host 110 ms (level 3) against 142 ms (level 19), nothing beside the
  5.5 s of the initrd, which are the dm-verity and encrypted data work (D-044, D-047,
  D-058). The only costs are the build time of this one file and a decompression window
  of 8 MiB.
- **Measured (QEMU, 2026-12-09, 2 GiB):** `running`, no failed units; kernel 0.76 s, initrd
  5.6 s, userspace 1.7 s.
- **Discarded alternatives:** removing from the initramfs what the boot never runs (the PAM
  modules of systemd, the NSS libraries, `systemd-resolved`, `systemd-logind`): 1.3 MiB
  more after compression, with the risk of breaking a unit that needs one of them in
  silence; xz (a few percent smaller, but about ten times slower to unpack on the old PCs
  of baseline x86-64, D-027); slimming systemd's dependencies by rebuilding it without
  PAM or D-Bus (a patch to carry at every update, for the same 1.3 MiB).
- **Also unchanged:** console fonts and keymaps (2.4 MB unpacked) stay: the password of the
  data partition is typed in the initramfs, with the user's keyboard layout.

### D-074 — Windows from the BIOS boot menu · `confirmed` (the user's request to test dual boot from BIOS, 2026-12-09)
- **What:** from BIOS, `grub.cfg` adds a "Windows" entry when it finds `/bootmgr` on a
  partition. A BIOS Windows is on an MBR disk, so on another disk than Luana's (GPT).
  `core.img` gets five more modules: `part_msdos`, `ntfs` (to read `/bootmgr`), `regexp`
  (to take disk and partition out of the path), `chain` and `drivemap`. The entry maps
  the disk of Windows as `hd0` (Windows expects to boot from the first disk) and starts
  the boot sector of the partition (`chainloader +1`), which loads the Windows boot
  manager. The UEFI search (D-060) is unchanged.
- **Why:** D-060 left BIOS dual boot open; with a Windows on a second disk the user would
  otherwise need the firmware's boot menu. The same `grub.cfg` works from both.
- **Size:** `core.img` from 353 to 424 sectors, in an area of 1024 (D-069): room is not an
  issue. Only the first partition with `/bootmgr` gets an entry.
- **Checks done (QEMU, BIOS, 2026-12-09):** Windows 10 installed in legacy mode (MBR) on a
  second disk: the menu showed "Luana" and "Windows"; the entry started Windows to its
  sign-in screen, with the disk attached on NVMe. Luana started from the same menu to
  the login prompt. After repeated resets without letting a slot finish booting, the
  menu showed "Luana (copy A)" and "(copy B)" without a countdown: the three boot
  attempts of D-058, as designed.
- **Not tested:** Windows XP (it has no `/bootmgr`; not supported); a Windows 7 or older
  disk (no NVMe driver in the guest, a QEMU limit); a real PC (Phase 10, checks 10.2 and 10.3).
- **Discarded alternatives:** `os-prober` (D-060: a package run as root, stale entries);
  chainloading every disk's MBR with no check (it would add an entry for disks that hold
  no system); an entry for NTLDR (Windows XP, not a supported system).

### D-075 — Reference mobile devices: Pixel 6a, then Oppo A74 · `confirmed` (the user's choice, 2026-12-09, closes DA-03)
- **What:** the first phone is the **Google Pixel 6a** (Tensor G1, arm64); the second is
  the **Oppo A74**, the 4G version. No other phone is planned for now (Samsung removed by
  the user on 2026-12-09; models are added to this entry one by one, R-23). The real tests
  on the phones are in Phase 10, the last phase (the user's choice), after the work of
  Phase 7 is done and tested as far as possible without the devices.
- **To check before the porting (Phase 7), per device:** unlockable bootloader, a
  custom recovery or fastboot flashing, the vendor kernel and firmware that Halium and
  libhybris need (D-014), the state of the verified boot with a custom key (Pixel:
  `avb_custom_key`, D-056). The Oppo A74 is sold in 4G and 5G versions with different
  processors: the 4G version is the one chosen; its model number is to be read from the
  phone before the assessment.
- **Why:** the Pixel is the easiest to unlock and the best documented (D-014); an older
  Oppo tests the case of a vendor that restricts bootloader unlocking.
- **Discarded alternatives:** a Pixel of another generation (the user owns the 6a); a
  Samsung model now (removed from the plan by the user, to be added later if wanted).

### D-076 — Ecosystem scope: local network and Bluetooth, ready for external networks · `confirmed` (the user's choice, 2026-12-09, closes DA-12 (a))
- **What:** the first version of the ecosystem (D-033) works on the **local network and
  Bluetooth only**, with no relay service. The design is prepared for external networks:
  - the pairing, the keys, the encryption and the protocol (D-033) do not depend on how
    the bytes travel: the transport is a replaceable part with a small interface
    (connect, send, receive, a device's addresses, how it announces itself);
  - the list of paired devices keeps, for each one, several ways to reach it, so a
    remote one can be added later without changing the pairing or the permissions;
  - the permissions of apps (`devices.*`, Phase 3) say nothing about the transport.
- **Why:** a relay service means a server that someone runs and pays for, and a new
  point of attack; it can come later without redoing the rest, if the transport is
  separate from the start.
- **Still open (DA-12):** how devices announce themselves (mDNS or an own message, D-033),
  whether devices that do not run Luana can join (the KDE Connect protocol), and the order
  of the features.
- **Discarded alternatives:** a relay service from the first version (cost, one more
  server to secure); a transport welded to the local network (to redo the protocol
  when external networks come).

### D-077 — Specification of the permission model, version 0 · `confirmed` (the user's approval, 2026-12-09), the first step of Phase 3
- **What:** `docs/permissions.md` turns D-005 and D-065 into a specification:
  - **catalog** of 18 permissions (files read and write by place, network by host, run
    programs, camera, microphone, location, clipboard read and write, notifications,
    background, USB, Bluetooth, handoff, share, web views, native code, system
    operations), each with
    label, scope, level (normal, sensitive, critical) and the APIs it covers;
  - **declared, granted, in force:** the manifest is an upper bound, the user grants,
    the broker enforces; four states per permission (`unasked`, `granted`, `denied`,
    `blocked`) with the two-refusal rule of D-065, the first deselection counting as the
    first refusal;
  - **enforcement:** the caller is identified by the kernel and mapped to its app through
    the cgroup; files and devices are opened by the broker, which hands over the descriptor
    (no check-then-use gap); a revocation closes what was opened with the permission;
  - **system operations (no root, D-080):** the permission only allows asking for a named
    operation of the catalog; the operation's own policy decides;
  - what the dialogs and Settings must show, system apps, the store, the audit log and the
    `PermissionDenied` error fields.
- **Why:** the model has to be written down before the broker, the app host and the
  dialogs are built on it; the three phases that follow all depend on it.
- **Decided with the user (section 13 of the document):** no required permissions; the
  grant "only this time" for camera, microphone and location is **not in version 0 but
  wanted later** (a fifth state, `once`, without counting as a refusal); two clipboard
  permissions; delete included in write; permissions per app, not per user; audit log of
  5 files of 10 MB.
- **Discarded alternatives:** none beyond those of D-065.

### D-078 — `.pak` format specification, version 0 · `proposed` (2026-12-09), Phase 3
- **Reader:** `crates/pak` (Rust, `unsafe` forbidden, `pread` access, flate2 with the pure-Rust
  backend, crc32fast) implements sections 3–4 and 9; its tests build hostile archives and
  flip bytes at random positions. The signature check (`Pak::digest`, `Pak::verify`,
  ed25519-dalek `verify_strict`, sha2) is in too.
- **Installer:** `crates/install` implements `luana-install` as a library (section 6): private
  copy, state of the package, the table of `docs/security-levels.md`, consent record by
  digest, binding of the id to the key (`none` for unsigned), no rollback, a store of
  `apps/<id>/{app.pak,record.json}`, `bindings/`, `consents/`. Built on the proposed
  defaults (any valid signature is `signed`; project keys give `system`; altered at the low
  level runs silently); the manifest check covers only `id`, `name`, `version` until Phase 4.
- **What:** `docs/pak-format.md` turns D-052 into a specification:
  - a **ZIP archive** (stored and deflate only, no ZIP64, no data descriptors, no comment)
    read in place, with a **signature block before the central directory** like Android's
    APK Signature Scheme v2: SHA-256 over 1 MiB chunks of the whole file but the block,
    top-level digest signed with **Ed25519**, one signer in version 0;
  - **one reading of the archive:** the EOCD, the central directory, the signing block and
    the local entries must close with no gap and no overlap, and each local header must
    agree with the central directory; names normalized, no links, no duplicates (case
    included); sizes never trusted, limits on entries, sizes and compression ratio;
  - **trust:** project keys in the system image make a **system app** (D-065); any other
    valid signature is a third-party app; the app id is **bound to the key** of its first
    install (D-068); what happens to an unsigned or altered package depends on the
    security level of the system (D-079);
  - **installation** copies the file into a private one before checking it, verifies, runs
    the manifest checks, writes the `.node` files, then renames into place; at launch the
    size and time are compared with the store and a full check is repeated when they
    differ;
  - the reader is a Rust library without `unsafe` code; the writer makes reproducible
    archives; a corpus of hostile archives and a fuzzer test the reader.
- **Why:** the package is the first thing an attacker controls; an archive that can be read
  in two ways, or a signature that does not cover everything, is how Android's own
  "Janus" and "Master Key" flaws worked.
- **Open points for the user** (section 12 of the document): unsigned `.pak` refused, the
  algorithms, no key rotation in version 0, the limits, when to verify at launch, the
  retirement of a project key.
- **Discarded alternatives:** one signature per entry (JAR style; the Janus flaws); asar
  (D-052); a tar-based format (no central index, so no direct access to an entry); extracting
  the archive at installation (a second copy, and the app files become writable by the
  extractor's mistakes).

### D-079 — Three security levels for apps · `requirement` (R-46), `confirmed` (the user's requirement, 2026-12-09)
- **What:** one system setting, the **security level**, decides what the system does with
  an app whose signature is missing or cannot be verified. It applies the same way to
  `.pak` packages and to folder apps (D-052, D-068): a folder has no signature, so it is
  an unsigned app. Specification in `docs/security-levels.md`.
  | State of the app | High | Medium | Low |
  |---|---|---|---|
  | signed by a project key (system app) | runs | runs | runs |
  | valid signature of another key | runs | runs | runs |
  | no signature (`.pak` without block, folder) | refused | the user is told and must consent | runs |
  | signature that does not verify (altered file) | refused | the user is warned strongly and must consent | runs |
  | id already bound to another key | refused | refused | refused |
- **Consent (medium):** a system dialog before anything of the app runs (before the
  permission dialog of D-065); remembered for the app and revocable in Settings; a changed
  unsigned `.pak` asks again, a folder app does not (it changes all the time in
  development).
- **What never depends on the level:** the permission dialog and the permission rules
  (D-065, D-077); the binding of the id to the key (D-068); the privileges of system apps,
  which come only from a project signature.
- **Who changes it:** only Settings (a system app), through a system operation (D-080)
  confirmed with the user's password; raising it lists the installed apps it would block.
- **Why:** the user's requirement: the same system serves a careful user (high), the
  usual desktop (medium) and a developer or a tinkerer (low), and the folder apps of
  development (D-068) need no developer mode of their own: the level is the switch.
- **Default:** `medium` (proposed, to confirm).
- **Discarded alternatives:** a developer mode only for folders (the level covers it, for
  every kind of app); a per-app trust setting only (the user could not say "I want only
  signed apps"); refusing unsigned `.pak` always (D-078 as first written).

### D-080 — No root for users and applications: operations, not privileges · `requirement` (R-47), `confirmed` (the user's requirement, 2026-12-09)
- **What:** no one has root at user or application level. There is no root login, no
  `su`, no `sudo`, no `pkexec`, no setuid program and no root shell in the system a
  user or an app can reach. What needs privileges is done by the **broker** as a
  **named operation** from a **fixed catalog** (written in code, not in a configuration
  an app or a user can edit); each operation either is allowed for the caller or is not.
  - **Operation:** a name, its arguments with their checks, who may ask for it (system
    apps only, or any app with the permission) and its policy: `deny`, `allow` (the
    permission is enough) or `confirm` (a system dialog describing what will be done,
    for the sensitive ones with the user's password). An operation that is not in the
    catalog does not exist.
  - **API:** `system.operations` (D-029), permission `operations:<name>` in the catalog
    of `docs/permissions.md`; the Settings app and the other system apps use the same
    operations, with no way around them.
  - **Audit:** every operation, allowed or refused, goes to the audit log.
  - The catalog is specified in `docs/operations.md` (Phase 3).
- **Development images:** the root login of the development configuration
  (`kas/dev.yml`, AGENTS.md §5.6) is the only exception: it exists so developers can work
  on the system and never goes into a release image (Phase 8 checks it). To decide with
  the user whether it stays once the operations exist.
- **Why:** an app or a user with root cancels every other protection (R-14); a fixed set of
  operations can be reviewed, tested and logged one by one.
- **Not yet in the image:** BusyBox provides `su` and setuid links today; they are removed
  from the release image (Phase 8). The polkit agent of D-006 answers the authorizations of
  system services and is not a way to become root (to review in Phase 5).
- **Discarded alternatives:** root granted to an app with a confirmation (D-005 as first
  written: an app that gets root can do anything); a `sudo` for the user (one more way to
  become root for malware running as the user).

### D-081 — Catalog of system operations, version 0 · `proposed` (2026-12-09), Phase 3
- **What:** `docs/operations.md` specifies D-080: a fixed catalog compiled into the broker
  (about 25 operations in five groups plus a `deny` list), who may ask (`system` apps or any
  app with `operations:<name>`), the policies `allow`, `confirm`, `confirm+pw` and `deny`,
  typed arguments with checks (no paths, no command lines, no shell), the errors
  (`PermissionDenied`, `OperationError` with its reasons), rate limits and the audit entry.
- **Code:** `crates/operations` holds the catalog (`CATALOG`), `check_call` (the checks in the
  order of section 1, with `deny` refused first), the rate limiter, the password gate and the
  audit entry; a test reads the tables of the document and compares them with the code.
- **Permissions code:** `crates/permissions` holds the ids and scopes of `docs/permissions.md`
  (`Permission::parse`, `covers`), the states and transitions, the decision of a request and
  the store file (atomic write; a damaged file is an error and the broker then refuses).
- **Why:** a closed list can be reviewed, tested row by row and logged; nothing an app or a
  user can write adds a privilege.
- **Discarded alternatives:** a configuration file of operations (editable, so not fixed);
  generic "run this command" operations (root by another name); a remembered confirmation
  (one answer would cover calls the user never saw).
- **Open points:** section 9 of the document (password when none is set, power operations
  from apps, `set-network-enabled`, later additions).

### D-082 — Broker implementation, version 0 · `confirmed` (the user approved the step, 2026-12-09), Phase 3
- **What:** `crates/broker` (library and `luana-broker`), single-threaded, one JSON request per
  line on a Unix socket open to every local process (the kernel says who calls, the mode
  grants nothing).
  - **Identity:** `SO_PEERCRED` pid, then `/proc/<pid>/cgroup`; the whole path must be
    `/luana.slice/luana-app-<id>.scope` (an app) or `/luana.slice/luana-host.service` (the app
    host); anything else, sub-groups included, is a stranger and is refused.
  - **Gestures:** only the host may name an app and report a user gesture, because the
    gesture is checked by WebKit in the host (D-049); an app that sends the same fields is
    ignored.
  - **Built in:** `set-security-level`, `set-app-permission`, `remove-app`; the other
    operations go to an executor that is supplied (helpers come later).
  - **Fail closed:** a damaged permission store makes every call `Unavailable`; a damaged
    security level file means `high`; with no dialogs yet every confirmation is refused.
  - **Audit:** operations (names of arguments only), changes of sensitive and critical
    permissions and every change of the level; 5 files of 10 MiB; `fsync` per line.
- **Why:** the same checks the documents describe, in code that can be tested without a
  display, a root helper or a socket.
- **Discarded alternatives:** trusting a name sent in the message; accepting `userAction` from
  an app; `unsafe` code for `SO_PEERCRED` (rustix gives it safely); an async runtime (one
  decision at a time is the point while a dialog is open).

### D-083 — Components are tested in the Luana image · `confirmed` (the user, 2026-12-09), all phases
- **What:** a component is finished when it has been proven in the Luana image running in QEMU
  (and later on hardware, Phase 10), not only on the build host. The host keeps the fast
  tests of pure logic and `tools/lint.sh`. Every component therefore comes with its Yocto
  recipe, its systemd unit and its test inside the image. The Rust toolchain of the build
  host is pinned to the version of the Yocto recipe (1.94.1, `rust-toolchain.toml`), so the
  same compiler builds and tests it in both places.
- **Why:** an OS must run on itself; cgroups, sockets, file permissions and namespaces behave
  as they do only on the target system.
- **Discarded alternatives:** testing on the development PC only and trusting that the image
  will behave the same (what was done for the Phase 3 crates until now).
- **Implementation (2026-12-10):** `luana-broker` recipe (`cargo` and `ptest-cargo`, crate list
  generated); `ptest-runner luana-broker` runs every crate's tests in the image. Development
  images also carry package `luana-broker-devtools`: `luana-devctl` (`crates/devtools`: makes
  `.pak` files signed with a public development seed, installs them, sends one request to the
  socket) and `luana-e2e-broker`, which proves the identification by `SO_PEERCRED` and cgroup
  in the real system. The app scope is a transient unit that the app host creates, so there is
  no `luana-app@.service` template (a template instance would be a `.service`, not the
  `luana-app-<id>.scope` the broker requires). The broker socket is mode 0666 on purpose: the
  caller is identified by the kernel, not by file permissions.

---

## 3. Visual style

*To be defined in Phase 5.* Record here: palette, typography, spacing, radii, shadows,
animation durations and curves, icons, light/dark and adaptive behavior (desktop ↔
mobile).

**References (R-32, D-032):** a hybrid of Windows 11, macOS Big Sur and Xiaomi MIUI.
First reading of the traits to combine, to be confirmed in Phase 5:
- from **Windows 11**: translucent and blurred materials (Mica/Acrylic style), rounded
  corners, floating menus and panels, snappable window layouts;
- from **macOS Big Sur**: strong translucency ("vibrancy") of bars and sidebars, very
  rounded corners, soft icons and controls, fluid animations;
- from **MIUI**: on mobile, control center with large tiles, rounded cards, large and
  bold typography, gestures.

**Starting point (from the boot theme, D-023; provisional):**
- Background `#0B0D12`, glow `#2A2F6B`. Logo and brand: **monochrome white** `#FFFFFF`;
  on light backgrounds, night blue `#1B2559` (D-062).
- Main text `#F2F4F8`, secondary `#9AA3B2`, dimmed `#7D8597`, minimal `#596173`.
- Font: Inter. Radius of selectable elements: 10 px.

---

## 4. Code structure (proposed)

```
luana/
├── AGENTS.md  MEMORY.md  ROADMAP.md
├── README.md     # project presentation (requested by the user on 2026-11-11)
├── layers/       # Yocto layers (D-012)
│   ├── meta-luana/           # common user space: recipes, images, GRUB theme
│   ├── meta-luana-desktop/   # amd64 hardware layer: mainline kernel, Mesa, firmware
│   ├── meta-luana-mobile/    # common arm64 hardware layer: Halium/libhybris
│   └── meta-device-<name>/  # one layer per phone: kernel, firmware, recovery
│                            # package (pixel-…, samsung-…, oppo-…)
├── kas/          # Yocto build configuration (D-024): versions, layers, machine
├── Cargo.toml    # Rust workspace; `rust-toolchain.toml` pins the compiler
├── crates/       # shared Rust libraries (`pak`: reader of `.pak` packages)
├── tools/        # development tools (e.g. checking kernel fragments)
├── build/        # build output (not versioned)
├── sources/      # external repositories fetched by kas (not versioned)
├── branding/     # logo and its concept, GRUB theme, generation script, previews
├── host/         # app host: WPE views and platform, `system` bridge, `include`,
│                 # `app://` resolver
├── systemui/     # component library (JavaScript classes), `system.ui`
├── compat/       # Electron wrapper: main script, `electron`, Node.js, Node-API,
│                 # native module replacements, `luana-port` (D-064)
├── pack/         # `luana-pack`: manifest and include checks, signed `.pak` (D-066)
├── broker/       # permission daemon, native APIs, memory manager (D-063)
├── portal/       # xdg-desktop-portal backend and polkit agent (native dialogs)
├── shell/        # system shell: panels, launcher, notifications, dialogs
├── apps/         # system applications (settings, files, terminal,
│                 # desktop installer, first-boot setup…)
├── sdk/          # `luana-pack`, `luana-port`, `system` and `systemui` definitions
│                 # for editors
└── docs/         # specifications (package.json format, APIs, permission model)
```

---

## 5. Syntax conventions

**Code style (AGENTS.md §7, D-046):** standard conventions of each language, checked
by `tools/lint.sh` before every commit. Already fixed (AGENTS.md §6,
D-037): **everything in English** — identifiers, comments, script options and messages,
documentation and commits; Italian only in translation files. Conventional Commits.

**Testing in QEMU (convention approved by the user, 2026-11-12):** every change is
tested in QEMU before its commit, with the QEMU window visible to the user. How much
depends on what the change touches:

| The change touches… | Test |
|---|---|
| GRUB, partitions, RAUC, initramfs, kernel command line, mounts at boot | boot from a new disk + A/B update to slot B + boot of B interrupted 3 times (its attempts, D-058) with automatic rollback to A |
| only packages or files inside the system (firmware, programs, configuration) | boot from a new disk and checks of the system (`running`, no failed units, the change in place) |

Why the full test for the boot chain: slot B comes from a different file (the update
bundle, not the full disk image), uses other GRUB entries and the state in `grubenv`,
and the automatic rollback is the safety net of every installed PC. Errors found only
this way: `/efi` not mounted in slot B, the bundle missing its `ext4` image,
`true`/`false` against RAUC's `1`/`0` in `grubenv` (D-026). Checks that need real
hardware go to Phase 10 of the roadmap (D-040).

**Asynchronous code (the user's preference, 2026-12-08, D-053):** the project's
JavaScript waits with error-first callbacks, `(error, result) => { … }`, not with
promises and `await`.

**Work branches (the user's preference, 2026-11-11):** work happens on **one branch at
a time**, the one open for review (today `docs/app-model`). New steps and updates to
`MEMORY.md` and `ROADMAP.md` go there as subsequent commits; no parallel branches
are opened. A new branch is opened only after the merge into `main`. Before starting,
`git fetch` and start again from the updated remote branch: work happens from several
devices.
