# Permission model

Specification of how Luana decides what an app may do. It implements D-005 (broker and
sandbox), D-029 (the `system` object) and D-065 (permissions granted at first launch),
and it is the contract between the broker (Phase 3), the runtime (Phase 4), the dialogs
(Phase 5) and the Settings page (Phase 6).

**Status:** version 0, approved by the user on 2026-12-09 (D-077), with the answers to the
points of section 13; changed the same day for R-47 (no root, section 8) and R-46 (security
levels, `docs/security-levels.md`). The grant "only this time" is not in version 0, but it
is planned (section 13, point 2).

## 1. Principles

1. **Deny by default.** An app can do nothing outside its own folder, its private storage
   and its own windows, unless a permission allows it (AGENTS.md §5.1).
2. **Three layers, each one narrower than the previous:**
   - *declared*: what the app lists in its `package.json` (an upper bound, never more);
   - *granted*: what the user left ticked at the first launch, or gave later in Settings;
   - *in force*: what the broker allows at this moment (granted, and not revoked).
3. **The broker decides, not the page.** Every call that touches the outside world is a
   message to the broker, which checks it against the app's permissions. The page, the
   `system` object and the app's own code are never trusted to check anything.
4. **The user decides, piece by piece, and can change idea** (R-45): every permission is
   ticked on its own, and can be revoked and given back at any time.
5. **A revocation is immediate**, also for an app that is running.
6. **Written for people.** A permission is an area with its scope ("Files: read
   Documents"), not an API function.

## 2. Vocabulary

| Term | Meaning |
|---|---|
| Permission | One entry of the catalog (section 3), with a scope, e.g. `files.read:documents` |
| Area | The first part of the id, e.g. `files.read`, `network`, `camera` |
| Scope | What comes after `:`, narrowing the area, e.g. `documents`, `api.example.com` |
| App id | The identity of an app, from its `package.json`, bound to its signing key (D-068) |
| Caller | The process that sends a request to the broker, identified by the kernel |
| System app | An app signed with the project's key (shell, Settings, file manager…) |

## 3. Catalog

Ids are lowercase, in `kebab-case`, with dots between the parts of an area. The list is
the first proposal: an area is added here, with its label and the APIs it covers, before
any API uses it.

| Id | Label shown to the user | Scope | Level | Covers |
|---|---|---|---|---|
| `files.read` | Files: read *place* | a place (3.1) | sensitive | reading files and folders in the place |
| `files.write` | Files: write *place* | a place (3.1) | sensitive | creating, changing, deleting files in the place |
| `network` | Network: *host* | a host (3.2) | normal | connections to the host |
| `process` | Run programs | none | critical | starting subprocesses (`system.process`, `child_process`) |
| `camera` | Camera | none | sensitive | camera streams and photos |
| `microphone` | Microphone | none | sensitive | audio capture |
| `location` | Location | none | sensitive | position of the device |
| `clipboard.read` | Clipboard: read | none | sensitive | reading what the user copied |
| `clipboard.write` | Clipboard: write | none | normal | putting data in the clipboard |
| `notifications` | Notifications | none | normal | showing notifications |
| `background` | Run in the background | none | normal | not being frozen when hidden (D-063) |
| `devices.usb` | USB devices | none | sensitive | opening USB devices |
| `devices.bluetooth` | Bluetooth | none | sensitive | scanning and connecting Bluetooth devices |
| `devices.handoff` | Continue on your other devices | none | sensitive | app continuity between devices (D-033) |
| `devices.share` | Send to your other devices | none | sensitive | files and links to the user's devices (D-033) |
| `webview` | Show web pages | none | normal | web views with no `system` object (D-049) |
| `native-code` | Native code | none | critical | loading `.node` modules (D-064) |
| `operations` | System operation: *name* | an operation of the catalog (section 8) | critical | asking the broker to perform that operation (D-080) |

Levels only change how the dialogs and Settings show the permission (a warning for
`critical`, section 9); they never change how the broker checks it.

What needs **no permission**, because it is private to the app or answered by the system
itself: `system.runtime`, `system.windows` (the app's own windows), `system.ui`,
`system.storage` (the app's private data), `system.dialogs`, `system.permissions`, and the
files the user picks in a system file dialog (D-006: the dialog is the consent, and the app
receives only what was picked).

### 3.1 Places

The scope of `files.read` and `files.write` is a place, named by purpose and not by path,
so it means the same on desktop and on phones:

`documents`, `downloads`, `pictures`, `music`, `videos`, `desktop`, `external` (removable
disks and cards), `home` (everything in the user's folder, shown as "your files", level
`critical`).

The broker maps each place to real folders; apps never see the mapping. `files.write` does
not include `files.read` (an app can be allowed to save without reading what is there).

### 3.2 Hosts

The scope of `network` is a host name, optionally with a port: `api.example.com`,
`api.example.com:8443`, `*.example.com` (the domain and any name under it), or the special
values `local` (devices on the local network, needed by the ecosystem and by printers) and
`*` (any host, level `critical`, shown as "Network: any site").

A scope without a port covers the default port of the scheme only; a scope with a port
covers that port only. `*.example.com` needs at least two labels after the `*.`.

Rules: names are lowercase and checked after IDNA conversion; IP literals are allowed only
inside `local` or `*`; the scheme is not part of the scope (`https` and `wss` to the same
host are one permission); a redirect to another host needs that host's permission.

## 4. Declaring permissions

In `package.json` (the format is specified in `docs/manifest.md`, Phase 4):

```json
{
  "permissions": [
    "files.read:documents",
    "files.write:documents",
    "network:api.example.com",
    "notifications"
  ]
}
```

- `luana-pack` (D-066) rejects an id that is not in the catalog, a scope that is not valid
  for its area and a duplicate; the app host does the same at run time and refuses to run an
  app whose manifest fails the check.
- A namespace of the `system` object exists in the page only if the app declared a
  permission that needs it (D-029); otherwise it is `undefined`.
- Wrapped Electron apps (D-064): `luana-port` writes the list from the Node.js and Electron
  APIs the code uses, and the user sees the same entries.

## 5. States and transitions

For each pair (app, permission) the broker keeps a state and a refusal counter:

| State | Meaning | API calls |
|---|---|---|
| `unasked` | declared, the dialog has not been shown yet | fail with `PermissionDenied` |
| `granted` | the user gave it | allowed |
| `denied` | the user deselected or refused it | fail with `PermissionDenied` |
| `blocked` | refused twice: the app cannot ask again | fail with `PermissionDenied` |

| From | Event | To |
|---|---|---|
| `unasked` | first launch, ticked and confirmed | `granted` |
| `unasked` | first launch, deselected | `denied` (counts as one refusal) |
| `denied` | the app asks again, with a user action, and the user accepts | `granted` |
| `denied` | the app asks again, and the user refuses | `blocked` (second refusal) |
| `blocked` | the user gives it in Settings | `granted`, counter at zero |
| `granted` | the user revokes it in Settings | `denied`, counter at zero |
| `denied`, `blocked` | the user gives it in Settings | `granted`, counter at zero |

The two-refusal rule (D-065) counts the deselection at the first launch as the first
refusal, so an app asking again gets one more chance. A revocation from Settings is the
user's decision, not a refusal: it does not count.

### 5.1 First launch

Before the first page of the app loads, the host asks the broker for the dialog (a system
dialog, R-10) listing every declared permission, each one ticked and deselectable on its
own. Nothing of the app runs until the user confirms. The app then starts with the
permissions left ticked. A system app (section 10) skips the dialog.

### 5.2 Asking again

`system.permissions.request(permission)` shows the system dialog for one permission that is
`denied` and not `blocked`, **only if the call comes from a user action** (a click or a
key, checked by the host with WebKit's user-gesture flag); otherwise it fails at once with
`PermissionDenied`, reason `no-user-action`. The call returns whether the permission is now
granted. `system.permissions.query(permission)` returns the state, so an app can explain
what it needs before asking.

### 5.3 Updates

When an update of the app declares a permission that was not declared before, the new one
starts as `unasked` and the dialog is shown at the next launch with the new permissions
only, before any page loads. A permission that is no longer declared is removed, with its
state. An update never changes the state of a permission it still declares.

## 6. Enforcement in the broker

1. **Identification.** The broker listens on a Unix socket; the kernel reports the
   caller's process (`SO_PEERCRED`), the broker maps it to the app id through the app's
   cgroup (D-063), so a process cannot claim to be another app.
   The wire format is one JSON object per line: `{"id", "method", "params"}` answered by
   `{"id", "result"}` or `{"id", "error": {"name", …}}` (`PermissionDenied`,
   `OperationError`, `BadRequest`, `Unauthorized`, `UnknownApp`, `Unavailable`). Only the
   app host may name an app in `params` and report a user gesture; an app that does is
   ignored, and a process whose control group is not exactly `/luana.slice/luana-app-<id>.scope`
   or `/luana.slice/luana-host.service` is a stranger.
2. **Decision.** For each request the broker finds the permission the API needs (section 7)
   and the scope of the request, and allows it only if the state is `granted` and the scope
   is inside the granted one. No match means refusal.
3. **Scope checks.**
   - files: the path is made absolute and symbolic links are resolved by the broker
     itself; it must be inside a granted place. The broker opens the file and passes the
     **file descriptor** to the app, so what was checked is what is used (no gap between
     check and use);
   - network: the connection is made by the broker's network service, or by the app's
     network process with a filter bound to the granted hosts; the host is checked at
     every connection, redirects included;
   - devices: the broker opens the device node and passes the descriptor.
4. **The sandbox is the second wall** (D-005): each app runs with `bubblewrap` and a
   `seccomp` filter, with no access to the file system, the network and the devices except
   through the broker. A mistake in the broker's rules should still not give the app direct
   access to what it was never given.
5. **Revocation.** When a permission stops being `granted`, the broker closes what was
   opened with it (descriptors, streams, camera and microphone captures, connections),
   answers later calls with `PermissionDenied` and tells the app with an event on
   `system.permissions`. No answer is cached by the app host.
6. **Default.** If the broker cannot decide (the store is unreadable, the app is unknown),
   it refuses.

## 7. Mapping of the APIs

Every `system` function, and the Node.js and Electron function mapped to it by the wrapper
(D-064), names the permission it needs in its page of `docs/api/` (Phase 4). The first
mapping:

| API | Permission |
|---|---|
| `system.fs` read functions; `fs.readFile`, `fs.readdir`, `fs.createReadStream`… | `files.read:<place>` |
| `system.fs` write functions; `fs.writeFile`, `fs.mkdir`, `fs.rm`… | `files.write:<place>` |
| `fetch`, `XMLHttpRequest`, `WebSocket` of the app's pages; `http`, `https`, `net` | `network:<host>` |
| `system.process`; `child_process` | `process` |
| `system.devices` camera, `getUserMedia({video})` | `camera` |
| `system.devices` audio input, `getUserMedia({audio})` | `microphone` |
| `navigator.geolocation` | `location` |
| `navigator.clipboard.readText`; Electron `clipboard.read*` | `clipboard.read` |
| `navigator.clipboard.writeText`; Electron `clipboard.write*` | `clipboard.write` |
| `Notification`; Electron `Notification` | `notifications` |
| `system.runtime` background declaration | `background` |
| `system.devices` USB; Bluetooth | `devices.usb`, `devices.bluetooth` |
| `system.services` continuity (`handoff`, `share`) | `devices.handoff`, `devices.share` |
| creating a web view | `webview` |
| loading a `.node` module of a third party | `native-code` |
| `system.operations` | `operations:<name>` |
| `system.shell` | none: exists only for system apps (section 10) |
| `system.storage`, `system.windows`, `system.dialogs`, `system.ui` | none |

The permission requests WebKit raises itself (`permission-request` of the web view,
D-055) are answered by the host with the table above, never by WebKit's own dialog.

## 8. System operations (no root)

Nobody has root, neither the user nor an app (R-47, D-080): there is no root login, no `su`,
no `sudo`, no setuid program. What needs privileges is done by the broker as a **named
operation** from a **fixed catalog**, written in the broker's code and not in any file an app
or a user can change. An operation that is not in the catalog does not exist, so an app can
neither ask for it nor be given it.

Each operation has: a name; its arguments, with the checks on them; who may ask for it
(system apps only, or any app that holds the permission); and a policy:

| Policy | What happens |
|---|---|
| `deny` | refused for every caller (kept in the catalog to say it exists and is not allowed) |
| `allow` | done if the caller holds `operations:<name>` |
| `confirm` | a system dialog describes what will be done and to what; for the sensitive ones the user types the password; the answer is never remembered and never covers a later call |

An app calls `system.operations.request(name, arguments)`; the permission `operations:<name>`
is declared and granted like every other, and it only allows asking: the policy of the
operation decides the rest. The Settings app and the other system apps change the system
with the same operations, never by another way. The catalog is specified in
`docs/operations.md` (Phase 3).

## 9. What the user sees

The dialogs belong to Phase 5 and the Settings page to Phase 6; this section fixes what
they must show.

- **First-launch dialog:** the app's name and icon; the list of permissions with the labels
  of section 3, each one with its own tick; permissions of level `critical` in a separate
  group with a warning sentence; a short explanation of what a deselected permission means
  ("the app can ask again when you use it"); two buttons, confirm and cancel (cancel does
  not start the app).
- **Settings, page of an app:** every declared permission with its state (`granted`,
  `denied`, `blocked` shown as "off"), a switch to give or revoke it, and the date of the
  last change. A `blocked` permission is shown with the sentence that the app cannot ask
  again.
- **Overview by permission:** for each area, the apps that hold it (for example every app
  that can use the camera), so the user can revoke it from all in one place.

## 10. System apps

A `.pak` signed with the project's key (D-052, D-065) gets its declared permissions without
the dialog, and the broker sets them `granted` at installation. Rules that still hold:

- they are listed in Settings like every app, and can be seen, not revoked, when the system
  needs them (the list of these is fixed by the project, not by the app);
- the declared list is still an upper bound: a system app cannot use what it did not declare;
- `system.shell` exists only for them, and the right comes from the **signature alone**: a
  folder or an unsigned `.pak` is always a third-party app (D-068), whatever the security
  level (`docs/security-levels.md`);
- their system operations go through the broker's catalog and the audit log like any other.

## 11. Storage and audit

**Store.** The broker keeps the states and the refusal counters in a file of its own on the
data partition, owned by the broker's user, readable by no app, one record per app id with
the key that signed it, a format version and the date of every change. It survives updates
of the system and of the app; it is deleted with the app. An app reinstalled with the same
id and the same key starts from its old record only if the user kept the app's data when
removing it.

**Audit log.** Append-only, owned by the broker, rotated by size. It records: every system
operation and its outcome, allowed or refused; every grant, revocation and refusal of a
permission of level `sensitive` or `critical`; every app installed, updated or removed with
the key that signed it, and every change of the security level (`docs/security-levels.md`);
every refused call that looks like an attack (an app asking for a namespace it did not
declare). It does not record every allowed call: the volume would make the log useless.
Entries carry the time, the app id, the permission and the outcome, never the content of
what was read or sent.

## 12. Errors

A refused call throws `PermissionDenied` (D-029, D-053) with these fields:

| Field | Value |
|---|---|
| `permission` | the id, e.g. `files.read` |
| `scope` | what was asked, e.g. `documents` or `api.example.com` |
| `reason` | `not-declared`, `unasked`, `denied`, `blocked`, `revoked`, `out-of-scope`, `no-user-action` |
| `canAsk` | `true` if `system.permissions.request` can still be tried |

A namespace the app did not declare is `undefined` and never produces the error (D-029).

## 13. Not covered, and open points

**What permissions do not protect against.** An app with `native-code` runs machine code,
which can attack the kernel or the sandbox; for that app the sandbox is the only wall. Bugs
in WebKit or in the kernel are fought with updates (D-012, D-072), not with permissions.
Two apps that both hold `network` can pass data to each other through a server; the model
limits what an app reaches, not what a permitted pair does together.

**Points decided by the user (2026-12-09)** and what version 0 does:

1. **Required permissions:** none. Every permission can be deselected and the app must cope
   (D-065).
2. **"Only this time"** for the sensitive permissions (camera, microphone, location): **not
   in version 0, but wanted afterwards** (the user's choice). It will be a fifth state,
   `once`: the permission is granted for one use or one session and goes back to
   `denied` without counting as a refusal. Version 0 keeps the design open for it: the
   state is a field of the store (section 11) and the dialogs have room for a third button.
3. **Clipboard:** two permissions, read and write.
4. **Delete:** `files.write` includes deleting; there is no `files.delete`.
5. **Several users:** permissions per app only, as the setup creates one user. Revisit if
   Luana gets several users on one device.
6. **Audit log:** up to 10 MB per file, 5 files, then the oldest goes.
