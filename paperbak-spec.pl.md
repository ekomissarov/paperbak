# PaperBak — Specyfikacja projektu v0.7

[English](paperbak-spec.en.md) · [Русский](paperbak-spec.md) · [Deutsch](paperbak-spec.de.md) · [Français](paperbak-spec.fr.md) · [Español](paperbak-spec.es.md) · [Português (Brasil)](paperbak-spec.pt-BR.md) · [Italiano](paperbak-spec.it.md) · Polski · [Українська](paperbak-spec.uk.md) · [简体中文](paperbak-spec.zh-CN.md)

> Tłumaczenie automatyczne. W razie wątpliwości sprawdź wersję angielską. [English](paperbak-spec.en.md)

PaperBak przechowuje jeden plik w PDF z A4 arkuszy. Może odzyskać plik ze skanów drukowanych arkuszy. Aplikacja na pulpit macOS i Ubuntu akceptuje również oryginalne PaperBak PDF.

Niniejszy dokument opisuje aplikację 0.1.3 i CLI, plus samodzielny dekoder Python. Format archiwum pozostaje **v1**. Patrz [specyfikacja formatu](FORMAT.pl.md), aby uzyskać dokładne zasady kodowania współrzędnych i wektorów testowych oraz [README](README.pl.md), aby uzyskać instrukcje i przykłady tworzenia. Sekcje 13 i 14 obejmują nierozstrzygnięte testy i przyszłe decyzje.

## 1. Cele i zakres

- Polecenie Providence line i interfejsy graficzne dzielą jedną bibliotekę bazową.
- Dwa tryby są `protected` Domyślny wynik i `simple`,
- Sprzęt docelowy jest zwykłą drukarką monochromatyczną i skaner płaski dla konsumentów.
- Pierwsze wydanie nie obejmuje kodów kolorów do przechwytywania kamer telefonicznych i wielu plików wejściowych na zlecenie. Złącz wiele plików do archiwum tar najpierw.

## 2. Tryby

| | protected | simple |
|---|---|---|
| Kompresja | zstd | Brak |
| Szyfrowanie | Włączone, chyba że wyłączone z systemem `--no-encrypt` | Brak |
| Rozmiar modułu | 4, 5 lub 6 punktów w 600 dpi | 0.5 / 0.7 / 1.0 mm |
| Domyślne | 5 kropek (0.21 mm) | 1.0 mm |
| Układ bajtów | Przekładane | Dane sekwencyjne |
| Ręczny odzysk | Nie | Tak |

## 3. Wspólny układ arkusza

Powierzchnia drukowana to 190 × 277 mm z 10 mm marginesami. Czarny moduł reprezentuje 1, a biały 0.

```text
[■]───── header (copy 1) ─────[□]   10 mm
│                               │
│           data area           │  257 mm
│                               │
[□]───── header (copy 2) ─────[□]   10 mm
```

- **Markery narożnikowe** środek 7 × 7 mm. Górna lewa jest biała, ciemna. Pozostałe postępują zgodnie z regułą synchronizacji w sekcji 15 z 1 mm komórkami. Pozwala to dekoderowi określić orientację.
- **Nagłówki do odczytu maszynowego** zawsze używa 0.5 mm modułów, aby dekoder mógł je odczytać, zanim pozna parametry arkusza. Jedna kolumna reprezentuje jeden bajt z najbardziej znaczącym bit na górze. Każda z tych dwóch kopii oznacza 117 × 4 mm.
  - Kopia jest ważna, jeżeli jej CRC pasuje po Reed–Solomon (RS) korekcji. Odrzuć skanowanie, jeśli obie kopie są poprawne, ale różnią się poprawnością.
  - Jeśli żadna kopia nie jest czytelna, uzyskaj wspólne pola z innych arkuszy w archiwum. Wymaga to archiwum wielu plików. W `protected`, spróbuj kandydat `page_index` wartości, aż RS sukcesów od maski zależy od indeksu. W `simple` nie ma maski. Należy podać numer tylko wtedy, gdy pozostaje jeden arkusz bez głowy i dokładnie jeden numer wśród wszystkich D + R arkuszy brakuje. W przeciwnym razie należy wpisać numer drukowany z `--page` lub pole numeru arkusza w GUI. Tylko ostateczna kontrola `payload_hash` potwierdza takie dane.
- **Tekst poniżej każdego nagłówka** podaje nazwę programu Format programu Format pliku ID, numer arkusza i całkowitą liczbę arkuszy. Wydrukowane numery zaczynają się od 1, a pole nagłówka `page_index` zaczyna się od 0. W `protected`, nazwa pliku jest pominięta z wydruku.

## 4. Nagłówek arkusza

Wszystkie multimedialne liczby całkowite używają dużych liczb bajtowych.

| Pole | Bajty | Opis |
|---|---|---|
| magic | 4 | `PBAK` |
| version | 1 | 1 |
| mode | 1 | 0 = simple, 1 = protected |
| flags | 1 | simple → 0 · protected → 0 (legacy), 1 (zstd), 3 (zstd + Szyfrowanie) |
| module_id | 1 | 1 (zarezerwowany) · 2–4 → 4 / 5 / 6 punktów · 5–7 → 0.5 / 0.7 / 1.0 mm |
| ecc_parity | 1 | Parzyste bajty na słowo kodowe |
| file_id | 16 | Identyfikator losowy |
| page_index | 2 | Zero indeksu bazującego na wskaźnikach, plus arkusze parytetu po arkuszach danych |
| data_pages | 2 | D |
| parity_pages | 2 | R |
| payload_len | 8 | Długość ładunku |
| payload_hash | 32 | BLAKE3 ładunku, w tym znacznik szyfrowanego szyfru |
| page_hash | 16 | Pierwsze 16 bajtów z BLAKE3 strawy bloku arkusza o przekroju 5.2) |
| name_len | 1 | Tylko w trybie simple, w trybie protected wartość zerowa |
| name | 64 | Zero emploaded UTF-8. W prosty employtruncate na granicy znaków do co najmniej 64 bajtów employment preserve extensions krótszy niż 60 bajtów, w tym kropka |
| salt | 16 | Argon2id |
| nonce | 24 | XChaCha20-Poly1305 |
| argon_m_kib | 4 | Pamięć |
| argon_t | 1 | Pasy |
| argon_p | 1 | Równoległość |
| crc32 | 4 | Obejmuje wszystkie poprzednie pola |

Nagłówek zawiera 202 bajtów plus 32 bajtów z Reed–Solomon parytetów, co daje 234 bajtów. Without encryption, the salt, nonce and Argon2 fields are zero.

## 5. Korekta błędów

### 5.1. W arkuszu

Reed–Solomon kodowanie na GF(2^8) używa słów kodowych o wartości co najmniej 255 bajtów. Opcja `--ecc` wybiera poziom korekty.

| Poziom | bajty parytetowe | Błędy bajtów w tabeli korygującej na słowo kodowe |
|---|---|---|
| Niska | 16 | 8 |
| średnia wartość domyślna wartość domyślna | 32 | 16 Suma około 6 % |
| Wysoka | 64 | 32 Suma około 12 % |

### 5.2. Korekcja między arkuszami

Reed–Solomon kodowanie kasujące wykorzystuje D arkuszy danych i R arkuszy parytetu z D + R ≤ 255. Wszelkie R arkusze mogą zostać utracone. Ustaw R z `--parity-pages R`. Domyślnie R = 1, gdy D ≥ 2 i 0 w inny sposób. Pad ostatni arkusz danych z zerami. Dla pojemności arkuszy `C`, `D = max(1, ceil(payload_len / C))`. Nawet pusty plik w `simple` ma jeden arkusz danych.

Oblicz `page_hash` nad blokiem `C`-bajtów po kodowaniu arkusza krzyżowego, w tym zero wyściełania na arkuszach danych, zanim dodasz w arkuszu arkuszu symulującym lub maskującym. Zastosuj tę samą zasadę do arkuszy parytetu. Oblicz `payload_hash` bez wyściełania.

Traktuj arkusz, którego `page_hash` zawodzi jako wymazywanie. Użyj parytetu lub nowego skanowania, aby go odzyskać.

Archiwum składa się z jednej grupy. Dla danego R maksymalny ładunek wynosi `(255 − R) × C`. Z R = 1 i średnią korektą to jest około 46.6 MB w 4 kropek 29.8 MB w 5 kropek i 20.7 MB w 6 kropek. W prosty z R = 1 limit wynosi 512,064 bajtów przy 1.0 mm i 2,080,768 bajtów przy 0.5 mm. Kompresja w chronionym pliku może pomieścić większe oryginalne pliki. Odczyty wejściowe są ograniczone do 1 GiB w chronionych i 2,088,960 bajtów w prostych rozdzielczości. PaperBak sprawdza również limit D + R po przeczytaniu.

## 6. Tryb chroniony

### 6.1. Kodowanie rurociągu

```text
[name_len u16][name][size u64][blake3 32][file bytes]
  → zstd (level 19)
  → XChaCha20-Poly1305 (if encryption is enabled)
  → split into sheets and add parity sheets
  → within-sheet RS → interleaving → masking → raster
```

### 6.2. Szyfrowanie

- Narysuj klucz z Argon2id wersją 0x13 używając soli 16-bajtowej. Domyślnie wynosi m = 1 GiB, t = 3 i p = 4.
- XChaCha20-Poly1305 używa losowego 24-byte nonce.
- AAD comprises magic, version, mode, flags, file_id, salt, nonce and the Argon2 parameters.
- Domyślnie generuje 5-word passphrase z listy 7,776-word EFF o 64 bitach. Archiwum nie zawiera kopii passphrase support. CLI wyjście może pozostać w terminalu scrollback. Użytkownik ponownie wchodzi do passphrase przed PDF eksport. Wybierz 5 do 32 słów w GUI lub z `--words` w CLI.
- Użytkownicy mogą dostarczać własne hasło. Znormalizować go do Unicode NFC przed wytworzeniem klucza. Ostrzegaj o słabych haseł.
- Znacznik uwierzytelniania 16-bajtowego jest zgodny z szyfrem i liczy się do `payload_len`.
- Użyj `zeroize`, aby wyczyścić hasłem klucz i główne bufory danych po wydaniu. Kompletna wykasowanie kopii przechowywanych w bibliotekach uprawnia do OS, a terminalu nie można zagwarantować. Pola haseł odrzucają cofnięcie i przetworzenie historii.
- **Zapomnianego hasła nie da się odzyskać.**

Trzymaj hasło oddzielnie od PDF i drukowanych arkuszy. Każdy z kopią nieszyfrowanego archiwum może odczytać jego zawartość.

### 6.3. Sieć

- Użyj rastera 1-bitowego dokładnie 600 dpi.
- Znaczniki synchronizacji to koncentryczne kwadraty mierzące 7 × 7 modułów w odstępach 64 modułów. Wyrównaj najbardziej oddalone markery z krawędziami obszaru.
- Wypełnij wolny wiersz modułów wierszem Największy znacznik bitu pierwszy.
- **Wzajemne kontakty** miejsc bajt `i` z `N = 255 × B` na `(i × s) mod N`. Wybierz `s` jako pierwszą liczbę całkowitą coprime do N zaczynając od `floor(N × 6180339887 / 10^10)`. Tu `i = c × 255 + j` dla kodu `c` i bajtu `j`.
- **Maskowanie** stosuje XOR przy strumieniu BLAKE3 XOF generowanym z `file_id || page_index`, aby uniknąć dużych jednolitych obszarów.
- Wypełnij pozostały obszar po `N` bajtach tym samym strumieniem.

### 6.4. Pojemność arkusza danych

| Moduł | niski poziom KB | średnia wartość KB | wysoki poziom KB |
|---|---:|---:|---:|
| 4 pkt | 196.458 | 183.306 | 157.002 |
| 5 pkt | 125.714 | 117.298 | 100.466 |
| 6 pkt | 87.235 | 81.395 | 69.715 |

1 KB = 1000 bajtów. Pomiar mocy przy obciążeniu użytkowym. W chroniony support policzyć D używając rzeczywistej długości skompresowanego pojemnika plus 16 bajtów przy zaszyfrowaniu support. W prosty Korzystanie z oryginalnej długości pliku. Arkusze odzysku zwiększają liczbę arkuszy bez zmiany wydajności każdego arkusza danych.

## 7. Tryb Simple

### 7.1. Zasady

- Ładunek jest oryginalnym bajtem pliku bez kontenera lub maski.
- Każdy arkusz wyświetla nazwę pliku o długości i BLAKE3 gramofonu w tekście przy użyciu wbudowanej czcionki z obsługą Cyrylicy.
- Wszystkie elementy używają grafiki wektorowej.
- Bez maski znaki odniesienia muszą być niezależne od danych. Lite czarne wagi z obu stron mają tik na każdym wierszu. Kolumna wagi znaczą granice bajtów na górnej dolnej stronie i co 32 wierszy. Czarne i białe kwadraty odniesienia zapewniają próbki kontrastu. Arkusze pozostają czytelne, nawet jeśli każdy bajt wynosi `0x00` lub `0xFF`.

### 7.2. Sieć

- bajt zajmuje 8 modułów poziomych z najbardziej znaczącym bit po lewej stronie. Cienka linia przewodnika biegnie w dół w środku 1-moduł szczeliny między bajtami.
- Skok wiersza 1.5 moduły z grubszym dzielnikiem co 8 wierszy.
- Numery wierszy dziesiętnych pojawiają się po lewej stronie.
- Kolumna końcowa zawiera XOR wszystkich bajtów danych w wierszu. Jest to dodatkowe do liczby bajtów w tabeli.
- Wiersze danych są pierwsze, po których następuje oddzielny blok Reed–Solomon.

RS Codewords to grupy logiczne. Data bajte `i` należy do słowa `i mod B` i pozostaje na miejscu na papierze. Parity bajt `j` słowa `c` zajmuje pozycję `j × B + c` w bloku paryskim. Użyj `B = ceil(C / 223)`. Wypełnij niewykorzystane pozycje (8 bajtów przy 0.7 mm) zerami i umieść je w wierszu XOR.

| Moduł | bajty na wiersz | Wiersze danych | Wiersze parzystości | Dane na arkusz |
|---|---|---|---|---|
| 1.0 mm | 16 | 126 | 20 | 2016 bajtów |
| 0.7 mm | 24 | 182 | 27 | 4368 bajtów |
| 0.5 mm | 32 | 256 | 37 | 8192 bajtów |

Simple zawsze używa średnich korekt błędów.

### 7.3. Czytanie ręczne

Każdy arkusz zawiera krótkie instrukcje w języku rosyjskim i angielskim.

> Każdy wiersz zawiera bajty. Każda grupa 8 komórek reprezentuje jeden bajt. Czarny oznacza 1, a biały 0. Wagi komórek od lewej do prawej wynoszą 128, 64, 32, 16, 8, 4, 2 i 1. Czytaj wiersze od góry do dołu od lewej do prawej i arkusze w kolejności numerycznej. Należy pominąć ostatnią grupę w każdym wierszu, która sprawdza pozostałe grupy używając XOR. Pomiń Reed–Solomon bloki i arkusze parytetu. Zatrzymaj po liczbie bajtów pokazanych w polu długość pliku.

## 8. Rust dekoder

1. Konwersja źródła do skali szarości. Dla PDF GUI wykorzystuje CoreGraphics na macOS i Poppler Cairo na Ubuntu do przetwarzania każdej strony oddzielnie w pamięci na 4960 × 7016 pikseli. Nie pisze żadnych pośrednich PNG do dysków.
2. Normalizacja kontrastu określa orientację od markerów narożnych i wyrównać arkusz. Przeczytaj obie kopie nagłówków opisane w sekcji 3.
3. W chronionych lokalizacjach znaczników synchronizacji symulującej interpolację, wyznaczają progi od rozkładu jasności próbki. Usuń maskę, odwróć permutację i poprawij błąd RS. W prostych znaczniki po obu stronach czytaj bajty przez rząd Sprawdź XOR i poprawny logiczne RS słów kodowych.
4. Weryfikacja hash arkusza. Akceptuj arkusze z pojedynczego archiwum w dowolnej kolejności i policz duplikaty raz. Przerwać montaż, jeśli parametry archiwalne są sprzeczne. Jeżeli to możliwe, należy umieścić arkusze bez głowy przed odzyskaniem brakujących bloków z parytetu.
5. Zweryfikuj zero wyściełania i `payload_hash`. W chronionym odszyfrowaniu i dekompresji pojemnika w razie potrzeby i zweryfikować nazwę pliku o długości i BLAKE3 strawy pliku o długości. W prosty account hash ładunku jest już plik hash account.

Chronione wsparcie tylko kompletnego odzysku. W prostych poprawkach, jeśli nagłówek jest znany, ale zbyt mało arkuszy jest czytelne, zapisywanie prób zapisu dwóch plików i raportów niekompletnego odzyskiwania. Podgląd i porównanie z oryginałem nie tworzy tych plików.

- `<name>.partial` zachowuje oryginalną długość i offsety zastępujące brakujące bajty zerami.
- `<name>.partial.json` rekordów to `{offset, len, page, reason}`. Powód `missing_page` wskazuje zero wypełnienia. Powód `uncorrectable` wskazuje zarejestrowaną, ale niepewną wartość.

### 8.1. Limity wejścia i zabezpieczenia

- Argon2id parametry muszą spełniać wymagania m ≤ 4 GiB, t ≤ 10 i p ≤ 16.
- Krótszy wymiar skanowania musi wynosić co najmniej 2400 pikseli. Maksymalna powierzchnia wynosi 200 megapikseli. Zestaw może zawierać do 1000 źródeł uwzględniających odliczanie każdej PDF strony oddzielnie.
- GUI akceptuje PaperBak PDF do 128 MiB każdy z 1 do 255 stron. Obsługuje szyfrowanie PaperBak ładunków, ale nie może otworzyć hasła zablokowanego PDF dokumentów.
- Wśród duplikatów z poprawnym `page_hash`, wybierz kopię z najmniejszą poprawką bajtów.
- Dekoder zstd odczytuje jedną ramę z oknem o maksymalnej wysokości 128 MiB, weryfikuje deklarowany rozmiar i odrzuca pliki większe niż 1 GiB.
- Nazwy plików wyjściowych muszą być ścieżką darmowy UTF-8 strun od 1 do 255 bajtów. Odrzucenie `.`, `..`, separatory ścieżek. Simple stosuje dodatkową zasadę skrócenia w sekcji 4.
- PDF Eksport Odzyskiwanie i kalibracja zapisu i synchronizacji pliku tymczasowego przed opublikowaniem go bez wymiany istniejącej ścieżki. Na macOS i Ubuntu pozwolenia są ograniczone do 0600 dla nowych plików i 0700 dla nowych katalogów. Napisz najpierw mapę dla częściowych wyników. Jeśli przerwana jest tylko mapa obecna w nowym katalogu.
- Ukryte nazwy, które pozwalają na unikalne dwukierunkowe sterowanie tekstami i niejednoznaczne zakończenia nazw plików wymagają bezpiecznej nazwy zastępczej przed zapisaniem. Użyj `decode --name FILE_NAME` w oknie CLI lub zmienić nazwę w GUI. Nagłówki legacy pozostają czytelne zgodnie z oryginalnymi zasadami.
- Oddzielny proces `paperbak-render` obsługuje wejściowe PDF. Każdy dokument ma 120-second CPU budżetu. I czas trwania po 20 sekundach bez postępu. Na macOS pomocnik okresowo sprawdza pamięć rezydenta i wychodzi powyżej 1 GiB. Na Linux pomocnik ogranicza swoją przestrzeń adresową do 1 GiB, wyłącza rdzeń wysypiska i ustawia nie nowe considentiprises. Linux podglądy wygenerowanych PDF korzystają z tego samego pomocnika. Oddzielny proces nie zapewnia pełnej izolacji OS.
- Automatyczna dekompresja zatrzymuje się na 128 MiB. Wyraźnie wybranie **Odblokuj / Otwórz** pozwala na dekompresję do 1 GiB. Dla szyfrowanych archiwów GUI wyświetla Argon2id wymogów pamięci przed wejściem hasła.

### 8.2. Niezależny dekoder Python

[paperbak_restore.py](recovery/paperbak_restore.py) odzyskuje oba v1 profile bez Rust, Cargo lub zainstalowanej kopii PaperBak, Zobacz [konfiguracja i przykłady](README.pl.md#recover-with-python) w README. Limity w sekcji 8.1 mają zastosowanie do Rust wdrożeń.

- Skrypt akceptuje wejścia PNG, TIFF, PDF i katalogów. Zgrupowuje arkusze według dzielonych pól nagłówka i zachowuje zweryfikowany duplikat z najmniejszą korekcją.
- W przypadku arkuszy chronionych śledzi przesunięcia granic komórek wzdłuż wierszy i kolumn przy użyciu znaków synchronizacji jako kotwic. Dla Simple oznacza bajty należące do niepoprawnych słów kodowych.
- Każde archiwum wymaga co najmniej jednego czytelnego nagłówka. W przypadku arkuszy chronionych z brakującymi nagłówkami, dekoder wypróbowuje wskaźniki za pomocą maski i korekcji błędów. Dla Simple, to bierze numer, gdy jeden nieznany arkusz i jedna otwarta pozycja pozostaje zadowalająca. W przeciwnym razie podaż `--page N=SCAN` dla każdego takiego arkusza jednego archiwum. Liczby zaczynają się od 1. Pełna ładowność hash potwierdza tymczasowe przydziały.
- Skanery mogą zawierać do 200 megapikseli o krótszej stronie co najmniej 1,000 pikseli. PDF mogą zawierać do 255 stron. Oddzielny proces PDFium sprawia, że strony w skali szarości na 600 dpi do 40 megapikseli. Każda inwokacja ma 35-drugi timeout. Ten proces nie ma pełnego OS piaskownica.
- Użyj oddzielnego katalogu wyjściowego na systemie plików, który obsługuje połączenia twarde. Skrypt pisze i synchronizuje plik tymczasowy przed jego publikacją bez zastępowania istniejącej ścieżki. Nowe pliki mają tryb `0600` na macOS i Linux. Dla kompletnego wyjścia digital pomija identyczne pliki i dodaje numeryczny przyrostek, gdy zawartość różni się digible digital.
- Status wyjścia 0 oznacza, że wszystkie uznane archiwa zostały odzyskane. Nieczytelne dane wejściowe mogą być pominięte. Gdy Simple arkusze są niewystarczające, skrypt pisze mapę i dane opisane w sekcji 8 i zwraca 1. Archiwa chronione nie uzyskują częściowego wyjścia.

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

- `encode` akceptuje rozmiary komórek `4`, `5` lub `6` w chronieniu i `0.5mm`, `0.7mm` lub `1.0mm` w prosty sposób. Wybierz 0 do 254 arkuszy odzysku z zastrzeżeniem D + R ≤ 255. Simple obsługuje tylko korekcję średniej i nieszyfrowane wyjście.
- `decode`, `info` i `verify` akceptują PNG i TIFF skany. GUI obsługuje PDF importu. Wpis hasła jest interaktywny. `--page` podpowiedź w `decode` wykorzystuje jedną zastrzeżoną numerację.
- `info` odczytuje nagłówek pojedynczego arkusza. Zgłasza długość ładunku w chronionym pliku, a także nazwę pliku i jego oryginalny rozmiar w prosty format `verify` porównuje odzyskane bajty z oryginałem bez zapisywania pliku.
- `generate` tworzy zestaw kalibracji w `calibration` domyślnie `analyze` przetwarza pojedynczy skanowanie kalibracji i zapisuje wyniki w `report` domyślnie. Długa forma `-o` to `--output`.

## 10. Aplikacja na pulpit dla macOS i Ubuntu

Źródła builds oferują dziesięć języków w opuszczonej. Wybór języka pojawia się poniżej **Pomoc**. Aplikacja przechowuje wybór w `~/Library/Application Support/PaperBak/language` na macOS. Na Linux używa domyślnie `$XDG_CONFIG_HOME/paperbak/language` lub `~/.config/paperbak/language`. Wszystkie procesy przetwarzania są lokalne. Czytanie kompresji PDF tworzenie przetwarzania stron Odzyskiwanie i Argon2id uruchomić w zadaniach tła.

W obecnym źródle buduje GUI wykorzystuje [JSON katalogi](locales/). Zapisany kod językowy ma pierwszeństwo. Przy pierwszym uruchomieniu aplikacja sprawdza macOS preferencje językowe lub Linux zmiennych lokalnych, wypróbowując najpierw dokładny znacznik, a następnie mniej specyficzny znacznik na przykład `ru-RU` → `ru`). Angielski jest zapasowym potwierdzeniem.

Build osadza katalogi i odrzuca duplikaty lub nieznane klucze pustych wartości i niekompatybilnych parametrów formatowania. Brakujące struny wracają do angielskiego i oblać test kompletności tłumaczenia w CI. Język interfejsu nie wpływa na drukowane instrukcje.

### 10.1. Zapisz

Wybierz plik w oknie dialogowym przeciągnij go do okna na macOS lub X11, lub uruchom aplikację z `--input <FILE>`. **Compact** odpowiada chroniony i **Simple** do prostych. Przed wybraniem pliku, aplikacja pokazuje pojemność arkusza w KB powyżej podglądu. Po załadowaniu wyświetla oryginalny rozmiar zarchiwizowany rozmiar Pokazuje całkowitą liczbę arkuszy i podział na dane i arkusze odzysku. Jeśli prosta skraca nazwę, aplikacja pokazuje drukowaną nazwę.

Zmiana wielkości komórki Poziom korekcji Odzyskiwanie liczby arkuszy lub szyfrowanie aktualizacje szacunkowe. Wybierz arkusze odzysku automatycznie lub ręcznie. PDF przygotowanie jest wyłączone powyżej 255 arkuszy. Na przykład z korekcją średnią szyfrowanie szyfrowania i automatyczne odzyskiwanie `demo/julia.png` pobiera jeden arkusz w 5 kropek i dwa arkusze danych plus jeden arkusz odzysku w 6 kropek.

Podgląd pokazuje układ próbki przed PDF przygotowania. Z włączonym szyfrowaniem AX **Przygotuj PDF** żąda potwierdzenia passphrase. Po przygotowaniu do PDF można obejrzeć ulepszony i uratowany. Zmiana ustawień odrzuca przygotowany PDF.

### 10.2. Odzyskaj

1. Dodaj jeden lub więcej plików za pomocą PDF i skanuj lub przeciągnij i upuść na macOS lub X11. Połącz źródła PDF, PNG i TIFF z tego samego archiwum. Każda strona PDF dostaje swój własny wiersz pokazujący swoją pozycję w dokumencie.
2. Lista pokazuje każdy arkusz s numer archiwum Poprawiona funkcja i poprawiona liczba bajtów lub błąd. Podsumowanie pokazuje tryb, w którym wyraźnie dostępna jest liczba arkuszy, wymagana liczba i dodatek do odzysku. Usuń poszczególne wiersze lub wyczyść listę. W prostych polu numer arkusza jest dostępny do skanowania z brakującymi nagłówkami.
3. Nazwa pliku i oryginalny rozmiar znajdują się poniżej listy **przed wyborem folderu**. Najedź kursorem, aby zobaczyć pełną nazwę. Dla plików co najmniej 1000 bajtów liczba bajtów pojawia się obok KB lub MB.
4. **Porównaj z oryginałem…** kontrole byte dla równouprawnienia **Odzyskaj do folderu…** sugestie dla miejsca przeznaczenia. Odzyskany plik pozostaje poza dyskiem aż do momentu, gdy ta akcja się potwierdzi.

| Tryb | Kiedy nazwa pliku i rozmiar stają się dostępne |
|---|---|
| Simple | Jak tylko zostanie przeczytany nagłówek z brakującymi arkuszami, wyświetlany rozmiar jest pełną długością pliku Description może uzyskać częściowy wynik, jak opisano w sekcji 8. |
| Compact bez hasła | Po automatycznym montażu i weryfikacji w pamięci, gdy jest dostępna wystarczająca ilość arkuszy użytecznych, jeśli nagłówek jest czytelny, ale zbyt mało arkuszy jest przydatnych, **Odblokuj / Otwórz** rozpoczyna ręczną próbę montażu. |
| Compact z hasłem | Po wejściu do passphrase wybierze **Odblokuj / Otwórz** i zakończy weryfikację. |

W obu trybach aplikacja zapisuje i porównuje sprawdzony plik przechowywany w pamięci. Importuj bufory dekodowane bloki. Dla arkuszy bez nagłówka zwiększa kontrolę aplikacji następnie odczytuje względem wyrównanego hash obrazu. Dodawanie tej samej ścieżki ponownie zastępuje poprzednie strony. Anulowanie zatrzymuje kolejkę po bieżącym zadaniu. Pięć minut bezczynności zamyka dialogi z hasłem i usuwa odszyfrowany wynik. Zmiana zestawu stron Wyczyszczenie listy lub przełączanie sekcji usuwa zarówno wynik jak i wprowadzone hasło.

### 10.3. Kalibracja i pomoc

**Kalibracja** tworzy zestaw czterech arkuszy i analizuje pojedynczy skan PNG lub TIFF. Sekcja 13.1 opisuje zestaw i raport **Pomoc** obejmuje tworzenie archiwów, drukowanie, skanowanie i czytanie ręczne.

## 11. Drukowanie i skanowanie

- Drukuj dokładnie 100 % skali.
- Wyłącz oszczędzanie tonera i powiększenie obrazu.
- Skanowanie w skali szarości na 600 dpi lub wyższej bez automatycznych korekt. Zapisz PNG lub TIFF plików.

## 12. Struktura projektu

```text
paperbak/
  crates/core/  # format, ECC, cryptography, rendering, recognition
  crates/cli/   # clap, rpassword
  crates/gui/   # eframe/egui
  recovery/paperbak_restore.py
```

Skrypt [build-macos.sh](scripts/build-macos.sh) buduje lokalnie podpisane `dist/PaperBak.app` dla macOS 13 lub później. Opcjonalnie ustawić `PAPERBAK_SIGN_IDENTITY` do Dewelopera ID identyfikacja. Notarizacja do dystrybucji jest oddzielnym krokiem. Zbuduj CLI oddzielnie z `cargo build --release -p paperbak`.

Na Ubuntu [build-ubuntu.sh](scripts/build-ubuntu.sh) buduje natywny pakiet Debiana AMD64 lub ARM64. Instaluje CLI jako `paperbak`, GUI jako `paperbak-gui`, wyrzutnię pulpitu i PDF pracownika pod `/usr/lib/paperbak/`. Odniesienie do formatu offline znajduje się w `/usr/share/doc/paperbak/`. GUI obsługuje X11 i Wayland, XDG dialogi plików portalowych i schowek systemowy. Przeciągnij i upuść jest dostępny na X11 i macOS. Użyj picker pliku na rodzimej Wayland. Patrz : [Ubuntu Instalacja](README.pl.md#install-on-ubuntu).

Rdzeń generuje PDF i wykorzystuje `image` do skanowania i `reed-solomon` do korekty arkuszy w ramach korekty [parity.rs](crates/core/src/parity.rs) implementuje odzyskiwanie arkuszy arkuszy krzyżowych. GUI wykorzystuje `rfd` do dialogów plików i platformy PDF dedykowanych do renderowania [Cargo.lock](Cargo.lock) pins wersji zależności.

## 13. Etapy rozwoju

| Etap | Dostarczalne |
|---|---|
| 1 | Generator arkuszy testowych i analizator skanów bez GUI, szyfrowanie lub kontener |
| 2 | Drukowanie skanowanie i pomiary błędów |
| 3 | Wybór znaczników geometrycznych i gęstości |
| 4 | Definicja formatu : RS, `FORMAT.md` i wektory testowe |
| 5 | Kompletny cykl kodowania i odzysku |
| 6 | Arkusze szyfrowania i parytetu |
| 7 | Simple Tryb i ręczne odzyskiwanie |
| 8 | CLI, kalibracja i GUI |
| 9 | Bezpieczne wpisywanie ochrony hasłem w oddzielnym procesie importu PDF testów kompatybilności i CI |
| 10 | Ubuntu pulpit i CLI, PDF pracownik zwiększa pakiety Debiana i krzyżuje platformy v1 testów |
| 11 | Format v1 i instrukcja odzyskiwania danych offline · [PDF/A-2b](docs/recovery/PaperBak-v1.pl.pdf) · [Markdown](FORMAT.pl.md) |

**Test odbiorczy na papierze.** Drukuj skanowanie i odzyskaj bajt 500 KB dla bajtów. Ten cały ciąg pozostaje niepotwierdzony. Plan badania obejmuje również losowe dane niekompresji, które pozwalają na uzyskanie pustego pliku `0x00` i wszystkich oskarżeń `0xFF` wejście uszkodzenie papieru lub duplikat skanuje błędne hasło i utratę jednego arkusza, gdy `R ≥ 1`,

### 13.1. Zestaw kalibracyjny

- Użyj geometrii w sekcji 15 i odtwarzalne dane losowe.
- Szybki arkusz powtarza próbki wszystkich trzech rozmiarów trzy razy w różnych miejscach. Trzy pełne arkusze każdego badania jeden rozmiar modułu.
- Raport obejmuje wykryte markery, wskaźniki błędów migawkowych i bajtowych, średnie i maksymalne błędy na słowo kodowe, wyrażane w procentach słów przekraczających średnie (16) i wysokie (32) progi oraz pozostały średni margines korygujący w stosunku do maksymalnych wartości.
- Obrazy diagnostyczne pokazują wykryte markery, co powoduje wyrównanie skanowania i bitową mapę błędów.

Zestaw zawiera `calibration.pdf` i cztery odniesienia PNG. Analiza daje `report.json`, `markers.png`, `aligned.png` i `errors.png`.

### 13.2. Zweryfikowane wyniki

- [Testy odzyskiwania · EN](RECOVERY-EXPERIMENTS.md) · We wszystkich czterech próbach odzyskano pliki zgodne z oryginałami co do bajtu. W trzech użyto skanów Epson, w jednej obrazu cyfrowego zaszyfrowanego archiwum.
- Epson L3210 tests used grayscale PNGs at 600 dpi, Na pełnych arkuszach kalibracyjnych najgorzej było 26 Nieprawidłowe bajty na 4 kropki 7 at 5 kropki i 2 at 6 kropki. Seria ta doprowadziła do wyboru 5 punktów i średniej korekcji. Pierwsza seria kalibracji miała efektywną skalę około 92 %. Użyj 100 % dla nowych wydruków. Archiwa nie korzystają już z profilu 3-dot. Analizator nadal obsługuje starsze arkusze kalibracyjne.
- Skanery wytworzyły `julia.png` (111,175 bajtów, w tym odzysk z arkuszy 1 i 3 z brakującym arkuszem 2 oraz `пример.txt` (64 bajtów w prostych arkuszach). Patrz : [demo](demo/) dla oryginałów i PDF.
- Automatyczne testy obejmują format odzyskiwania plików PDF i mieszanych wejść PDF oraz skanowania szacunków arkusza danych dotyczących nazwy pliku i wyświetlania rozmiaru oraz poprawnych i nieprawidłowych haseł. Uruchom `cargo test --release --workspace` dla regularnego apartamentu. Uruchom `cargo test --release --workspace -- --include-ignored`, aby włączyć testy Epson, gdy `calibration-4dots.png`, `calibration-5dots.png`, `calibration-6dots.png`, `julia-5dots.png`, `p1.png`, `p3.png` i `simple.png` są dostępne lokalnie w `scans/`.
- Ubuntu 24.04 pakietów zostało zainstalowanych i uruchomionych z X11 i Wayland w ARM64 i emulowane AMD64 kontenerów. Obydwa przeczytały wszystkie trzy strony macOS demo PDF i odzyskały oryginalne pliki z skanów Epson macOS odzyskały `julia.png` ze stron 1 i 3 archiwów stworzonych przez oba Linux buduje archiwa. Pełny zaszyfrowany test podglądu z przydziałem 1 GiB Argon2id przebiegał tylko na macOS ze względu na ograniczoną pamięć Dockera.
- W Python odzyskany dekoder `julia.png` (111,175 bytes) from the Epson L3210 scan `julia-5dots.png` i oddzielnie od `p1.png` oraz `p3.png` bez arkusza 2, Odzyskał `пример.txt` (64 bajtów z `simple.png`. Wszystkie wyniki pasowały do oryginałów bajtów dla bajtów.

## 14. Decyzje otwarte

- Dzielenie dużych archiwów na niezależne grupy arkuszy.
- Testowanie drukowania duplexowego dla show przez support. Obecnie zaleca się drukowanie jednostronnie.
- Oddzielna karta passphrase drukowana pozostaje propozycją.

## 15. Podsumowanie definicji formatu v1

Patrz : [pełna specyfikacja](FORMAT.pl.md) dla wektorów testowych. Poniższe formuły obejmują tryb chroniony i kody współdzielonej korekty błędów.

**GF(2^8)** używa wielomianu `0x11D` i prymitywnego elementu `α = 2`.

**W arkuszu i nagłówku RS** używa systematycznego kodowania z generatorem `∏(x − α^i)` dla `i = 0..P−1`. Dane poprzedzają parytet, czyli najwyższy współczynnik stopnia zaawansowania. Skrócenie omit wiodących zer.

**Arkusz krzyżowy RS** używa macierzy Cauchy. Oblicz `parity[r] = Σ data[d] / ((D + r) ⊕ d)` bajtów przez bajt w GF(2^8).

**CRC32** wykorzystuje CRC-32/ISO-HDLC.

**Chroniony raster** wymiary to 4960 × 7016 pikseli. Obszar danych zaczyna się od (236, 472), a następnie `W = 4488` i `H = 6070`. Moduł `m` pikseli : `gw = floor(W/m)` i `gh = floor(H/m)`.

**Znaczniki synchronizacji** użyj `K = ceil((gw−7)/64)` i `L = ceil((gh−7)/64)`. Każdy marker zaczyna się od `x = min(64k, gw−7)`, `y = min(64l, gh−7)` dla `k = 0..K` i `l = 0..L`. Komórka znacznikowa Simpsondx Simpsondy Simpsons jest czarna, gdy `max(|dx−3|, |dy−3|) ≠ 2`.

**Chronione słowa kodowe** używa `M = (K+1)(L+1)`, `B = floor(floor((gw·gh − 49M)/8) / 255)`, `N = 255B` i `k = 255 − P`. Słowo `c` zawiera bajty `[c·k, (c+1)·k)`.

**Maskowanie** wykorzystuje strumień BLAKE3 XOF generowany z `file_id (16 bytes) || page_index (u16 BE)`. Zastosuj go w porządku fizycznej pozycji po połączeniu. Wypełnij zamienne bity po `N` bajtach bezpośrednio z tego samego strumienia.
