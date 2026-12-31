# PaperBak — Dateien auf Papier sichern und aus Scans wiederherstellen

[English](README.md) · [Русский](README.ru.md) · Deutsch · [Français](README.fr.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Italiano](README.it.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [Herunterladen](#download)

PaperBak ist ein kostenloses Open-Source-Programm für Offline-Backups unter macOS und Ubuntu. Es kodiert eine Datei als Schwarz-Weiß-Raster in einer PDF-Datei. Drucken Sie die Seiten im A4-Format aus und scannen Sie sie später mit 600 dpi, um die Datei bytegenau wiederherzustellen.

![julia.png auf drei A4-Blättern drucken und aus Scans mit 600 dpi bytegenau wiederherstellen](docs/images/paperbak.png)

Die Desktop-App und das Kommandozeilenprogramm verwenden dasselbe Archivformat v1. So können Sie eine Sicherung auf einem System erstellen und auf dem anderen wiederherstellen.

> Maschinelle Übersetzung. Im Zweifel gilt die englische Fassung. [English](README.md)

[PaperBak](paperbak-spec.de.md) · [FORMAT v1](FORMAT.de.md)

[Reserveblätter](#how-many-recovery-sheets-do-i-need) · [macOS](#install-on-macos) · [Ubuntu](#install-on-ubuntu) · [Demo ausprobieren](#try-it-without-a-printer) · [Sicherung drucken](#make-and-test-a-paper-backup) · [Befehlszeile](#command-line) · [Python](#recover-with-python)

<a id="download"></a>

## Herunterladen PaperBak 0.1.3

Laden Sie das Installationsprogramm und die Prüfsumme aus derselben Zeile herunter. Speichern Sie beide Dateien in einem Ordner. Für die Installation eines fertigen Pakets ist Rust nicht erforderlich.

| System | Installateur | Prüfsumme | Installation |
|---|---|---|---|
| macOS 13+ · Apple Silicon | [PaperBak-0.1.3-macOS-arm64.dmg](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg.sha256) | [macOS](#install-on-macos) |
| Ubuntu 24.04 · Intel / AMD (amd64) | [paperbak_0.1.3_amd64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |
| Ubuntu 24.04 · ARM64 | [paperbak_0.1.3_arm64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |

[Release Notes und alle Dateien](https://github.com/ekomissarov/paperbak/releases/tag/v0.1.3)

PaperBak 0.1.3 bietet zehn Sprachen. Wählen Sie Ihre Sprache in der Seitenleiste unter „Hilfe“.

| Sicherung erstellen | Wiederherstellen und prüfen |
|:---:|:---:|
| [![PaperBak — 2 Datenblätter und 1 Reserveblatt](docs/images/screenshots/de-save.webp)](docs/images/screenshots/de-save.webp) | [![PaperBak — Blätter 1 und 3 reichen für eine exakte Kopie](docs/images/screenshots/de-restore.webp)](docs/images/screenshots/de-restore.webp) |
| 2 Datenblätter und 1 Reserveblatt | Blätter 1 und 3 reichen für eine exakte Kopie |

Sie können die [Demo-PDF](demo/parity-test.pdf) auch direkt in PaperBak öffnen.

## Welche Dateien eignen sich für die Langzeitarchivierung auf Papier?

Legen Sie etwa eine kleine Konfigurationsdatei als Ausdruck zum Wartungshandbuch eines Geräts. Bei Bedarf lässt sich die Datei aus den Scans unter dem im Archiv gespeicherten Namen wiederherstellen. Kurze Notizen können Sie im Modus „Einfach“ auch von Hand übertragen.

Testen Sie die Wiederherstellung vom Papier und bewahren Sie eine separate digitale Kopie auf. Falls die App nicht mehr verfügbar ist, kann der [unabhängige Python-Decoder](#recover-with-python) v1-Archive aus Scans oder einer PaperBak-PDF wiederherstellen.

> **Die Daten sollen PaperBak überdauern.**
>
> Eine Wiederherstellung ist auch ohne die ursprüngliche Software, ihren Quellcode und ihre Entwickler möglich.

Bewahren Sie die Anleitung mit den Blättern auf. Sie benötigen genügend lesbare Blätter, die Archivparameter, Implementierungen der aufgeführten Algorithmen und bei verschlüsselten Archiven das Passwort.

**Archivformat v1 und Offline-Anleitung zur Wiederherstellung** · [PDF/A-2b](docs/recovery/PaperBak-v1.de.pdf) · [Markdown](FORMAT.de.md) · [Wiederherstellungstests · EN](RECOVERY-EXPERIMENTS.md)

## Modus auswählen

| | Kompakt (Standard) | Einfach |
|---|---|---|
| Am besten für | Bilder, Dokumente und andere kleine binäre Dateien | Kurze Notizen oder Daten, die Sie möglicherweise von Hand übertragen müssen |
| CLI-Modus | `protected` | `simple` |
| Verdichtung | zstd | Keine |
| Verschlüsselung | Standardmäßig On, optional | Jeder, der ein Blatt hat, kann den Namen und die Daten lesen. |
| Standardkapazität pro Datenblatt | 117,298 Bytes komprimierter Archivdaten | 2,016 Originaldateibytes |
| Wiederherstellung | PaperBak rekonstruiert und überprüft die gesamte Datei | PaperBak oder manuelle Transkription mit den gedruckten Anweisungen |

<a id="how-many-recovery-sheets-do-i-need"></a>

## Wie viele Reserveblätter brauche ich?

**Fügen Sie für jedes Blatt, das verloren gehen darf, ein Reserveblatt hinzu.** Mit 10 Datenblättern und 2 Wiederherstellungsblättern kann PaperBak die Datei von **beliebigen 10 der 12 Blätter** wiederherstellen. Sie können zwei Datenblätter, eines jeder Art oder beide Reserveblätter verlieren. Nach Verlust von drei Blättern reichen die übrigen neun nicht mehr aus.

Jedes Recovery Sheet kombiniert Informationen aus allen Datenblättern. In beiden Compact und Simple, **Fehlerkorrektur** repariert beschädigte Zellen innerhalb eines Blattes. Ist ein Blatt nach der Korrektur noch unlesbar, zählt es als fehlend. **Reserveblätter** lassen PaperBak fehlende Daten aus den einzelnen, lesbaren Blättern rekonstruieren, die noch übrig sind. Das zweimalige Scannen des gleichen Blattes zählt immer noch als ein Blatt.

Wenn Ihre Datei 10 Datenblätter aufnimmt, fügt jedes Wiederherstellungsblatt 10 % zum Druckauftrag hinzu.

| Blätter, die Sie verlieren können | Wiederfindungsblätter zum Hinzufügen | Blätter gesamt | Extrapapier |
|---|---:|---:|---:|
| Keine | 0 | 10 | 0% |
| Jeder 1 | 1 | 11 | 10% |
| Jeder 2 | 2 | 12 | 20% |
| Jeder 3 | 3 | 13 | 30% |
| Jeder 5 | 5 | 15 | 50% |

**Auto** fügt bei einem Datenblatt kein Reserveblatt hinzu, bei mehreren genau eines. Es verwendet eine feste Anzahl unabhängig von der Archivgröße. Wählen Sie für das Beispiel 10 + 2 manuell **2** aus oder übergeben Sie `--parity-pages 2` auf der Befehlszeile. Das Archiv muss innerhalb von 255 Blättern passen, einschließlich Wiederherstellungsblättern.

<a id="install-on-macos"></a>

## Installieren Sie auf macOS

Der DMG ist nur für Apple Silicon Macs. Gehen Sie in Terminal zu dem Ordner, der beide Downloads enthält, und überprüfen Sie das Disk-Image.

```sh
shasum -a 256 -c PaperBak-0.1.3-macOS-arm64.dmg.sha256
```

1. Wenn die Überprüfung `OK` meldet, öffnen Sie die `.dmg`-Datei.
2. Ziehen Sie **PaperBak.app** in **Anträge**.
3. Drücken Sie das Disk-Image aus und starten Sie **PaperBak** aus Anwendungen.

Die Version 0.1.3 ist lokal signiert und wurde nicht von Apple beglaubigt. Wenn macOS den Entwickler nicht verifizieren kann und Sie der Quelle vertrauen, gehen Sie nach dem ersten Startversuch zu **Systemeinstellungen → Datenschutz & Sicherheit** und wählen Sie **Wie auch immer geöffnet** für PaperBak aus. Siehe [Anleitung von Apple](https://support.apple.com/en-us/102445).

### Erstellen Sie die macOS App aus der Quelle

Erstellen Sie die App aus der Quelle auf macOS 13 oder höher. Sie benötigen Apple' s Command Line Tools und eine aktuelle stabile [Rust Toolchain](https://www.rust-lang.org/tools/install) mit Cargo. Wenn die Apple-Tools fehlen, führen Sie `xcode-select --install` aus und beenden Sie zuerst das Installationsprogramm.

```sh
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-macos.sh
open dist/PaperBak.app
```

Das Skript baut und signiert lokal `dist/PaperBak.app`. Sie können es in Anwendungen ziehen. Der erste Build kann Abhängigkeiten herunterladen. Kodierung und Wiederherstellung arbeiten offline. Wählen Sie die Schnittstellensprache unter **Hilfe** in der Seitenleiste. Die App erinnert sich an Ihre Wahl.

<a id="install-on-ubuntu"></a>

## Installieren Sie auf Ubuntu

Führen Sie `dpkg --print-architecture` aus und passen Sie das Ergebnis (`amd64` oder `arm64`) mit dem [Downloadtabelle](#download) ab. Für eine weitere Ubuntu-Auslösung [Bauen Sie das Paket lokal](#build-the-ubuntu-package).

Öffnen Sie ein Terminal im Ordner, das die Dateien `.deb` und `.sha256` enthält. Diese Befehle überprüfen die Prüfsumme und installieren und starten PaperBak nur, wenn sie übereinstimmt.

```sh
pkg="paperbak_0.1.3_$(dpkg --print-architecture).deb"
sha256sum -c "$pkg.sha256" && sudo apt install "./$pkg" && paperbak-gui
```

Das Paket enthält die GUI, CLI, Poppler PDF Helfer und v1 Formatreferenz. Sie können auch **PaperBak** aus dem Anwendungsmenü starten. Der Terminalbefehl `paperbak` führt den CLI aus. Sowohl X11 als auch Wayland verwenden das Desktop-Dateiauswahlportal. Verwenden Sie auf native Wayland **Datei wählen** oder **PDF oder Scans hinzufügen**. Drag and Drop ist unter X11 und macOS verfügbar. Die Spracheinstellung lebt in `$XDG_CONFIG_HOME/paperbak/language` und ist standardmäßig `~/.config/paperbak/language`. Verwenden Sie **Ctrl+V**, um ein Passwort einzufügen. Die Offline-Formatreferenz ist in `/usr/share/doc/paperbak/`.

<a id="build-the-ubuntu-package"></a>

### Bauen Sie das Ubuntu-Paket

Installieren Sie einen Stromstabilen [Rust Toolchain](https://www.rust-lang.org/tools/install) mit Cargo. Führen Sie auf Ubuntu Desktop Folgendes in einem Terminal aus. Bauen Sie als Ihren normalen Benutzer auf.

```sh
sudo apt update
sudo apt install git build-essential pkg-config python3 libpoppler-glib-dev libwayland-dev libxkbcommon-dev
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-ubuntu.sh
sudo apt install "./dist/paperbak_0.1.3_$(dpkg --print-architecture).deb"
```

Für die Entwicklungsanwendung `cargo run --locked --release -p paperbak-gui`. Der GUI benötigt einen funktionierenden OpenGL/ EGL-Treiber und ein XDG-Desktop-Portal mit einem Dateiwähler-Backend. Speicher für den Desktop, PDF-Rendering und Scans zusätzlich zu der Standardzuweisung 1 GiB Argon2id für verschlüsselte Archive zulassen. Das Paket installiert seinen Helfer unter `/usr/lib/paperbak/`. Behalten Sie es mit dem GUI für PDF Import und Vorschau. Archive verwenden das gleiche v1-Format auf beiden Plattformen.

<a id="try-it-without-a-printer"></a>

## Probieren Sie es ohne Drucker

Das Repository umfasst ein unverschlüsseltes [Dreiblatt-Demo](demo/parity-test.pdf) mit [julia.png](demo/julia.png). Zwei Blätter enthalten Daten und die dritte bietet Wiederherstellung.

1. Öffnen Sie **Wiederherstellen**, klicken Sie auf **PDF oder Scans hinzufügen** und wählen Sie `demo/parity-test.pdf` aus. Jede PDF-Seite erscheint als separate Zeile.
2. Entfernen Sie die Zeile für **Seite 2** mit **×**. Es verbleibt das Datenblatt 1 und das Wiederherstellungsblatt 3. Der PDF auf der Festplatte bleibt intakt.
3. Überprüfen Sie, ob die App **julia.png** identifiziert und eine Größe von **111,175 Bytes** meldet. Wählen Sie **Mit Original vergleichen…** und wählen Sie `demo/julia.png` aus, um jedes Byte zu überprüfen, ohne eine Kopie zu speichern.
4. Um das Ergebnis beizubehalten, wählen Sie **In Ordner wiederherstellen…** und wählen Sie einen leeren Ordner aus.

Sie können auch die [Einblatt-Archiv](demo/paperbak-test.pdf) oder die [Simple Textbeispiel](demo/simple.pdf) ausprobieren. Direct PDF Recovery testet das Archiv. Um Ihren Drucker und Scanner zu überprüfen, wiederholen Sie den Test mit physischen Blättern.

<a id="make-and-test-a-paper-backup"></a>

## Erstellen und Testen eines Papier-Backups

1. **Datei wählen.** Klicken Sie in **Speichern** auf **Datei wählen**. Für einen ersten Test verwenden Sie `demo/julia.png`. Die App zeigt die Kapazität pro Blatt, die Anzahl der Daten und Wiederherstellungsblätter sowie die Gesamtsumme vor dem Export an. Für mehrere Dateien bündeln Sie sie zuerst in einem Archiv.
2. **Einstellungen wählen.** Beginnen Sie mit Compact, 5 Punkten und mittlerer Korrektur. Mit dem Beispielbild nimmt dies ein Blatt. Bei 6 Punkten werden zwei Datenblätter plus ein automatisches Wiederherstellungsblatt benötigt. Größere Zellen sind leichter zu scannen, halten aber weniger Bytes.
3. **PDF vorbereiten.** Klicken Sie auf **PDF vorbereiten**, notieren und bestätigen Sie die Passphrase, überprüfen Sie die Seiten und klicken Sie dann auf **PDF speichern…**. Speichern Sie die Passphrase getrennt von den Blättern. **Eine verlorene Passphrase lässt sich nicht wiederherstellen.**
4. **Drucken und scannen.** einseitig auf A4 im Maßstab 100 % und 600 dpi drucken. Deaktivieren Sie Fit-to-Page, Tinteneinsparung und Bildverbesserung. Scannen Sie jede ganze Seite, einschließlich aller vier Eckmarken, in 8-Bit-Graustufen bei 600 oder 1200 dpi. Sparen Sie einen PNG oder TIFF pro Blatt. Deaktivieren Sie automatisches Zuschneiden und Korrekturen.
5. **Papierkopie prüfen.** Fügen Sie in **Wiederherstellen** nur die Scans für diesen Test in beliebiger Reihenfolge hinzu. Geben Sie für ein verschlüsseltes Archiv die Passphrase ein und klicken Sie auf **Entsperren / Öffnen**. Überprüfen Sie den Dateinamen und die Originalgröße und verwenden Sie dann **Mit Original vergleichen…**. Ein erfolgreicher Vergleich bestätigt, dass die Scans die ursprünglichen Bytes wiedergeben.

Für eine spätere Wiederherstellung kann die Desktop-App Scans und PDF Seiten aus demselben Archiv kombinieren. Es zählt doppelte Blätter einmal. Ein PaperBak PDF kann bis zu 255 Seiten enthalten und bis zu 128 MiB sein. Die App unterstützt PaperBak ' s eigene Verschlüsselung, kann aber keine PDF öffnen, die mit einem separaten Dokumentpasswort gesperrt ist. Wählen Sie **Abbrechen** während des Imports, um nach der aktuellen Aufgabe zu stoppen. Bereits geprüfte Blätter bleiben verfügbar.

### Sicherheitsmaßnahmen bei der Wiederherstellung

- Die desktop-app hält dekodierte seitenblöcke im speicher. Das Speichern einer verifizierten Datei verwendet die gleichen Bytes, die Sie in der Vorschau angezeigt haben. Um einen Scan zu ersetzen, fügen Sie seinen Pfad erneut hinzu. Headerless-Seiten werden vor der Wiederverwendung mit ihrem ursprünglich ausgerichteten Bild verglichen.
- Passwortfelder verwerfen Rückgängigmachung und Redo-Historie. Die App löscht Passwortdialoge und entsperrt verschlüsselte Ergebnisse nach fünf Minuten Inaktivität. Leaving Restore löscht auch das freigeschaltete Ergebnis. Halten Sie Ihre Passphrase separat.
- Die automatische Dekompression stoppt bei 128 MiB. Um mit einem größeren Archiv fortzufahren, klicken Sie auf **Entsperren / Öffnen**. Die volle Leistungsgrenze ist 1 GiB. Überprüfen Sie die Argon2-Speicheranforderung, bevor Sie ein verschlüsseltes Archiv öffnen.
- Importierte PDFs werden durch einen separaten lokalen Prozess mit einem 120-Sekunden- CPU-Budget pro Dokument, einem 20-Sekunden-Socket-Inaktivitäts-Timeout und einem 1 GiB Speicherlimit (Resident Memory Watchdog auf macOS, Adressraumlimit auf Linux) gerendert. Dies begrenzt Ausfälle, bietet aber keine OS Sandbox. Halten Sie Ihre OS und PDF Bibliotheken auf dem neuesten Stand. Eine erfolgreiche Byte-Prüfung stellt nicht fest, wer ein Archiv erstellt hat.
- Auf macOS und Ubuntu sind neue Ausgabedateien nur für den Eigentümer (0600) und neu erstellte Ausgabeverzeichnisse sind privat (0700). Bestehende Verzeichnisse behalten ihre Berechtigungen. Ausgabedateien werden erst nach erfolgreichem Schreiben und Synchronisieren veröffentlicht, ohne vorhandene Dateien zu ersetzen.
- Die app fordert einen neuen namen auf, wenn ein gespeicherter name ausgeblendet oder mehrdeutig ist. Der CLI akzeptiert einen einzigen sichtbaren Dateinamen, beispielsweise `./target/release/paperbak decode scans/p1.png scans/p3.png -o restored/copy --name recovered.png`. Dateiinhalte und Archivformat bleiben unverändert.

### Kapazität und Grenzen

Die Kapazität von Compact hängt von der Zellengröße und der Höhe der Fehlerkorrektur ab. Jeder nachfolgende Wert ist die Anzahl der Nutzdatenbytes auf einem A4 Datenblatt bei 600 dpi.

| Zellgröße | Niedrig | Mittel | Hoch |
|---|---:|---:|---:|
| 4 Punkte | 196,458 | 183,306 | 157,002 |
| 5 Punkte | 125,714 | **117,298** | 100,466 |
| 6 Punkte | 87,235 | 81,395 | 69,715 |

Die App verwendet Dezimal KB (1,000 Bytes). Compact zählt die komprimierte Datei und Metadaten sowie ein 16-Byte-Authentifizierungs-Tag, wenn verschlüsselt. Bereits komprimierte Dateien können leicht wachsen. Die Eingabegrenze ist 1 GiB, aber das bearbeitete Archiv muss noch innerhalb von 255 Blättern einschließlich Wiederherstellungsblättern passen. Die Verschlüsselung verwendet XChaCha20-Poly1305 mit Argon2id, die standardmäßig 1 GiB Speicher verwendet.

Simple verwendet Medium-Korrektur und speichert Bytes in ihrer ursprünglichen Reihenfolge. Dateinamen, die länger als 64 UTF-8 Bytes sind, werden gekürzt. Die App zeigt den Namen an, der auf dem Papier erscheinen wird.

| Zellgröße | Datenbytes pro Zeile | Byte pro Blatt |
|---|---:|---:|
| 1.0 mm (Standard) | 16 | 2,016 |
| 0.7 mm | 24 | 4,368 |
| 0.5 mm | 32 | 8,192 |

<a id="command-line"></a>

## Befehlszeile

Das Ubuntu-Paket umfasst `paperbak`. Wenn Sie es installiert haben, überspringen Sie den Befehl Cargo und ersetzen Sie `./target/release/paperbak` durch `paperbak` in allen Beispielen. Führen Sie diese Befehle für einen Source Build aus der Repository-Root aus.

```sh
cargo build --locked --release -p paperbak
./target/release/paperbak --help
./target/release/paperbak encode demo/julia.png -o sample.pdf
```

Der Standardbefehl zeigt fünf zufällige Wörter aus dem gebündelten [EFF Wortliste](https://www.eff.org/files/2016/07/18/eff_large_wordlist.txt) an und fordert Sie auf, sie zu wiederholen. Bei kompatiblen Terminals verwendet der CLI den alternativen Bildschirm. Terminal-protokollierung und bildschirmerfassung können den satz immer noch aufzeichnen. Passwortaufforderungen erfordern ein interaktives Terminal.

| Option | Wirkung |
|---|---|
| `--words 7` | Generieren Sie eine Sieben-Wort-Passphrase. Der zulässige Bereich ist 5 – 32. |
| `--own-password` | Prompt für Ihr eigenes Passwort zweimal. |
| `--no-encrypt` | Halten Sie die Kompression aufrecht, aber lassen Sie es von jedem mit dem Archiv lesen. |
| `--module 5 --ecc medium` | Verwenden Sie den Default Compact Einstellungen. Andere Größen sind 4 und 6 Andere Korrekturwerte sind `low` und `high`, |
| `--parity-pages 2` | Fügen Sie zwei Wiederherstellungsblätter hinzu, verwenden Sie 0, um Wiederherstellungsblätter zu deaktivieren. |

Der CLI liest **PNG oder TIFF Scans**. Verwenden Sie die Desktop-App für den direkten Import von PDF. Um die fehlende Seitendemo auf Papier wiederzugeben, drucken Sie die Seiten 1 und 3 von [parity-test.pdf](demo/parity-test.pdf) und speichern Sie die Scans als `scans/p1.png` und `scans/p3.png`.

```sh
./target/release/paperbak info scans/p1.png
./target/release/paperbak verify scans/p3.png scans/p1.png --original demo/julia.png
./target/release/paperbak decode scans/p3.png scans/p1.png -o restored/parity
```

`info` liest ein Blatt' s Header. `verify` vergleicht die decodierten Bytes, ohne eine Datei zu schreiben. `decode` schreibt in ein Verzeichnis. Der Export und die Wiederherstellung von Archiven weigern sich, bestehende Dateien zu überschreiben. Behandeln Sie Dateien, die aus unbekannten Quellen wiederhergestellt wurden, mit Sorgfalt.

<a id="recover-with-python"></a>

## Wiederherstellung mit Python

Laden Sie [paperbak_restore.py](recovery/paperbak_restore.py) herunter, um v1 Compact - und Simple-Archive aus PNG, TIFF oder PDF ohne App oder Rust wiederherzustellen. Das Skript ist separat im Repository verfügbar. Die 0.1.3 Installateure enthalten es nicht.

Um es ohne Drucker zu versuchen, führen Sie diese Befehle aus dem Repository-Root auf macOS oder Ubuntu mit Python 3.10 oder höher und `venv` aus.

In diesem Beispiel wird Python 3.12 verwendet. Ersetzen Sie bei einer anderen unterstützten Version `python3.12` durch den entsprechenden Interpreterbefehl. Erschaffe die Umwelt einmal. Führen Sie in jedem neuen Terminal `source .venv/bin/activate` von der Projektwurzel aus aus.

```sh
python3.12 -m venv .venv
source .venv/bin/activate
python -m pip install numpy 'Pillow>=9.1' pypdfium2 zstandard 'cryptography>=44'
python recovery/paperbak_restore.py -o restored/demo demo/parity-test.pdf
cmp demo/julia.png restored/demo/julia.png
```

Wenn `cmp` ohne Ausgabe mit Status 0 endet, stimmen alle 111,175 Bytes überein. Für Scans benötigen Sie NumPy und Pillow, für PDF-Dateien pypdfium2, für komprimierte Archive zstandard und für verschlüsselte Archive cryptography mit Argon2id-Unterstützung. Das Skript enthält eine BLAKE3-Implementierung. Das Paket `blake3` ist optional.

Wenn Sie nur Blätter 1 und 3 aus diesem Beispiel haben, ersetzen Sie Ihre eigenen Scan-Pfade unten. Blatt 3 liefert die Rückgewinnungsdaten für Blatt 2.

```sh
python recovery/paperbak_restore.py -o restored/scans scans/p1.png scans/p3.png
```

Wenn Sie nur das Skript heruntergeladen haben, ersetzen Sie `recovery/paperbak_restore.py` durch seinen Speicherort. Sie können einen Ordner anstelle von einzelnen Dateien übergeben. Input und Output standardmäßig im aktuellen Verzeichnis. Verwenden Sie einen separaten leeren Ordner mit `-o` und vertrauenswürdigen Eingaben. PDF-Rendering läuft in einem separaten Prozess ohne eine vollständige OS-Sandbox.

Jedes Archiv benötigt mindestens einen lesbaren Header. Wenn die Nummer eines Headerless Simple Blattes mehrdeutig ist, verwenden Sie `--page 2=unknown.png`. Blattnummern beginnen bei 1. Verschlüsselte Archive fordern die Passphrase auf. Unzureichende Simple Blätter können [Teilwiedereinziehungen](#incomplete-simple-archives) und den Austrittsstatus 1 erzeugen.

## Lesen Sie ein Simple Blatt von Hand

Der [Simple Demo](demo/simple.pdf) kodiert einen [64-byte UTF-8 Textdatei](demo/пример.txt). Jedes Blatt enthält Anweisungen in Englisch und Russisch. Sie können eine neue Kopie mit dem folgenden Befehl generieren.

```sh
./target/release/paperbak encode --mode simple --module 1.0mm demo/пример.txt -o manual.pdf
```

1. Beginnen Sie in Zeile 001 des Blocks DATA. Jede Gruppe von acht Zellen stellt ein Byte dar. Von links nach rechts sind die Gewichte 128, 64, 32, 16, 8, 4, 2 und 1. Fügen Sie die Gewichte der schwarzen Zellen hinzu.
2. In der ersten Gruppe sind die Zellen zwei und vier schwarz. Das Ergebnis ist `01010000` oder 64 + 16 = 80, hexadezimal `50`, der Buchstabe **P**. Die nächste Gruppe gibt `41`, den Buchstaben **A**.
3. Schreiben Sie jedes Byte als zwei Hex-Ziffern, einschließlich `00` für eine leere Gruppe. Lesen Sie von links nach rechts, dann von oben nach unten. Die rechte XOR-Gruppe überprüft die Zeile. XOR aller Gruppen, einschließlich dieses Prüfbytes, sollten Null ergeben. Lassen Sie das Check-Byte aus der Datei.
4. Die erste Zeile sollte `50 41 50 45 52 42 41 4B 20 53 49 4D 50 4C 45 0A` lauten. Vier Zeilen von 16 Bytes vervollständigen dieses Beispiel. Behalten Sie die ursprünglichen UTF-8 Bytes.
5. Für größere Dateien, lesen Sie DATA Blätter in der Reihenfolge. Überspringen Sie die Reed–Solomon Blöcke und PARITY Blätter. Stoppen Sie bei der gedruckten Dateilänge. Um Ihre Hex-Paare in eine Datei zu verwandeln, führen Sie `xxd -r -p bytes.hex > manual-copy.txt` aus. Vergleichen Sie seinen BLAKE3 Hash mit dem gedruckten Wert.

<a id="incomplete-simple-archives"></a>

### Unvollständige Simple Archive

Wenn beide Header-Kopien auf einem Blatt unlesbar sind, benötigt PaperBak mindestens einen gültigen Header an anderer Stelle im Archiv. Es kann auf eine einzelne fehlende Position schließen. Für mehrdeutige Fälle geben Sie die gedruckte Seitennummer in die App ein oder verwenden Sie `--page` mit `decode`.

```sh
./target/release/paperbak decode p1.png p3.png --page 2=p2.png -o restored/set
```

Wenn Wiederherstellungsblätter die fehlenden Daten nicht abdecken können, kann Simple eine Datei mit einer Endung von `.partial` und eine übereinstimmende `.partial.json`-Karte speichern, während ein Fehler gemeldet wird. Fehlende Bereiche enthalten Nullen und unsichere Bereiche enthalten nicht verifizierte Bytes. Behalten Sie die Karte immer mit der Datei. Die Karte wird zuerst geschrieben. Wenn nur eine Karte nach einer Unterbrechung verbleibt, versuchen Sie es erneut in einem neuen Verzeichnis. Die angezeigte Größe ist die volle Originallänge. Compact gibt nur eine vollständige, verifizierte Datei zurück.

## Kalibrieren Sie Ihren Drucker und Scanner

Die Kalibrierscans `scans/calibration-4dots.png`, `scans/calibration-5dots.png` und `scans/calibration-6dots.png` enthalten Testmuster. Verwenden Sie `analyze` für diese Blätter. Für Single-Sheet-Wiederherstellung verwenden Sie `scans/julia-5dots.png`. Diese Epson-Scans sind lokale Dateien, die aus dem Repository ausgeschlossen sind.

Öffnen Sie **Kalibrierung** in der App oder führen Sie die folgenden Befehle aus. Der zweite Befehl überprüft den Analysator mit einem Referenzbild, ohne etwas zu drucken.

```sh
./target/release/paperbak generate -o calibration
./target/release/paperbak analyze calibration/quick.png -o report/reference
```

Öffnen Sie den generierten `calibration/calibration.pdf`. Seite 1 vergleicht drei Zellgrößen. Seiten 2 – 4 testen 4, 5 und 6 Punkte auf einer ganzen Seite. Beginnen Sie mit den Seiten 1 und 3. Scannen Sie jeden einzeln und verwenden Sie für jeden Durchlauf ein neues Berichtsverzeichnis. Beide Kalibrierbefehle weigern sich, bestehende Ausgänge zu überschreiben.

```sh
./target/release/paperbak analyze scans/calibration-5dots.png -o report/scan-01
```

- `report.json` zeichnet Fehlerraten, erkannte Marker und Fehlerzahlen pro 255-Byte-Codewort auf. `max_errors` ist die schlechteste Zählung. `margin` ist 16 minus der Zählung `over_limit` und `over_limit_high` zählen Wörter, die größer sind als 16 bzw. 32 Fehler.
- `markers.png` zeigt detektierte und fehlende Synchronisationsmarken. `aligned.png` zeigt den ausgerichteten Grauwertscan. `errors.png` markiert falsche Bits in Schwarz.

Wenn der Rand nahe Null ist, versuchen Sie größere Zellen oder stärkere Korrektur. Wiederholen Sie den ganzseitigen Test. Auf dem Projekt s Epson L3210 funktionierten 5 Punkte mit Medium-Korrektur gut bei 600 dpi. Überprüfen Sie Ihre eigene Hardware, bevor Sie eine dichtere Einstellung auswählen.

## Entwicklung und Referenzen

```sh
cargo test --locked --release --workspace
cargo clippy --locked --release --workspace --all-targets -- -D warnings
```

Die [Sicherheits-Workflow](.github/workflows/security.yml) prüft macOS und Ubuntu Builds und RustSec-Beratungen auf Pushes, Pull-Anfragen und einen wöchentlichen Zeitplan. Führen Sie `cargo audit --deny warnings` lokal mit installiertem Cargo-Audit aus.

Das macOS Build-Skript ist standardmäßig auf lokale Ad-hoc-Signatur. Setzen Sie `PAPERBAK_SIGN_IDENTITY` für die Verteilung auf eine Entwickler- ID-Anwendungsidentität. Das Skript signiert den Helfer und die App. Der Vertrieb außerhalb des Mac App Store erfordert vor der Veröffentlichung ebenfalls einen separaten Beurkundungsschritt.

Ubuntu CI erstellt native Debian-Pakete, installiert sie und startet die GUI unter Xvfb und Headless Weston. Nachdem Sie das Paket installiert haben, reproduzieren Sie dies mit `sudo apt install xvfb xauth xdotool weston desktop-file-utils dbus-x11 libgl1-mesa-dri` und `dbus-run-session -- ./scripts/test-ubuntu.sh`.

Tests, die lokale Epson-Scans erfordern, werden standardmäßig übersprungen. Führen Sie `cargo test --locked --release --workspace -- --include-ignored` aus, um sie einzuschließen, wenn die Scans verfügbar sind. Die Projektspezifikation ([English](paperbak-spec.en.md) · [Русский](paperbak-spec.md)) listet die erforderlichen Dateien auf. Die Referenz im Format v1 ([English](FORMAT.en.md) · [Русский](FORMAT.md)) enthält das Layout und die Testvektoren. Simple Blätter verwenden [Liberation Mono](crates/core/fonts/LICENSE_LIBERATION) für kyrillischen Text.

### Übersetzen der Schnittstelle

Ein Quell-Build verwendet Ihre Systemsprachenpräferenzen, bis Sie eine Sprache manuell auswählen. Englisch ist der Fallback. Die App bettet Übersetzungen zur Build-Zeit ein. Das Ändern der Schnittstellensprache lässt gedruckte Blätter und das v1-Format unverändert.

Um eine Sprache hinzuzufügen, kopieren Sie [en.json](locales/en.json) bis `locales/<code>.json` (z. B. `nl.json`). Tragen Sie unter `locale.name` den Eigennamen der Sprache ein. Übersetzen Sie die Werte und halten Sie Schlüssel und Platzhalter wie `{0}` und `{0:.2}` intakt. Sie können Platzhalter neu bestellen. Siehe [ru.json](locales/ru.json) für ein Beispiel und Lauf `cargo test --locked --release -p paperbak-gui`. Rebuilding fügt die Sprache automatisch zum Selektor hinzu.

## Lizenzierung

PaperBak ist kostenlos und Open Source. Der Quellcode ist unter dem [MIT License](LICENSE) verfügbar.

Der [Spezifikation des Archivformats](FORMAT.de.md), einschließlich seiner Testvektoren, ist der Public Domain unter [CC0 1.0 Universal](LICENSE-CC0) gewidmet. Sie können es verwenden, um einen unabhängigen Decoder zu erstellen und zu testen, ohne sich auf die PaperBak App zu verlassen.

Komponenten von Drittanbietern behalten ihre eigenen Lizenzen. Die gebündelte Schriftart Liberation Mono wird unter der [SIL Open Font License 1.1](crates/core/fonts/LICENSE_LIBERATION) verteilt.

[Noto Sans SC](crates/gui/fonts/OFL.txt) · SIL Open Font License 1.1

## Unterstützung

PaperBak ist kostenlos zu verwenden. Freiwillige Spenden sind willkommen.

| Kryptowährung | Netzwerk | Wallet-Adresse |
|---|---|---|
| Bitcoin (BTC) | Bitcoin | `bc1qylpg50j5aqmuw3vjst499ca6lar8kpgthae0dk` |
| Ether (ETH) | Ethereum | `0xa8900c012c3CB51b71C1A135a77d5A8e15999e6C` |
| Solana (SOL) | Solana | `6RCHo3tqCpa8aacL9ZRPC6JPxfSRPB13uDCdPknox2c1` |
| Toncoin (TON) | TON | `UQA5MRLYZUrgEo8Guc9hBZdLyaAqgE5bl4rMpXsiVEIxYAhj` |
