# Code-Audit Klappe Companion, 06.12.2026, Stand 62aa2ef

## Urteil
Das Repo ist wartbar und besser als beim letzten Audit. Alle acht Funde vom 05.12. sind behoben, bei zweien bleibt ein kleiner Rest. Die Regeln für Fokus und Vorschläge stehen jetzt im Modul in Klappe. Die Seiten setzen keine Textschlüssel mehr zusammen, und das Speichern beim Tippen gibt es nur noch einmal. Die neuen Schwächen liegen fast alle in der Oberfläche: Mehrere Seiten tragen eigene Kopien desselben Ablaufs, also Passwort holen, Vorschläge zeigen und neu lesen. Bei einer Regel ist das schon schiefgegangen: Was als Änderung eines Takes zählt, steht an zwei Stellen, und beide zählen schon verschieden. Außerdem steht die Datei mit allen Ansichten kurz vor der Größengrenze.

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 131 | 157 |
| Einträge in der Bestandsliste | 0 | 0 |
| größte Datei (Zeilen) | 657 (`crates/services/src/vfx/show.rs`) | 786 (`crates/services/src/vfx/show.rs`; die Grenze liegt bei 800) |
| längste Funktion (Zeilen) | 62 (ein Test); außerhalb der Tests 57 (`shot_row`) | 54 (`kind_view` in `crates/services/src/vfx/show.rs`); der längste Test hat 53 |

## Funde

### 1. Was als Änderung eines Takes zählt, steht an zwei Stellen, und beide zählen schon verschieden
Die Take-Seite zählt selbst, wie viele Felder sich gegenüber dem vorigen Take geändert haben. Seit QA Q2-05 zählt sie einen neuen Scan mit. Die Zeile in „Alle Takes“ baut dagegen die Sitzung, und die kennt nur geänderte Felder. Ein Beispiel: Zwischen Take 1 und Take 2 kommt ein neuer Splat dazu, sonst ändert sich nichts. Dann zeigt die Take-Seite bei Take 2 „1 geändert“, in „Alle Takes“ steht bei Take 2 aber nichts.

**Was es kostet:** Jede Änderung an dieser Regel muss in der Oberfläche und in der Sitzung gleich gemacht werden. Kein Test vergleicht die beiden Stellen. Laut `ARCHITECTURE.md` gehört eine solche Regel ohnehin nicht in die Oberfläche.

**Vorschlag:** Die Sitzung liefert für einen Take beides aus einer Stelle, die Zahl und den Text. Die Seite zeigt beides nur noch an.

**Aufwand:** klein. **Risiko:** Beide Hälften sind getestet, die Sitzung in `tests/views.rs` und `tests/splat_take.rs`, die Seite in `tst_splat.qml`. Ein Test für den Fall „nur der Scan ist neu“ in der Zeile von „Alle Takes“ gehört zuerst dazu.

**Beleg:** `app/qml/vfx/TakePane.qml:73`, `app/qml/vfx/TakePane.qml:79`, `app/qml/vfx/TakePane.qml:391`, `crates/services/src/vfx/show/changes.rs:28`, `crates/services/src/vfx/show/changes.rs:31`, `crates/services/src/vfx/show.rs:497`.

### 2. Die Datei mit allen Ansichten steht kurz vor der Größengrenze und wird in fast jedem PR geändert
In einer Datei liegen drei Dinge: die Zeilen der Felder, die Ansichten des Drehtags (Tag, Take, Splat, offene Punkte) und die Ansichten der Vorlage (Vorlage, Feld, Objektive, Filter, Einstellungen). Sie hat 786 Zeilen, die Prüfung erlaubt 800. Seit dem letzten Audit wurde sie in 13 von 59 Commits geändert, öfter als jede andere Code-Datei.

**Was es kostet:** Die nächste neue Ansicht bricht die Grenze. Dann muss im selben PR umgebaut werden, oder die Datei kommt auf die Bestandsliste. Wer etwas an der Feldseite ändert, liest dabei auch den Drehtag mit.

**Vorschlag:** Die Datei an diesen drei Nähten auf drei Dateien verteilen. Nur verschieben, nichts umschreiben; mit `show/changes.rs` hat das schon begonnen.

**Aufwand:** klein. **Risiko:** gering, die Ansichten sind breit getestet (`tests/views.rs`, `tests/pages.rs`).

**Beleg:** `crates/services/src/vfx/show.rs:89` bis `:268` (Feldzeilen), `:271` bis `:620` (Drehtag), `:622` bis `:770` (Vorlage, Feld, Objektive, Filter, Einstellungen).

### 3. Drei Seiten holen das Passwort je auf eigene Art aus dem Schlüsselspeicher
Drei Stellen tun dasselbe: der Abgleich beim Start, die Kontoseite und die Ordnerauswahl. Jede fordert das Passwort beim System an und merkt sich, dass sie auf die Antwort wartet. Jede prüft, ob die Antwort ihr gilt, und übersetzt die Antwort des Schlüsselspeichers selbst in eine Meldung. Erst danach ruft sie den Server. Die drei Fassungen weichen schon voneinander ab: Der Start unterscheidet „kein Passwort gespeichert“ nicht von anderen Fehlern, die beiden Seiten tun es.

**Was es kostet:** Kommt eine neue Antwort des Schlüsselspeichers hinzu, etwa „gesperrt“, müssen drei Stellen gleich mitgehen. Eine vierte Seite, die den Server braucht, kopiert den Ablauf ein viertes Mal.

**Vorschlag:** Ein gemeinsames Stück in `app/qml/shell/` holt das Passwort und meldet entweder das Passwort oder den Schlüssel der Fehlermeldung. Die drei Stellen benutzen es. Die Ursache steht als bekannte Abweichung in `ARCHITECTURE.md`: Das Passwort geht bei jedem Aufruf über die Seite. Wird diese Abweichung aufgelöst, fallen die Kopien ganz weg.

**Aufwand:** klein. **Risiko:** Seitentests für alle drei sind vorhanden (`tst_start_sync.qml`, `tst_account.qml`, `tst_folder.qml`).

**Beleg:** `app/qml/Main.qml:132`, `app/qml/Main.qml:147`, `app/qml/vfx/AccountPage.qml:110`, `app/qml/vfx/AccountPage.qml:194`, `app/qml/vfx/FolderPage.qml:44`, `app/qml/vfx/FolderPage.qml:66`, `ARCHITECTURE.md:145`.

### 4. Die Leiste mit den Vorschlägen ist auf zwei Seiten von Hand angeschlossen, auf zwei anderen gar nicht
Die Take-Seite und das Blatt „Neue Einstellung“ halten je eine eigene Kopie der Mechanik. Sie merkt sich, in welchem Feld getippt wird, und zeigt dessen Vorschläge an. Die Tagesseite und die Splat-Seite zeigen dieselben Eingabefelder, schließen die Leiste aber nicht an. Ein Feld dort mit Vorschlägen in der Vorlage zeigt also keine, obwohl die Sitzung sie mitliefert.

**Was es kostet:** Jede Seite mit Eingabefeldern muss die Mechanik kopieren. Wer es vergisst, bemerkt es nicht, weil kein Fehler erscheint.

**Vorschlag:** Die Mechanik einmal bauen, zum Beispiel in der Vorschlagsleiste selbst, und auf allen vier Seiten benutzen. Ob Tag und Splat Vorschläge zeigen sollen, entscheidet der Eigentümer; heute fehlt es dort ohne Absicht.

**Aufwand:** klein. **Risiko:** Es gibt keinen Seitentest für die Vorschläge; einer gehört zuerst dazu.

**Beleg:** `app/qml/vfx/TakePane.qml:83`, `app/qml/vfx/TakePane.qml:502`, `app/qml/vfx/NewSetupSheet.qml:43`, `app/qml/vfx/NewSetupSheet.qml:361`, `app/qml/vfx/DayPage.qml:80`, `app/qml/vfx/SplatPane.qml:184`, `crates/services/src/vfx/show.rs:223`.

### 5. „Neu lesen, wenn sich die Daten oder die Sprache ändern“ steht dreimal
Die gemeinsame Seitenbasis des Moduls liest eine Seite neu, wenn sich Daten oder Sprache ändern. Ist die Seite gerade verdeckt, wartet sie damit, bis sie wieder sichtbar ist. Die Startseite des Drehtags und die Projektliste erben diese Basis nicht und tragen je eine eigene Kopie davon. Die Startseite des Drehtags wird wie jede andere Seite aufgerufen. Laut `ARCHITECTURE.md` müsste sie deshalb auf der gemeinsamen Basis `ShellPage` stehen, hat aber einen eigenen Kopf mit Zurück-Knopf.

**Was es kostet:** Ändert sich, wann Seiten neu lesen, etwa nach einem Abgleich nur einen Teil, muss das an drei Stellen gleich geschehen. Eine Änderung am Kopf aller Seiten erreicht die Startseite nicht.

**Vorschlag:** Das Neu-Lesen als kleines gemeinsames Stück herausziehen, das alle drei benutzen. Für die Startseite entscheiden: Entweder erbt sie die Basis (deren blätterbarer Rahmen passt nicht zu ihren Reitern), oder `ARCHITECTURE.md` nennt sie als Ausnahme.

**Aufwand:** klein. **Risiko:** Seitentests zum Neu-Lesen sind vorhanden (`tst_push.qml`, `tst_language.qml`).

**Beleg:** `app/qml/vfx/VfxPage.qml:37`, `app/qml/vfx/VfxPage.qml:46`, `app/qml/vfx/StartPage.qml:13`, `app/qml/vfx/StartPage.qml:64`, `app/qml/vfx/StartPage.qml:72`, `app/qml/vfx/StartPage.qml:160`, `app/qml/vfx/HomePage.qml:21`, `app/qml/vfx/HomePage.qml:47`, `ARCHITECTURE.md:22`.

### 6. Die Liste der Antworten je Feldart verspricht mehr, als sie hält
Die Datei, die für jede Feldart beantwortet, wohin sie gehört und was ihre Feldseite anbietet, verspricht im Kopf: Eine neue Feldart lässt sich erst übersetzen, wenn jede Frage beantwortet ist. Für Gruppe und ganze Zeile stimmt das. Die Fragen „hat eine Einheit“ und „hat Auswahlwerte“ beantworten neue Arten aber stillschweigend mit „nein“.

**Was es kostet:** Wer eine Feldart mit Einheit hinzufügt und sich auf das Versprechen verlässt, bekommt keine Fehlermeldung. Auf der Feldseite fehlt dann die Einheit.

**Vorschlag:** Beide Fragen wie die anderen als vollständige Aufzählung aller Arten schreiben.

**Aufwand:** klein (wenige Zeilen). **Risiko:** keines.

**Beleg:** `crates/services/src/vfx/kinds.rs:1`, `crates/services/src/vfx/kinds.rs:38`, `crates/services/src/vfx/kinds.rs:43`, `ARCHITECTURE.md:121`.

### 7. Wie ein Wert als Text aussieht, steht in der Sitzung und auf den Seiten
Für „Alle Takes“ schreibt die Sitzung Werte als kurzen Text: Filter als „ND 0.9, Pol“, Uhrzeit als „21:30“, unendlich als „∞“. Laut ihrem eigenen Kommentar soll das so aussehen wie auf der Take-Seite. Die Take-Seite baut dieselben Texte aber selbst, mit eigenen Kopien der Zeichen und der Stellen, an denen die Uhrzeit aus dem Zeitstempel geschnitten wird.

**Was es kostet:** Ändert sich, wie ein Filter oder eine Uhrzeit gezeigt wird, laufen Liste und Take-Seite auseinander, wenn nur eine Stelle mitgeht.

**Vorschlag:** Die Sitzung liefert den Text eines Werts auch für die Take-Seite mit, wie sie es bei der Verschlusszeit schon tut. Die Eingabefelder behalten nur das Lesen der Eingabe.

**Aufwand:** klein bis mittel. **Risiko:** Der Text der Liste ist getestet (`tests/views.rs`, `tests/filters.rs`), die Anzeige auf der Take-Seite nur zum Teil.

**Beleg:** `crates/services/src/vfx/show/changes.rs:15`, `crates/services/src/vfx/show/changes.rs:18`, `crates/services/src/vfx/show/changes.rs:91`, `app/qml/vfx/data.js:9`, `app/qml/vfx/data.js:13`, `app/qml/vfx/FilterCell.qml:72`, `app/qml/vfx/DistanceCell.qml:63`.

## Seit dem letzten Audit
- **Behoben:**
  - **1 (Speichern beim Tippen viermal):** Es gibt ein gemeinsames Stück, das die vier Eingabefelder benutzen, mit Seitentest (`tst_typing.qml`).
  - **2 (Feldarten an fünf Stellen in der Oberfläche):** Die Sitzung liefert je Feld Gruppe, ganze Zeile, Vorschläge, Einheit und Auswahlwerte. In der Oberfläche bleibt nur die Zuordnung von Art zu Eingabefeld.
  - **3 (Regeln außerhalb des Moduls):**
    - Einheit des Fokus und „wer nimmt Vorschläge an“ kommen jetzt aus Klappes Modul.
    - Der vorgeschlagene Shot steht an einer Stelle der Sitzung. Für das Lesen aus Klappe ist das laut `ARCHITECTURE.md` der richtige Ort.
  - **4 (Seiten setzen Textschlüssel zusammen):** Die Sitzung liefert fertige Texte oder ganze Schlüssel.
  - **5 (gezeigte Kennung viermal):** Alle Stellen benutzen eine gemeinsame Funktion.
  - **8 (unbenutzte Abhängigkeit `klappe-model`):** gestrichen.
- **Behoben bis auf einen Rest:**
  - **6 (Abgleich über Seite, Brücke und Sitzung verteilt):**
    - Die Schritte samt Fehlertexten und Protokoll liegen jetzt in der Sitzung, mit Tests. Die Brücke legt nur noch die Netzschritte in den Hintergrund.
    - Der Rest steht ehrlich als bekannte Abweichung in `ARCHITECTURE.md`: Die Brücke lässt nur einen Abgleich zugleich laufen und entscheidet, wann die Seiten neu lesen. Die Kontoseite speichert vorher selbst Konto und Verknüpfung.
    - Kontoprüfung und Ordnerliste wiederholen in der Brücke denselben Aufbau (`crates/bridge/src/vfx/account.rs:40`, `:71`).
  - **7 (Seitenwerte an zwei Orten gelesen):**
    - Fast alle Auswahlwerte liest jetzt die Sitzung über eine gemeinsame Lesefunktion, und die Liste von Texten wird einmal gelesen.
    - Rest: Die Art eines gelöschten Eintrags liest weiter die Brücke (`crates/bridge/src/vfx/trash.rs:75`). Das Thema hat noch eine eigene Lesefunktion neben der gemeinsamen (`crates/services/src/prefs.rs:28`, `:61`).
- **Abgelehnt:** Kein Fund wurde abgelehnt.
