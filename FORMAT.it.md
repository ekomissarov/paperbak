# PaperBak v1 · Formato e ripristino

<!-- navigation -->

[English](FORMAT.en.md) · [Русский](FORMAT.md) · [Deutsch](FORMAT.de.md) · [Français](FORMAT.fr.md) · [Español](FORMAT.es.md) · [Português (Brasil)](FORMAT.pt-BR.md) · Italiano · [Polski](FORMAT.pl.md) · [Українська](FORMAT.uk.md) · [简体中文](FORMAT.zh-CN.md)

[PDF/A-2b](docs/recovery/PaperBak-v1.it.pdf) · [CC0 1.0](LICENSE-CC0)

> Traduzione automatica. In caso di dubbi, consulta la versione inglese. [English](FORMAT.en.md)

<!-- /navigation -->

Hai trovato un archivio cartaceo. Conserva anche i duplicati e i fogli PARITY o SKIP. Non scrivere sulla griglia.

1. Scansiona il foglio intero con i quattro angoli in scala di grigi ad almeno 600 dpi. Disattiva ritaglio, ridimensionamento, nitidezza e contrasto automatici. Conserva PNG o TIFF senza perdita e lavora su copie.

2. Raggruppa i fogli per identificatore e numero stampati. Conserva la password separatamente.

3. Per le righe numerate SIMPLE vedi §7. Una griglia fitta richiede un computer e gli algoritmi del §14.

| §§ | PaperBak v1 |
|---|---|
| 02 | Geometria del foglio |
| 03 | Intestazione binaria |
| 04 | Modalità Compatta |
| 05 | Contenitore e cifratura |
| 06 | Modalità Semplice |
| 07 | Lettura manuale |
| 08 | Allineamento della scansione |
| 09 | Correzione delle distorsioni |
| 10 | Correzione Reed–Solomon |
| 11 | Ricostruzione del file |
| 12 | Vettori di prova |
| 13 | Esempi di dati utili |
| 14 | Conservazione |

> Prova il ripristino dalla carta, confronta ogni byte e conserva una seconda copia digitale. La durata della carta non è garantita.

---

## 02 / Geometria del foglio

Interi senza segno big-endian, indici da zero, estremo superiore escluso. Hash binari. Origine in alto a sinistra, x verso destra e y verso il basso. Nero (#) = 1. Stampa in dimensioni reali.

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

Angolo superiore sinistro pieno, altri come in figura. Un byte per colonna in entrambe le intestazioni, bit più significativo in alto. Bordi arrotondati rispetto all’origine di ciascuna fascia su entrambi gli assi. Nessuna maschera o permutazione.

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

Solo in modalità Compatta inserisci un marcatore 7×7 a ogni incrocio delle posizioni iniziali. Solo le celle con max(|x−3|,|y−3|)=2 sono bianche. Salta i marcatori e percorri le righe da sinistra a destra e dall’alto in basso, bit più significativo per primo. Ignora le didascalie.

---

## 03 / Intestazione binaria

| Offset | Byte | Valore |
|---:|---:|---|
| 0 | 4 | ASCII PBAK |
| 4 | 1 | Versione 1 |
| 5 | 1 | Modalità 1 |
| 6 | 1 | flags ∈ {0, 1, 3} |
| 7 | 1 | Modulo ID, valore 1 riservato |
| 8 | 1 | P |
| 9 | 16 | Identificatore di file |
| 25 | 2 | Indice del blocco in [0,D+R) |
| 27 | 2 | D |
| 29 | 2 | Numero di fogli di recupero R |
| 31 | 8 | L |
| 39 | 32 | BLAKE3-256 dei dati utili senza riempimento |
| 71 | 16 | Primi 16 byte dell’hash BLAKE3 del blocco completato a C byte |
| 87 | 65 | Zeri, riservati al nome del file in modalità simple |
| 152 | 16 | Salt di Argon2id |
| 168 | 24 | XChaCha20-Poly1305 nonce |
| 192 | 4 | Memoria m in KiB |
| 196 | 1 | Numero di passaggi t |
| 197 | 1 | Parallelismo p |
| 198 | 4 | CRC-32/ISO-HDLC [0,198) · ASCII 123456789 → CBF43926 |
| 202 | 32 | Parità Reed–Solomon dei primi 202 byte |

Anteponi 21 zeri a ogni fascia di 234 byte. Correggi RS(255,223) secondo §10. Verifica gli zeri e togli prefisso e parità. Controlla il CRC riflesso dei primi 198 byte. Basta una copia valida, due valide devono coincidere.

I campi comuni devono coincidere. Indici inferiori a D indicano dati, gli altri recupero. Numero stampato = indice + 1. Ammetti solo le modalità 1 e 0 (§6) e gli ID indicati. Controlla le dimensioni prima di allocare memoria.

```text
CRC-32/ISO-HDLC   init=xorout=FFFFFFFF   reflected=EDB88320
mode 1: L >= {0:43, 1:1, 3:17}[flags]
common = H[0:25] || H[27:71] || H[87:198]
```

---

## 04 / Modalità Compatta

P=16/32/64 per correzione bassa/media/alta. C=B×(255−P) byte. D=ceil(L/C), 1≤D≤D+R≤255. Completa l’ultimo blocco con zeri a destra. Identificatore casuale di 16 byte per archivio. Di norma 5 punti, P=32 e R=1 per D≥2, altrimenti 0.

| Punti m | ID | Griglia | B | Bassa | Media | Alta |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

In ogni posizione del blocco di recupero i=D…D+R−1 somma data[j]/(i XOR j) per j=0…D−1 nel campo del §10. Dividi ogni blocco in B parti di 255−P byte. Coefficiente principale per primo. Accoda P byte del resto a ciascuna parte e concatena le parole in A.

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

Usa 64 bit e BLAKE3 senza chiave. I bit residui mantengono la maschera, che non garantisce segretezza. Leggi da (7,0). Se fallisce ripeti la scansione o sostituisci il blocco.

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

## 05 / Contenitore e cifratura

Nome UTF-8 di 1–255 byte senza percorso né zero finale. Rifiuta i nomi . e .., barre normali e inverse, due punti e caratteri di controllo. File vuoto ammesso. Solo i flag seguenti sono validi, 3 predefinito e 1 senza cifratura.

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

Per 3 genera salt e nonce casuali per archivio. Altrimenti azzera [152,198). Password non vuota, conserva gli spazi senza aggiungere ritorni a capo. Usa i parametri registrati senza segreto aggiuntivo né dati associati per Argon2. H indica l’intestazione corretta.

```text
K = Argon2id(UTF8(NFC(password)), H[152:168], m,t,p, v=19, out=32)
V = H[168:192]
AAD = H[0:7] || H[9:25] || H[152:198]
K2 = HChaCha20(K, V[0:16])
V2 = 00 00 00 00 || V[16:24]
frame = IETF_ChaCha20_Poly1305_open(K2, V2, payload, AAD)
```

Usa XChaCha direttamente o lo schema equivalente sopra. HChaCha20 legge costanti, chiave e nonce come 16 parole little-endian. Dopo 20 round senza sommare lo stato iniziale emetti le parole 0–3 e 12–15 in little-endian. Se il tag non è valido fermati prima della decompressione.

---

## 06 / Modalità Semplice

Angoli e intestazione come in §2, pixel × 25.4/600 in mm. [5:7] zero, [7] ID, [8] 32, [87] lunghezza del nome 1–64, [88:152] nome UTF-8 con zeri a destra, [152:198] zero. I dati utili sono il file originale anche vuoto. Riempimento, riserva e hash come in §4.

| ID | m (mm) | W byte escluso XOR | H righe dati | Righe RS | C | B |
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

Dati e RS in righe separate di W byte più il loro XOR a destra. A 0.7 mm completa gli ultimi otto posti RS con zeri. Dati in ordine originale. Otto celle per byte, bit alto a sinistra, intervallo m. Scale a 2.5 mm all’esterno, tacche a y+m/2.

Togli la colonna XOR diagnostica. Distribuisci i primi 32B byte di parità secondo la formula. Correggi le parole abbreviate, verifica gli zeri impliciti, ricolloca i dati e controlla l’hash del blocco.

Nel recupero parziale conserva le posizioni. Elenco JSON con offset da 0, len in byte, page da 1 e reason missing_page per zeri sostitutivi o uncorrectable per byte dubbi. Se fallisce solo l’hash segnala tutto il blocco.

---

## 07 / Lettura manuale

Leggi DATA in ordine. Salta PARITY e la zona RS inferiore. Conta otto celle incluse le bianche, salta lo spazio e somma i pesi delle nere.

```text
      128   64   32   16    8    4    2    1
       .    #    #    .    .    .    .    #    = 97 = 61 hex

     01       02       03       04 ... 16      XOR
 .##....# .##...#. .##...##   00 ... 00     .##.....
 01100001 01100010 01100011                  01100000
    61       62       63                     60  (hex)
     a        b        c
```

W=16 lascia 13 zeri dopo i tre byte. In esadecimale 61 XOR 62 XOR 63 = 60. Per una sola posizione nota illeggibile calcola XOR delle altre con il controllo. Più errori possono annullarsi.

Tieni L byte senza la colonna XOR e conserva gli zeri finali reali. L=3 dà abc senza ritorno a capo, L=0 un file vuoto. Senza intestazione usa dimensione e BLAKE3 stampati.

---

## 08 / Allineamento della scansione

Su grigi 0–255 scegli T che massimizza w0 w1 (u0−u1)² per proporzioni w e medie u delle classi. Cerca componenti scure a otto vicini negli angoli su un lato pari al 27% del lato corto.

Lato atteso 165/4960 del lato corto, fattore 0.6–1.6, rapporto 0.8–1.25. Riempimento oltre 75% o anello 30–65% con centro separato. Scegli il candidato più vicino all’angolo. Foglio verticale, quadrato pieno in alto a sinistra. Se necessario indica i centri a mano.

```text
x in {318.5, 4641.5}      y in {318.5, 6697.5}
q = g*x + h*y + 1
u = (a*x + b*y + c)/q     v = (d*x + e*y + f)/q
```

Abbina centri nominali e misurati (u,v), moltiplica per q e risolvi otto equazioni. Interpola bilinearmente in (u−0.5,v−0.5). Nell’intestazione media il centro tra bordi arrotondati e quattro diagonali a ±0.2 celle. Sotto T leggi 1.

Correggi la scala usando i centri dei riferimenti angolari anche se le dimensioni variano. Cerca ogni intestazione separatamente in pixel nominali. Prova (0,0), poi le altre coppie fino al primo esito positivo di RS e CRC. Basta una copia valida. Se entrambe sono valide, i 202 byte devono coincidere.

```text
dy = [0,-1,1,-2,2,-3,3,-6,6,-9,9]   dx = [0,-3,3,-6,6]
for y in dy: for x in dx: sample H0 or H1 at (X+x, Y+y)
```

In Simple (§9) campiona una verticale per tacca con peso max(0,128−grigio). Limita lo spostamento a ±12 pixel nominali. Parti da zero e mantieni il valore precedente se manca la tacca. Interpola lungo la larghezza della tabella.

---

## 09 / Correzione delle distorsioni

### Simple

Usa cinque campioni come in §8. Segui il baricentro scuro delle tacche a 0.85 mm verso l’interno in ±0.68m. Riporta lo scarto alla riga successiva e interpola tra i lati.

### Compact

Prova scarti interi attorno ai marcatori con margine esterno. Massimizza la media bianca meno quella nera e media gli ex aequo. Interpola gli scarti affidabili. Se persiste la deriva, per strisce verticali centrate sui marcatori calcola E a ogni bordo di pixel sommando i quadrati delle differenze fra righe adiacenti.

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

Rendi continua la fase con multipli di 2π. Ancora ai centri (inizio+3). Interpola tra strisce e trasponi per x. Media quattro punti a croce.

Limita le strisce e le finestre di fase alla griglia. Senza riferimenti usa il percorso della striscia più vicina con riferimenti. Se il blocco fallisce, segui entrambi gli assi e ripeti la verifica. A parità di minimo scegli il centro arrotondato per eccesso della prima sequenza consecutiva più lunga.

```text
V = (2*center+4*meanCross(0.18*m))/6 - 0.42*(meanCross(0.85*m)-100)
V = floor(clamp(V,0,255))    # first 2040*B bits, excluding markers
T = 6..250,  1/3 <= count(V < T) / count(V) <= 2/3
minimize count(T-6 <= V < T+6)
if no candidate: T = 128     # bit = (V < T) everywhere
[0,0,60,255,255] -> 158     [0,0,127,128,255,255] -> 64
```

---

## 10 / Correzione Reed–Solomon

Bit k = coefficiente di x^k. Somma e sottrazione tramite XOR. Dividere per b diverso da zero equivale a moltiplicare per b^254. Usa almeno nove bit.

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

Anteponi zeri fino a 255 byte. Per k=0…P−1 calcola S[k]=Σ y[j] × (2^(254−j))^k per j=0…254 nel campo. Se tutti sono nulli accetta la parola.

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

Scambia righe per ottenere un pivot non nullo. Dividi la riga per il pivot ed elimina tramite XOR di righe moltiplicate. Senza pivot il sistema è singolare. Verifica sempre gli hash.

---

## 11 / Ricostruzione del file

Registra le scansioni illeggibili e prosegui con le altre copie. Conta ogni indice verificato una sola volta. Separa i dati provvisori. Verifica l’intero carico utile prima di consegnare il file.

Per indice scegli il blocco verificato con meno correzioni. Bastano D blocchi distinti. Seleziona una riga di parità per blocco assente e opera sui C byte.

```text
U = missing data indices, sorted
I = any count(U) distinct usable recovery indices (i >= D)
A[i,j] = inverse(i XOR j)                          for i in I, j in U
rhs[i] = block[i] XOR sum(block[k] / (i XOR k) for known data k)
solve A * missing = rhs                            over GF(256)
```

D=2, R=1, 61 e 62 danno 6B. Inversi di 02 e 03 in hex, 8E e F4. mul(03,6B XOR mul(61,8E))=62. Senza intestazione copia i campi comuni da una valida. In Compatta prova gli indici mancanti in [25,27). In Semplice abbina automaticamente solo un foglio ignoto a un solo indice libero, altrimenti usa il numero stampato meno uno.

Concatena i dati in ordine, verifica gli zeri da L, tronca a L e confronta BLAKE3 con [39,71). Semplice termina qui. Per 3 autentica e decifra. Per 1 o 3 decomprimi un solo frame zstd senza dizionario, finestra massima 128 MiB. Controlla contenitore, dimensione, limite di 1 GiB e hash. Non consegnare file con errori o byte residui.

---

## 12 / Vettori di prova

Unisci le righe esadecimali senza spazi. Parametri comuni delle prove.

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

Dati da 0 a 254−P inclusi. Parità prevista sotto. Applica XOR AD hex in (37i+254) mod 255 per i=0…P/2−1. Recupera la parola originale.

```text
RS16 = 3d4a1daccc4a4caa43488e7b4f6559c4
RS32 = 41841183b11fdb537421939696cda70e1db5c86684af222564b89cc6069f172e
RS64 = 8c1be694d057757c84ad114737f11751d3d433c6e33e536ff7bbc6d136ae4bd0
       15626fbc94c52cc5abebe53fdcf0a24e22fa2387d87449c7bed4ceeb9c94c6f9
```

### D / Simple · D = 2, R = 1

Come S con 61, 2015 zeri e 62. L=2017. Togli il foglio 2. Il terzo contiene 6B e 2015 zeri. Verifica secondo §11.

```text
pageHash    = 04f56603bc77e568c36e67c40d667c5d
payloadHash = 8770eb44626b763d78144f4f8312d1eb671f1d06b13d83075b134b16e93966db
```

---

## 13 / Esempi di dati utili

### B / Compact · flags = 1 · L = 55

Usa esattamente questo frame. Altri compressori possono produrre frame validi diversi.

```text
frame = 28b52ffd202e71010000016100000000000000036437b3ac38465133ffb63b75
        273a8db548c558465d79db03fd359c6cd5bd9d85616263
payloadHash = 0f8b7643225ba9343976c375fa480ab15fecd53b7e178c38cd6d77447257f673
pageHash = b07d433991b0c0920fcb90e52df16031
CRC = 365e6cdb
physical = 3b50d619b864da73e2c681364ba6eb550fc937dc8186c60f02c08403e47e4a36
```

### C / Compact · flags = 3 · L = 71

Cifra B con AAD del §5. Valori fissi solo per prove. Il risultato include il tag, la cui modifica deve causare il rifiuto.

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

Come A, modalità 0, nome lungo 1 byte. S.hash contiene i primi 16 byte dell’hash del blocco di 2016 byte. S.RS.hash copre 320 byte senza XOR di riga.

```text
S.hash = 816b38115fdb257ef6e19945c045a6b1
S.CRC = 2016b6d5
S.RS[0:32] = 777384000000000000002f373f00000000000000fa1ab100000000000000379f
S.RS.hash = 9965d9ef4ddbf3f863eadea1fcb62c0331bc5ae5028e456f105c173573f97402
```

---

## 14 / Conservazione

Conserva le 14 sezioni e copie locali delle specifiche e librerie seguenti per implementare gli algoritmi senza il repository PaperBak.

| § | PaperBak v1 |
|---|---|
| 3, 10 | CRC-32/ISO-HDLC, GF(256), Reed–Solomon |
| 4, 6 | BLAKE3-256, XOF, draft-aumasson-blake3-00 |
| 5, 6 | UTF-8 (RFC 3629), NFC (Unicode Standard Annex #15) |
| 5 | Zstandard (RFC 8878), Argon2id (RFC 9106) |
| 5 | XChaCha20-Poly1305, draft-irtf-cfrg-xchacha-03, RFC 8439 |

Per errori di intestazione controlla orientamento, ritaglio e contrasto. Per i blocchi controlla modulo, bit e marcatori. Per i dati controlla identificatore, ordine, riempimento e parità. La perdita dei campi comuni può impedire il recupero.

L’hash non identifica il mittente. Limita la memoria, usa una cartella vuota e un nome sicuro. Non eseguire né sovrascrivere file. La procedura di scansione è indicativa.

> PaperBak v1 · 02 · CC0 1.0 Universal · §§1–14
