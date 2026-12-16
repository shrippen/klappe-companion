# Release steps

In this order (`X.Y.Z` the new version, `A.B.C` the one before). A release is done only after
step 9. It goes out as a signed APK on GitHub only. From 0.1.0 on stored formats, ids and names are
fixed: a change reads the older form and has a test for it.

1. A code audit, if a PR was merged since the last one (skill `code-audit`); the owner decides
   whether a finding holds the release back.
2. Version on a branch `release-X.Y.Z`: `Cargo.toml` (then `cargo update -w`), `app/CMakeLists.txt`
   (`QT_ANDROID_VERSION_NAME`, `QT_ANDROID_VERSION_CODE` = major·10000 + minor·100 + patch) and
   `app/android/AndroidManifest.xml`. Check: `scripts/check-version.sh X.Y.Z`. After a change of
   `Cargo.lock`: `scripts/crate-licences.py`; after a new version of Qt or Rust:
   `scripts/library-licences.py`; a new version of Qt, KF6 or QtKeychain also goes into
   `app/third_party/README.md`.
3. `CHANGELOG.md`: a section `## [X.Y.Z] — YYYY-MM-DD` on top, with `### English` and
   `### Deutsch`, each a lead, then the groups New, Improved, Fixed, Note (Neu, Verbessert,
   Behoben, Hinweis) as `####`; empty ones are left out. Each point says what changed for the user
   and why. The English part ends with the compare link. Check: `scripts/release-notes.sh --check`.
4. Landing page `docs/index.html`: the same text on top of `#changes` in both languages, the
   version in the footer, new screenshots where something looks different.
5. PR with steps 2 to 4; review as in the skill `pr-review`; the owner confirms the release in
   words; CI green. Before the merge a signed test APK from the branch
   (`gh workflow run release.yml -R shrippen/klappe-companion --ref release-X.Y.Z`), installed
   over the last release on a phone with its data (0.1.0 has none before it: see below). Merge on
   Gitea.
6. Tag the merge commit, push the tag to Gitea only:
   `git tag -a vX.Y.Z -m "X.Y.Z" <merge commit>`, `git push origin vX.Y.Z`.
7. Gitea release, notes only: `scripts/release-notes.sh X.Y.Z > notes.md`, then
   `gt release create vX.Y.Z --repo shrippen/klappe-companion --title "Klappe Companion X.Y.Z" --notes-file notes.md --no-input`.
8. GitHub: the tag starts `.github/workflows/release.yml`. It builds
   the APK, signs it in a job of its own as `KlappeCompanion-X.Y.Z.apk`, checks it (`scripts/check-apk.sh`: the owner's key, the right
   app), and only then creates the release with it and the same notes. A failed run: tell the
   owner and stop.
9. `python3 ../shrippen.github.io/overview/tools/build-versions.py` and a PR there. Done when
   https://shrippen.github.io/klappe-companion/ shows the release.

0.1.0 is the first with this key. The APKs before it carry a debug key, so Android refuses 0.1.0
over them: the old app is deleted, with its data (owner, 15.12.2026). What its backup is worth
depends on the app: 0.1.0 reads one of the app of 11.12.2026 (schema 8), not one of the prerelease
of 16.12.2026 (schema 9 without `backup`). With that prerelease step 2 saves nothing: each project
to keep needs a Klappe folder and step 1 before, also its days, takes and splats; a day's ZIP keeps
them only to read. Before the old app goes, on the phone:

1. Sync each project with a Klappe folder until its sync page says that nothing is waiting, media
   included. It comes back in the new app: make a project (or take the backup in), sign in there,
   choose the Klappe folder again, sync; for each project.
2. Make a backup (Settings) and put it on the computer. That of the app of 11.12.2026 holds every
   project with its data sheet, the entries of photos and voice notes but not their files; it has
   no Sucher and no LUTs yet.
3. What is in neither is lost: photos, voice notes, the Sucher's pictures and LUT files of
   projects without a folder and of "Kein Projekt", Licht's measurements, walls and pictures, the
   settings of the Sucher, of Licht and of the app.
   What is to stay is shared from the app first. A LUT cannot be shared: keep its original `.cube`
   and load it again.

Once, with 0.1.0: GitHub Pages is switched on for `docs/` of `main` before step 9, and the project
is entered in `overview/sites.json` and `projects.json` of `shrippen.github.io` (branch
`companion-overview` there), else `build-versions.py` leaves it out without a word.

With 0.1.0 the prerelease `letzter-stand` goes, tag and APK (Gitea first, then GitHub): it has the
debug key and says that an update keeps the data, which is not true of 0.1.0.

A debug APK in turn never installs over a release: the owner's phone takes releases, tests run as
"Companion Messung".

The signing key is the owner's (`~/.android/klappe-companion-release.jks`, a copy in the password
manager) and, for the workflow, in the GitHub secrets `COMPANION_KEYSTORE_B64`,
`COMPANION_KEYSTORE_PASSWORD`, `COMPANION_KEY_ALIAS` and `COMPANION_KEY_PASSWORD`. Without it no
update installs over an installed app.

`scripts/release-notes.sh` is a copy of Kante's `tools/release-notes.sh`; change it there.
