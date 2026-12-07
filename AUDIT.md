# Code-Audit Klappe Companion, 07.12.2026, Stand 61cc0ba

## Urteil
Das Repo ist wartbar und so gut wie beim letzten Audit. Sechs der sieben Funde vom 06.12. sind behoben. Die große Datei mit allen Ansichten ist auf sechs Dateien verteilt. Keine Datei liegt mehr in der Nähe der Größengrenze.

Seitdem sind über 60 neue Quelldateien dazugekommen: Tagesabschluss, Fotos, Sprachnotizen, Gerätenamen und Abgleichsstand. Dabei sind neue Kopien entstanden. Die Antwort des Schlüsselspeichers, der einzige offene Fund vom letzten Mal, wird jetzt an vier Stellen statt an drei in eine Meldung übersetzt, und die vierte weicht schon ab. Eine Regel des Tagesabschlusses liegt in der Oberfläche. Die längste Funktion steht knapp unter der Grenze für Verzweigungen.

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 157 | 218 |
| Einträge in der Bestandsliste | 0 | 0 |
| größte Datei (Zeilen) | 786 (`crates/services/src/vfx/show.rs`) | 712 (ein Test, `crates/services/src/tests/views.rs`); außerhalb der Tests 589 (`app/qml/vfx/TakePane.qml`) |
| längste Funktion (Zeilen) | 54 (`kind_view`) | 69 (`take_sync` in `crates/services/src/sync.rs`, Verzweigungszahl 14 bei einer Grenze von 15) |

## Funde

### 1. Die Antwort des Schlüsselspeichers wird an vier Stellen übersetzt, und die vierte meldet sie schon anders
Drei Stellen holen das Passwort selbst aus dem Schlüsselspeicher, vier übersetzen die Antwort selbst in eine Meldung:
- der Abgleich beim Start in `Main.qml`,
- die Kontoseite,
- die Ordnerauswahl,
- neu die Seite „Tag abschließen“ (sie holt kein Passwort, wertet aber die Antwort zum Abgleich beim Start aus).

Die ersten drei unterscheiden „kein Passwort gespeichert“ von „Schlüsselspeicher gestört“. Die Seite „Tag abschließen“ meldet beides als „kein Passwort“. Bei einem gestörten Speicher liest man dort also eine falsche Ursache.

**Was es kostet:** Jede neue Antwort des Schlüsselspeichers und jede neue Seite, die den Server braucht, muss an allen Stellen gleich nachgezogen werden. Die Abweichung zeigt, dass das schon jetzt nicht gelingt.

**Vorschlag:** Ein gemeinsames Stück in `app/qml/shell/` holt das Passwort und meldet entweder das Passwort oder den Schlüssel der Meldung. Die drei holenden Stellen benutzen es, und „Tag abschließen“ übernimmt dessen Meldung.

**Aufwand:** klein. **Risiko:** Für alle vier gibt es Seitentests mit dem Schlüsselspeicher-Double (`tst_start_sync.qml`, `tst_account.qml`, `tst_folder.qml`, `tst_close_day.qml`).

**Beleg:** `app/qml/Main.qml:202`, `app/qml/Main.qml:228`, `app/qml/Main.qml:236`, `app/qml/shell/AccountPage.qml:109`, `app/qml/shell/AccountPage.qml:193`, `app/qml/shell/FolderPage.qml:43`, `app/qml/shell/FolderPage.qml:65`, `app/qml/vfx/ClosePage.qml:207`, `app/qml/vfx/ClosePage.qml:211`.

### 2. Wann ein Drehtag als abgeschlossen gilt, entscheidet die Seite, nicht die Sitzung
Laut LF-76 bekommt ein Tag die Marke „abgeschlossen“ nur, wenn ZIP und Sicherung da sind. Diese Prüfung steht auf der Seite „Tag abschließen“. Die Sitzung setzt die Marke bei jedem Aufruf, ohne etwas zu prüfen.

Außerdem startet die Seite den Abgleich, indem sie eine Funktion des Hauptfensters (`syncNow` in `Main.qml`) direkt aufruft. Das tut auch die Anzeige des Abgleichsstands. Laut `ARCHITECTURE.md` hält die Oberfläche keine Regel, und eine Modulseite erreicht die Hülle nur über den Eintrag in der Modulliste.

**Was es kostet:** Ein zweiter Weg zum Tagesabschluss, etwa ein Knopf in der Tagesliste, muss die Regel kopieren, sonst entsteht eine Marke ohne ZIP und Sicherung. Wird `syncNow` umbenannt oder verlegt, brechen zwei Stellen außerhalb von `Main.qml`, ohne dass ein Fehler beim Bauen erscheint.

**Vorschlag:** Die Sitzung bekommt die beiden Dateipfade beim Markieren und lehnt ab, wenn einer fehlt. Den Abgleich startet die Seite über eine Funktion der Hülle, die zum Beispiel neben `ShellPage.push` steht.

**Aufwand:** klein. **Risiko:** Die Sitzung ist getestet (`tests/close.rs`), die Seite auch (`tst_close_day.qml`, prüft „nicht markiert“).

**Beleg:** `app/qml/vfx/ClosePage.qml:142`, `app/qml/vfx/ClosePage.qml:147`, `crates/services/src/vfx/close.rs:99`, `app/qml/vfx/ClosePage.qml:109`, `app/qml/vfx/ClosePage.qml:191`, `app/qml/shell/SyncStatus.qml:51`, `app/qml/Main.qml:193`.

### 3. Wie ein Zeitpunkt als Text aussieht, steht zweimal in der Sitzung und viermal auf den Seiten
Gemeint ist ein Text wie „21:40“, oder „3.12. 21:40“, wenn es nicht heute war.

In der Sitzung bauen ihn zwei Funktionen Zeile für Zeile gleich, mit derselben Konstante je einmal: eine für den Abgleichsstand und „wer hat geändert“, eine für den Tagesabschluss.

Daneben schneiden vier Seiten Datum und Uhrzeit selbst aus dem Zeitstempel: die Take-Seite, „Alle Takes“, die Foto- und Notizleiste und der Papierkorb. Sie rechnen dabei nicht in die Ortszeit des Geräts um. Der Papierkorb zeigt das Datum sogar als „2026-12-03“ statt „3.12.“.

**Was es kostet:** Eine Änderung an der Zeitanzeige, etwa „gestern“ oder eine andere Reihenfolge im Englischen, muss an sechs Stellen gleich gemacht werden. Schon heute sieht derselbe Zeitpunkt je nach Seite verschieden aus.

**Vorschlag:** Den Tagesabschluss auf die vorhandene Funktion `when_stamp` umstellen. Die Seiten bekommen den fertigen Text von der Sitzung, wie es bei den Werttexten seit Audit-Fund 7 schon geschieht.

**Aufwand:** klein für die Sitzung, klein bis mittel für die Seiten. **Risiko:** Der Text des Abgleichsstands ist getestet, auch mit Datum (`tests/sync_status.rs:71`). Für den Tagesabschluss fehlt ein Test mit Datum an einem anderen Tag; er gehört zuerst dazu.

**Beleg:** `crates/services/src/sync_status.rs:25`, `crates/services/src/sync_status.rs:149`, `crates/services/src/vfx/close.rs:22`, `crates/services/src/vfx/close.rs:156`, `app/qml/shell/data.js:51`, `app/qml/vfx/TakePane.qml:352`, `app/qml/vfx/TakeListPage.qml:72`, `app/qml/vfx/MediaStrip.qml:124`, `app/qml/shell/TrashPage.qml:28`.

### 4. Filterliste und Objektivliste sind fast dieselbe Datei und lesen neu, ohne das gemeinsame Stück zu nutzen
Die beiden Listen unterscheiden sich nur im Namen der Daten, im Dialog zum Anlegen und in einer Zeile Text je Eintrag. Beide lesen ihre Daten bei jeder Änderung und bei jedem Sprachwechsel sofort neu. Das gemeinsame Stück `Reread` aus dem letzten Audit benutzen sie nicht. Es wartet, solange eine Seite verdeckt ist. Die Objektivliste steckt in der Vorlagenseite und liest deshalb auch dann neu, wenn die Seite verdeckt ist.

**Was es kostet:** Eine Änderung an der Liste muss in beiden Dateien gleich gemacht werden, etwa Sortieren, Löschen per Wischen oder ein leerer Zustand mit Knopf. Ändert sich, wann Seiten neu lesen, erreicht es diese zwei nicht.

**Vorschlag:** Eine gemeinsame Liste, der man Daten, Ziel-Seite und Zeilentext gibt, und darin `Reread`.

**Aufwand:** klein. **Risiko:** Für keine der beiden Listen gibt es einen Seitentest; einer gehört zuerst dazu.

**Beleg:** `app/qml/vfx/FilterList.qml:16`, `app/qml/vfx/FilterList.qml:27`, `app/qml/vfx/FilterList.qml:33`, `app/qml/vfx/LensList.qml:16`, `app/qml/vfx/LensList.qml:27`, `app/qml/vfx/LensList.qml:33`, `app/qml/vfx/TemplatePage.qml:90`, `app/qml/shell/Reread.qml:28`.

### 5. Der mittlere Schritt des Abgleichs ist die längste Funktion und knapp an der Grenze
Die Funktion, die nach dem Herunterladen alles übernimmt, macht fünf Dinge nacheinander:
- Klappe-Kopie behalten,
- Gerätenamen übernehmen,
- die Gerätedateien des VFX-Moduls einzeln lesen und zählen,
- zusammenführen,
- die eigene Datei und den Medienschritt vorbereiten.

Sie hat 69 Zeilen und die Verzweigungszahl 14; die Prüfung erlaubt 15. Das Lesen und Zählen der Gerätedateien ist der Anteil des Moduls. Er steht hier im Ablauf der Hülle statt in `vfx/sync.rs`, wo die anderen Teile des Modulanteils liegen.

**Was es kostet:** Die nächste Bedingung im Abgleich, etwa ein zweites Modul oder ein neuer Grund, die eigene Datei nicht hochzuladen, bricht die Grenze. Dann muss im selben PR umgebaut werden.

**Vorschlag:** Das Lesen und Zählen der Gerätedateien als eine Funktion nach `vfx/sync.rs` verschieben, die Datensätze, Zahl der Geräte, Abgelehnte und „eigene Datei lesbar“ zurückgibt. Nur verschieben, nichts umschreiben.

**Aufwand:** klein. **Risiko:** gering; der Abgleich ist breit getestet (`tests/sync.rs`, `tests/devices.rs`, `tests/sync_media.rs`).

**Beleg:** `crates/services/src/sync.rs:211`, `crates/services/src/sync.rs:234` bis `:249`, `crates/services/src/vfx/sync.rs:128`.

### 6. Seiten werden auf zwei Wegen geöffnet
Die Seitenbasis hat `push`, das den Ordner des Moduls findet und vorbereitete Seiten aus dem Zwischenspeicher nimmt. An zehn Stellen öffnen Seiten und Bausteine eine Seite dagegen direkt am Seitenstapel vorbei, darunter „Tag abschließen“, die Kamera, „Alle Takes“, die Tagesseite und Filter- und Objektivseiten. Eine Einstellungsseite des Moduls baut den Pfad mit `"vfx/"` sogar selbst nach.

**Was es kostet:** Eine Änderung daran, wie Seiten geöffnet werden, erreicht diese zehn Stellen nicht. Das betrifft zum Beispiel eine Seite, die vorbereitet werden soll, damit sie schnell erscheint (NF-08), oder einen Hinweis auf vorgeladenen Seiten wie in #119.

**Vorschlag:** Bausteine ohne eigene Seite reichen das Öffnen an die Seite weiter, die sie enthält. Alle Stellen benutzen `push`.

**Aufwand:** klein. **Risiko:** Seitentests zum Öffnen sind vorhanden (`tst_push.qml`, `tst_back.qml`), aber nicht für jede der zehn Stellen.

**Beleg:** `app/qml/shell/ShellPage.qml:64`, `app/qml/vfx/ExportPane.qml:143`, `app/qml/vfx/MediaStrip.qml:67`, `app/qml/vfx/StartPage.qml:134`, `app/qml/vfx/StartPage.qml:199`, `app/qml/vfx/FilterCell.qml:113`, `app/qml/vfx/FilterList.qml:45`, `app/qml/vfx/LensList.qml:41`, `app/qml/shell/SyncStatus.qml:48`, `app/qml/vfx/ProjectSettings.qml:27`.

### 7. Klappe ist in zwei verschiedenen Ständen eingebunden
Das Datenblatt und der Projektspeicher kommen aus einem Stand von Klappe, der WebDAV-Baustein aus einem anderen. Heute ist das harmlos, weil der WebDAV-Baustein keinen anderen Klappe-Baustein benutzt.

**Was es kostet:** Wer Klappe nachzieht, muss wissen, welcher Stand für welchen Baustein gilt. Benutzt der WebDAV-Baustein später einen anderen Klappe-Baustein, wird dieser doppelt gebaut, in zwei Fassungen.

**Vorschlag:** Beim nächsten Nachziehen alle Klappe-Bausteine auf denselben Stand setzen.

**Aufwand:** klein. **Risiko:** gering; der Build und die Tests der Sitzung zeigen jeden Bruch.

**Beleg:** `Cargo.toml:16`, `Cargo.toml:18`, `Cargo.toml:20`.

### 8. `ARCHITECTURE.md` widerspricht sich bei der Plattform
Im selben Satz steht, die Plattform sei „eine C++-Klasse, Android-Teile in derselben Datei“. Kurz darauf steht, Kamera und Mikrofon seien eine eigene Klasse in eigenen Dateien (`Capture`). Der Code hat zwei Klassen.

**Was es kostet:** Wer etwas Neues fürs Gerät baut, etwa einen Sensor, weiß nicht, ob es in die eine Klasse gehört oder eine eigene bekommt.

**Vorschlag:** Den Satz auf zwei Klassen umschreiben und sagen, wann etwas eine eigene bekommt.

**Aufwand:** klein. **Risiko:** keines.

**Beleg:** `ARCHITECTURE.md:26`, `app/platform/platform.h:11`, `app/platform/capture.h:28`.

## Seit dem letzten Audit
- **Behoben:**
  - **1 (Änderung eines Takes an zwei Stellen gezählt):** Die Take-Seite zeigt nur noch die Zahl, die die Sitzung liefert (#98).
  - **2 (Datei mit allen Ansichten an der Grenze):** Sie ist auf `show/rows.rs`, `show/day.rs`, `show/template.rs`, `show/shots.rs`, `show/changes.rs` und `show/who.rs` verteilt. `show.rs` hat noch 30 Zeilen (#92).
  - **4 (Vorschlagsleiste von Hand angeschlossen):** Die Mechanik steht an einer Stelle. Tagesseite und Splat-Seite zeigen Vorschläge (#94).
  - **5 (Neu-Lesen dreimal):** Das gemeinsame Stück `Reread` gibt es (#93). Die Startseite steht als bekannte Abweichung in `ARCHITECTURE.md`. Filter- und Objektivliste sind neu dazugekommen und benutzen `Reread` nicht (Fund 4).
  - **6 (Antworten je Feldart unvollständig):** Einheit und Auswahlwerte sind vollständig aufgezählt (#90).
  - **7 (Werttexte auf Seite und in Sitzung):** Die Sitzung liefert die Texte der Werte (#99). Für Zeitpunkte gilt das noch nicht (Fund 3).
- **Offen:**
  - **3 (Passwort an mehreren Stellen geholt):** nicht angegangen. Mit dem Tagesabschluss ist eine vierte Kopie der Übersetzung der Antwort dazugekommen (Fund 1).
- **Reste aus früheren Audits, weiter offen:**
  - Kontoprüfung und Ordnerliste wiederholen in der Brücke denselben Aufbau der Verbindung (`crates/bridge/src/shell/account.rs:42`, `:73`).
  - Die Art eines gelöschten Eintrags liest weiter die Brücke (`crates/bridge/src/call.rs:78`).
  - Das Thema hat eine eigene Lesefunktion (`crates/services/src/prefs.rs:28`).
- **Abgelehnt:** Kein Fund wurde abgelehnt.
