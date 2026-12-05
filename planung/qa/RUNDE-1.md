# QA-Runde 1, Klappe Companion, 05.12.2026, Stand f2e0cd9 (Desktop-Build vom 05.12., 00:09)

Probelauf: eine Persona (P1 Lena Hofmann, VFX-Supervisorin), drei Aufgaben, 79 Aktionen,
Sitzung `scripts/qa-session.sh` (412 × 915, Deutsch, leerer Datenordner). Die Testperson lief
als eigene Sitzung außerhalb des Repos, ohne Code und Planung.

## Kurz

Lena legte Projekt und Drehtag an und hielt vier Takes mit allen Werten fest; „Nächster Take“
mit Übernahme und der Hinweis „1 GEÄNDERT“ funktionierten wie erhofft. Am meisten Zeit kostete
das erste Objektiv, das sie mitten im Take anlegen musste. Am meisten verunsicherte sie, dass
„−“ neben der Take-Nummer den offenen Take umnummeriert, statt zum vorigen zu blättern.

## Die wichtigsten Funde

1. Q1-01 (mittel) „−“/„+“ an der Take-Nummer nummerieren den offenen Take um; erwartet war Blättern.
2. Q1-02 (mittel) Das erste Objektiv mitten im Take anzulegen braucht neun Schritte und wählt es nicht.
3. Q1-06 (mittel) Ein gewähltes „Nein“ ist kaum von einem nicht gewählten zu unterscheiden.
4. Q1-04 (mittel) Ein früherer Take sieht aus wie der laufende.
5. Q1-05 (niedrig) Frühere Takes nur über „⋯“; die Liste zeigt keine Werte; der Reiter „Takes“ tut auf der Take-Seite nichts.
6. Q1-03 (niedrig) Die Frage nach dem ersten Drehtag nennt „(DT05)“.
7. Q1-07 (niedrig) Fokusfelder ohne Einheit.

## Aufgaben

| Aufgabe | Persona | Ausgang |
|---|---|---|
| A01 Drehtag DT01 für „Nachtfalter“ anlegen | P1 | erreicht |
| A02 Erster Take 12/1 mit allen Werten | P1 | mit Umweg (Objektiv erst anlegen, Q1-02) |
| A03 Drei weitere Takes, beim dritten Blende 4 | P1 | erreicht |

## Funde

### Q1-01 „−“/„+“ nummerieren den offenen Take um
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | mittel |
| Wo | P1, A03, nach Take 4 |
| Getan / Gesehen / Erwartet | „−“ auf Take 4 getippt, um Take 3 nachzusehen. Gesehen: „TAKE 3“, weiter Blende 4 mit Δ, „Die Klappe kommt im Drehtag doppelt vor“, „OFFEN 2“. Erwartet: zum vorigen Take blättern. |
| Beleg | shot-087, shot-090, shot-095 |
| Nachgeprüft | ja (Bild; Code: `−/+` ändern die Take-Nummer, LF-10 „Take mit −/+ änderbar“) |
| Einordnung | so im Lastenheft gefordert (LF-10, LF-16 warnt die doppelte Klappe); für eine geübte Nutzerin trotzdem missverständlich. Entscheidung des Eigentümers: Umnummerieren behalten, nur deutlicher machen, oder `−/+` zum Blättern und Umnummerieren hinter einen Tipp auf die Nummer legen. |
| Status | offen (Entscheidung) |

### Q1-02 Erstes Objektiv anlegen mitten im Take
| Feld | Inhalt |
|---|---|
| Art | Reibung |
| Stufe | mittel |
| Wo | P1, A02, erster Take |
| Getan / Gesehen / Erwartet | „Noch kein Objektiv ›“, „+ Objektiv“, Name „32 mm“, Brennweite getrennt eingeben, in der Liste antippen öffnet wieder die Bearbeitung, zweimal zurück, Chip „32 MM“ antippen: neun Schritte. Brennweite blieb trotz Name „32 mm“ leer. Erwartet: anlegen, damit gewählt, zurück im Take. |
| Beleg | shot-010 bis shot-027 |
| Nachgeprüft | ja (Bilder) |
| Einordnung | vorhanden, aber umständlich (LF-44). |
| Status | behoben in diesem PR: „+ Objektiv“ am Take fragt den Namen, legt an und wählt (drei Schritte). Offen als Vorschlag: Brennweite aus einem Namen wie „32 mm“ vorbelegen. |

### Q1-03 „(DT05)“ in der Frage nach dem ersten Drehtag
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | niedrig |
| Wo | P1, A01 |
| Getan / Gesehen / Erwartet | „+ Neuer Drehtag“ ohne Drehtag. Gesehen: „NAME DES DREHTAGS (DT05)“, leeres Feld. Erwartet: DT01 als Vorschlag im Feld. |
| Beleg | shot-006 |
| Nachgeprüft | ja (Bild; Katalog `ui.day.name`) |
| Einordnung | Beispiel im Text liest sich wie ein Zählerstand. |
| Status | offen, folgt: Vorschlag des nächsten Namens im Feld (`DT01`, nach `DT05` `DT06`) in Klappe #521, danach hier mit der neuen Revision, Beispiel aus dem Text entfernt |

### Q1-04 Ein früherer Take sieht aus wie der laufende
| Feld | Inhalt |
|---|---|
| Art | fehlt in der Oberfläche |
| Stufe | mittel |
| Wo | P1, A03, Take 3 über „Alle Takes“ geöffnet |
| Getan / Gesehen / Erwartet | Gleiche Maske mit „Nächster Take“; nur unten klein „12/1 T4“. Erwartet: deutlicher Hinweis, dass es ein früherer Take ist. |
| Beleg | shot-098, shot-101 |
| Nachgeprüft | ja (Bild) |
| Einordnung | nicht im Lastenheft; Vorschlag: Hinweis „früherer Take · zum letzten“ im Kopf. |
| Status | offen (Vorschlag) |

### Q1-05 Frühere Takes schwer zu finden, Liste ohne Werte
| Feld | Inhalt |
|---|---|
| Art | Reibung |
| Stufe | niedrig |
| Wo | P1, A03 |
| Getan / Gesehen / Erwartet | Reiter „Takes“ auf der Take-Seite änderte nichts; „⋯“ → „Alle Takes“ zeigt nur Klappe und Uhrzeit. Erwartet: über „Takes“ zur Liste, mit den geänderten Werten wie auf dem Zettel. |
| Beleg | shot-087, shot-098 |
| Nachgeprüft | ja (Bilder; LF-02: der Reiter öffnet den letzten Take) |
| Einordnung | Reiter wie gefordert; die Liste könnte je Take zeigen, was sich geändert hat. |
| Status | offen (Vorschlag) |

### Q1-06 Gewähltes „Nein“ kaum zu erkennen
| Feld | Inhalt |
|---|---|
| Art | kosmetisch → Fehler (Zustand nicht lesbar) |
| Stufe | mittel |
| Wo | P1, A02, HDRI |
| Getan / Gesehen / Erwartet | „Nein“ gewählt. Gesehen: nur etwas heller grau als „Ja“. Erwartet: auf einen Blick sehen, was festgehalten ist. |
| Beleg | shot-066 |
| Nachgeprüft | ja (Bild; `YesNoCell.qml`: „Nein“ gewählt nur in `tint2Color`) |
| Einordnung | Ja und Nein werden gewählt gleich deutlich gezeigt wie eine gewählte Auswahl. |
| Status | behoben in diesem PR |

### Q1-07 Fokusfelder ohne Einheit
| Feld | Inhalt |
|---|---|
| Art | fehlt in der Oberfläche |
| Stufe | niedrig |
| Wo | P1, A02 |
| Beleg | shot-063, shot-066 |
| Nachgeprüft | ja (Bild) |
| Einordnung | im getesteten Stand Fokus noch Text; der PR „Fokus als Entfernung“ zeigt die Einheit (m oder ft) am Feld und ∞ als eigenen Knopf. |
| Status | offen, folgt mit #56 (Fokus als Entfernung: Einheit am Feld, ∞ als eigener Knopf) |

## Nicht bestätigt

- Einzelne Tipps zeigten erst beim zweiten Mal Wirkung (ISO-Schnellwert, Fokusfeld; shot-033/034, shot-060/063). Die Testperson vermutet selbst die Verzögerung der Sitzung (Rechner unter hoher Last); nicht reproduziert.

## Nicht getestet

Splats, Filter, Fokusring, Stativ, Einstellungen, Export, Neustart, „Nächster Take“ aus einem alten Take, „Take löschen“.

## Vorfälle (Testumgebung)

Keine. Die Testperson durfte `bericht.md` nicht schreiben (Rechte der Sitzung) und gab den Bericht als Ausgabe zurück.
