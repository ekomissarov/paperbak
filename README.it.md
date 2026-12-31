# PaperBak — Backup su carta e ripristino dei file da scansioni

[English](README.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · Italiano · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [Scarica](#download)

PaperBak è un programma gratuito e open source per creare backup offline su macOS e Ubuntu. Codifica un file in una griglia in bianco e nero all’interno di un PDF. Stampa le pagine in formato A4 e acquisiscile con uno scanner a 600 dpi per recuperare il file byte per byte.

![Stampa di julia.png su tre fogli A4 e ripristino esatto dalle scansioni a 600 dpi](docs/images/paperbak.png)

L’app desktop e lo strumento da riga di comando usano lo stesso formato di archivio v1. Puoi creare un backup su un sistema e ripristinarlo sull’altro.

> Traduzione automatica. In caso di dubbi, consulta la versione inglese. [English](README.md)

[PaperBak](paperbak-spec.it.md) · [FORMAT v1](FORMAT.it.md)

[Fogli di recupero](#how-many-recovery-sheets-do-i-need) · [macOS](#install-on-macos) · [Ubuntu](#install-on-ubuntu) · [Prova la demo](#try-it-without-a-printer) · [Stampa una copia](#make-and-test-a-paper-backup) · [Riga di comando](#command-line) · [Python](#recover-with-python)

<a id="download"></a>

## Scarica PaperBak 0.1.3

Scarica l'installatore e il checksum dalla stessa riga. Salvare entrambi i file in una cartella. Non serve Rust per installare un pacchetto precompilato.

| Sistema | Installatore | Checksum | Installazione |
|---|---|---|---|
| macOS 13+ · Apple Silicon | [PaperBak-0.1.3-macOS-arm64.dmg](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg.sha256) | [macOS](#install-on-macos) |
| Ubuntu 24.04 · Intel / AMD (amd64) | [paperbak_0.1.3_amd64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |
| Ubuntu 24.04 · ARM64 | [paperbak_0.1.3_arm64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |

[Note di rilascio e tutti i file](https://github.com/ekomissarov/paperbak/releases/tag/v0.1.3)

PaperBak 0.1.3 è disponibile in dieci lingue. Scegli la tua sotto «Aiuto» nella barra laterale.

| Creare una copia | Ripristinare e verificare |
|:---:|:---:|
| [![PaperBak — 2 fogli di dati e 1 di recupero](docs/images/screenshots/it-save.webp)](docs/images/screenshots/it-save.webp) | [![PaperBak — I fogli 1 e 3 bastano per una copia identica](docs/images/screenshots/it-restore.webp)](docs/images/screenshots/it-restore.webp) |
| 2 fogli di dati e 1 di recupero | I fogli 1 e 3 bastano per una copia identica |

È anche possibile aprire il [PDF di esempio](demo/parity-test.pdf) direttamente in PaperBak.

## Quali file conviene conservare su carta a lungo termine?

Puoi inserire una copia cartacea del file di configurazione di un dispositivo nel manuale di manutenzione. Al momento del ripristino, dalle scansioni otterrai il file con il nome salvato nell’archivio. Per le note brevi, la modalità Semplice consente anche di trascrivere i dati a mano.

Prova il ripristino dalla copia cartacea e conserva una copia digitale separata. Se l’app non fosse più disponibile, il [decodificatore indipendente in Python](#recover-with-python) permette di recuperare gli archivi v1 dalle scansioni o da un PDF di PaperBak.

> **PaperBak è progettato perché i dati durino più del programma.**
>
> Puoi recuperarli anche se il software originale, il codice sorgente e gli sviluppatori non sono più disponibili.

Conserva la guida insieme ai fogli. Servono abbastanza fogli leggibili, i parametri dell’archivio, le implementazioni degli algoritmi elencati e, per gli archivi cifrati, la password.

**Formato v1 e guida al ripristino offline** · [PDF/A-2b](docs/recovery/PaperBak-v1.it.pdf) · [Markdown](FORMAT.it.md) · [Prove di recupero · EN](RECOVERY-EXPERIMENTS.md)

## Scegliere una modalità

| | Compatta (predefinita) | Semplice |
|---|---|---|
| Il meglio per | Immagini, documenti e altri piccoli file binari | Note corte o dati che potrebbe essere necessario trascrivere a mano |
| Modalità CLI | `protected` | `simple` |
| Compressione | zstd | Nessuno |
| Cifratura | Su per impostazione predefinita, opzionale | Chiunque abbia un foglio può leggere il nome e i dati. |
| Capacità di default per scheda dati | 117,298 byte di dati di archivio compressi | 2,016 originale file bytes |
| Recupero | PaperBak ricostruisce e controlla l'intero file | PaperBak o trascrizione manuale utilizzando le istruzioni stampate |

<a id="how-many-recovery-sheets-do-i-need"></a>

## Quanti fogli di recupero servono?

**Aggiungi un foglio di recupero per ogni foglio che puoi permetterti di perdere.** Con 10 fogli di dati e 2 fogli di recupero, PaperBak può ripristinare il file da **10 fogli qualsiasi dei 12**. Puoi perdere due fogli dati, uno per tipo o entrambi i fogli di recupero. Se ne perdi tre, i nove rimasti non bastano per il recupero completo.

Ogni foglio di recupero combina le informazioni da tutti i fogli di dati. In entrambe le Compact e Simple, **correzione errore** ripara le celle danneggiate all'interno di un foglio. Se un foglio è ancora illeggibile dopo la correzione, conta come mancante. **Fogli di recupero** lasciare PaperBak ricostruire i dati mancanti dai fogli distinti e leggibili che rimangono. La scansione dello stesso foglio due volte conta ancora come un foglio.

Se il file prende 10 fogli di dati, ogni foglio di recupero aggiunge 10 % al lavoro di stampa.

| Fogli che puoi perdere | Fogli di recupero da aggiungere | Fogli totali | Carta extra |
|---|---:|---:|---:|
| Nessuno | 0 | 10 | 0% |
| Qualsiasi cosa 1 | 1 | 11 | 10% |
| Qualsiasi cosa 2 | 2 | 12 | 20% |
| Qualsiasi cosa 3 | 3 | 13 | 30% |
| Qualsiasi cosa 5 | 5 | 15 | 50% |

**Auto** non aggiunge fogli di recupero per un solo foglio dati e ne aggiunge uno per più fogli. Utilizza un conteggio fisso indipendentemente dalla dimensione dell'archivio. Per l'esempio 10 + 2, selezionare **2** manualmente o passare `--parity-pages 2` sulla riga di comando. L'archivio deve essere inserito in 255 fogli, compresi i fogli di recupero.

<a id="install-on-macos"></a>

## Installare su macOS

Il DMG è solo per Apple Silicon Mac. In Terminal, vai alla cartella contenente entrambi i download e verifica l'immagine del disco.

```sh
shasum -a 256 -c PaperBak-0.1.3-macOS-arm64.dmg.sha256
```

1. Se il controllo segnala `OK`, apri il file `.dmg`.
2. Trascina **PaperBak.app** in **Applicazioni**.
3. Espellere l'immagine del disco e lanciare **PaperBak** da Applicazioni.

La versione 0.1.3 è firmata localmente e non è stata notarizzata da Apple. Se macOS non può verificare lo sviluppatore e si fida della fonte, andare a **Impostazioni di sistema → Privacy e sicurezza** dopo il primo tentativo di lancio e selezionare **Aprire la porta** per PaperBak. Vedere [istruzioni di Apple](https://support.apple.com/en-us/102445).

### Costruire l'app macOS dalla fonte

Costruire l'applicazione da fonte su macOS 13 o più tardi. Hai bisogno di strumenti di linea di comando Apple' s e di una stalla corrente [Rust portautensili](https://www.rust-lang.org/tools/install) con Cargo. Se gli strumenti Apple mancano, eseguire `xcode-select --install` e finire prima l'installatore.

```sh
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-macos.sh
open dist/PaperBak.app
```

Lo script costruisce e localmente firma `dist/PaperBak.app`. Puoi trascinarlo nelle Applicazioni. La prima costruzione può scaricare dipendenze. Codifica e recupero lavoro offline. Scegli la lingua di interfaccia sottostante **Aiuto** nella barra laterale. L'app ricorda la tua scelta.

<a id="install-on-ubuntu"></a>

## Installare su Ubuntu

Eseguire `dpkg --print-architecture` e corrispondere al risultato (`amd64` o `arm64`) al [Scarica la tabella](#download). Per un'altra versione Ubuntu, [costruire il pacchetto localmente](#build-the-ubuntu-package).

Aprire un terminale nella cartella contenente i file `.deb` e `.sha256`. Questi comandi verificano il checksum e installano e lanciano PaperBak solo se corrisponde.

```sh
pkg="paperbak_0.1.3_$(dpkg --print-architecture).deb"
sha256sum -c "$pkg.sha256" && sudo apt install "./$pkg" && paperbak-gui
```

Il pacchetto include il GUI, CLI, Poppler PDF helper e il riferimento di formato v1. Puoi anche iniziare **PaperBak** dal menu delle applicazioni. Il comando terminale `paperbak` esegue il CLI. Sia X11 che Wayland utilizzano il portale di scelta dei file desktop. Su nativo Wayland, utilizzare **Scegli file** o **Aggiungi PDF o scansioni**. Drag and drop è disponibile su X11 e macOS. L'impostazione della lingua vive in `$XDG_CONFIG_HOME/paperbak/language`, predefinita a `~/.config/paperbak/language`. Utilizzare **Ctrl+V** per incollare una password. Il riferimento formato offline è in `/usr/share/doc/paperbak/`.

<a id="build-the-ubuntu-package"></a>

### Costruire il pacchetto Ubuntu

Installare un'attuale stabile [Rust portautensili](https://www.rust-lang.org/tools/install) con Cargo. Su Ubuntu Desktop, eseguire il seguente in un terminale. Costruisci come utente normale.

```sh
sudo apt update
sudo apt install git build-essential pkg-config python3 libpoppler-glib-dev libwayland-dev libxkbcommon-dev
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-ubuntu.sh
sudo apt install "./dist/paperbak_0.1.3_$(dpkg --print-architecture).deb"
```

Per lo sviluppo utilizzare `cargo run --locked --release -p paperbak-gui`. Il GUI ha bisogno di un driver OpenGL/ EGL funzionante e di un portale desktop XDG con un backend del file selectr. Consentire la memoria per il desktop, PDF rendering e scansioni oltre alla allocazione predefinita 1 GiB Argon2id per gli archivi crittografati. Il pacchetto installa il suo helper sotto `/usr/lib/paperbak/`. Tienilo con il GUI per l'importazione e l'anteprima PDF. Gli archivi utilizzano lo stesso formato v1 su entrambe le piattaforme.

<a id="try-it-without-a-printer"></a>

## Provare senza una stampante

Il repository include un non criptato [demo a tre fogli](demo/parity-test.pdf) contenente [julia.png](demo/julia.png). Due fogli tengono i dati e il terzo fornisce il recupero.

1. Apri **Ripristina**, fai clic su **Aggiungi PDF o scansioni** e seleziona `demo/parity-test.pdf`. Ogni pagina PDF appare come una riga separata.
2. Rimuovere la riga per **Pagina 2** utilizzando **×**. Questo lascia la scheda di dati 1 e il foglio di recupero 3. Il PDF su disco rimane intatto.
3. Controllare che l'applicazione identifica **julia.png** e segnala una dimensione di **111,175 byte**. Scegliere **Confronta con l’originale…** e selezionare `demo/julia.png` per controllare ogni byte senza salvare una copia.
4. Per mantenere il risultato, scegliere **Ripristina in cartella…** e selezionare una cartella vuota.

Puoi anche provare il [archivio singolo](demo/paperbak-test.pdf) o il [Esempio di testo Simple](demo/simple.pdf). Il recupero diretto PDF prova l'archivio. Per controllare la stampante e lo scanner, ripetere il test con fogli fisici.

<a id="make-and-test-a-paper-backup"></a>

## Fare e testare un backup di carta

1. **Scegli file.** In **Salva**, fare clic su **Scegli file**. Per un primo test, utilizzare `demo/julia.png`. L'app mostra capacità per foglio, i dati e il foglio di recupero conta, e il totale prima di esportare. Per diversi file, prima li in bundle in un archivio.
2. **Scegli le impostazioni.** Inizia con Compact, 5 punti e correzione media. Con l'immagine del campione, questo richiede un foglio. A 6 punti ci vogliono due fogli di dati più un foglio di recupero automatico. Le cellule più grandi sono più facili da scansionare ma tengono meno byte.
3. **Prepara il PDF.** Fare clic su **Prepara PDF**, registrare e confermare la passphrase, rivedere le pagine, quindi fare clic su **Salva PDF…**. Conservare la passphrase separatamente dalle lenzuola. **Una frase segreta persa non si può recuperare.**
4. **Stampa e scansiona.** Stampare unilaterale su A4 su scala 100 % e 600 dpi. Spegnere il salvataggio dell'inchiostro e la valorizzazione dell'immagine. Scansiona ogni pagina completa, compresi tutti i quattro segni d'angolo, in scala di grigio 8-bit a 600 o 1200 dpi. Salvare un PNG o TIFF per foglio. Disattivare ritagli automatici e correzioni.
5. **Verifica la copia cartacea.** In **Ripristina**, aggiungere solo le scansioni per questo test, in qualsiasi ordine. Per un archivio crittografato, inserire la passphrase e fare clic su **Sblocca / Apri**. Controllare il nome del file e la dimensione originale, quindi utilizzare **Confronta con l’originale…**. Un confronto riuscito conferma che le scansioni riproducono i byte originali.

Per il recupero successivo, l'applicazione desktop può combinare scansioni e PDF pagine dallo stesso archivio. Conta i fogli duplicati una volta. Un PaperBak PDF può contenere fino a 255 pagine ed essere fino a 128 MiB. L'applicazione supporta PaperBak ' s propria crittografia ma non può aprire un PDF bloccato con una password di documento separata. Scegliere **Annulla** durante l'importazione per arrestarsi dopo l'attività corrente. Sono disponibili i fogli già controllati.

### Precauzioni per il recupero

- L'applicazione desktop mantiene i blocchi di pagina decodificato in memoria. Salvare un file verificato utilizza gli stessi byte che hai previsto. Per sostituire una scansione, aggiungere nuovamente il suo percorso. Le pagine intestate vengono controllate contro la loro immagine originale allineata prima del riutilizzo.
- I campi di password scartano la storia di undo e ridisegnano. L'applicazione cancella le finestre di dialogo password e sbloccato i risultati crittografati dopo cinque minuti di inattività. Lasciando il Ripristino si cancella anche il risultato sbloccato. Tenere il passphrase separatamente.
- La decompressione automatica si ferma a 128 MiB. Per continuare con un archivio più grande, fare clic su **Sblocca / Apri**. Il limite di uscita completo è 1 GiB. Controllare il requisito di memoria Argon2 prima di aprire un archivio crittografato.
- I PDF importati sono resi da un processo locale separato con un bilancio 120-secondo CPU per documento, un timeout di inattività di 20-secondo socket e un limite di memoria 1 GiB (cane da orologio di memoria residente su macOS, limite di spazio di indirizzo su Linux). Questo limita i guasti, ma non fornisce una sandbox OS. Tenere aggiornati le librerie OS e PDF. Un controllo di byte di successo non stabilisce chi ha creato un archivio.
- Su macOS e Ubuntu nuovi file di output sono proprietari (0600), e le directory di output appena create sono private (0700). Le directory esistenti mantengono i loro permessi. I file di output vengono pubblicati solo dopo una scrittura e una sincronizzazione di successo, senza sostituire i file esistenti.
- L'applicazione richiede un nuovo nome se un nome memorizzato è nascosto o ambiguo. Il CLI accetta un unico nome di file visibile, ad esempio `./target/release/paperbak decode scans/p1.png scans/p3.png -o restored/copy --name recovered.png`. I contenuti dei file e il formato di archivio rimangono invariati.

### Capacità e limiti

La capacità Compact dipende dalla dimensione della cella e dalla quantità di correzione dell'errore. Ogni valore qui sotto è il numero di byte payload su una scheda di dati A4 a 600 dpi.

| Dimensione cella | Bassa | Media | Alta |
|---|---:|---:|---:|
| 4 punti | 196,458 | 183,306 | 157,002 |
| 5 punti | 125,714 | **117,298** | 100,466 |
| 6 punti | 87,235 | 81,395 | 69,715 |

L'applicazione utilizza decimale KB (1,000 byte). Compact conta il file compresso e i metadati, più un tag di autenticazione 16 byte quando crittografato. I file già compressi possono crescere leggermente. Il limite d'ingresso è 1 GiB, ma l'archivio elaborato deve ancora adattarsi all'interno di 255 fogli, compresi i fogli di recupero. Crittografia utilizza XChaCha20-Poly1305 con Argon2id, che utilizza 1 GiB di memoria per impostazione predefinita.

Simple utilizza la correzione media e memorizza i byte nel loro ordine originale. I nomi dei file più lunghi di 64 UTF-8 byte sono abbreviati. L'app mostra il nome che apparirà su carta.

| Dimensione cella | byte di dati per riga | Bytes per foglio |
|---|---:|---:|
| 1.0 mm (default) | 16 | 2,016 |
| 0.7 mm | 24 | 4,368 |
| 0.5 mm | 32 | 8,192 |

<a id="command-line"></a>

## Riga di comando

Il pacchetto Ubuntu comprende `paperbak`. Se l'hai installato, saltare il comando Cargo e sostituire `./target/release/paperbak` con `paperbak` in tutti gli esempi. Per una creazione di sorgenti, eseguire questi comandi dalla root del repository.

```sh
cargo build --locked --release -p paperbak
./target/release/paperbak --help
./target/release/paperbak encode demo/julia.png -o sample.pdf
```

Il comando predefinito visualizza cinque parole casuali dal bundle [EFF elenco delle parole](https://www.eff.org/files/2016/07/18/eff_large_wordlist.txt) e ti chiede di ripeterle. Su terminali compatibili il CLI utilizza lo schermo alternativo. Registrazione del terminale e cattura dello schermo può ancora registrare la frase. Le richieste di password richiedono un terminale interattivo.

| Opzione | Effetti |
|---|---|
| `--words 7` | Genera una frase di sette parole. La gamma consentita è 5 – 32. |
| `--own-password` | Prompt per la tua password due volte. |
| `--no-encrypt` | Tenere la compressione ma lasciare che chiunque con l'archivio lo legga. |
| `--module 5 --ecc medium` | Utilizzare le impostazioni di default Compact. Altre dimensioni sono 4 e 6 punti. Altri livelli di correzione sono `low` e `high`. |
| `--parity-pages 2` | Aggiungere due fogli di recupero. Utilizzare 0 per disabilitare i fogli di recupero. |

Il CLI legge **PNG o TIFF scansioni**. Utilizzare l'app desktop per l'importazione diretta PDF. Per riprodurre la demo di pagina mancante su carta, stampare pagine 1 e 3 di [parity-test.pdf](demo/parity-test.pdf) e salvare le scansioni come `scans/p1.png` e `scans/p3.png`.

```sh
./target/release/paperbak info scans/p1.png
./target/release/paperbak verify scans/p3.png scans/p1.png --original demo/julia.png
./target/release/paperbak decode scans/p3.png scans/p1.png -o restored/parity
```

`info` legge un foglio ' s intestazione. `verify` confronta i byte decodificato senza scrivere un file. `decode` scrive a una directory. Archivio esportazione e recupero rifiutano di sovrascrivere i file esistenti. Trattare i file recuperati da fonti non familiari con cura.

<a id="recover-with-python"></a>

## Recupero con Python

Scarica [paperbak_restore.py](recovery/paperbak_restore.py) per recuperare v1 Compact e Simple archivi da PNG, TIFF o PDF senza l'app o Rust. Lo script è disponibile separatamente nel repository. Gli installatori 0.1.3 non lo includono.

Per provare senza stampante, eseguire questi comandi dalla root del repository su macOS o Ubuntu con Python 3.10 o versioni successive e `venv`.

Questo esempio utilizza Python 3.12. Per un'altra versione supportata, sostituire `python3.12` con il corrispondente comando interprete. Creare l'ambiente una volta. In ogni nuovo terminale, eseguire `source .venv/bin/activate` dalla radice del progetto.

```sh
python3.12 -m venv .venv
source .venv/bin/activate
python -m pip install numpy 'Pillow>=9.1' pypdfium2 zstandard 'cryptography>=44'
python recovery/paperbak_restore.py -o restored/demo demo/parity-test.pdf
cmp demo/julia.png restored/demo/julia.png
```

Se `cmp` termina senza messaggi con codice 0, tutti i 111,175 byte coincidono. Per le scansioni servono NumPy e Pillow, per i PDF pypdfium2, per gli archivi compressi zstandard e per quelli cifrati cryptography con supporto per Argon2id. Lo script include BLAKE3, quindi il pacchetto `blake3` è facoltativo.

Se hai solo fogli 1 e 3 da questo esempio, sostituire i tuoi percorsi di scansione qui sotto. Foglio 3 fornisce i dati di recupero per foglio 2.

```sh
python recovery/paperbak_restore.py -o restored/scans scans/p1.png scans/p3.png
```

Se hai scaricato solo lo script, sostituisci `recovery/paperbak_restore.py` con la sua posizione. È possibile passare una cartella invece di singoli file. Input e output predefinito nella directory corrente. Utilizzare una cartella vuota separata con `-o` e ingressi fidati. Il rendering PDF funziona in un processo separato senza una sandbox completa OS.

Ogni archivio ha bisogno di almeno un intestazione leggibile. Se il numero di un foglio senza intestazione Simple è ambiguo, utilizzare `--page 2=unknown.png`. I numeri di foglio iniziano a 1. Il prompt degli archivi crittografati per la passphrase. I fogli insufficienti Simple possono produrre [file di recupero parziali](#incomplete-simple-archives) e lo stato di uscita 1.

## Leggi un foglio Simple a mano

Il [Simple demo](demo/simple.pdf) codifica un [64-byte UTF-8 file di testo](demo/пример.txt). Ogni foglio porta istruzioni in inglese e russo. È possibile generare una copia nuova con il seguente comando.

```sh
./target/release/paperbak encode --mode simple --module 1.0mm demo/пример.txt -o manual.pdf
```

1. Inizia alla riga 001 del blocco DATA. Ogni gruppo di otto celle rappresenta un byte. Da sinistra a destra i pesi sono 128, 64, 32, 16, 8, 4, 2 e 1. Aggiungere i pesi delle cellule nere.
2. Nel primo gruppo, le celle due e quattro sono nere. Il risultato è `01010000`, o 64 + 16 = 80, esadecimale `50`, la lettera **P**. Il prossimo gruppo dà `41`, la lettera **A**.
3. Scrivere ogni byte come due cifre di esagonale, tra cui `00` per un gruppo vuoto. Leggete a sinistra a destra, poi in alto verso il basso. Il gruppo più a destra XOR controlla la riga. XOR di tutti i gruppi compreso che il check byte dovrebbe dare zero. Lascia il byte di controllo fuori dal file.
4. La prima riga dovrebbe leggere `50 41 50 45 52 42 41 4B 20 53 49 4D 50 4C 45 0A`. Quattro righe di 16 byte completano questo esempio. Conservare i UTF-8 byte originali.
5. Per i file più grandi, leggere DATA fogli in ordine. Salta i Reed–Solomon blocchi e PARITY fogli. Stop alla lunghezza del file stampato. Per trasformare le coppie di esagonali in un file, eseguire `xxd -r -p bytes.hex > manual-copy.txt`. Confronta il suo hash BLAKE3 con il valore stampato.

<a id="incomplete-simple-archives"></a>

### Archivi incompleti Simple

Se entrambe le copie dell'intestazione su un foglio sono illeggibili, PaperBak ha bisogno di almeno un'intestazione valida altrove nell'archivio. Può dedurre una singola posizione mancante. Per casi ambigui, inserire il numero di pagina stampata nell'app o utilizzare `--page` con `decode`.

```sh
./target/release/paperbak decode p1.png p3.png --page 2=p2.png -o restored/set
```

Se i fogli di recupero non possono coprire i dati mancanti, Simple può salvare un file che termina nel `.partial` e una mappa corrispondente `.partial.json` mentre si segnala un errore. I range mancanti contengono zero e le gamme incerte contengono byte non verificate. Tenere sempre la mappa con il file. La mappa è scritta per primo. Se solo una mappa rimane dopo un'interruzione, riprovare in una nuova directory. La dimensione visualizzata è la lunghezza originale completa. Compact restituisce solo un file completo e verificato.

## Calibrare la stampante e lo scanner

Le scansioni di calibrazione `scans/calibration-4dots.png`, `scans/calibration-5dots.png` e `scans/calibration-6dots.png` contengono modelli di prova. Utilizzare `analyze` per questi fogli. Per il recupero di un foglio singolo, utilizzare `scans/julia-5dots.png`. Queste scansioni di Epson sono file locali esclusi dal repository.

Aprire **Calibrazione** nell'app o eseguire i seguenti comandi. Il secondo comando controlla l'analizzatore contro un'immagine di riferimento senza stampare nulla.

```sh
./target/release/paperbak generate -o calibration
./target/release/paperbak analyze calibration/quick.png -o report/reference
```

Aprire il generato `calibration/calibration.pdf`. La pagina 1 confronta tre dimensioni delle celle. Pagine 2 – 4 test 4, 5 e 6 punti su tutta la pagina. Inizia con le pagine 1 e 3. Scansionare separatamente e utilizzare una directory di report fresca per ogni esecuzione. Entrambi i comandi di calibrazione si rifiutano di sovrascrivere gli output esistenti.

```sh
./target/release/paperbak analyze scans/calibration-5dots.png -o report/scan-01
```

- `report.json` registra i tassi di errore, rilevati marcatori e conta errori per 255-byte codeword. `max_errors` è il conteggio peggiore. `margin` è 16 meno che il conteggio. `over_limit` e `over_limit_high` conteggio parole superiori a 16 e 32 errori rispettivamente.
- `markers.png` mostra segni di sincronizzazione rilevati e mancanti. `aligned.png` mostra la scansione in scala di grigi allineata. `errors.png` segna bit errati in nero.

Se il margine è vicino allo zero, prova le cellule più grandi o la correzione più forte. Ripeti il test a pagina intera. Sul progetto' s Epson L3210, 5 punti con correzione media ha funzionato bene a 600 dpi. Controllare il proprio hardware prima di scegliere un'impostazione più densa.

## Sviluppo e riferimenti

```sh
cargo test --locked --release --workspace
cargo clippy --locked --release --workspace --all-targets -- -D warnings
```

Il [flusso di lavoro di sicurezza](.github/workflows/security.yml) controlla macOS e Ubuntu costruisce e RustSec consiglieri su spinte, richieste di tiro e un calendario settimanale. Eseguire `cargo audit --deny warnings` localmente con il controllo del carico installato.

Il macOS build script predefinito per la firma ad hoc locale. Per la distribuzione, impostare `PAPERBAK_SIGN_IDENTITY` a uno sviluppatore ID Application identity. Lo script firma l'helper e l'app. La distribuzione al di fuori del Mac App Store richiede anche un passo di notarizzazione separato prima della pubblicazione.

Ubuntu CI costruisce pacchetti Debian nativi, li installa e lancia il GUI sotto Xvfb e Weston senza testa. Dopo aver installato il pacchetto, riproducilo con `sudo apt install xvfb xauth xdotool weston desktop-file-utils dbus-x11 libgl1-mesa-dri` e `dbus-run-session -- ./scripts/test-ubuntu.sh`.

I test che richiedono le scansioni locali di Epson sono saltati per impostazione predefinita. Eseguire `cargo test --locked --release --workspace -- --include-ignored` per includerli quando le scansioni sono disponibili. La specifica del progetto ([English](paperbak-spec.en.md) · [Русский](paperbak-spec.md)) elenca i file richiesti. Il riferimento del formato v1 ([English](FORMAT.en.md) · [Русский](FORMAT.md)) include il layout e i vettori di prova. Simple fogli usano [Liberation Mono](crates/core/fonts/LICENSE_LIBERATION) per il testo cirillico.

### Traslazionare l'interfaccia

Una creazione di sorgenti utilizza le preferenze della lingua di sistema fino a quando non si sceglie una lingua manualmente. L'inglese e' il fallback. L'applicazione incorpora traduzioni al momento della costruzione. Cambiare la lingua dell'interfaccia lascia fogli stampati e il formato v1 invariato.

Per aggiungere una lingua, copia [en.json](locales/en.json) a `locales/<code>.json` (ad esempio, `nl.json`). Imposta `locale.name` sul nome della lingua nella lingua stessa. Traduci i valori, mantenendo intatti i tasti e i segnaposto come `{0}` e `{0:.2}`. Puoi riordinare i segnaposto. Vedere [ru.json](locales/ru.json) per esempio ed eseguire `cargo test --locked --release -p paperbak-gui`. La ricostruzione aggiunge automaticamente la lingua al selettore.

## Licensing

PaperBak è libera e open source. Il codice sorgente è disponibile sotto il [MIT License](LICENSE).

Il [formato di archivio specifica](FORMAT.it.md), compresi i suoi vettori di prova, è dedicato al pubblico dominio sotto [CC0 1.0 Universal](LICENSE-CC0). È possibile utilizzarlo per costruire e testare un decoder indipendente senza fare affidamento sull'app PaperBak.

I componenti di terze parti conservano le proprie licenze. Il font in bundle Liberation Mono è distribuito sotto il [SIL Open Font License 1.1](crates/core/fonts/LICENSE_LIBERATION).

[Noto Sans SC](crates/gui/fonts/OFL.txt) · SIL Open Font License 1.1

## Supporto

PaperBak è gratuito da usare. Le donazioni volontarie sono i benvenuti.

| Criptovaluta | Rete | Indirizzo del portafoglio |
|---|---|---|
| Bitcoin (BTC) | Bitcoin | `bc1qylpg50j5aqmuw3vjst499ca6lar8kpgthae0dk` |
| Ether (ETH) | Ethereum | `0xa8900c012c3CB51b71C1A135a77d5A8e15999e6C` |
| Solana (SOL) | Solana | `6RCHo3tqCpa8aacL9ZRPC6JPxfSRPB13uDCdPknox2c1` |
| Toncoin (TON) | TON | `UQA5MRLYZUrgEo8Guc9hBZdLyaAqgE5bl4rMpXsiVEIxYAhj` |
