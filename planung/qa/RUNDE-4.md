# QA-Runde 4, Klappe Companion, 11.12.2026, Stand b2e7bf7

Drei Personas nacheinander auf einem echten Telefon (Pixel 4, auf Wunsch des Eigentümers), in der
getrennten App „Companion Messung“ mit demselben Stand. Die echte App und ihre Daten blieben
unberührt: Das Bedienwerkzeug sah und tippte nur, solange die Test-App vorn war, bis auf einen Tipp
(„Vorfälle“). Vor der Kamera lag grünes Papier. Die Testpersonen liefen als eigene Sitzungen
außerhalb des Repos.

## Kurz

Takes festhalten, Lücken finden, löschen und zurückholen, den Tag abschließen und die grüne Wand
messen gelang allen. Der Knopf FOTO im Take tut nichts, und nach einem Foto stürzt die App manchmal
ab. Am meisten stört sonst, dass eine Wandmessung zu keiner Einstellung gehört und abends schwer zu
finden und zu deuten ist.

## Die wichtigsten Funde

1. Q4-01 (hoch) FOTO im Take öffnet keine Kamera und sagt nichts; die Kamera bleibt dabei an.
2. Q4-02 (hoch) Nach einem Foto stürzt die App manchmal ab (2 von rund 33).
3. Q4-03 (hoch) Eine Wandmessung nennt weder Film noch Einstellung und ist schwer zu finden.
4. Q4-04 (mittel) Die gespeicherte Messung sagt nicht mehr, wo die Wand ungleich ist.
5. Q4-05 (mittel) Verglichen wird mit einer alten Graukarte, ohne es beim Messen zu sagen.
6. Q4-06 (mittel) Die Frage „Auch in die folgenden Takes eintragen?“ liegt über den Reitern.
7. Q4-07 (mittel) Das Bildfeld hängt an: aus 12 und „14“ wird 1214.
8. Q4-08 (mittel) Der Sicherung fehlen Fotos und Lichtmessungen, der ZIP die Lichtmessungen; keine
   von beiden sagt es.
9. Q4-09 (mittel) Die Tastatur verdeckt das Feld, in das man schreibt.
10. Q4-10 (mittel) „Offene Punkte ✓ erledigt“, darunter „Offen: 6“.

## Aufgaben

| Aufgabe | Persona | Ausgang |
|---|---|---|
| Film, Drehtag, drei Takes 12/1 | P1 | erreicht |
| Nach dem Neustart Take 4 mit Blende 4 | P1 | erreicht, vier Tipps |
| Foto zum Take | P1 | mit Umweg: FOTO im Take tat nichts (Q4-01), über die Startseite ging es, danach Absturz (Q4-02) |
| Grüne Wand prüfen | P1 | erreicht |
| Messung festhalten und wiederfinden | P1 | mit Umweg: an fünf Stellen gesucht (Q4-03) |
| Bild 14/1 mit anderem Objektiv | P1 | mit Umweg: Bildfeld (Q4-07) |
| F01 freies Ausprobieren | P1 | Farbtemperatur nachgetragen (Q4-06) |
| F03 Handy übernehmen, letzte Blende finden | P2 | erreicht |
| Take löschen und zurückholen | P2 | erreicht |
| Grüne Wand für Lena beurteilen | P2 | erreicht, Antwort unsicher (Q4-04, Q4-05) |
| Passt die Wand zum Licht der Person? | P2 | erreicht (wusste danach, was sie braucht) |
| A16 Zugangsdaten eintragen | P2 | erreicht, Ergebnis nicht gesehen (Q4-09) |
| F02 umsehen | P2 | Funde Q4-11 bis Q4-15 |
| A09 Was fehlt? | P3 | erreicht |
| A10 Tag als Datei weitergeben | P3 | erreicht (bis zum Teilen-Fenster) |
| A14 Tag abschließen | P3 | erreicht |
| A11 Sicherung | P3 | erreicht (bis zum Teilen-Fenster) |
| Steckt die Wandmessung in der Weitergabe? | P3 | nicht gefunden: sie steckt nicht darin, und nichts sagt es (Q4-08) |
| Würde ich dem Programm meine Daten anvertrauen? | P3 | nur teilweise: Eingabe überstand den Neustart, Papierkorb offen (Abbruch, „Vorfälle“) |

## Funde

### Q4-01 FOTO im Take tut nichts
| Feld | Inhalt |
|---|---|
| Art | Fehler |
| Stufe | hoch |
| Wo | P1, Foto zum Take (p1, shot-028 bis -035) |
| Getan / Gesehen / Erwartet | Dreimal FOTO im Take getippt: zweimal fragte Android nach dem Standort, dann stand wieder der Take da, ohne Kamera und ohne Meldung. Erwartet: die Kamera (LF-79). |
| Nachgeprüft | ja, 16 von 16 Versuchen nach einem Neustart über „TAKE“ |
| Einordnung | Die Seite wird nicht geöffnet, weil der Knopf den Seitenstapel nicht findet (`PageCache.qml:188` meldet es). Vermutlich seit die Tagesseite vorab gebaut wird (`6ecac2d`, 08.12.); am Gerät nicht geprüft. Die Kamera läuft dabei schon und bleibt an. Über FOTO auf der Startseite geht es. |
| Status | behoben (#154) |

### Q4-02 Nach einem Foto stürzt die App manchmal ab
| Feld | Inhalt |
|---|---|
| Art | Fehler |
| Stufe | hoch |
| Wo | P1 (p1, shot-037, -038), Nachprüfung 11:31 |
| Getan / Gesehen / Erwartet | AUSLÖSEN getippt, kurz darauf der Startbildschirm des Telefons. Lenas Foto war gespeichert. |
| Nachgeprüft | ja: 2 Abstürze bei rund 33 Fotos, beide ein bis zwei Sekunden nach dem Schließen der Kamera. Wandmessung: 0 bei 15. |
| Einordnung | Der Absturz (SIGBUS) liegt in Androids Grafikteil (`libgui`, `onTransactionCompleted`), der nach dem Schließen der Vorschau noch etwas zurückruft. Mit Androids Speicherprüfung gefunden: Qt benutzt die gelöschte Vorschau weiter. Dass die zwei Abstürze der Runde daher kommen, ist naheliegend, nicht bewiesen. |
| Status | behoben (#157) |

### Q4-03 Eine Wandmessung gehört zu nichts
| Feld | Inhalt |
|---|---|
| Art | greift nicht ineinander |
| Stufe | hoch |
| Wo | P1 (p1b, shot-010 bis -032), P3 (p3, shot-022 bis -025) |
| Getan / Gesehen / Erwartet | „Festhalten“ legt „Setup 6 · 11:09 · 30 %“ ab, ohne Film, Bild und Einstellung. Lena suchte beim Take, im Export, in „Alle Takes“ und bei den Splats; gefunden hat sie die Messung unter „Licht“, unter sieben Häkchen. Piet sah einen abgeschnittenen Namen. |
| Nachgeprüft | ja |
| Einordnung | Bekannt (`ARCHITECTURE.md`, Known deviations); dass die Messung am Shot hängt, ist seit dem 10.12. entschieden. |
| Status | abgelehnt (Eigentümer, 11.12.2026: Die Messung dient nur dem Einleuchten am Set, sie muss nicht festgehalten werden) |

### Q4-04 Die gespeicherte Messung sagt weniger als die laufende
| Feld | Inhalt |
|---|---|
| Art | fehlt in der Oberfläche |
| Stufe | mittel |
| Wo | P1 (p1b, shot-007 bis -010, -030), P2 (p2, shot-020 bis -023) |
| Getan / Gesehen / Erwartet | Beim Messen: „Oben 1,0 Blenden zu dunkel“, „Links 0,6 Blenden zu hell“. Gespeichert fehlen beide Sätze; „✓ Festgehalten“ verdrängt einen davon schon beim Messen. Ayla fehlte ein Urteil, das sie Lena zurufen kann. |
| Nachgeprüft | ja, an den Bildern derselben Messung |
| Einordnung | Anzeige |
| Status | abgelehnt (Eigentümer, 11.12.2026: Die Messung dient nur dem Einleuchten am Set, sie muss nicht festgehalten werden) |

### Q4-05 Alte Graukarte ohne Hinweis
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | mittel |
| Wo | P1 um 11:09 (p1b, shot-007), P2 um 11:17 (p2, shot-020 bis -023) |
| Getan / Gesehen / Erwartet | „Wand gegen Graukarte“ stand erst bei +0,1, acht Minuten später bei −2,4 bis −2,0. Die Karte war von 10:22. Die Messseite nennt ihr Alter nicht. |
| Nachgeprüft | ja; auf den Bildern hat sich das Licht im Raum sichtbar geändert, darum ist kein Messfehler belegt |
| Einordnung | Ändert sich das Licht, gilt die Karte nicht mehr; das sagt die App nicht. |
| Status | abgelehnt (Eigentümer, 11.12.2026: Die Messung dient nur dem Einleuchten am Set, sie muss nicht festgehalten werden) |

### Q4-06 Die Frage liegt über den Reitern
| Feld | Inhalt |
|---|---|
| Art | Reibung |
| Stufe | mittel |
| Wo | P1 (p1b, shot-061 bis -063) |
| Getan / Gesehen / Erwartet | Lena trug bei T1 5600 K nach und tippte auf „Offen“. Dort lag gerade „Auch in die folgenden Takes eintragen? (3)“; ihr Tipp traf „Eintragen“. Drei Takes waren geändert, ohne dass sie es merkte. |
| Nachgeprüft | ja, an Bild und Koordinate; Lenas Deutung „ändert still“ stimmt nicht |
| Einordnung | Lage der Einblendung; es fehlt auch eine Bestätigung mit „Rückgängig“. |
| Status | behoben (#155) |

### Q4-07 Das Bildfeld hängt die Eingabe an
| Feld | Inhalt |
|---|---|
| Art | Reibung |
| Stufe | mittel |
| Wo | P1 (p1b, shot-040 bis -047) |
| Getan / Gesehen / Erwartet | „Neue Einstellung“, Bild angetippt, „14“ geschrieben: „1214“. Erwartet: Die Zahl wird ersetzt. |
| Nachgeprüft | ja |
| Einordnung | Anzeige |
| Status | behoben (#155) |

### Q4-08 Export und Sicherung nennen ihren Inhalt nicht
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | mittel |
| Wo | P3 (p3, shot-005, -009, -016 bis -018) |
| Getan / Gesehen / Erwartet | Piet fand keine Angabe, was in ZIP und Sicherung steckt. Zwei ZIPs hießen `Nachtfalter_DT01.zip` und `Nachtfalter_DT01-2.zip`. „Sicherung importieren“ sagt vorher nicht, ob sie ersetzt oder ergänzt. |
| Nachgeprüft | ja |
| Einordnung | Nach `ARCHITECTURE.md` enthält die Sicherung keine Fotos und Sprachnotizen, und Lichtmessungen stecken weder in ihr noch in der ZIP. Der Import bietet „Zusammenführen“ und „Ersetzen“ mit Erklärung an, aber erst nach der Dateiwahl. |
| Status | behoben (#155) |

### Q4-09 Tastatur verdeckt das Feld, Meldung außer Sicht
| Feld | Inhalt |
|---|---|
| Art | Fehler |
| Stufe | mittel |
| Wo | P2 (p2, shot-034 bis -044), P1 (p1b, shot-060) |
| Getan / Gesehen / Erwartet | Im Abgleich liegt das angetippte Feld unter der Tastatur, im Take hinter der Kopfzeile. „Der Server ist nicht erreichbar …“ stand nach „Speichern und prüfen“ unterhalb des Bildes. |
| Nachgeprüft | Abgleich ja; Take an den Bildern |
| Einordnung | Die Seite rückt nicht nach. |
| Status | behoben (#155) |

### Q4-10 Tagesabschluss: Haken trotz Lücken
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | mittel |
| Wo | P3 (p3, shot-009, -034, -035, -041) |
| Getan / Gesehen / Erwartet | „Offene Punkte ✓ erledigt“, darunter „Offen: 6“. Danach ließ sich ein Wert ändern, ohne Hinweis auf der Take-Seite; erst der Export sagt „danach geändert“. |
| Nachgeprüft | ja |
| Einordnung | „erledigt“ meint: der Schritt lief. |
| Status | behoben (#155) |

### Q4-11 Das Menü „⋯“ geht links auf
| Feld | Inhalt |
|---|---|
| Art | Fehler |
| Stufe | niedrig |
| Wo | P1 (p1b, shot-019), P2 (p2, shot-004, -008), P3 (p3, shot-031) |
| Getan / Gesehen / Erwartet | „⋯“ rechts oben getippt, das Menü erscheint links oben über Titel und Menüknopf. |
| Nachgeprüft | ja |
| Einordnung | Es öffnet sich am Mauszeiger, den es auf dem Telefon nicht gibt. |
| Status | behoben (#155) |

### Q4-12 Neues Bild: übernommene Werte und „Wie Take 4“
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | niedrig |
| Wo | P1 (p1b, shot-054, -055), P2 (p2, shot-002) |
| Getan / Gesehen / Erwartet | 14/1 Take 1 zeigt „Wie Take 4“, gemeint ist 12/1 T4. Fokus, Blende und ISO sind übernommen, ohne dass man es ihnen ansieht. |
| Nachgeprüft | ja |
| Einordnung | Übernahme gewollt; es fehlt die Herkunft. |
| Status | behoben (#155) |

### Q4-13 NOTIZ auf der Startseite will sofort aufnehmen
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | niedrig |
| Wo | P2 (p2, shot-054 bis -056) |
| Getan / Gesehen / Erwartet | Ayla erwartete ein Textfeld, bekam die Frage nach dem Mikrofon, ging zurück und las in Rot, das Mikrofon sei nicht erlaubt. |
| Nachgeprüft | nein (keine Tonaufnahme im Raum des Eigentümers); die Bilder sind eindeutig |
| Einordnung | Im Take heißt derselbe Knopf „Sprachnotiz“. |
| Status | behoben (#155) |

### Q4-14 Die Kamera sagt nicht, für welchen Take
| Feld | Inhalt |
|---|---|
| Art | unverständlich |
| Stufe | niedrig |
| Wo | P1 (p1, shot-036, -037) |
| Getan / Gesehen / Erwartet | Die Seite heißt nur „Foto aufnehmen“. Erwartet: „12/1 T4“ vor dem Auslösen. |
| Nachgeprüft | ja |
| Einordnung | Anzeige |
| Status | behoben (#154) |

### Q4-15 Kleines
| Feld | Inhalt |
|---|---|
| Art | Reibung, kosmetisch |
| Stufe | niedrig |
| Wo | P1, P2, P3 |
| Getan / Gesehen / Erwartet | Die Take-Pfeile wirken ausgeschaltet (p2, shot-058). „Wiederherstellen“ meldet nichts (p2, shot-014). „Offen“ beginnt mit einem Hinweis zum Klappe-Projekt, dessen Ziel Piet auf der Projektseite nicht fand (p3, shot-003, -029). Beim Scrollen sind Felder an der Zeile „Zuletzt“ hart angeschnitten (p1, shot-017). Ein neues Objektiv will Name und Brennweite (p1, shot-010 bis -014). |
| Nachgeprüft | ja, an den Bildern mehrerer Personas |
| Einordnung | Anzeige und Texte |
| Status | behoben (#155) |

## Nachtest am 11.12.2026

Nach den Behebungen spielte eine neue Testperson sechs Aufgaben am Telefon, alle erreicht. Der
Eigentümer wählte A bis F; behoben im PR „Nachtest A bis F“.

| Id | Gesehen | Jetzt |
|---|---|---|
| A | Nach „Neue Einstellung“ beginnt der Take mitten in der Seite, das geänderte Objektiv ist nicht zu sehen. | Der neue Take beginnt oben. |
| B | Nach einem Foto sagt nichts im Bild, dass es am Take hängt. | Kurze Meldung „Foto gespeichert“ über den Knöpfen. |
| C | „Tag abgeschlossen“ ist grün, obwohl nichts geteilt wurde. | „ZIP noch nicht geteilt“, grün erst nach dem Teilen oder Speichern. Ob jemand das Teilen-Fenster ohne Auswahl schließt, erfährt die App nicht. |
| D | Der Tagesabschluss sagt nicht, dass Fotos in der Sicherung fehlen. | Derselbe Hinweis wie in den Einstellungen. |
| E | Der Server-Zugang heißt nur „Abgleich“. | „Server und Abgleich“. |
| F | „Kein Klappe-Projekt verknüpft oder kein Konto“ nennt nicht, was gilt. | Nennt den einen Grund. |

Nicht geändert: die HDRI-Frage bei jeder neuen Einstellung und die Lichtmessung ohne Film.

## Nicht bestätigt

- „Ein nachgetragener Wert ändert still andere Takes“ (P1): Die App fragte, siehe Q4-06.
- „Die Messzahlen schwanken“ (P2, 54 bis 55 %, −2,4 bis −2,0): Das Licht im Raum änderte sich, ein
  Messfehler ist nicht belegt.

## Nicht getestet

- Echter Greenscreen- oder Bluescreen-Stoff; Graukarte neu messen; „Nächstes Setup“ ausführen.
- Sprachnotiz, Splat, helle Darstellung, Teilen und „In Ordner speichern“ über das Fenster des
  Telefons hinaus, Import, Anmeldung bei einer echten Nextcloud, Inhalt der ZIP (A17).
- Erster Start ohne Daten; ein kleines Telefon (P3 hatte dasselbe Pixel 4).
- Umlaute: Das Werkzeug kann sie nicht tippen.

## Vorfälle (Testumgebung)

- Ein Tipp auf ein Foto öffnete die Fotos-App des Telefons. Die Sperre machte davon kein Bild; die
  erste Sitzung von P1 endete dort, der Rest lief in einer zweiten.
- Während P3 blendete Android die Vorschau der Zwischenablage ein. Ein Tipp traf sie und öffnete
  deren Textfenster; die Sitzung von P3 endete dort. Niemand sah den Inhalt; das Fenster wurde mit
  „Zurück“ geschlossen, das Werkzeug wartet solche Einblendungen jetzt ab.
- In der Test-App liegen jetzt „Nachtfalter“ mit Testwerten, Testfotos und erfundenen Zugangsdaten.
