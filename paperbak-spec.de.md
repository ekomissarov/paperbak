# PaperBak — Projektspezifikation v0.7

[English](paperbak-spec.en.md) · [Русский](paperbak-spec.md) · Deutsch · [Français](paperbak-spec.fr.md) · [Español](paperbak-spec.es.md) · [Português (Brasil)](paperbak-spec.pt-BR.md) · [Italiano](paperbak-spec.it.md) · [Polski](paperbak-spec.pl.md) · [Українська](paperbak-spec.uk.md) · [简体中文](paperbak-spec.zh-CN.md)

> Maschinelle Übersetzung. Im Zweifel gilt die englische Fassung. [English](paperbak-spec.en.md)

PaperBak speichert eine Datei in einem PDF von A4 Blättern. Es kann die Datei von Scans von gedruckten Blättern wiederherstellen. Die Desktop-App für macOS und Ubuntu akzeptiert auch das Original PaperBak PDF.

Dieses Dokument beschreibt die 0.1.2-App und CLI sowie den eigenständigen Python-Decoder. Das Archivformat bleibt **v1**. Siehe die [Formatspezifikation](FORMAT.de.md) für genaue Kodierungsregeln, Koordinaten und Testvektoren und die [README](README.de.md) für Build-Anweisungen und Beispiele. Die Abschnitte 13 – 14 behandeln ausstehende Prüfungen und zukünftige Entscheidungen.

## 1. Ziele und Anwendungsbereich

- Die Befehlszeile und die grafischen Schnittstellen teilen sich eine Kernbibliothek.
- Die beiden Modi sind `protected` (Standard) und `simple`.
- Zielausrüstung ist ein gewöhnlicher Monochromdrucker und ein Verbraucher-Flachbettscanner.
- Die erste Version schließt Farbcodes, Telefonkameraaufnahme und mehrere Eingabedateien pro Auftrag aus. Bündeln Sie zuerst mehrere Dateien in einem Tar-Archiv.

## 2. Modi

| | protected | simple |
|---|---|---|
| Verdichtung | zstd | Keine |
| Verschlüsselung | Aktiviert, wenn nicht deaktiviert mit `--no-encrypt` | Keine |
| Modulgröße | 4, 5 oder 6 Punkte bei 600 dpi | 0.5 / 0.7 / 1.0 mm |
| Ausfall | 5 Punkte (0.21 mm) | 1.0 mm |
| Byte Layout | Interleaved | Sequenzielle Daten |
| Manuelle Rückforderung | Nein | Ja |

## 3. Gemeinsames Blattschema

Die bedruckbare Fläche ist 190 × 277 mm mit 10 mm Rändern. Ein schwarzes Modul repräsentiert 1 und ein weißes Modul repräsentiert 0.

```text
[■]───── header (copy 1) ─────[□]   10 mm
│                               │
│           data area           │  257 mm
│                               │
[□]───── header (copy 2) ─────[□]   10 mm
```

- **Eckmarkierungen** Maßnahme 7 × 7 mm. Oben links ist ein solides Schwarz. Die anderen folgen der Synchronisationsmarkerregel in Abschnitt 15 mit 1 mm Zellen. Dadurch kann der Decoder die Orientierung bestimmen.
- **Maschinenlesbare Header** verwenden immer 0.5 mm Module, so dass der Decoder sie lesen kann, bevor er die Blattparameter kennt. Eine Spalte stellt ein Byte mit dem höchstwertigen Bit oben dar. Jede der beiden Kopien misst 117 × 4 mm.
  - Eine Kopie ist gültig, wenn ihre CRC nach Reed–Solomon (RS) Korrektur übereinstimmt. Lehnen Sie den Scan ab, wenn beide Kopien gültig sind, sich aber unterscheiden.
  - Wenn keine der beiden Kopien lesbar ist, erhalten Sie gemeinsame Felder aus anderen Blättern im Archiv. Dies erfordert ein Multi-Sheet-Archiv. Versuchen Sie in `protected` Kandidaten- `page_index`-Werte, bis RS erfolgreich ist, da die Maske vom Index abhängt. In `simple` gibt es keine Maske. Schließen Sie die Zahl nur, wenn ein Headerless-Blatt verbleibt und genau eine Zahl unter allen D + R-Blatten fehlt. Andernfalls geben Sie die Drucknummer mit `--page` oder das Blattnummernfeld im GUI ein. Erst der letzte `payload_hash`-Check bestätigt ein solches Blatt.
- **Text unter jedem Header** gibt Programmname, Formatversion, Datei ID, Blattnummer und Gesamtblattzahl an. Gedruckte Nummern beginnen bei 1 und das Kopffeld `page_index` beginnt bei 0. In `protected` wird der Dateiname aus dem Ausdruck weggelassen.

## 4. Blattkopf

Alle Multi-Byte-Integer verwenden Big-Endian-Byte-Order.

| Feld | Bytes | Beschreibung |
|---|---|---|
| magic | 4 | `PBAK` |
| version | 1 | 1 |
| mode | 1 | 0 = simple, 1 = protected |
| flags | 1 | simple → 0 · protected → 0 (legacy), 1 (zstd), 3 (zstd + Verschlüsselung) |
| module_id | 1 | 1 (reserviert) · 2–4 → 4 / 5 / 6 Druckpunkte · 5–7 → 0.5 / 0.7 / 1.0 mm |
| ecc_parity | 1 | Paritätsbytes pro Codewort |
| file_id | 16 | Zufällige Kennung |
| page_index | 2 | Index auf Nullbasis, mit Paritätsblättern nach Datenblättern |
| data_pages | 2 | D |
| parity_pages | 2 | R |
| payload_len | 8 | Nutzlastlänge |
| payload_hash | 32 | BLAKE3 der Nutzlast, einschließlich des Tags für verschlüsselten Geheimtext |
| page_hash | 16 | Erste 16 Bytes des BLAKE3 Digest des Blattblocks (Abschnitt 5.2) |
| name_len | 1 | Nur in simple, zero in protected verwendet |
| name | 64 | Nullpolster UTF-8 In einfacher Weise, abgeschnitten an einer Zeichengrenze zu höchstens 64 Bytes: Verlängerungen kürzer als 60 Bytes einschließlich des Punktes |
| salt | 16 | Argon2id |
| nonce | 24 | XChaCha20-Poly1305 |
| argon_m_kib | 4 | Speicher |
| argon_t | 1 | Pässe |
| argon_p | 1 | Parallelität |
| crc32 | 4 | Umfasst alle vorhergehenden Felder |

Der Header enthält 202 Bytes plus 32 Bytes von Reed–Solomon Parität, insgesamt 234 Bytes. Ohne Verschlüsselung sind die Felder Salt, Nonce und Argon2 Null.

## 5. Fehlerkorrektur

### 5.1. Innerhalb eines Bogens

Reed–Solomon Codierung über GF(2^8) verwendet Codewörter von maximal 255 Bytes. Die Option `--ecc` wählt die Korrekturstufe aus.

| Ebene | Paritätsbytes | Korrigierbare Bytefehler pro Codewort |
|---|---|---|
| Niedrig | 16 | 8 |
| Medium (Standard) | 32 | 16 (rund 6 %) |
| Hoch | 64 | 32 (rund 12 %) |

### 5.2. Blattübergreifende Korrektur

Reed–Solomon Löschcodierung verwendet D Datenblätter und R Paritätsblätter, mit D + R ≤ 255. Alle R Blätter können verloren gehen. Set R mit `--parity-pages R`. Standardmäßig R = 1, wenn D ≥ 2 und 0 ansonsten. Pad das endgültige Datenblatt mit Nullen. Für Bogenkapazität `C`, `D = max(1, ceil(payload_len / C))`. Sogar eine leere Datei in `simple` hat ein Datenblatt.

Berechnen Sie `page_hash` über den `C`-Byte-Block nach Cross-Sheet-Codierung, einschließlich Null-Pading auf Datenblättern, bevor Sie In-Sheet-Parität, Interleaving oder Maskierung hinzufügen. Wenden Sie die gleiche Regel auf Paritätsblätter an. Berechnen Sie `payload_hash` ohne Padding.

Behandeln Sie ein Blatt, dessen `page_hash` als Löschung versagt. Verwenden Sie Parität oder einen neuen Scan, um es wiederherzustellen.

Ein Archiv besteht aus einer einzigen Gruppe. Bei gegebenem R beträgt die maximale Nutzlast `(255 − R) × C`. Bei R = 1 und mittlerer Korrektur sind das etwa 46.6 MB bei 4 Punkten, 29.8 MB bei 5 Punkten und 20.7 MB bei 6 Punkten. Im einfachen Fall von R = 1 sind die Grenzen 512,064 Bytes bei 1.0 mm und 2,080,768 Bytes bei 0.5 mm. Die Komprimierung in protected kann eine größere Originaldatei aufnehmen. Eingabe-Reads sind auf 1 GiB in geschützten und 2,088,960 Bytes in einfachen beschränkt. PaperBak überprüft auch das D + R-Limit nach dem Lesen.

## 6. Geschützter Modus

### 6.1. Codierungspipeline

```text
[name_len u16][name][size u64][blake3 32][file bytes]
  → zstd (level 19)
  → XChaCha20-Poly1305 (if encryption is enabled)
  → split into sheets and add parity sheets
  → within-sheet RS → interleaving → masking → raster
```

### 6.2. Verschlüsselung

- Ableiten des Schlüssels mit Argon2id Version 0x13 mit einem 16-Byte-Salz. Die Standardeinstellungen sind m = 1 GiB, t = 3 und p = 4.
- XChaCha20-Poly1305 verwendet eine zufällige 24-Byte-Nonce.
- AAD umfasst Magic, Version, Mode, Flags, file_id, Salt, Nonce und die Argon2-Parameter.
- Erzeugen Sie standardmäßig eine 5-Wort-Passphrase aus der 7,776-Wort- EFF-Liste (ca. 64 Bit). Das Archiv enthält keine Kopie der Passphrase. CLI-Ausgang kann im Terminal-Scrollback verbleiben. Der Benutzer gibt die Passphrase vor dem Export von PDF erneut ein. Wählen Sie 5 bis 32 Wörter im GUI oder mit `--words` im CLI.
- Benutzer können ihr eigenes Passwort angeben. Normalisieren Sie es auf Unicode NFC vor der Schlüsselableitung. Warnung vor schwachen Passwörtern.
- Das 16-Byte-Authentifizierungs-Tag folgt dem Geheimtext und zählt in Richtung `payload_len`.
- Verwenden Sie `zeroize`, um das Passwort, den abgeleiteten Schlüssel und die Hauptdatenpuffer zu löschen, wenn sie freigegeben werden. Die vollständige Löschung von Kopien, die von Bibliotheken, dem OS und dem Terminal aufbewahrt werden, kann nicht garantiert werden. Passwortfelder verwerfen Rückgängigmachung und Redo-Historie.
- **Ein vergessenes Passwort lässt sich nicht wiederherstellen.**

Halten Sie das Passwort getrennt von den PDF und Druckbogen. Jeder, der eine Kopie eines unverschlüsselten Archivs hat, kann dessen Inhalt lesen.

### 6.3. Netz

- Verwenden Sie ein 1-Bit-Raster bei genau 600 dpi.
- Synchronisationsmarken sind konzentrische Quadrate, die 7 × 7 Module in Abständen von 64 Modulen messen. Richten Sie die äußersten Markierungen an den Rändern des Bereichs aus.
- Füllen Sie freie Module Zeile für Zeile, höchstwertiges Bit zuerst.
- **Interleaving** setzt Byte `i` von `N = 255 × B` bei `(i × s) mod N`. Wählen Sie `s` als erste ganze Zahl coprime zu N beginnend bei `floor(N × 6180339887 / 10^10)`. Hier `i = c × 255 + j` für Codewort `c` und Byte `j`.
- **Maskierung** wendet XOR mit dem BLAKE3 XOF Strom an, der von `file_id || page_index` erzeugt wird, um große gleichmäßige Bereiche zu vermeiden.
- Füllen Sie den verbleibenden Bereich nach `N` Bytes mit dem gleichen Strom.

### 6.4. Kapazität pro Datenblatt

| Modul | niedrig, KB | Medium, KB | hoch, KB |
|---|---:|---:|---:|
| 4 Punkte | 196.458 | 183.306 | 157.002 |
| 5 Punkte | 125.714 | 117.298 | 100.466 |
| 6 Punkte | 87.235 | 81.395 | 69.715 |

1 KB = 1000 Bytes. Kapazität misst Nutzlastbytes. Berechnen Sie D mit der tatsächlichen komprimierten Containerlänge plus 16 Bytes, wenn Sie verschlüsselt sind. Verwenden Sie einfach die ursprüngliche Dateilänge. Recovery-Blatts erhöhen die Blattzahl, ohne die Kapazität jedes Datenblatts zu ändern.

## 7. Simple-Modus

### 7.1. Grundsätze

- Die Nutzlast ist das Original-Dateibyte ohne Container oder Maske.
- Jedes Blatt zeigt den Dateinamen, die Länge und den BLAKE3 Digest in Text mit einer eingebetteten Schrift mit kyrillischer Unterstützung an.
- Alle Elemente verwenden Vektorgrafiken.
- Ohne Maske müssen die Referenzmarken von den Daten unabhängig sein. Feste schwarze Skalen auf beiden Seiten haben eine Zecke in jeder Reihe. Spaltenskalen markieren Bytegrenzen oben, unten und alle 32 Zeilen. Schwarze und weiße Referenzquadrate liefern Kontrastproben. Blätter bleiben auch dann lesbar, wenn jedes Byte `0x00` oder `0xFF` ist.

### 7.2. Netz

- Ein Byte belegt 8 horizontale Module mit dem wichtigsten Bit auf der linken Seite. Eine dünne Führungslinie verläuft in der Mitte der 1-Modullücke zwischen Bytes.
- Row Pitch ist 1.5 Module, mit einem dickeren Teiler alle 8 Reihen.
- Dezimale Zeilennummern erscheinen auf der linken Seite.
- Die letzte Spalte enthält die XOR aller Datenbytes in der Zeile. Es ist zusätzlich zu den Bytezählungen in der Tabelle.
- Datenzeilen stehen an erster Stelle, gefolgt von einem separaten Reed–Solomon-Block.

RS Codewörter sind logische Gruppen. Das Datenbyte `i` gehört zu Wort `i mod B` und bleibt auf dem Papier bestehen. Paritätsbyte `j` des Wortes `c` nimmt Position `j × B + c` im Paritätsblock ein. Verwenden Sie `B = ceil(C / 223)`. Füllen Sie unbenutzte Positionen (8 Bytes bei 0.7 mm) mit Nullen und schließen Sie diese in die Zeile XOR ein.

| Modul | Bytes pro Zeile | Datenzeilen | Paritätszeilen | Daten pro Blatt |
|---|---|---|---|---|
| 1.0 mm | 16 | 126 | 20 | 2016 Bytes |
| 0.7 mm | 24 | 182 | 27 | 4368 Bytes |
| 0.5 mm | 32 | 256 | 37 | 8192 Bytes |

Simple verwendet immer eine mittlere Fehlerkorrektur.

### 7.3. Manuelles Lesen

Jedes Blatt enthält kurze Anweisungen in Russisch und Englisch.

> Jede Zeile enthält Bytes. Jede Gruppe von 8 Zellen stellt ein Byte dar. Schwarz bedeutet 1 und Weiß bedeutet 0. Von links nach rechts sind die Zellengewichte 128, 64, 32, 16, 8, 4, 2 und 1. Lesen Sie Zeilen von oben nach unten, Bytes von links nach rechts und Blätter in numerischer Reihenfolge. Weglassen der letzten Gruppe in jeder Zeile, die die anderen Gruppen mit XOR überprüft. Überspringen Sie die Reed–Solomon Block und Parität Blätter. Stoppen Sie nach der Anzahl der Bytes, die im Feld Dateilänge angezeigt werden.

## 8. Rust Decoder

1. Konvertieren Sie die Quelle in Graustufen. Für PDFs verwendet der GUI CoreGraphics auf macOS und Poppler /Cairo auf Ubuntu, um jede Seite separat im Speicher mit 4960 × 7016 Pixeln zu verarbeiten. Es schreibt keine zwischengeschalteten PNGs auf die Festplatte.
2. Normalisieren Sie den Kontrast, bestimmen Sie die Ausrichtung von den Eckmarkierungen und richten Sie das Blatt aus. Lesen Sie beide Header-Kopien wie in Abschnitt 3 beschrieben.
3. In geschützten, verfeinerten Synchronisationsmarkerpositionen interpolieren Offsets und bestimmen einen Schwellenwert aus der Verteilung der Probenhelligkeit. Entfernen Sie die Maske, kehren Sie die Permutation um und korrigieren Sie RS-Fehler. In einfachen Worten, verfolgen Sie Ticks auf beiden Seiten, lesen Sie Bytes nach Zeilen, überprüfen Sie die XOR und korrigieren Sie logische RS Codewörter.
4. Überprüfen Sie die Sheet Hashes. Akzeptieren Sie Blätter aus einem einzelnen Archiv in beliebiger Reihenfolge und zählen Sie Duplikate einmal. Abbruch der Assembly, wenn Archivparameter in Konflikt geraten. Wenn möglich, fügen Sie kopflose Blätter ein, bevor Sie fehlende Blöcke von der Parität wiederherstellen.
5. Überprüfen Sie Zero Padding und `payload_hash`. Entschlüsseln und dekomprimieren Sie den Container nach Bedarf und überprüfen Sie den Dateinamen, die Länge und den BLAKE3-Digest der Datei. In einfachen Worten, der Payload-Hash ist bereits der Datei-Hash.

Protected unterstützt nur die vollständige Wiederherstellung. In einfachen Worten, wenn ein Header bekannt ist, aber zu wenige Blätter lesbar sind, versucht das Speichern, zwei Dateien zu schreiben, und meldet eine unvollständige Wiederherstellung. Vorschau und Vergleich mit dem Original erstellen diese Dateien nicht.

- `<name>.partial` behält die ursprüngliche Länge und Offsets bei und ersetzt fehlende Bytes durch Nullen.
- `<name>.partial.json`-Datensätze reichen von `{offset, len, page, reason}`. Der Grund `missing_page` zeigt Nullfüllung an. Der Grund `uncorrectable` weist auf einen aufgezeichneten, aber unsicheren Wert hin.

### 8.1. Inputgrenzen und Sicherheitsvorkehrungen

- Argon2id-Parameter müssen m ≤ 4 GiB, t ≤ 10 und p ≤ 16 erfüllen.
- Die kürzere Scandimension muss mindestens 2400 Pixel betragen. Die maximale Fläche beträgt 200 Megapixel. Ein Set kann bis zu 1000 Quellen enthalten, wobei jede PDF Seite separat gezählt wird.
- Der GUI akzeptiert PaperBak PDFs bis 128 MiB mit jeweils 1 bis 255 Seiten. Es unterstützt die PaperBak-Nutzlastverschlüsselung, kann jedoch keine passwortgesperrten PDF-Dokumente öffnen.
- Wählen Sie unter Duplikaten mit gültigem `page_hash` die Kopie mit den wenigsten korrigierten Bytes aus.
- Der zstd-Decoder liest einen Frame mit einem Fenster von höchstens 128 MiB, überprüft die deklarierte Größe und weist Dateien ab, die größer als 1 GiB sind.
- Ausgabedateinamen müssen pfadfreie UTF-8-Strings von 1 bis 255 Bytes sein. Reject `.`, `..`, Wegtrenner, Colons und Steuerzeichen. Simple wendet die zusätzliche Verkürzungsregel im Abschnitt 4 an.
- PDF Exportieren, Wiederherstellen und Kalibrieren Schreiben und Synchronisieren einer temporären Datei vor der Veröffentlichung, ohne einen vorhandenen Pfad zu ersetzen. Unter macOS und Ubuntu sind die Berechtigungen auf 0600 für neue Dateien und 0700 für neue Verzeichnisse beschränkt. Schreiben Sie die Karte zuerst für Teilergebnisse. Wenn Sie nur mit der vorhandenen Karte unterbrochen werden, versuchen Sie es erneut in einem neuen Verzeichnis.
- Versteckte Namen, unsichtbare bidirektionale Textsteuerungen und mehrdeutige Dateinamenendungen erfordern einen sicheren Ersatznamen, bevor sie gespeichert werden. Verwenden Sie `decode --name FILE_NAME` im CLI oder den Umbenennungsdialog im GUI. Legacy-Header bleiben nach den ursprünglichen Regeln lesbar.
- Ein separater `paperbak-render`-Prozess verarbeitet Eingabe-PDFs. Jedes Dokument hat ein 120-zweites CPU Budget. I/O-Zeiten nach 20 Sekunden ohne Fortschritt. Auf macOS überprüft der Helfer periodisch das Resident-Gedächtnis und verlässt es oberhalb von 1 GiB. Auf Linux beschränkt der Helfer seinen Adressraum auf 1 GiB, deaktiviert Core-Dumps und setzt no_new_privs. Linux Vorschauen von generierten PDFs verwenden den gleichen Helfer. Ein separater Prozess bietet keine vollständige OS-Isolation.
- Die automatische Dekompression stoppt bei 128 MiB. Ausdrücklich **Entsperren / Öffnen** zu wählen, erlaubt Dekompression bis 1 GiB. Bei verschlüsselten Archiven zeigt der GUI die Speicheranforderungen von Argon2id vor der Passworteingabe an.

### 8.2. Unabhängiger Python Decoder

[paperbak_restore.py](recovery/paperbak_restore.py) stellt beide v1 Profile ohne Rust, Cargo oder eine installierte Kopie von PaperBak wieder her. Siehe die [Setup und Beispiele](README.de.md#recover-with-python) in der README. Die Grenzen in Abschnitt 8.1 gelten für die Umsetzung von Rust.

- Das Skript akzeptiert PNG, TIFF, PDF und Verzeichniseingaben. Es gruppiert Blätter nach freigegebenen Kopfzeilenfeldern und behält das verifizierte Duplikat mit den wenigsten Korrekturen.
- Bei geschützten Blättern verfolgt es Zellgrenzenverschiebungen entlang von Zeilen und Spalten unter Verwendung von Synchronisationsmarken als Anker. Für Simple kennzeichnet es Bytes, die zu unkorrigierbaren Codeworten gehören.
- Jedes Archiv benötigt mindestens einen lesbaren Header. Bei geschützten Blättern mit fehlenden Headern versucht der Decoder Indizes mit der Maske und Fehlerkorrektur. Für Simple folgert es die Zahl, wenn ein unbekanntes Blatt und eine offene Position verbleiben. Andernfalls liefern Sie `--page N=SCAN` für jedes solche Blatt eines einzelnen Archivs. Die Zahlen beginnen bei 1. Der Full Payload Hash bestätigt vorläufige Zuordnungen.
- Scans können bis zu 200 Megapixel mit einer kürzeren Seite von mindestens 1,000 Pixeln enthalten. PDFs können bis zu 255 Seiten enthalten. Ein separater PDFium-Prozess rendert Graustufenseiten mit 600 dpi bis zu 40 Megapixeln. Jede Invocation hat ein 35-Sekunden-Timeout. Dieser Prozess hat keine vollständige OS Sandbox.
- Verwenden Sie ein separates Ausgabeverzeichnis in einem Dateisystem, das harte Links unterstützt. Das Skript schreibt und synchronisiert eine temporäre Datei, bevor es veröffentlicht wird, ohne einen vorhandenen Pfad zu ersetzen. Neue Dateien haben den Modus `0600` auf macOS und Linux. Für die vollständige Ausgabe überspringt es identische Dateien und fügt ein numerisches Suffix hinzu, wenn sich der Inhalt unterscheidet.
- Exit-Status 0 bedeutet, dass alle anerkannten Archive wiederhergestellt wurden. Unlesbare Eingaben können übersprungen werden. Wenn Simple Blätter nicht ausreichen, schreibt das Skript die in Abschnitt 8 beschriebene Karte und Daten und gibt 1 zurück. Geschützte Archive liefern keinen Teiloutput.

## 9. CLI

```text
paperbak encode <FILE> -o <PDF> [--mode protected|simple] [--module <SIZE>]
                [--ecc low|medium|high] [--parity-pages N]
                [--no-encrypt | --own-password | --words N]
paperbak decode <SCANS...> -o <DIR> [--page N=SCAN]... [--name FILE_NAME]
paperbak info <SCAN>
paperbak verify <SCANS...> --original <FILE>
paperbak generate [-o <DIR>]
paperbak analyze <SCAN> [-o <DIR>]
```

- `encode` akzeptiert Zellgrößen `4`, `5` oder `6` in geschützter und `0.5mm`, `0.7mm` oder `1.0mm` in einfacher Weise. Wählen Sie 0 bis 254 Recovery Sheets vorbehaltlich D + R ≤ 255. Simple unterstützt nur Medium-Korrektur und unverschlüsselte Ausgabe.
- `decode`, `info` und `verify` akzeptieren PNG und TIFF Scans. Der GUI unterstützt PDF Import. Der Passworteintrag ist interaktiv. Der `--page`-Hinweis in `decode` verwendet eine einseitige Nummerierung.
- `info` liest einen Single Sheet Header. Es meldet die Nutzlastlänge in geschützt und auch den Dateinamen und die Originalgröße in einfach. `verify` vergleicht die wiederhergestellten Bytes mit dem Original, ohne eine Datei zu speichern.
- `generate` erstellt standardmäßig einen Kalibriersatz in `calibration`. `analyze` verarbeitet einen einzigen Kalibrierscan und speichert standardmäßig Ergebnisse in `report`. Die lange Form von `-o` ist `--output`.

## 10. Desktop-App für macOS und Ubuntu

Source Builds bieten zehn Sprachen in einem Dropdown. Der Sprachselektor erscheint unterhalb von **Hilfe**. Die App speichert die Auswahl in `~/Library/Application Support/PaperBak/language` auf macOS. Unter Linux verwendet es standardmäßig `$XDG_CONFIG_HOME/paperbak/language` oder `~/.config/paperbak/language`. Alle Verarbeitungen sind lokal. Lesen, Komprimieren, Erstellen von PDF, Seitenverarbeitung, Wiederherstellen und Argon2id laufen in Hintergrundaufgaben.

In aktuellen Source Builds verwendet der GUI [JSON Kataloge](locales/). Ein gespeicherter Sprachcode hat Priorität. Beim ersten Start überprüft die App macOS Spracheinstellungen oder Linux Lokale Variablen und versucht zuerst das genaue Tag und dann ein weniger spezifisches Tag (z. B. `ru-RU` → `ru`). Englisch ist der Fallback.

Der Build bettet die Kataloge ein und lehnt doppelte oder unbekannte Schlüssel, leere Werte und inkompatible Formatierungsparameter ab. Fehlende Strings fallen auf Englisch zurück und bestehen den Übersetzungsvollständigkeitstest in CI nicht. Die Schnittstellensprache hat keinen Einfluss auf gedruckte Anweisungen.

### 10.1. Speichern

Wählen Sie eine Datei im Dialog aus, ziehen Sie sie in das Fenster auf macOS oder X11 oder starten Sie die App mit `--input <FILE>`. **Compact** entspricht geschützt und **Simple** ist einfach. Vor der Dateiauswahl zeigt die App die Blattkapazität in KB über der Vorschau an. Nach dem Laden zeigt es die Originalgröße, die archivierte Größe, die Gesamtblattzahl und die Aufschlüsselung in Daten- und Wiederherstellungsblätter an. Wenn simple den Namen verkürzt, zeigt die App den gedruckten Namen an.

Ändern der Zellengröße, Korrekturstufe, Wiederherstellungsblattzahl oder Verschlüsselung aktualisiert die Schätzung. Wählen Sie Recovery Sheets automatisch oder manuell aus. PDF Vorbereitung ist oberhalb von 255 Blättern deaktiviert. Zum Beispiel nimmt `demo/julia.png` bei mittlerer Korrektur, Verschlüsselung und automatischer Wiederherstellung ein Blatt bei 5 Punkten und zwei Datenblätter plus ein Wiederherstellungsblatt bei 6 Punkten.

Die Vorschau zeigt ein Musterlayout vor der Vorbereitung PDF. Wenn die Verschlüsselung aktiviert ist, fordert **PDF vorbereiten** eine Passphrasenbestätigung an. Einmal vorbereitet, kann der PDF in der Vorschau, gezoomt und gespeichert werden. Durch wechselnde Einstellungen wird das vorbereitete PDF verworfen.

### 10.2. Wiederherstellen

1. Fügen Sie eine oder mehrere Dateien mit dem PDF hinzu und scannen Sie den Picker oder Drag & Drop auf macOS oder X11. Kombinieren Sie PDF, PNG und TIFF Quellen aus dem gleichen Archiv. Jede PDF-Seite erhält eine eigene Zeile, die ihre Position im Dokument anzeigt.
2. Die Liste zeigt die s-Archivnummer, die Rolle und die korrigierte Bytezahl oder den korrigierten Fehler jedes Blattes. Die Zusammenfassung zeigt den Modus, die eindeutige nutzbare Blattzahl, die erforderliche Anzahl und die Wiederfindungszulage. Entfernen Sie einzelne Zeilen oder löschen Sie die Liste. In einfacher Weise ist ein Blattnummernfeld für Scans mit fehlenden Headern verfügbar.
3. Der Dateiname und die Originalgröße erscheinen unterhalb der Liste **vor der Auswahl des Ordners**. Fahren Sie, um einen langen Namen vollständig zu sehen. Bei Dateien von mindestens 1000 Bytes erscheint neben KB bzw. MB die genaue Bytezahl.
4. **Mit Original vergleichen…** prüft die Byte-für-Byte-Gleichheit. **In Ordner wiederherstellen…** fordert ein Ziel auf. Die wiederhergestellte Datei bleibt bis zu dieser Aktion auf der Festplatte.

| Modus | Wenn Dateiname und Größe verfügbar sind |
|---|---|
| Simple | Sobald der Header gelesen wird. Bei fehlenden Blättern ist die angezeigte Größe die volle Dateilänge. Das Speichern kann ein Teilergebnis ergeben, wie in Abschnitt 8 beschrieben. |
| Compact ohne Passwort | Nach automatischer Montage und Verifizierung im Speicher, wenn genügend nutzbare Blätter zur Verfügung stehen, wenn ein Header lesbar ist, aber zu wenige Blätter verwendbar sind, startet **Entsperren / Öffnen** einen manuellen Montageversuch. |
| Compact mit einem Passwort | Nach Eingabe der Passphrase, Auswählen von **Entsperren / Öffnen** und Abschluss der Verifizierung. Ein falsches Passwort zeigt keines der beiden Felder. |

In beiden Modi speichert und vergleicht die App die verifizierte Datei, die im Speicher gespeichert ist. Importieren Sie decodierte Blöcke von Caches. Bei headerlosen Blättern überprüft die App nachfolgende Lesevorgänge gegen den ausgerichteten Bild-Hash. Das Hinzufügen des gleichen Pfades ersetzt erneut die vorherigen Seiten. Die Stornierung stoppt die Warteschlange nach der aktuellen Aufgabe. Fünf Minuten Inaktivität schließen Passwortdialoge und löschen das entschlüsselte Ergebnis. Durch Ändern des Seitensatzes, Löschen der Liste oder Wechseln von Abschnitten werden sowohl das Ergebnis als auch das eingegebene Passwort gelöscht.

### 10.3. Kalibrierung und Hilfe

**Kalibrierung** erstellt einen Vierblattsatz und analysiert einen einzelnen PNG - oder TIFF-Scan. In Abschnitt 13.1 wird der Satz und der Bericht beschrieben. **Hilfe** umfasst Archiverstellung, Druck, Scannen und manuelles Lesen.

## 11. Drucken und Scannen

- Drucken im Maßstab von exakt 100 %.
- Deaktivieren Sie Tonereinsparung und Bildverbesserung.
- Scannen Sie in Graustufen bei 600 dpi oder höher ohne automatische Korrekturen. Speichern Sie PNG oder TIFF Dateien.

## 12. Projektstruktur

```text
paperbak/
  crates/core/  # format, ECC, cryptography, rendering, recognition
  crates/cli/   # clap, rpassword
  crates/gui/   # eframe/egui
  recovery/paperbak_restore.py
```

Das [build-macos.sh](scripts/build-macos.sh) Skript baut eine lokal signierte `dist/PaperBak.app` für macOS 13 oder später. Optional `PAPERBAK_SIGN_IDENTITY` auf eine Entwickler- ID-Identität einstellen. Die Notarisierung für die Verteilung ist ein separater Schritt. Bauen Sie den CLI separat mit `cargo build --release -p paperbak`.

Auf Ubuntu erstellt [build-ubuntu.sh](scripts/build-ubuntu.sh) ein natives AMD64 - oder ARM64-Debian-Paket. Es installiert den CLI als `paperbak`, den GUI als `paperbak-gui`, einen Desktop-Launcher und den PDF Arbeiter unter `/usr/lib/paperbak/`. Die Offline-Formatreferenz ist in `/usr/share/doc/paperbak/`. Die GUI unterstützt X11 und Wayland, XDG Portaldateidialoge und die System-Zwischenablage. Drag and Drop ist unter X11 und macOS verfügbar. Verwenden Sie den File Picker auf native Wayland. Siehe [Ubuntu Installation](README.de.md#install-on-ubuntu).

Der Kern erzeugt PDFs und verwendet `image` für Scans und `reed-solomon` für die In-Blatt-Korrektur. [parity.rs](crates/core/src/parity.rs) implementiert Cross-Blatt-Wiederherstellung. Der GUI verwendet `rfd` für Dateidialoge und plattformspezifisches PDF-Rendering. [Cargo.lock](Cargo.lock) pins Abhängigkeitsversionen.

## 13. Entwicklungsphasen

| Phase | Lieferbar |
|---|---|
| 1 | Testblattgenerator und Scananalysator ohne GUI, Verschlüsselung oder Container |
| 2 | Druck-, Scan- und Fehlermessungen |
| 3 | Auswahl von Geometrie, Markierungen und Dichte |
| 4 | Formatdefinition, RS, `FORMAT.md` und Testvektoren |
| 5 | Vollständiger Kodierungs- und Wiederherstellungszyklus |
| 6 | Verschlüsselungs- und Paritätsblätter |
| 7 | Simple-Modus und manuelle Wiederherstellung |
| 8 | CLI, Kalibrierung und GUI |
| 9 | Sichere Schreibvorgänge, Passwortschutz, separater PDF Importprozess, Kompatibilitätstests und CI |
| 10 | Ubuntu Desktop- und CLI -, PDF-Worker-, Debian-Pakete und plattformübergreifende v1-Tests |
| 11 | Archivformat v1 und Offline-Anleitung zur Wiederherstellung · [PDF/A-2b](docs/recovery/PaperBak-v1.de.pdf) · [Markdown](FORMAT.de.md) |

**Praxistest auf Papier.** Drucken, Scannen und Wiederherstellen eines 500 KB Dateibytes für Byte. Dieser vollständige Lauf bleibt unbestätigt. Der Testplan umfasst auch zufällige inkomprimierbare Daten, eine leere Datei, alle `0x00` - und alle `0xFF`-Eingaben, Papierschäden, doppelte Scans, ein falsches Passwort und den Verlust eines Blattes bei `R ≥ 1`.

### 13.1. Kalibriersatz

- Verwenden Sie die Geometrie in Abschnitt 15 und reproduzierbare Zufallsdaten.
- Das Schnellblatt wiederholt Proben aller drei Größen dreimal an verschiedenen Stellen. Drei Vollblätter testen jeweils eine Modulgröße.
- Der Bericht umfasst erfasste Marker, Bit- und Bytefehlerraten, Mittel- und Maximalfehler pro Codewort, Anzahlen von Wörtern, die mittlere (16) und hohe (32) Schwellenwerte überschreiten, und den verbleibenden mittleren Korrekturabstand relativ zum Maximum.
- Diagnostische Bilder zeigen erkannten Marker, den ausgerichteten Scan und eine Bitfehlerkarte.

Das Set enthält `calibration.pdf` und vier Referenz-PNGs. Die Analyse ergibt `report.json`, `markers.png`, `aligned.png` und `errors.png`.

### 13.2. Überprüfte Ergebnisse

- [Wiederherstellungstests · EN](RECOVERY-EXPERIMENTS.md) · Alle vier Versuche lieferten die Originaldateien bytegenau. Drei nutzten Epson-Scans, einer das digitale Raster eines verschlüsselten Archivs.
- Epson L3210 Tests verwendeten Graustufen PNGs bei 600 dpi. Auf vollständigen Kalibrierblättern hatte das schlechteste Codewort 26 falsche Bytes bei 4 Punkten, 7 bei 5 Punkten und 2 bei 6 Punkten. Diese Serie führte zur Auswahl von 5 Punkten und einer mittleren Korrektur. Die erste Kalibrierreihe hatte einen effektiven Maßstab von etwa 92 %. Verwenden Sie 100 % für neue Ausdrucke. Archive verwenden das 3-Punkt-Profil nicht mehr. Der Analysator unterstützt noch ältere Kalibrierblätter.
- Scans ergaben `julia.png` (111,175 Bytes), einschließlich Wiederherstellung aus den Blättern 1 und 3 mit fehlendem Blatt 2 und `пример.txt` (64 Bytes) in einfacher Weise. Siehe [Demontage](demo/) für Originale und PDFs.
- Automatisierte Tests umfassen das Format, die Wiederherstellung aus PDFs und gemischten PDF und Scan-Eingaben, Blattschätzungen, Dateiname und Größenanzeige sowie korrekte und falsche Passwörter. Führen Sie `cargo test --release --workspace` für die reguläre Suite aus. Führen Sie `cargo test --release --workspace -- --include-ignored` aus, um Epson-Tests einzuschließen, wenn `calibration-4dots.png`, `calibration-5dots.png`, `calibration-6dots.png`, `julia-5dots.png`, `p1.png`, `p3.png` und `simple.png` lokal in `scans/` verfügbar sind.
- Ubuntu 24.04 Pakete wurden mit X11 und Wayland in ARM64 installiert und gestartet und emulierten AMD64 Container. Beide lasen alle drei Seiten der macOS-Demo PDF und stellten die Originaldateien aus den Epson-Scans wieder her. macOS erholte `julia.png` von den Seiten 1 und 3 der Archive, die von beiden Linux-Builds erstellt wurden. Der vollständige verschlüsselte Vorschautest mit einer 1 GiB Argon2id-Zuweisung lief aufgrund des begrenzten Docker-Speichers nur auf macOS.
- Der Python-Decoder erholte `julia.png` (111,175 Bytes) aus dem Epson L3210-Scan `julia-5dots.png` und getrennt von `p1.png` und `p3.png` ohne Blatt 2. Es erholte sich `пример.txt` (64 Bytes) von `simple.png`. Alle Ergebnisse stimmten mit dem Originalbyte für Byte überein.

## 14. Offene Entscheidungen

- Aufteilung großer Archive in unabhängige Gruppen von Blättern.
- Testen von Duplexdruck für Show-Through. Einseitiges Drucken wird derzeit empfohlen.
- Eine separate druckbare Passphrasenkarte bleibt ein Vorschlag.

## 15. Zusammenfassung von v1 Formatdefinitionen

Siehe die [Vollständige Spezifikation](FORMAT.de.md) für Testvektoren. Die folgenden Formeln decken den geschützten Modus und die gemeinsam genutzten Fehlerkorrekturcodes ab.

**GF(2^8)** verwendet Polynom `0x11D` und Primitivelement `α = 2`.

**Innerhalb Sheet und Header RS** verwendet eine systematische Kodierung mit dem Generator `∏(x − α^i)` für `i = 0..P−1`. Die Daten gehen der Parität voraus, der Koeffizient höchsten Grades zuerst. Die Verkürzung lässt führende Nullen aus.

**Querblatt RS** verwendet eine Cauchy Matrix. Berechnen Sie `parity[r] = Σ data[d] / ((D + r) ⊕ d)` Byte für Byte in GF(2^8).

**CRC32** verwendet CRC-32/ISO-HDLC.

**Geschütztes Raster** Dimensionen sind 4960 × 7016 Pixel. Der Datenbereich beginnt bei (236, 472) mit `W = 4488` und `H = 6070`. Für ein Modul von `m` Pixeln `gw = floor(W/m)` und `gh = floor(H/m)`.

**Synchronisationsmarkierungen** verwenden `K = ceil((gw−7)/64)` und `L = ceil((gh−7)/64)`. Jeder Marker beginnt bei `x = min(64k, gw−7)`, `y = min(64l, gh−7)` für `k = 0..K` und `l = 0..L`. Markerzelle (dx, dy) ist schwarz, wenn `max(|dx−3|, |dy−3|) ≠ 2`.

**Geschützte Codewörter** verwenden `M = (K+1)(L+1)`, `B = floor(floor((gw·gh − 49M)/8) / 255)`, `N = 255B` und `k = 255 − P`. Das Wort `c` enthält Blattbytes `[c·k, (c+1)·k)`.

**Maskierung** verwendet den aus `file_id (16 bytes) || page_index (u16 BE)` erzeugten BLAKE3 XOF-Strom. Wenden Sie es in physischer Position nach dem Interleaving an. Füllen Sie Ersatzbits nach `N` Bytes direkt aus dem gleichen Stream.
