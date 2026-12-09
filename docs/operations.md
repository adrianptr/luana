# System operations

Specification of the fixed catalog of operations the broker performs in place of root. It
implements R-13, R-47 and D-080, and completes section 8 of `docs/permissions.md`.

**Status:** version 0, proposed (D-081); the points to decide are in section 9.

## 1. Rules

1. **Nobody has root**, neither the user nor an app. There is no root login, no `su`, no
   `sudo`, no setuid program. Privileged work is done only by the broker, as an operation
   of this catalog (development images aside, D-080).
2. **The catalog is code.** It is compiled into the broker. No file, setting or message can
   add, change or enable an operation; an update of the system is the only way to change the
   catalog. An operation that is not listed here does not exist.
3. **An operation does one thing**, with typed arguments. It never takes a command line, a
   script, a shell expression or an arbitrary path. The broker performs it with its own code
   or by running a fixed program from the system image with a fixed argument list built from
   the checked arguments, without a shell.
4. **Every call is checked in this order:** the operation exists; the caller may ask for it
   (section 2); the caller holds `operations:<name>`; the arguments are valid (section 4);
   the policy and the limits allow it (section 3). The first check that fails refuses the
   call; a `deny` operation is refused right after the first check, since nobody can hold a
   permission for it.
5. **Every call is logged**, allowed or refused (section 7).

## 2. Who may ask

| Class | Who | Notes |
|---|---|---|
| `system` | apps signed with a project key (`docs/pak-format.md`, 5.4): Settings, shell, installer | get `operations:<name>` without a dialog (D-065) |
| `app` | any other app | must declare `operations:<name>` and the user must grant it |

An operation marked `system` in the catalog is refused for an `app` caller even if it holds
the permission: the permission cannot be granted for it at all. The caller is the process
that owns the connection (`SO_PEERCRED` and its cgroup, `docs/permissions.md` section 6),
never a name sent in the message.

## 3. Policies

| Policy | What happens |
|---|---|
| `deny` | refused for every caller; listed so that it is clear it exists and is not allowed |
| `allow` | done if the caller may ask and holds the permission |
| `confirm` | a system dialog says what will be done and to what; the user confirms; for operations marked *password* the user also types their password |

Rules of `confirm`:

- the dialog is drawn by the system (R-10), never by the app; it names the app, the
  operation and the arguments in words the user understands;
- an answer covers **one call**: it is never remembered and never covers a later call;
- a call needs a user action in the app shortly before (as in `docs/permissions.md`, reason
  `no-user-action`), so a background app cannot raise the dialog;
- one dialog at a time, and at most three confirmations per minute and per app; the rest
  are refused with `rate-limited`;
- *password*: the password is checked by the broker, three wrong tries lock the operation
  for one minute, and the password is never given to the app.

## 4. Arguments

Every argument has a type and a check; a call with an unknown, missing or repeated argument,
or one that fails its check, is refused with `bad-arguments` before anything is done.

| Type | Check |
|---|---|
| `enum` | one of the listed values |
| `int` | within the stated range |
| `text` | valid UTF-8, no control characters, within the stated length |
| `id` | an app id (`docs/pak-format.md`, `valid_id`) of an installed app |
| `file` | a file the user picked in a system dialog, passed as a descriptor (D-006); never a path |
| `ssid`, `locale`, `zone` | checked against the lists of the system (Wi-Fi scan, locales, tz database) |

## 5. Catalog

`Who`: `S` system only, `A` any app that holds the permission. `Policy`: `allow`, `confirm`,
`confirm+pw` (confirm with the password) or `deny`.

### 5.1 Security and apps

| Operation | Arguments | Who | Policy | Effect |
|---|---|---|---|---|
| `set-security-level` | `level`: enum high, medium, low | S | confirm+pw | changes the security level (`docs/security-levels.md`, section 5); the dialog lists the apps a higher level would block |
| `install-package` | `package`: file | S | allow | installs or updates a `.pak` with the installer (`docs/pak-format.md`, section 6); the security level may add its own consent dialog |
| `remove-app` | `app`: id; `keep-data`: bool | S | confirm | removes the app, its binding of id to key and, unless kept, its data |
| `allow-unverified-app` | `app`: id; `allowed`: bool | S | confirm | gives or takes away the consent of the medium level |
| `set-app-permission` | `app`: id; `permission`; `scope`; `state` | S | allow | changes a permission in the store; the dialogs and Settings use it, apps use `system.permissions` instead |

### 5.2 System updates and data

| Operation | Arguments | Who | Policy | Effect |
|---|---|---|---|---|
| `apply-system-update` | `bundle`: file | S | confirm+pw | installs a signed update in the inactive slot (RAUC, D-017) and arranges the boot |
| `rollback-system` | none | S | confirm+pw | boots the other slot at the next start |
| `erase-data` | none | S | confirm+pw | erases the data partition and reboots (factory reset) |
| `export-logs` | `destination`: file | S | confirm | writes the system log, without secrets, to a file the user picked |

### 5.3 Power, time and language

| Operation | Arguments | Who | Policy | Effect |
|---|---|---|---|---|
| `suspend` | none | A | allow | suspends the device |
| `reboot` | none | A | confirm | restarts the device |
| `power-off` | none | A | confirm | turns the device off |
| `set-timezone` | `zone` | S | allow | changes the time zone |
| `set-clock` | `time`: int, seconds since 1970 | S | confirm | sets the clock when there is no network time |
| `set-locale` | `locale`, `keyboard`: text | S | allow | language and keyboard layout |
| `set-hostname` | `name`: text, 1 to 63 of letters, digits, `-` | S | allow | the name of the device on the local network |

### 5.4 Network and storage

| Operation | Arguments | Who | Policy | Effect |
|---|---|---|---|---|
| `connect-wifi` | `ssid`; `secret`: text | S | allow | joins a Wi-Fi network; the secret goes to the network service and is not logged |
| `forget-network` | `ssid` | S | allow | removes a saved network |
| `set-network-enabled` | `kind`: enum wifi, bluetooth, mobile, ethernet; `on`: bool | A | confirm | turns a radio or a link on or off |
| `mount-removable` | `device`: enum from the list of removable devices | A | confirm | mounts a USB or card volume, read-write, with `nosuid,nodev,noexec` (D-005) |
| `unmount-removable` | `device` | A | allow | unmounts it |
| `format-removable` | `device`; `label`: text | S | confirm+pw | creates a new file system on a removable device |
| `set-brightness` | `percent`: int 0 to 100 | A | allow | screen brightness |

### 5.5 Never allowed

Listed so that an app or a developer knows they are refused, whatever is declared or
granted. They stay in the catalog as `deny`: a call is logged as an attack attempt.

| Operation | What it would be |
|---|---|
| `become-root` | any way of running as root |
| `run-as-root` | running a program with elevated privileges |
| `load-kernel-module` | loading or unloading a kernel module |
| `write-sysctl` | changing kernel settings |
| `write-boot-config` | changing the boot loader, the kernel command line or the keys |
| `disable-signature-check` | turning off the check of signatures or of dm-verity |
| `change-project-keys` | adding or removing a key of the system image (only an update does) |
| `mount-arbitrary` | mounting something that is not a removable volume |
| `bind-privileged-port` | listening on a port below 1024 |
| `change-security-policy` | changing the sandbox, the seccomp filters or the catalog |

## 6. How an app calls

```js
try {
  await system.operations.request('set-brightness', { percent: 40 });
} catch (error) {
  if (error.name === 'OperationError') { /* error.reason */ }
}
```

`system.operations` exists only if the app declared at least one `operations:<name>`
permission (D-029). `request` returns an object with the result of the operation (most
return nothing) or throws:

| Error | When |
|---|---|
| `PermissionDenied` (`docs/permissions.md`, section 12) | the permission `operations:<name>` is not declared, not asked, denied, blocked or revoked |
| `OperationError` with `reason` | `not-in-catalog`, `system-only`, `denied-by-policy`, `bad-arguments`, `user-refused`, `no-user-action`, `rate-limited`, `failed` |

`failed` means the operation was allowed and tried but did not succeed; the error carries a
short message that never contains secrets. A refusal by the user is not remembered and does
not count towards the two-refusal rule of permissions.

## 7. Audit

Every call writes one entry to the audit log (`docs/permissions.md`, section 11): the time,
the app id and its class, the operation, the names of the arguments (never their values for
`secret`, files or passwords), the policy, and the outcome (`done`, one of the refusal
reasons, or `failed`). Refused calls of `deny` operations, of unknown names and of `system`
operations from an `app` are marked as attack attempts.

## 8. Implementation notes

- The broker is the only process with the capabilities these operations need; each operation
  runs in a short-lived helper with only the capabilities it needs, dropped before it reads
  any argument that came from an app, and with no shell.
- The catalog is one table in the broker's code, with a test for every row: who, policy,
  arguments checks, and one test per refusal reason.
- The dialogs of `confirm` are drawn by the portal (`portal/`, Phase 5).
- A release image has no way to become root (Phase 8 checks it); a development image keeps
  its root login for developers (D-080).

## 9. Points to decide

The proposal is in brackets:

1. **The password** of `confirm+pw`: on a device where the user has set no password, the
   operation asks them to create one first. (Yes; the setup of Phase 8 asks for it.)
2. **`reboot` and `power-off` from apps** need `confirm`, so a background app cannot turn
   the device off. (Yes; the shell, a system app, uses them without the dialog for its own
   power menu, which is already a user action.)
3. **`set-network-enabled` for apps:** useful for a connection-manager app, risky for
   others. (Allowed with `confirm`, one call at a time.)
4. **More operations** (printers, VPN, user accounts, hardware profiles) are added to this
   catalog with the area that needs them, never before an API uses them.
