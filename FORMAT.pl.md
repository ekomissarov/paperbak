# PaperBak v1 · Tryb chroniony i prosty

[English](FORMAT.en.md) · [Русский](FORMAT.md) · [Deutsch](FORMAT.de.md) · [Français](FORMAT.fr.md) · [Español](FORMAT.es.md) · [Português (Brasil)](FORMAT.pt-BR.md) · [Italiano](FORMAT.it.md) · Polski · [Українська](FORMAT.uk.md) · [简体中文](FORMAT.zh-CN.md)

> Tłumaczenie automatyczne. W razie wątpliwości sprawdź wersję angielską. [English](FORMAT.en.md)

Specyfikacja formatu i wektory testowe w niniejszym dokumencie są przeznaczone dla domeny publicznej w pozycji [CC0 1.0 Universal](LICENSE-CC0).

Poniższe sekcje opisują profil chroniony. Sekcja [simple](#simple) określa zmiany w polach nagłówków : układ bajtów i układ siatki. Wszystkie liczby całkowite są niepodpisane i duże symboliczne. Wskaźniki i offsety zaczynają się od zera. Randki wykluczają górną granicę. Gwałty są przechowywane jako surowe bajty i wykrywają korupcję. Zaszyfrowane archiwa wymagają również weryfikacji identyfikatora uwierzytelniania.

## Kontener

Zapisz następujące pola w kolejności. Przechowywanie nazwy pliku w bajtach (u16) Zapisuje nazwę pliku UTF-8 bez ścieżki lub kończąc null Zapisuje długość pliku w bajtach (u64) Zapisuje BLAKE3-256 digest pliku i dokładnie deklarowaną liczbę bajtów pliku. Nazwa pliku musi wynosić 1 XX 255 bajtów. Odrzuć `.`, `..` oraz nazwy zawierające ukośnik, ukośnik odwrotny, dwukropek lub znak sterujący. Pusty plik jest poprawny. Wielkość kontenera to 42 + długość nazwy pliku + długość pliku w bajtach.

## Dane użytkowe

Flagi 0 wskazują na dotychczasowy pojemnik bez zmian. Flagi 1 wskazują na pojedynczą ramę zstd skompresowaną na poziomie 19. Flagi 3 wskazują tę samą ramkę, po której następuje szyfrowanie. Nowe archiwa używają domyślnie 3 lub 1 z `--no-encrypt`. Odrzuć wszystkie inne kombinacje. Niech L będzie długością ładunku w bajtach po wszystkich przekształceniach.

Dla flag 3, normalizuj passphrase do Unicode NFC i koduj jako UTF-8. Argon2id wersja 0x13 generuje 32-bajtowy klucz. Domyślne wartości to m = 1,048,576 KiB, t = 3 i p = 4. Odpowiednie maksimum wynosi 4,194,304 KiB, 10 i 16. Generuj losową sól i nonce dla każdego archiwum. Zastosuj XChaCha20-Poly1305 raz do całej ramki. Formować dodatkowe uwierzytelnione dane (AAD) poprzez konkatenację zakresów bajtów nagłówków [0,7), [9,25) i [152,198) w tej kolejności. Dołącz znacznik-byte 16 do szyfru i zapisz go w L i haszu ładunku. Bez szyfrowania wszystkie bajty w [152,198) muszą być zerowe.

## Podział danych na strony

Ustaw odpowiednio P do 16, 32 lub 64 dla niskiej korekcji średniej lub wysokiej korekcji błędów. Dla B słów kodowych pojemność wynosi C = B × (255 − P) bajtów. Liczba stron danych D = ceil(L/C) musi mieścić się w zakresie 1…255. Podziel ładunek na D kolejnych bloków C bajtów i dodaj ostatni blok po prawej zerami. Użyj tego samego losowo wygenerowanego identyfikatora 16-bajtów dla wszystkich stron. Domyślne są modułem-dot 5 i korekcją średnich błędów.

| Kropki m | ID | Sieć | B | Niska | Średnia | Wysoka |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

Dodaj R bloków odzysku do D bloków danych z D + R ≤ 255. Domyślnie R = 1 dla D ≥ 2 i 0 w inny sposób. Dla każdego offsetu bajtowego w wierszu odzyskiwania i = D + r, gdzie 0 ≤ r < R, suma `data[j] / (i XOR j)` przez j od 0 do D−1. Tutaj `data[j]` jest bajtem w tym przesunięciu w bloku danych j. Użyj GF(256) z wielomianem 0x11D i XOR do dodania. Zastosuj to samo w kodowaniu strony w sposób niezależny do wszystkich bloków D + R.

## Nagłówek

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

## Kodowanie Reed–Solomon i kolejność bajtów

Zdefiniuj GF(256) używając wielomian 0x11D z α = 2. Dla P parytetów bajtów generator jest produktem (x − α^i) dla i od 0 do P−1. Przechowywać najwyższy współczynnik stopnia zaawansowania pierwszy procent. Dołącz do danych M dokładnie P bajtów reprezentujących resztę M(x) × x^P podzielonych przez generator. Nagłówek zawsze używa P = 32. Wypłata 21 domyślnych bajtów przed kodowaniem nagłówka i pominięcie ich na papierze.

Podziel blok na B kolejnych kawałków 255 − P bajtów i koduj każdy niezależnie. Skonfigurować kody w kolejności do tablicy A o długości N = 255 × B. Wybierz s jako najmniejszą liczbę całkowitą coprime do N to jest co najmniej floor(N × 6180339887 / 10000000000). Niepodpisane 64-bitowe arytmetyczne wystarczą.

Generuj strumień X przy użyciu BLAKE3 XOF w zwykłym trybie unkeyed z 18 nagłówkiem bajtów [9,27) jako wejściowym. Inicjalizacja fizycznej tablicy bajtów z tym strumieniem. Na każde i w [0,N), XOR A[i] do bajtu na pozycji (i × s) mod N. Dla zamiennych bitów poza pierwszymi N bajtami kontynuuj strumień X z offsetu N. Emit najistotniejszy bit każdego bajtu pierwszy.

## Siatka i drukowanie

Użyj A4 strony 4960 × 7016 pikseli przy 600 dpi. Pochodzenie jest w lewym górnym rogu. X rośnie w prawo, a Y w dół. Logiczne 1 jest czarny. Drukuj w rzeczywistym rozmiarze bez skalowania. Dekoder ignoruje PDF podpisy.

- Cztery narożne kwadraty mają szerokość 165 pikseli i zaczynają się od x ∈ {236,4559}, y ∈ {236,6615}. Górny lewy kwadrat jest lity czarny. Pozostałe trzy używać wzór markera poniżej. Dla lokalnej współrzędnej pikseli p, wskaźnik komórek wynosi floor(7p/165).
- Umieść dwie kopie nagłówka na (1098,256) i (1098,6570). Każda kopia zajmuje 234 kolumny i 8 wierszy. Każdy bajt zajmuje jedną kolumnę najbardziej znaczący bit na górze. Na każdej osi granica szerokości i leży floor((1500i+63)/127) pikseli od początku nagłówka. Nie przełączać ani nie maskować nagłówka.
- Sieć zaczyna się o (236,472). Każda komórka mierzy m × m pikseli. Sieć ma floor(4488/m) komórek szerokości i floor(6070/m) komórek wysoki.
- Na każdej osi długości n rozpoczyna się marker min(64i,n−7) dla i od 0 do ceil((n−7)/64), inclusive. Umieść plac 7 × 7 na każdym skrzyżowaniu. W lokalnych współrzędnych komórek (x, y) komórka jest biała, jeśli i tylko jeśli `max(|x−3|,|y−3|) = 2`.
- Dla M markerów jest B = floor((width × height − 49M)/2040). Zapisać strumień bitowy do pozostałych komórek od lewej do prawej i od góry do dołu pomijając wszystkie komórki markerowe.

## Odzyskiwanie

Zastosuj korektę Reed–Solomon do każdej kopii nagłówka i sprawdź jego CRC. Jeśli oba egzemplarze są ważne, muszą być dopasowane. Potwierdzenie pola Rozmiar i spójność na wszystkich stronach. Przeczytaj N bajtów z fizycznego strumienia. Dla każdego i w [0,N), przeczytaj bajt na j = (i × s) mod N i XOR to z X[j] do usunięcia maski. Popraw kodewords parzystość pasków i zweryfikuj blok hash parzystość. Dla duplikatów skany zachować zweryfikowany blok z najmniejszą korektą.

Jeśli żadna kopia nagłówka nie jest czytelna, ale parametry są znane z innych arkuszy tego samego archiwum, wypróbujcie brakujące wskaźniki za pomocą maski i Reed–Solomon sprawdza poprawność. Tylko ostateczna kontrola ładunku może potwierdzić takie bloki.

Każdy D odrębnych bloków użytkowych wystarczy. Wybierz jeden wiersz parytetu dla każdego brakującego bloku danych. Odjąć wkład znanych bloków i rozwiązać system dla nieznanych kolumn powyżej GF(256). Skonfigurować D bloków danych w kolejności. Sprawdzić, czy wszystkie bajty wyściełane powyżej L są zerem usuwającym je i sprawdzić hash hash ładunku.

Dla flag 3, sprawdź znacznik i odszyfrować. Dla flag 1 lub 3, następnie zdekompresować dokładnie jedną ramę z oknem co najwyżej 128 MiB. Odrzucenie bajtów śledzących Wielkości danych powyżej 1 GiB i wszelkie rozbieżności z deklarowaną długością. Weryfikacja pliku hash support. W przypadku awarii nie wyjmuj odzyskanego pliku.

**Przykład implementacji.** [Python dekoder](https://github.com/ekomissarov/paperbak/blob/main/recovery/paperbak_restore.py) odczytuje oba profile v1 niezależnie od aplikacji. Zobacz [Instrukcje dotyczące odzyskiwania](https://github.com/ekomissarov/paperbak/blob/main/README.md#recover-with-python). Wdrożenie może wybrać własne algorytmy rozpoznawania skanów.

## Wektory testowe

[wartości odniesienia](crates/core/vectors/protected-v1.txt) używać flagi 0, nazwa pliku `a`, trzy ASCII bajty `abc` jako zawartość pliku identyfikator 00 01 … 0f, m = 5 i P = 32. W kolejności wiersza plik zawiera wszystkie 234 nagłówki bajtów w hex position pierwszy 32 maska bajtów w hex zwiększa krok w dziesiętnych i BLAKE3 strawność z pierwszego N fizyczne bajty po maskowaniu. Badanie `archive::tests::vector` sprawdza te wartości.

Niezależne Reed–Solomon wektory zostały obliczone przez podział wielomian dla sekwencji bajtów 0…(254−P), włącznie. Test `independent_rs_vectors` w [archive.rs](crates/core/src/archive.rs) zawiera listę oczekiwanych parytetów bajtów.

<a id="simple"></a>

## Simple

Użyj wektora A4 strony z początkiem w lewym górnym rogu. Umieścić markery narożnikowe i oba kopie nagłówków, jak w chronionych pikselach konwersji do milimetrów, mnożąc przez 25.4 / 600. Nagłówki 5 i 6 to 0. Byte 7 posiada ID z poniższej tabeli, a bajt 8 jest 32. Byte 87 posiada nazwę pliku w bajtach od 1 do 64. Przechowywać nazwę pliku UTF-8 w [88,152), wyściełane po prawej z zerami. Wszystkie bajty w [152,198) są zerowe. Pozostałe pola Nagłówek CRC i nagłówek Reed–Solomon kodowanie są takie same jak w chronionym.

Załadunek składa się z oryginalnego pliku bajtów. L może być zerowe. Hash ładunku jest BLAKE3 strawy pliku. D = max(1, ceil(L/C)). Użyj chronionych zasad do wyściełania stron odzyskiwania i hash każdego bloku C-bajt. Omit kompresji szyfrowanie szyfrowanie demaskowanie permutacja i dodatkowy pojemnik.

| ID | m (mm) | W bajtów bez XOR | H wierszy danych | Wiersze RS | C | B |
|---:|---:|---:|---:|---:|---:|---:|
| 5 | 0.5 | 32 | 256 | 37 | 8192 | 37 |
| 6 | 0.7 | 24 | 182 | 27 | 4368 | 20 |
| 7 | 1.0 | 16 | 126 | 20 | 2016 | 10 |

C = W × H. B = ceil(C/223). Dla c od 0 do B−1, tworzą skrócone słowo kodowe z bajtów bloku o indeksach c, c+B, c+2B i tak dalej przez koniec bloku. Dla Reed–Solomon kodowania encoding prepend indicute zera, aby osiągnąć 223 bajtów danych na słowo encoding. Oblicz 32 bajtów parytetowych przy użyciu tych samych parametrów pola i generatora, co w przypadku chronionych elementów. Zachować bajty danych w ich pierwotnej kolejności na papierze. W oddzielnym bloku RS " Digiparity " bajt j słowa c ma indeks jB+c. Wypełnij ostatnie osiem niewykorzystanych pozycji zerami, gdy m = 0.7.

Podziel każdy blok na wiersze W bajtów. Dołącz jeden bajt po prawej stronie zawierający XOR ze wszystkich W wartości. Wydrukowane numery wierszy zaczynają się od 1 oddzielnie w każdym bloku. Współrzędne poniżej są w milimetrach i wskaźniki zaczynają się od zera. bajt c w wierszu r rozpoczyna się od następujących współrzędnych :.

- x = 108 − (9W+8)m/2 + 9cm, gdzie c = W dla XOR bajtów.
- y = 35 + 1.5rm dla danych i 35 + 1.5(H+r)m + 4 dla RS.

Każdy bajt składa się z ośmiu poziomo ułożonych kwadratowych komórek boku m, najbardziej znaczący bit po lewej stronie. Czarny reprezentuje 1. Różnica między bajtami wynosi m. Wagi pionowe siedzą 2.5 mm poza lewymi i prawymi krawędziami siatki. Wyśrodkuj ślady kleszczy na y+m/2. Linie orientacyjne Numery wierszy Poniższe próbki czarno-białe i etykiety tekstowe nie zawierają żadnych danych.

Jeżeli arkusze odzysku są niewystarczające, należy zachować dostępne bajty w oryginalnych offsetach. Częściowa mapa odzyskiwania jest JSON tablica obiektów z polami `offset` Belizero Based bajt offset `len` Belibyte count Belibete `page` Belione Based numer strony i `reason`. Wartość `missing_page` wskazuje zero wypełnionych bajtów. Wartość `uncorrectable` wskazuje niepewne bajty w niepoprawnych słowach kodowych. Jeśli hash strony nie powiodło się, ale Reed–Solomon dekodowanie nie zidentyfikowało żadnego konkretnego wadliwego słowa, oznacz całą stronę jako niepewny.
