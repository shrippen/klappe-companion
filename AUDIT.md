# Code-Audit Klappe Companion, 01.12.2026, Stand bdfcebd

## Urteil
Das Repo ist gut wartbar. Die Strukturprüfung findet keine Überschreitung, die Bestandsliste ist leer, und die großen Bausteine halten die Richtung aus `ARCHITECTURE.md` ein: Die Oberfläche spricht nur mit der Brücke, die Brücke nur mit der Sitzung, und nur die Sitzung benutzt das VFX-Modul und die Dateiablage. Die Schwächen liegen eine Ebene tiefer: Einige Dinge (die Namen der Feldarten, die Sprache, die Schreibweise einer Klappe) stehen an mehreren Stellen und müssen von Hand gleich gehalten werden, und ein Teil der Regeln liegt in der Sitzung statt im VFX-Modul. Dies ist das erste Audit, einen Vergleich gibt es noch nicht.

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | – | 150 |
| Einträge in der Bestandsliste | – | 0 |
| größte Datei (Zeilen) | – | 781 (`crates/vfx/src/tests/export.rs`) |
| längste Funktion (Zeilen) | – | 62 (`unite` in `crates/vfx/src/joined/fold.rs`) |

## Funde

### 1. Die Namen der Feldarten stehen an sieben Stellen
Eine Feldart ist z. B. „Häkchen“, „Ja/Nein“, „Zahl“ oder „Auswahl“. Ihr Name („check“, „yes_no“ …) ist im VFX-Modul einmal festgelegt. Die Sitzung schreibt dieselbe Liste aber noch einmal von Hand ab, um ihn zurückzulesen. Die Liste der Textschlüssel zählt die Arten ein drittes Mal auf. In der Oberfläche steht sie noch dreimal: als Auswahlliste, als Zuordnung zu Eingabefeldern und als Gruppierung auf der Take-Seite. Dazu baut die Oberfläche den Textschlüssel selbst zusammen, obwohl das Modul ihn liefert. Wer eine neue Feldart einführt (laut `ARCHITECTURE.md` eine vorgesehene Änderung), muss alle sieben Stellen finden. Vergisst er eine, fehlt die Art stillschweigend in der Auswahl oder lässt sich nicht speichern. Vorschlag: Das Modul führt eine vollständige Liste der Arten, die Sitzung liest Namen über diese Liste zurück, und die Oberfläche bekommt die wählbaren Arten mit Text von der Brücke. Übrig bleibt dort nur die Zuordnung Art zu Eingabefeld. Aufwand: klein bis mittel. Risiko: Rust-Seite durch Tests gedeckt, die Seiten haben keine Tests.
Beleg: `crates/vfx/src/template.rs:97`, `crates/vfx/src/template.rs:111`, `crates/services/src/vfx/parse.rs:148`, `crates/vfx/src/keys.rs:26`, `app/qml/vfx/data.js:11`, `app/qml/vfx/FieldPage.qml:20`, `app/qml/vfx/FieldList.qml:25`, `app/qml/vfx/TakePane.qml:29`.

### 2. Jede Seite trägt ihre eigene Kopie der Übersetzungshilfe
Damit ein Text beim Sprachwechsel neu erscheint, hat jede Seite eine kleine Funktion `tr`, die vor dem Nachschlagen die Sprache liest. Diese Funktion ist 18-mal kopiert, in Dialogen steht der Kniff noch einmal ausgeschrieben. Wer eine neue Seite baut, muss den Kniff kennen. Lässt er ihn weg, bleiben die Texte nach einem Sprachwechsel in der alten Sprache stehen, und kein Test bemerkt es. Vorschlag: Die Hilfe einmal anbieten, etwa als Eigenschaft oder Funktion des Textkatalogs (`Texts`), die die Abhängigkeit von der Sprache selbst trägt, und die Kopien entfernen. Aufwand: klein. Risiko: keine Tests für die Seiten, Sprachwechsel von Hand prüfen.
Beleg: `app/qml/Main.qml:29`, `app/qml/vfx/HomePage.qml:20`, `app/qml/vfx/TakePane.qml:33`, `app/qml/vfx/StartPage.qml:37`, `app/qml/vfx/FilterCell.qml:25` (und 13 weitere), ausgeschrieben in `app/qml/vfx/AddDialog.qml:53`, `app/qml/vfx/ConfirmDialog.qml:20`.

### 3. Die Sprache wird an drei Stellen entschieden und an sechs Stellen gehalten
Die Regel „die gewählte Sprache, sonst die des Geräts, sonst Deutsch“ steht zweimal in der Hauptseite und ein drittes Mal in der Brücke. Dort liest die Brücke Umgebungsvariablen, die auf Android leer sind. Gehalten wird die Sprache in den Einstellungen, in der Hauptseite, in einer globalen Variable der Brücke, im Textobjekt mit eigenem Katalog, im VFX-Objekt der Brücke und im Katalog der Sitzung. Vor jedem Aufruf gleicht die Brücke die Stellen von Hand ab. Ähnlich steht die Grundeinstellung „dunkel“ in der Hauptseite noch einmal neben der in den Einstellungen. Eine dritte Sprache oder eine andere Rückfallregel betrifft Oberfläche, Brücke und Sitzung zugleich, und ein vergessener Abgleich zeigt Seiten in zwei Sprachen. Vorschlag: Die Sitzung entscheidet die Sprache aus Einstellung und Gerätesprache (von der Plattform übergeben) und hält den einen Katalog. Brücke und Seiten lesen nur ab. Aufwand: mittel. Risiko: Sitzung gut getestet, Brücke und Seiten kaum.
Beleg: `app/qml/Main.qml:52`, `app/qml/Main.qml:213`, `app/qml/Main.qml:22`, `crates/bridge/src/language.rs:11`, `crates/bridge/src/language.rs:25`, `crates/bridge/src/texts.rs:40`, `crates/bridge/src/texts.rs:65`, `crates/bridge/src/vfx.rs:24`, `crates/bridge/src/vfx/call.rs:198`, `crates/services/src/session.rs:55`, `crates/services/src/prefs.rs:43`, `crates/services/src/i18n/mod.rs:29`.

### 4. Die Schreibweise einer Klappe („1/2 T3“) steht dreimal
Wie eine Klappe (Bild/Einstellung, Take) als Text aussieht, legt der Textkatalog fest, und die Seiten nutzen ihn. Das VFX-Modul (für den Papierkorb) und die Sitzung (für die Liste offener Punkte) schreiben dieselbe Form aber jeweils selbst fest. Ändert sich die Schreibweise, zeigen Take-Liste, Papierkorb und offene Punkte drei verschiedene Formen, bis jemand alle Stellen findet. Vorschlag: Eine Stelle für die Form, wie es sie für den Splat schon gibt (`label()`), und Papierkorb und offene Punkte nutzen sie. Aufwand: klein. Risiko: Tests vorhanden.
Beleg: `crates/services/src/i18n/de.yaml:268`, `crates/vfx/src/rules/trash.rs:78`, `crates/services/src/vfx/show.rs:410`.

### 5. Das Dezimalzeichen wird zweimal festgelegt
Die Sitzung kennt je Sprache das Dezimalzeichen (Komma im Deutschen) und schreibt damit Zahlen auf die Seiten. Die Hilfsdatei der Seiten legt dieselbe Regel noch einmal fest („bei Deutsch Punkt durch Komma ersetzen“) und formatiert damit Zahlen in Eingabefeldern und in der Objektivliste. Kommt eine Sprache dazu oder ändert sich die Regel, weichen beide Stellen voneinander ab. Vorschlag: Die Seiten bekommen Zahlen fertig als Text von der Sitzung, wie es bei den Vorschlägen schon geschieht. Aufwand: klein. Risiko: keine Tests für die Seiten.
Beleg: `crates/services/src/i18n/mod.rs:54`, `crates/services/src/vfx/show.rs:121`, `app/qml/vfx/data.js:24`, `app/qml/vfx/NumberCell.qml:94`, `app/qml/vfx/LensList.qml:87`.

### 6. Das Speichern geänderter Projekte steht dreimal in der Sitzung
Drei Wege speichern Projekte: eine Änderung, ein Import und ein neues Projekt. Jeder schreibt den Ablauf selbst aus: unlesbare Datei vorher sichern, geänderte Projekte schreiben, die angezeigte Fassung neu berechnen. Eine Änderung an diesem Ablauf, etwa eine weitere Sicherung vor dem Schreiben, muss dreimal gleich gemacht werden. Bei Daten auf dem Gerät ist eine vergessene Stelle teuer. Vorschlag: Ein gemeinsamer Schritt „speichern und übernehmen“, den alle drei Wege aufrufen. Aufwand: klein. Risiko: Sitzung gut getestet.
Beleg: `crates/services/src/session.rs:173`, `crates/services/src/session.rs:326`, `crates/services/src/session.rs:202`.

### 7. Zwei Türen für dasselbe, eine davon nur für Tests
Die App legt den ersten Take eines Tages und eine neue Einstellung mit `open_first` und `open_setup` an. Die Sitzung bietet daneben `add_take` und `new_setup` an, die nur die Tests benutzen: 16 Testaufrufe für `add_take`. Damit prüfen viele Tests einen Weg, den die App nicht geht. Eine Regel, die nur in `open_first` steht (etwa „nur wenn der Tag noch keinen Take hat“), ist in diesen Tests nicht wirksam. Ebenso ist die Liste `LEVEL_NAMES` in der Hilfsdatei der Seiten unbenutzt. Vorschlag: Die Tests auf die Wege der App umstellen, dann `add_take`, `new_setup` (Sitzung und Modul) und `LEVEL_NAMES` entfernen. Aufwand: klein bis mittel, weil viele Tests anzupassen sind. Risiko: gering, nur Tests ändern sich.
Beleg: `crates/services/src/vfx/edit.rs:167`, `crates/services/src/vfx/edit.rs:186`, `crates/vfx/src/rules/next.rs:173`, `crates/services/src/vfx/edit.rs:211`, `app/qml/vfx/data.js:12`.

### 8. Die Brücke setzt an drei Stellen zwei Aufrufe zusammen
Laut `ARCHITECTURE.md` macht die Brücke aus einem Aufruf der Seite genau einen Aufruf der Sitzung. Beim Import, beim Einspielen einer Sicherheitskopie und beim Zusammenführen von Projekten ruft sie aber zuerst die Aktion auf, dann ein zweites Mal die Sitzung, um Feldkennungen in Namen zu übersetzen. Die Antwort baut sie jeweils selbst zusammen. Die Nachricht „diese Felder wurden ausgeschaltet“ entsteht so dreimal in der Brücke. Eine Änderung daran trifft drei Stellen und eine Schicht, die keine Logik haben soll. Vorschlag: Die Sitzung liefert die fertige Antwort mit Namen, die Brücke reicht sie nur durch. Aufwand: klein. Risiko: Sitzung getestet, Brücke dafür nicht.
Beleg: `crates/bridge/src/vfx/transfer.rs:29`, `crates/bridge/src/vfx/trash.rs:78`, `crates/bridge/src/vfx/join.rs:18`.

### 9. Ein Teil der Regeln liegt in der Sitzung statt im VFX-Modul
Laut `ARCHITECTURE.md` gehört jede neue Regel nur ins VFX-Modul. In der Sitzung stehen aber selbst Regeln:
- In welcher Zeitzone eine getippte Uhrzeit gilt: die des ersten Takes des Tages.
- Auf welche Ebene eine Antwort der neuen Einstellung geht.
- Dass ein erster Take nur an einem Tag ohne Takes entsteht.
- Dass ein neuer Splat die aktuelle Zeit bekommt.
- Dass eine doppelte Klappe als Warnung erscheint.
- Dass ein ersetzender Import die gelöschten Projekte des Geräts behält.

Wer eine dieser Regeln ändern will, sucht sie nach der Anleitung im VFX-Modul und findet sie nicht. Die Tests des Moduls decken sie nicht. Vorschlag: Die Regeln als Funktionen des Moduls ausdrücken, die Sitzung ruft sie nur auf. Bei Gelegenheit jeweils dann, wenn eine dieser Regeln ohnehin angefasst wird. Aufwand: mittel, mehrere PRs. Risiko: gering, die Sitzung hat Tests für jede dieser Regeln.
Beleg: `crates/services/src/vfx/edit.rs:62`, `crates/services/src/vfx/edit.rs:114`, `crates/services/src/vfx/edit.rs:223`, `crates/services/src/vfx/edit.rs:257`, `crates/services/src/vfx/show.rs:300`, `crates/services/src/vfx/transfer.rs:181`.

### 10. `ARCHITECTURE.md` beschreibt die Plattform anders, als sie gebaut ist
Laut `ARCHITECTURE.md` hat die Plattform „eine Umsetzung je System hinter einer Schnittstelle“, und der Android-Ordner enthält „die Java-Helfer, die die Plattform aufruft“. Tatsächlich gibt es keine Java-Datei: Die Plattform ist eine Datei mit Android-Abschnitten, die Android direkt aus C++ aufruft. Wer nach der Tabelle „Wo Neues hingehört“ eine Gerätefunktion ergänzt, legt einen Java-Helfer an, den es sonst nirgends gibt, oder sucht vergeblich nach der Schnittstelle. Vorschlag: `ARCHITECTURE.md` an den Bau anpassen (eine Datei, Android-Teil darin, Java nur bei Bedarf) oder den Abschnitt unter „Known deviations“ führen. Aufwand: klein. Risiko: keines, nur Text.
Beleg: `ARCHITECTURE.md:21`, `ARCHITECTURE.md:22`, `ARCHITECTURE.md:97`, `app/platform/platform.cpp:23`, `app/platform/platform.cpp:137`.

## Seit dem letzten Audit
Dies ist das erste Audit des Repos. Es gibt noch keine behobenen, offenen oder abgelehnten Funde.
