# Code-Audit Klappe Companion, 16.12.2026, Stand 3fde8c1

## Urteil

Das Repo ist wartbar und besser aufgestellt als beim letzten Audit. Von den neun alten Funden sind sieben ganz behoben und zwei bis auf einen Rest (5 und 6). Der Code ist seitdem um 46 Dateien gewachsen, die Strukturprüfung meldet trotzdem keinen Verstoß.

Die neue gemeinsame Verwaltung der Projektdateien ist ein klarer Fortschritt, steht aber neben der älteren, statt sie zu ersetzen. Außerdem ist neuer Umzugscode für Daten dazugekommen, die es nach dem ersten Release nirgends mehr geben soll.

Vor dem Release zählen die Funde 1 bis 3, weil sie gespeicherte Dateien betreffen. Die Funde 4 bis 6 werden durch das Release nicht teurer.

## Kennzahlen

| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 388 | 434 |
| Einträge in der Bestandsliste | 0 | 0 |
| größte Datei (Zeilen) | 783 (ein Test); außerhalb der Tests 708 (`app/qml/vfx/TakePane.qml`) | 792 (`app/tests/tst_sucher.qml`, ein Test); außerhalb der Tests 711 (`app/qml/vfx/TakePane.qml`) |
| längste Funktion (Zeilen ohne Leerzeilen, nur Rust gemessen) | 59 (ein Test); außerhalb der Tests 54 (`take_sync`) | 64 (`take_sync` in `crates/services/src/sync.rs`) |

Die Grenzen der Strukturprüfung liegen bei 800 Zeilen je Datei und 80 je Funktion.

## Funde

Geordnet nach Nutzen je Aufwand.

### 1. Die Sicherungsdatei hat keine eigene Versionsnummer

Behoben: #224

Die Sicherung enthält Projekte, VFX-Daten, Sucherbilder und LUTs (nur ihre Einträge, nicht die Dateien). Als Versionsnummer trägt sie aber die des VFX-Datenblatts, und die wird in Klappe vergeben, also in einem anderen Repo.

**Was es kostet:** Ändert sich der Aufbau der Sicherung, lässt sich das in der Datei nicht kennzeichnen. Kommt etwa ein neuer Teil dazu, liest eine ältere App die Datei ohne Warnung und lässt diesen Teil weg. Umgekehrt ändert jede neue Datenblatt-Fassung die Nummer der Sicherung, auch wenn sich an deren Aufbau nichts geändert hat.

**Vorschlag:** Der Sicherung vor dem Release ein eigenes Feld mit einer eigenen Versionsnummer geben. Die Teile darin behalten ihre eigenen Nummern.

**Nach dem Release teurer:** ja. Sicherungen liegen dann bei Nutzern, und die Form ohne eigene Nummer muss auf Dauer lesbar bleiben.

**Aufwand:** klein.

**Risiko:** gering, Sichern und Einspielen haben Tests. Ob Klappe diese Datei auch liest, habe ich nicht geprüft; das gehört vorher geklärt.

**Beleg:** `crates/services/src/backup.rs:182` (Nummer beim Schreiben), `:66` und `:103` (Prüfung beim Lesen), `:32` bis `:38` (Inhalt)

### 2. Umzugscode für alte Daten käme ins erste Release, obwohl es diese Daten dann nicht mehr gibt

Bis vor Kurzem standen Name und Löschung eines Projekts im VFX-Datenblatt. Für diese alte Form gibt es einen Umzug beim Start, ein eigenes Lesen alter Sicherungen und einen Hinweis „Noch nicht umgestellt“ auf der Startseite. Laut `RELEASE.md` lässt sich 0.1.0 aber nicht über die alte App installieren: Sie wird mit ihren Daten gelöscht. Der Umzug beim Start findet in der Release-App also nichts vor.

**Was es kostet:** 180 Zeilen Umzugscode, gut 550 Zeilen Tests und knapp 4000 Zeilen Beispieldaten müssen bei jeder Änderung an Projekten, Sicherung und Papierkorb mitgepflegt werden. Alter Fund 1 war von derselben Art.

**Vorschlag:** Auf dem Telefon zuerst mit der aktuellen Fassung umziehen und eine neue Sicherung machen, danach Umzug, altes Sicherungslesen, Hinweis und Tests entfernen. Das Lesen alter Gerätedateien aus dem Serverordner bleibt, denn das liegt im Datenblatt von Klappe.

**Nach dem Release teurer:** ja. Danach weiß niemand sicher, ob noch jemand eine alte Sicherung hat, und der Code muss bleiben.

**Aufwand:** mittel, aber fast nur Löschen.

**Risiko:** gering im Code. Eine Sicherung aus der Zeit vor der Umstellung wäre danach nicht mehr lesbar. Deshalb muss vorher feststehen, dass die letzte Sicherung von der aktuellen Fassung stammt.

**Beleg:**
- Umzug: `crates/services/src/old.rs` (ganze Datei, Einstieg `:113`), `crates/services/src/session.rs:50`, `:80`, `:214`, `:221`, `:229`
- alte Sicherung: `crates/services/src/backup.rs:24`, `:67`, `:127`
- altes VFX-Lesen: `crates/services/src/vfx/sheets.rs:56`
- Hinweis: `crates/services/src/project.rs:54`, `:157`, `app/qml/shell/ProjectsPage.qml:28`, `:47`, `:187`, `crates/services/src/i18n/de.yaml:224`, `en.yaml:224`
- Tests: `crates/services/src/tests/old.rs`, `tests/schema8/`, `tests/project_gone.rs:422` bis `:440`, `app/tests/tst_home.qml:698`
- Begründung: `RELEASE.md:37` und `:38`

### 3. Projekteinstellungen von Licht und Sucher liegen in Sammeldateien statt beim Projekt

Behoben: #226

Die Einstellungen von Licht und Sucher gehören seit dem 15.12. zum offenen Projekt. Gespeichert werden sie trotzdem in je einer Datei für alle Projekte.
- Bei Licht steht in derselben Datei auch alles, was nur dem Telefon gehört: Messungen und Bilder.
- Beim Sucher heißt die Datei für die Einstellungen fast wie die Dateien mit den Bildern: `sucher.yaml` neben `sucher-<Projekt>.yaml`.

**Was es kostet:**
- Vergessen, Zusammenlegen und Übernehmen der Einstellungen sind für beide Module einzeln geschrieben, obwohl es für Projektdateien eine gemeinsame Stelle gibt.
- Ein unlesbarer Eintrag in einer Checkliste genügt, und die App legt die ganze Licht-Datei beiseite, samt allen Messungen.
- `ARCHITECTURE.md` schreibt, dass diese Einstellungen „noch“ nicht in Sicherung und Abgleich sind. Wenn sie dazukommen sollen, müssen die Dateien ohnehin geteilt werden.

**Vorschlag:** Die Einstellungen je Projekt vor dem Release über die gemeinsame Stelle in eigene Projektdateien legen, sodass in `licht.yaml` nur Messungen und Bilder des Telefons und der Aufbau bleiben. Die Einstellungen für „Kein Projekt“ brauchen dabei ihre eigene Datei.

**Nach dem Release teurer:** ja. Dann braucht die Trennung eine Umwandlung auf jedem Telefon. Vorher genügt es, die Einstellungen neu zu wählen, denn sie gehen beim Wechsel auf 0.1.0 laut `RELEASE.md` sowieso verloren.

**Aufwand:** mittel.

**Risiko:** gering bis mittel. Das Zusammenlegen der Licht-Einstellungen ist getestet. Ob jeder Fall beim Sucher einen Test hat, habe ich nicht einzeln geprüft.

**Beleg:**
- Licht: `crates/licht/src/book.rs:158` bis `:178` (eine Datei für alles), `:341`, `:348`; `crates/services/src/licht/mod.rs:57` bis `:88` (Beiseitelegen), `:201`, `:217`; `crates/services/src/licht/trash.rs:66`
- Sucher: `crates/services/src/sucher/look.rs:57` bis `:62`, `:84`, `:92`, `:112`; Bilder `crates/services/src/sucher/mod.rs:40`
- gemeinsame Stelle: `crates/services/src/project_file.rs`
- Absicht: `ARCHITECTURE.md`, „Known deviations“, zweiter Punkt

### 4. Projektdateien werden auf zwei Arten verwaltet, und nur eine meldet Schäden

Meldung behoben: #225; das Zusammenführen bleibt offen.

Projektname und VFX-Daten laufen über eine ältere Verwaltung, Sucherbilder und LUTs über die neue gemeinsame. Beide lesen, speichern, legen beiseite, führen zusammen und spielen Sicherungen ein. Auch der Abgleich hat zwei Wege.

Bei einer unlesbaren Datei verhalten sie sich verschieden:
- **Projektname oder VFX:** Die Startseite nennt die Datei, und der Papierkorb löscht nichts endgültig.
- **Sucherbilder oder LUTs:** Es gibt nur einen Eintrag im Protokoll; bei einem mit Klappe verknüpften Projekt nennt der Abgleich die Datei als nicht gelesen. Die Sicherung wird ohne diese Daten geschrieben, der Papierkorb zeigt die Bilder nicht, und die Inhaltsangabe der Sicherung zählt null Bilder.

**Was es kostet:** Wer eine Sicherung macht, erfährt nicht, dass Sucherbilder darin fehlen. Jede Verbesserung am Speichern muss zweimal gebaut werden, und jedes weitere Modul muss sich für einen der beiden Wege entscheiden.

**Vorschlag:** Zuerst auch unlesbare Dateien von Sucher und LUTs auf der Startseite nennen, danach beide Verwaltungen zu einer zusammenführen.

**Nach dem Release teurer:** nein. Die Dateien selbst ändern sich nicht. Die Meldung gehört wegen der Sicherungen trotzdem vor das Release.

**Aufwand:** klein für die Meldung, groß für das Zusammenführen.

**Risiko:** gering bei der Meldung. Mittel beim Zusammenführen: Es gibt Tests, aber alle Projektdaten hängen daran.

**Beleg:**
- zwei Verwaltungen: `crates/services/src/docs.rs:40`, `:61`, `:116` gegen `crates/services/src/project_file.rs:33`, `:71`, `:58`
- Sicherung einspielen: `crates/services/src/backup.rs:157`, `:171` gegen `project_file.rs:84`, `:101`, `:119`
- Zusammenlegen: `crates/services/src/vfx/sheets.rs:174` gegen `project_file.rs:177`
- Abgleich: `crates/services/src/vfx/sync.rs:121` gegen `crates/services/src/shared_file.rs:48`; Medienlisten `vfx/sync.rs:58`, `licht/sync.rs:45`, `sucher/sync.rs:32`
- mit Meldung: `crates/services/src/session.rs:210`, `:226`, `crates/services/src/trash.rs:408`
- ohne Meldung: `project_file.rs:76`, `crates/services/src/sucher/trash.rs:32`, `crates/services/src/sucher/show.rs:51`

### 5. LUTs, Rahmen und Vorlagen gehören dem Projekt, werden aber weiter von Licht verwaltet

Das ist der Rest des alten Funds 6. Die Dateien haben jetzt neutrale Namen, und die gemeinsamen Oberflächenteile liegen in der Hülle, also dem Teil, den sich alle Module teilen. Diese Teile fragen aber weiter Licht nach LUTs, Rahmen und Vorlagen, und der Sucher tut es auch.

`ARCHITECTURE.md` nennt das für die Oberfläche als bekannte Abweichung. Nicht genannt ist, dass der Sucher auch in der Dienstschicht (dem Teil, der die Daten verwaltet) eine Funktion von Licht aufruft.

**Was es kostet:** Eine Änderung an der LUT-Liste von Licht kann den Sucher brechen. Ein weiteres Modul mit Kamerabild müsste ebenfalls an Licht hängen.

**Vorschlag:** Die Verwaltung von LUTs, Rahmen und Vorlagen aus dem Licht-Teil in den Hüllenteil verschieben und über das Objekt der Hülle anbieten. Bis dahin den Aufruf in `ARCHITECTURE.md` nachtragen.

**Nach dem Release teurer:** nein. Dateien und Serverordner heißen schon neutral.

**Aufwand:** mittel.

**Risiko:** gering, LUTs und Rahmen haben Tests in der Dienstschicht und in der Oberfläche.

**Beleg:**
- Oberfläche der Hülle: `app/qml/shell/LutSection.qml:21`, `:32`, `:92`, `:151`, `:168`; `app/qml/shell/ViewSheet.qml:33`, `:72`; `app/qml/shell/FrameChoice.qml:29`, `:32`, `:95`
- Sucher: `app/qml/sucher/FinderPage.qml:115`, `:118`; `crates/services/src/sucher/look.rs:133` ruft `crates/services/src/licht/lut.rs:156`
- Verwaltung bei Licht: `crates/services/src/licht/material.rs`, `lut.rs`, `frames.rs`; `crates/services/src/licht/mod.rs:202`; `crates/bridge/src/light.rs:128` bis `:198`

### 6. Ein neues Modul muss an vielen Stellen von Hand eingetragen werden

In der Oberfläche gibt es eine einzige Liste der Module. In der Dienstschicht dagegen zählen Start, Zusammenlegen, Sicherung, Papierkorb, endgültiges Löschen, Abgleich und das Anlegen eines Projekts aus einem anderen die Module jeweils selbst auf. Dazu liegt die Inhaltsangabe der Sicherung, eine Sache der Hülle, im VFX-Teil und fragt dort den Sucher.

`ARCHITECTURE.md` nennt nur, dass die Hülle an einigen Stellen VFX kennt.

**Was es kostet:** Begehung und Drehtag sind geplant. Wer dabei eine Stelle vergisst, bekommt an den meisten Stellen keinen Fehler, sondern zum Beispiel Daten, die in der Sicherung fehlen oder beim Löschen des Projekts liegen bleiben.

**Vorschlag:** Vor dem nächsten Modul festlegen, was jedes Modul der Hülle liefern muss (Dateien, Papierkorb, Sicherungsteil, Abgleichsteil), und die Hülle nur noch eine Liste durchgehen lassen; die Inhaltsangabe zieht dabei in die Hülle.

**Nach dem Release teurer:** nein, teurer wird es mit jedem neuen Modul.

**Aufwand:** groß, in mehreren Schritten. Papierkorb und Löschen lassen sich einzeln vorziehen.

**Risiko:** mittel. Sicherung, Papierkorb und Abgleich sind getestet, aber alle Module sind betroffen.

**Beleg:**
- `crates/services/src/session.rs:113`, `:114`, `:434` bis `:436`
- `crates/services/src/gone.rs:45`, `:46`, `:78` bis `:84`, `:95` bis `:97`
- `crates/services/src/backup.rs:32` bis `:38`, `:113`, `:184` bis `:186`, `:202`, `:203`, `:221` bis `:235`
- `crates/services/src/trash.rs:49` bis `:78`, `:303` bis `:306`, `:345` bis `:348`, `:361` bis `:367`
- `crates/services/src/sync.rs:123` bis `:125`, `:264` bis `:267`, `:284` bis `:288`, `:311`, `:312`, `:379`, `:380`, `:418` bis `:423`
- `crates/services/src/project.rs:191` bis `:193`
- Inhaltsangabe: `crates/services/src/vfx/contents.rs:99` bis `:120`, Aufruf des Suchers `:105`

## Seit dem letzten Audit

Ich habe alle neun Funde vom 15.12. am Code nachgeprüft.

- **Behoben:**
  - **1 (Dateien aus der Entwicklungszeit):** Die vier Lesewege sind weg. Neuer Umzugscode derselben Art ist dazugekommen (Fund 2).
  - **2 (Checkliste je Messung):** Jede Messung speichert jetzt die vollständige Liste.
  - **3 (App-Einstellungen gemischt):** Linsenkorrektur und Sucher-Einstellungen haben eigene Dateien. Die Linsenkorrektur bleibt am Gerät, und unlesbare Dateien werden vorher kopiert.
  - **4 (Versionsnummern und Namen):** Die kleinen Dateien tragen eine Nummer, die Gerätedateien sind eindeutig benannt, und ein Test geht die Liste durch. Offen war nie genannt: die Sicherungsdatei (Fund 1).
  - **7 (zwei Kopien der Projektdateien):** Licht und Sucher benutzen eine gemeinsame Stelle, mit Schutz gegen eine nachgehende Uhr. Die ältere Verwaltung daneben ist Fund 4.
  - **8 (Projektname im VFX-Datenblatt):** Name und Zustand haben eine eigene Datei. Sicherung und Papierkorb enthalten auch den Sucher.
  - **9 (zwei Kameras):** Die Abläufe beider Seiten liegen in einem gemeinsamen Baustein (`app/qml/shell/LivePage.qml`), und Öffnen, Bilderholen und Schließen der Android-Kamera in einem zweiten (`app/platform/camera_stream.cpp`). Was noch getrennt ist, unterscheidet sich in der Sache.
- **Teilweise behoben:**
  - **5 (Position und ungelesene Werte):** Der Sucher gibt die Position jetzt weiter, und die Meldung „gelöscht“ wird gesendet. Von den vier ungelesenen Werten ist einer übrig: ob sich mit der Kamera messen lässt (`usable`, `crates/services/src/licht/show.rs:86`). Die Seite liest nur den Text daneben. Aufwand klein.
  - **6 (LUTs und Rahmen heißen „Licht“):** Namen und Oberflächenteile sind erledigt, die Zuständigkeit nicht (Fund 5).
- **Reste aus früheren Audits:**
  - Erledigt: Die Brücke liest die Art eines gelöschten Eintrags nicht mehr selbst.
  - Offen: Kontoprüfung und Ordnerliste wiederholen denselben Aufbau der Verbindung (`crates/bridge/src/shell/account.rs:58` und `:90`).
  - Offen: Das Thema hat eine eigene Lesefunktion (`crates/services/src/prefs.rs:26`).
  - Offen: Zwei Dateien verweisen auf einen Abschnitt „Sync with Klappe“, den es in `ARCHITECTURE.md` nicht gibt (`crates/services/src/sync.rs:1`, `crates/services/src/klappe.rs:2`).
- **`ARCHITECTURE.md`:** Zwei Abweichungen fehlen dort: der Aufruf vom Sucher zu Licht (Fund 5) und der von VFX zum Sucher (Fund 6).
- **Abgelehnt:** Es ist keine Ablehnung vermerkt.

## Nicht geprüft

- **Testläufe:** Ich habe die Tests nicht ausgeführt. Angaben dazu stammen aus dem Lesen. Gelaufen sind nur die Strukturprüfung (434 Dateien, kein Verstoß) und eigene Zählungen.
- **Verhalten am Telefon:** Das betrifft auch die Umstellung auf 0.1.0. Dass der Umzugscode dort nichts vorfindet, folgt aus `RELEASE.md`.
- **Nur stichprobenweise oder per Suche durchgesehen:** die VFX-Seiten, die Konto- und Einstellungsseiten, Foto- und Sprachaufnahme, die Ansichten von Licht, die Tests, Skripte und CI.
- **Klappe:** Das Repo gehört nicht zum Audit. Dort liest das Datenblatt ältere Fassungen weiter, laut letztem Audit mit Absicht.
