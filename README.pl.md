# PaperBak — Kopie zapasowe na papierze i odzyskiwanie plików ze skanów

[English](README.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Italiano](README.it.md) · Polski · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [Pobierz](#download)

PaperBak to bezpłatny program o otwartym kodzie źródłowym do tworzenia kopii zapasowych offline w systemach macOS i Ubuntu. Zapisuje plik w dokumencie PDF w postaci siatki czarnych i białych pól. Wydrukuj strony na papierze A4, a następnie zeskanuj je w rozdzielczości 600 dpi, aby odzyskać plik bajt po bajcie.

![Wydruk pliku julia.png na trzech arkuszach A4 i dokładne odtworzenie ze skanów w 600 dpi](docs/images/paperbak.png)

Aplikacja graficzna i narzędzie wiersza poleceń korzystają z tego samego formatu archiwum v1. Kopię utworzoną w jednym systemie możesz odtworzyć w drugim.

> Tłumaczenie automatyczne. W razie wątpliwości sprawdź wersję angielską. [English](README.md)

[PaperBak](paperbak-spec.pl.md) · [FORMAT v1](FORMAT.pl.md)

[Arkusze odzyskiwania](#how-many-recovery-sheets-do-i-need) · [macOS](#install-on-macos) · [Ubuntu](#install-on-ubuntu) · [Wypróbuj demo](#try-it-without-a-printer) · [Drukuj kopię](#make-and-test-a-paper-backup) · [Wiersz poleceń](#command-line) · [Python](#recover-with-python)

<a id="download"></a>

## Pobierz PaperBak 0.1.3

Pobierz instalatora i sumę kontrolną z tego samego wiersza. Zapisz oba pliki w jednym folderze. Do instalacji gotowego pakietu nie jest potrzebny Rust.

| System | Instalator | Suma kontrolna | Instalacja |
|---|---|---|---|
| macOS 13+ · Apple Silicon | [PaperBak-0.1.3-macOS-arm64.dmg](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg.sha256) | [macOS](#install-on-macos) |
| Ubuntu 24.04 · Intel / AMD (amd64) | [paperbak_0.1.3_amd64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |
| Ubuntu 24.04 · ARM64 | [paperbak_0.1.3_arm64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |

[Wydanie notatek i wszystkich plików](https://github.com/ekomissarov/paperbak/releases/tag/v0.1.3)

PaperBak 0.1.3 obsługuje dziesięć języków. Wybierz język na pasku bocznym pod przyciskiem „Pomoc”.

| Tworzenie kopii | Odzyskiwanie i weryfikacja |
|:---:|:---:|
| [![PaperBak — 2 arkusze danych i 1 zapasowy](docs/images/screenshots/pl-save.webp)](docs/images/screenshots/pl-save.webp) | [![PaperBak — Arkusze 1 i 3 wystarczyły do odtworzenia identycznego pliku](docs/images/screenshots/pl-restore.webp)](docs/images/screenshots/pl-restore.webp) |
| 2 arkusze danych i 1 zapasowy | Arkusze 1 i 3 wystarczyły do odtworzenia identycznego pliku |

Możesz też otworzyć [przykładowy PDF](demo/parity-test.pdf) bezpośrednio w PaperBak.

## Jakie pliki warto przechowywać na papierze przez lata?

Do instrukcji serwisowej urządzenia możesz dołączyć wydruk pliku konfiguracyjnego. Po zeskanowaniu kartek odzyskasz plik pod nazwą zapisaną w archiwum. W przypadku krótkich notatek tryb „Prosty” umożliwia też ręczne przepisanie danych.

Sprawdź, czy możesz odzyskać plik z wydruku, i zachowaj osobną kopię cyfrową. Jeśli aplikacja przestanie być dostępna, [niezależny dekoder w Pythonie](#recover-with-python) pozwoli odtworzyć archiwum v1 ze skanów lub pliku PDF utworzonego w PaperBak.

> **Dane mają przetrwać sam program PaperBak.**
>
> Możesz je odzyskać nawet wtedy, gdy program, jego kod źródłowy i twórcy nie będą już dostępni.

Zachowaj instrukcję razem z wydrukami. Potrzebujesz wystarczającej liczby czytelnych arkuszy, parametrów archiwum, implementacji opisanych algorytmów i hasła w przypadku zaszyfrowanych archiwów.

**Format v1 i instrukcja odzyskiwania danych offline** · [PDF/A-2b](docs/recovery/PaperBak-v1.pl.pdf) · [Markdown](FORMAT.pl.md) · [Testy odzyskiwania · EN](RECOVERY-EXPERIMENTS.md)

## Wybór trybu

| | Kompaktowy (domyślnie) | Prosty |
|---|---|---|
| Najlepsze dla | Obrazy Dokumentacja i inne małe pliki binarne | Krótkie notatki lub dane, które mogą wymagać ręcznego zapisywania |
| Tryb CLI | `protected` | `simple` |
| Kompresja | zstd | Brak |
| Szyfrowanie | Domyślnie opcjonalne | Nikt z arkuszem nie może odczytać nazwy i danych. |
| Domyślna pojemność na arkusz danych | 117,298 bajtów skompresowanych danych archiwalnych | 2,016 oryginalnych bajtów plików |
| Odzyskiwanie | PaperBak rekonstruuje i sprawdza cały plik | PaperBak lub manualna transkrypcja przy użyciu drukowanych instrukcji |

<a id="how-many-recovery-sheets-do-i-need"></a>

## Ile arkuszy odzyskiwania potrzeba?

**Dodaj jeden arkusz odzyskiwania na każdy arkusz, którego utratę chcesz zabezpieczyć.** Z 10 arkuszami danych i 2 arkuszami odzyskiwania PaperBak może przywrócić plik z **dowolnych 10 z 12 arkuszy**. Możesz stracić dwa arkusze danych, po jednym z każdego rodzaju lub oba arkusze odzyskiwania. Po utracie trzech arkuszy pozostałe dziewięć nie wystarczy do pełnego odzyskania pliku.

Każda karta odzyskiwania łączy informacje ze wszystkich kart danych. W Compact i Simple **Korekta błędów** naprawa uszkodzonych komórek w arkuszu. Jeżeli arkusz jest nadal nieczytelny po korekcji, to oznacza, że brakuje **Arkusze odzyskiwania** niech PaperBak odtworzyć brakujące dane z odrębnych czytelnych arkuszy, które pozostają niezmienione. Skanowanie tego samego arkusza dwa razy wciąż liczy się jako jeden arkusz.

Jeśli Twój plik pobiera 10 arkuszy danych, każdy arkusz odzyskiwania dodaje 10 % do zadania drukowania.

| Arkusze, które można stracić | Arkusze odzysku do dodania | Łącznie arkuszy | Papier dodatkowy |
|---|---:|---:|---:|
| Brak | 0 | 10 | 0% |
| Wszystkie 1 | 1 | 11 | 10% |
| Wszystkie 2 | 2 | 12 | 20% |
| Wszystkie 3 | 3 | 13 | 30% |
| Wszystkie 5 | 5 | 15 | 50% |

**Auto** nie dodaje arkusza odzyskiwania przy jednym arkuszu danych, a przy większej liczbie dodaje dokładnie jeden. Używa stałej liczby niezależnie od rozmiaru archiwum. Dla przykładu 10 + 2 wybierz **2** ręcznie lub podaj `--parity-pages 2` na linii poleceń. Archiwum musi mieścić się w 255 arkuszach, w tym arkuszach odzysku.

<a id="install-on-macos"></a>

## Zainstaluj na macOS

DMG jest tylko dla Apple Silicon Mac. W Terminalu przejdź do folderu zawierającego oba pliki do pobrania i zweryfikuj obraz dysku.

```sh
shasum -a 256 -c PaperBak-0.1.3-macOS-arm64.dmg.sha256
```

1. Jeśli kontrola zgłosi `OK`, otwórz plik `.dmg`.
2. Przeciągnij **PaperBak.app** do **Wnioski**.
3. Wyrzuć obraz dysku i uruchom **PaperBak** z aplikacji.

Wersja 0.1.3 jest podpisana lokalnie i nie została notarialnie przez Apple. Jeśli macOS nie może zweryfikować dewelopera i ufasz źródłowi, przejdź do **Ustawienia systemu → Bezpieczeństwo prywatności** po pierwszej próbie uruchomienia i wybierz **Otwórz w każdym razie** dla PaperBak. Patrz : [instrukcje Apple](https://support.apple.com/en-us/102445).

### Zbuduj aplikację macOS ze źródła

Zbuduj aplikację ze źródła na macOS 13 lub później. Potrzebne są narzędzia linii poleceń Apple ' a s oraz bieżąca stabilizacja [Rust łańcuch narzędzi](https://www.rust-lang.org/tools/install) z Cargo. Jeżeli brakuje narzędzi Apple ' a, uruchom `xcode-select --install` i zakończ installer jako pierwszy.

```sh
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-macos.sh
open dist/PaperBak.app
```

Scenariusz buduje i lokalnie oznacza `dist/PaperBak.app`. Możesz go przeciągnąć do aplikacji. Pierwsza budowa może pobierać zależności. Kodowanie i odzyskiwanie pracy offline. Wybierz język interfejsu poniżej **Pomoc** w pasku bocznym. Aplikacja zapamiętuje Twój wybór.

<a id="install-on-ubuntu"></a>

## Zainstaluj na Ubuntu

Uruchom `dpkg --print-architecture` i dopasuj wynik (`amd64` lub `arm64`) do [Tabela pobierania](#download). Za kolejne wydanie Ubuntu, [budować pakiet lokalnie](#build-the-ubuntu-package).

Otwórz terminal w folderze zawierającym pliki `.deb` i `.sha256`. Polecenia te weryfikują sumę kontrolną i instalują i uruchamiają PaperBak tylko wtedy, gdy pasuje do sumy kontrolnej.

```sh
pkg="paperbak_0.1.3_$(dpkg --print-architecture).deb"
sha256sum -c "$pkg.sha256" && sudo apt install "./$pkg" && paperbak-gui
```

Pakiet zawiera GUI, CLI, Poppler PDF helper i v1 format odniesienia. Możesz również uruchomić **PaperBak** z menu aplikacji. Polecenie terminala `paperbak` działa na CLI. Zarówno X11 jak i Wayland używają pulpitu wybierającego portal. Na rodzimej Wayland, użyj **Wybierz plik** lub **Dodaj PDF lub skany**. Przeciągnij i upuść jest dostępny na X11 i macOS. Język żyje w `$XDG_CONFIG_HOME/paperbak/language`, nie spełniając `~/.config/paperbak/language`. Użyj **Ctrl+V**, aby wkleić hasło. Odniesienie do formatu offline znajduje się w `/usr/share/doc/paperbak/`.

<a id="build-the-ubuntu-package"></a>

### Zbuduj pakiet Ubuntu

Zainstaluj stałą [Rust łańcuch narzędzi](https://www.rust-lang.org/tools/install) z Cargo. Na Ubuntu Desktop Designerskie uruchomić następujące w terminalu Designers. Zbuduj jako normalny użytkownik.

```sh
sudo apt update
sudo apt install git build-essential pkg-config python3 libpoppler-glib-dev libwayland-dev libxkbcommon-dev
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-ubuntu.sh
sudo apt install "./dist/paperbak_0.1.3_$(dpkg --print-architecture).deb"
```

Do celów rozwoju `cargo run --locked --release -p paperbak-gui`. GUI potrzebuje pracującego sterownika OpenGL Adresat EGL oraz XDG pulpitu z funkcją wyboru plików. Pozwól pamięci dla pulpitu renderowania PDF i skanowania oprócz domyślnej alokacji 1 GiB Argon2id dla szyfrowanych archiwów. Paczka instaluje swój pomocnik pod `/usr/lib/paperbak/`. Zachowaj go z GUI dla PDF importu i podglądu. Archiwa używają tego samego formatu v1 na obu platformach.

<a id="try-it-without-a-printer"></a>

## Spróbuj bez drukarki

Repozytorium zawiera nieszyfrowane [demo z trzech arkuszy](demo/parity-test.pdf) zawierające [julia.png](demo/julia.png). Dwie arkusze zawierają dane, a trzecia dostarcza informacji o odzyskaniu.

1. Otwórz **Odzyskaj**, kliknij **Dodaj PDF lub skany** i wybierz `demo/parity-test.pdf`. Każda strona PDF pojawia się jako osobny wiersz.
2. Usuń wiersz dla **Strona 2** używając **×**. Pozostaje to arkusz danych 1 i karta odzysku 3. PDF na dysku pozostaje nienaruszony.
3. Sprawdź, czy aplikacja identyfikuje **julia.png** i podaje wielkość **111,175 bajtów**. Wybierz **Porównaj z oryginałem…** i wybierz `demo/julia.png`, aby sprawdzić każdy bajt bez zapisywania kopii.
4. Aby utrzymać wynik, wybierz **Odzyskaj do folderu…** i wybierz pusty folder.

Można również spróbować [archiwum pojedynczego arkusza](demo/paperbak-test.pdf) lub [Simple przykład tekstu](demo/simple.pdf). Bezpośrednie PDF testy odzyskiwania archiwum. Aby sprawdzić drukarkę i skaner controller powtórzyć test z arkuszami fizycznymi.

<a id="make-and-test-a-paper-backup"></a>

## Wykonać i przetestować kopię zapasową papieru

1. **Wybierz plik.** W **Zapisz** kliknij **Wybierz plik**. Do pierwszego badania należy użyć `demo/julia.png`. Aplikacja pokazuje pojemność na arkusz zwiększa ilość danych i odzyskiwania arkusza i suma przed wywozem. Dla kilku plików, najpierw je włącz do jednego archiwum.
2. **Wybierz ustawienia.** Zacznij od Compact, 5 kropek i średniej korekty. Z próbki obrazu jest to zajmuje jeden arkusz. Przy 6 kropek potrzeba dwóch arkuszy danych plus jeden automatyczny arkusz odzyskiwania. Większe komórki są łatwiejsze do skanowania, ale trzymać mniej bajtów.
3. **Przygotuj PDF.** Kliknij **Przygotuj PDF**, nagrywaj i potwierdzaj passphrase Review strony Następnie kliknij **Zapisz PDF…**. Przechowywać hasło oddzielnie od arkuszy **Utraconej frazy nie można odzyskać.**
4. **Wydrukuj i zeskanuj.** Drukuj pojedynczo na A4 w 100 % skali i 600 dpi. Wyłączcie dopasowanie do edytora zakładki Edycja zapisu i powiększenie obrazu. Przeskanuj każdą pełną stronę, w tym wszystkie cztery znaki narożne, w 8-bitowej skali szarości w 600 lub 1200 dpi. Zapisz jeden PNG lub TIFF na arkusz. Wyłącz automatyczne ucinanie i korekty.
5. **Sprawdź papierową kopię.** W **Odzyskaj**, dodać tylko skany do tego testu. Dla szyfrowanego archiwum wpisz hasło i kliknij **Odblokuj / Otwórz**. Sprawdź nazwę pliku i jego oryginalny rozmiar, a następnie użyj **Porównaj z oryginałem…**. Udane porównanie potwierdza, że skany odtworzyły oryginalne bajty.

Dla późniejszego odzyskania, aplikacja pulpitu może łączyć skany i PDF stron z tego samego archiwum. Liczy się duplikat arkuszy raz. PaperBak PDF może zawierać do 255 stron i być do 128 MiB. Aplikacja obsługuje szyfrowanie PaperBak EADE s, ale nie może otworzyć PDF zablokowanego oddzielnym hasłem dokumentu. Wybierz **Anuluj** podczas importu, aby zatrzymać się po bieżącym zadaniu. Już sprawdzone arkusze pozostają dostępne.

### Zabezpieczenia przy odzyskiwaniu

- Aplikacja pulpitu przechowuje dekodowane bloki stron w pamięci. Zapisywanie zweryfikowanego pliku używa tych samych bajtów, które oglądałeś. Aby zastąpić skanowanie, dodaj jego ścieżkę ponownie. Beznagłówkowe strony są sprawdzane pod kątem ich oryginalnego dopasowanego obrazu przed ponownym użyciem.
- Pola haseł odrzucają cofnięcie i przetworzenie historii. Aplikacja oczyszcza dialogi z hasłem i odblokowuje zaszyfrowane wyniki po pięciu minutach nieaktywności. Leaving Restore również oczyszcza odblokowany wynik. Zachowaj passphrase oddzielnie.
- Automatyczna dekompresja zatrzymuje się na 128 MiB. Aby kontynuować z większym archiwum kliknij **Odblokuj / Otwórz**. Pełna granica wynosi 1 GiB. Przed otwarciem zaszyfrowanego archiwum sprawdź wymagania pamięciowe Argon2.
- Importowane PDF są renderowane przez oddzielny proces lokalny z 120-sekunda CPU budżetu na dokument Deliga 20-sekunda deaktywacji gniazda i 1 GiB limit pamięci Deliver Memory Watchdog na macOS, limit miejsca adresu na Linux). To ogranicza awarie, ale nie zapewnia OS piaskownica. Utrzymuj swoje OS i PDF biblioteki na bieżąco. Udane sprawdzenie bajtów nie określa, kto stworzył archiwum.
- Na macOS i Ubuntu nowych plików wyjściowych są tylko właścicielami (0600) i nowo utworzone katalogi wyjściowe są prywatne (0700). Istniejące katalogi zachowują swoje uprawnienia. Pliki wyjściowe są publikowane tylko po udanym zapisu i synchronizacji bez wymiany istniejących plików.
- Aplikacja prompts dla nowej nazwy, jeśli przechowywana nazwa jest ukryta lub dwuznaczna. CLI akceptuje jedną widoczną nazwę pliku na przykład `./target/release/paperbak decode scans/p1.png scans/p3.png -o restored/copy --name recovered.png`. Zawartość pliku i format archiwum pozostają niezmienione.

### Pojemność i ograniczenia

Compact Pojemność zależy od wielkości komórki i kwoty korekty błędów. Każda z poniższych wartości to liczba bajtów ładunkowych na jednym A4 arkuszu danych przy 600 dpi.

| Rozmiar komórki | Niska | Średnia | Wysoka |
|---|---:|---:|---:|
| 4 pkt | 196,458 | 183,306 | 157,002 |
| 5 pkt | 125,714 | **117,298** | 100,466 |
| 6 pkt | 87,235 | 81,395 | 69,715 |

Aplikacja używa ułamków dziesiętnych KB (1,000 bajtów. Compact oblicza skompresowany plik i metadane plus 16-bajtowy znacznik uwierzytelniania po zaszyfrowaniu. Już skompresowane pliki mogą nieznacznie rosnąć. Limit wejściowy wynosi 1 GiB, ale przetworzone archiwum nadal musi mieścić się w 255 arkuszach, w tym arkusze odzysku. Szyfrowanie używa XChaCha20-Poly1305 z Argon2id, co domyślnie używa 1 GiB pamięci.

Simple wykorzystuje średnią korektę i przechowuje bajty w oryginalnej kolejności. Nazwy plików dłuższe niż 64 UTF-8 bajtów są skrócone. Aplikacja pokazuje nazwę, która pojawi się na papierze.

| Rozmiar komórki | bajty danych na wiersz | bajty na arkusz |
|---|---:|---:|
| 1.0 mm Domyślnie | 16 | 2,016 |
| 0.7 mm | 24 | 4,368 |
| 0.5 mm | 32 | 8,192 |

<a id="command-line"></a>

## Wiersz poleceń

Pakiet Ubuntu zawiera `paperbak`. Jeśli zainstalowano polecenie Neapol Cargo i zastąpić `./target/release/paperbak` `paperbak` we wszystkich przykładach. Dla źródła build support komendy te uruchamiane są z głównego repozytorium.

```sh
cargo build --locked --release -p paperbak
./target/release/paperbak --help
./target/release/paperbak encode demo/julia.png -o sample.pdf
```

Domyślne polecenie wyświetla pięć losowych słów z dołączonego [EFF lista słów](https://www.eff.org/files/2016/07/18/eff_large_wordlist.txt) i prosi o powtórzenie ich. Na kompatybilnych terminalach CLI korzysta z alternatywnego ekranu. Rejestrowanie terminali i przechwytywanie ekranu może nadal zapisywać wyrażenie. Hasło podpowiedzi wymagają interaktywnego terminala.

| Opcja | Efekt |
|---|---|
| `--words 7` | Wygeneruj frazę z siedmiu słów. Dozwolony zakres to 5–32 słowa. |
| `--own-password` | Prompt dla własnego hasła dwukrotnie. |
| `--no-encrypt` | Zachowaj kompresję, ale niech każdy z archiwum przeczyta ją. |
| `--module 5 --ecc medium` | Użyj domyślnych ustawień Compact, inne rozmiary to 4 i 6 punktów, inne poziomy korekcji to `low` i `high`. |
| `--parity-pages 2` | Dodaj dwa arkusze odzysku : Użyj 0, aby wyłączyć arkusze odzysku. |

CLI odczytuje **PNG lub TIFF skany**. Użyj aplikacji pulpitu do bezpośredniego importu PDF. Aby odtworzyć brakujące demo na papierze drukuj strony 1 i 3 z [parity-test.pdf](demo/parity-test.pdf) i zapisać skany jako `scans/p1.png` i `scans/p3.png`.

```sh
./target/release/paperbak info scans/p1.png
./target/release/paperbak verify scans/p3.png scans/p1.png --original demo/julia.png
./target/release/paperbak decode scans/p3.png scans/p1.png -o restored/parity
```

`info` odczytuje jeden arkusz s nagłówka `verify` porównuje dekodowane bajty bez zapisu pliku `decode` pisze do katalogu. Archiwum eksportu i odzyskiwania odmówić nadpisania istniejących plików. Treat pliki odzyskane z nieznanych źródeł z opieki.

<a id="recover-with-python"></a>

## Odzyskiwanie za pomocą Pythona

Pobierz [paperbak_restore.py](recovery/paperbak_restore.py), aby odzyskać v1 Compact i Simple archiwów z PNG, TIFF lub PDF bez aplikacji lub Rust. Skrypt jest dostępny oddzielnie w repozytorium. Instalatory 0.1.3 nie zawierają go.

Aby spróbować bez drukarki, uruchom te polecenia z głównego repozytorium na macOS lub Ubuntu z Python 3.10 lub później i `venv`.

Ten przykład wykorzystuje Python 3.12. Dla innej obsługiwanej wersji zastąp `python3.12` odpowiednim poleceniem tłumacza. Utwórz środowisko po potwierdzeniu. W każdym nowym terminalu uruchom `source .venv/bin/activate` z projektu root.

```sh
python3.12 -m venv .venv
source .venv/bin/activate
python -m pip install numpy 'Pillow>=9.1' pypdfium2 zstandard 'cryptography>=44'
python recovery/paperbak_restore.py -o restored/demo demo/parity-test.pdf
cmp demo/julia.png restored/demo/julia.png
```

Jeśli `cmp` zakończy się kodem 0 bez komunikatu, wszystkie 111,175 bajtów są zgodne. Do skanów potrzebne są NumPy i Pillow, do PDF pypdfium2, do skompresowanych archiwów zstandard, a do zaszyfrowanych cryptography z obsługą Argon2id. Skrypt zawiera implementację BLAKE3, więc pakiet `blake3` jest opcjonalny.

Jeśli posiadasz tylko arkusze 1 i 3 z tego przykładu zastępuj własne ścieżki skanowania poniżej. Arkusz 3 dostarcza dane dotyczące odzysku dla arkusza 2.

```sh
python recovery/paperbak_restore.py -o restored/scans scans/p1.png scans/p3.png
```

Jeśli ściągniesz tylko skrypt zastąp `recovery/paperbak_restore.py` z jego lokalizacją. Możesz przekazać folder zamiast pojedynczych plików. Domyślne wejście i wyjście do bieżącego katalogu. Użyj oddzielnego pustego folderu z `-o` i zaufanymi wejściami. PDF renderowanie przebiega w oddzielnym procesie bez pełnego OS piaskownica.

Każde archiwum potrzebuje co najmniej jednego czytelnego nagłówka. Jeżeli liczba arkusza bez głowy Simple jest niejednoznaczna, użyj `--page 2=unknown.png`. Numery arkuszy zaczynają się od 1. Szyfrowane pliki tekstowe dla passphrase support. Niewystarczające Simple arkusze mogą produkować [częściowe pliki odzyskiwania](#incomplete-simple-archives) i status wyjścia 1.

## Przeczytaj ręcznie arkusz Simple

[Simple demo](demo/simple.pdf) koduje [64-bajt UTF-8 plik tekstowy](demo/пример.txt). Każdy arkusz zawiera instrukcje w języku angielskim i rosyjskim. Możesz wygenerować świeżą kopię z następującym poleceniem :.

```sh
./target/release/paperbak encode --mode simple --module 1.0mm demo/пример.txt -o manual.pdf
```

1. Zacznij od wiersza 001 z bloku DATA. Każda grupa ośmiu komórek reprezentuje jeden bajt. Wagi od lewej do prawej wynoszą 128, 64, 32, 16, 8, 4, 2 i 1. Dodaj wagi czarnych komórek.
2. W pierwszej grupie komórki dwa i cztery są czarne. Wynikiem jest `01010000`, czyli 64 + 16 = 80, szesnastkowy `50`, litera **P**. Następna grupa daje `41`, litera **A**.
3. Zapisz każdy bajt jako dwie cyfry szesnastkowe, w tym `00` dla pustej grupy. Czytaj od lewej do prawej i od góry do dołu. Najbardziej poprawna grupa XOR sprawdza wiersze. XOR ze wszystkich grup, w tym ten bajt sprawdzający, powinien dać zero. Pozostaw bajt kontrolny w pliku.
4. Pierwszy wiersz powinien brzmieć `50 41 50 45 52 42 41 4B 20 53 49 4D 50 4C 45 0A`. Cztery wiersze 16 bajtów wypełniają ten przykład. Zachowaj oryginalne UTF-8 bajtów.
5. Dla większych plików czytaj DATA arkusze w kolejności. Pomiń Reed–Solomon bloków i PARITY arkuszy. Zatrzymaj się na wydrukowanej długości pliku. Aby zamienić pary hex w plik support `xxd -r -p bytes.hex > manual-copy.txt`. Porównaj jego BLAKE3 hash z drukowaną wartością.

<a id="incomplete-simple-archives"></a>

### Niekompletne archiwa Simple

Jeżeli obie kopie nagłówka na arkuszu są nieczytelne, to PaperBak potrzebuje co najmniej jednego ważnego nagłówka w innym miejscu w archiwum. Może wywnioskować jedną brakującą pozycję. W przypadku niejednoznacznych przypadków należy wpisać numer strony wydrukowanej w aplikacji lub użyć `--page` z `decode`.

```sh
./target/release/paperbak decode p1.png p3.png --page 2=p2.png -o restored/set
```

Jeśli arkusze odzyskiwania nie mogą pokryć brakujących danych, Simple może zapisać plik kończący się na `.partial` i pasującą mapą `.partial.json` przy zgłaszaniu błędu. Brakujące zakresy zawierają zera, a niepewne zakresy zawierają niezweryfikowane bajty. Zawsze zachować mapę z pliku. Mapa jest napisana jako pierwsza. Jeśli tylko mapa pozostaje po przerwaniu próby w nowym katalogu. Wyświetlany rozmiar jest pełną oryginalną długością. Compact zwraca tylko kompletny plik zweryfikowany.

## Kalibracja drukarki i skanera

Skanowanie kalibracyjne `scans/calibration-4dots.png`, `scans/calibration-5dots.png` i `scans/calibration-6dots.png` zawierają wzory testowe. Użyj `analyze` do tych arkuszy. Do jednorazowego odzyskiwania arkusza należy użyć `scans/julia-5dots.png`. Te skany Epsona są lokalnymi plikami wyłączonymi z repozytorium.

Otwórz **Kalibracja** w aplikacji lub uruchom następujące polecenia. Drugie polecenie sprawdza analizator pod kątem obrazu odniesienia bez drukowania niczego co jest istotne.

```sh
./target/release/paperbak generate -o calibration
./target/release/paperbak analyze calibration/quick.png -o report/reference
```

Otwórz wygenerowany `calibration/calibration.pdf`. Strona 1 porównuje trzy rozmiary komórek. Strony 2 Adresaci 4 Test 4, 5 i 6 kropki na całej stronie. Zacznij od stron 1 i 3. Przeskanuj każdy z osobna i użyj nowego katalogu raportów dla każdego uruchomienia. Oba polecenia kalibracji odmawiają nadpisania istniejących wyjść.

```sh
./target/release/paperbak analyze scans/calibration-5dots.png -o report/scan-01
```

- `report.json` rekordowe poziomy błędów wykryte znaczniki i liczby błędów na 255-bajtowe słowo kodowe hasłem `max_errors` jest najgorszą liczbą `margin` to 16 minus ta liczba znaczników `over_limit` i `over_limit_high` oznacza, odpowiednio, błędy przekraczające 16 i 32.
- `markers.png` pokazuje wykryte i brakujące znaki synchronizacji `aligned.png` pokazuje wyrównany skan szarości `errors.png` oznacza nieprawidłowe bity w kolorze czarnym.

Jeśli margines jest blisko zera, spróbuj większe komórki lub silniejsza korekcja. Powtórzyć pełen test na stronie rozdzielczej. W sprawie projektu s Epson L3210, 5 kropki ze średnią korekcji pracował dobrze w 600 dpi, Sprawdź swój własny sprzęt przed wybraniem ustawienia gęstszego.

## Rozwój i odniesienia

```sh
cargo test --locked --release --workspace
cargo clippy --locked --release --workspace --all-targets -- -D warnings
```

[przepływ pracy w zakresie bezpieczeństwa](.github/workflows/security.yml) sprawdza macOS i Ubuntu buduje i RustSec doradców na popychanie prośby o ciągnięcie i tygodniowy harmonogram. Uruchom `cargo audit --deny warnings` lokalnie z zainstalowanym audytem ładunku.

macOS build script domyślnie lokalnych ad hoc podpisów. Do dystrybucji zestaw `PAPERBAK_SIGN_IDENTITY` do programisty ID Identyfikacja aplikacji. Skrypt podpisuje pomoc i aplikację. Dystrybucja poza Mac App Store wymaga również osobnego notarializacji przed publikacją.

Ubuntu CI buduje natywne pakiety Debiana, które je instalują i uruchamia GUI pod Xvfb i bez głowy Weston. Po zainstalowaniu pakietu odtworzyć to z `sudo apt install xvfb xauth xdotool weston desktop-file-utils dbus-x11 libgl1-mesa-dri` i `dbus-run-session -- ./scripts/test-ubuntu.sh`.

Testy, które wymagają lokalnych skanów Epson są pomijane domyślnie. Uruchom `cargo test --locked --release --workspace -- --include-ignored`, aby włączyć je, gdy skanowanie są dostępne. Specyfikacja projektu ([English](paperbak-spec.en.md) · [Русский](paperbak-spec.md)) zawiera wymagane pliki. Odniesienie do formatu v1 ([English](FORMAT.en.md) · [Русский](FORMAT.md)) zawiera układ i wektory testowe. Simple arkusze używają [Liberation Mono](crates/core/fonts/LICENSE_LIBERATION) dla tekstu cyrylicy.

### Tłumaczenie interfejsu

Build source wykorzystuje preferencje językowe systemu aż do wyboru języka ręcznie. Angielski jest zapasowym potwierdzeniem. Aplikacja osadza tłumaczenia w czasie budowy. Zmiana języka interfejsu liści drukowanych arkuszy i v1 format bez zmian.

Aby dodać język supporter [en.json](locales/en.json) do `locales/<code>.json` supports na przykład supports `nl.json`) supports. W polu `locale.name` podaj nazwę języka w tym języku. Przetłumacz wartości, które przechowują klucze i uchwyty, takie jak `{0}` i `{0:.2}` nienaruszone. Możesz ponownie zamówić placeholders. Zob. przykład [ru.json](locales/ru.json) i uruchom `cargo test --locked --release -p paperbak-gui`. Odbudowa automatycznie dodaje język do selektora.

## Licencjonowanie

PaperBak jest darmowy i otwarty źródło. Kod źródłowy jest dostępny w ramach [MIT License](LICENSE).

[specyfikacja formatu archiwum](FORMAT.pl.md), w tym jego wektory testowe są przeznaczone dla domeny publicznej w ramach [CC0 1.0 Universal](LICENSE-CC0). Można go używać do budowy i testowania niezależnego dekodera bez polegania na aplikacji PaperBak.

Komponenty stron trzecich zachowują własne licencje. Czcionka dołączona do zestawu Liberation Mono jest rozprowadzana w ramach [SIL Open Font License 1.1](crates/core/fonts/LICENSE_LIBERATION).

[Noto Sans SC](crates/gui/fonts/OFL.txt) · SIL Open Font License 1.1

## Wsparcie

PaperBak jest wolny do stosowania. Dobrowolne darowizny są mile widziane.

| Kryptowaluta | Sieć | Adres portfela |
|---|---|---|
| Bitcoin (BTC) | Bitcoin | `bc1qylpg50j5aqmuw3vjst499ca6lar8kpgthae0dk` |
| Ether (ETH) | Ethereum | `0xa8900c012c3CB51b71C1A135a77d5A8e15999e6C` |
| Solana (SOL) | Solana | `6RCHo3tqCpa8aacL9ZRPC6JPxfSRPB13uDCdPknox2c1` |
| Toncoin (TON) | TON | `UQA5MRLYZUrgEo8Guc9hBZdLyaAqgE5bl4rMpXsiVEIxYAhj` |
