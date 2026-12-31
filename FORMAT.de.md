# PaperBak v1 · Format und Wiederherstellung

<!-- navigation -->

[English](FORMAT.en.md) · [Русский](FORMAT.md) · Deutsch · [Français](FORMAT.fr.md) · [Español](FORMAT.es.md) · [Português (Brasil)](FORMAT.pt-BR.md) · [Italiano](FORMAT.it.md) · [Polski](FORMAT.pl.md) · [Українська](FORMAT.uk.md) · [简体中文](FORMAT.zh-CN.md)

[PDF/A-2b](docs/recovery/PaperBak-v1.de.pdf) · [CC0 1.0](LICENSE-CC0)

> Maschinelle Übersetzung. Im Zweifel gilt die englische Fassung. [English](FORMAT.en.md)

<!-- /navigation -->

Sie haben ein Papierarchiv gefunden. Bewahren Sie alle Blätter einschließlich PARITY, SKIP und Duplikaten auf. Beschriften Sie das Raster nicht.

1. Scannen Sie jedes Blatt mit allen vier Ecken in Graustufen bei mindestens 600 dpi. Deaktivieren Sie Beschnitt, Schärfung, Skalierung und Kontrastautomatik. Sichern Sie verlustfreie PNG- oder TIFF-Dateien und arbeiten Sie mit Kopien.

2. Ordnen Sie die Blätter nach gedruckter Archivkennung und Nummer. Verwahren Sie das benötigte Passwort getrennt.

3. Für nummerierte SIMPLE-Zeilen siehe §7. Für dichte Punktraster benötigen Sie einen Rechner und die Verfahren aus §14.

| §§ | PaperBak v1 |
|---|---|
| 02 | Blattgeometrie |
| 03 | Maschinenlesbarer Kopf |
| 04 | Kompakt · protected |
| 05 | Datei und Verschlüsselung |
| 06 | Einfach · Simple |
| 07 | Simple von Hand lesen |
| 08 | Scan ausrichten |
| 09 | Verzerrungen ausgleichen |
| 10 | Reed–Solomon-Korrektur |
| 11 | Datei zusammensetzen |
| 12 | Prüfwerte · Raster und RS |
| 13 | Prüfwerte · Nutzdaten |
| 14 | Langzeitaufbewahrung |

> Testen Sie die Wiederherstellung am Ausdruck, vergleichen Sie alle Bytes und behalten Sie eine separate digitale Kopie. Eine bestimmte Haltbarkeit ist nicht garantiert.

---

## 02 / Blattgeometrie

Alle Zahlen vorzeichenlos und Big-Endian, Indizes ab null, obere Intervallgrenze ausgeschlossen. Hashwerte sind binär. Schwarz (#) bedeutet 1. Ursprung links oben, x nach rechts, y nach unten. In Originalgröße drucken.

```text
(0,0)  +-----------------------------------+  x
       |  [###]    H0  234 x 8      [O]    |
       |                                   |       O = 7 x 7
       |   +---------------------------+   |       #######
       |   | (236,472)                 |   |       #.....#
       |   |                           |   |       #.###.#
       |   |    protected / Compact    |   |       #.###.#
       |   |                           |   |       #.###.#
       |   |             m x m         |   |       #.....#
       |   +---------------------------+   |       #######
       |   [O]      H1  234 x 8     [O]    |
    y  +-----------------------------------+  (4960,7016)
```

Links oben steht ein schwarzes Quadrat. Die übrigen Ecken tragen das gezeigte Muster. Bei beiden Kopfstreifen steht ein Byte pro Spalte, höchstes Bit oben. Die gerundeten Grenzen gelten relativ zum Streifen auf beiden Achsen. Keine Maske oder Umordnung.

```text
A4 = 4960 x 7016 px @ 600 dpi      1 = black, 0 = white
corner(x,y): x in {236,4559}, y in {236,6615}
side = 165 px, cell(p) = floor(7*p/165), 0 <= p < 165
H0 = (1098,256)    H1 = (1098,6570)     234 x 8
edge(i) = floor((1500*i + 63)/127)
Compact: (x0,y0) = (236,472)           m x m px
w = floor(4488/m)      h = floor(6070/m)
starts(n) = [min(64*i,n-7) for i=0..ceil((n-7)/64)]
M = count(starts(w)) * count(starts(h))
B = floor((w*h - 49*M)/2040)
```

Nur Compact setzt an jedem Paar von Startwerten einen 7×7-Marker. Weiß sind genau die Zellen mit max(|x−3|,|y−3|)=2. Alle Marker überspringen. Freie Zellen zeilenweise von links oben füllen, höchstes Bit zuerst. Beschriftungen ignorieren.

---

## 03 / Maschinenlesbarer Kopf

| Offset | Bytes | Wert |
|---:|---:|---|
| 0 | 4 | ASCII PBAK |
| 4 | 1 | Version 1 |
| 5 | 1 | Modus 1 |
| 6 | 1 | flags ∈ {0, 1, 3} |
| 7 | 1 | Modul-ID, Wert 1 reserviert |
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

Je 234 Bytes links um 21 Nullbytes ergänzen. RS(255,223) nach §10 korrigieren. Präfix muss null bleiben. Präfix und Parität entfernen. CRC über die ersten 198 Bytes gespiegelt berechnen, Polynom EDB88320, Anfang und Abschluss-XOR FFFFFFFF. Eine gültige Kopie genügt, zwei müssen übereinstimmen.

[0,25), [27,71) und [87,198) müssen auf allen Blättern gleich sein. Indizes unter D sind Daten, ab D Reserve. Drucknummer = Index + 1. Nur Modus 1 oder 0 (§6) und aufgeführte IDs zulassen. Größen vor Speicherzuweisung prüfen.

```text
CRC-32/ISO-HDLC   init=xorout=FFFFFFFF   reflected=EDB88320
mode 1: L >= {0:43, 1:1, 3:17}[flags]
common = H[0:25] || H[27:71] || H[87:198]
```

---

## 04 / Kompakt · protected

P = 16/32/64 für niedrige/mittlere/hohe Korrektur. C = B × (255−P) Bytes. D = ceil(L/C), 1 ≤ D ≤ D+R ≤ 255. Letzten Block rechts mit Nullen auffüllen. Zufällige 16-Byte-Kennung je Archiv. Standard 5 Punkte, P=32, R=1 ab zwei Datenblättern, sonst 0.

| Punkte m | ID | Raster | B | Niedrig | Mittel | Hoch |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

Jedes Reservebyte der Zeile i=D…D+R−1 ist die XOR-Summe von data[j]/(i XOR j) über j=0…D−1 an gleicher Stelle (§10). Jeden Block in B Stücke zu 255−P Bytes teilen. Höchster Koeffizient zuerst. Je P Restbytes anhängen und Wörter zu A verketten.

```text
GF(256): 0x11D, alpha = 2
G(x) = product(x - alpha^k, k=0..P-1)
RS(M) = M || remainder(M(x) * x^P / G(x))
N = 255 * B
s = floor(N * 6180339887 / 10000000000)
while gcd(s,N) != 1: s = s+1
X = BLAKE3_XOF(header[9:27], ceil((w*h - 49*M)/8))
raw = copy(X)
for i = 0 .. N-1: raw[(i*s) mod N] XOR= A[i]
```

64-Bit-Rechnung und BLAKE3 ohne Schlüssel verwenden. Restbits bleiben Maskenbits. Die Maske schützt nicht vor Einsicht. Beim Lesen ab Zelle (7,0) wie folgt vorgehen. Fehlerhafte Blöcke erneut scannen oder ersetzen.

```text
N = 255 * B
raw = pack_MSB_first(first 8*N non-marker bits)
X = BLAKE3_XOF(header[9:27], N)
for i = 0 .. N-1:
    j = (i * s) mod N
    A[i] = raw[j] XOR X[j]
block = empty
for k = 0 .. B-1:
    word = RS_correct(A[255*k : 255*(k+1)], P)
    append word[0 : 255-P] to block
require BLAKE3(block)[0:16] == header[71:87]
```

---

## 05 / Datei und Verschlüsselung

Dateiname in UTF-8, 1–255 Bytes ohne Pfad oder Abschlussnull. Die Namen . und .. sowie Doppelpunkte, beide Schrägstriche und Steuerzeichen sind unzulässig. Leere Datei zulässig. Nur die angegebenen Flags akzeptieren. Standard 3, ohne Verschlüsselung 1.

```text
box = u16(n) || UTF8(name) || u64(size) || BLAKE3(file) || file
len(box) = 42 + n + size
flags = 0   box
flags = 1   Zstandard(box, level=19)
flags = 3   ciphertext || tag[16]   (XChaCha20-Poly1305, frame as input)
L = len(payload)
Argon2id v0x13: m=1048576 KiB, t=3, p=4
1 <= t <= 10, 1 <= p <= 16, 8*p <= m <= 4194304 KiB
```

Nur bei 3 zufälliges Salz und neue Nonce je Archiv verwenden, sonst [152,198) null. Passwort nicht leer, Leerzeichen erhalten, keine neue Zeile. Gespeicherte Parameter ohne zusätzliches Geheimnis oder Argon2-Zusatzdaten nutzen. H ist der korrigierte Kopf.

```text
K = Argon2id(UTF8(NFC(password)), H[152:168], m,t,p, v=19, out=32)
V = H[168:192]
AAD = H[0:7] || H[9:25] || H[152:198]
K2 = HChaCha20(K, V[0:16])
V2 = 00 00 00 00 || V[16:24]
frame = IETF_ChaCha20_Poly1305_open(K2, V2, payload, AAD)
```

Alternativ zu XChaCha direkt gilt obige Konstruktion. HChaCha20 liest Konstanten, Schlüssel und Nonce als 16 Little-Endian-Wörter. Nach 20 Runden ohne Addition des Anfangszustands Wörter 0–3 und 12–15 Little-Endian ausgeben. Bei falschem Tag vor dem Entpacken abbrechen.

---

## 06 / Einfach · Simple

Ecken und Kopf wie §2, Pixel × 25.4/600 in mm. Kopf[5:7] null, [7] ID, [8] 32, [87] Namenslänge 1–64, [88:152] UTF-8 rechts nullgefüllt, [152:198] null. Nutzdaten sind unveränderte Dateibytes, auch leer. Auffüllung, Reserve und Hashwerte wie §4.

| ID | m (mm) | W Bytes ohne XOR | H Datenzeilen | RS-Zeilen | C | B |
|---:|---:|---:|---:|---:|---:|---:|
| 5 | 0.5 | 32 | 256 | 37 | 8192 | 37 |
| 6 | 0.7 | 24 | 182 | 27 | 4368 | 20 |
| 7 | 1.0 | 16 | 126 | 20 | 2016 | 10 |

```text
C = W*H      B = ceil(C/223)    D = max(1,ceil(L/C))
L = len(file)    payload = file    header[39:71] = BLAKE3(file)
for c = 0 .. B-1:
    u = block[c:C:B]
    v = RS32(zeros(223-len(u)) || u)
    for j = 0 .. 31: parity[j*B+c] = v[223+j]
x(c) = 108 - (9*W+8)*m/2 + 9*c*m       c = W: XOR
y(r) = 35 + 1.5*r*m                    DATA
y(r) = 35 + 1.5*(H+r)*m + 4            RS
```

Daten und RS getrennt in W-Byte-Zeilen mit zusätzlichem XOR-Byte rechts aufteilen. Bei 0.7 mm die letzten acht RS-Plätze nullfüllen. Daten bleiben in Reihenfolge. Acht Quadrate pro Byte, höchstes Bit links, Abstand m. Skalen 2.5 mm außerhalb, Striche bei y+m/2.

XOR-Spalte zur Diagnose entfernen. Die ersten 32B Prüfbytes nach obiger Formel zuordnen, verkürzte Wörter korrigieren, Nullpräfix prüfen, Daten an ursprüngliche Positionen zurückschreiben. Blockhash prüfen.

Teilrettung nur separat mit Originalpositionen. JSON-Liste mit offset ab 0, len in Bytes, page ab 1, reason missing_page für Nullersatz oder uncorrectable für unsichere Bytes. Bei Hashfehler ohne lokalisierbaren Fehler ganzen Block markieren.

---

## 07 / Simple von Hand lesen

DATA nach Nummer lesen. PARITY und den unteren RS-Bereich zunächst überspringen. Je acht Zellen einschließlich weißer Felder zählen. Lücke auslassen und Gewichte schwarzer Zellen addieren.

```text
      128   64   32   16    8    4    2    1
       .    #    #    .    .    .    .    #    = 97 = 61 hex

     01       02       03       04 ... 16      XOR
 .##....# .##...#. .##...##   00 ... 00     .##.....
 01100001 01100010 01100011                  01100000
    61       62       63                     60  (hex)
     a        b        c
```

W=16, nach den drei Bytes folgen 13 Nullbytes. Hexadezimal gilt 61 XOR 62 XOR 63 = 60. Fehlt genau ein bekanntes Feld, XOR aller übrigen einschließlich Prüfbyte bilden. Mehrere Fehler können sich aufheben.

Nur L Datenbytes ohne XOR-Spalte übernehmen. Echte Endnullen behalten. L=3 ergibt abc ohne Zeilenumbruch, L=0 eine leere Datei. Gedruckte Länge und BLAKE3 auch bei beschädigtem Kopf zur Prüfung nutzen.

---

## 08 / Scan ausrichten

Graustufen 0–255. Wählen Sie T mit maximalem w0 w1 (u0−u1)² für Anteile w und Mittelwerte u unter und ab T. In Eckquadraten von 27% der kurzen Seite zusammenhängende dunkle Flächen mit acht Nachbarn suchen.

Erwartete Breite 165/4960 der kurzen Seite, Faktor 0.6–1.6, Seitenverhältnis 0.8–1.25. Füllung über 75% oder Ring 30–65% mit getrenntem Zentrum. Nächsten Kandidaten je Ecke wählen. Hochformat, volle Ecke oben links. Zentren bei Bedarf manuell setzen.

```text
x in {318.5, 4641.5}      y in {318.5, 6697.5}
q = g*x + h*y + 1
u = (a*x + b*y + c)/q     v = (d*x + e*y + f)/q
```

Zu jedem Sollpunkt den gemessenen Mittelpunkt (u,v) einsetzen, mit q multiplizieren und acht Gleichungen lösen. Bei (u−0.5,v−0.5) bilinear interpolieren. Kopfzellen am Mittelpunkt gerundeter Kanten und vier Diagonalen ±0.2 Zellbreiten mitteln. Unter T ist schwarz.

Den Maßstab auch bei abweichenden Bildmaßen anhand der Eckzentren korrigieren. Jeden Kopfstreifen getrennt in Sollpixeln prüfen. Mit (0,0) beginnen, dann die übrigen Paare unten bis zum ersten Erfolg von RS und CRC testen. Eine gültige Kopie genügt. Bei zwei gültigen Kopien müssen alle 202 Bytes übereinstimmen.

```text
dy = [0,-1,1,-2,2,-3,3,-6,6,-9,9]   dx = [0,-3,3,-6,6]
for y in dy: for x in dx: sample H0 or H1 at (X+x, Y+y)
```

Bei Simple (§9) pro Strich eine senkrechte Linie mit Gewicht max(0,128−Grauwert) abtasten. Versatz auf ±12 Sollpixel begrenzen, bei null beginnen und bei fehlendem Strich den letzten Wert behalten. Über die Tabellenbreite interpolieren.

---

## 09 / Verzerrungen ausgleichen

### Simple

Fünf Messpunkte wie §8. Striche 0.85 mm innerhalb beider Skalen im Bereich ±0.68m über den Dunkelschwerpunkt verfolgen. Verschiebung zur nächsten Zeile übernehmen und zwischen den Seiten interpolieren.

### Compact

Ganzzahlige Versätze um jeden Marker einschließlich Rand testen. Mittlere Helligkeit weißer minus schwarzer Zellen maximieren, Gleichstände mitteln. Versätze interpolieren. Bei Drift in senkrechten Streifen um Markerspalten je Pixelgrenze die Summe quadrierter Zeilendifferenzen E bilden.

```text
radius = max(9,2*m)
score = mean(white) - mean(black)
accept if score >= 70
span = max(32,floor(176/m))
n = gridHeightInCells    # transpose for X
r = max(4, floor(24/m))
z[k] = sum(E[k*m+j] * exp(2*pi*i*j/m) for j = 0 .. m-1)
phase[k] = arg(sum(z[t] for t in max(0,k-r) .. min(n-1,k+r)))
path = unwrap(phase) * m / (2*pi)
a = sort((markerShift - path[markerRow])/m)   # reliable only
q = a[floor(count(a)/2)]                     # if nonempty
path += m * sign(q) * floor(abs(q)+0.5)
X = 236+(c+0.5)*m+dx     Y = 472+(row+0.5)*m+dy
```

Phasen durch Vielfache von 2π stetig machen. Markerzentren bei Start+3 verankern. Zwischen Streifen linear interpolieren und für x transponieren. Vier Achsenproben pro Kreuz.

Streifen und Phasenfenster am Rasterrand abschneiden. Fehlen Anker, den Pfad des nächsten verankerten Streifens nutzen. Bei Blockfehler beide Achsen verfolgen und erneut prüfen. Bei Gleichstand die aufgerundete Mitte der ersten längsten Folge gleichwertiger Schwellen wählen.

```text
V = (2*center+4*meanCross(0.18*m))/6 - 0.42*(meanCross(0.85*m)-100)
V = floor(clamp(V,0,255))    # first 2040*B bits, excluding markers
T = 6..250,  1/3 <= count(V < T) / count(V) <= 2/3
minimize count(T-6 <= V < T+6)
if no candidate: T = 128     # bit = (V < T) everywhere
[0,0,60,255,255] -> 158     [0,0,127,128,255,255] -> 64
```

---

## 10 / Reed–Solomon-Korrektur

Bit k bezeichnet den Koeffizienten von x^k. Addition und Subtraktion sind XOR. Division durch b ungleich null durch Multiplikation mit b^254. Mindestens neun Bit verwenden.

```text
mul(a,b):
    v = 0
    while b > 0:
        if b AND 1: v = v XOR a
        b = b >> 1
        a = a << 1
        if a AND 256: a = a XOR 0x11D
    return v
```

Links mit Nullen auf 255 Bytes ergänzen. S[k] = Summe y[j] × (2^(254−j))^k für j=0…254, k=0…P−1 im Körper. Bei lauter Nullen Wort übernehmen, sonst wie folgt lösen.

```text
for e = 1 .. P/2:
    solve sum(c[t] * S[k+t], t=0..e-1) = S[k+e], k=0..e-1
    if singular: continue
    F(x) = x^e + sum(c[t] * x^t, t=0..e-1)
    J = [j for j=0..254 if F(2^(254-j)) == 0]
    if count(J) != e or J intersects implicit prefix: continue
    solve sum(delta[j] * (2^(254-j))^k, j in J) = S[k], k=0..e-1
    candidate = copy(y)
    for j in J: candidate[j] = y[j] XOR delta[j]
    if all P syndromes(candidate) are zero: return candidate
fail
```

Zeilen tauschen, durch ein von null verschiedenes Pivotelement teilen und skalierte Zeilen per XOR eliminieren. Ohne Pivot ist das System singulär. Auch bei verschwindenden Syndromen Hashwerte prüfen.

---

## 11 / Datei zusammensetzen

Unlesbare Scans protokollieren und weitere Kopien prüfen. Jeden bestätigten Index nur einmal zählen. Vorläufige Daten getrennt halten. Vor der Ausgabe die gesamte Nutzlast prüfen.

Je Index den bestätigten Block mit den wenigsten Korrekturen wählen. D verschiedene Blöcke genügen. Pro fehlendem Datenblock eine Reservezeile wählen. Zeilenoperationen auf alle C Bytes anwenden.

```text
U = missing data indices, sorted
I = any count(U) distinct usable recovery indices (i >= D)
A[i,j] = inverse(i XOR j)                          for i in I, j in U
rhs[i] = block[i] XOR sum(block[k] / (i XOR k) for known data k)
solve A * missing = rhs                            over GF(256)
```

Bei D=2, R=1 ergeben 61 und 62 hex den Wert 6B. Inverse von 02 und 03 sind 8E und F4. mul(03,6B XOR mul(61,8E)) = 62. Ohne Kopf gemeinsame Felder von einem gültigen Blatt übernehmen. In Compact fehlende Indizes in [25,27) testen. Simple nur bei eindeutig fehlendem Index zuordnen, sonst Drucknummer minus eins nutzen.

Daten in Reihenfolge verbinden. Ab L nur Nullen zulassen, abschneiden und BLAKE3 mit [39,71) vergleichen. Simple ist fertig. Bei 3 authentifizieren und entschlüsseln, bei 1 oder 3 genau einen zstd-Frame ohne Wörterbuch mit Fenster bis 128 MiB entpacken. Container, Länge, Dateihash und Grenze 1 GiB prüfen. Bei Restbytes oder Fehlern keine Datei ausgeben.

---

## 12 / Prüfwerte · Raster und RS

Hexzeilen ohne Leerraum verbinden. Einheitliche Eingaben für die Prüfwerte.

```text
name = 61   file = 61 62 63    ID = 00 01 ... 0f
Compact: m=5  module_id=3  P=32  B=526  C=117298
index=0   D=1   R=0   N=134130   s=82897
physical = BLAKE3(raw[0:N])
```

### A / Compact · flags = 0 · L = 46

```text
fileHash = 6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85
box = 00016100000000000000036437b3ac38465133ffb63b75273a8db548c558465d
      79db03fd359c6cd5bd9d85616263
header = 5042414b0101000320000102030405060708090a0b0c0d0e0f00000001000000
         0000000000002eb4c26d4534b6f5c6ac64d36a18c34cf4d047971fa5c18fa78e
         40bde2d3007693db6c06830c44faee3b108890f3737854000000000000000000
         0000000000000000000000000000000000000000000000000000000000000000
         0000000000000000000000000000000000000000000000000000000000000000
         0000000000000000000000000000000000000000000000000000000000000000
         0000000000007d75cbeb675e0b2fbce0d4124be58b5df52f01ead1d70d53e962
         e9c6843d3e30fbd66e02
mask[0:32] = 2ae069bc85c56f40814b9f55b0e011f39391541d294938db751742d52e8152f5
physical = 56a49e4ed79f9c8e1fb00f386900f4038aaf1bf673d2fb95a91c7137c7e516ee
```

### RS / P = 16, 32, 64

Datenbytes 0…254−P einschließlich. Erwartete Parität unten. An Positionen (37i+254) mod 255 für i=0…P/2−1 jeweils AD hex per XOR einfügen. Das Original muss vollständig wiederhergestellt werden.

```text
RS16 = 3d4a1daccc4a4caa43488e7b4f6559c4
RS32 = 41841183b11fdb537421939696cda70e1db5c86684af222564b89cc6069f172e
RS64 = 8c1be694d057757c84ad114737f11751d3d433c6e33e536ff7bbc6d136ae4bd0
       15626fbc94c52cc5abebe53fdcf0a24e22fa2387d87449c7bed4ceeb9c94c6f9
```

### D / Simple · D = 2, R = 1

Wie S mit 61, 2015 Nullen und 62. L=2017. Blatt 2 fehlt. Blatt 3 enthält 6B und 2015 Nullen. Nach §11 prüfen.

```text
pageHash    = 04f56603bc77e568c36e67c40d667c5d
payloadHash = 8770eb44626b763d78144f4f8312d1eb671f1d06b13d83075b134b16e93966db
```

---

## 13 / Prüfwerte · Nutzdaten

### B / Compact · flags = 1 · L = 55

Exakten Frame statt erneuter Kompression verwenden. Andere gültige Kodierungen sind möglich.

```text
frame = 28b52ffd202e71010000016100000000000000036437b3ac38465133ffb63b75
        273a8db548c558465d79db03fd359c6cd5bd9d85616263
payloadHash = 0f8b7643225ba9343976c375fa480ab15fecd53b7e178c38cd6d77447257f673
pageHash = b07d433991b0c0920fcb90e52df16031
CRC = 365e6cdb
physical = 3b50d619b864da73e2c681364ba6eb550fc937dc8186c60f02c08403e47e4a36
```

### C / Compact · flags = 3 · L = 71

Frame B mit AAD aus §5 verschlüsseln. Feste Werte nur für Tests. Das Tag ist enthalten. Ein geändertes Tag muss scheitern.

```text
password = 70 61 70 65 72 (paper)   salt = 10..1f   nonce = 20..37
Argon2id v19   m = 8192 KiB   t = 2   p = 1
key = 86dc06fe6b2d03e6e00bf5c6e276083d1dd2a41be02ba89c863cf2b96973daff
sealed = 2a2e8b1ca32e6bd20eb37f2d47688d6e61347e0e921dc1d4f06b0de56247860d
         0ea38c8bbcb718dfbd81b1b3519e53bd77c977924a5ef8115aa2001f902754d1
         f1efd1a2e4cfb7
payloadHash = 187408784a1264ece042676d55eca86b2958f983f2f577b555c443f833126ef8
pageHash = 67ac481e9cbf3184be06a68082c5fcb0
CRC = cb08261f
physical = 962269223bac9f2b0b0364ed56f7f751cfd08841f792bc40be01259c539dea05
```

### S / Simple · ID 7 · L = 3

Wie A, Modus 0, Namenslänge 1. S.hash sind die ersten 16 Hashbytes über 2016 Bytes. S.RS.hash umfasst 320 Prüfbytes ohne Zeilen-XOR.

```text
S.hash = 816b38115fdb257ef6e19945c045a6b1
S.CRC = 2016b6d5
S.RS[0:32] = 777384000000000000002f373f00000000000000fa1ab100000000000000379f
S.RS.hash = 9965d9ef4ddbf3f863eadea1fcb62c0331bc5ae5028e456f105c173573f97402
```

---

## 14 / Langzeitaufbewahrung

Alle 14 Abschnitte mit dem Archiv aufbewahren. Für eine Neuimplementierung auch die folgenden allgemeinen Standards und Bibliotheken offline sichern. Das PaperBak-Repository ist entbehrlich.

| § | PaperBak v1 |
|---|---|
| 3, 10 | CRC-32/ISO-HDLC, GF(256), Reed–Solomon |
| 4, 6 | BLAKE3-256, XOF, draft-aumasson-blake3-00 |
| 5, 6 | UTF-8 (RFC 3629), NFC (Unicode Standard Annex #15) |
| 5 | Zstandard (RFC 8878), Argon2id (RFC 9106) |
| 5 | XChaCha20-Poly1305, draft-irtf-cfrg-xchacha-03, RFC 8439 |

Bei Kopffehlern Ausrichtung, Beschnitt und Kontrast prüfen. Bei Blockfehlern Modul, Bitfolge und Marker prüfen. Bei Nutzdatenfehlern Kennung, Reihenfolge, Auffüllung und Reserve prüfen. Ohne gemeinsame Felder kann die Wiederherstellung scheitern.

Hashwerte belegen keinen Absender. Speicher begrenzen, sichere Namen und leere Ordner verwenden, keine Dateien ausführen oder überschreiben. Die Scanverfahren sind Empfehlungen.

> PaperBak v1 · 02 · CC0 1.0 Universal · §§1–14
