# Klappe Companion

Handy-App neben [Klappe](https://git.arianw.de/shrippen/klappe) für Drehort und Set
(Android, später Plasma Mobile). Arbeitet ohne Netz.

## Funktionen

- **VFX-Datenblatt:** Takes und Splats je Drehtag, eigene Felder je Projekt, Fotos und
  Sprachnotizen, Export als ZIP.
- **Licht:** Handykamera als Monitor mit LUT, Falschfarben, Waveform und Vektorskop; misst, wie
  gleichmäßig ein Greenscreen ausgeleuchtet ist.
- **Sucher:** zeigt Brennweiten im eigenen Kameraformat, mit Rahmenlinien und LUT; Standbilder je
  Drehort.
- Abgleich mit dem Klappe-Projekt über WebDAV, etwa in einer Nextcloud.
- Oberfläche deutsch und englisch.

## Installation

Android 10 oder neuer (64-Bit-ARM): signiertes APK aus den
[GitHub-Releases](https://github.com/shrippen/klappe-companion/releases). Änderungen:
[`CHANGELOG.md`](CHANGELOG.md).

## Entwickeln

Qt Quick mit Kirigami und Kante, Kern in Rust (cxx-qt). Bauen: [`agent.md`](agent.md), Abschnitt
„Bauen“. Aufbau: [`ARCHITECTURE.md`](ARCHITECTURE.md).

Lizenz: MIT.
