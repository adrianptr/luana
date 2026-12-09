# Security levels

Specification of the system setting that decides what Luana does with an app whose signature
is missing or cannot be verified. It implements R-46 and D-079, and it applies in the same
way to `.pak` packages (`docs/pak-format.md`) and to folder apps (D-068).

**Status:** version 0, requirement of the user (R-46) with the details below proposed; the
points to decide are in section 8.

## 1. The setting

One setting per device, with three values:

| Level | In one sentence |
|---|---|
| **High** | A signature is mandatory: an app that is not signed is not installed and does not run. |
| **Medium** | An app without an identified signature runs only if the user is told and consents. |
| **Low** | An app runs without a signature and without asking the user. |

The level is kept by the broker, in its store on the data partition. No app can read it or
change it. It is changed only from Settings (a system app) with the system operation
`set-security-level` (D-080), which is confirmed with the user's password. Default: `medium`
(proposed).

The level is about **who published the app**. It never changes what an app may do: the
permission dialog, the permission rules (`docs/permissions.md`) and the binding of the app id
to a key stay the same at every level.

## 2. State of an app

When a package is installed or updated, and every time an app starts, the system puts it in
one of these states:

| State | When |
|---|---|
| `system` | valid signature of a project key (`docs/pak-format.md`, 5.4) |
| `signed` | valid signature of another key; the key id is the identity of the publisher |
| `unsigned` | a `.pak` with no signing block, or a folder app |
| `altered` | a signing block that is present but does not verify: the file was changed after it was signed, or the block is damaged |
| `conflict` | the app id is bound to another key, or to no key, than the one that signed this package |

A folder app has no signature to check: it is `unsigned`, always. A folder is therefore
refused at the high level; a developer who works on folders uses the medium or the low
level.

## 3. What the system does

| State | High | Medium | Low |
|---|---|---|---|
| `system` | runs | runs | runs |
| `signed` | runs | runs | runs |
| `unsigned` | refused | consent of the user | runs |
| `altered` | refused | consent, with a strong warning | runs |
| `conflict` | refused | refused | refused |

`conflict` is refused at every level because it is not about trust but about identity: a
package must not take the place of an installed app, nor reach its data and permissions
(D-068). An app whose id is bound to a key does not change to another key, or to none, while
it is installed. To replace it the user removes it first.

A `system` app is the only one that gets the permissions of the system apps and
`system.shell` (D-065, D-067); an unsigned or altered app never does, at any level.

## 4. Consent at the medium level

The system shows a **system dialog** (R-10) before anything of the app runs, and before the
permission dialog of `docs/permissions.md`:

- the name and icon of the app and where it comes from (the file or the folder);
- for `unsigned`: "This app has no signature, so who made it cannot be confirmed. Run it
  only if you trust where it came from";
- for `altered`: "This app has a signature that does not match its contents: the file was
  changed after it was signed. This is a sign that it may have been tampered with", shown
  with a stronger warning;
- two buttons, "Don't run" (the default) and "Run anyway".

Rules:

1. **Only a user action gives consent.** The dialog cannot be opened or answered by an app,
   and the app has not run when it is shown.
2. **It is remembered for the app**, together with what it was given for: the app id and,
   for a `.pak`, the digest of the file; for a folder, the id and the path.
3. **A new digest asks again.** An unsigned `.pak` that changes (an update) is new code from
   the same unknown source, so the dialog is shown again. A folder app does not ask again
   when its files change, since a developer changes them all the time.
4. **It is revocable.** Settings shows, on the page of the app, "Allow this unverified app"
   with a switch; turning it off makes the app refuse to start, and at the next launch the
   dialog is shown again.
5. A refusal is not remembered: the dialog is shown again at the next launch of the app.

## 5. When the level changes

- **Lowering** it takes effect at once for what starts after: apps that were refused can be
  installed or started.
- **Raising** it lists in the confirmation dialog the installed apps that it would block (the
  `unsigned` and `altered` ones, folders included) and, once confirmed, stops the ones that are
  running and refuses them at their next launch. The apps stay installed, with their data,
  and run again if the level goes down.
- Consents given at the medium level are kept while the level is low and are used again if
  it goes back to medium.

## 6. Where it is checked

| Moment | Who | What |
|---|---|---|
| installation and update of a `.pak` | the broker (`luana-install`) | state of the package, then the table of section 3 |
| every start of an app | the app host (D-049), asking the broker | state of the installed app (for a `.pak` the stored result, repeated when the file changed, `docs/pak-format.md` section 6), consent record, current level |
| start of a folder app | the app host | the folder is `unsigned`: the table of section 3 and the consent record of its path |

Both checks are made by the broker, which also keeps the level and the consent records; the
host does not decide, it asks and obeys.

## 7. Audit

The audit log (`docs/permissions.md`, section 11) records: every change of the level, every
consent given or taken away, and every app refused for its state, with the app id, the state
and the level in force.

## 8. Points to decide

The proposal is in brackets:

1. **The default level.** (Medium on desktop and on phones. A different default for phones
   can be set later, in Phase 8, with the setup.)
2. **High level: any valid signature, or only a trusted key?** Today any valid signature makes
   an app `signed`, so at the high level a developer can sign an app with a key of their own.
   A stricter high level could accept only the project's keys and the keys the user chose to
   trust. (Any valid signature for version 0; a list of trusted keys comes with the
   application catalog, Phase 8.)
3. **Altered app at the low level:** run silently, as the requirement says, or show a
   notice. (Run silently, as required.)
4. **The setup** (Phase 8) asks for the level during installation. (Yes, with the default
   already chosen.)
5. **A folder's consent bound to the path:** if the folder is moved, the dialog is shown
   again. (Yes.)
