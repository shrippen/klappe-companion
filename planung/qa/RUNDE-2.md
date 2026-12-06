# QA-Runde 2, Klappe Companion, 05.12.2026, Stand 0da4c09 (Desktop-Build vom 05.12., 19:55)

Drei Personas, je vier bis fünf Aufgaben, Sitzungen `scripts/qa-session.sh` (P1 und P2 412 × 915,
P3 360 × 780; P1 und P3 Deutsch, P2 Englisch; leerer Datenordner). Die Testpersonen liefen als
eigene Sitzungen außerhalb des Repos, ohne Code und Planung.

## Kurz

Projekt, Drehtag, Takes, Scan, Objektiv, Löschen mit „Rückgängig“, die Liste des Offenen und das
Zusammenlegen doppelter Projekte gelangen allen. Den Fokus konnte niemand eintragen: Das Feld fehlte
in der App, ein Fehler aus #56, inzwischen behoben (#60). Am meisten verunsicherten das Umnummerieren
mit „−/+“ (wie in Runde 1) und Dialoge, die ihren Gegenstand nicht nennen.

## Die wichtigsten Funde

1. Q2-01 (hoch) Fokusfelder fehlten im Take. Behoben in #60.
2. Q1-01 (mittel) „−/+“ nummerieren den offenen Take um; wieder gefunden (P2). Weiter offen.
3. Q2-02 (mittel) Der Objektiv-Dialog öffnet ohne Cursor. Behebung liegt bereit (#61).
4. Q2-03 (mittel) „Zurück“ aus den Einstellungen führt zur Projektliste, nicht zum Take.
5. Q2-04 (mittel) Löschfrage nennt den Take nicht.
6. Q2-05 (niedrig) „Wie Take 1 · unverändert“, obwohl der Scan neu dazukam; Auswahl zeigt nur „S1“, nicht den Raum.
7. Q2-06 (niedrig) Ein neues Objektiv „50mm Anamorphic 2x“ steht auf „Sphärisch“, Brennweite leer.
8. Q2-07 (niedrig) Umbenennen auf einen vorhandenen Projektnamen ohne Rückfrage; beim Zusammenlegen sind die beiden Einträge nicht unterscheidbar.

## Aufgaben

| Aufgabe | Persona | Ausgang |
|---|---|---|
| A01 Drehtag DT01 für „Nachtfalter“ | P1 | erreicht (DT01 vorgeschlagen, Q1-03 behoben) |
| A02 Erster Take 12/1 mit allen Werten | P1 | Werte erreicht, Fokus nicht gefunden (Q2-01); Objektiv aus dem Take gewählt (Q1-02 behoben) |
| A04 Neue Einstellung, anderes Objektiv, HDRI | P1 | erreicht |
| A05 Fokus bis unendlich | P1 | nicht gefunden (Q2-01) |
| Vorbereitung: Projekt, Drehtag, Take 5/2 | P2 | erreicht |
| A06 Scan, Nikon-Fotos fehlen, nächste Takes dazu | P2 | erreicht (S1 am nächsten Take vorbelegt) |
| A07 Take zu viel rückgängig machen | P2 | erreicht |
| A08 Anamorphotisches 50 mm | P2 | erreicht, Optik blieb „sphärisch“ (Q2-06) |
| A13 Fokus in Fuß, 8 ft | P2 | Einheit umgestellt, Feld nicht gefunden (Q2-01) |
| Vorbereitung: Drehtag mit zwei Takes | P3 | erreicht |
| A09 Was fehlt heute noch? | P3 | erreicht |
| A10 Daten des Drehtags als Datei | P3 | nicht prüfbar (Speicherdialog der Testumgebung) |
| A11 Sicherung ablegen | P3 | nicht prüfbar (Speicherdialog der Testumgebung) |
| K02 Doppeltes Projekt zusammenführen | P3 | mit Umweg (Q2-07) |

## Nachprüfung der Funde aus Runde 1

| Fund | Ergebnis |
|---|---|
| Q1-01 „−/+“ nummerieren den Take um | wieder gefunden: P2 tippte auf Take 2 „−“, um Take 1 anzusehen; „1“ und „The slate appears twice in the shooting day“, „+“ stellte 2 wieder her (P2 shot-041, -044, -047). Weiter offen (Entscheidung). |
| Q1-02 Erstes Objektiv aus dem Take | behoben: angelegt und gleich gewählt (P1 shot-024 bis -030; Nachprüfung). Brennweite aus dem Namen weiter offen (Q2-06). |
| Q1-03 „(DT05)“ in der Frage nach dem Drehtag | behoben: „DT01“ vorgeschlagen (P1 shot-009). |
| Q1-04 Früherer Take sieht aus wie der laufende | nicht geprüft; P2 sah beim geöffneten Take 1 unten weiter „5/2 T3“ (P2 shot-159). Weiter offen. |
| Q1-05 Frühere Takes schwer zu finden | nicht geprüft; P2 fand „⋯ → All takes“ erst nach dem Umweg über „−“. Weiter offen. |
| Q1-06 Gewähltes „Nein“ kaum zu erkennen | behoben: „Nein“ gewählt gelb wie jede Wahl, von P1 nicht mehr bemängelt (P1 shot-079). |
| Q1-07 Fokusfelder ohne Einheit | nicht prüfbar: Feld fehlte (Q2-01); in der Nachprüfung mit #60 „m“ neben dem Feld. |

## Funde

### Q2-01 Fokusfelder fehlen im Take
| Feld | Inhalt |
|---|---|
| Art | Fehler |
| Stufe | hoch |
| Wo | P1 A02, A05; P2 A13 |
| Getan / Gesehen / Erwartet | Take gesucht, gewischt, „Was abgefragt wird“ geöffnet: „Fokus Start = Entfernung“ eingeschaltet, im Take kein Feld. Erwartet: „Fokus von“ und „bis“ mit Einheit (LF-14, LF-18). |
| Beleg | P1 shot-116, -163; P2 shot-112, -137, -151 |
| Nachgeprüft | ja; `app.log`: „DistanceCell.qml: No such file or directory“ |
| Einordnung | Fehler aus #56: die Datei fehlte im Programm, die Tests luden sie aus dem Quellordner. |
| Status | behoben (#60), mit Test, der jede Seite im Programm verlangt |

### Q2-02 Objektiv-Dialog ohne Cursor
| Feld | Inhalt |
|---|---|
| Art | Reibung |
| Stufe | mittel |
| Wo | P1 A02 |
| Getan / Gesehen / Erwartet | „+ Objektiv“: leeres Feld ohne Cursor, Getipptes geht verloren. Erwartet: sofort tippen. |
| Beleg | P1 shot-022, -024 |
| Nachgeprüft | ja |
| Einordnung | Der Knopf holte sich den Fokus nach dem Öffnen des Dialogs zurück; betrifft jeden Knopf, der einen Dialog öffnet. |
| Status | Behebung bereit (#61), wartet auf die Wahl des Eigentümers |

### Q2-03 „Zurück“ aus den Einstellungen führt zur Projektliste
| Feld | Inhalt |
|---|---|
| Art | greift nicht ineinander |
| Stufe | mittel |
| Wo | P1 (shot-117 bis -124), P2 (shot-091) |
| Getan / Gesehen / Erwartet | Aus dem Take über das Seitenmenü in die Einstellungen, „‹“: Projektliste mit „Weiter: …“. Erwartet: zurück zum Take. |
| Nachgeprüft | ja |
| Einordnung | Navigation der Hülle (Seitenmenü ersetzt den Stapel); gehört zum Umbau der Hülle für weitere Module. |
| Status | offen |

### Q2-04 Löschfrage nennt den Take nicht
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | mittel |
| Wo | P2 A07 |
| Getan / Gesehen / Erwartet | „⋯“ → „Take löschen“: „Den Take löschen?“. Erwartet: „Take 5/2 T3 löschen?“. |
| Beleg | P2 shot-053 bis -056 |
| Nachgeprüft | ja |
| Status | offen |

### Q2-05 Vergleich und Auswahl beim Scan
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | niedrig |
| Wo | P2 A06 |
| Getan / Gesehen / Erwartet | Nach dem Scan „Nächster Take“: „Wie Take 1 · unverändert“, S1 gewählt, Take 1 hatte keinen Scan. Die Wahl zeigt nur „S1“, nicht „Kitchen“. Erwartet: Hinweis, dass der Scan neu ist; Raumname. |
| Beleg | P2 shot-038, -041, -159 |
| Nachgeprüft | nein (Bilder geprüft) |
| Status | behoben (#78): der Scan gilt als Änderung, die Auswahl nennt den Raum |

### Q2-06 Neues Objektiv: Optik und Brennweite nicht aus dem Namen
| Feld | Inhalt |
|---|---|
| Art | Reibung |
| Stufe | niedrig |
| Wo | P2 A08; P1 A02 (Brennweite leer bei „32 mm“) |
| Getan / Gesehen / Erwartet | „50mm Anamorphic 2x“ angelegt: „Sphärisch“ vorgewählt, Brennweite leer. Erwartet: Optik abgefragt oder als fehlend markiert. |
| Beleg | P2 shot-080, -083; P1 shot-180 |
| Nachgeprüft | nein (Bilder geprüft) |
| Einordnung | Vorschlag aus Runde 1 (Brennweite aus dem Namen) ebenfalls offen. |
| Status | offen |

### Q2-07 Doppelte Projekte: Umbenennen und Zusammenlegen
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | niedrig |
| Wo | P3 K02 |
| Getan / Gesehen / Erwartet | Umbenennen von „Nachtfalter 2“ in „Nachtfalter“ ohne Rückfrage (Anlegen fragt). Beim Zusammenlegen zwei gleiche Zeilen ohne Zahl der Tage oder Takes; danach zwei DT01, die einzeln zusammengelegt werden. Erwartet: Warnung beim Umbenennen, unterscheidbare Einträge, Hinweis auf den zweiten Schritt. |
| Beleg | P3 shot-095 bis -110 |
| Nachgeprüft | nein (Bilder geprüft) |
| Status | offen |

## Nicht bestätigt

- Export und Sicherung ohne Bestätigung von Ort und Inhalt (P3): Auf dem Desktop öffnet sich ein Dateidialog der Testumgebung, der bei 360 px abgeschnitten war; auf dem Handy speichert Android. Nachzuprüfen auf dem Gerät.
- „OK“ und Eingabetaste in den ersten Namensdialogen wirkten erst nach mehreren Versuchen (P1, P2, P3). Nur kurz nach dem Start, später sofort; drei Sitzungen liefen gleichzeitig. In der Nachprüfung schloss die Eingabetaste den Dialog. Nachzuprüfen auf dem Gerät gleich nach dem Start.
- Wischen in den Einstellungen bei 360 px bewegte die Seite nicht (P3); vermutlich die Wischsimulation.
- „Nichts offen“ trotz fehlender Werte (P1): folgte aus Q2-01; „Kamerahöhe“ ist Pflicht nur mit Stativ und erscheint erst dann.

## Nicht getestet

Undo selbst, Papierkorb, Filter, Konto und Abgleich mit Klappe, Sprach- und Themenwechsel,
Inhalt der ZIP-Datei und der Sicherung, Import einer Sicherung, „Nächster Take“ aus einem alten
Take, Fokus (Feld fehlte).

## Vorfälle (Testumgebung)

Keine. Zwei Testpersonen lasen `actions.log` und `session.log` im eigenen Arbeitsordner, um den
Verzug zu verstehen; P1 machte über 200 Bilder bei rund 60 Eingaben.
