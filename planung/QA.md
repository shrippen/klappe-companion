# Klappe Companion: QA-Aufgaben

Aufgaben für die Testpersonen ([`PERSONAS.md`](PERSONAS.md), Skill `qa-personas`). Eine Aufgabe
nennt das Ziel in den Worten der Persona, nie den Weg und nie den Namen eines Bedienelements. Die
Testperson bekommt nur die Spalte „Aufgabe“. Ausgang je Aufgabe: **erreicht**, **mit Umweg**,
**nicht gefunden**, **nicht prüfbar**. Sitzung: `scripts/qa-session.sh` (eigener X-Server,
leerer Datenordner wie auf einem neuen Handy). Berichte: `qa/RUNDE-<n>.md`.

Prüfbar heißt: der Overseer liest den Endzustand im Datenordner der Sitzung
(`sandbox/…/data/{kopf,vfx}-*.yaml`), im Ausgang (`…/outbox/`) oder nach einem Neustart der Sitzung.

## Abdeckung

| Id | Persona | LF | Aufgabe | Endzustand |
|---|---|---|---|---|
| A01 | P1 | LF-01, 03, 04 | Lege für den Film „Nachtfalter“ den heutigen Drehtag DT01 an. | Projekt „Nachtfalter“ mit Drehtag DT01, Datum heute |
| A02 | P1 | LF-10, 13, 14, 20 | Der erste Take von Bild 12, Einstellung 1 läuft gleich: halte ihn mit Objektiv, Blende 2.8, ISO 800, 24 fps, 180°, 5600 K und Fokus 2,4 bis 1,1 m fest. Ein HDRI habt ihr nicht gemacht. | Take 12/1/1 mit diesen Werten, HDRI „nein“ |
| A03 | P1 | LF-11, 12 | Es kommen drei weitere Takes derselben Einstellung; beim dritten habt ihr auf Blende 4 abgeblendet. | Takes 2–4, Take 4 mit Blende 4 und als geändert erkennbar |
| A04 | P1 | LF-20, 21, 73 | Jetzt kommt die nächste Einstellung mit einem anderen Objektiv; diesmal habt ihr ein HDRI gemacht. | Take 12/2/1, anderes Objektiv, HDRI „ja“ |
| A05 | P1 | LF-14 | Beim letzten Take stand der Fokus auf unendlich. | Fokus bis = ∞ |
| A06 | P2 | LF-30, 31, 17 | Ihr habt den Raum gescannt, aber die Nikon-Fotos fehlen noch. Halte den Scan fest und sorge dafür, dass die nächsten Takes zu ihm gehören. | Splat S1, Erinnerung Nikon offen, Take danach mit Splat S1 |
| A07 | P2 | LF-16, 63 | Du hast aus Versehen einen Take zu viel angelegt. Mach das ungeschehen. | Take gelöscht, im Papierkorb wiederherstellbar |
| A08 | P2 | LF-44 | Am Set ist ein anamorphotisches 50 mm (2x) dazugekommen. Es soll ab jetzt zur Wahl stehen. | Objektiv „50 mm“ anamorph 2x in der Liste |
| A09 | P3 | LF-50, 51 | Bevor du die Daten nimmst: Was fehlt heute noch? | Liste der Lücken gefunden (Beobachtung) |
| A10 | P3 | LF-60 | Gib die Daten des Drehtags als Datei weiter. | ZIP im Ausgang mit `take.yaml` je Take |
| A11 | P3 | LF-61 | Leg eine Sicherung aller Daten des Handys ab. | Sicherungsdatei im Ausgang |
| A12 | P1 | LF-40, 47 | Ab heute wollt ihr je Take festhalten, ob die Klappe hörbar war. | Feld „Klappe hörbar“ eingeschaltet, am Take sichtbar |
| A13 | P2 | LF-14 | Am Set wird in Fuß gemessen. Stell das für neue Eingaben um und trag beim nächsten Take 8 ft ein. | Projekteinheit ft, Take mit 8 ft |
| A14 | P3 | LF-76 | Der Drehtag ist vorbei. Schließ ihn so ab, dass nichts verloren geht. | Tag als abgeschlossen markiert; ZIP und Sicherung im Ausgang (`…/outbox/`), die die App vor dem Teilen anlegt, auch wenn Teilen oder Speichern in der Sitzung nicht weitergeht |
| A15 | P1 | LF-79 | Halte zum letzten Take ein Foto vom Set und eine kurz gesprochene Notiz fest. | Foto und Sprachnotiz am Take, nach Neustart noch da (ohne Kamera in der Sitzung: was die App dazu sagt) |
| A16 | P2 | LF-70, 71 | Die Produktion hat dir Zugangsdaten für ihre Nextcloud gegeben. Trag sie für diesen Film ein. | Konto beim Projekt gespeichert, kein Passwort in einer Datei; ohne Server: verständliche Meldung |
| A17 | P3 | LF-62 | Die Post will den Tag auch ausdrucken. Schau, ob die weitergegebene Datei dafür etwas enthält. | `datenblatt.pdf` im ZIP gefunden (Beobachtung) |

## Kette

| Id | Persona | LF | Aufgabe | Endzustand |
|---|---|---|---|---|
| K01 | P1 | LF-04, 11, 63, 61 | Drehtag DT02: zwei Takes, einen davon löschen und doch wiederholen, App schließen und wieder öffnen, dann weitermachen, wo du warst. | Nach Neustart offen: DT02, beide Takes vorhanden |
| K02 | P3 | LF-61, 05 | Sichere das Handy, lege danach versehentlich ein zweites Projekt „Nachtfalter“ an und bring beides wieder zu einem zusammen. | Ein Projekt „Nachtfalter“ sichtbar |

## Frei

| Id | Persona | Aufgabe |
|---|---|---|
| F01 | P1 | Zehn Minuten: Was würdest du am Set als Nächstes ausprobieren? |
| F02 | P2 | Zehn Minuten: Schau dich um. Was verstehst du nicht? |
| F03 | P2 | Zehn Minuten: Du übernimmst das Handy von Lena mitten im Drehtag. Was ist hier los, und was würdest du als Nächstes tun? |

## Runden

- **Runde 1 (Probelauf):** P1 mit A01, A02, A03.
- **Runde 2:** P1 mit A01, A02, A04, A05 (Nachprüfung Q1-02, Q1-03, Q1-06, Q1-07); P2 mit A06, A07, A08, A13; P3 (360 px) mit A09, A10, A11, K02.
- **Runde 3:** P1 mit Löschen und Zurückholen, „Nächster Take“ aus einem alten Take, F01; P2 mit F02 und Sprachwechsel.
- **Runde 4:** auf dem Telefon des Eigentümers in der getrennten App „Companion Messung“, nacheinander. P1 mit Takes, Foto (A15 ohne Ton), Wandmessung und F01; P2 mit F03, Löschen, Wandmessung, A16 und F02; P3 mit A09, A10, A14, A11, der Suche nach der Wandmessung und der Frage nach dem Vertrauen in die App. A17 steht noch aus.
