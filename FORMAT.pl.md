# PaperBak v1 · Format i odzyskiwanie plików

<!-- navigation -->

[English](FORMAT.en.md) · [Русский](FORMAT.md) · [Deutsch](FORMAT.de.md) · [Français](FORMAT.fr.md) · [Español](FORMAT.es.md) · [Português (Brasil)](FORMAT.pt-BR.md) · [Italiano](FORMAT.it.md) · Polski · [Українська](FORMAT.uk.md) · [简体中文](FORMAT.zh-CN.md)

[PDF/A-2b](docs/recovery/PaperBak-v1.pl.pdf) · [CC0 1.0](LICENSE-CC0)

> Tłumaczenie automatyczne. W razie wątpliwości sprawdź wersję angielską. [English](FORMAT.en.md)

<!-- /navigation -->

To papierowe archiwum pliku. Zachowaj wszystkie arkusze, w tym kopie i strony PARITY lub SKIP. Nie pisz na siatce.

1. Skanuj cały arkusz z czterema narożnikami w skali szarości przy co najmniej 600 dpi. Wyłącz kadrowanie, skalowanie, wyostrzanie i automatyczny kontrast. Zachowaj bezstratne pliki PNG lub TIFF i pracuj na kopiach.

2. Grupuj arkusze według wydrukowanego identyfikatora i numeru. Hasło przechowuj oddzielnie.

3. Numerowane wiersze SIMPLE odczytasz według §7. Gęsta siatka wymaga komputera i algorytmów z §14.

| §§ | PaperBak v1 |
|---|---|
| 02 | Geometria arkusza |
| 03 | Nagłówek binarny |
| 04 | Tryb kompaktowy |
| 05 | Kontener i szyfrowanie |
| 06 | Tryb prosty |
| 07 | Odczyt ręczny |
| 08 | Wyrównanie skanu |
| 09 | Korekcja zniekształceń |
| 10 | Korekcja Reeda–Solomona |
| 11 | Odtwarzanie pliku |
| 12 | Wektory testowe |
| 13 | Przykłady danych |
| 14 | Przechowywanie |

> Sprawdź odczyt z papieru, porównaj każdy bajt i zachowaj osobną kopię cyfrową. Trwałość papieru nie jest gwarantowana.

---

## 02 / Geometria arkusza

Liczby całkowite bez znaku, big-endian. Indeksy od zera, górna granica przedziału wyłączona. Skróty binarne. Początek w lewym górnym rogu, x w prawo, y w dół. Czerń (#) = 1. Drukuj w skali rzeczywistej.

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

Lewy górny kwadrat pełny, pozostałe jak na rysunku. Jeden bajt na kolumnę obu nagłówków, najstarszy bit u góry. Zaokrąglone granice względem początku paska na obu osiach. Bez maski i przestawiania.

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

Tylko w trybie kompaktowym na przecięciu pozycji początkowych umieść znaczniki 7×7. Białe są tylko pola spełniające max(|x−3|,|y−3|)=2. Pomijaj znaczniki, czytaj wierszami od lewej do prawej i od góry, najstarszy bit pierwszy. Pomiń podpisy.

---

## 03 / Nagłówek binarny

| Przesunięcie | Bajty | Wartość |
|---:|---:|---|
| 0 | 4 | ASCII PBAK |
| 4 | 1 | Wersja 1 |
| 5 | 1 | Tryb 1 |
| 6 | 1 | flags ∈ {0, 1, 3} |
| 7 | 1 | Moduł ID, wartość zastrzeżona 1 |
| 8 | 1 | P |
| 9 | 16 | Identyfikator pliku |
| 25 | 2 | Indeks bloku w [0,D+R) |
| 27 | 2 | D |
| 29 | 2 | Liczba arkuszy odzyskiwania R |
| 31 | 8 | L |
| 39 | 32 | BLAKE3-256 danych bez dopełnienia |
| 71 | 16 | Pierwsze 16 bajtów skrótu BLAKE3 bloku dopełnionego do C bajtów |
| 87 | 65 | Zera, miejsce na pola nazwy pliku w trybie simple |
| 152 | 16 | Sól Argon2id |
| 168 | 24 | XChaCha20-Poly1305 nonce |
| 192 | 4 | Pamięć m w KiB |
| 196 | 1 | Liczba przebiegów t |
| 197 | 1 | Równoległość p |
| 198 | 4 | CRC-32/ISO-HDLC [0,198) · ASCII 123456789 → CBF43926 |
| 202 | 32 | Bajty parzystości Reed–Solomon dla pierwszych 202 bajtów |

Przed każdym paskiem 234 bajtów dodaj 21 zer. Popraw RS(255,223) według §10. Sprawdź zera, usuń prefiks i parzystość. Sprawdź odwrócony CRC pierwszych 198 bajtów. Wystarczy jedna poprawna kopia, dwie poprawne muszą być zgodne.

Wspólne pola poniżej muszą być identyczne. Indeksy poniżej D oznaczają dane, reszta to zapas. Numer na papierze = indeks + 1. Tylko tryby 1 i 0 (§6) i wskazane ID są dozwolone. Sprawdź rozmiary przed przydzieleniem pamięci.

```text
CRC-32/ISO-HDLC   init=xorout=FFFFFFFF   reflected=EDB88320
mode 1: L >= {0:43, 1:1, 3:17}[flags]
common = H[0:25] || H[27:71] || H[87:198]
```

---

## 04 / Tryb kompaktowy

P=16/32/64 dla niskiej, średniej i wysokiej korekcji. C=B×(255−P) bajtów. D=ceil(L/C), 1≤D≤D+R≤255. Dopełnij ostatni blok zerami z prawej. Losowy identyfikator 16 bajtów na archiwum. Domyślnie 5 punktów, P=32 i R=1 dla D≥2, inaczej 0.

| Punkty m | ID | Siatka | B | Niska | Średnia | Wysoka |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

Na każdej pozycji bloku zapasowego i=D…D+R−1 zsumuj data[j]/(i XOR j) dla j=0…D−1 w ciele z §10. Podziel blok na B części po 255−P bajtów. Najpierw współczynnik najwyższej potęgi. Dopisz P bajtów reszty do każdej części i połącz słowa w A.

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

Użyj 64 bitów i BLAKE3 bez klucza. Pozostałe bity zachowują maskę, która nie zapewnia poufności. Czytaj od (7,0). Przy błędzie powtórz skan lub zastąp blok.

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

## 05 / Kontener i szyfrowanie

Nazwa UTF-8 o długości 1–255 bajtów bez ścieżki i końcowego zera. Odrzuć nazwy . i .., oba ukośniki, dwukropek i znaki sterujące. Plik może być pusty. Dozwolone tylko poniższe flagi, domyślnie 3, bez szyfrowania 1.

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

Dla 3 wylosuj sól i nonce dla każdego archiwum. W innych przypadkach wyzeruj [152,198). Hasło niepuste, zachowaj spacje, bez dodawania nowej linii. Użyj zapisanych parametrów bez dodatkowego sekretu i danych powiązanych Argon2. H oznacza poprawiony nagłówek.

```text
K = Argon2id(UTF8(NFC(password)), H[152:168], m,t,p, v=19, out=32)
V = H[168:192]
AAD = H[0:7] || H[9:25] || H[152:198]
K2 = HChaCha20(K, V[0:16])
V2 = 00 00 00 00 || V[16:24]
frame = IETF_ChaCha20_Poly1305_open(K2, V2, payload, AAD)
```

Użyj XChaCha lub powyższej równoważnej konstrukcji. HChaCha20 czyta stałe, klucz i nonce jako 16 słów little-endian. Po 20 rundach bez dodania stanu początkowego zapisz słowa 0–3 i 12–15 w little-endian. Przy błędnym znaczniku uwierzytelnienia przerwij przed dekompresją.

---

## 06 / Tryb prosty

Narożniki i nagłówek według §2, piksele × 25.4/600 w mm. [5:7] zero, [7] ID, [8] 32, [87] długość nazwy 1–64, [88:152] nazwa UTF-8 z zerami po prawej, [152:198] zero. Dane to oryginalny plik, nawet pusty. Dopełnienie, zapas i skróty według §4.

| ID | m (mm) | W bajtów bez XOR | H wierszy danych | Wiersze RS | C | B |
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

Dane i RS w osobnych wierszach po W bajtów i ich XOR po prawej. Przy 0.7 mm wypełnij ostatnie osiem miejsc RS zerami. Dane w pierwotnej kolejności. Osiem pól na bajt, najstarszy bit z lewej, odstęp m. Skale 2.5 mm na zewnątrz, kreski na y+m/2.

Usuń kolumnę diagnostyczną XOR. Przypisz pierwsze 32B bajtów parzystości według wzoru. Popraw skrócone słowa, sprawdź niejawne zera, przywróć pierwotne pozycje i sprawdź skrót bloku.

Przy częściowym odzysku zachowaj pozycje. Tablica JSON z offset od 0, len w bajtach, page od 1 i reason missing_page dla zer zastępujących braki lub uncorrectable dla niepewnych bajtów. Gdy zawodzi tylko skrót, oznacz cały blok.

---

## 07 / Odczyt ręczny

Czytaj DATA według numerów. Pomiń PARITY i dolną część RS. Policz osiem pól wraz z białymi, pomiń odstęp i zsumuj wagi czarnych pól.

```text
      128   64   32   16    8    4    2    1
       .    #    #    .    .    .    .    #    = 97 = 61 hex

     01       02       03       04 ... 16      XOR
 .##....# .##...#. .##...##   00 ... 00     .##.....
 01100001 01100010 01100011                  01100000
    61       62       63                     60  (hex)
     a        b        c
```

Dla W=16 po trzech bajtach jest 13 zer. Szesnastkowo 61 XOR 62 XOR 63 = 60. Gdy brakuje jednej znanej pozycji, oblicz XOR pozostałych wraz z kontrolą. Wiele błędów może się znieść.

Zachowaj L bajtów bez kolumny XOR, w tym prawdziwe zera końcowe. L=3 daje abc bez nowej linii, L=0 pusty plik. Bez nagłówka użyj wydrukowanej długości i BLAKE3.

---

## 08 / Wyrównanie skanu

W skali 0–255 dobierz T maksymalizujące w0 w1 (u0−u1)² dla udziałów w i średnich u obu klas. Szukaj ciemnych obszarów o ośmiospójnym sąsiedztwie w narożnikach o boku 27% krótszego wymiaru.

Oczekiwany bok 165/4960 krótszego wymiaru, skala 0.6–1.6, proporcje 0.8–1.25. Wypełnienie ponad 75% lub pierścień 30–65% z osobnym środkiem. Wybierz najbliższy narożnika. Ustaw pionowo, pełny kwadrat u góry po lewej. Możesz wskazać środki ręcznie.

```text
x in {318.5, 4641.5}      y in {318.5, 6697.5}
q = g*x + h*y + 1
u = (a*x + b*y + c)/q     v = (d*x + e*y + f)/q
```

Przypisz środkom nominalnym zmierzone (u,v), pomnóż przez q i rozwiąż osiem równań. Interpoluj dwuliniowo w (u−0.5,v−0.5). Dla nagłówka uśrednij środek zaokrąglonych granic i cztery punkty po przekątnych ±0.2 pola. Poniżej T odczytaj 1.

Skoryguj skalę według środków znaczników narożnych, nawet gdy wymiary obrazu się różnią. Szukaj każdego nagłówka osobno w pikselach nominalnych. Zacznij od (0,0) i sprawdzaj kolejne pary aż do pomyślnej weryfikacji RS i CRC. Wystarczy jedna poprawna kopia. W dwóch poprawnych kopiach muszą się zgadzać wszystkie 202 bajty.

```text
dy = [0,-1,1,-2,2,-3,3,-6,6,-9,9]   dx = [0,-3,3,-6,6]
for y in dy: for x in dx: sample H0 or H1 at (X+x, Y+y)
```

W trybie Simple (§9) próbkuj pionową linię przez każdą kreskę z wagą max(0,128−jasność). Ogranicz przesunięcie do ±12 pikseli nominalnych. Zacznij od zera. Gdy brakuje kreski, zachowaj poprzednią wartość. Interpoluj na szerokości tabeli.

---

## 09 / Korekcja zniekształceń

### Simple

Próbkuj pięć punktów według §8. Śledź środek ciężkości ciemnych kresek 0.85 mm do wewnątrz w zakresie ±0.68m. Przenieś przesunięcie na kolejny wiersz i interpoluj między bokami.

### Compact

Testuj całkowite przesunięcia przy znacznikach z zapasem poza siatką. Maksymalizuj różnicę średnich bieli i czerni, uśrednij remisy. Interpoluj pewne przesunięcia. Przy dryfie w pionowych pasach wokół znaczników oblicz E na każdej granicy pikseli jako sumę kwadratów różnic sąsiednich wierszy.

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

Zachowaj ciągłość fazy przez wielokrotności 2π. Dopasuj do środków (początek+3). Interpoluj między pasami i transponuj dla x. Uśrednij cztery punkty na krzyżu.

Przytnij pasy i okna fazy do siatki. Przy braku znaczników użyj ścieżki najbliższego pasa ze znacznikami. Po błędzie bloku śledź obie osie i ponów kontrolę. Przy równych minimach wybierz zaokrąglony w górę środek pierwszego najdłuższego ciągu kolejnych minimów.

```text
V = (2*center+4*meanCross(0.18*m))/6 - 0.42*(meanCross(0.85*m)-100)
V = floor(clamp(V,0,255))    # first 2040*B bits, excluding markers
T = 6..250,  1/3 <= count(V < T) / count(V) <= 2/3
minimize count(T-6 <= V < T+6)
if no candidate: T = 128     # bit = (V < T) everywhere
[0,0,60,255,255] -> 158     [0,0,127,128,255,255] -> 64
```

---

## 10 / Korekcja Reeda–Solomona

Bit k oznacza współczynnik x^k. Dodawanie i odejmowanie przez XOR. Dzielenie przez niezerowe b to mnożenie przez b^254. Użyj co najmniej dziewięciu bitów.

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

Dopełnij z lewej zerami do 255 bajtów. Dla k=0…P−1 oblicz S[k]=Σ y[j] × (2^(254−j))^k po j=0…254 w ciele. Jeśli wszystkie syndromy są zerowe, przyjmij słowo.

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

Zamień wiersze, aby uzyskać niezerowy element główny. Podziel przez niego wiersz i eliminuj przez XOR przeskalowanych wierszy. Brak elementu oznacza układ osobliwy. Zawsze sprawdzaj skróty.

---

## 11 / Odtwarzanie pliku

Odnotuj nieczytelny skan i sprawdź pozostałe kopie. Każdy zweryfikowany indeks licz tylko raz. Oddziel dane tymczasowe. Przed wydaniem pliku sprawdź całą zawartość ładunku.

Dla każdego indeksu wybierz sprawdzony blok z najmniejszą liczbą poprawek. Wystarczy D różnych bloków. Na każdy brak weź jeden wiersz zapasowy i wykonuj operacje na C bajtach.

```text
U = missing data indices, sorted
I = any count(U) distinct usable recovery indices (i >= D)
A[i,j] = inverse(i XOR j)                          for i in I, j in U
rhs[i] = block[i] XOR sum(block[k] / (i XOR k) for known data k)
solve A * missing = rhs                            over GF(256)
```

D=2, R=1, bajty 61 i 62 dają 6B. Odwrotności 02 i 03 w hex to 8E i F4. mul(03,6B XOR mul(61,8E))=62. Przy braku nagłówka użyj wspólnych pól z innego poprawnego. W trybie kompaktowym próbuj brakujących indeksów w [25,27). W prostym automatycznie przypisz tylko jeden nieznany arkusz do jednego wolnego indeksu, inaczej użyj numeru z wydruku minus jeden.

Połącz dane w kolejności, sprawdź zera od L, przytnij do L i porównaj BLAKE3 z [39,71). Tryb prosty kończy się tutaj. Dla 3 uwierzytelnij i odszyfruj. Dla 1 lub 3 rozpakuj jedną ramkę zstd bez słownika z oknem do 128 MiB. Sprawdź kontener, rozmiar, limit 1 GiB i skrót. Przy błędach lub nadmiarowych bajtach nie wydawaj pliku.

---

## 12 / Wektory testowe

Połącz wiersze szesnastkowe bez spacji. Wspólne parametry testów poniżej.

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

Dane od 0 do 254−P włącznie. Oczekiwana parzystość poniżej. Zastosuj XOR AD hex na pozycjach (37i+254) mod 255 dla i=0…P/2−1. Odzyskaj pierwotne słowo.

```text
RS16 = 3d4a1daccc4a4caa43488e7b4f6559c4
RS32 = 41841183b11fdb537421939696cda70e1db5c86684af222564b89cc6069f172e
RS64 = 8c1be694d057757c84ad114737f11751d3d433c6e33e536ff7bbc6d136ae4bd0
       15626fbc94c52cc5abebe53fdcf0a24e22fa2387d87449c7bed4ceeb9c94c6f9
```

### D / Simple · D = 2, R = 1

Jak S z 61, 2015 zerami i 62. L=2017. Usuń arkusz 2. Trzeci zawiera 6B i 2015 zer. Sprawdź według §11.

```text
pageHash    = 04f56603bc77e568c36e67c40d667c5d
payloadHash = 8770eb44626b763d78144f4f8312d1eb671f1d06b13d83075b134b16e93966db
```

---

## 13 / Przykłady danych

### B / Compact · flags = 1 · L = 55

Użyj dokładnie tej ramki. Inne kompresory mogą dać inne poprawne ramki.

```text
frame = 28b52ffd202e71010000016100000000000000036437b3ac38465133ffb63b75
        273a8db548c558465d79db03fd359c6cd5bd9d85616263
payloadHash = 0f8b7643225ba9343976c375fa480ab15fecd53b7e178c38cd6d77447257f673
pageHash = b07d433991b0c0920fcb90e52df16031
CRC = 365e6cdb
physical = 3b50d619b864da73e2c681364ba6eb550fc937dc8186c60f02c08403e47e4a36
```

### C / Compact · flags = 3 · L = 71

Zaszyfruj B z AAD z §5. Stałe wartości tylko do testów. Wynik zawiera znacznik, którego zmiana musi spowodować odrzucenie.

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

Jak A, tryb 0, długość nazwy 1. S.hash to pierwsze 16 bajtów skrótu bloku 2016 bajtów. S.RS.hash obejmuje 320 bajtów bez XOR wierszy.

```text
S.hash = 816b38115fdb257ef6e19945c045a6b1
S.CRC = 2016b6d5
S.RS[0:32] = 777384000000000000002f373f00000000000000fa1ab100000000000000379f
S.RS.hash = 9965d9ef4ddbf3f863eadea1fcb62c0331bc5ae5028e456f105c173573f97402
```

---

## 14 / Przechowywanie

Zachowaj wszystkie 14 sekcji i lokalne kopie poniższych specyfikacji i bibliotek do implementacji algorytmów bez repozytorium PaperBak.

| § | PaperBak v1 |
|---|---|
| 3, 10 | CRC-32/ISO-HDLC, GF(256), Reed–Solomon |
| 4, 6 | BLAKE3-256, XOF, draft-aumasson-blake3-00 |
| 5, 6 | UTF-8 (RFC 3629), NFC (Unicode Standard Annex #15) |
| 5 | Zstandard (RFC 8878), Argon2id (RFC 9106) |
| 5 | XChaCha20-Poly1305, draft-irtf-cfrg-xchacha-03, RFC 8439 |

Przy błędzie nagłówka sprawdź obrót, kadr i kontrast. Dla bloków sprawdź moduł, bity i znaczniki. Dla danych sprawdź identyfikator, kolejność, dopełnienie i parzystość. Utrata wspólnych pól może uniemożliwić odzyskanie.

Skrót nie potwierdza nadawcy. Ogranicz pamięć, używaj pustego katalogu i bezpiecznej nazwy. Nie uruchamiaj ani nie nadpisuj plików. Metoda skanowania jest przykładowa.

> PaperBak v1 · 02 · CC0 1.0 Universal · §§1–14
