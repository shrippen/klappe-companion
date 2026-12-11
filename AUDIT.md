# Code-Audit Klappe Companion, 11.12.2026, Stand d4a9f79

## Urteil
Das Repo ist wartbar und etwa so gut wie beim letzten Audit. Alle acht Funde vom 07.12. sind behoben, und die längste Funktion ist kürzer geworden. Der neue Baustein „Licht“ sitzt zum größten Teil dort, wo `ARCHITECTURE.md` ihn vorsieht.

Schlechter geworden ist die Größe einzelner Dateien: Die neue Kamerasteuerung für die Lichtmessung liegt sieben Zeilen unter der Grenze, die Kontoseite hat sich fast verdoppelt, und die Take-Seite ist um ein Viertel gewachsen. Neue Kopien sind klein und lassen sich meist mit einem kurzen Umbau zusammenführen.

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 218 | 275 |
| Einträge in der Bestandsliste | 0 | 0 |
| größte Datei (Zeilen) | 712 (ein Test); außerhalb der Tests 589 (`app/qml/vfx/TakePane.qml`) | 793 (`app/platform/fixed_camera.cpp`, Grenze 800); größter Test 783 (`crates/services/src/tests/pages.rs`) |
| längste Funktion (Zeilen) | 69 (`take_sync`) | 57 (`start_nextcloud_login` in `crates/bridge/src/shell/login.rs`) |

## Funde

### 1. Ein Projekt lässt sich auf zwei Wegen umbenennen, und nur einer prüft, ob der Name schon vergeben ist
Auf der Projektseite führt „Umbenennen“ über eine Prüfung: Gibt es den Namen schon, wird das andere Projekt angeboten und nichts umbenannt. In den Einstellungen des Projekts steht dasselbe Namensfeld noch einmal. Dieser Weg prüft nicht auf vergebene Namen. Er speichert außerdem schon während des Tippens, also auch halbe Namen.

**Was es kostet:** Jede Regel für Projektnamen muss an zwei Stellen eingebaut werden. Der geplante Umzug des Projektkopfs (Name, gelöscht, zusammengelegt) aus dem VFX-Datenblatt in die Hülle muss beide Wege mitnehmen.

**Vorschlag:** Das Namensfeld aus den Einstellungen und den zweiten Weg entfernen; „Umbenennen“ auf der Projektseite bleibt.

**Aufwand:** klein. **Risiko:** gering. Der geprüfte Weg ist getestet (`crates/services/src/tests/projects.rs`, `app/tests/tst_project_names.qml`). Drei Testdateien der Sitzung benutzen den anderen Weg und müssen umgestellt werden. Das Feld in den Einstellungen verschwindet sichtbar.

**Beleg:** `app/qml/vfx/ProjectSettings.qml:55`, `crates/services/src/vfx/edit.rs:530`, `crates/bridge/src/vfx.rs:271`; geprüfter Weg: `app/qml/vfx/ProjectPage.qml:74`, `crates/services/src/project.rs:167`.

### 2. Die Kamerasteuerung der Lichtmessung steht kurz vor der Größengrenze und mischt drei Aufgaben
Eine einzige Datei spricht mit der Android-Kamera, rechnet Bilder um und entscheidet den Ablauf: warten, Belichtung suchen, mit halber Belichtung prüfen, messen. Dieser Ablauf ist reine Rechnung und brauchte kein Gerät. Er steckt aber in derselben Klasse wie die Kamera und hat darum keinen automatischen Test. Für die Reihenfolge von Foto und Sprachnotiz wurde genau das schon getrennt und getestet (`camera_turn.h`).

**Was es kostet:** Schon die nächste Änderung von mehr als sieben Zeilen überschreitet die Grenze. Jede Änderung daran, wie die Belichtung gesucht oder geprüft wird, lässt sich nur am Telefon prüfen.

**Vorschlag:** Die Datei an zwei Nähten teilen: der Umgang mit der Android-Kamera in eine eigene Datei, der Ablauf nach dem Muster von `camera_turn.h` in eine Klasse ohne Gerät mit eigenem Test.

**Aufwand:** mittel. **Risiko:** höher als bei den anderen Funden. Für diese Datei gibt es keinen Test; die Seitentests benutzen eine nachgebaute Kamera. Zuerst den Test für den Ablauf schreiben, danach am Telefon nachmessen. Nicht vor dem Einsatz am 14.12.2026 umbauen.

**Beleg:** Android-Kamera `app/platform/fixed_camera.cpp:79` bis `:415`; Ablauf ebenda `:580` (`relock`), `:655` (`take`), `:707` (`asked`), `:720` (`peak`), `:748` (`aim`); Vorbild `app/platform/camera_turn.h`, `app/tests/camera_turn_test.cpp`.

### 3. Was bei der Lichtmessung als „gut“ gilt, ist auf drei Bausteine verteilt
Laut `ARCHITECTURE.md` stehen die Regeln des Lichtmoduls in seinem eigenen Baustein (`crates/licht`), damit er später ganz zu Klappe umziehen kann. Drei Regeln stehen aber eine Schicht höher, bei den Texten der Seiten:
- ab 90 Prozent gleichmäßiger Fläche ist die Wand gut,
- ab 1 Prozent überbelichteter Fläche kommt ein Hinweis,
- ob der Abstand zur Wand reicht, wird dort an zwei Stellen verglichen.

Die Grenze „gut bis ein Drittel Blende“ steht im Baustein und ein zweites Mal von Hand in der Oberfläche. Auch der Unterschied zwischen Wand und Graukarte wird zweimal berechnet.

**Was es kostet:** Wer die Drittelblende ändert, muss zwei Stellen gleich halten. Vergisst er eine, passen Farben und Prozentzahl nicht mehr zusammen. Beim Umzug zu Klappe blieben die übrigen Regeln zurück, und Klappe würde dieselbe Messung anders bewerten.

**Vorschlag:** Die drei Bewertungen und den Vergleich mit der Graukarte in `crates/licht` legen. Die Oberfläche bekommt die Grenze mit der Messung geliefert.

**Aufwand:** klein. **Risiko:** gering, beide Bausteine und die Seiten sind getestet (`crates/licht/src/wall/tests.rs`, `crates/services/src/tests/light.rs`, `app/tests/tst_light.qml`).

**Beleg:** `crates/services/src/licht/show.rs:17`, `:180`, `:257`, `:318`, `:391`; Drittelblende `crates/licht/src/wall.rs:8` und `app/qml/licht/stops.js:6`; Graukarte `crates/licht/src/book.rs:167` und `crates/services/src/licht/show.rs:247`.

### 4. „Merkdatei lesen, und wenn sie kaputt ist, leer anfangen“ ist siebenmal geschrieben
Die App hält neben den Projekten kleine Merkdateien: Einstellungen, Gerätename, Namen der anderen Geräte, Abgleichsstand, Tagesabschlüsse, Löschzeitpunkte, hochgeladene Fotos. Jede hat ihren eigenen Lesecode mit demselben Ablauf: lesen, bei einem Fehler eine Zeile ins Protokoll schreiben, leer weitermachen. Das Lichtmodul macht es anders: Es legt eine unlesbare Datei zuerst beiseite. Die anderen sieben tun das nicht; das nächste Speichern überschreibt die kaputte Datei.

**Was es kostet:** Soll auch dort eine kaputte Datei erst gesichert werden, sind sieben Stellen zu ändern. Jede neue Merkdatei bringt eine weitere Kopie mit.

**Vorschlag:** Eine gemeinsame Funktion in der Sitzung, die liest, protokolliert und sonst leer zurückgibt. Alle sieben benutzen sie.

**Aufwand:** klein. **Risiko:** gering; das Verhalten bleibt gleich. Für die Löschzeitpunkte prüft ein Test die unlesbare Datei (`crates/services/src/tests/trash_age.rs:424`). Für die anderen sechs gehört ein gemeinsamer Test zuerst dazu.

**Beleg:** `crates/services/src/session.rs:77`, `crates/services/src/devices.rs:63`, `crates/services/src/devices.rs:141`, `crates/services/src/sync_status.rs:137`, `crates/services/src/vfx/close.rs:166`, `crates/services/src/trash.rs:72`, `crates/services/src/sync_media.rs:69`; abweichend `crates/services/src/licht/mod.rs:46`.

### 5. Ein Projekt oder einen Drehtag zu öffnen ist viermal gebaut
Die Startseite und die Projektseite öffnen beide sowohl Drehtage als auch Projekte. Jede der vier Stellen wiederholt denselben Ablauf: Zeitmessung beginnen, die Sitzung umschalten, Zeit festhalten, Seite öffnen, bei einem Fehler die Messung verwerfen. Die Startseite holt den Namen der Seite aus der Modulliste, die Projektseite nennt ihn fest.

**Was es kostet:** Ein weiterer Weg zu einem Drehtag, etwa aus einer Suche, braucht eine fünfte Kopie. Wer beim Öffnen etwas ergänzt, muss vier Stellen treffen; fehlt eine, öffnet dieselbe Seite je nach Weg verschieden.

**Vorschlag:** Je eine Funktion „Projekt öffnen“ und „Drehtag öffnen“ im Hauptfenster, die beide Seiten aufrufen.

**Aufwand:** klein. **Risiko:** gering, beide Seiten haben Tests (`app/tests/tst_home.qml`, `app/tests/tst_day_handling.qml`, `app/tests/tst_project_names.qml`).

**Beleg:** `app/qml/shell/ProjectsPage.qml:37`, `app/qml/shell/ProjectsPage.qml:53`, `app/qml/vfx/ProjectPage.qml:48`, `app/qml/vfx/ProjectPage.qml:79`.

### 6. Die Meldung mit „Rückgängig“ ist viermal von Hand gebaut
Vier kurze Meldungen am unteren Rand bieten eine Handlung an: „gelöscht“ in der Hülle, „Foto gelöscht“ in der Medienleiste und zwei auf der Take-Seite. Alle vier setzen Mitte, Breite und die Dauer von zehn Sekunden selbst. Medienleiste und Take-Seite haben zusätzlich je eigenen Code, der die Meldung beim Verlassen der Seite entfernt. Nur die beiden auf der Take-Seite halten Abstand zu den Knöpfen unten; das war ein Punkt aus der QA-Runde (Q4-06).

**Was es kostet:** Eine andere Dauer oder Lage braucht vier gleiche Änderungen. Der Abstand zu den Knöpfen zeigt, dass eine Verbesserung nur einen Teil der Stellen erreicht hat.

**Vorschlag:** Ein gemeinsames Stück in `app/qml/shell/` mit Lage, Breite, Dauer und Aufräumen. Die Stellen geben nur Text, Handlung und Abstand an.

**Aufwand:** klein. **Risiko:** gering, es gibt Tests für Take-Seite, Medien und Papierkorb (`app/tests/tst_fill_offer.qml`, `app/tests/tst_media.qml`, `app/tests/tst_take_trash.qml`).

**Beleg:** `app/qml/Main.qml:437`, `app/qml/vfx/MediaStrip.qml:301`, `app/qml/vfx/TakePane.qml:697`, `app/qml/vfx/TakePane.qml:712`; Aufräumen `app/qml/vfx/TakePane.qml:687`; Abstand `app/qml/vfx/TakePane.qml:104`.

### 7. Die Kontoseite erledigt vier Aufgaben und ist von 363 auf 674 Zeilen gewachsen
Auf der Seite „Abgleich“ stehen vier Abläufe in einer Datei: Anmeldung über Nextcloud im Browser, Konto mit Adresse und Passwort, Übernehmen des Kontos eines anderen Projekts, Klappe-Ordner mit Abgleich. Sie teilen sich rund zehn Merker dafür, was gerade läuft. Wer einen Ablauf ändert, muss prüfen, was die anderen drei mit denselben Merkern tun.

**Was es kostet:** Eine weitere Anmeldeart oder ein neuer Schritt beim Abgleich ändert die gemeinsame Regel, wann die Seite beschäftigt ist, und kann die anderen Abläufe stören.

**Vorschlag:** Die Nextcloud-Anmeldung und die Karte „Klappe-Ordner und Abgleich“ als eigene Stücke mit eigenem Zustand herauslösen. Die Seite verbindet sie nur noch.

**Aufwand:** mittel. **Risiko:** gering bis mittel. Die Seite ist gut getestet (`app/tests/tst_account.qml`, `app/tests/tst_project_settings.qml`). Die Anmeldung am echten Server bleibt von Hand zu prüfen.

**Beleg:** gemeinsame Merker `app/qml/shell/AccountPage.qml:64` bis `:92`; Übernehmen `:193`, `:202`; Nextcloud `:259`, `:276`, `:367`; Passwort und Prüfung `:142`, `:247`; Abgleich `:306`, `:318`, `:395`.

### 8. Das Aussehen und Verhalten eines Eingabefelds ist je Feldart neu gebaut
Text, Zahl, Entfernung und Uhrzeit haben je eine eigene Datei, und das ist richtig so. Der Rahmen darum ist aber in allen vieren kopiert: Beschriftung, Warnfarbe bei einer Lücke, das Zeichen für „geändert“, und dass ein Neulesen der Daten den getippten Text nicht überschreibt. Das Zeichen für „vom letzten Take übernommen“ kam in Zahl und Entfernung als gleiche Zeilen dazu.

Ähnlich beim Speichern während des Tippens: Das VFX-Modul hat dafür ein eigenes Stück. Die App-Einstellungen und die Lichtseite bauen es mit eigenem Zeitgeber nach.

**Was es kostet:** Ein neues Zeichen oder eine andere Darstellung einer Lücke muss in vier Dateien gleich nachgezogen werden. Eine neue Feldart mit Eingabe beginnt mit einer weiteren Kopie.

**Vorschlag:** Einen gemeinsamen Rahmen für die vier Felder, in den jede Art nur ihre Eingabe setzt. Das Stück zum Speichern beim Tippen zieht nach `app/qml/shell/`, damit alle Seiten es benutzen können.

**Aufwand:** mittel. **Risiko:** mittel. Tippen, Entfernung und Herkunft der Werte sind getestet (`app/tests/tst_typing.qml`, `app/tests/tst_distance.qml`, `app/tests/tst_origin.qml`). Abstände und Höhen muss man ansehen.

**Beleg:** `app/qml/vfx/TextCell.qml:44`, `:56`, `:72`; `app/qml/vfx/NumberCell.qml:55`, `:70`, `:102`; `app/qml/vfx/DistanceCell.qml:82`, `:97`, `:122`; `app/qml/vfx/TimeCell.qml:60`, `:72`, `:133`; Speichern beim Tippen `app/qml/vfx/SaveWhileTyping.qml:39`, `app/qml/shell/SettingsPage.qml:114`, `app/qml/licht/HomePage.qml:128`.

### 9. Zwei Stücke Code werden nicht mehr oder bald nicht mehr gebraucht
- Ein Aufruf setzt die Uhrzeit eines Splats auf „jetzt“. Keine Seite benutzt ihn; nur ein Test ruft ihn auf.
- Der einmalige Umzug vom alten gemeinsamen Konto zum Konto je Projekt läuft bei jedem Start mit, und der erste Abgleich wartet auf ihn. Er hat ein eigenes Stück in der Oberfläche, Aufrufe in der Brücke und Code in der Sitzung. Es gibt noch keine veröffentlichte Version; gebraucht wird er nur auf Geräten, die die alte Fassung hatten.

**Was es kostet:** Jede Änderung am Start, am Schlüsselspeicher oder am Konto muss den Umzug mitdenken und mittesten.

**Vorschlag:** Den unbenutzten Aufruf gleich entfernen. Den Umzug entfernen, sobald bestätigt ist, dass er auf allen eigenen Geräten gelaufen ist.

**Aufwand:** klein. **Risiko:** gering. Läuft ein Gerät noch mit dem alten Konto, muss man sich dort einmal neu anmelden.

**Beleg:** unbenutzt `crates/bridge/src/vfx.rs:204`, `crates/bridge/src/vfx/commands.rs:151`, `crates/services/src/vfx/edit.rs:341`; Umzug `app/qml/shell/AccountMover.qml`, `app/qml/Main.qml:295`, `crates/bridge/src/shell/account.rs:43`, `crates/services/src/account.rs:311`, `:340`, `:360`.

## Seit dem letzten Audit
- **Behoben:**
  - **1 (Antwort des Schlüsselspeichers viermal übersetzt):** Ein gemeinsames Stück holt das Passwort und nennt die Meldung. „Tag abschließen“ zeigt jetzt die richtige Ursache (#134).
  - **2 (Regel des Tagesabschlusses in der Oberfläche):** Die Sitzung lehnt ohne ZIP und Sicherung ab (#129). Den Abgleich starten die Seiten über eine Funktion der Hülle (#134).
  - **3 (Zeittext an sechs Stellen):** Die Sitzung liefert den fertigen Text (#128, #132).
  - **4 (Filter- und Objektivliste doppelt):** Beide benutzen eine gemeinsame Liste (#127).
  - **5 (Abgleich liest Gerätedateien des Moduls selbst):** Das Lesen liegt beim VFX-Modul (#136).
  - **6 (zwei Wege, Seiten zu öffnen):** Alle Seiten öffnen über den Zwischenspeicher (#133, #134).
  - **7 (zwei Klappe-Stände):** Alle Klappe-Bausteine kommen aus einem Stand (#125).
  - **8 (`ARCHITECTURE.md` kannte nur eine Plattform-Klasse):** Sie nennt jetzt alle (#126, ergänzt mit dem Lichtmodul #151).
- **Offen:** Kein Fund vom 07.12. ist offen.
- **Reste aus früheren Audits, weiter offen:**
  - Kontoprüfung und Ordnerliste wiederholen in der Brücke denselben Aufbau der Verbindung (`crates/bridge/src/shell/account.rs`, `check_account` und `list_folders`).
  - Die Art eines gelöschten Eintrags liest weiter die Brücke (`crates/bridge/src/call.rs`, `kind_name`).
  - Das Thema hat eine eigene Lesefunktion (`crates/services/src/prefs.rs:28`).
- **`ARCHITECTURE.md`:** Bausteine und Schichten stimmen mit dem Code überein, bis auf die Lichtregeln in Fund 3. Zwei Dateien verweisen auf einen Abschnitt „Sync with Klappe“, den es dort nicht gibt; gemeint ist der Punkt „Sync“ unter „Layers“ (`crates/services/src/sync.rs:1`, `crates/services/src/klappe.rs:2`).
- **Abgelehnt:** In `AUDIT.md` und den dazu gelesenen PRs steht keine Ablehnung.

## Nicht geprüft
- Verhalten am Telefon, also auch nicht, ob der Umzug des alten Kontos (Fund 9) dort schon gelaufen ist.
- Testläufe: Die Angaben zu den Tests stammen aus dem Lesen, nicht aus einem eigenen Lauf.
- Nur überflogen oder stichprobenweise gesucht, nicht ganz gelesen: Tests, Skripte (`scripts/qactl.py`, `scripts/qa-session.sh`), CI und einige kleine VFX-Seiten.
