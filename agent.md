# Working rules for this repository

The rules for all shrippen repositories are in `RULES.md` (writing, code, commits, bug
fixes, repository, GUI). It is a synced copy from the rules repository; do not edit it
here. This file holds only what is particular to this repository. A Claude Code session on
the owner's machine has the rules through the global `CLAUDE.md` already and reads
`RULES.md` only for its GUI rule, before work on a user interface.

## Klappe Companion – Projekt-Wissen

## Zweck
Handy-App neben Klappe (`../klappe`) für Drehort und Set, zuerst Android, später Plasma
Mobile. Eine Hülle mit Modulen; erstes Modul: VFX-Datenblatt
(`planung/vfx-LASTENHEFT.md`). Später Sucher, Begehung, Drehtag (Klappe
`planung/KONZEPT.md`, Zeile „Unterwegs“, Entscheidungen E-15 bis E-18).

## Aufbau
Bausteine, Schichten und wohin Neues gehört: `ARCHITECTURE.md`, nur dort.

## Bauen
- Nach dem Klonen und in jedem neuen Worktree: `git submodule update --init` (`third_party/phone-camera`).
- Desktop: `cmake -S app -B ~/.cache/claude/klappe-companion/build-desktop -G Ninja && cmake --build …`
  (System-Qt und System-Rust; dazu `qtkeychain-qt6` und `qt6-multimedia`).
- Android: `scripts/build-android.sh [debug|release]` → `dist/android/`. Braucht Qt 6.11.3
  unter `~/Qt` (Host und `android_arm64_v8a`), NDK 27.2 unter `~/android-sdk`, Kirigami und QtKeychain für
  Android unter `~/kf6-android` (gebaut von `../mitori-app/scripts/build-kf6-android.sh`)
  (ohne Mitori: `scripts/build-deps-android.sh`, wie die Release-CI)
  und ein eigenes rustup unter `~/.local/share/klappe-companion-rust` (nicht `~/.cargo`,
  damit andere Repos beim System-Rust bleiben).
- Gerät: `scripts/build-android.sh debug messung` baut „Companion Messung“ mit eigenen Daten, dann
  `adb install -r dist/android/klappe-companion-messung-debug.apk` (ein Release-Build ist ohne
  Schlüssel unsigniert; `scripts/measure-android.sh` signiert und installiert ihn); Log mit `adb logcat`. Die App
  selbst bekommt nur Releases (`RELEASE.md`): ein Debug-APK passt nicht über deren Schlüssel.

## Konventionen
- Rust (stable), cargo fmt, clippy ohne Warnungen.
- Kein `unsafe` außerhalb der cxx-qt-Brücke (`crates/bridge`); kein `unwrap()`/`expect()`
  außerhalb von Tests; Fehler als eigene Fehlertypen je Crate.
- Abhängigkeiten nur unter MIT, Apache-2.0, BSD, ISC, Zlib, Unlicense, CC0 (`deny.toml`);
  Qt und KDE Frameworks nur dynamisch. Neue Abhängigkeit nur mit Begründung im PR.
  Ausnahme (Eigentümer 06.12.2026): FFmpeg (LGPL 2.1 oder später), nur dynamisch und nur so,
  wie Qt es für Qt Multimedia mitliefert; sein Lizenztext geht ins Paket.
- Schriften aus der Kante-Kopie (`app/qml/Kante/fonts/`) stehen unter SIL OFL 1.1 und gehen mit
  ihrem Lizenztext ins Paket (Eigentümer 30.11.2026).
- Texte der Oberfläche deutsch und englisch, nur über Schlüssel im Katalog.
- Temporäre Dateien und Build-Ordner unter `~/.cache/claude/klappe-companion/`.

## Gelernte Fehler
- Crate-Namen der Brücke mit Unterstrich (`companion_bridge`): cxx-qt-cmake findet die
  exportierten Dateien bei Bindestrich nicht (30.11.2026).
- Auf Android braucht cxx-qt das `qmake` des Android-Kits, nicht das des Hosts, sonst fehlen
  Header wie `qjnitypes.h` (30.11.2026).
- `qt_standard_project_setup(REQUIRES 6.10)` muss gesetzt sein: ohne Policy QTP0001 liegt
  das QML-Modul unter `:/` statt `:/qt/qml/`; der Desktop findet es trotzdem im
  Build-Ordner, Android nicht („Module Companion contains no type named Main“, 30.11.2026).

## Repository
- CI: `.github/workflows/ci.yml` auf dem GitHub-Spiegel meldet `github / test` an Gitea; der
  Merge wartet auf diesen Status.
- APK: zum Testen lokal (`scripts/build-android.sh`, ohne Schlüssel unsigniert), für ein Release
  nur von GitHub (`.github/workflows/release.yml`, Schritte in `RELEASE.md`). Ab 0.1.0 sind
  gespeicherte Formate, Ids und Namen fest.
- PR-Agent: `.gitea/workflows/pr-agent.yml`, Einstellungen in `.gitea/pr-agent/` (Skill `pr-review`).
