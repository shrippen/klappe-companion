# Lastenheft: VFX-Datenblatt-App (Android)

Stand 30.11.2026 · Auftraggeber: VFX-Supervisor „Mythos Wartburg“ · Status: Entwurf für die Umsetzung

## 1. Zweck

Am Set ersetzt die App das gedruckte VFX-Datenblatt (`Vorlagen/VFX-Datenblatt_A4.pdf`): schnelle
Dateneingabe und Abhaken auf dem Android-Handy, später Export. Der Export speist den Splat-VFX-Durchlauf
(Klecks, Skill `splat-vfx-durchlauf`): je Take eine `take.yaml` und die Ordnerstruktur
`Splat/Nikon`, `Splat/Osmo`, `Takes/<Take>/`.

Die App rechnet nichts aus Bildern und spricht mit keiner Kamera. Sie ist ein Formular mit Logik für
Vorbelegung, Vollständigkeit und Export.

## 2. Nutzer und Umfeld

- Ein Nutzer: VFX-Supervisor oder VFX-Assistenz, gleichzeitig mit anderen Aufgaben am Set beschäftigt.
- Drehorte: Innenräume der Wartburg, oft dunkel (Nachtdrehs), kein oder schlechtes Netz.
- Bedienung oft mit einer Hand, im Stehen, unter Zeitdruck zwischen zwei Takes.

## 3. Begriffe

| Begriff | Bedeutung |
|---|---|
| Durchlauf | Ein Auswerteordner: ein Raum in einem Licht, mit Scan und den Takes dazu. |
| Scan | Osmo-360-Video und Nikon-Fotos des Raums, daraus wird der Splat. |
| Einstellung | Szene + Einstellungsnummer mit einem Rig (Kamera, Objektiv, Witness). Objektivwechsel = neue Einstellung. |
| Take | Eine Aufnahme: Heroshot + Osmo-Witness-Clip. |
| Rig | Hero-Kamera mit fest montierter Osmo 360 als Witness-Cam. |
| Fokusring | Gedrucktes Klecks-Band oder gravierte Skala am Objektiv, die die Witness-Cam abliest. |
| HDRI | Belichtungsreihe der Osmo 360 (JPEG, equirektangular) am Platz der Darsteller. |

## 4. Funktionale Anforderungen

Kennung LF-nn; „Muss“ für die erste Fassung, „Soll“ danach.

### Struktur und Navigation

- **LF-01 Muss** Hierarchie: Projekt (Mythos Wartburg) → Drehtag → Durchlauf → Einstellung → Take.
  Scan und HDRI hängen am Durchlauf, Rig und Objektiv an der Einstellung.
- **LF-02 Muss** Startansicht: der aktuelle Drehtag mit seinen Durchläufen und Einstellungen; die zuletzt
  bearbeitete Einstellung mit einem Tipp erreichbar.
- **LF-03 Muss** „Nächster Take“ mit einem Tipp: legt Take n+1 an, übernimmt alle Werte des vorigen Takes
  außer Clipnamen, Haken und Notiz. Clipnamen werden, wo ein Muster erkennbar ist, hochgezählt
  (`DSC_6529` → `DSC_6530`, `CAM_…_0001_D` → `CAM_…_0002_D`), sonst leer.
- **LF-04 Muss** Einstellung duplizieren (gleiches Rig, neue Nummer) und Durchlauf duplizieren (gleicher
  Raum, anderes Licht).

### Kopf der Einstellung

- **LF-10 Muss** Felder: Szene, Einstellung, Drehtag, Datum (automatisch, änderbar), Motiv/Raum,
  Durchlauf-Ordnername, Kamera (Body), Aufgaben (Mehrfachwahl: Geist/durchscheinend, Objekt einsetzen,
  Splat verändern; dazu Freitext).

### Scan → `Splat/` (je Durchlauf)

- **LF-20 Muss** Abhakliste mit Zusatzfeld je Punkt:
  - Scan im Licht des Drehs – Uhrzeit des Scans (Zeitwahl, „jetzt“-Knopf)
  - Kalibriermuster im Raum gelegt, im Scan aus mehreren Richtungen (Maßstab)
  - Osmo-Scan → `Splat/Osmo` – Clipname(n)
  - Nikon-Fotos Spielbereich und VFX-Flächen aus der Nähe → `Splat/Nikon` – Anzahl, erster/letzter Dateiname
  - Farbkarte im Licht des Takes gefilmt – Clipname
- **LF-21 Muss** Warnung, wenn die Uhrzeit des Scans und die der Takes mehr als eine einstellbare Spanne
  (Vorgabe 2 h) auseinanderliegen oder Tag/Nacht wechselt: „Scan in anderem Licht – Kamera wird sich
  kaum einpassen lassen“. Keine Sperre.

### HDRI via Osmo 360 (je Durchlauf, wieder aufgenommen)

- **LF-25 Muss** Felder: Position (Freitext und Markierung in der Lageskizze), Höhe über Boden (cm),
  ISO (fest), Weißabgleich (fest, Kelvin), Anzahl Belichtungen, Belichtungszeiten (Liste; Vorschlag:
  Reihe in ganzen Blendenstufen von einer Start- und Endzeit), Dateinamen erste/letzte (Osmo-JPEG),
  Uhrzeit, Haken „ISO und Weißabgleich fest, nur Verschlusszeit verschieden“, Haken „Farbkarte in einem
  der Bilder“.

### Rig: Hero + Osmo-Witness (je Einstellung)

- **LF-30 Muss** Hero-Kamera: Objektiv (aus der Objektivliste, LF-35), Brennweite (mm), Blende, Optik
  (sphärisch / anamorph 1,33x / anamorph 2x / eigener Squeeze), fps, Shutter (Winkel oder Zeit),
  **ISO**, **Weißabgleich (Kelvin, Tint optional)**, Hero-Profil (N-Log / Auswahl / Freitext),
  Auflösung.
- **LF-31 Muss** Kamera auf Stativ: Haken „Stativ“ (sonst Bewegung: Hand, Gimbal, Dolly, Kran, Schwenk);
  bei Stativ **Höhe der Objektivmitte über Boden (cm)**, Pflicht für Vollständigkeit.
- **LF-32 Muss** Witness: Osmo-Profil (D-Log M / normal), welches Osmo-Objektiv den Fokusring sieht
  (vorne/hinten), Haken „Osmo fest am Rig, beide Objektive sehen Raum (nicht nur Bediener/Decke)“,
  Haken „Fokusring ganz in einem Bildkreis (nicht auf der Naht)“.
- **LF-33 Muss** Fokusring: Art (Band/Gravur), Träger (Tape/Papier), Ø Ring (mm), Strichbreite (mm),
  Haken „bei Gravur: Fahrt über die ganze Skala bei gutem Licht“ mit Clipname, Haken „in Klecks
  eingerichtet (Spur, Gehäuse, Index)“ mit Namen.
- **LF-35 Muss** Objektivliste: Objektive mit Name, Brennweite, Optik/Squeeze und Fokusring-Daten
  (Art, Träger, Ø, Strich) einmal anlegen; bei Auswahl werden die Felder der Einstellung vorbelegt.
  Grund: je Take können verschiedene Objektive mit verschiedener Beklebung drauf sein.

### Takes → `Takes/<Take>/` (je Einstellung)

- **LF-40 Muss** Je Take: Takename (Vorgabe `Take<n>`), Hero-Clipname, Osmo-Clipname, Haken
  „Muster nah an der Osmo (höchstens ~1 m), beide Kameras sehen es“, Muster von–bis (s im Heroshot),
  Haken „Klappe hörbar“ (Ton-Sync), Zeitversatz von Hand (s, optional), VFX-Aufgaben mit Frames
  (Art + von–bis + Freitext, mehrere), Fokus Start-/Endmarke (optional), Haken „brauchbar“,
  Notiz, Uhrzeit (automatisch beim Anlegen).
- **LF-41 Muss** Takeliste als kompakte Tabelle mit den Haken als Symbole, antippen öffnet den Take.
- **LF-42 Soll** Stoppuhr-Knopf „Muster von/bis“: beim Drehen antippen, die App trägt die Sekunden ab
  Takestart ein (Takestart ebenfalls per Knopf).

### Nach dem Dreh

- **LF-50 Muss** Abhakliste je Durchlauf: Ordnerstruktur angelegt, Daten gesichert (zwei Orte),
  Clean Plate gedreht (Ausweich für Geist, Clipname).

### Lageskizze und Notizen

- **LF-55 Muss** Notizen als Freitext je Einstellung und je Take.
- **LF-56 Soll** Lageskizze: Foto aufnehmen oder auf einem Punktraster mit dem Finger zeichnen;
  Marker setzen für Kamera, Lampen, Muster im Scan, HDRI-Position, Spielbereich.

### Vollständigkeit und Abhaken

- **LF-60 Muss** Jeder Abschnitt zeigt einen Stand (z. B. „4/6“) und farblich offen/fertig; Haken mit
  großem Tippziel, ein Tipp setzt/löscht.
- **LF-61 Muss** Pflichtfelder für den Export nach `take.yaml`: Objektiv mit Brennweite und Optik,
  Hero- und Osmo-Clipname, Hero- und Osmo-Profil. Fehlen sie, zeigt die Einstellung „unvollständig“
  und der Export nennt die Lücken; Export bleibt möglich.
- **LF-62 Muss** Übersicht „Offen“ je Drehtag: alle nicht abgehakten Punkte und leeren Pflichtfelder,
  antippen springt hin.

### Export und Import

- **LF-70 Muss** Export je Durchlauf als ZIP über das Android-Teilen-Menü und „In Ordner speichern“
  (Storage Access Framework):
  ```
  <Durchlauf>/
    Splat/Nikon/            leer (Platzhalter .keep)
    Splat/Osmo/             leer (Platzhalter .keep)
    Takes/<Take>/take.yaml  je Take, Format siehe Abschnitt 6
    datenblatt.json         alle Daten des Durchlaufs, vollständig (Abschnitt 6.2)
    datenblatt.pdf          Soll: je Einstellung ein Blatt im Aufbau des Papier-Datenblatts
    takes.csv               ein Take je Zeile, für Tabellen
  ```
- **LF-71 Muss** `take.yaml` genau im Schema aus Abschnitt 6.1 (UTF-8, Schlüssel deutsch wie dort,
  Kommazahlen mit Punkt). Felder ohne Wert als `null`.
- **LF-72 Muss** Export aller Daten des Geräts als eine JSON-Datei (Sicherung) und Import davon
  (ersetzen oder zusammenführen nach eindeutigen IDs).
- **LF-73 Soll** `datenblatt.pdf` je Einstellung, eine A4-Seite, Aufbau wie `VFX-Datenblatt_A4.pdf`
  (Logo Mythos Wartburg, Abschnitte 1–4, Takes-Tabelle), ausgefüllte Werte und Haken.

## 5. Nichtfunktionale Anforderungen

- **NF-01 Muss** Vollständig offline; keine Anmeldung, kein Server, keine Werbung, kein Tracking.
- **NF-02 Muss** Jede Eingabe sofort lokal gespeichert (kein Speichern-Knopf); App-Abbruch oder Akku leer
  verliert nichts.
- **NF-03 Muss** Dunkles Design als Vorgabe, gedimmt für dunkle Sets; helles umschaltbar. Keine grellen
  Flächen.
- **NF-04 Muss** Tippziele mindestens 48 dp, Einhandbedienung (Hauptaktionen unten), Zahlenfelder mit
  Zifferntastatur, Einheiten fest angezeigt (mm, cm, s, K).
- **NF-05 Muss** „Nächster Take“ und Haken setzen in höchstens zwei Tipps aus der Takeansicht.
- **NF-06 Muss** Android 10 oder neuer, Hochformat; Tablet-Darstellung nicht nötig.
- **NF-07 Muss** Oberfläche Deutsch; Zahlen mit Komma in der Anzeige, im Export mit Punkt.
- **NF-08 Soll** Start bis zur letzten Einstellung unter 2 s.
- **NF-09 Muss** Datenformat versioniert (`schema` in JSON und YAML); spätere Fassungen lesen ältere
  Exporte.

## 6. Datenformate

### 6.1 `take.yaml` (je Take)

Erweitert die Vorlage `.claude/skills/splat-vfx-durchlauf/take-vorlage.yaml` des Wartburg-Projekts um
ISO, Weißabgleich, Stativhöhe und HDRI; die bisherigen Schlüssel bleiben unverändert.

```yaml
schema: 1
take: Take3
einstellung: {szene: "12", einstellung: "4", drehtag: "DT05", datum: "2026-12-03"}
hero:
  datei: DSC_6531.MP4          # Clipname wie eingetragen
  farbraum: "N-Log N-Gamut"
  iso: 800
  weissabgleich_k: 3200
  fps: 25
  shutter: "180°"
objektiv:
  name: "SIRUI 75 mm 1,33x"
  brennweite_mm: 75
  anamorph: true
  squeeze: 1.33
  blende: 2.8
kamera:
  bewegung: stativ             # stativ | hand | gimbal | dolly | kran | schwenk
  hoehe_cm: 142                # Objektivmitte über Boden, nur bei stativ
witness:
  datei: CAM_20261203221500_0003_D.OSV
  farbraum: "DJI D-Log M (gemessen)"
fokusring:
  art: band                    # band | graviert
  durchmesser_mm: 78
  strich_mm: 0.5
  traeger: tape                # tape | papier
  osmo_objektiv: 1             # 0 vorne, 1 hinten
  notiz: ""
muster: {von_s: 0.0, bis_s: 6.0}
versatz_s: null
vfx:
  - {art: geist, frames: [450, 603], was: "Hand durchscheinend"}
haken:                         # Stand der Abhaklisten zum Exportzeitpunkt
  muster_nah_an_osmo: true
  klappe_hoerbar: true
  brauchbar: true
hdri:                          # vom Durchlauf übernommen
  position: "Tischmitte"
  hoehe_cm: 120
  iso: 100
  weissabgleich_k: 3200
  belichtungszeiten_s: [0.0005, 0.002, 0.008, 0.033, 0.125, 0.5]
  dateien: ["CAM_20261203220100_0001_D.JPG", "CAM_20261203220110_0006_D.JPG"]
scan:                          # vom Durchlauf übernommen
  uhrzeit: "2026-12-03T21:30"
  im_drehlicht: true
  muster_im_scan: true
notizen: ""
```

Bei sphärischem Objektiv `anamorph: false`, `squeeze: null`.

### 6.2 `datenblatt.json`

Alle Entitäten (Drehtag, Durchlauf, Einstellung, Take, Objektiv) mit stabilen IDs (UUID), Zeitstempeln
(ISO 8601 mit Zeitzone) und allen Feldern aus Abschnitt 4, Feld `schema`. Dient als Sicherung und
Import (LF-72) und als Quelle für Agents, die mehr als `take.yaml` brauchen.

## 7. Abgrenzung (nicht in dieser Fassung)

- Keine Verbindung zu Kameras, Osmo-App oder Timecode; keine Auswertung von Bildern oder Ton.
- Keine Mehrbenutzer- oder Cloud-Synchronisierung.
- Keine Bearbeitung von Klecks-Szenen; die App erzeugt nur Daten für den Ordner.
- Kein iOS.

## 8. Abnahme

- Ein Drehtag mit 2 Durchläufen, 3 Einstellungen (zwei Objektive aus der Objektivliste) und 8 Takes ist
  in unter 10 Minuten eingegeben; „Nächster Take“ zählt Clipnamen hoch.
- Flugmodus während der ganzen Eingabe; App zwischendurch hart beenden – keine Daten fehlen.
- Der ZIP-Export eines Durchlaufs ergibt die Ordnerstruktur aus LF-70; jede `take.yaml` lässt sich mit
  PyYAML laden und enthält die Schlüssel aus 6.1; `klecks_durchlauf.py --nur-szene` baut daraus (nach
  Einlegen der Clips) die Klecks-Szene ohne Fehler.
- Die Übersicht „Offen“ nennt jeden nicht abgehakten Punkt und jedes leere Pflichtfeld.
- JSON-Sicherung exportieren, App-Daten löschen, importieren: alle Daten wieder da.
