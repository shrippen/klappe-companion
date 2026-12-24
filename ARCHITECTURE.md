# Architecture

How this repository is meant to be built. Where the code differs today is listed under
"Known deviations". Change this file in the PR that changes the structure.

## What it does

Klappe Companion is the phone app (Android, later Plasma Mobile) beside Klappe, the film
pre-production suite, for work on location and on set. It is a shell that holds modules; the
first is the VFX data sheet (per shooting day the takes by their slate and the splats, each with
the fields the project's template asks, and an export for the VFX pipeline); the second is Licht
(is a greenscreen lit evenly, measured with the phone's camera); Sucher, Begehung
and Drehtag follow. One project is open for every module at once, or none ("Kein Projekt"); the
choice holds after a restart, and the start page and the side menu name it. Everything it
records flows back into the Klappe project: each device writes its own file into the project's `unterwegs/` folder over WebDAV and reads everyone else's
(Klappe's `FORMAT.md`, decisions E-19 to E-23 in its `planung/KONZEPT.md`); Klappe sets the
template there too.

## Building blocks

| Path | Its one task |
|---|---|
| `app/main.cpp` | Starts the QML shell. No logic. |
| `app/qml/Main.qml` | The shell: the module list (the one place outside a module's folders that names it: its id, title, bridge object, the pages that open a project and a day, its settings section (and whether it needs a project) and day join, the actions of the start page's thumb bar, shown while the module is the one used last (text, and the `wish` its day page fulfils, or the page it opens), its keeper (a non-visual component made once, that keeps what the device's camera and microphone bring, so nothing is lost when a page is gone; its `error` shows in the failure bar), and the pages to keep ready; a module that needs no project names a `homePage` in place of the pages of a project and a day: its tile on the start page opens it, for Licht and the Sucher the camera; the list of what was kept lies behind a button there, what can be set behind the gear), what the modules report (`changed`, `failed`, `error`, `removed`) joined to the shell's, navigation, `openProject` and `openDay` (the one way to open a project or a day from any page: measured, session switched, the module's page opened, a refusal leaves nothing), and the start-up wiring (folders and device language from the platform to the bridge; password and certificates for the sync at start). |
| `app/qml/shell/` | What every module's pages share: `ShellPage` (base of every pushed page: Kante head, back button, colours, `push`), `PageCache` (the kept pages: made once after the start from each module's `preload`, `hurry` finishes one on an early tap, a popped one is parked back in the pool), `LivePage` (base of the pages with a live camera, Licht's and the Sucher's: short messages, exposure by hand, change of the look, no leaving while a picture is made), `PageLayer` (shows a kept page that says `inLayer`, the camera, over the page stack: Kirigami's column would lock the full page below and recolour each of its items), `CameraFrame` (what lies around a live picture, upright and on its side: the wheel of views or lenses, the round shutter, the gear, the button to what was kept, open gate or filled, the page's mode; it has the platform tick for the hand), `Timing` (NF-08: `timing <what> <ms>` log lines from a tap to the second frame, `scripts/measure-android.sh`), `Reread` (reread on a change of data or language), `SaveWhileTyping` (the timer that saves a field 0.5 s after the last key, for every page with a field), `HoldButton` (a delete that must be held, then asks; a tap only says how), dialogs, buttons, cards, bars, `StillCard` (the picture the shutter of Licht and the Sucher keeps: the pictures and a line under them that says what was seen, where and when; it draws itself under the page and is kept as drawn), `PageToast` (a short message with or without a button: its place above the main buttons and other messages, how long it stays, gone with its page), `exposure.js` (the exposure by hand on the wheel of both cameras), share actions, the kept pictures of every module (`PictureGrid` and `PictureTile` for the overview, `PictureStrip` swiped one to the next, `PictureViewer` over the whole window with `ZoomPicture`), the lines of what a backup or ZIP holds and lacks (`ContentsLines`, worded by the session), the side menu, the about page. And the shell's own pages: the start page (`ProjectsPage`: the open project, the module's tile for its day used last, the tools' tiles, the thumb bar of the module used last), the choice of the project (`ProjectChoicePage`: the projects, i.e. films, "Kein Projekt", a new one, joining), the settings, all in one place (`SettingsPage`: a tab for the app (`AppSettings`: the open project's sync page `AccountPage` with account and password, device name, language, theme, trash, backup, import) and one for each module, its section, which the module's gear opens; opened from a camera page it takes that page's place, the whole window and the free turning, and back leads to the camera; its cards `NextcloudLogin` (the browser login) and `KlappeSync` (Klappe folder and sync) each keep their own state, the page joins them and decides when it is busy), Klappe folder, trash, safety copy, import; `Secret` (the one place a password is fetched from the keystore: the password or the key of the message); `data.js` holds the helpers of every page. Reaches a module only through its entry in the module list of `Main.qml`. Names no module. |
| `app/qml/<module>/` | The pages of one module (`vfx/`, `licht/`, `sucher/`). Display and input only. |
| `app/qml/Kante` | Copy of the Kante design system (`scripts/sync-kante.sh`); never edited here. |
| `third_party/phone-camera/` | The phone's camera for any Qt app (Git submodule of the repository `phone-camera`, shared with Mitori: static library and QML module `PhoneCamera`, its tests run there): knows nothing of Companion, its texts or its folders. `LiveCamera` (preview, photos, errors as an enum, permission, on Android letting go while the app is out of sight) is all a page needs; `CameraFlow` is how it asks, opens, lets go and starts anew, for a camera of one's own kind too (`Finder`, `FixedCamera`); `CameraStream` gives who needs its own request (exposure, zoom, tone curve) the camera2 stream, its orders on a thread of their own and its pictures without a copy. camera2 on Android, Qt Multimedia elsewhere. |
| `app/platform/` | What only the system can do, in five C++ classes QML sees, one file pair each (what differs on Android in `#ifdef Q_OS_ANDROID` blocks of the same file, through `QJniObject`; only `FixedCamera`, `Finder` and `Capture` have more files behind them). `Companion.Platform`, what holds no device open: data and outbox folders, share, save to folder, pick a file to import, whether the device is online (Qt's reachability; true when Qt cannot tell), the trusted certificates as bytes (the system's; on Android `AndroidCAStore`'s system entries), secrets (the WebDAV password, one entry per project) in the system's keystore, read, written and deleted (QtKeychain: Android Keystore, Secret Service or KWallet, Windows, macOS; on Android encrypted in `files/keystore.ini`, its key in the Android Keystore, the file left out of the system's backup); opening a file (a photo, a voice note); the device's maker and model (for a colour chart sent in); a picture as a page drew it, written as a JPEG into the outbox (`keepStill`, for the Sucher and Licht); whether the window turns with the device (only the light meter's and the Sucher's pages and the settings opened from them let it); what a hand feels at a wheel or the shutter (`feel`: on Android strokes of the motor itself, else the system's own tick); and `Companion.Platform.Capture` (own file pair): camera, microphone and last known position. Each capture is a file in the outbox, which the page hands to the bridge as a medium. The photo's camera is `LiveCamera` (phone-camera), asked for a JPEG of about the size that is kept; the voice note is Qt Multimedia's Android backend (`QT_MEDIA_BACKEND=android` in `main.cpp`; the FFmpeg backend is left out of the APK); the position through `LocationManager` over `QJniObject` (QtPositioning is not in the Android kit); permissions asked from C++ when first needed (phone-camera's `permission.h`). The page owns the preview (`VideoOutput`), `Capture` the camera; `PageCache` keeps that page for the whole run. Whose photo is on its way (one at a time) and when the camera may stop (not before that photo is there) is `PhotoTurn` (`photo_turn.h`), plain C++ without a device, so it is tested. `FixedCamera`: the back camera as a light meter, with exposure, white balance and a known tone curve held still, which Qt cannot do; on Android only, through the NDK (camera2); it shows each picture as the camera gives it, at least as high as the screen's short side (the GPU turns it to RGB), sends a coarse grid of it in linear light (while the exposure is found, then only to a page that measures) and writes the last one as a JPEG into the outbox. The curve, its way back and the grid are `CameraPicture` (`camera_picture.h`), plain Qt without a device, so it is tested. It joins `CameraDevice` (`camera_device.cpp`, which like `finder_device_android.cpp` writes its own request into phone-camera's `CameraStream`) and `MeterFlow` (`meter_flow.h`: how the exposure is found, checked, moved by hand and the measuring timed), plain C++ without a device, so it is tested. `Traces` (`traces.h`): waveform and vectorscope of each preview picture, only those a page asks for (`setTraces`), plain C++ without a device, so it is tested; drawn off the Qt thread by `TraceWorker` (`trace_worker.h`, tested); `TraceStore` (`trace_provider.h`) hands them to the image provider `traces`, so camera and provider do not know each other. `Finder`: the Sucher's camera, the same on every system: which back camera and zoom show a focal length on a film format, what the frame lines hold of it and how much of a view too wide the phone fills is `LensChoice` (`lens_choice.h`), plain C++ without a device, so it is tested, and so is `AutomaticLight` (`automatic_light.h`: what of the automatic exposure it holds); the cameras themselves are `FinderDevice` (`finder_device.h`) with one file per kind: camera2 on Android (`finder_device_android.cpp`, its zoom ratio switches the lenses of a camera with several), Qt Multimedia elsewhere (`finder_device_qt.cpp`, so Plasma Mobile needs no own code). `Position` (`position.h`): where the phone is, kept fresh while a page follows it, through `LocationManager` on Android, none elsewhere yet; `Capture` reads the same for a photo's EXIF. Works on files and paths, knows no module. |
| `app/android/` | The Android package: manifest, Gradle file, resources (the FileProvider's `share_paths.xml`). No Java code. |
| `crates/bridge/` | The QML objects (`Companion.Bridge`): `Shell` (what the shell owns, language, the revision pages reread on) and one per module (`Vfx`, `Light`, `Sucher`), a folder each (`src/shell/`, `src/vfx/`, `src/light/`, `src/sucher/`). Turns a QML call into one `services/` call and its answer into properties and lists. No rules, no files. Pages read texts and numbers with `Texts.t(key)` and `Texts.number(n)` (`qml/Texts.qml`), which follow the session's language. |
| `crates/services/` | The session, the one door for every page: opens the data and a Klappe project, hands out data ready to show, saves each edit at once, exports, imports, syncs, makes a photo ready (JPEG, 2048 px long side, upright, EXIF written by hand; `src/vfx/photo.rs`, `exif.rs`) before it is kept; the bridge runs that work on a thread, like the sync's network steps. Decides the language (the person's choice, else the device's, else German) and holds the one catalogue (`src/i18n/`, German and English). At its top what the shell owns: the project (a film: name, deleted, joined, `head.rs`; `<data>/kopf-<project>.yaml`, under the id every module keeps its data by; link), account, link, sync flow, trash, safety copy, import, a deleted project leaving the phone (`gone.rs`); what every module's kept picture says in the line under it (`foot.rs`), kept pictures handed on, one under a speaking name or a location's as one ZIP (`handout.rs`); a module's document per project, edited and joined (`project_file.rs`; the heads and the VFX sheets are held in memory, `docs.rs`), what a backup holds of every project, read and taken over (`backup.rs`), the data of schema 4 to 8, where the head sat in the VFX sheet, moved over once at start (`old.rs`), a file of the outbox kept with the entry that names it (`keep.rs`); the app's small files (settings, accounts, links, records), each read and written with a schema number, an unreadable one counts as empty and is copied to `beiseite/` before it is written anew (`memo.rs`); a folder per module (`src/vfx/`, `src/licht/`, `src/sucher/`) with its data and its share of these (device file, deleted entries, part of a backup). |
| Klappe's `klappe-sucher` | The Sucher's stills and the project's camera format (Klappe's `crates/sucher/`, Git dependency, E-30): data, merge, YAML of the device file, the formats to choose from; no window, files or system. |
| Klappe's `klappe-unterwegs` | What the data of every module have in common (Klappe's `crates/unterwegs/`, Git dependency): marks and registers that join the data of two devices, ids, deletions, names. The module crates are built on it; knows no module, no window, files or system. |
| Klappe's `klappe-datenblatt` | The VFX data sheet (Klappe's `crates/datenblatt/`, Git dependency), so Klappe reads the same data with the same rules; no window, files or system: data, the project's field template, rules (carrying over to the next take and setup, what changed, completeness, open points, warnings), exports as bytes (`take.yaml`, `splat.yaml`, `datenblatt.json`, `takes.csv`, ZIP; it takes the PDF of the day ready made and puts it in the ZIP), merge, joining entries of the same name (`joined/`: stored apart, read as one, edits written back), reading older schema versions. |
| `crates/licht/` | The light module's rules and data; no window, files or system: how even a wall is in stops from a grid of the picture, what counts as good (even, clipped, near), where it is off, the wall against a grey card, whether the camera answers straight to light, the setup, the measurements and the pictures of the monitor kept (`book.rs`), what a project sets: its analysis views and its checks before the shoot (`settings.rs`, `look.rs`), the false colour scales of the camera makers (`templates.rs`) and the project's own (`own_template.rs`), the frames to choose (`frames.rs`), what a project's devices share for the monitor, its device file and the merge (`material.rs`), the colour chain of the monitor (`chain.rs`: a `.cube` LUT read and laid out as a strip, the matrices from the phone's picture to the LUT's space). |
| `crates/store/` | The app's files: named YAML documents in the data folder, written atomically; safety copies (`<data>/auto/`, flat, never shared); small files that could not be read (`<data>/beiseite/`, on this phone only); the outbox; the media files (photos, voice notes) in `<data>/medien/<id>.<ext>`, taken from the outbox, written atomically, never in a backup or safety copy; each linked Klappe project as last fetched (`<data>/klappe/<id>/`, replaced only by a fetch that reads); links (`<data>/klappe.yaml`), when each linked project last synced and its highest mark then (`<data>/abgleich.yaml`), when each day was closed, a print of its content then and whether its ZIP was shared since (`<data>/tagesabschluss.yaml`), the account of each project (`<data>/konten.yaml`, by project id: address, user, certificate check; and the keystore names of passwords still to go, as their projects left the phone), which of its own media files the server holds (`<data>/medienserver.yaml`), when this device saw each deletion (`<data>/papierkorb.yaml`, by `<project>/<kind>/<key>` or `media/<id>`: the mark, the second seen, for a medium the second it was found due), this device's id (`<data>/geraet-id.yaml`), its name (`<data>/geraet-name.yaml`) and the names of the other devices as the sync read them (`<data>/andere-geraete.yaml`, by device id), the person's settings of the app (`<data>/einstellungen.yaml`), of Licht and of the Sucher in each project (`<data>/einstellungen-licht-<project>.yaml`, `<data>/einstellungen-sucher-<project>.yaml`), how this phone's lens was matched (`<data>/linse.yaml`), the light module's setup, measurements and pictures of the monitor (`<data>/licht.yaml`), the monitor's material of each project (`<data>/material-<project>.yaml`), the Sucher's stills of each project (`<data>/sucher-<project>.yaml`, their pictures as media files `<id>.jpg`). Links, copies, sync record, day closes, account, device names, the record of seen deletions and of held media files never go into a backup or export. Knows no module. |
| Klappe's `klappe-export` | Klappe's `crates/export/` (Git dependency); here `zip_files`, which puts kept pictures into one ZIP, and `tables_pdf`, which lays out the day's PDF (`datenblatt.pdf`, LF-62) from the tables of takes and splats that `services/src/vfx/pdf.rs` fills (every cell text is made there, from the catalogue) and returns its bytes. |
| Klappe's `klappe-remote` | WebDAV (Klappe's `crates/remote/`, Git dependency, D-73; list a folder, fetch, put, make a folder) with the account it is given, over HTTPS with the platform's certificates only (none a person or device manager installed, as on Android since 7; only a debug build can turn the check off, for a test server). Returns bytes; knows no module, touches no file. |
| Klappe's `klappe-model`, `klappe-store` | Klappe's project data and the only door to a Klappe project folder (Git dependency, never copied). Read only (shots, scenes, locations, the VFX checklist), from the copy in `<data>/klappe/`; a copy of the format before is converted there first (`convert_older`). Klappe's own files on the server are never written (E-20). |
| `app/tests/` | QML tests (Qt Quick Test, `scripts/qml-tests.sh`, offscreen) against a double of `Companion.Bridge` and `Companion.Platform` (QML singletons with neutral values in `app/tests/Companion/`, no logic); only its `Texts.qml` is a link to the bridge's own file, so texts are tested to follow the language. `camera_picture_test.cpp`, `photo_turn_test.cpp`, `meter_flow_test.cpp`, `traces_test.cpp`, `lens_choice_test.cpp`, `finder_test.cpp` run with every desktop build. |
| `crates/demo/`, `app/demo/`, `demo/` | The internal demo for the landing-page screenshots; never shipped, no part of the app. `crates/demo/` (`companion-demo <world.json> <de\|en> <data folder>`) writes the project of the demo world's `set` section (days, takes, splats) through `Session`'s public calls into scratch folders: it maps the world's fields to those calls and holds no data of its own. `app/demo/` (only with `-DCOMPANION_DEMO=ON`, default off, refused for Android) runs the steps of `demo/shots.json` on the window and grabs each picture; `demo/start.sh` ties both with own XDG folders, in an X server of its own at phone size; `demo/world.json` is a synced copy from shrippen.github.io (never edited here). `scripts/check-no-demo.sh` fails a package that carries any of it; `scripts/build-android.sh` runs it. Nothing depends on these. |
| `scripts/` | Build and sync scripts; QA sessions in their own X server and sandbox (`qa-session.sh`, `qactl.py`; skill `qa-personas`). |

## Layers

```
 app/qml          shell and module pages (Kirigami + Kante)
    │                                │
    ▼                                ▼
 crates/bridge    Shell, one         app/platform   folders, certificates, keystore,
    │             object per module     │           share, save to folder, pick a file
    ▼                                   ▼
 crates/services  session, texts,    app/android    manifest, resources
    │             shell's part, modules
    ▼
 klappe-datenblatt, crates/store    klappe-remote   klappe-store   klappe-export
 crates/licht       (app's files)   (WebDAV)           │           (day PDF)
                                                       ▼              │
  (module crates)                                   klappe-model ◄────┘ (and Klappe's
                                                    stellprobe, raster, zip, imagehead)
```

- A block calls only the block directly below it; nothing calls upwards. Below QML side by
  side: the bridge for the data, the platform for the device. They never call each other; a
  page hands a path, the password or the certificates across (platform → page → bridge →
  `services/` → `remote/`).
- QML never reads or writes a file, never calls Android and holds no rule: what is open,
  complete, pre-filled or warned about is decided in the module crate and shown as given.
- The bridge calls `services/` only: never a module crate, `store/` or the platform.
- The shell owns project, account, Klappe link, sync, trash, safety copy and import. Only its
  part in `services/` calls each module's part there, for the module's share; a module's part
  never calls another module's. The bridge's `Shell` calls only the shell's part in
  `services/`, and the shell's pages show what it gives. Every module works in the project the
  shell opened.
- `services/` calls the blocks below side by side (module crates, `store/`, `remote/`, Klappe's
  crates) and carries data between them; they never call each other. Module crates depend
  neither on each other nor on `klappe-model` and `klappe-store`: what a module reads from a
  Klappe project (the shots and scenes a setup can belong to, the VFX checklist of a shot, the
  locations a splat's room can name) is in `services/<module>/klappe.rs`; its own data reaches Klappe only as its
  device file in `unterwegs/`.
- What a project is called, whether it is deleted and which older one it was joined into is the
  shell's alone (`head.rs`): no module's file says it. On the server the folder is the project,
  so whatever a module's device file holds belongs to the linked one.
- Files: only `store/` touches the app's files, inside the two folders given at start; module
  crates touch none. Exception: `klappe-store` reads the project copy in
  `<data>/klappe/<id>/`, the only block that understands it, and writes it only to convert a
  copy of the format before. The app's own data is YAML; JSON
  and CSV are only export and backup formats for other programs. The media files (photos, voice
  notes) are the exception: bytes in `<data>/medien/<id>.<ext>`, which `store/` takes from the
  outbox (copied and synced before the outbox file goes) and never lists in a backup or safety
  copy; the backup holds their entries, of every module.
- Network: only `remote/`, only to the account the person entered. On the server it writes only
  this device's files, `unterwegs/<module>/<device>.yaml` and `unterwegs/geraete/<device>.yaml`
  (the device's name, `schema` 1 and `name`, for every module) of the linked Klappe project, and
  the folders above them, and each media file once as `unterwegs/<module>/medien/<device>/<id>.<ext>`
  (the material several modules share, E-29, lies in `unterwegs/material/` in the same way);
  Klappe's own files it only reads.
- Secrets live only in the system's keystore, on every system: the platform keeps them, the
  page hands the password to the bridge at start, the session holds it in memory only. No file
  of the app, backup, export or log holds a secret.
- Export: the module crate builds the bytes, `services/` has `store/` write them into the
  outbox, the bridge returns the path, the page gives it to the platform to share or save. The
  day's ZIP holds the media files, which `services/` reads from `store/` for the module crate; a
  file this device lacks is a gap of the export.
  The day's `datenblatt.pdf` is built by `services/src/vfx/pdf.rs` (the texts come from the
  catalogue) with `klappe-export` and handed to the module crate's ZIP.
  Import: the platform copies the chosen file into the outbox, the page gives its path to the
  bridge.
- Sync (one session call, at start, by hand and when the network returns): `services/` has
  `remote/` fetch the Klappe
  project and every other device's file in `unterwegs/<module>/`, has `store/` keep the project
  copy, merges the other files into its own data with the module crate, saves, and has
  `remote/` put its own file. The shell's part of the sync also fetches `unterwegs/geraete/` (a
  missing folder, a failure, a bad or newer file of another device are skipped, never fail the
  sync), keeps the names read in `andere-geraete.yaml` and puts this device's name file beside its own
  file. After that, on the same thread, the media step (`services/src/sync_media.rs`, the
  modules' shares, each in its `sync.rs`): it puts this device's media files the server lacks and
  fetches the living ones of other devices this device lacks, each through `store/`; a file not
  there yet or a failure leaves the files waiting, counted in the report and in the sync status
  for own files, and never fails the data sync. A module shows who changed something through the session's lookup of these names; it
  never reads the folder. Only the network calls run beside the pages; merging and saving
  run on the session's state one after the other with every edit, so no input is lost.
  Recording never waits: offline the app works on and syncs later; an unreadable or newer
  Klappe project is named, the last copy stays in use.
- Every accepted input is saved by the session at once; no layer above it has a save step.
- Safety copy: when the session opens (once a day) and before an import replaces the data,
  `services/` has `store/` write a backup into `<data>/auto/`; the newest 7 are kept. A project
  document that cannot be read is skipped, kept and named on the home page; an import that
  brings that project first moves the file into `auto/`.
- The device id (in every mark and the device file's name) is made once per installation, in
  the data folder, in a file the system's backup and device transfer leave out (Android:
  `dataExtractionRules` in `app/android/`). Marks in a backup keep their devices' ids, but a
  restore never takes over another device's id, so each phone writes its own file.
- `third_party/phone-camera/` sits below `app/platform/`, its only caller here, and calls nothing of this
  repository.
- JNI, intents and the Storage Access Framework exist only in `app/platform/`,
  `app/android/` and `third_party/phone-camera/` (the camera, the screen kept on, and asking for a permission). Rust has no JNI and no hand-written unsafe code.
- Texts shown to the user come only from the catalogue in `services/src/i18n` (German, English),
  never from code or QML. Standard fields, choices and kinds are named once, by key, in the
  module crate; pages, PDF and the list of gaps look the key up. Their names are a data file of
  `klappe-datenblatt` (so Klappe shows the same), which the catalogue reads. A field the project
  adds carries the name the user gave it.
- Colours, fonts and components come from Kante; a missing one is added in Kante.

## Where new things go

A change that needs more places than listed is a finding for the audit. `klappe-datenblatt`
below means a PR in Klappe, then its revision here.

| Change | Touch |
|---|---|
| New field asked on set | No code: the project adds it to its field template in the app. |
| New field in the standard template | `klappe-datenblatt` (the standard template, its tests and its names). |
| New kind of field (how it is entered, stored and exported) | `klappe-datenblatt` (the kind, its value, validation, export, tests, whether it takes suggestions (`Kind::takes_suggestions()`) and its name); `crates/services/src/vfx/` (its view, and its answers in `kinds.rs`: group on the take page, whole row, unit, values); its cell in the kind-to-cell list of `app/qml/vfx/FieldList.qml` (one that is typed in sits in `CellFrame`). |
| New rule (warning, carrying over, what counts as open) | `klappe-datenblatt` and its tests only. A page changes only if it shows something new. |
| New export format or changed export file | `klappe-datenblatt` (the writer, returns bytes; its place in the ZIP); `crates/services/src/vfx/` and a call in `crates/bridge/src/vfx/` only if a page offers it separately. The day's PDF: its columns and texts in `crates/services/src/vfx/pdf.rs`. |
| Change to the stored data (new document, renamed field) | `klappe-datenblatt` (data, schema number, reading the older schema once a release exists); a part added to the backup, moved or dropped: `BACKUP_SCHEMA` in `crates/services/src/backup.rs`; `crates/store/` only if the way documents are kept changes. |
| Something the camera should do for any app (preview, photo, permission) | the repository `phone-camera` and its tests, then raise the submodule; only what is Companion's (folders, texts, the meter's rules, film formats) in `app/platform/`. |
| New page or dialog of a module | `app/qml/<module>/`; its texts in `i18n/`; a call in `crates/services/src/<module>/` and `crates/bridge/src/<module>/` if it needs new data. A page opened by a tap in a list (a project, a day, an entry) is kept by `PageCache` through the module's `preload`, with `warm` and a `warm()` that reads without entering, focusing or writing, or builds only what its first frame shows. Dialogs, menus and sheets are made at first open (`Loader { active: false }`, synchronous). `app/tests/tst_page_budget.qml` checks both over the module list. |
| New text in a surface | The same key in `crates/services/src/i18n/de.yaml` and `en.yaml`; QML looks it up with `Texts.t(key)`. |
| New document of a module per project | `impl ProjectFile` in its folder (`crates/services/src/project_file.rs`). |
| Sharing such a document with the other devices | `impl SharedFile` in the module's `sync.rs` (`crates/services/src/shared_file.rs`), its media plan there, its place in the flow (`sync.rs`); the folder in Klappe's `FORMAT.md`. |
| New small file beside the projects (a setting, a record) | `impl Memo` where it is used (`crates/services/src/memo.rs`). It stays on the phone: a line in both files of `app/android/res/xml/`; one that is the person's goes into `MOVING` in `tests/memo.rs` instead. |
| Change to what is read from a Klappe project (shots, scenes, locations, the VFX checklist) | `crates/services/src/<module>/klappe.rs`; Klappe's crates only by a PR in Klappe. |
| Change to the sync (when it runs, what it fetches) | `crates/services/src/sync.rs` (the flow); a module's `sync.rs` only if what it reads or writes changes; Klappe's `crates/remote/` only for a new kind of request (a PR there, then the `rev` here). |
| New thing the device must do (permission, sensor, system dialog) | `app/platform/` (the method, its Android part through JNI; in `Platform`, or in its own class like `Capture` if it holds a device open (camera, recorder) across calls); `app/android/` (manifest, resources; a Java helper only if JNI alone cannot do it); the call in the page. |
| New module | A crate in Klappe's `crates/` (data and rules, so Klappe reads them too) and its folder in Klappe's `unterwegs/` (`FORMAT.md`); a folder each in `crates/services/src/`, `crates/bridge/src/` and `app/qml/`, with its share of sync, trash and safety copy that the shell's part calls; its texts in `i18n/`; one entry in the module list of `Main.qml`, with `id`, `title`, `object` (its bridge object), for a module without a project its `homePage`, `settingsSection` and `needsProject` (true: nothing to do in it without one) and nothing more before `preload`, else `projectPage`, `dayPage` (takes `wish`, set by a thumb bar action), `actions` (the thumb bar, `start`, `main`, `end`, null for none; also for a module with a `homePage`), `settingsSection` (a card, its tab of the settings page; `settingsTab`, a shorter name for it), `joinDays`, its `keeper` (or none) and the pages it keeps ready in `preload` (`[]` for none; the pages a tap in a list opens go in it, `warm` for the first draw: see the row above); a page base inheriting `app/qml/shell/ShellPage.qml` (it sets `folder`, e.g. `"vfx/"`, so `push("TemplatePage", …)` finds the page); what several modules use goes in `app/qml/shell/`; a row in this file. |
| New component or colour | Kante first (its own repository), then `scripts/sync-kante.sh`; never in `app/qml/Kante`. |
| Fix or rule that only shows in the running pages (speed of a push, scopes) | A test in `app/tests/`; a call the double lacks goes into `app/tests/Companion/`. |
| New fact about the app itself (version, licences) | `crates/bridge/src/app_info.rs` and the shell. |

## Known deviations

- The Sucher has a `homePage` like Licht but works in the project the shell opened, and without one says so.
- The settings of Licht (its views, its checks before the shoot) and of the Sucher (its focal lengths too) belong to the open project (owner, 15.12.2026), each in a file of its own (`einstellungen-licht-<project>.yaml`, `einstellungen-sucher-<project>.yaml`; "Kein Projekt" under the nil id), but stay on this device: no sync, no backup yet (E-29).
- The Sucher has its own frame and LUT (`Sucher.look`), but its page takes the
  project's LUTs and frames from Licht (`Light.luts`, `Light.chainOf`, `Light.frames`) until that
  material is the shell's to hand out: the parts that show it are in `app/qml/shell/`
  (`ViewSheet`, `LutSection`, `FrameChoice`) and name `Light`.
- The project's material for the monitor (LUTs, frames, false colour templates, E-29: `material-<project>.yaml` and `unterwegs/material/`, the LUTs as
  media files `<id>.cube` and their strip `<id>.ppm`, made on each device) is shared with the sync,
  but what is removed is not in the trash. Own targets of the vectorscope are kept and merged, but no page makes them yet.
- Licht's measurements and pictures belong to no project: it only serves to set the light on set (owner, 11.12.2026), so
  `licht.yaml` and its pictures are in no backup of the app, export or sync, a removed measurement or
  picture is only in this phone's trash, and its file goes after the 14 days, and its crate lives here, not in Klappe.
- `app/qml/licht/MeasurePage.qml` and `app/qml/sucher/FinderPage.qml` have no head: the picture
  takes the whole screen, so their back button is `CameraFrame`'s.
- `app/qml/vfx/StartPage.qml` does not inherit `ShellPage`: its tabs do not fit the scrolling
  frame and its head (back button, day, menu, more) differs from the shell's.
- `app/qml/shell/ProjectsPage.qml` does not inherit `ShellPage` either: it is a start page whose
  head holds the menu, not a back button, and whose list scrolls on its own.
- Deleted entries stay in the sheet for good (ids, marks, values, names, media entries), so
  merging stays right. LF-63's 14 days (from when this device saw the deletion, recorded in
  `papierkorb.yaml` by `services/src/trash.rs` on every save) only hide the entry from the trash
  list and, once per start, remove the files of media that are gone (deleted, or of a deleted
  take, splat, day or project): the first start that finds one due notes it, a start a day later
  removes the file, if the medium is still gone with the same mark. Nothing runs while the clock
  is behind the highest mark. A file is removed only if the server is known to hold it: another
  device's medium (its file came from the server), or an own one that the media step put or found
  in the server's listing (`medienserver.yaml`, written by `sync_done`). Without an account, or
  for a medium never uploaded, the file stays. Licht's own files (pictures, of walls too) go
  without that: no server ever holds them. A wall without one stays in `licht.yaml`, only hidden.
  The sync fetches the files of media that read as living (`media_of`, own ones too, from the
  device's own folder), never those of a deleted owner, so a restored medium gets its file back.
  A project deleted here leaves the phone whole after the same days and the same two starts
  (`services/src/gone.rs`, owner, 16.12.2026): head, documents, files, also those no server holds,
  link, copy, account and settings, its password through the shell; a file another project shows
  stays, and nothing leaves the trash while a project document cannot be read. The safety copies
  are written anew without it, and the outbox (exports, backups) is emptied.
- A replacing import keeps this device's deleted projects, but inside a project in the backup
  the deletion marks come from the backup.
- A project keeps the standard template it was made with: fields, units, suggestions or filters
  added to the standard later (distometer, filter) reach only new projects; no migration before
  the first release.
- The names of the standard fields, choices and kinds are still in `services/src/i18n`.
- The names of the standard VFX checklist points (`ui.shots.point.<id>`) are copied into `services/src/i18n` from Klappe's catalogue; a project's own points carry their own names.
- The password goes to the bridge with each account check, folder listing and sync (the one at
  start too), not once at start; the session keeps it no longer than that call.
- The sync is one flow (`sync_start`, `SyncRun::fetch`, `sync_take`, `SyncPut::run`, then
  `sync_done` once the outcome is back on the Qt thread, with its failure keys and log lines),
  not one call: the bridge runs `fetch` and `run` on a thread, one
  sync at a time, `sync_take` on the Qt thread, and rereads the pages when the take
  says so and once more when media files came.
  Account check and folder listing need `connect`, then `check_key` or `folders_key`; the
  account page saves account and link in two commands before it starts the sync.
- Nextcloud's browser login (D-73) is `NextcloudLogin` in `services/src/account.rs`
  (`klappe_remote::Login`); the bridge (`shell/login.rs`) starts it on a thread, polls every
  2 s for at most 20 minutes and keeps polling through a network error. A new start cancels
  the running login; an answer after a cancel is dropped, and a page that goes cancels its
  login. Address, user and app password reach the login's card (`NextcloudLogin.qml`) once in
  `nextcloudLoginGranted`; the card saves address and user (`Shell.setAccount`, which names the
  keystore entry) and hands the password to the account page, which puts it in the keystore as
  a typed one and forgets it. A grant no card waits for saves nothing.
- The shell's pages open the first entry of the module list (`modules[0]`: `openProject` and `openDay` in `Main.qml`, `ProjectsPage`,
  `SettingsPage`); with a second module a project must say which module opens it; the start page gets one tile per module (`KanteBento`, which the person then arranges) and each module its own numbers (`Resume.tile` is the VFX day's); `showModule` only returns to the project list.
- A project's name and its deletion reach no other device: each phone names the linked folder
  itself (one name for all and deleting for all are E-28, not built).
- The shell still knows VFX in places: the module's part of the sync (`services/src/sync.rs`:
  device files, upload, report; `sync_media.rs`: the media folder and plan; `error.rs`: the media
  size limit), what is waiting (`sync_status.rs`), and the shooting day in the shell's project
  list and the module list (`project.rs`, `dayPage`, `joinDays`).
