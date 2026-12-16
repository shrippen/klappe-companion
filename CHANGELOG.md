# Changelog

The release notes of Klappe Companion, newest first. Each section is the text of the release on
Gitea and GitHub and of its entry in `#changes` on the landing page (`docs/index.html`).

## [0.1.0] — 2026-12-16

### English

The first release: the phone app beside Klappe for work on location and on set. It keeps the VFX data sheet of a shooting day, shows whether a greenscreen is lit evenly, and is a viewfinder for the lenses of your film camera. Everything works without a network; once there is one again, the data sheet goes to the other phones and to Klappe, the viewfinder's stills to the other phones.

#### New
- VFX data sheet: takes and splats per shooting day. "Next take" is one tap and carries the values over; what changed against the take before is marked, what is missing is listed under "Open".
- Your own fields: each project decides what is asked per day, per setup, per take and per splat, with suggestions, lens and filter lists.
- Photos at a take or a splat, voice notes at a take.
- Export of a day as one ZIP: a file per take and splat, tables as CSV and PDF, photos and voice notes. The app names the gaps before. "Close the day" does the open points, sync, export and backup in one go.
- Light: the phone's camera as a monitor with your LUT, false colours, waveform and vectorscope, and a measurement of how evenly a greenscreen is lit, in stops.
- Viewfinder: shows your focal lengths on your camera format, with frame lines and LUT. Stills are kept per location with what was set and, if you choose it, the place.
- One project for all three, with its own settings; a new project can take over the settings of another.
- Sync over WebDAV with a Klappe project, for example in a Nextcloud: several phones work in the same project, also offline, and the later change of a value wins. The app signs in to a Nextcloud through the browser.
- Trash for 14 days; after that a deleted project and its files leave the phone at one of the next starts of the app. A safety copy every day, and a backup of all entries as one file.
- German and English, dark and light.

#### Note
- For Android 10 or newer (64-bit ARM), installed from the APK of the GitHub release; it is in no store. Updates install over it.
- Not over the prerelease `letzter-stand`: it has another key. Sync your projects, then remove it, which deletes its data, and install 0.1.0. A backup made with the prerelease of 16 December 2026 cannot be read: a project without a Klappe folder needs one before, or it is lost.
- The app has no account of its own, no advertising and no tracking. Passwords are kept in Android's keystore.
- A backup holds entries, not the files of photos, voice notes, stills and LUTs. Those reach the server only in a project with a Klappe folder.
- The measurements and pictures of Light and the settings of Light and viewfinder (but for the camera format, LUTs, your own frames and templates) reach neither the other phones nor the backup of the app.
- Tried on a Pixel 4. On other phones the cameras may offer fewer lenses, and Light says so when it cannot trust a camera.

[All changes up to 0.1.0](https://github.com/shrippen/klappe-companion/commits/v0.1.0)

### Deutsch

Die erste Fassung: die Handy-App neben Klappe für Drehort und Set. Sie führt das VFX-Datenblatt eines Drehtags, zeigt, ob ein Greenscreen gleichmäßig ausgeleuchtet ist, und ist ein Sucher für die Objektive deiner Filmkamera. Alles geht ohne Netz; sobald es wieder eines gibt, kommt das Datenblatt zu den anderen Handys und zu Klappe, die Standbilder des Suchers kommen zu den anderen Handys.

#### Neu
- VFX-Datenblatt: Takes und Splats je Drehtag. „Nächster Take“ ist ein Tipp und übernimmt die Werte; was sich gegenüber dem vorigen Take geändert hat, ist markiert, was fehlt, steht unter „Offen“.
- Eigene Felder: Jedes Projekt legt fest, was je Drehtag, Einstellung, Take und Splat gefragt wird, mit Vorschlägen, Objektiv- und Filterliste.
- Fotos an Take und Splat, Sprachnotizen am Take.
- Export eines Drehtags als ein ZIP: eine Datei je Take und Splat, Tabellen als CSV und PDF, Fotos und Sprachnotizen. Vorher nennt die App die Lücken. „Tag abschließen“ führt durch offene Punkte, Abgleich, Export und Sicherung.
- Licht: die Kamera des Handys als Monitor mit deinem LUT, Falschfarben, Waveform und Vektorskop, dazu die Messung in Blenden, wie gleichmäßig ein Greenscreen ausgeleuchtet ist.
- Sucher: zeigt deine Brennweiten auf deinem Kameraformat, mit Rahmen und LUT. Standbilder bleiben je Drehort mit dem, was eingestellt war, und auf Wunsch mit der Position.
- Ein Projekt für alle drei, mit eigenen Einstellungen; ein neues Projekt kann die Einstellungen eines anderen übernehmen.
- Abgleich über WebDAV mit einem Klappe-Projekt, zum Beispiel in einer Nextcloud: Mehrere Handys arbeiten im selben Projekt, auch offline, und je Wert gilt die spätere Änderung. An einer Nextcloud meldet sich die App über den Browser an.
- Papierkorb für 14 Tage; danach verlässt ein gelöschtes Projekt mit seinen Dateien das Telefon bei einem der nächsten Starts der App. Täglich eine Sicherungskopie und eine Sicherung aller Einträge als eine Datei.
- Deutsch und Englisch, dunkel und hell.

#### Hinweis
- Für Android 10 oder neuer (64-Bit-ARM), installiert aus der APK im GitHub-Release; in keinem Store. Neue Fassungen lassen sich darüber installieren.
- Nicht über die Vorabfassung `letzter-stand`: Sie hat einen anderen Schlüssel. Projekte abgleichen, sie dann löschen, samt ihren Daten, und 0.1.0 installieren. Eine Sicherung aus der Vorabfassung vom 16. Dezember 2026 lässt sich nicht einlesen: Ein Projekt ohne Klappe-Ordner braucht vorher einen, sonst ist es verloren.
- Die App hat kein eigenes Konto, keine Werbung und kein Tracking. Passwörter liegen im Schlüsselspeicher von Android.
- Eine Sicherung enthält die Einträge, nicht die Dateien von Fotos, Sprachnotizen, Standbildern und LUTs. Diese kommen nur in einem Projekt mit Klappe-Ordner auf den Server.
- Messungen und Bilder von Licht und die Einstellungen von Licht und Sucher (außer Kameraformat, LUTs, eigenen Rahmen und Vorlagen) kommen weder zu den anderen Handys noch in die Sicherung der App.
- Ausprobiert auf einem Pixel 4. Auf anderen Handys bieten die Kameras womöglich weniger Objektive, und Licht sagt es, wenn es einer Kamera nicht trauen kann.
