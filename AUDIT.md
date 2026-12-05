# Code-Audit Klappe Companion, 05.12.2026, Stand 967d94c

## Urteil
Das Repo ist wartbar und besser als beim ersten Audit. Alle zehn Funde vom 01.12. wurden in eigenen PRs angegangen. Das VFX-Modul liegt jetzt als `klappe-datenblatt` in Klappe, die Sitzung entscheidet allein über die Sprache, und die Brücke reicht Antworten nur noch durch. Seitdem sind der Abgleich mit Klappe, das WebDAV-Konto und der Fokus als Entfernung hinzugekommen. Dabei sind wieder Regeln in die Sitzung und auf die Seiten gerutscht. Der Abgleich ist über Seite, Brücke und Sitzung verteilt (in `ARCHITECTURE.md` als Abweichung vermerkt). Die größte neue Schwäche liegt in der Oberfläche: Was beim Tippen gespeichert wird und welche Feldarten es gibt, steht dort mehrfach.

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 150 | 131 (weniger, weil das VFX-Modul nach Klappe umgezogen ist) |
| Einträge in der Bestandsliste | 0 | 0 |
| größte Datei (Zeilen) | 781 (`crates/vfx/src/tests/export.rs`) | 657 (`crates/services/src/vfx/show.rs`) |
| längste Funktion (Zeilen) | 62 (`unite` in `crates/vfx/src/joined/fold.rs`) | 62 (Test `a_typed_number_is_a_distance_in_the_project_unit` in `crates/services/src/tests/focus.rs`); außerhalb der Tests 57 (`shot_row` in `crates/services/src/vfx/show.rs`) |

## Funde

### 1. Vier Eingabefelder tragen je eine Kopie des Speicherns beim Tippen
Text, Zahl, Entfernung und Uhrzeit speichern ein halbe Sekunde nach dem letzten Tastendruck und beim Verlassen des Felds. Außerdem merken sie sich, für welchen Take oder Splat getippt wurde, damit ein Tipp auf einen anderen Take den Text nicht dorthin verschiebt. Diese Mechanik steht in allen vier Feldern fast gleich ausgeschrieben: eine Zeitschaltung, das Merken des Besitzers, das Speichern beim Verlassen. Ein Fehler darin kann am Set Eingaben verlieren oder dem falschen Take zuschreiben. Er muss viermal gleich behoben werden, und ein neues Eingabefeld für eine neue Feldart kopiert ihn ein fünftes Mal. Kein Seitentest prüft, dass Getipptes beim Wechsel des Takes beim richtigen Take landet. Vorschlag: Die Mechanik einmal als gemeinsames Eingabefeld bauen, das die vier Felder benutzen. Jedes Feld behält nur das Lesen seines Werts. Aufwand: klein. Risiko: Es fehlen Tests, ein Seitentest für den Wechsel des Takes während des Tippens gehört zuerst dazu.
Beleg: `app/qml/vfx/TextCell.qml:31`, `app/qml/vfx/TextCell.qml:81`, `app/qml/vfx/TextCell.qml:96`, `app/qml/vfx/NumberCell.qml:30`, `app/qml/vfx/NumberCell.qml:105`, `app/qml/vfx/NumberCell.qml:125`, `app/qml/vfx/DistanceCell.qml:37`, `app/qml/vfx/DistanceCell.qml:125`, `app/qml/vfx/DistanceCell.qml:152`, `app/qml/vfx/TimeCell.qml:31`, `app/qml/vfx/TimeCell.qml:138`, `app/qml/vfx/TimeCell.qml:155`.

### 2. Die Oberfläche zählt die Feldarten an fünf Stellen auf
Im Modul gibt es die Liste der Feldarten seit dem letzten Audit nur einmal. Die Seiten zählen sie aber selbst auf:
- die Gruppe auf der Take-Seite;
- welche Arten eine ganze Zeile brauchen;
- welches Eingabefeld zu welcher Art gehört;
- welche Hälfte ein Feldpaar zeigt;
- welche Arten auf der Feldseite Einheit, Vorschläge oder Auswahlwerte haben.

`ARCHITECTURE.md` sieht für eine neue Feldart nur „die Eingabezeile“ in der Oberfläche vor. Vergisst man die Gruppe auf der Take-Seite, erscheint ein Feld der neuen Art dort gar nicht, ohne Fehlermeldung. Die Entfernung musste beim letzten PR an mehreren dieser Stellen ergänzt werden. Vorschlag: Die Sitzung liefert je Feld mit, in welche Gruppe es gehört, ob es eine ganze Zeile braucht und ob es Vorschläge annimmt. Auf den Seiten bleibt nur die Zuordnung von Art zu Eingabefeld. Aufwand: klein. Risiko: Die Sitzung hat Tests für ihre Ansichten, die Seiten dafür keine.
Beleg: `app/qml/vfx/TakePane.qml:28`, `app/qml/vfx/TakePane.qml:49`, `app/qml/vfx/FieldList.qml:28`, `app/qml/vfx/FieldList.qml:29`, `app/qml/vfx/PairCell.qml:17`, `app/qml/vfx/FieldPage.qml:17`, `app/qml/vfx/FieldPage.qml:18`, `app/qml/vfx/FieldPage.qml:19`.

### 3. Neue Regeln stehen wieder außerhalb des Moduls, zwei davon doppelt
Laut `ARCHITECTURE.md` gehört jede Regel in `klappe-datenblatt`. Seit dem letzten Audit sind drei hinzugekommen, die anderswo stehen:
- **Einheit des Fokus.** Ein getippter Fokus wird in der Einheit des Projekts gespeichert. Diese Regel teilen sich die Sitzung und das Entfernungsfeld: Die Sitzung macht aus der Zahl eine Entfernung in der Projekteinheit. Das Feld entscheidet selbst, ob dieselbe Zahl neben einer anderen Einheit als neue Eingabe gilt.
- **Wer Vorschläge annimmt.** „Nur Zahl- und Textfelder bieten Vorschläge an“ steht in der Sitzung und noch einmal auf der Feldseite.
- **Vorgeschlagener Shot.** „Der Shot einer neuen Einstellung ist ‚Bild.Einstellung‘, wenn der Plan ihn hat“ steht zweimal in der Sitzung: einmal für die Anzeige, einmal für das Speichern.

Ändert jemand eine dieser Regeln an einer Stelle, zeigt die Seite das eine und speichert das andere. Die Tests des Moduls decken die Regeln nicht. Vorschlag: Alle drei als Funktionen des Moduls (per PR in Klappe), die Sitzung ruft sie auf, die Seite zeigt das Ergebnis. Den Shot-Vorschlag kann man vorher schon in der Sitzung auf eine Stelle bringen. Aufwand: mittel, je Regel ein PR. Risiko: Die Sitzung hat Tests für Fokus und Shot (`tests/focus.rs`, `tests/klappe.rs`), das Entfernungsfeld hat einen Seitentest.
Beleg: `crates/services/src/vfx/edit.rs:90`, `app/qml/vfx/DistanceCell.qml:51`, `crates/services/src/vfx/show.rs:154`, `app/qml/vfx/FieldPage.qml:18`, `crates/services/src/vfx/show.rs:382`, `crates/services/src/vfx/klappe.rs:100`.

### 4. Die Seiten setzen Textschlüssel selbst zusammen
Für die Art eines gelöschten Eintrags, die Art eines offenen Punkts, die Ebene einer Vorlage, die Einheit des Fokus und die Sprache hängen die Seiten einen Namen aus der Sitzung an einen Schlüssel an, etwa „ui.unit.“ plus „ft“. Andere Ansichten liefern den fertigen Text mit, zum Beispiel die Feldart. Der Test des Katalogs prüft bei solchen Schlüsseln nur den Anfang. Bringt Klappe eine neue Einheit oder eine neue Art gelöschter Dinge, zeigt die Seite den rohen Schlüssel, und kein Test bemerkt es. Die Art eines gelöschten Eintrags wird dabei an zwei Stellen zusammengesetzt. Vorschlag: Die Sitzung liefert neben dem Namen den Text, wie sie es bei der Feldart schon tut. Aufwand: klein. Risiko: Die Sitzung ist getestet, die Seiten zeigen nur an.
Beleg: `app/qml/Main.qml:116`, `app/qml/vfx/TrashPage.qml:27`, `app/qml/vfx/OpenPane.qml:74`, `app/qml/vfx/TemplatePage.qml:77`, `app/qml/vfx/DistanceCell.qml:140`, `app/qml/vfx/SettingsPage.qml:171`, `crates/services/src/tests/catalogue.rs:104`, Gegenbeispiel `crates/services/src/vfx/show.rs:552`.

### 5. „Unter welchem Projekt erscheint ein zusammengeführtes Projekt“ steht viermal
Zusammengeführte Projekte und Tage werden getrennt gespeichert und unter der Kennung des älteren gezeigt. Vier Stellen in der Sitzung rechnen jeweils selbst die gespeicherte Kennung in die gezeigte um: das Nachführen des offenen Projekts, die Verknüpfung mit Klappe und zweimal der Abgleich. Ändert sich, wie zusammengeführte Einträge aufeinander zeigen (etwa über mehrere Stufen), müssen alle vier gleich mitgehen. Sonst lädt der Abgleich eine andere Gruppe hoch, als die Seite zeigt. Vorschlag: Eine Funktion „gezeigte Kennung“ in der Sitzung oder im Modul, die alle vier aufrufen. Aufwand: klein. Risiko: Tests für Zusammenführen und Abgleich vorhanden.
Beleg: `crates/services/src/session.rs:282`, `crates/services/src/klappe.rs:93`, `crates/services/src/vfx/sync.rs:159`, `crates/services/src/vfx/sync.rs:171`.

### 6. Der Abgleich mit Klappe ist über Seite, Brücke und Sitzung verteilt
Laut `ARCHITECTURE.md` ist der Abgleich ein Aufruf der Sitzung. Tatsächlich führt die Brücke fünf Schritte nacheinander aus, abwechselnd im Hintergrund und im Vordergrund. Sie entscheidet selbst, wann die Seiten neu lesen und dass nur ein Abgleich zugleich läuft. Die Kontoprüfung wiederholt denselben Aufbau. Fehler dieser Wege gehen über einen eigenen Weg ins Protokoll, alle anderen über die Fehlermeldung der Brücke. Die Seite speichert vorher Konto und Verknüpfung in zwei eigenen Befehlen. `ARCHITECTURE.md` führt das unter „Known deviations“. Wer den Abgleich ändern will, etwa damit er beim Start läuft, muss Seite, Brücke und Sitzung zugleich anfassen statt nur die Sitzung. Die Schritte in der Brücke haben keinen Test. Vorschlag: Die Schrittfolge samt Fehlertexten als ein Ablauf in die Sitzung. Die Brücke startet ihn nur im Hintergrund und meldet das Ende. Aufwand: mittel. Risiko: Die Sitzung ist für den Abgleich getestet (`tests/sync.rs`), die Brücke nicht.
Beleg: `crates/bridge/src/vfx/klappe.rs:54`, `crates/bridge/src/vfx/klappe.rs:92`, `crates/bridge/src/vfx/klappe.rs:109`, `crates/bridge/src/vfx/klappe.rs:151`, `crates/bridge/src/vfx/account.rs:22`, `crates/bridge/src/vfx/account.rs:46`, `crates/bridge/src/vfx/call.rs:99`, `app/qml/vfx/AccountPage.qml:74`, `app/qml/vfx/AccountPage.qml:85`, `ARCHITECTURE.md:151`.

### 7. Werte der Seiten werden an zwei Orten und auf mehrere Arten gelesen
Für Feldart, Ebene, Schritt, Importart und Art eines Eintrags lässt die Brücke den Text der Seite zuerst durch eine Lesefunktion der Sitzung laufen. Die Sitzung hat also zwei Aufrufe statt einem. Thema, Sprache und Fokuseinheit liest die Sitzung dagegen selbst, die Fokuseinheit mit einer eigenen Kopie der vorhandenen Lesefunktion. „Eine Liste von Texten“ (Filterstärken, Auswahlwerte, Vorschläge) wird dreimal fast gleich gelesen. Wer einen neuen Befehl mit einer Auswahl baut, findet zwei Vorbilder. Eine Änderung am Lesen (etwa leere Einträge auslassen) trifft drei Stellen. Vorschlag: Die Sitzung nimmt Texte entgegen und liest sie selbst über die vorhandene Lesefunktion. Die Liste von Texten wird einmal gelesen. Aufwand: klein. Risiko: Tests für die Bearbeitung von Feldern, Objektiven und Filtern vorhanden.
Beleg: `crates/bridge/src/vfx/commands.rs:93`, `crates/bridge/src/vfx/commands.rs:183`, `crates/bridge/src/vfx/transfer.rs:27`, `crates/services/src/vfx/parse.rs:14`, `crates/services/src/vfx/edit.rs:420`, `crates/services/src/prefs.rs:61`, `crates/services/src/vfx/parse.rs:134`, `crates/services/src/vfx/parse.rs:205`, `crates/services/src/vfx/parse.rs:245`.

### 8. Eine Abhängigkeit, die niemand benutzt
Die Sitzung bindet Klappes Datenmodell (`klappe-model`) direkt ein, benutzt es aber nirgends. Sie liest Klappe-Projekte nur über `klappe-store`. Laut Schichtenbild liegt das Datenmodell unter `klappe-store`. Ein direkter Aufruf würde also eine Schicht überspringen, und die Abhängigkeit lädt dazu ein. Vorschlag: Die Abhängigkeit aus der Sitzung und aus der Liste des Workspace streichen, sofern der Build ohne sie geht. Aufwand: klein. Risiko: keines, der Build zeigt es.
Beleg: `crates/services/Cargo.toml:14`, `Cargo.toml:19`, `ARCHITECTURE.md:47`.

## Seit dem letzten Audit
- **Behoben:**
  - 2 (Übersetzungshilfe je Seite): gemeinsames `Texts.t`.
  - 3 (Sprache an drei Stellen entschieden): die Sitzung entscheidet.
  - 4 (Schreibweise der Klappe): eine Stelle.
  - 5 (Dezimalzeichen zweimal): Zahlen schreibt die Sitzung.
  - 6 (Speichern dreimal): ein gemeinsamer Schritt.
  - 7 (Türen nur für Tests): entfernt, die Tests gehen die Wege der App.
  - 8 (Brücke setzt Antworten zusammen): die Sitzung liefert sie fertig.
  - 10 (`ARCHITECTURE.md` beschreibt die Plattform falsch): angepasst.
- **Behoben bis auf einen Rest:**
  - 1 (Namen der Feldarten an sieben Stellen): Rust-seitig gibt es eine Liste, die wählbaren Arten kommen mit Text von der Sitzung. In der Oberfläche stehen die Arten aber noch an fünf Stellen, siehe Fund 2.
  - 9 (Regeln in der Sitzung): Die sechs genannten Regeln sind ins Modul gewandert. Seitdem sind neue hinzugekommen, siehe Fund 3.
- **Abgelehnt:** Kein Fund wurde abgelehnt.
