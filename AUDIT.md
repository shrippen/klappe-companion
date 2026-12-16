# Code-Audit Klappe Companion, 15.12.2026, Stand 9259e77

## Urteil
Das Repo ist wartbar und etwas besser aufgestellt als beim letzten Audit. Alle neun Funde vom 11.12. sind behoben, die Strukturprüfung meldet keinen Verstoß, und keine Quelldatei außerhalb der Tests ist noch nahe an der Größengrenze, obwohl gut hundert Dateien dazugekommen sind.

Schlechter geworden ist die Trennung der Module: Der Sucher ist nach dem Vorbild von Licht entstanden. Er hat dabei Code kopiert und benutzt Teile von Licht mit.

Vor dem ersten Release zählen die Funde 1 bis 4, weil sie gespeicherte Dateien betreffen. Danach braucht jede solche Änderung eine Umwandlung der Daten auf den Telefonen. Bei Fund 6 und 8 genügt vorher eine Entscheidung.

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 275 | 388 |
| Einträge in der Bestandsliste | 0 | 0 |
| größte Datei (Zeilen) | 793 (`app/platform/fixed_camera.cpp`) | 783 (`crates/services/src/tests/pages.rs`, ein Test); außerhalb der Tests 708 (`app/qml/vfx/TakePane.qml`) |
| längste Funktion (Zeilen) | 57 (`start_nextcloud_login`) | 64 (ein Test in `crates/services/src/tests/light.rs`); außerhalb der Tests 59 (`take_sync` in `crates/services/src/sync.rs`) |

## Funde

### 1. Der Code liest noch Zwischenstände, die nie veröffentlicht wurden

Behoben: #205

An vier Stellen versteht die App Dateien aus der Entwicklungszeit:
- Ansichtseinstellungen von Licht aus der Zeit vor den zwei Betriebsarten.
- Messungen, deren Bild nur das Foto zeigt. Dafür gibt es eine Kennzeichnung, die heute immer dasselbe sagt wie „hat ein Bild“, und eine eigene Darstellung auf der Seite der Messung.
- Tagesabschlüsse ohne Angabe, ob geteilt wurde.
- Abgleichsvermerke ohne Zahl der Mediendateien.

**Was es kostet:** Nach dem Release lässt sich nicht mehr unterscheiden, welche alte Form es draußen wirklich gibt. Jede Änderung an der Seite der Messung muss zwei Darstellungen mitnehmen.

**Vorschlag:** Die vier Lesewege samt ihren Tests vor dem Release entfernen; die Farbtafel für Messungen ganz ohne Bild bleibt.

**Aufwand:** klein.

**Risiko:** gering, Tests sind vorhanden. Auf deinem eigenen Telefon sehen ältere Messungen danach anders aus, und ältere Einträge müssen einmal umgewandelt oder verworfen werden.

**Beleg:** `crates/licht/src/look.rs:150` (`mended`), `crates/licht/src/book.rs:100` und `:170`, `crates/services/src/licht/show.rs:160`, `app/qml/licht/MeasurementPage.qml:9`, `:63`, `:88`, `:120`, `crates/services/src/vfx/close.rs:42` und `:181`, `crates/services/src/sync_status.rs:54`, `crates/services/src/tests/sync_status.rs:183`

### 2. Eine leere Checkliste wird als „Standardliste“ gespeichert

Behoben: #206

Zu jeder festgehaltenen Wand speichert Licht die Checkliste, die damals galt. Gilt die Standardliste, speichert die App stattdessen eine leere Liste. Du kannst in einem Projekt aber auch alle Punkte löschen. Dann zeigt die festgehaltene Wand später die Standardpunkte, obwohl es damals keine gab.

**Was es kostet:** Wer die Standardliste später ändert, ändert damit rückwirkend alle alten Messungen. Nach dem Release lässt sich das an den vorhandenen Dateien nicht mehr reparieren, weil die Angabe fehlt.

**Vorschlag:** Zu jeder Messung immer die vollständige Liste speichern, auch die Standardliste.

**Aufwand:** klein.

**Risiko:** gering, Checklisten und Messungen haben Tests.

**Beleg:** `crates/licht/src/book.rs:87` und `:230`, `crates/services/src/licht/show.rs:193`, `crates/licht/src/book/checks.rs:75` (`remove_check` ohne Untergrenze)

### 3. Die Datei für App-Einstellungen enthält auch Projekt- und Telefonwerte

Behoben: #207

In derselben Datei stehen drei Arten von Werten:
- die Wahl für die App, also Thema, Sprache und zuletzt benutzte Projekte;
- alle Einstellungen des Suchers je Projekt;
- die Korrektur der Brennweite, die nur für die Linse dieses einen Telefons gilt.

Die Dateien, die am Gerät bleiben sollen, sind von Androids Sicherung und Geräteumzug ausgenommen, diese nicht. Ein neues Telefon kann also die Linsenkorrektur des alten übernehmen. Ist ein einziger Wert unlesbar, beginnt außerdem die ganze Datei leer, und das nächste Speichern überschreibt sie. Licht schützt seine Einstellungen davor, der Sucher nicht.

**Was es kostet:** Jede neue Einstellung des Suchers kann Thema, Sprache und Projektwahl mitreißen. Eine Trennung nach dem Release braucht eine Umwandlung.

**Vorschlag:** Die Linsenkorrektur in eine eigene Datei legen, die am Gerät bleibt, und die Sucher-Einstellungen in eine eigene Datei des Suchers mit demselben Schutz wie bei Licht.

**Aufwand:** mittel.

**Risiko:** gering bis mittel. Die Einstellungen des Suchers sind getestet, der Umzug auf ein neues Telefon nicht.

**Beleg:** `crates/services/src/prefs.rs:54` und `:56`, `crates/services/src/session.rs:355` (`load_or_default`), `crates/licht/src/book.rs:161` (Schutz bei Licht), `app/android/res/xml/data_extraction_rules.xml:16` bis `:41`

### 4. Zehn gespeicherte Dateien haben keine Versionsnummer, und ihre Namen sind leicht zu verwechseln

Behoben: #207

Projekte, Lichtdaten, Sucherbilder und die Dateien auf dem Server tragen eine Versionsnummer. Zehn kleinere Dateien auf dem Telefon tragen keine: Einstellungen, Konten, Verknüpfungen mit Klappe, Abgleich, Tagesabschluss, Papierkorb, Medien auf dem Server und drei Dateien über Geräte.

Diese drei heißen `device`, `geraet` und `geraete`. Sie enthalten die Kennung dieses Telefons, seinen Namen und die Namen der anderen. Auch sonst sind die Dateinamen teils deutsch, teils englisch.

**Was es kostet:** Ohne Versionsnummer muss eine spätere Fassung raten, welche Form vor ihr liegt. Nach dem Release ist auch jedes Umbenennen eine Umwandlung. Die Namen stehen zusätzlich in den zwei Android-Listen, und der Test dazu kennt Papierkorb und Medienliste nicht.

**Vorschlag:** Vor dem Release allen zehn Dateien über eine gemeinsame Stelle eine Versionsnummer geben, die drei Gerätedateien eindeutig benennen und den Test auf die ganze Liste erweitern.

**Aufwand:** mittel.

**Risiko:** mittel. Das Lesen der Dateien ist getestet. Deine vorhandenen Daten müssen einmal umgezogen werden, vor allem die Gerätekennung, weil der Abgleich an ihr hängt.

**Beleg:** `crates/services/src/session.rs:30`, `crates/services/src/devices.rs:21` und `:23`, `crates/services/src/prefs.rs:16`, `crates/services/src/account.rs:22`, `crates/services/src/klappe.rs:23`, `crates/services/src/sync_status.rs:25`, `crates/services/src/vfx/close.rs:24`, `crates/services/src/trash.rs:36`, `crates/services/src/sync_media.rs:92`, `crates/services/src/tests/sync_status.rs:205`

### 5. Der Sucher bietet die Angabe „Position“ an, die nie etwas zeigt

Behoben: #208, #209, #212

In den Einstellungen des Suchers lässt sich „Position“ für die Zeile unter dem Bild einschalten. Die Seite gibt aber nie eine Position weiter. Der Weg dahinter ist ganz gebaut, von der Übergabe bis zu den Texten für die Himmelsrichtungen.

Daneben gibt es kleinere Reste:
- Vier Werte werden berechnet, aber von keiner Seite gelesen.
- Licht und Sucher haben eine Meldung „gelöscht“, die sie nie senden.

**Was es kostet:** Wer den Sucher ändert, pflegt einen Weg mit, den niemand benutzt. Du siehst einen Schalter ohne Wirkung.

**Vorschlag:** Entscheiden, ob der Sucher die Position bekommt. Wenn nicht zum ersten Release, den Schalter und den Weg dahinter entfernen, die ungelesenen Werte in jedem Fall.

**Aufwand:** klein (entfernen) oder mittel (die Position wirklich holen).

**Risiko:** gering, die Zeile unter dem Bild ist getestet. Das Dateiformat muss sich nicht ändern, die Position darf dort fehlen.

**Beleg:** `app/qml/sucher/FinderPage.qml:235` und `:257`, `app/qml/sucher/FootChoice.qml:36`, `crates/services/src/sucher/foot.rs:156` und `:169`; ungelesen: `crates/services/src/licht/show.rs:85`, `crates/services/src/vfx/views.rs:147`, `:262`, `:263`; nie gesendet: `crates/bridge/src/light.rs:47`, `crates/bridge/src/sucher.rs:48`

### 6. LUTs und Rahmen gehören dem Projekt, heißen aber überall „Licht“

Behoben: #211

Der Sucher benutzt die LUTs und Rahmen eines Projekts genauso wie Licht. Gespeichert sind sie trotzdem unter dem Namen von Licht, auf dem Telefon und im Ordner auf dem Server. `ARCHITECTURE.md` nennt das als bekannte Abweichung.

Nicht genannt ist dort, dass drei Dateien des Suchers auch Oberflächenteile aus dem Ordner von Licht einbinden. Laut `ARCHITECTURE.md` liegt Gemeinsames in der Hülle, also dem Teil, den sich alle Module teilen.

**Was es kostet:** Eine Änderung an der Ansichtswahl von Licht kann den Sucher brechen, ohne dass man es dem Ordner ansieht. Ein neuer Name für den Serverordner betrifft nach dem Release jedes Telefon, jeden Server und die Formatbeschreibung in Klappe.

**Vorschlag:** Vor dem Release entscheiden, ob der Ordner auf dem Server einen neutralen Namen bekommt oder „licht“ auf Dauer bleibt. Die gemeinsamen Oberflächenteile danach in die Hülle verschieben.

**Aufwand:** mittel für den Namen, weil Klappe mitziehen muss; mittel für die Oberflächenteile.

**Risiko:** mittel beim Namen, weil der Abgleich betroffen ist. Gering bei den Oberflächenteilen, weil beide Module Oberflächentests haben.

**Beleg:** `crates/services/src/licht/material.rs:18`, `crates/services/src/licht/sync.rs:2`, `app/qml/sucher/FinderPage.qml:7`, `app/qml/sucher/FinderSettings.qml:5`, `app/qml/sucher/FormatChoice.qml:3`, `ARCHITECTURE.md`, Abschnitt „Known deviations“

### 7. Licht und Sucher verwalten ihre Projektdateien mit zwei Kopien desselben Codes

Behoben: #210

Lesen, Ändern, Speichern und Zusammenlegen der Projektdatei ist für beide Module fast gleich geschrieben. Die Kopien weichen schon voneinander ab: Licht sorgt dafür, dass eine Änderung auch bei nachgehender Uhr als die neuere gilt, der Sucher nicht. Heute bleibt das ohne Folge, weil der Sucher noch nicht abgleicht.

Auch „ein Bild aus dem Übergabeordner behalten“ ist fünfmal gebaut: Datei kopieren, Eintrag speichern, Übergabedatei löschen.

**Was es kostet:** Der nächste Schritt, der Abgleich des Suchers, baut auf der Kopie ohne diesen Schutz auf. Jedes weitere Modul brächte die nächste Kopie.

**Vorschlag:** Vor dem Abgleich des Suchers eine gemeinsame Stelle für Projektdateien eines Moduls bauen, mit dem Schutz von Licht, und eine für das Behalten eines Bildes.

**Aufwand:** mittel.

**Risiko:** gering. Speichern und Zusammenlegen haben in beiden Modulen Tests; für die nachgehende Uhr beim Sucher braucht es einen neuen.

**Beleg:** `crates/services/src/licht/material.rs:35`, `:48`, `:102`, `:114` gegen `crates/services/src/sucher/mod.rs:93`, `:101`, `:113`, `:121`; Bild behalten: `crates/services/src/licht/mod.rs:148`, `crates/services/src/licht/picture.rs:137`, `crates/services/src/licht/lut.rs:53`, `crates/services/src/sucher/mod.rs:138`, `crates/services/src/vfx/media.rs:45`

### 8. Name und Zustand eines Projekts stecken noch im VFX-Datenblatt

Behoben: #213

Ein Projekt gilt inzwischen für alle Module. Sein Name, seine Löschung und sein Zusammenlegen sind aber weiter Teil des VFX-Datenblatts. `ARCHITECTURE.md` erlaubt das nur, bis ein zweites Modul festgelegt ist, und das ist mit Licht und Sucher eingetreten. Aus demselben Grund enthalten Sicherung und Papierkorb nur VFX-Daten.

**Was es kostet:** Sicherung, Papierkorb und Abgleich des Suchers müssen um das Datenblatt herumgebaut werden. Nach dem Release muss ein Umzug die Projektdateien auf allen Telefonen umwandeln und mit Klappe abgestimmt sein.

**Vorschlag:** Vor dem Release entscheiden: jetzt herauslösen, oder bewusst dabei bleiben und `ARCHITECTURE.md` entsprechend ändern.

**Aufwand:** groß beim Herauslösen, klein beim Festschreiben.

**Risiko:** hoch beim Herauslösen. Es gibt viele Tests, aber Klappe liest dasselbe Format.

**Beleg:** `ARCHITECTURE.md:222`, `crates/services/src/session.rs:277` (`change_stored`), `crates/services/src/copy.rs`, `crates/services/src/vfx/contents.rs` (`backup_contents`), `crates/services/src/trash.rs`

### 9. Die Kameras von Licht und Sucher sind zweimal gebaut

Behoben: #214, #215

Die beiden Kameraseiten wiederholen dieselben Abläufe: kurze Meldungen, Belichtung von Hand, Warten auf das gespeicherte Bild und den Weg in die Einstellungen. Darunter gibt es auch zwei getrennte Ansteuerungen der Android-Kamera mit demselben Grundablauf: öffnen, verbinden, Bilder holen, schließen.

**Was es kostet:** Die Belichtung von Hand musste in beide Seiten eingebaut werden. Einen Fehler, der nur an einem bestimmten Telefon auftritt, muss man in beiden Ansteuerungen suchen und beheben.

**Vorschlag:** Zuerst nur die gemeinsamen Abläufe der beiden Seiten in einen Baustein der Hülle legen. Die Ansteuerung erst zusammenführen, wenn sie ohnehin geändert wird, nicht kurz vor dem Release.

**Aufwand:** mittel für die Seiten, groß für die Ansteuerung.

**Risiko:** gering bei den Seiten, dafür gibt es Oberflächentests. Hoch bei der Ansteuerung: Für sie gibt es keine automatischen Tests, nur Versuche am Telefon.

**Beleg:** `app/qml/licht/MeasurePage.qml:165`, `:173`, `:196`, `:353`, `:469` gegen `app/qml/sucher/FinderPage.qml:100`, `:182`, `:190`, `:277`, `:461`; `app/platform/camera_device.cpp:156`, `:166`, `:226` gegen `app/platform/finder_device_android.cpp:272`, `:282`, `:328`

## Seit dem letzten Audit
- **Behoben:** alle neun Funde vom 11.12. In der alten `AUDIT.md` war das nicht vermerkt.
  - **1 (zwei Wege, ein Projekt umzubenennen):** #163.
  - **2 (Kamerasteuerung der Lichtmessung):** aufgeteilt, die Datei hat jetzt 384 statt 793 Zeilen (#168).
  - **3 (Lichtregeln auf drei Bausteine verteilt):** #162.
  - **4 (Merkdateien siebenmal gelesen):** eine gemeinsame Funktion (#160).
  - **5 (Projekt oder Drehtag öffnen viermal gebaut):** #167.
  - **6 (Meldung mit „Rückgängig“ viermal gebaut):** #166.
  - **7 (Kontoseite zu groß):** in drei Dateien geteilt (#161).
  - **8 (Eingabefelder je Feldart neu gebaut):** gemeinsamer Rahmen (#165).
  - **9 (nicht mehr gebrauchter Code):** entfernt (#170).
- **Offen:** Kein Fund vom 11.12. ist offen.
- **Reste aus früheren Audits, weiter offen:**
  - Kontoprüfung und Ordnerliste wiederholen denselben Aufbau der Verbindung (`crates/bridge/src/shell/account.rs`).
  - Die Art eines gelöschten Eintrags liest weiter die Brücke (`crates/bridge/src/call.rs`, `kind_name`).
  - Das Thema hat eine eigene Lesefunktion (`crates/services/src/prefs.rs`, `from_name`).
  - Zwei Dateien verweisen auf einen Abschnitt „Sync with Klappe“, den es in `ARCHITECTURE.md` nicht gibt (`crates/services/src/sync.rs:1`, `crates/services/src/klappe.rs:2`).
- **`ARCHITECTURE.md`:** Wo ich die Bausteine mit dem Code verglichen habe, stimmen sie überein, bis auf die Oberflächenteile von Licht im Sucher (Fund 6). Eine genannte Abweichung hat ihre Frist überschritten (Fund 8).
- **Abgelehnt:** Es ist keine Ablehnung vermerkt.

## Nicht geprüft
- Testläufe: Die Angaben zu den Tests stammen aus dem Lesen, nicht aus einem eigenen Lauf. Ausgeführt habe ich nur die Strukturprüfung und Messungen der Datei- und Funktionslängen.
- Verhalten am Telefon, auch nicht der Umzug auf ein neues Gerät (Fund 3). Dass die Datei mitwandern kann, folgt aus den Ausnahmelisten.
- Nur überflogen oder stichprobenweise gelesen: die VFX-Seiten, die Kontoseite, Foto- und Sprachaufnahme, Tests, Skripte, CI und die Planungsunterlagen.
- Klappe selbst gehört nicht zum Audit. Dort liest das Datenblatt noch die Fassungen 4 bis 7. Das ist laut Kommentar Absicht, weil es am Set schon benutzt wird, deshalb ist es hier kein Fund.
