# Architecture

How this repository is meant to be built. Where the code differs today is listed under
"Known deviations". Change this file in the PR that changes the structure.

## What it does

Klappe Companion is the phone app (Android, later Plasma Mobile) beside Klappe, the film
pre-production suite, for work on location and on set. It is a shell that holds modules; the
first is the VFX data sheet: per shooting day the takes by their slate and the splats, each with
the fields the project's template asks, and an export for the VFX pipeline. Sucher, Begehung and Drehtag follow as modules.
Everything it records flows back into the Klappe project: each device writes its own file into
the project's `unterwegs/` folder over WebDAV and reads everyone else's (Klappe's `FORMAT.md`,
decisions E-19 to E-23 in Klappe's `planung/KONZEPT.md`); Klappe sets the template there too.

## Building blocks

| Path | Its one task |
|---|---|
| `app/main.cpp` | Starts the QML shell. No logic. |
| `app/qml/Main.qml` | The shell: the list of modules (the one place outside a module's folders that names it), navigation between them, and the start-up wiring (hands the folders and the device language from the platform to the bridge, and for the sync at start the password and the certificates). |
| `app/qml/shell/` | What every module's pages share: `ShellPage` (the base of every pushed page: Kante head with back button, colours, `push`), the page cache (`PageCache`), the reread of a page when the data or the language changes (`Reread`), dialogs, buttons, cards, bars, the share actions and the about page. And the shell's own pages: the list of projects (films), account, Klappe folder, trash, safety copy and import, the app's settings (language, theme). Names no module; a module's page base inherits `ShellPage`. |
| `app/qml/<module>/` | The pages of one module (`vfx/` first). Display and input only. |
| `app/qml/Kante` | Copy of the Kante design system (`scripts/sync-kante.sh`); never edited here. |
| `app/platform/` | What only the operating system can do: the app's data and outbox folders, the share dialog, "save to folder", picking a file to import, the trusted certificates as bytes (the system's; on Android the system entries of `AndroidCAStore`), keeping secrets (the WebDAV password) in the system's keystore (QtKeychain: Android Keystore, Secret Service or KWallet, Windows, macOS; on Android QtKeychain keeps them encrypted in `files/keystore.ini`, its key in the Android Keystore, and the system's backup leaves the file out); later the camera. One C++ class, offered to QML as `Companion.Platform`; what differs on Android sits in `#ifdef Q_OS_ANDROID` blocks of the same file and calls Android through JNI (`QJniObject`). Works on files and paths, knows no module. |
| `app/android/` | The Android package: manifest, Gradle file and resources (the FileProvider's `share_paths.xml`). No Java code. |
| `crates/bridge/` | The objects QML talks to (`Companion.Bridge`): `Shell` for what the shell owns (project, account, link, sync, trash, safety copy and import, language, and the revision every page rereads on) and one object per module (`Vfx`), a folder each (`src/shell/`, `src/vfx/`). Thin: turns a call from QML into one call of `services/` and its answer into properties and lists. No rules, no files. Pages read texts and numbers with `Texts.t(key)` and `Texts.number(n)` (`qml/Texts.qml`), which follow the language the session decided. |
| `crates/services/` | The session, the one door for every page: opens the app's data and a Klappe project, hands out data ready to show, takes each edit, saves it at once, exports, imports, syncs with the linked Klappe project (fetches it and the other devices' files, uploads its own). Decides the language (the person's choice, else the device's, else German) and holds all texts (`src/i18n/`, German and English), the one catalogue. At its top level what the shell owns: the project (a film: name, link, deleted, joined), account, link, the flow of the sync, trash, safety copy and import; a folder per module (`src/vfx/`) with the module's data and its share of these (its device file, its deleted entries, its part of a backup). |
| Klappe's `klappe-datenblatt` | The VFX data sheet, kept in the Klappe repository (`crates/datenblatt/`, Git dependency) so Klappe reads the same data with the same rules: without window, files or system: its data, the project's field template, its rules (next take and new setup carrying values over, what changed, completeness, the list of open points, warnings), the export formats as bytes (`take.yaml`, `splat.yaml`, `datenblatt.json`, `takes.csv`, the ZIP, later the PDF), backup and merge, joining entries of the same name (`joined/`: stored apart, read as one, edits written back), and reading older schema versions. |
| `crates/store/` | The only block that reads or writes the app's own files: named YAML documents in the data folder, written atomically, the app's own safety copies (backup files in `<data>/auto/`, flat, never shared), finished files in the outbox folder, the copy of each linked Klappe project as last fetched (`<data>/klappe/<id>/`, a new fetch replaces it only once it reads), the links of projects to Klappe projects (`<data>/klappe.yaml`) and the WebDAV address, user and certificate check (`<data>/konto.yaml`); links, copies and account stay on the device, never in a backup or export. Never a secret. Knows no module. |
| `crates/remote/` | The only block that talks to a server: WebDAV (list a folder, fetch a file, put a file, make a folder) with the account it is given, over HTTPS with the trusted certificates the platform hands over as bytes (the system's only; certificates a person or a device manager installed are not trusted, as on Android since version 7; a debug build can turn the check off for a test server, a release build cannot). Returns bytes; knows no module and touches no file. |
| Klappe's `klappe-model`, `klappe-store` | Klappe's project data and the only door to a Klappe project folder, used as they are (Git dependency on the Klappe repository), never copied. The Companion only reads a Klappe project (shots, scenes), from the copy in `<data>/klappe/`; it never writes Klappe's own files (E-20). |
| `app/tests/` | QML tests (Qt Quick Test, `scripts/qml-tests.sh`) of the shell and the pages, run offscreen against a test double of `Companion.Bridge` and `Companion.Platform` (QML singletons with neutral values, `app/tests/Companion/`). No logic of the app; only `Texts.qml` there is a link to the bridge's own file, so the tests check that texts follow the language. |
| `scripts/` | Build and sync scripts, and the QA sessions: the app in its own X server and sandbox, driven by `qactl.py` (`qa-session.sh`; skill `qa-personas`). |

## Layers

```
 app/qml          shell and module pages (Kirigami + Kante)
    │                                │
    ▼                                ▼
 crates/bridge    QML objects        app/platform   folders, certificates, keystore,
    │             per module            │           share, save to folder, pick a file
    ▼                                   ▼
 crates/services  session, texts,    app/android    manifest, resources
    │             sync
    ▼
 klappe-datenblatt  crates/store    crates/remote   klappe-store
 (one per module)   (app's files)   (WebDAV)           │
                                                       ▼
                                                    klappe-model
```

- A block calls only the block directly below it. Nothing calls upwards.
- QML has two neighbours below, side by side: the bridge for everything about the data, the
  platform for everything about the device. They never call each other; a page connects
  them by handing a path, the password or the certificates from one to the other (platform →
  page → bridge → `services/` → `remote/`).
- Export: the module crate builds the bytes, `services/` has `store/` write them into the
  outbox, the bridge returns the path, the page gives it to the platform to share or save. Import runs
  the other way: the platform copies the chosen file into the outbox, the page gives its
  path to the bridge.
- QML never reads or writes a file, never calls Android, and holds no rule: what is open,
  complete, pre-filled or warned about is decided in the module crate and shown as given.
- The bridge calls `services/` only: never a module crate, `store/` or the platform.
- The shell owns project, account, Klappe link, sync, trash, safety copy and import. Only its
  part in `services/` calls each module's part there, for the module's share; a module's part
  never calls another module's. The bridge's `Shell` calls only the shell's part in
  `services/`, and the shell's pages show what it gives. Every module works in the project the
  shell opened.
- `services/` calls the layer below it, side by side: the module crates, `store/`, `remote/`
  and Klappe's crates. Those never call each other; `services/` carries data between them.
- Sync with Klappe (one call of the session, at start and by hand): `services/` has `remote/`
  fetch the Klappe project's files and every other device's file in `unterwegs/<module>/`,
  has `store/` keep the project copy, merges the other files into its own data with the module
  crate, saves, and has `remote/` put its own file. Only the network calls run beside the pages;
  merging and saving run on the session's state one after the other with every edit, so no input
  is lost. Recording on set never waits for it: without
  a network the app works on and syncs later; an unreadable or newer Klappe project is named,
  the last copy stays in use.
- Only `remote/` talks to a network, and only to the account the person entered.
- The device id (in every mark and the name of the device file) is made once per installation
  and kept in the data folder, in a file the system's backup and device transfer leave out
  (Android: `dataExtractionRules` in `app/android/`), so a new or handed-on phone makes its own. Marks in a backup carry the ids of the devices that made them,
  but a restore never takes over another device's id as its own, so a restored backup on another
  phone writes its own file.
- Secrets live only in the system's keystore, on every system: the platform keeps them, the
  page hands the password from the platform to the bridge at start, and the session holds it in
  memory only. No file of the app, no backup, export or log holds a secret.
- Only `store/` touches the app's files, and only inside the two folders it was given at
  start. One exception: `klappe-store` reads (never writes) the copy of a Klappe project that
  `store/` keeps in `<data>/klappe/<id>/`; it is the only block that understands that folder.
  Module crates touch no file.
- On the server `remote/` writes only this device's own file, `unterwegs/<module>/<device>.yaml`
  of the linked Klappe project, and the folders above it; Klappe's own files it only reads.
- Safety copy: when the session opens (once a day) and before an import replaces the data,
  `services/` has `store/` write a backup into `<data>/auto/`; the newest 7 are kept. A project
  document that cannot be read is skipped, kept as it is, and named on the home page; an import that brings that project first moves the file aside into `auto/`.
- Every accepted input is saved by the session at once; there is no save step in any layer
  above it.
- Module crates stand side by side and do not depend on each other or on `klappe-model` and
  `klappe-store`.
  What a module reads from a Klappe project (the shots and scenes a setup can belong to) is in
  `services/<module>/klappe.rs`; the module's own data reaches Klappe only as its device file
  in `unterwegs/`.
- The app's own data is YAML. JSON and CSV exist only as export and backup formats that
  other programs read.
- JNI, intents and the Storage Access Framework exist only in `app/platform/` and
  `app/android/`. Rust has no JNI and no hand-written unsafe code.
- Texts shown to the user come from the catalogue in `services/src/i18n`, German and English,
  never from code or QML. The fields of the standard template, their choices and the field
  kinds are named once, by key, in the module crate; pages, PDF and the list of gaps look the
  key up. Their German and English names are a data file of `klappe-datenblatt`, so Klappe
  shows the same names; the catalogue of `services/` reads it from there. A field the project
  adds carries the name the user gave it.
- Colours, fonts and components come from Kante; a missing one is added in Kante.

## Where new things go

A change that needs more places than listed is a finding for the audit.

| Change | Touch |
|---|---|
| New field asked on set | No code: the project adds it to its field template in the app. |
| New field in the standard template | `klappe-datenblatt` (a PR in Klappe, then its revision here: the standard template, its tests and its names). |
| New kind of field (how it is entered, stored and exported) | `klappe-datenblatt` (a PR in Klappe, then its revision here: the kind, its value, validation, export, tests, whether it takes suggestions (`Kind::takes_suggestions()`) and its name); `crates/services/src/vfx/` (its view, and its answers in `kinds.rs`: group on the take page, whole row, unit, values); the cell for it in the kind-to-cell list of `app/qml/vfx/FieldList.qml`. |
| New rule (warning, carrying over, what counts as open) | `klappe-datenblatt` (a PR in Klappe, then its revision here) and its tests only. A page changes only if it shows something new. |
| New export format or changed export file | `klappe-datenblatt` (a PR in Klappe, then its revision here) (the writer, returns bytes; its place in the ZIP); `crates/services/src/vfx/` and a call in `crates/bridge/src/vfx/` only if the page offers it separately. |
| Change to the stored data (new document, renamed field) | `klappe-datenblatt` (a PR in Klappe, then its revision here) (data, schema number, reading the older schema once a release exists); `crates/store/` only if the way documents are kept changes. |
| New page or dialog of a module | `app/qml/<module>/`; its texts in `i18n/`; a call in `crates/services/src/<module>/` and `crates/bridge/src/<module>/` if it needs new data. |
| New text in a surface | The same key in `crates/services/src/i18n/de.yaml` and `en.yaml`; QML looks it up with `Texts.t(key)`. |
| Change to what is read from a Klappe project (shots, scenes) | `crates/services/src/<module>/klappe.rs`; Klappe's crates only by a PR in the Klappe repository. |
| Change to the sync (when it runs, what it fetches) | `crates/services/src/sync.rs` (the flow); a module's `sync.rs` only if what it reads or writes changes; `crates/remote/` only for a new kind of request. |
| New thing the device must do (permission, sensor, system dialog) | `app/platform/` (the method, its Android part in an `#ifdef Q_OS_ANDROID` block through JNI); `app/android/` (manifest, resources; a Java helper only if JNI alone cannot do it); the call in the page. |
| New module | A crate in Klappe's `crates/` (its data and rules, so Klappe reads them too) and its folder in Klappe's `unterwegs/` (`FORMAT.md`); a folder each in `crates/services/src/`, `crates/bridge/src/` and `app/qml/`, with its share of sync, trash and safety copy that the shell's part calls; its texts in `i18n/`; one entry in the module list of `Main.qml`, with the pages it keeps ready in `preload` (`[]` when it keeps none); a page base that inherits `app/qml/shell/ShellPage.qml` (it sets `folder`, e.g. `"vfx/"`, so `push("TemplatePage", …)` finds the page); what several modules use goes in `app/qml/shell/`, not in the module's folder; a row in this file. |
| New component or colour | Kante first (its own repository), then `scripts/sync-kante.sh`; never in `app/qml/Kante`. |
| Fix or rule that only shows in the running pages (speed of a push, scopes) | A test in `app/tests/`; a call the double lacks goes into `app/tests/Companion/`. |
| New fact about the app itself (version, licences) | `crates/bridge/src/app_info.rs` and the shell. |

## Known deviations

- `app/qml/vfx/StartPage.qml` does not inherit `ShellPage`: its tabs do not fit the scrolling frame, and its head (back button, day, menu, more) differs from the shell's head, so it keeps its own.
- Deleted entries are kept on the device for good; LF-63's purge after 14 days is not built (a
  review found it could lose data of living takes and joined projects).
- A replacing import keeps this device's deleted projects, but inside a project that is in the
  backup the deletion marks come from the backup.
- A project keeps the standard template it was made with: fields, units, suggestions or filters
  added to the standard later (distometer, filter) reach only new projects; no migration before
  the first release.
- The names of the standard fields, choices and kinds are still in `services/src/i18n`.
- The password goes to the bridge for each account check, folder listing and sync (also the
  one at start), not once at start for the session to hold; the session keeps it for no longer than
  that call.
- The sync is one flow of the session (`sync_start`, `SyncRun::fetch`, `sync_take`,
  `SyncPut::run`, with its failure keys and log lines), but not one call: the network steps must
  run beside the pages, so the bridge puts `fetch` and `run` on a thread, calls `sync_take` on
  the Qt thread, lets one sync run at a time and rereads the pages when the take says so. The
  account check and the folder listing need `connect` and then `check_key` or `folders_key`.
  The account page saves account and link in two commands before it starts the sync.
- The shell does not own its part yet (owner, 06.12.2026: account, Klappe link, sync, trash and
  safety copy belong to the shell, for every module). Still in VFX: the pages of settings,
  account, folder, trash, safety copy, import and the project list (`app/qml/vfx/`); projects,
  trash, safety copy, import and the flow of the sync (`crates/services/src/vfx/`); the bridge has one object,
  `Vfx`, for everything. `Main.qml` still knows VFX: the undo toast, `vfx/data.js`,
  `vfx/HomePage` as the initial page and the sync at start; `showModule` does not switch
  modules yet. Moved in steps: services, then the bridge (`Shell`), then the pages.
- The project's head (id, name, deleted, joined) is inside `klappe-datenblatt`'s data sheet:
  the VFX data stand for the project the shell owns.
