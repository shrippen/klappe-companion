# Lastenheft: VFX-Datenblatt (Modul der Klappe Companion, Android)

Fassung 2.3 · Stand 04.12.2026 · Auftraggeber: VFX-Supervisor „Mythos Wartburg“ · Status: Entwurf, vom
Eigentümer zu bestätigen. Fassung 1 (Durchlauf, Clipnamen am Set) steht in der Git-Geschichte.
Neu in 2.1 (Rückmeldung nach dem ersten Anschauen): Startseite mit Projekten, Zusammenlegen, Uhrzeit mit Datum, Bild mit Buchstaben,
Vorschläge für Zahlenfelder, Fokus als Bereich, ZIP direkt teilen, Papierkorb und Rückgängig,
flüssige Übergänge. Neu in 2.2: Filter je Take aus einer Filterliste des Projekts (LF-48). Neu in 2.3:
Abgleich mit Klappe über WebDAV (LF-70 bis LF-75; Klappe E-19 bis E-23); für Klecks: Scan je Take
(LF-17), Fokus als Zahl (LF-14, LF-18), Uhrzeit auf die Sekunde (LF-13), vom Eigentümer am 04.12.2026
entschieden.

Entwürfe der Oberfläche: Leinwand „Klappe Companion – Eingabe am Set“
(https://claude.ai/artifact/S3wqxHNGzxrjwR9DvWikYZ, privat), Reihe „Nach Rückmeldung“: A2 Take, A3 Neue
Einstellung, D2 Splat-Klappe, F2 Projektvorlage; G (ein Feld festlegen) aus der Reihe darüber.

## 1. Zweck

Am Set ersetzt die App das gedruckte VFX-Datenblatt: je Take die Klappe und wenige Werte, so schnell wie
möglich, die meisten aus dem vorigen Take übernommen. Clipnamen kennt man am Set nicht; die Dateien
werden später über die Klappe (Bild, Einstellung, Take) zugeordnet (Klecks, Skill `splat-vfx-durchlauf`).

Was je Take abgefragt wird, legt das Projekt in einer Feldvorlage fest. Die App rechnet nichts aus
Bildern und spricht mit keiner Kamera. Bilder anhängen ist erlaubt (Referenzfoto, LF-79), Bilder auswerten
nicht.

## 2. Nutzer und Umfeld

- Ein Nutzer: VFX-Supervisor oder VFX-Assistenz, gleichzeitig mit anderen Aufgaben am Set beschäftigt.
- Drehorte oft dunkel (Nachtdrehs), kein oder schlechtes Netz.
- Bedienung oft mit einer Hand, im Stehen, unter Zeitdruck zwischen zwei Takes.

## 3. Begriffe

| Begriff | Bedeutung |
|---|---|
| Klappe | Bild (Szene), Einstellung, Take, wie auf der Filmklappe. Schlüssel eines Takes. |
| Take | Eine Aufnahme mit Klappe, Uhrzeit und den Werten der Feldvorlage. |
| Neue Einstellung | Wechsel auf die nächste Einstellung; fragt zusätzlich die Felder der Ebene „Neue Einstellung“ ab. |
| Splat | Scan eines Raums für den Gaussian Splat (Osmo 360, Nikon-Fotos), mit eigener Klappe `S<n>`. |
| Feldvorlage | Je Projekt die Liste der Felder je Ebene (Drehtag, Take, Neue Einstellung, Splat): Art, Name, Regeln, Exportschlüssel. |
| Objektivliste | Je Projekt die Objektive (Name, Brennweite, Optik/Squeeze), aus denen am Set gewählt wird. |
| HDRI | Belichtungsreihe der Osmo 360 am Platz der Darsteller. |

## 4. Funktionale Anforderungen

Kennung LF-nn; „Muss“ für diese Fassung, „Soll“ danach.

### Struktur und Navigation

- **LF-01 Muss** Hierarchie: Projekt → Drehtag → Takes und Splats. Kein Durchlauf. Mehrere Projekte
  auf dem Gerät, in der App angelegt; jedes mit eigener Feldvorlage, Objektivliste und Drehtagen.
- **LF-04 Muss** Startseite der App: oben das offene Projekt, das für alle Module gilt, mit „Wechseln“
  (Eigentümer 14.12.2026: Projekte, „Kein Projekt“, „Neues Projekt“ und Zusammenführen auf einer eigenen
  Seite; das zuletzt geöffnete gilt beim nächsten Start; das Seitenmenü nennt es oben); darunter
  „Weiter: <Projekt> · <Drehtag>“ (der zuletzt benutzte Drehtag des offenen Projekts) mit
  einer Kachel je Modul, die Takes und offene Punkte des Drehtags zeigt und ihn mit einem Tipp öffnet;
  unten die Daumenleiste des zuletzt benutzten Moduls (Eigentümer 15.12.2026), auch nach einem Neustart:
  Licht „Monitor“, „Greenscreen“, „Bilder“; Sucher „Bilder“, „Sucher“, „Letzter Ort“ (der Drehort des
  neuesten Bildes; fehlt ohne eines); VFX für denselben Drehtag (Eigentümer 09.12.2026): „Take“ öffnet die Takes, „Foto“
  und „Sprachnotiz“ beginnen gleich die Kamera oder die Sprachnotiz am neuesten Take (ohne Take öffnet sich
  das Blatt „Neue Einstellung“; ohne Mikrofon fehlt „Sprachnotiz“); in der Projektwahl die Projekte (zuletzt benutzt zuerst) und „Neues Projekt“; das offene Projekt antippen
  zeigt seine Drehtage (neuester zuerst) und „Neuer Drehtag“. Ein neues Projekt bekommt die
  Standardvorlage oder als Kopie die Einstellungen eines anderen (Eigentümer 15.12.2026: Feldvorlage,
  Objektive, Filter, Ansichten von Licht, Sucher mit Kameraformat; keine Drehtage, Takes, Bilder, kein Konto). Projekt umbenennen und löschen (LF-63). Später: aus einem Klappe-Projekt anlegen.
  Projekte und Drehtage haben zufällige IDs (6.3); Umbenennen ändert nur den Namen. Einen Namen, den
  im selben Projekt schon ein Drehtag trägt (oder auf dem Gerät schon ein Projekt), nimmt „Neu“ nicht
  an und bietet den vorhandenen an; Namen werden dabei ohne Leerzeichen am Rand und ohne Unterschied
  von Groß- und Kleinschreibung verglichen.
- **LF-05 Muss** Zusammenlegen: Gibt es nach dem Zusammenführen (LF-61) zwei Projekte gleichen Namens
  oder in einem Projekt zwei Drehtage gleichen Namens (zwei Geräte haben offline denselben angelegt),
  zeigt die App sie und bietet „zusammenlegen“ an; das geht auch jederzeit von Hand. Zusammenlegen
  kopiert nichts: der jüngere Eintrag (später angelegt, nach der Marke des Anlegens, nicht nach dem
  Datum) bekommt den Vermerk „gehört zu“ dem älteren, mit Marke. Ab dann zeigt und exportiert die App
  beide als einen Eintrag: alles, was in einem der beiden liegt (Drehtage, Takes, Splats, Antworten je
  Einstellung, Objektive, Felder der Vorlage), auch was ein anderes Gerät später noch im jüngeren anlegt
  oder ändert. Für
  jedes Feld beider (Name, Datum, Felder der Ebene Drehtag, Einstellungen des Projekts, Antworten
  derselben Einstellung) gilt die spätere Änderung, gleich in welchem der beiden sie steht. Beim
  Zusammenlegen zweier Projekte werden ihre Feldvorlagen vereinigt: Felder gleicher Ebene, gleichen
  Exportschlüssels und gleicher Art werden zu einem (bei einer Auswahl mit den Werten beider);
  Objektive gleichen Namens, gleicher Brennweite und gleicher Optik ebenso; sonst bleiben es zwei, die
  App meldet es. Stehen in einem Eintrag (Take, Splat, Drehtag, Antworten je Einstellung) Werte unter beiden IDs
  eines vereinten Felds oder Objektivs, gilt
  die spätere Änderung, unter welcher ID sie auch steht. Ein Feld gleichen Schlüssels, aber anderer Art bleibt ein eigenes
  Feld und gilt nach LF-61 als ausgeschaltet; seine Werte bleiben, die App meldet es. Eine Eingabe in
  der vereinten Ansicht gehört zum älteren Eintrag. Doppelte Klappen danach werden gewarnt (LF-16,
  LF-30). Zusammenlegen fragt vorher nach und lässt sich nicht rückgängig machen; es verliert nichts,
  weil beide Einträge erhalten bleiben. Es wirkt beim nächsten Zusammenführen auch auf dem anderen
  Gerät. Ohne Zusammenlegen bleiben beide Einträge getrennt und vollständig.
- **LF-02 Muss** Drehtag-Ansicht: unten Reiter Takes, Splats, Offen, Export
  (Entwurf D2). Der Reiter Takes öffnet den zuletzt angelegten Take des Drehtags; hat der Drehtag
  noch keinen, das Blatt „Neue Einstellung“ für Take 1. Antippen des Drehtags im Kopf öffnet die
  Felder der Ebene Drehtag.
- **LF-03 Muss** Drehtag anlegen (Name wie `DT05`, Datum automatisch, änderbar) und wechseln.

### Take (Entwurf A2)

- **LF-10 Muss** Oben die Klappe: Bild, Einstellung, Take, groß. Take mit ‹/› blättern, die Nummer per Tipp ändern (QA Q1-01, Eigentümer 06.12.2026), Bild und
  Einstellung antippbar. Bild nimmt Ziffern und Buchstaben (`12`, `12A`, Tastatur mit Buchstaben) und
  speichert Buchstaben groß (`12a` wird `12A`, damit zwei Ordner im ZIP sich nicht nur in der Schreibung
  unterscheiden);
  Einstellung und Take nur Ziffern (Zifferntastatur), ohne führende Null gespeichert (`04` wird `4`).
- **LF-11 Muss** „Nächster Take“ mit einem Tipp: Take + 1, gleiche Bild- und Einstellungsnummer; jedes
  Feld mit „übernehmen“ bekommt den Wert des vorigen Takes, die anderen bleiben leer. Wird ein
  solcher Wert später in einem früheren Take nachgetragen, bietet die App an, ihn auch in die
  folgenden Takes einzutragen, die die Lücke übernommen haben (QA Q3-05, Eigentümer 06.12.2026).
- **LF-12 Muss** Gegenüber dem vorigen Take geänderte Werte sind markiert (nicht nur durch Farbe).
- **LF-13 Muss** Uhrzeit des Takes automatisch beim Anlegen (Tipp auf „Nächster Take“ oder „Neue
  Einstellung“, nicht beim Klatsch), auf die Sekunde, mit der Zeitzone des Geräts, änderbar. Sie dient
  Klecks zur groben Zuordnung der Clips; genau synchronisiert wird über den Ton. Jede Uhrzeit (Take, Splat,
  Zeitfelder) wird mit ihrem Datum eingegeben; das Datum ist vorausgefüllt (das eigene Datum des
  Eintrags, sonst das des Drehtags) und änderbar, „jetzt“ setzt beides. Die App rät kein Datum.
- **LF-14 Muss** Standardfelder je Take (Standardvorlage, LF-42), alle mit „übernehmen“:
  Muster drin (Haken), Osmo lief (Haken), Objektiv (aus der Objektivliste), Filter (LF-48), ISO, Blende, FPS,
  Shutter (Winkel oder Zeit), Farbtemperatur (K), Fokus von–bis (zwei Zahlen, `fokus.start` und `fokus.ende`, in einer Zeile; Einheit m oder ft je Projekt, Vorgabe m; jeder Take speichert die Einheit, in der er erfasst wurde, und exportiert sie als `fokus.einheit`, ein späterer Wechsel der Projekteinheit gilt nur für neue Eingaben; „∞“ ist ein eigener Wert mit eigenem Tippziel, verschieden von leer: in `take.yaml` `.inf`, in
  `datenblatt.json` und der Sicherung der Text `"inf"`, in `takes.csv` `inf`), Fokusring (Gravur
  oder Band), Stativ (Haken), Kamerahöhe Objektivmitte (cm, nur wenn Stativ). Pflicht: Objektiv, Blende,
  ISO, FPS, Shutter, Farbtemperatur, Kamerahöhe (wenn sichtbar). Die Reihenfolge der Standardvorlage ist
  die des Beispiels in 6.1; der Take-Bildschirm gruppiert nach Art (Haken und Ja/Nein oben, dann
  Objektiv, Auswahl, Zahlen, Texte und Uhrzeiten) und hält innerhalb einer Gruppe die Reihenfolge der
  Vorlage. Shutter ist ein Text (Winkel oder Zeit, `"180°"`), steht auf dem Bildschirm aber bei den
  Zahlen; Fokusring eine Auswahl. Einheiten am
  Feld (nur angezeigt): ISO ohne, Blende `f/`, FPS `fps`, Farbtemperatur `K`, Höhe `cm`. Shutter
  speichert sein Zeichen mit: eine reine Zahl bekommt `°` (`180` wird `"180°"`), eine Zeit wie `1/50`
  bleibt, wie sie ist; das Dezimalzeichen ist im gespeicherten Wert immer ein Punkt (`"172.8°"`), in
  der deutschen Anzeige ein Komma.
- **LF-15 Muss** Ein Take passt ohne Scrollen auf einen Handybildschirm, solange die Vorlage nicht mehr
  als die Standardfelder hat; Hauptaktionen unten. Ausnahmen (Eigentümer, 20.12.2026): Mit Stativ
  liegt die HDRI-Frage der Einstellung unter dem Rand, und jede Warnung nimmt eine Zeile; dann wird
  etwas gescrollt.
- **LF-17 Muss** Scan je Take: Der Take nennt den Splat, zu dem er gehört (`splat: "S3"`, Klecks baut
  daraus seine Szenen). Beim Anlegen ist der letzte Splat des Drehtags vor der Uhrzeit des Takes
  vorbelegt, sonst keiner; änderbar, auch auf „kein Scan“. Wird der Splat erst nach den Takes gedreht,
  wählt man ihn an den Takes von Hand. Gespeichert wird die Kennung des Splats, exportiert sein Name; ein gelöschter Splat liest sich
  wie „kein Scan“ (LF-63), auch wenn später ein anderer denselben Namen trägt. Das Feld „Raum“ des
  Splats bietet die Motive des verknüpften Klappe-Projekts als Vorschläge an (wie LF-46); freier
  Text bleibt möglich. Ohne Verknüpfung oder vor dem ersten Abgleich gibt es keine Vorschläge.
- **LF-18 Muss** Vorhandene Fokuswerte (Text bis Fassung 2.2) werden einmal in Zahlen in m
  umgewandelt (`2,4 m` wird 2.4; `8 ft` oder `8'` wird 2.44, `240 cm` wird 2.4; eine Zahl ohne
  Einheit gilt in m; „∞“ oder „unendlich“ wird ∞); ein Text, der sich nicht als Zahl lesen lässt, bleibt im Fokusfeld, wird dort als Text
  gezeigt und so exportiert, bis eine Zahl ihn ersetzt (Eigentümer 05.12.2026: ein automatisches
  Verschieben in die Notiz verlöre Text, wenn zwei Geräte es vor ihrem Abgleich tun). m, weil
  alte Daten keine Projekteinheit kennen.
- **LF-16 Muss** Eine Klappe, die im Drehtag schon vorkommt (z. B. Take per − auf eine vorhandene Nummer
  gestellt), ist erlaubt, wird aber am Take und in „Offen“ gewarnt. Im Export bekommt der Ordner des
  später angelegten Takes `_2`, `_3` usw.

### Neue Einstellung (Entwurf A3)

- **LF-20 Muss** „Neue Einstellung“ mit einem Tipp: Einstellung + 1 (Vorschlag, änderbar), Take 1, Werte
  wie in LF-11 übernommen. Davor als Blatt die Felder der Ebene „Neue Einstellung“, Standard:
  „HDRI mitgenommen?“ (Ja/Nein, groß). Darunter das Take-Feld Objektiv zum schnellen Wechsel; es ist
  kein eigenes Feld der Ebene.
- **LF-21 Muss** Die Antworten gelten für alle Takes dieser Einstellung und stehen in deren Export.

### Splat (Entwurf D2)

- **LF-30 Muss** Splat mit eigener Klappe `S<n>` (je Drehtag fortlaufend), Raum, Licht (Freitext),
  Uhrzeit (Knopf „jetzt“). Eine vergebene Nummer ändert sich nicht. Eine doppelte Nummer im Drehtag
  wird gewarnt wie in LF-16; im Export bekommt der Ordner des später angelegten Splats `_2`.
- **LF-31 Muss** Erinnerung als Haken mit großem Tippziel, Standard: Kalibriermuster liegt im Raum,
  Farbtafel im Licht des Drehs gefilmt, Licht wie beim Dreh, Raum mit dem Distometer vermessen, Osmo 360
  aufgenommen, Nikon-Fotos aufgenommen. Nicht gesetzte Erinnerungen sind deutlich als offen markiert.
- **LF-32 Muss** Warnung (keine Sperre), wenn zwischen einem Take und dem letzten Splat davor im selben
  Drehtag mehr als eine einstellbare Spanne (Vorgabe 2 h) liegt oder Tag/Nacht wechselt (Fenster
  einstellbar, Vorgabe 06:00–20:00).

### Feldvorlage (Entwurf F2, G)

- **LF-40 Muss** Je Projekt eine Feldvorlage mit vier Ebenen: Drehtag (einmal je Tag), Take, Neue
  Einstellung, Splat. Je Feld:
  Name, Art, Reihenfolge, an/aus, „übernehmen“ (nur Take), Pflicht für den Export, Bedingung (nur
  anzeigen, wenn ein Haken-Feld gesetzt ist), Exportschlüssel, Einheit (Zahl und Text), Tastatur (Ziffern
  oder Text), Vorschläge (LF-46).
- **LF-41 Muss** Arten: Haken, Ja/Nein-Frage, Text, Zahl mit Einheit, Auswahl (feste Werte), Objektiv
  (aus der Objektivliste), Filter (aus der Filterliste, LF-48), Uhrzeit.
- **LF-42 Muss** Die Standardvorlage enthält die Felder aus LF-14, LF-20 und LF-31. Die Felder der
  Fassung 1 liegen als ausgeschaltete Felder bereit:
  - Take: Hero-Profil, Osmo-Profil (Text; `hero.farbraum`, `witness.farbraum`, Klecks bietet sie als
    Vorauswahl seiner Farbwahl an), Fokusring Ø und Strich (mm), Träger (Tape/Papier), Osmo fest
    am Rig, Fokusring ganz in einem Bildkreis, Klappe hörbar, brauchbar (Haken), Muster von und bis,
    Zeitversatz (s), VFX-Aufgaben und Notiz (Text; Frames stehen im Text), Bewegung (Hand, Gimbal,
    Dolly, Kran, Schwenk), Osmo-Objektiv sieht Fokusring (vorne/hinten), Fahrt über die ganze Skala,
    in Klecks eingerichtet (Haken).
  - Neue Einstellung: HDRI-Position (Text), HDRI-Höhe (cm), HDRI-ISO, HDRI-Weißabgleich (K), Anzahl
    Belichtungen, Belichtungszeiten (Text), erste und letzte Datei (Text), HDRI-Uhrzeit, Kamera (Body),
    Auflösung, ISO und Weißabgleich fest, Farbkarte in einem HDRI-Bild (Haken), Notiz der Einstellung.
  - Drehtag: Ordnerstruktur angelegt, Daten an zwei Orten gesichert, Clean Plate gedreht (Haken),
    Clipname Clean Plate (Text).
- **LF-43 Muss** Werte sind je Feld gespeichert. Eine Änderung der Vorlage während des Drehs lässt
  vorhandene Werte stehen; ein ausgeschaltetes Feld verschwindet aus Eingabe und Export, sein Wert bleibt.
- **LF-44 Muss** Objektivliste je Projekt: Name, Brennweite (mm), Optik (sphärisch, anamorph 1,33x,
  anamorph 2x, eigener Squeeze).
- **LF-45 Muss** Feldvorlage, Objektiv- und Filterliste lassen sich in Klappe einstellen (LF-74).
- **LF-48 Muss** Filterliste je Projekt, wie die Objektivliste: je Filter ein Name und seine Stärken
  (Liste von Texten). Standard: ND `0.3` `0.6` `0.9` `1.2` `1.5` `1.8`; Black Pro-Mist `1/8` `1/4` `1/2`
  `1`; Pol (ohne Stärke). Ein Feld der Art Filter nimmt je Take keinen, einen oder mehrere Filter aus der
  Liste, jeden mit einer seiner Stärken (zwei Tipps: Filter, Stärke); derselbe Filter darf mehrfach
  vorkommen (gestapelte ND). Namen und Stärken mit `=` oder `|` (6.1) nimmt die Filterliste nicht an. „Keine Filter“ ist ein eigener
  Wert, verschieden von „nicht erfasst“. Das Feld wird wie andere übernommen (LF-11) und als geändert
  markiert, wenn sich Filter oder Stärke ändern (LF-12); geändert ist, was sich als Sammlung von
  Filter mit Stärke unterscheidet (jede Nennung zählt, die Reihenfolge nicht). Einen Filter löschen fasst keine Werte an
  (LF-63); beim Zusammenlegen zweier Projekte (LF-05) werden Filter gleichen Namens zu einem, mit den
  Stärken beider.
- **LF-46 Muss** Vorschläge: ein Zahl- oder Textfeld kann eine Liste fester Werte anbieten, als Chips
  unter dem Feld, ein Tipp setzt den Wert; eigene Eingabe bleibt immer möglich. Ein Chip setzt den Wert
  genau wie eine Eingabe (dieselbe Prüfung, dasselbe gespeicherte Format). Zahlen und Shutter sind mit
  Punkt gespeichert, die deutsche Anzeige zeigt Komma, die Eingabe nimmt beides; andere Texte bleiben,
  wie sie getippt sind (`"2,4 m"`). Standard (gespeicherte
  Form): ISO `100` `200` `400` `800` `1600` `3200` `6400`; Blende `1.4` `2` `2.8` `4` `5.6` `8` `11`
  `16`; FPS `23.976` `24` `25` `30` `48` `50` `60` `120`; Shutter `45°` `90°` `172.8°` `180°` `360°`;
  Farbtemperatur `2700` `3200` `4300` `5600` `6500`. Die Liste ist je Feld in der Vorlage änderbar.
  Eine Einheit an einem Feld, das der Nutzer anlegt, wird nur angezeigt, nicht gespeichert (gespeichert
  wird sie nur bei Shutter, LF-14).
- **LF-47 Muss** Die Einstellungen eines Felds (Entwurf G) sind auf schnelle Bedienung am Set geprüft:
  jede Einstellung, die die Eingabe am Take ändert (Art, Einheit, Tastatur, Vorschläge, übernehmen,
  Pflicht), ist mit höchstens zwei Tipps erreichbar; selten Gebrauchtes (Exportschlüssel, Bedingung)
  steht darunter.

### Vollständigkeit

- **LF-50 Muss** Ein Take ohne Wert in einem Pflichtfeld (auch der Ebene Neue Einstellung) gilt als
  unvollständig; ein Splat mit offener Erinnerung ebenso; der Drehtag, wenn ein Pflichtfeld der Ebene
  Drehtag leer ist.
- **LF-51 Muss** Übersicht „Offen“ je Drehtag: der Drehtag selbst, unvollständige Takes und Splats mit
  den fehlenden Feldern, antippen springt hin.

### Export und Import

- **LF-60 Muss** Export je Drehtag als ZIP: „ZIP teilen“ erstellt das ZIP und öffnet sofort das
  Android-Teilen-Menü (ein Tipp); daneben „In Ordner speichern“ (Storage Access Framework):
  ```
  <Drehtag>/
    Takes/<Bild>_<Einstellung>_T<Take>/take.yaml   je Take, Abschnitt 6.1
    Splats/S<n>/splat.yaml                          je Splat, Abschnitt 6.2
    drehtag.yaml                                    Felder der Ebene Drehtag, Abschnitt 6.2
    datenblatt.json                                 alle Daten des Drehtags (Abschnitt 6.3)
    takes.csv                                       ein Take je Zeile, eine Spalte je Feld
    datenblatt.pdf                                  Tabellen der Takes und Splats (LF-62)
  ```
  Vor dem Export nennt die App die Lücken (LF-50); Export bleibt möglich.
- **LF-61 Muss** Sicherung aller Daten des Geräts als eine JSON-Datei und Import davon: ersetzen oder
  zusammenführen. Zusammenführen gilt je Wert: die spätere Änderung gewinnt, auch das Leeren;
  „gelöscht“ ist dabei ein Wert des Eintrags wie andere (LF-63). Das Ergebnis ist auf beiden Geräten
  gleich, unabhängig von Reihenfolge und Wiederholung. Gleiche IDs sind ein Eintrag (6.3); gleiche Namen
  werden nie von selbst vereint, dafür gibt es „zusammenlegen“ (LF-05). Klappen (Take-Nummer, `S<n>`) ändert das Zusammenführen nie;
  doppelte werden gewarnt (LF-16, LF-30). Ein Projekt ist nur auf dem Gerät gelöscht, auf dem es
  gelöscht wurde: Zusammenführen überträgt keine Löschung, und eine Fassung, die anderswo sichtbar ist,
  kommt mit einer Sicherung wieder auf das Gerät (Eigentümer, 16.12.2026). Ein gelöschter Drehtag bleibt
  bestehen, solange er Einträge enthält, die das löschende Gerät nicht in ihm kannte (auch solche, die
  durch Zusammenlegen, LF-05, erst später zu ihm gehören) (sie bleiben sichtbar,
  mit den Behältern, in denen sie liegen, etwa ihrem Drehtag; alles andere bleibt gelöscht). Kollisionen
  von Exportschlüsseln gelten je Datei: Take und Neue Einstellung zusammen (`take.yaml`), Splat für sich
  (`splat.yaml`), Drehtag für sich (`drehtag.yaml`), jeweils mit den festen Schlüsseln dieser Datei
  (6.1, 6.2). Verglichen werden die ausgeschriebenen Pfade (ein Objektivfeld `K` schreibt `K.name`
  usw.): zwei Pfade kollidieren, wenn sie gleich sind oder einer in dem anderen liegt (`notiz` und
  `notiz.text`; nicht `hero.iso` und `hero.iso_max`, nicht `objektiv` und `objektiv.blende`). Dann gilt
  das später angelegte Feld als ausgeschaltet, bis sein Schlüssel geändert wird; die Vorlage und der
  Import melden es. Seine Werte bleiben gespeichert und sind nach dem Ändern des
  Schlüssels wieder im Export.
- **LF-63 Muss** Nichts geht durch Löschen sofort verloren. Jedes Löschen (Take, Splat, Drehtag, Objektiv,
  Feld, Projekt) zeigt einige Sekunden „Rückgängig“, höchstens bis zur nächsten Seite; das Gelöschte liegt 14 Tage im Papierkorb
  (in den Einstellungen), wiederherstellbar; danach verschwindet der Eintrag aus der Liste, und die
  Dateien der Medien (Fotos, Sprachnotizen), die dann weg sind, werden vom Gerät entfernt. Ein Import
  „Ersetzen“ legt die bisherigen Daten vorher als Sicherung in den Papierkorb; der Papierkorb des
  Geräts bleibt dabei erhalten, der aus der Sicherung kommt hinzu; liegt dieselbe ID in beiden, werden
  die beiden Einträge zusammengeführt wie in LF-61. Wertänderungen lassen
  sich nicht rückgängig machen. Löschen fasst keine Werte an: ein Feld oder Objektiv aus dem
  Papierkorb bringt alle seine Werte in allen Takes zurück; solange es gelöscht ist, lesen sich seine
  Werte als leer. Löschen und Wiederherstellen sind Änderungen mit Marke wie andere; beim
  Zusammenführen (LF-61) gewinnt die spätere, auf beiden Geräten gleich; nur das Löschen eines Projekts
  überträgt es nicht. Die 14 Tage zählen auf diesem
  Gerät ab dem Moment, in dem es das Löschen gesehen hat (bei einem Löschvermerk von einem anderen
  Gerät ab dem Zusammenführen, bei falscher Uhr ab der höchsten Marke). Die Daten im Datenblatt (ID,
  Marken, Werte, Namen, Medieneinträge) werden nie entfernt, damit das Zusammenführen stimmt; hat
  ein anderes Gerät den Eintrag später wiederhergestellt, ist er wieder da, und die Datei eines
  Mediums kommt beim Abgleich zurück. Die Dateien eines Mediums gehen frühestens beim zweiten
  Start, einen Tag nachdem der erste Start sie fällig fand, und nur, wenn die Uhr nicht hinter der
  höchsten Marke liegt und der Server die Datei nachweislich hat: bei einem Medium eines anderen
  Geräts, weil sie von dort kam, bei einem eigenen, weil dieses Gerät sie hochgeladen hat oder sie
  in der Liste des Servers sah. Ohne Konto oder für nie hochgeladene Medien bleibt die Datei. Der Zeitpunkt, an dem das Gerät das Löschen sah, liegt nur auf dem Gerät
  (`papierkorb.yaml`, `medienserver.yaml`), in keiner Sicherung, keinem Export und keiner Gerätedatei.
  Was das Zusammenführen als gelöscht übernimmt, liegt auf diesem Gerät ab dann 14 Tage im Papierkorb.
  Die bei „Ersetzen“ abgelegte Sicherung wird wie ein Import zurückgeholt (ersetzen oder
  zusammenführen); das Gerät behält bei „Ersetzen“ seine Löschvermerke und belegten IDs.
  Ein gelöschtes Projekt wird nach den 14 Tagen ganz von diesem Gerät entfernt (Eigentümer,
  16.12.2026): Daten, Bilder, Sprachnotizen und LUTs, auch die, die kein Server hat, Verknüpfung, Konto samt
  Passwort und Einstellungen, ebenfalls frühestens beim zweiten Start. Was ein anderes Projekt zeigt,
  bleibt. Auch die automatischen Kopien enthalten es dann nicht mehr, und die Exporte und Sicherungen,
  die noch im Zwischenspeicher der App liegen, gehen mit; was geteilt oder gespeichert wurde, bleibt.
  Solange ein Projekt auf dem Gerät nicht lesbar ist, wird nichts entfernt. Später kann eine neue
  Fassung wieder auf das Gerät kommen: mit einer Sicherung oder aus seinem Klappe-Ordner.
- **LF-62 Soll** `datenblatt.pdf` je Drehtag: eine Tabelle der Takes mit einer Spalte je
  eingeschaltetem Take-Feld, dazu die Splats.

### Abgleich mit Klappe

Die Daten fließen in das Klappe-Projekt zurück (Klappe `FORMAT.md`, Abschnitt `unterwegs/`):
jedes Gerät schreibt seine eigene Datei, liest die der anderen und führt sie zusammen wie in LF-61.

- **LF-70 Muss** Konto je Projekt, auf der Seite „Server und Abgleich“ der Einstellungen
  (Reiter „App“): WebDAV-Adresse
  (z. B. Nextcloud), Benutzer, App-Passwort; „Prüfen“ meldet, ob die Verbindung steht. Jedes Projekt hat sein eigenes Konto;
  „Abmelden“ löscht nur das Konto und das Passwort dieses Projekts. Ein Projekt ohne Konto bietet
  „Konto von … übernehmen“ mit dem Konto eines anderen Projekts an: Adresse und Benutzer werden
  kopiert, das Passwort legt die App für das neue Projekt im Schlüsselspeicher an. Verbunden wird nur über HTTPS mit
  einem Zertifikat, dem das System vertraut; selbst installierte Zertifikate gelten nicht, weil
  jemand mit einem solchen das Passwort mitlesen könnte. Das Passwort liegt nur im
  Schlüsselspeicher des Systems (Android Keystore, auf dem Desktop Secret Service oder KWallet), je
  Projekt unter einem eigenen Eintrag, und steht in keiner Datei der App, keiner Sicherung, keinem Export und keinem Log. Ohne Konto arbeitet die App wie bisher.
- **LF-71 Muss** Ein Projekt ist mit einem Klappe-Projekt verknüpft: „Neues Projekt“ bietet die
  Klappe-Projekte des Kontos an (Ordner mit `projekt.toml`); ein vorhandenes Projekt lässt sich
  nachträglich verknüpfen. Ein Klappe-Projekt, in dem schon Geräte Daten abgelegt haben, bringt sie
  beim ersten Abgleich mit: „Neues Projekt“ übernimmt dann deren Projekt mit seinen Kennungen,
  statt ein zweites anzulegen, und ein nachträglich verknüpftes eigenes Projekt wird mit ihm
  zusammengelegt (LF-05, ohne Rückfrage, weil der Nutzer die Verknüpfung gewählt hat). Drehtage
  gleichen Namens, die zwei Geräte offline angelegt haben, bietet die App wie in LF-05 zum
  Zusammenlegen an; Felder gleichen Schlüssels behandelt LF-61. Ohne Verknüpfung bleibt ein Projekt
  nur auf dem Gerät. Die Verknüpfung gilt für das Konto des Projekts (LF-70).
- **LF-72 Muss** Abgleich beim Start der App und mit einem Tipp „Abgleichen“, je Projekt mit
  seinem eigenen Konto (ein Projekt ohne Konto bleibt lokal und meldet nichts): die App holt das
  Klappe-Projekt (nur lesend) und die Dateien der anderen Geräte, führt zusammen (LF-61), speichert
  und lädt ihre eigene Datei hoch (`unterwegs/vfx/<gerät>.yaml`; die Kennung des Geräts entsteht je
  Installation; eine eingespielte Sicherung übernimmt nie die Kennung eines anderen Geräts als
  eigene, so dass ein zweites Handy seine eigene Datei schreibt). Die Eingabe am Set wartet nie darauf; ohne Netz geht nichts
  verloren, die Startseite zeigt „zuletzt abgeglichen“ mit Uhrzeit. Ein Klappe-Projekt, das die App
  nicht lesen kann (neueres Format), und eine Gerätedatei mit neuerem Schema werden gemeldet und
  nicht überschrieben; die App arbeitet mit dem zuletzt geholten Stand weiter.
- **LF-73 Muss** Shot je Einstellung: Das Blatt „Neue Einstellung“ (LF-20) bietet die Shots der Szene
  aus dem Klappe-Projekt an (Bild = Szenennummer), vorgeschlagen ist der mit der Nummer
  `<Bild>.<Einstellung>`. Gibt es den passenden Shot im Plan nicht (Unvorhergesehenes am Set), nimmt
  das Feld freien Text. Die Wahl gilt für alle Takes der Einstellung, ist änderbar und steht in
  `take.yaml` (`shot`).
- **LF-74 Muss** Was Klappe in seiner eigenen Datei einstellt (Feldvorlage, Objektive, Filter),
  übernimmt die App beim Abgleich wie eine Änderung eines anderen Geräts; Änderungen am Set fließen
  ebenso zurück. Shots, Szenen und die VFX-Checkliste schreibt nur Klappe; „erledigt“ übernimmt
  Klappe selbst aus den Set-Daten.
- **LF-75 Muss** Abgleichstand: Auf den Seiten eines verknüpften Projekts (Startseite, Projekte)
  zeigt ein kleiner Status, wann dieses Gerät zuletzt erfolgreich mit dem Klappe-Projekt
  abgeglichen hat und ob Änderungen dieses Geräts auf den Upload warten („Abgeglichen 14:20“,
  „Änderungen warten“, „Noch nie abgeglichen“, beim Abgleich „Gleiche ab …“). Ein Tipp darauf
  gleicht ab (LF-72); ohne Konto öffnet er die Kontoeinstellungen. Kommt das Netz zurück, während Änderungen warten, gleicht die App von selbst
  ab. Ohne Verknüpfung zeigt die App nichts. Der Stand liegt nur auf dem Gerät, in keiner
  Sicherung und keinem Export.
- **LF-76 Soll** Tagesabschluss: Im Export-Reiter des Drehtags führt ein Knopf „Tag abschließen“ in
  einem Zug durch das Ende des Tages, Schritt für Schritt mit Stand in Worten (erledigt,
  übersprungen, fehlgeschlagen): 1. die offenen Punkte des Tages (LF-51), mit Sprung dorthin; sind
  welche da, steht „! n offen“ statt „erledigt“, sie halten aber nicht auf. 2. Abgleich mit Klappe (LF-72), wenn das Projekt verknüpft ist und ein Konto
  besteht, sonst übersprungen mit Hinweis; ein fehlgeschlagener Abgleich hält nicht auf. 3. ZIP des
  Drehtags (LF-60) und Sicherung (LF-61) schreiben. 4. ZIP und Sicherung teilen oder in einen
  Ordner speichern. 5. den Tag mit der Uhrzeit als abgeschlossen markieren („Tag abgeschlossen
  21:40“), nur wenn ZIP und Sicherung da sind; bis das ZIP geteilt oder gespeichert ist, steht dort
  „ZIP noch nicht geteilt“ (nach dem Öffnen des Teilen-Fensters gilt es als geteilt). Die Marke steht im Export-Reiter und in der Tagesliste
  des Projekts; wird der Tag danach geändert (auch durch einen Abgleich), steht dort „danach
  geändert“. Der Ablauf lässt sich beliebig oft wiederholen. Die Marke liegt nur auf dem Gerät, in
  keiner Sicherung und keinem Export, und geht an kein anderes Gerät.
- **LF-77 Muss** Shots des Drehtags: Der Tab „Offen“ (LF-51) zeigt über den offenen Punkten die
  VFX-Shots der Szenen, die an diesem Drehtag mindestens einen Take haben (Klappe kennt noch
  keinen Drehplan); sie wächst mit jedem neuen Bild. VFX-Shot ist ein Shot des verknüpften
  Klappe-Projekts, der nach Klappes Regel VFX verlangt (ein Effekt oder ein Bedarf an einem Punkt
  der VFX-Checkliste des Projekts). Je Shot: Nummer, Effekttext, die benötigten Checklistenpunkte
  mit ihren Namen, die Zahl der Takes heute und insgesamt (LF-73), der Stand „offen“ (kein Take)
  oder „gedreht“ (mindestens ein Take) und „HDRI“, wenn eine Einstellung des Shots in „Neue
  Einstellung“ das Feld `hdri` mit Ja beantwortet. Nur lesend: Die App schreibt nichts nach Klappe
  (E-20) und hakt nichts ab. Ohne Verknüpfung oder vor dem ersten Abgleich erklärt die Liste, dass
  sie die Klappe-Verknüpfung braucht; ein unlesbarer Stand der Kopie ergibt eine leere Liste mit
  Hinweis, nie einen Fehler. Die Eingabe am Set bleibt unberührt.
- **LF-78 Soll** Wer zuletzt geändert hat: Die Take-Seite und die Scan-Seite zeigen unter dem Kopf eine
  schlanke Zeile „Zuletzt: VFX-Assistenz · 11:42“ (Gerät und Zeit der jüngsten Änderung am Take samt
  Antworten seiner Einstellung, bzw. am Scan; an einem anderen Tag mit Datum davor). Dieses Gerät heißt
  „dieses Gerät“, ein anderes ohne Namen „anderes Gerät“; ein nie bearbeiteter Eintrag zeigt nichts.
  Jedes Gerät bekommt in den Einstellungen einen Namen (anfangs leer); der Abgleich schreibt ihn als
  `unterwegs/geraete/<gerät>.yaml` (`schema` 1, `name`) in das Klappe-Projekt und liest die Namen der
  anderen von dort. Eine unlesbare oder neuere Namensdatei eines anderen Geräts wird übergangen und
  stört den Abgleich nicht. Der Name dieses Geräts und die gelesenen Namen liegen nur auf dem Gerät, in
  keiner Sicherung und keinem Export, und bleiben bei Geräteübertragung zurück wie die Geräte-Id.
- **LF-79 Soll** Referenzfoto und Sprachnotiz (Eigentümer 06.12.2026): An einem Take hängen Fotos und
  Sprachnotizen, an einem Splat Fotos (keine Sprachnotiz). Die Dateien liegen nur auf dem Gerät, in
  `<Daten>/medien/<id>.<ext>` (`jpg`, `m4a`); weder Sicherung (LF-61) noch automatische Kopie noch
  Android-Sicherung enthalten sie, die Sicherung hält nur die Einträge. Eine Datei ist höchstens 5 MB
  groß, sonst nennt die App den Grund. Die App nimmt die Datei zuerst in ihren Ordner und speichert
  dann den Eintrag; schlägt eines fehl, bleibt der Stand wie er war. Löschen versteckt den Eintrag
  mit „Rückgängig“; die Datei bleibt, es gibt noch keinen Papierkorb dafür. Das ZIP des Drehtags
  (LF-60) enthält die Dateien neben `take.yaml` bzw. im Splat-Ordner; fehlt eine auf diesem Gerät,
  nennt der Export sie als Lücke und läuft trotzdem. Der Abgleich legt jede Datei einmal als
  `unterwegs/vfx/medien/<gerät>/<id>.<ext>` ab und lädt die der anderen Geräte nach den Daten im
  Hintergrund herunter; die Eingabe wartet nie darauf, ein fehlendes Netz oder eine noch nicht
  vorhandene Datei heißt „später“. Foto verkleinern (lange Kante 2048 px, EXIF samt GPS bleibt) und
  Sprachnotiz auf höchstens 2 Minuten begrenzen kommen mit der Aufnahme.

## 5. Nichtfunktionale Anforderungen

- **NF-01 Muss** Vollständig offline nutzbar; Abgleich nur mit dem WebDAV-Konto der Produktion
  (LF-70), kein eigener Server, kein Konto beim Hersteller, keine Werbung, kein Tracking.
- **NF-02 Muss** Jede Eingabe sofort lokal gespeichert (kein Speichern-Knopf); App-Abbruch, Akku leer
  oder Absturz mitten im Schreiben verliert nichts außer höchstens der Eingabe, die gerade getippt
  wurde. Ist der Speicher voll, sagt die App es, und der zuletzt gespeicherte Stand bleibt lesbar.
- **NF-03 Muss** Dunkles Design als Vorgabe, gedimmt für dunkle Sets; keine grellen Flächen; helles
  umschaltbar.
- **NF-04 Muss** Tippziele mindestens 48 dp, Einhandbedienung (Hauptaktionen unten), Zahlenfelder mit
  Zifferntastatur mit Dezimalzeichen, Einheiten fest angezeigt.
- **NF-05 Muss** „Nächster Take“ ein Tipp; ein übernommener Wert ändern höchstens zwei Tipps.
- **NF-06 Muss** Android 10 oder neuer, Hochformat.
- **NF-07 Muss** Oberfläche Deutsch und Englisch; Zahlen mit Komma in der deutschen Anzeige, im Export
  mit Punkt.
- **NF-08 Muss** Ein Tipp auf „Nächster Take“, einen Reiter oder einen Wechsel zu einer anderen Seite
  (auch Einstellungen, Vorlage, Feld) zeigt die neue Ansicht in unter 300 ms, ohne sichtbares Flackern
  oder Springen (gemessen auf einem Pixel 4); App-Start bis zur Startseite unter 1,5 s, „Weiter“ bis
  zum letzten Take unter 300 ms.
- **NF-09 Muss** Datenformat versioniert (`schema` in JSON und YAML); spätere Fassungen lesen ältere
  Exporte.

## 6. Datenformate

### 6.1 `take.yaml` (je Take, Schema 3)

Feste Schlüssel: `schema`, `klappe`, `shot` (LF-73; ohne Wahl `null`, immer geschrieben), `drehtag`, `uhrzeit`, `splat` (LF-17; ohne Scan `null`), `hero.datei`, `witness.datei`. Alle anderen
Schlüssel kommen aus den Exportschlüsseln der eingeschalteten Felder der Ebenen Take und Neue
Einstellung; Punkte im Schlüssel bilden die Verschachtelung.

- Reihenfolge: `schema`, `klappe`, `shot`, `drehtag`, `uhrzeit`, `splat`, dann die Take-Felder in der Reihenfolge der
  Vorlage, dann die Felder der Neuen Einstellung. Eine verschachtelte Gruppe steht dort, wo ihr erster
  Schlüssel steht; `hero.datei` und `witness.datei` sind der erste Schlüssel ihrer Gruppe. Hat eine
  der beiden Gruppen kein eingeschaltetes Feld, steht sie mit nur `datei` direkt nach `splat`.
- Ein Feld der Art Objektiv mit dem Exportschlüssel `K` schreibt `K.name`, `K.brennweite_mm`,
  `K.anamorph`, `K.squeeze` (`null` bei sphärisch). Andere Felder dürfen in dieselbe Gruppe schreiben
  (`objektiv.blende`).
- Der Präfix `einstellung_neu.` ist Teil der Exportschlüssel der Standardvorlage, kein Automatismus.
- Die Standardvorlage nimmt die Schlüssel der Fassung 1, wo es den Wert dort gab (`hero.iso`,
  `objektiv.blende`, `fokusring.art` …); neu sind `kamera.stativ`, `witness.lief`, `muster.drin`,
  `fokus.*`, `filter`, `einstellung_neu.*`.
- Ein Feld der Art Filter mit dem Exportschlüssel `K` schreibt eine Liste `K: [{name, staerke}]`,
  `staerke` als Text oder `null` (ohne Stärke); „keine Filter“ ist `[]`, nicht erfasst ist `null`.
  In `takes.csv` steht es in einer Spalte als `ND=0.6|Pol` (Name `=` Stärke, Filter durch `|`
  getrennt), „keine Filter“ als `-`, nicht erfasst als leere Zelle. Namen und Stärken der Filterliste dürfen
  `=` und `|` nicht enthalten, ein Name nicht `-` heißen; die App lehnt das bei der Eingabe ab (LF-48).
- Felder ohne Wert als `null`, jeder Text in Anführungszeichen, Zahlen mit Punkt, Zeitfelder wie
  `uhrzeit` als ISO 8601 mit Datum und Zeitzone.

```yaml
schema: 3
klappe: {bild: "12", einstellung: "4", take: 3}
shot: {id: "k3m7q2xa", nummer: "12.4"}   # frei: {id: null, nummer: "12.4 Insert"}; ohne Wahl: null
drehtag: {name: "DT05", datum: "2026-12-03"}
uhrzeit: "2026-12-03T22:13:07+01:00"   # auf die Sekunde (LF-13)
splat: "S3"
hero:
  datei: null                  # über die Klappe zugeordnet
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
filter:
  - {name: "ND", staerke: "0.6"}
  - {name: "Pol", staerke: null}
kamera:
  stativ: true
  hoehe_cm: 142                # nur bei Stativ, sonst null
witness:
  datei: null                  # über die Klappe zugeordnet
  lief: true
fokus: {start: 2.4, ende: 1.1, einheit: "m"}
fokusring: {art: "band"}       # band | graviert
muster: {drin: true}
einstellung_neu:               # Felder der Ebene „Neue Einstellung“ dieser Einstellung
  hdri: true
```

### 6.2 `splat.yaml` (je Splat) und `drehtag.yaml`

`drehtag.yaml` hat `schema`, `drehtag` und die eingeschalteten Felder der Ebene Drehtag nach ihren
Exportschlüsseln (Regeln wie 6.1). `splat.yaml`:

```yaml
schema: 2
splat: "S3"
drehtag: {name: "DT05", datum: "2026-12-03"}
raum: "Salon"
licht: "Nacht"
uhrzeit: "2026-12-03T21:30:00+01:00"
erinnerung: {kalibriermuster: true, farbtafel: false, licht_wie_dreh: true, distometer: true, osmo: true, nikon: false}
```

### 6.3 `datenblatt.json` und Sicherung

Alle Projekte (ID, Name, Spanne und Tag/Nacht-Fenster aus LF-32) mit Feldvorlage, Objektivliste und
allen Entitäten (Drehtag, Take, Antworten je Einstellung, Splat) mit stabilen IDs (UUID; Antworten aus
Drehtag, Bild und Einstellung abgeleitet; die Felder der Standardvorlage haben feste IDs, gleich auf
jedem Gerät, und gelten je Projekt; alle anderen, auch Projekt und Drehtag, zufällig). Löschvermerk und Feld-IDs gelten nur in
ihrem Projekt. Zeitstempel und Werte von Zeitfeldern
(ISO 8601 mit Zeitzone), `schema`. Werte je Feld-ID. `datenblatt.json` enthält die Daten des
Drehtags ohne Änderungsmarken. Die Sicherung (`backup`: 1, ihre eigene Nummer; `projects` mit den Köpfen aller Projekte, `vfx`, `sucher` und `material` mit den Daten der Module je Projekt, jeder Teil mit seinem eigenen `schema`) enthält zusätzlich je Wert eine
Änderungsmarke (Zeit, Zähler, Gerät), je Eintrag den Löschstatus mit Marke und den Papierkorb (LF-63);
sie dient dem Import (LF-61).

## 7. Abgrenzung (nicht in dieser Fassung)

- Keine Verbindung zu Kameras, Osmo-App oder Timecode; keine Zuordnung von Dateien (macht Klecks).
- Kein eigener Server; abgeglichen wird nur über WebDAV (LF-72). Keine Rechte je Person.
- Kein Durchlauf, keine Lageskizze, keine Stoppuhr.
- Kein iOS.

## 8. Abnahme

- Ein Drehtag mit 3 Einstellungen (zwei Objektive) und 12 Takes ist in unter 5 Minuten eingegeben;
  „Nächster Take“ übernimmt alle Werte, eine geänderte Blende ist markiert.
- Eine neue Einstellung fragt „HDRI mitgenommen?“; die Antwort steht in jeder `take.yaml` der Einstellung.
- Ein Splat zeigt die Erinnerungen; eine offene steht in „Offen“.
- Ein Take ohne Blende steht in „Offen“; der Export nennt die Lücke und läuft trotzdem.
- Ein Take 2 h 30 min nach dem letzten Splat zeigt die Warnung aus LF-32.
- Take per − auf eine vorhandene Nummer stellen: Warnung; im ZIP zwei Ordner, `…_T2` und `…_T2_2`.
- Ein Feld in der Vorlage ausschalten: es verschwindet aus dem Take und aus `take.yaml`; einschalten: der
  alte Wert ist wieder da.
- Flugmodus während der ganzen Eingabe; App hart beenden – keine Daten fehlen. Ebenso beim Beenden
  mitten im Schreiben (Test mit vielen Abbrüchen) und bei vollem Speicher.
- Einen Take, einen Drehtag und ein Projekt löschen: „Rückgängig“ bringt sie zurück; nach einem
  Neustart aus dem Papierkorb wiederherstellbar.
- „ZIP teilen“ öffnet das Teilen-Menü; das geteilte ZIP lässt sich entpacken und hat die Struktur aus
  LF-60.
- Zwei Projekte mit eigener Vorlage; Wechsel über „Wechseln“ auf der Startseite oder im Seitenmenü.
- Zwei Geräte mit demselben Drehtag: A setzt eine Blende, B leert ein anderes Feld, A löscht einen Take,
  den B kannte; gegenseitig zusammengeführt sind beide Geräte gleich, in beiden Reihenfolgen und bei
  Wiederholung; der gelöschte Take bleibt gelöscht, bis er aus dem Papierkorb kommt.
- A löscht einen leeren Drehtag, B hat darin Takes: nach dem Zusammenführen ist der Drehtag mit den
  Takes da. Zwei Felder mit gleichem Exportschlüssel: das später angelegte gilt als aus und wird gemeldet.
- Bild `12a` steht als `12A` im ZIP; Shutter `180` wird `"180°"`, `1/50` bleibt.
- Eine Uhrzeit nach Mitternacht mit Datum eingeben: sie steht mit diesem Datum in `take.yaml`.
- Ein Vorschlag-Chip setzt den Wert mit einem Tipp; eine eigene Eingabe daneben geht; `2,8` und `2.8`
  ergeben denselben Wert.
- Take löschen, auf demselben Gerät wiederherstellen, mit einem Gerät zusammenführen, das den Löschvermerk
  hat: der Take bleibt da.
- Zwei Projekte mit je `DT01` auf zwei Geräten zusammenführen: zwei getrennte Drehtage.
- Dasselbe Projekt und darin `DT05` offline auf zwei Geräten angelegt: nach dem Zusammenführen zeigt die
  App beide Projekte und beide `DT05` und bietet „zusammenlegen“ an; danach ein Projekt, ein `DT05` mit
  allen Takes, Standardfelder nicht doppelt; auf dem anderen Gerät nach dem nächsten Zusammenführen ebenso.
- Ein Feld und ein Objektiv löschen und wiederherstellen: alle Werte sind wieder da.
- „Ersetzen“ und danach die früheren Daten aus dem Papierkorb zurückholen: alles wieder da.
- A benennt `DT05` in `DT04` um, B legt offline `DT05` an: nach dem Zusammenführen zwei Drehtage, `DT04`
  mit A's und `DT05` mit B's Takes, keine Meldung.
- Take mit ND 0.6 und Pol, nächster Take übernimmt beide; ND auf 0.9 geändert ist markiert; `take.yaml`
  enthält die Liste wie in 6.1; „keine Filter“ ergibt `filter: []`, nicht erfasst `filter: null`; in
  `takes.csv` stehen `ND=0.9|Pol`, `-` und eine leere Zelle. Einen Filter aus der Liste löschen: die
  Takes behalten ihre Werte. Zwei Projekte mit „ND“ (0.3, 0.6) und „ND“ (0.9) zusammenlegen: ein „ND“
  mit allen drei Stärken. Ein Take mit ND 0.6 und ND 0.3 zugleich: beide stehen in `take.yaml`.
- Ein Splat-Feld mit Schlüssel `uhrzeit` gilt als aus; eine Take-Notiz und eine Splat-Notiz `notiz`
  bleiben beide an.
- Der ZIP-Export eines Drehtags ergibt die Struktur aus LF-60; jede `take.yaml` lässt sich mit PyYAML laden
  und enthält die festen Schlüssel aus 6.1.
- JSON-Sicherung exportieren, App-Daten löschen, importieren: alle Daten wieder da.
- „Nächster Take“ zeigt den neuen Take auf einem Pixel 4 in unter 300 ms (NF-08).
- Zwei Handys und Klappe mit demselben Klappe-Projekt auf einer Nextcloud: A legt Takes an, B Splats,
  Klappe schaltet ein Feld der Vorlage ein; nach dem Abgleich aller drei sind die Daten überall gleich,
  in `unterwegs/vfx/` liegt je Gerät eine Datei, und keine Konfliktkopie entsteht.
- Flugmodus am Set, Takes anlegen, Netz wieder an: „Abgleichen“ lädt sie hoch, nichts fehlt.
- Splat S3 um 20:00, Take um 20:30: der Take nennt `splat: "S3"`; ein Take vor jedem Splat hat
  `splat: null`, einer wird von Hand auf S3 gestellt. Fokus `2,4` bei Einheit m steht als
  `fokus: {start: 2.4, …, einheit: "m"}` in `take.yaml`; ein alter Fokustext „Wand“ steht danach in der Notiz.
- Neue Einstellung zu Bild 12 nach Einstellung 2: die Shots von Szene 12 stehen zur Wahl, `12.3` ist vorgeschlagen; ein
  freier Text „12.3 Insert“ geht ebenso und steht in `take.yaml`.
