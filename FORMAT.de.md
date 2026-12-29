# PaperBak v1 · Geschützter und einfacher Modus

[English](FORMAT.en.md) · [Русский](FORMAT.md) · Deutsch · [Français](FORMAT.fr.md) · [Español](FORMAT.es.md) · [Português (Brasil)](FORMAT.pt-BR.md) · [Italiano](FORMAT.it.md) · [Polski](FORMAT.pl.md) · [Українська](FORMAT.uk.md) · [简体中文](FORMAT.zh-CN.md)

> Maschinelle Übersetzung. Im Zweifel gilt die englische Fassung. [English](FORMAT.en.md)

Die Formatspezifikation und Testvektoren in diesem Dokument sind der Public Domain unter [CC0 1.0 Universal](LICENSE-CC0) gewidmet.

Die folgenden Abschnitte beschreiben das geschützte Profil. Der Abschnitt [simple](#simple) spezifiziert Änderungen an den Header-Feldern, dem Byte-Layout und dem Raster. Alle Ganzzahlen sind unsigniert und Big-Endian. Indizes und Offsets beginnen bei Null. Bereiche schließen die obere Grenze aus. Hashes werden als Rohbytes gespeichert und erkennen Korruption. Verschlüsselte Archive erfordern auch eine Überprüfung des Authentifizierungs-Tags.

## Container

Schreiben Sie die folgenden Felder in der Reihenfolge. Speichern Sie die Dateinamenslänge in Bytes (u16), den UTF-8-Dateinamen ohne Pfad oder terminierende Null, die Dateilänge in Bytes (u64), den BLAKE3-256 Digest der Datei und genau die deklarierte Anzahl von Dateibytes. Der Dateiname muss 1 – 255 Bytes lang sein. Verwerfen Sie `.`, `..` sowie Namen mit Schrägstrich, umgekehrtem Schrägstrich, Doppelpunkt oder Steuerzeichen. Leere Dateien sind gültig. Die Containergröße ist 42 + Dateiname Länge + Dateilänge in Bytes.

## Nutzdaten

Die Flags 0 zeigen einen Legacy-Container ohne Transformationen an. Die Flaggen 1 zeigen einen einzelnen zstd-Rahmen an, der auf der Ebene 19 komprimiert ist. Flags 3 zeigen den gleichen Rahmen gefolgt von Verschlüsselung. Neue Archive verwenden standardmäßig 3 oder 1 mit `--no-encrypt`. Alle anderen Kombinationen ablehnen. L sei die Nutzlastlänge in Bytes nach allen Transformationen.

Normalisieren Sie für die Flags 3 die Passphrase auf Unicode NFC und codieren Sie sie als UTF-8. Argon2id Version 0x13 leitet einen 32-Byte-Schlüssel ab. Die Standardwerte sind m = 1,048,576 KiB, t = 3 und p = 4. Die jeweiligen Maxima sind 4,194,304 KiB, 10 und 16. Generieren Sie ein zufälliges Salz und Nonce für jedes Archiv. Wenden Sie XChaCha20-Poly1305 einmal auf den gesamten Frame an. Bilden Sie die zusätzlichen authentifizierten Daten (AAD), indem Sie die Kopfbytebereiche [0,7), [9,25) und [152,198) in dieser Reihenfolge verketten. Fügen Sie das 16-Byte-Tag an den Geheimtext an und fügen Sie es sowohl in L als auch in den Payload-Hash ein. Ohne Verschlüsselung müssen alle Bytes in [152,198) Null sein.

## Nutzdaten auf Seiten verteilen

Set P bis 16, 32 bzw. 64 für geringe, mittlere bzw. hohe Fehlerkorrektur. Für B Codewörter ist die Kapazität C = B × (255 − P) Bytes. Die Datenseitenanzahl D = ceil(L/C) muss im Bereich 1…255 liegen. Teilen Sie die Nutzlast in D aufeinanderfolgende Blöcke mit C Bytes auf, wobei der letzte Block rechts mit Nullen gepolstert wird. Verwenden Sie die gleiche zufällig generierte 16-Byte-Kennung für alle Seiten. Die Standardwerte sind ein 5-Dot-Modul und eine mittlere Fehlerkorrektur.

| Punkte m | ID | Netz | B | Niedrig | Mittel | Hoch |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

Fügen Sie R Wiederherstellungsblöcke zu den D Datenblöcken hinzu, mit D + R ≤ 255. Standardmäßig R = 1 für D ≥ 2 und 0 sonst. Für jeden Byte-Offset in der Wiederherstellungszeile i = D + r, mit 0 ≤ r < R, werden `data[j] / (i XOR j)` über j von 0 bis D−1 addiert. Hierbei ist `data[j]` das Byte an diesem Offset im Datenblock j. Verwenden Sie GF(256) mit Polynom 0x11D und XOR für die Addition. Wenden Sie die gleiche In-Page-Codierung unabhängig auf alle D + R Blöcke an.

## Kopfzeile

| Offset | Bytes | Wert |
|---:|---:|---|
| 0 | 4 | ASCII PBAK |
| 4 | 1 | Version 1 |
| 5 | 1 | Modus 1 |
| 6 | 1 | flags ∈ {0, 1, 3} |
| 7 | 1 | Modul ID, Wert 1 reserviert |
| 8 | 1 | P |
| 9 | 16 | Dateikennung |
| 25 | 2 | Blockindex in [0,D+R) |
| 27 | 2 | D |
| 29 | 2 | Anzahl der Reserveblätter R |
| 31 | 8 | L |
| 39 | 32 | BLAKE3-256 der Nutzdaten ohne Füllbytes |
| 71 | 16 | Erste 16 Bytes des BLAKE3-Hashs des auf C Bytes aufgefüllten Blocks |
| 87 | 65 | Nullen, für Dateinamensfelder im Modus simple reserviert |
| 152 | 16 | Argon2id-Salt |
| 168 | 24 | XChaCha20-Poly1305 nonce |
| 192 | 4 | Speicher m in KiB |
| 196 | 1 | Durchläufe t |
| 197 | 1 | Parallelität p |
| 198 | 4 | CRC-32/ISO-HDLC [0,198) · ASCII 123456789 → CBF43926 |
| 202 | 32 | Reed–Solomon-Prüfbytes für die ersten 202 Bytes |

## Reed–Solomon-Kodierung und Byte-Reihenfolge

Definieren Sie GF(256) unter Verwendung des Polynoms 0x11D mit α = 2. Für P Paritätsbytes ist der Generator das Produkt von (x − α^i) für i von 0 bis P−1. Speichern Sie zuerst den höchsten Koeffizienten. Fügen Sie den Daten M genau P Bytes hinzu, die den Rest von M(x) × x^P dividiert durch den Generator darstellen. Der Header verwendet immer P = 32. Prepend 21 implizite Nullbytes vor der Codierung der Kopfzeile und weglassen sie auf Papier.

Teilen Sie den Block in B aufeinanderfolgende Blöcke von 255 − P Bytes und kodieren Sie jeweils unabhängig voneinander. Die Codeworte werden in das Array A der Länge N = 255 × B einsortiert. Wählen Sie s als kleinste ganze Zahl coprime zu N, die mindestens floor(N × 6180339887 / 10000000000) ist. Unsigned 64-bit Arithmetik genügt.

Generieren Sie den Strom X unter Verwendung von BLAKE3 XOF im gewöhnlichen unkeyed-Modus mit den 18-Header-Bytes [9,27) als Eingabe. Initialisieren Sie das physikalische Byte-Array mit diesem Stream. Für jeden i in [0,N), XOR A[i] in das Byte an Position (i × s) mod N. Für Ersatzbits, die über die ersten N-Bytes hinausgehen, setzen Sie den Strom X vom Byte-Offset N fort. Sende zuerst das bedeutendste Bit jedes Bytes aus.

## Raster und Druck

Verwenden Sie eine A4-Seite mit 4960 × 7016 Pixeln bei 600 dpi. Der Ursprung befindet sich oben links. X nimmt nach rechts zu, Y nach unten. Die Logik 1 ist schwarz. Drucken Sie in der tatsächlichen Größe ohne Skalierung. Der Decoder ignoriert PDF Bildunterschriften.

- Die vier Eckquadrate sind 165 Pixel breit und beginnen bei x ∈ {236,4559}, y ∈ {236,6615}. Das obere linke Quadrat ist schwarz. Die anderen drei verwenden das markermuster unten. Für eine lokale Pixelkoordinate p ist der Zellenindex floor(7p/165).
- Legen Sie zwei Kopien der Kopfzeile bei (1098,256) und (1098,6570). Jede Kopie hat 234 Spalten und 8 Zeilen. Jedes Byte belegt eine Spalte, das wichtigste Bit oben. Auf jeder Achse liegt die Grenze i floor((1500i+63)/127) Pixel vom Kopfursprung entfernt. Verflechte oder maskiere den Header nicht.
- Das Raster beginnt bei (236,472). Jede Zelle misst m × m Pixel. Das Raster ist floor(4488/m) Zellen breit und floor(6070/m) Zellen hoch.
- Auf jeder Achse der Länge n Zellen sind Markierungsbeginne min(64i,n−7) für i von 0 bis einschließlich ceil((n−7)/64). Platzieren Sie ein 7 × 7 Quadrat an jeder Kreuzung. In lokalen Zellenkoordinaten (x, y) ist eine Zelle weiß, wenn und nur wenn `max(|x−3|,|y−3|) = 2`.
- Für M Marker B = floor((width × height − 49M)/2040). Schreiben Sie den physischen Bitstrom in die verbleibenden Zellen von links nach rechts und von oben nach unten, wobei Sie alle Markerzellen überspringen.

## Wiederherstellung

Wenden Sie die Korrektur Reed–Solomon auf jede Kopfkopie an und überprüfen Sie deren CRC. Wenn beide Kopien gültig sind, müssen sie übereinstimmen. Validieren Sie die Felder, Größe und Konsistenz über Seiten hinweg. Lesen Sie N Bytes aus dem physikalischen Stream. Lesen Sie für jeden i in [0,N) das Byte bei j = (i × s) mod N und XOR mit X[j], um die Maske zu entfernen. Korrigieren Sie die Codewörter, Streifen Parität und überprüfen Sie den Block Hash. Bei doppelten Scans behalten Sie den verifizierten Block mit den wenigsten Korrekturen bei.

Wenn keine Header-Kopie lesbar ist, aber Parameter aus anderen Blättern des gleichen Archivs bekannt sind, versuchen Sie die fehlenden Indizes mit der Maske und Reed–Solomon-Prüfungen. Nur die abschließende Nutzlastprüfung kann solche Blöcke bestätigen.

Alle D verschiedenen verwendbaren Blöcke genügen. Wählen Sie für jeden fehlenden Datenblock eine Paritätszeile aus. Subtrahieren Sie die Beiträge der bekannten Blöcke und lösen Sie das System für die unbekannten Spalten über GF(256). Konkatenieren Sie die D Datenblöcke in der Reihenfolge. Stellen Sie sicher, dass alle Padding-Bytes jenseits von L Null sind, entfernen Sie sie und überprüfen Sie den Payload-Hash.

Für die Flags 3, überprüfen Sie das Tag und entschlüsseln. Dekomprimieren Sie dann für Flags 1 oder 3 genau einen Frame mit einem Fenster von maximal 128 MiB. Nachlaufende Bytes, Datengrößen über 1 GiB und jegliche Diskrepanz mit der deklarierten Länge ablehnen. Überprüfen Sie den Datei-Hash. Bei einem Fehler geben Sie keine wiederhergestellte Datei aus.

**Implementierungsbeispiel.** Der [Python Decoder](https://github.com/ekomissarov/paperbak/blob/main/recovery/paperbak_restore.py) liest beide v1 Profile unabhängig von der App. Siehe die [Wiedereinziehungsanweisungen](https://github.com/ekomissarov/paperbak/blob/main/README.md#recover-with-python). Implementierungen können ihre eigenen Scan-Erkennungsalgorithmen auswählen.

## Testvektoren

Die [Referenzwerte](crates/core/vectors/protected-v1.txt) verwenden Flags 0, Dateiname `a`, die drei ASCII Bytes `abc` als Dateiinhalte, Identifier 00 01 … 0f, m = 5 und P = 32. In Zeilenfolge enthält die Datei alle 234 Header Bytes in Hex, die ersten 32 Masken Bytes in Hex, den Schritt in Dezimalzahl und den BLAKE3 Digest der ersten N physikalischen Bytes nach Maskierung. Der Test `archive::tests::vector` überprüft diese Werte.

Unabhängige Reed–Solomon-Vektoren wurden durch Polynomteilung für die Bytesequenz 0…(254−P), inklusive, berechnet. Der Test `independent_rs_vectors` in [archive.rs](crates/core/src/archive.rs) listet die erwarteten Paritätsbytes auf.

<a id="simple"></a>

## Simple

Verwenden Sie eine Vektor- A4-Seite mit dem Ursprung oben links. Platzieren Sie die Eckmarken und beide Kopfkopien wie in geschützt, Pixel in Millimeter durch Multiplikation mit 25.4 / 600 konvertieren. Die Kopfbytes 5 und 6 sind beide 0. Byte 7 hält das ID aus der folgenden Tabelle und Byte 8 ist 32. Byte 87 hält die Dateinamenlänge in Bytes, von 1 bis 64. Speichern Sie den Dateinamen UTF-8 in [88,152), rechts gepolstert mit Nullen. Alle Bytes in [152,198) sind Null. Die übrigen Felder, Header CRC und Header Reed–Solomon Codierung sind die gleichen wie in geschützt.

Die Nutzlast besteht aus den ursprünglichen Dateibytes. L kann Null sein. Der Payload-Hash ist der BLAKE3 Digest der Datei. D = max(1, ceil(L/C)). Verwenden Sie die geschützten Regeln für Padding, Recovery-Seiten und den Hash jedes C-Byte-Blocks. Nicht komprimieren, verschlüsseln, maskieren, permutieren und den zusätzlichen container.

| ID | m (mm) | W Bytes ohne XOR | H Datenzeilen | RS-Zeilen | C | B |
|---:|---:|---:|---:|---:|---:|---:|
| 5 | 0.5 | 32 | 256 | 37 | 8192 | 37 |
| 6 | 0.7 | 24 | 182 | 27 | 4368 | 20 |
| 7 | 1.0 | 16 | 126 | 20 | 2016 | 10 |

C = W × H. B = ceil(C/223). Bilden Sie für c von 0 bis B−1 ein verkürztes Codewort aus Blockbytes bei Indizes c, c+B, c+2B und so weiter durch das Ende des Blocks. Für die Kodierung Reed–Solomon, setzen Sie implizite Nullen voraus, um 223 Datenbytes pro Wort zu erreichen. Berechnen Sie 32 Paritätsbytes mit den gleichen Feld- und Generatorparametern wie in protected. Behalten Sie die Datenbytes in ihrer ursprünglichen Reihenfolge auf Papier. Im separaten RS-Block weist das Paritätsbyte j des Wortes c den Index jB+c auf. Füllen Sie die letzten acht unbenutzten Positionen mit Nullen, wenn m = 0.7.

Teilen Sie jeden Block in Zeilen von W Bytes. Fügen Sie rechts ein Byte hinzu, das die XOR aller W Werte enthält. Gedruckte Zeilennummern beginnen bei 1 separat in jedem Block. Die folgenden Koordinaten sind in Millimetern angegeben und die Indizes beginnen bei Null. Das Byte c in Zeile r beginnt bei den folgenden Koordinaten.

- x = 108 − (9W+8)m/2 + 9cm, wobei c = W für das XOR-Byte.
- y = 35 + 1.5rm für Daten und 35 + 1.5(H+r)m + 4 für RS.

Jedes Byte umfasst acht horizontal angeordnete quadratische Zellen der Seite m, das höchstwertige Bit links. Schwarz steht für 1. Die Lücke zwischen Bytes ist m. Vertikale Skalen sitzen 2.5 mm außerhalb der linken und rechten Gitterkanten. Zentrieren Sie die Tickmarken bei y+m/2. Leitlinien, Zeilennummern, Schwarz-Weiß-Samples und Text-Etiketten tragen keine Daten.

Wenn Wiederherstellungsblätter nicht ausreichen, behalten Sie die verfügbaren Bytes bei ihren ursprünglichen Offsets. Die Teilwiederherstellungskarte ist ein JSON-Array von Objekten mit Feldern `offset` (zerobasierter Byte-Offset), `len` (Bytezahl), `page` (einseitige Seitenzahl) und `reason`. Der Wert `missing_page` gibt Null-gefüllte Bytes an. Der Wert `uncorrectable` zeigt unsichere Bytes in unkorrigierbaren Codeworten an. Wenn der Seitenhash fehlschlägt, aber die Decodierung Reed–Solomon kein bestimmtes fehlerhaftes Wort identifiziert, markieren Sie die gesamte Seite als unsicher.
