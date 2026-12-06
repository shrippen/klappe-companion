# QA-Runde 3, Klappe Companion, 05.12.2026, Stand 9d5e5d8 (Desktop-Build vom 05.12., 20:55)

Zwei Personas, Abläufe statt einzelner Felder: Löschen und Zurückholen, „Nächster Take“ aus
einem alten Take, freies Umsehen, Sprachwechsel. Sitzungen `scripts/qa-session.sh` (412 × 915,
P1 Deutsch, P2 Englisch, leerer Datenordner). Die Testpersonen liefen als eigene Sitzungen
außerhalb des Repos, ohne Code und Planung.

## Kurz

Beide kamen durch alle Aufgaben, zweimal mit Umweg. „Nächster Take“ aus einem alten Take legt
richtig den nächsten freien Take an, der Papierkorb holt einen Take mit seinen Werten zurück, der
Sprachwechsel wirkt sofort. Am meisten stören wieder „−/+“ an der Take-Nummer (beide Personas,
zum dritten Mal) und dass ein gelöschter Take nach Ablauf von „Rückgängig“ nur über die
Einstellungen zu finden ist.

## Die wichtigsten Funde

1. Q1-01 (mittel) „−/+“ nummerieren den Take um; beide Personas, wieder als Blättern verstanden.
2. Q3-01 (mittel) Ein Haken, gesetzt und wieder entfernt, lässt „1 geändert“ und Δ stehen.
3. Q3-02 (mittel) Ein gelöschter Take ist nach „Rückgängig“ nur über Einstellungen → Papierkorb zu finden.
4. Q3-03 (niedrig) „Offen“ führt die doppelte Klappe unter „Fehlt:“.
5. Q3-04 (niedrig) Zwei gleich nummerierte Takes sind in „Alle Takes“ und „Offen“ nicht zu unterscheiden.
6. Q3-05 (niedrig) Ein nachgetragener Wert gilt nur für den einen Take; die Folgetakes, die ihn übernommen hätten, bleiben offen.
7. Q3-06 (niedrig) Fachwörter und Zeichen ohne Erklärung (Δ, orange Ränder, „=“ in „Was abgefragt wird“, „Splat-Spanne“).
8. Q3-07 (niedrig) Im Englischen „12/05“ am Take, sonst „2026-12-05“; „DT01“ ist für eine englische Nutzerin unklar.

## Aufgaben

| Aufgabe | Persona | Ausgang |
|---|---|---|
| DT02 mit zwei Takes 4/1 | P1 | erreicht |
| Take löschen und zurückholen | P1 | mit Umweg: „Rückgängig“ war weg, zurück über Einstellungen → Papierkorb (Q3-02) |
| Ersten Take ansehen, von dort den nächsten anlegen | P1 | mit Umweg: erst „−“ (Q1-01), dann „⋯ → Alle Takes“; „Nächster Take“ legte richtig Take 3 an |
| F01 freies Ausprobieren | P1 | Lücken über „Offen“ nachgetragen (Q3-05) |
| Projekt, Drehtag, zwei Takes 2/1 | P2 | erreicht |
| F02 zehn Minuten umsehen | P2 | Funde Q3-01, Q3-03, Q3-06, Q3-07 |
| Sprache auf Deutsch und zurück | P2 | erreicht |

## Funde

### Q1-01 „−/+“ nummerieren den Take um (dritte Runde)
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | mittel |
| Wo | P1 (shot-068 bis -076), P2 (shot-035 bis -042) |
| Getan / Gesehen / Erwartet | Beide tippten „−“, um den vorigen Take anzusehen; der offene Take wurde Take 1, mit „Die Klappe kommt im Drehtag doppelt vor“. Erwartet: blättern. |
| Nachgeprüft | ja (Runde 1) |
| Einordnung | so im Lastenheft (LF-10). Drei Personas in drei Runden verstanden es als Blättern. |
| Status | behoben (#75) |

### Q3-01 Haken gesetzt und wieder entfernt bleibt „geändert“
| Feld | Inhalt |
|---|---|
| Art | Fehler |
| Stufe | mittel |
| Wo | P2 F02 (shot-078, -080) |
| Getan / Gesehen / Erwartet | Take 2 „wie Take 1 · unverändert“, „Stativ“ angetippt und wieder abgetippt: „1 geändert“, Δ und Randstreifen bleiben. Erwartet: wieder „unverändert“. |
| Nachgeprüft | ja |
| Einordnung | Ein nie gesetzter Haken und ein abgewählter gelten als verschieden. Die Regel „was sich geändert hat“ liegt in Klappes Datenblatt (PR in Klappe). |
| Status | behoben (Klappe #530, hier mit #78) |

### Q3-02 Gelöschter Take nur über die Einstellungen zu finden
| Feld | Inhalt |
|---|---|
| Art | Reibung |
| Stufe | mittel |
| Wo | P1 (shot-039 bis -061) |
| Getan / Gesehen / Erwartet | Take gelöscht, „Take gelöscht · Rückgängig“ verschwand. Gesucht in „⋯“, „Alle Takes“, „Drehtag“; gefunden unter ☰ → Einstellungen → Papierkorb. Erwartet: dort, wo die Takes sind. |
| Nachgeprüft | nein (Bilder geprüft) |
| Einordnung | Der Papierkorb ist eine Seite der Einstellungen (LF-63); ein Weg aus „Alle Takes“ fehlt. Gehört zur offenen Frage, ob Papierkorb Hülle oder Modul ist. |
| Status | behoben (#70) |

### Q3-03 Doppelte Klappe unter „Fehlt:“
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | niedrig |
| Wo | P2 (shot-039) |
| Getan / Gesehen / Erwartet | „Missing: Colour temperature, …, The slate appears twice in the shooting day“. Erwartet: die Warnung getrennt von den fehlenden Werten. |
| Nachgeprüft | ja (Bild) |
| Status | behoben (#69): doppelte Klappe als Warnung |

### Q3-04 Gleich nummerierte Takes nicht unterscheidbar
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | niedrig |
| Wo | P1 (shot-073), P2 (shot-039) |
| Getan / Gesehen / Erwartet | Nach „−“ (Q1-01) zweimal „4/1 T1 · offen 21:02“ bzw. „2/1 T1“. Erwartet: erkennen, welcher der falsch nummerierte ist. |
| Nachgeprüft | ja (Bild) |
| Einordnung | Folge von Q1-01; entfällt, wenn „−/+“ nicht mehr umnummeriert. |
| Status | behoben (#75) |

### Q3-05 Nachgetragener Wert nur im einen Take
| Feld | Inhalt |
|---|---|
| Art | Reibung |
| Stufe | niedrig |
| Wo | P1 F01 (shot-090 bis -092) |
| Getan / Gesehen / Erwartet | Bei T1 FPS 25 nachgetragen; T2 und T3 („wie Take 1/2“) fehlen weiter FPS. Erwartet: Angebot, den Wert in die unveränderten Folgetakes zu übernehmen. |
| Nachgeprüft | nein (Bilder geprüft) |
| Einordnung | Neue Regel (Lastenheft); wäre eine Änderung in Klappes Datenblatt. |
| Status | behoben (#78): Angebot „Auch in die folgenden Takes eintragen?“ |

### Q3-06 Fachwörter und Zeichen ohne Erklärung
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | niedrig |
| Wo | P2 F02 (shot-016, -059, -078) |
| Getan / Gesehen / Erwartet | Δ, orange Ränder, „= Zahl“ in „Was abgefragt wird“, „Splat-Spanne bis zur Licht-Warnung“, dass „Kamerahöhe“ erst mit „Stativ“ erscheint. Erwartet: kurze Erklärung wie beim leeren Splat-Reiter. |
| Nachgeprüft | nein (Bilder geprüft) |
| Einordnung | Ayla ist Neuling (P2); Lena verstand die Zeichen. |
| Status | behoben (#76) |

### Q3-07 Datum und Drehtagname im Englischen
| Feld | Inhalt |
|---|---|
| Art | kosmetisch |
| Stufe | niedrig |
| Wo | P2 (shot-008, -016, -032) |
| Getan / Gesehen / Erwartet | Take „12/05 21:02“, Kopf „2026-12-05“; Vorschlag „DT01“. Erwartet: ein Datumsformat; ein englischer Name für den Drehtag. |
| Nachgeprüft | nein (Bilder geprüft) |
| Status | behoben (#73): Datum englisch; „DT01“ bleibt, weil gleichnamige Drehtage zweier Geräte zusammengeführt werden (Entscheidung des Eigentümers) |

## Wieder gefunden aus Runde 2

- Q2-02 Objektiv-Dialog ohne Cursor (P1 shot-011 bis -014): Behebung in #61, wartet auf die Wahl.
- Q2-03 „Zurück“ aus den Einstellungen führt zur Projektliste (P1 shot-064 bis -066, P2 shot-050).
- Q2-04 Löschfrage nennt den Take nicht (P1 shot-037).
- Q1-04 Der Reiter „Takes“ zeigt beim alten Take den letzten (P1 shot-081, -087).

## Nicht bestätigt

- Einstellungen ließen sich nicht durch Wischen scrollen (P1, P2, auch Runde 2): auf dem Pixel 4 scrollt die Seite mit dem Finger; in der Testsitzung bewegt ein Ziehen mit der Maus sie nicht. Grenze des Werkzeugs (`qactl.py drag` zieht mit der Maus), kein Fehler der App.
- Eingabetaste schloss den Projektdialog nicht (P1): in der Nachprüfung schloss sie ihn; kurz nach dem Start reagieren Dialoge verzögert (wie Runde 2).

## Nicht getestet

Export und Sicherung (bewusst nicht angetippt), Splats, neue Einstellung aus einem laufenden Take,
Filter, Fokuswerte, Klappe-Konto, helle Darstellung, Neustart der App.

## Vorfälle (Testumgebung)

Keine.
