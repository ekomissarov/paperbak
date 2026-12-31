# PaperBak — Specifica del progetto v0.7

[English](paperbak-spec.en.md) · [Русский](paperbak-spec.md) · [Deutsch](paperbak-spec.de.md) · [Français](paperbak-spec.fr.md) · [Español](paperbak-spec.es.md) · [Português (Brasil)](paperbak-spec.pt-BR.md) · Italiano · [Polski](paperbak-spec.pl.md) · [Українська](paperbak-spec.uk.md) · [简体中文](paperbak-spec.zh-CN.md)

> Traduzione automatica. In caso di dubbi, consulta la versione inglese. [English](paperbak-spec.en.md)

PaperBak memorizza un file in un PDF di A4 fogli. Può recuperare il file da scansioni di fogli stampati. L'applicazione desktop per macOS e Ubuntu accetta anche l'originale PaperBak PDF.

Questo documento descrive l'app 0.1.2 e CLI, più il decoder standalone Python. Il formato dell'archivio rimane **v1**. Vedere il [formato specificazione](FORMAT.it.md) per regole di codifica, coordinate e vettori di prova, e il [README](README.it.md) per istruzioni ed esempi di costruzione. Le sezioni 13 – 14 coprono prove eccezionali e decisioni future.

## 1. Obiettivi e portata

- Le interfacce di riga di comando e grafica condividono una libreria core.
- Le due modalità sono `protected` (default) e `simple`.
- L'attrezzatura di destinazione è una normale stampante monocromatica e uno scanner flatbed al consumatore.
- La prima versione esclude i codici a colori, la cattura della fotocamera del telefono e più file di input per lavoro. Bloccare più file in un archivio di catrame prima.

## 2. Modalità

| | protected | simple |
|---|---|---|
| Compressione | zstd | Nessuno |
| Cifratura | Abilitato a meno che non diversamente abili con `--no-encrypt` | Nessuno |
| Dimensione del modulo | 4, 5 o 6 punti a 600 dpi | 0.5 / 0.7 / 1.0 mm |
| Predefinito | 5 punti (0.21 mm) | 1.0 mm |
| Disposizione di byte | Interleader | Dati sequenziali |
| Recupero manuale | No | Sì |

## 3. Disposizione della lamiera comune

L'area stampabile è 190 × 277 mm con 10 mm margini. Un modulo nero rappresenta 1 e un modulo bianco rappresenta 0.

```text
[■]───── header (copy 1) ─────[□]   10 mm
│                               │
│           data area           │  257 mm
│                               │
[□]───── header (copy 2) ─────[□]   10 mm
```

- **Indicatori d'angolo** misura 7 × 7 mm. La sinistra superiore è nera solida. Gli altri seguono la regola del marcatore di sincronizzazione nella sezione 15 con 1 mm celle. Questo consente al decoder di determinare l'orientamento.
- **Intestazioni leggibili in macchina** utilizza sempre 0.5 mm moduli in modo che il decoder possa leggerli prima di conoscere i parametri del foglio. Una colonna rappresenta un byte con il bit più significativo in alto. Ciascuna delle due copie misura 117 × 4 mm.
  - Una copia è valida se il suo CRC corrisponde dopo la correzione Reed–Solomon (RS). Rifiutare la scansione se entrambe le copie sono valide ma diverse.
  - Se nessuna copia è leggibile, ottenere campi comuni da altri fogli nell'archivio. Questo richiede un archivio multi-foglio. In `protected`, prova i valori del candidato `page_index` fino a RS riesce, dal momento che la maschera dipende dall'indice. Nel `simple`, non c'è maschera. Inferire il numero solo quando un foglio senza intestazione rimane e esattamente un numero tra tutti i D + R fogli manca. In caso contrario, inserire il numero stampato con `--page` o il campo numero foglio nel GUI. Solo il controllo finale `payload_hash` conferma tale foglio.
- **Testo sotto ogni intestazione** dà il nome del programma, la versione del formato, il file ID, il numero del foglio e il conteggio totale del foglio. I numeri stampati iniziano a 1 e il campo di intestazione `page_index` inizia a 0. Nel `protected`, il nome del file viene omesso dalla stampa.

## 4. Intestazione del foglio

Tutti gli interi multi-byte usano l'ordine di byte big-endian.

| Campo di applicazione | Byte | Designazione |
|---|---|---|
| magic | 4 | `PBAK` |
| version | 1 | 1 |
| mode | 1 | 0 = simple, 1 = protected |
| flags | 1 | simple → 0 · protected → 0 (legacy), 1 (zstd), 3 (zstd + Cifratura) |
| module_id | 1 | 1 (riservato) · 2–4 → 4 / 5 / 6 puntini · 5–7 → 0.5 / 0.7 / 1.0 mm |
| ecc_parity | 1 | Parità byte per codice |
| file_id | 16 | Identificatore casuale |
| page_index | 2 | Indice zero-based, con fogli di parità dopo i fogli di dati |
| data_pages | 2 | D |
| parity_pages | 2 | R |
| payload_len | 8 | Lunghezza del carico |
| payload_hash | 32 | BLAKE3 del carico utile, incluso il tag per cifrato |
| page_hash | 16 | Prima 16 byte del BLAKE3 digerimento del blocco della lamiera (sezione 5.2) |
| name_len | 1 | Utilizzato solo in semplice, zero in protetto |
| name | 64 | Zero-paggiunta UTF-8. In semplice, troncare a un limite di carattere a al massimo 64 byte. Conservare le estensioni più brevi di 60 byte, compreso il punto |
| salt | 16 | Argon2id |
| nonce | 24 | XChaCha20-Poly1305 |
| argon_m_kib | 4 | Memoria |
| argon_t | 1 | Passi |
| argon_p | 1 | Parallelismo |
| crc32 | 4 | Copre tutti i campi precedenti |

L'intestazione contiene 202 byte più 32 byte di Reed–Solomon parity, per un totale di 234 byte. Senza crittografia, i campi di sale, nonce e Argon2 sono zero.

## 5. Correzione errore

### 5.1. All'interno di un foglio

Reed–Solomon codificare oltre GF(2^8) utilizza codewords di al massimo 255 byte. L'opzione `--ecc` seleziona il livello di correzione.

| Livello | I byte di Parità | Errori di byte corretti per codice |
|---|---|---|
| Bassa | 16 | 8 |
| medio (default) | 32 | 16 (circa 6 %) |
| Alta | 64 | 32 (circa 12 %) |

### 5.2. Correzione tra fogli

Reed–Solomon codifica di cancellazione utilizza D fogli di dati e R fogli di parità, con D + R ≤ 255. Eventuali R fogli possono essere persi. Set R con `--parity-pages R`. Per impostazione predefinita R = 1 quando D ≥ 2 e 0 altrimenti. Pad la scheda dati finale con zero. Per capacità di foglio `C`, `D = max(1, ceil(payload_len / C))`. Anche un file vuoto nel `simple` ha una scheda di dati.

Computo `page_hash` sul blocco `C`-byte dopo codifica cross-sheet, incluso zero imbottitura su fogli di dati, prima di aggiungere la parità di foglio interno, interleaving o mascheramento. Applicare la stessa regola a fogli di parità. Computo `payload_hash` senza imbottitura.

Tratta un foglio il cui `page_hash` non riesce a cancellare. Utilizzare la parità o una nuova scansione per recuperarlo.

Un archivio è costituito da un singolo gruppo. Per un dato R il carico massimo è `(255 − R) × C`. Con R = 1 e media correzione, si tratta di 46.6 MB a 4 punti, 29.8 MB a 5 punti e 20.7 MB a 6 punti. In semplice con R = 1 i limiti sono 512,064 byte a 1.0 mm e 2,080,768 byte a 0.5 mm. La compressione in protetto può ospitare un file originale più grande. Le letture di ingresso sono limitate a 1 GiB in byte protette e 2,088,960 in modo semplice. PaperBak controlla anche il limite D + R dopo la lettura.

## 6. Modalità protetta

### 6.1. Codifica del gasdotto

```text
[name_len u16][name][size u64][blake3 32][file bytes]
  → zstd (level 19)
  → XChaCha20-Poly1305 (if encryption is enabled)
  → split into sheets and add parity sheets
  → within-sheet RS → interleaving → masking → raster
```

### 6.2. Cifratura

- Dedicare la chiave con Argon2id versione 0x13 utilizzando un sale da 16 byte. I default sono m = 1 GiB, t = 3 e p = 4.
- XChaCha20-Poly1305 utilizza un nonce casuale 24 byte.
- AAD comprende magia, versione, modalità, bandiere, file_id, sale, nonce e i parametri Argon2.
- Per impostazione predefinita, generare un 5-word passphrase dal 7,776-word EFF elenco (circa 64 bit). L'archivio non contiene alcuna copia della passphrase. L'uscita CLI può rimanere in scorrimento terminale. L'utente reinserisce il passphrase prima dell'esportazione PDF. Selezionare 5 a 32 parole nel GUI o con `--words` nel CLI.
- Gli utenti possono fornire la propria password. Normalizzarlo a Unicode NFC prima della derivazione chiave. Avvertire le password deboli.
- Il tag di autenticazione 16-byte segue il testo cifrato e conta verso `payload_len`.
- Utilizzare `zeroize` per cancellare la password, la chiave derivata e i principali buffer di dati quando rilasciato. Cancellazione completa delle copie detenute dalle librerie, il OS e il terminal non possono essere garantiti. I campi di password scartano la storia di undo e ridisegnano.
- **Una password dimenticata non si può recuperare.**

Tenere la password separata dal PDF e fogli stampati. Chiunque con una copia di un archivio non criptato può leggere il suo contenuto.

### 6.3. Griglia

- Utilizzare un raster 1-bit esattamente 600 dpi.
- I marcatori di sincronizzazione sono quadrati concentrici che misurano 7 × 7 moduli ad intervalli di 64 moduli. Allineare i marcatori più esterni con i bordi della zona.
- Riempire la riga di moduli liberi per riga, il bit più significativo prima.
- **Interleader** posti byte `i` di `N = 255 × B` a `(i × s) mod N`. Scegliere `s` come il primo coprime intero a N a partire da `floor(N × 6180339887 / 10^10)`. Qui `i = c × 255 + j` per codeword `c` e byte `j`.
- **Masking** si applica XOR con il flusso BLAKE3 XOF generato da `file_id || page_index` per evitare grandi aree uniformi.
- Riempire l'area rimanente dopo `N` byte con lo stesso flusso.

### 6.4. Capacità per foglio dati

| Modulo | basso, KB | medio, KB | alto, KB |
|---|---:|---:|---:|
| 4 punti | 196.458 | 183.306 | 157.002 |
| 5 punti | 125.714 | 117.298 | 100.466 |
| 6 punti | 87.235 | 81.395 | 69.715 |

1 KB = 1000 byte. Misure di capacità payload byte. In protetto, calcolare D utilizzando la lunghezza effettiva del contenitore compresso più 16 byte quando crittografato. In semplice, utilizzare la lunghezza del file originale. I fogli di recupero aumentano il conteggio del foglio senza modificare la capacità di ogni foglio di dati.

## 7. Modalità Simple

### 7.1. Principi

- Il payload è il file byte originale senza un contenitore o una maschera.
- Ogni foglio visualizza il nome del file, la lunghezza e BLAKE3 digerire nel testo utilizzando un carattere incorporato con supporto Cyrillic.
- Tutti gli elementi utilizzano grafica vettoriale.
- Senza maschera, i segni di riferimento devono essere indipendenti dai dati. Le squame nere solide su entrambi i lati hanno una zecca ad ogni riga. Le scale a colonna segnano i confini dei byte in alto, in basso e in ogni 32 righe. I quadrati di riferimento bianchi e neri forniscono campioni di contrasto. I fogli rimangono leggibili anche se ogni byte è `0x00` o `0xFF`.

### 7.2. Griglia

- Un byte occupa 8 moduli orizzontali con il bit più significativo sulla sinistra. Una sottile linea di guida scorre verso il centro del 1-module gap tra byte.
- Il campo di riga è 1.5 moduli, con un divisore più spesso ogni 8 righe.
- I numeri di riga decimali appaiono sulla sinistra.
- La colonna finale contiene il XOR di tutti i byte di dati nella riga. È supplementare ai conti byte nella tabella.
- Le righe di dati vengono prima, seguita da un blocco separato Reed–Solomon.

RS codewords sono gruppi logici. Data byte `i` appartiene alla parola `i mod B` e rimane in vigore su carta. Parity byte `j` della parola `c` occupa la posizione `j × B + c` nel blocco di parità. Utilizzare `B = ceil(C / 223)`. Riempire posizioni inutilizzate (8 byte a 0.7 mm) con zeri e includerli nella riga XOR.

| Modulo | Bytes per fila | Remi dei dati | Remi di parità | Dati per foglio |
|---|---|---|---|---|
| 1.0 mm | 16 | 126 | 20 | 2016 byte |
| 0.7 mm | 24 | 182 | 27 | 4368 byte |
| 0.5 mm | 32 | 256 | 37 | 8192 byte |

Simple utilizza sempre la correzione di errore medio.

### 7.3. Lettura manuale

Ogni foglio include brevi istruzioni in russo e inglese.

> Ogni riga contiene byte. Ogni gruppo di 8 celle rappresenta un byte. Nero significa 1 e bianco significa 0. Da sinistra a destra i pesi delle cellule sono 128, 64, 32, 16, 8, 4, 2 e 1. Leggi le righe dall'alto al basso, byte da sinistra a destra e fogli in ordine numerico. Omettere l'ultimo gruppo in ogni riga, che controlla gli altri gruppi utilizzando XOR. Salta il blocco Reed–Solomon e i fogli di parità. Stop dopo il numero di byte mostrato nel campo della lunghezza del file.

## 8. Rust decoder

1. Convertire la sorgente in scala di grigi. Per i PDF il GUI utilizza CoreGraphics su macOS e Poppler /Cairo su Ubuntu per elaborare ogni pagina separatamente in memoria a 4960 × 7016 pixel. Non scrive PNG intermedi su disco.
2. Normalizzare il contrasto, determinare l'orientamento dai marcatori dell'angolo e allineare il foglio. Leggi entrambe le copie dell'intestazione come descritto nella sezione 3.
3. In aree protette, perfezionare le posizioni dei marcatori di sincronizzazione, interpolare gli offset e determinare una soglia dalla distribuzione della luminosità del campione. Rimuovere la maschera, invertire la permutazione e correggere RS errori. In semplice, traccia zecche su entrambi i lati, leggere byte per riga, controllare il XOR e correggere le parole di codice logico RS.
4. Verificare le ciglia di fogli. Accettare fogli da un singolo archivio in qualsiasi ordine e contare duplicati una volta. Interrompere l'assemblaggio se i parametri di archivio conflitto. Se possibile, includere fogli senza intestazione prima di recuperare i blocchi mancanti dalla parità.
5. Verificare l'imbottitura zero e `payload_hash`. In protetto, decrittografare e decomprimere il contenitore come necessario e verificare il nome del file, la lunghezza e BLAKE3 digerire del file. In semplice, l'hash payload è già l'hash del file.

Supporti protetti solo recupero completo. In semplice, se un'intestazione è conosciuta, ma sono leggibili troppi fogli, risparmiando tentativi di scrivere due file e rapporti di recupero incompleto. Anteprima e confronto con l'originale non creare questi file.

- `<name>.partial` mantiene la lunghezza originale e gli offset, sostituendo i byte mancanti con zero.
- `<name>.partial.json` record varia come `{offset, len, page, reason}`. Il motivo `missing_page` indica zero riempimento. La ragione `uncorrectable` indica un valore registrato ma incerto.

### 8.1. Limiti di ingresso e salvaguardie

- Argon2id parametri devono soddisfare m ≤ 4 GiB, t ≤ 10 e p ≤ 16.
- La dimensione di scansione più breve deve essere di almeno 2400 pixel. L'area massima è 200 megapixel. Un set può contenere fino a 1000 sorgenti, contando ogni PDF pagina separatamente.
- Il GUI accetta PaperBak PDF fino a 128 MiB ciascuno con 1 a 255 pagine. Supporta la crittografia del carico utile PaperBak ma non può aprire documenti bloccati da password PDF.
- Tra i duplicati con un valido `page_hash`, selezionare la copia con i pochi byte corretti.
- Il decoder zstd legge una cornice con una finestra di al massimo 128 MiB, verifica la dimensione dichiarata e rifiuta i file più grandi di 1 GiB.
- I nomi dei file di output devono essere senza percorso UTF-8 stringhe di 1 a 255 byte. Rifiuta `.`, `..`, separatori di percorso, colon e caratteri di controllo. Simple applica la regola di tronca aggiuntiva nella sezione 4.
- PDF esportazione, recupero e calibrazione scrivere e sincronizzare un file temporaneo prima di pubblicarlo senza sostituire un percorso esistente. Su macOS e Ubuntu, i permessi sono limitati a 0600 per i nuovi file e 0700 per le nuove directory. Scrivi la mappa prima per risultati parziali. Se interrotti solo con la mappa presente, riprovare in una nuova directory.
- I nomi nascosti, i controlli bidirezionali invisibili e le terminazioni ambigue dei nomi di file richiedono un nome di sostituzione sicuro prima di salvare. Utilizzare `decode --name FILE_NAME` nel CLI o il rinominare la finestra di dialogo nel GUI. Le intestazioni Legacy rimangono leggibili secondo le regole originali.
- Un processo separato `paperbak-render` gestisce i PDF di input. Ogni documento ha un bilancio 120-secondo CPU. I/O volte fuori dopo 20 secondi senza progresso. Su macOS l'aiutante controlla periodicamente la memoria residente ed esce sopra 1 GiB. Il Linux l'aiutante limita il suo spazio di indirizzo a 1 GiB, disabilita le discariche di nucleo e imposta no_new_privs. Linux anteprime dei PDF generati utilizzano lo stesso helper. Un processo separato non fornisce l'isolamento completo OS.
- La decompressione automatica si ferma a 128 MiB. La scelta esplicita di **Sblocca / Apri** permette la decompressione fino a 1 GiB. Per gli archivi crittografati, il GUI visualizza Argon2id requisiti di memoria prima dell'ingresso della password.

### 8.2. decodificatore indipendente Python

[paperbak_restore.py](recovery/paperbak_restore.py) recupera entrambi i profili v1 senza Rust, Cargo o una copia installata di PaperBak. Vedere il [configurazione ed esempi](README.it.md#recover-with-python) nel README. I limiti della sezione 8.1 si applicano all'implementazione Rust.

- Lo script accetta PNG, TIFF, PDF e ingressi directory. Esso raggruppa fogli per campi di intestazione condivisi e mantiene il duplicato verificato con le poche correzioni.
- Per i fogli protetti, tiene traccia dei cambi di limite delle celle lungo le righe e le colonne utilizzando i segni di sincronizzazione come ancoraggi. Per Simple, segna byte appartenenti a codewords non corretti.
- Ogni archivio richiede almeno un intestazione leggibile. Per fogli protetti con intestazioni mancanti, il decoder prova indici utilizzando la maschera e correzione di errore. Per Simple, si riferisce al numero quando un foglio sconosciuto e una posizione aperta rimangono. In caso contrario, fornire `--page N=SCAN` per ogni foglio di un unico archivio. I numeri iniziano a 1. L'hash carico di pagamento completo conferma le assegnazioni provvisorie.
- Le scansioni possono contenere fino a 200 megapixel con un lato più corto di almeno 1,000 pixel. I PDF possono contenere fino a 255 pagine. Un processo PDFium separato rende pagine di scala grigia a 600 dpi fino a 40 megapixel. Ogni invocazione ha un timeout 35-secondo. Questo processo non ha una sandbox completa OS.
- Utilizzare una directory di output separata su un filesystem che supporta collegamenti duri. Lo script scrive e sincronizza un file temporaneo prima di pubblicarlo senza sostituire un percorso esistente. I nuovi file hanno la modalità `0600` su macOS e Linux. Per l'output completo, salta i file identici e aggiunge un suffisso numerico quando il contenuto differisce.
- Exit status 0 significa che tutti gli archivi riconosciuti sono stati recuperati. Gli input non leggibili possono essere ignorati. Quando Simple fogli sono insufficienti, lo script scrive la mappa e i dati descritti nella sezione 8 e restituisce 1. Gli archivi protetti non producono alcun output parziale.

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

- `encode` accetta le dimensioni delle celle `4`, `5` o `6` in protetto e `0.5mm`, `0.7mm` o `1.0mm` in semplice. Scegliere 0 a 254 fogli di recupero soggetti a D + R ≤ 255. Simple supporta solo la correzione media e l'uscita non crittografata.
- `decode`, `info` e `verify` accettano PNG e TIFF scansioni. Il GUI supporta l'importazione PDF. L'ingresso della password è interattivo. L'accenno `--page` nel `decode` utilizza una numerazione basata.
- `info` legge un'intestazione singola. Esso riporta la lunghezza del carico utile in protetto e anche il nome del file e la dimensione originale in semplice. `verify` confronta i byte recuperati con l'originale senza salvare un file.
- `generate` crea un set di calibrazione in `calibration` per impostazione predefinita. `analyze` elabora una singola scansione di calibrazione e salva i risultati in `report` per impostazione predefinita. La forma lunga di `-o` è `--output`.

## 10. App desktop per macOS e Ubuntu

Le costruzioni di origine offrono dieci lingue in un dropdown. Il selettore di lingua appare sotto **Aiuto**. L'applicazione memorizza la scelta in `~/Library/Application Support/PaperBak/language` su macOS. Su Linux utilizza `$XDG_CONFIG_HOME/paperbak/language` o `~/.config/paperbak/language` per impostazione predefinita. Tutto il trattamento è locale. Lettura, compressione, creazione PDF, elaborazione pagina, recupero e Argon2id eseguire in compiti di sfondo.

Nella fonte corrente costruisce il GUI utilizza [JSON cataloghi](locales/). Un codice di lingua salvato prende la priorità. Al primo lancio l'app controlla macOS preferenze di lingua o Linux variabili locali, provando prima il tag esatto e poi un tag meno specifico (ad esempio, `ru-RU` → `ru`). L'inglese e' il fallback.

La build incorpora i cataloghi e rifiuta le chiavi duplicate o sconosciute, i valori vuoti e i parametri di formattazione incompatibili. Le stringhe mancanti ricadono in inglese e falliscono il test di completezza di traduzione in CI. La lingua dell'interfaccia non influisce sulle istruzioni stampate.

### 10.1. Salva

Selezionare un file nella finestra di dialogo, trascinarlo nella finestra su macOS o X11, o lanciare l'applicazione con `--input <FILE>`. **Compact** corrisponde a protetto e **Simple** a semplice. Prima della selezione dei file, l'app mostra la capacità del foglio nel KB sopra l'anteprima. Dopo il caricamento, mostra le dimensioni originali, le dimensioni archiviate, il conteggio totale del foglio e la ripartizione in dati e fogli di recupero. Se il nome viene abbreviato, l'app mostra il nome stampato.

Modifica della dimensione della cella, livello di correzione, conteggio del foglio di recupero o crittografia aggiorna la stima. Selezionare i fogli di recupero automaticamente o manualmente. PDF preparazione è disabilitata sopra 255 fogli. Ad esempio, con correzione media, crittografia e recupero automatico, `demo/julia.png` prende un foglio a 5 punti e due fogli di dati più un foglio di recupero a 6 punti.

L'anteprima mostra un layout del campione prima della preparazione PDF. Con la crittografia abilitata, **Prepara PDF** richieste di conferma passphrase. Una volta preparato, il PDF può essere previsto, zoomato e salvato. Cambiare le impostazioni scarta il preparato PDF.

### 10.2. Ripristina

1. Aggiungi uno o più file utilizzando il PDF e selezionatore di scansione o trascina e rilascia su macOS o X11. Combina PDF, PNG e TIFF fonti dallo stesso archivio. Ogni pagina PDF ottiene la propria riga che mostra la sua posizione nel documento.
2. L’elenco mostra ogni foglio’ s numero di archivio, ruolo e corretto conteggio byte o errore. Il riassunto mostra la modalità, il conteggio di fogli utilizzabili distinta, il conteggio richiesto e l'indennità di recupero. Rimuovere le singole righe o cancellare l'elenco. In semplice, un campo di numero di foglio è disponibile per scansioni con intestazioni mancanti.
3. Il nome del file e la dimensione originale appaiono sotto l'elenco **prima della selezione della cartella**. Hover a vedere un lungo nome in pieno. Per i file di almeno 1000 byte, il conteggio byte esatto appare accanto a KB o MB.
4. **Confronta con l’originale…** verifica l'uguaglianza di byte-for-byte. **Ripristina in cartella…** richiede una destinazione. Il file recuperato rimane fuori disco fino a questa azione.

| Modalità | Quando il nome del file e le dimensioni diventano disponibili |
|---|---|
| Simple | Non appena l'intestazione viene letta, con fogli mancanti, la dimensione mostrata è la lunghezza del file completo 8, |
| Compact senza password | Dopo l'assemblaggio automatico e la verifica in memoria quando sono disponibili sufficienti fogli utilizzabili. Se un'intestazione è leggibile ma sono utilizzabili troppi fogli, **Sblocca / Apri** avvia un tentativo manuale di assemblaggio. |
| Compact con password | Dopo aver inserito il passphrase, scegliendo **Sblocca / Apri** e completando la verifica, una password sbagliata non rivela nessun campo. |

In entrambe le modalità l'app salva e confronta il file verificato tenuto in memoria. Importare i blocchi decodificati delle cache. Per fogli intestati, l'app controlla le letture successive contro l'hash dell'immagine allineata. L'aggiunta dello stesso percorso sostituisce nuovamente le pagine precedenti. La cancellazione interrompe la coda dopo l'attività corrente. Cinque minuti di inattività chiude le finestre di dialogo password e cancella il risultato decifrato. Modificare l'impostazione della pagina, cancellare l'elenco o le sezioni di commutazione cancella sia il risultato che la password inserita.

### 10.3. Calibrazione e aiuto

**Calibrazione** crea un set di quattro fogli e analizza una singola scansione PNG o TIFF. La sezione 13.1 descrive il set e il report. **Aiuto** riguarda la creazione, la stampa, la scansione e la lettura manuale dell'archivio.

## 11. Stampa e scansione

- Stampa esattamente in scala 100 %.
- Disattiva il risparmio di toner e la valorizzazione dell'immagine.
- Scansione in scala di grigi a 600 dpi o superiore senza correzioni automatiche. Salvare i file PNG o TIFF.

## 12. Struttura del progetto

```text
paperbak/
  crates/core/  # format, ECC, cryptography, rendering, recognition
  crates/cli/   # clap, rpassword
  crates/gui/   # eframe/egui
  recovery/paperbak_restore.py
```

Lo script [build-macos.sh](scripts/build-macos.sh) costruisce un `dist/PaperBak.app` firmato localmente per macOS 13 o più tardi. Opzionalmente impostare `PAPERBAK_SIGN_IDENTITY` a un'identità Sviluppatore ID. La notarizzazione per la distribuzione è un passo separato. Costruisci il CLI separatamente con `cargo build --release -p paperbak`.

Su Ubuntu, [build-ubuntu.sh](scripts/build-ubuntu.sh) costruisce un pacchetto Debian nativo AMD64 o ARM64. Installa il CLI come `paperbak`, il GUI come `paperbak-gui`, un lanciatore desktop e il PDF lavoratore sotto `/usr/lib/paperbak/`. Il riferimento formato offline è in `/usr/share/doc/paperbak/`. Il GUI supporta X11 e Wayland, XDG finestre di dialogo del file del portale e la clipboard del sistema. Drag and drop è disponibile su X11 e macOS. Utilizzare il raccoglitore di file sul nativo Wayland. Vedere [Ubuntu installazione](README.it.md#install-on-ubuntu).

Il nucleo genera PDF e utilizza `image` per scansioni e `reed-solomon` per la correzione del foglio interno. [parity.rs](crates/core/src/parity.rs) implementa il recupero del foglio trasversale. Il GUI usi `rfd` per le finestre di dialogo dei file e specifiche della piattaforma PDF rendering. [Cargo.lock](Cargo.lock) le versioni di dipendenza dei pin.

## 13. Stadi di sviluppo

| Fase | Fornitura |
|---|---|
| 1 | Generatore di fogli di prova e analizzatore di scansione senza GUI, crittografia o contenitore |
| 2 | Misurazioni di stampa, scansione ed errore |
| 3 | Selezione di geometria, marcatori e densità |
| 4 | Definizione del formato, RS, `FORMAT.md` e vettori di prova |
| 5 | Ciclo di codifica e recupero completo |
| 6 | Crittografia e fogli di parità |
| 7 | Modalità Simple e recupero manuale |
| 8 | CLI, taratura e GUI |
| 9 | Scrive sicure, protezione password, processo di importazione PDF separato, test di compatibilità e CI |
| 10 | Ubuntu desktop e CLI, PDF lavoratori, pacchetti Debian e test cross-platform v1 |
| 11 | Formato v1 e guida al ripristino offline · [PDF/A-2b](docs/recovery/PaperBak-v1.it.pdf) · [Markdown](FORMAT.it.md) |

**Test di accettazione su carta.** Stampare, scansionare e recuperare un byte di file 500 KB per byte. Questa corsa non è confermata. Il piano di test copre anche dati incompressi casuali, un file vuoto, tutti- `0x00` e tutti- `0xFF` ingressi, danni di carta, scansioni duplicate, una password sbagliata e la perdita di qualsiasi foglio quando `R ≥ 1`.

### 13.1. Set di calibrazione

- Utilizzare la geometria nella sezione 15 e i dati casuali riproducibili.
- Il foglio rapido ripete campioni di tutte e tre le dimensioni tre volte in diverse posizioni. Tre fogli completi ogni prova una dimensione del modulo.
- Il rapporto riguarda i marcatori rilevati, i tassi di errore bit e byte, gli errori medi e massimi per parola di codice, i conteggi di parole superiori a medie (16) e alte (32) soglie e il margine di correzione medio residuo rispetto al massimo.
- Le immagini diagnostiche mostrano marcatori rilevati, la scansione allineata e una mappa di errore del bit.

Il set contiene `calibration.pdf` e quattro PNG di riferimento. L'analisi produce `report.json`, `markers.png`, `aligned.png` e `errors.png`.

### 13.2. Risultati verificati

- [Prove di recupero · EN](RECOVERY-EXPERIMENTS.md) · Tutte e quattro le prove hanno riprodotto i file originali byte per byte. Tre hanno usato scansioni Epson e una ha usato l’immagine digitale di un archivio cifrato.
- Epson L3210 test utilizzati grigi scala PNGs a 600 dpi. Su fogli di calibrazione completi, il codice peggiore aveva 26 byte errate a 4 punti, 7 a 5 punti e 2 a 6 punti. Questa serie ha portato alla scelta di 5 punti e correzione media. La prima serie di calibrazione ha una scala efficace di circa il 92 %. Utilizzare 100 % per nuove stampe. Gli archivi non usano più il profilo 3-dot. L'analizzatore supporta ancora i fogli di taratura più vecchi.
- Le scansioni resero `julia.png` (111,175 byte), tra cui il recupero da fogli 1 e 3 con foglio 2 mancante, e `пример.txt` (64 byte) in semplice. Vedere [demo](demo/) per originali e PDF.
- I test automatizzati coprono il formato, il recupero da PDF e gli ingressi di scansione misti PDF, le stime del foglio, il nome del file e la visualizzazione delle dimensioni, e le password corrette e scorrette. Eseguire `cargo test --release --workspace` per la suite regolare. Eseguire `cargo test --release --workspace -- --include-ignored` per includere test Epson quando `calibration-4dots.png`, `calibration-5dots.png`, `calibration-6dots.png`, `julia-5dots.png`, `p1.png`, `p3.png` e `simple.png` sono disponibili localmente nel `scans/`.
- Ubuntu 24.04 pacchetti sono stati installati e lanciati con X11 e Wayland nel ARM64 e AMD64 contenitori emulati. Entrambi leggono tutte e tre le pagine del macOS demo PDF e recuperano i file originali delle scansioni Epson. macOS recuperato `julia.png` da pagine 1 e 3 di archivi creati da entrambe le Linux build. Il test completo di anteprima crittografato con una allocazione 1 GiB Argon2id è stato eseguito solo su macOS a causa della limitata memoria Docker.
- Il decoder Python recuperato `julia.png` (111,175 byte) dalla Epson L3210 scansione `julia-5dots.png` e separatamente da `p1.png` e `p3.png` senza foglio 2. Ha recuperato `пример.txt` (64 byte) da `simple.png`. Tutti i risultati corrispondono al byte originale per byte.

## 14. Decisioni aperte

- Dividere grandi archivi in gruppi indipendenti di fogli.
- Testare la stampa duplex per la presentazione. La stampa a lato singolo è attualmente raccomandata.
- Una carta passphrase stampabile separata rimane una proposta.

## 15. Riepilogo delle definizioni di formato v1

Vedi il [Specifiche complete](FORMAT.it.md) per i vettori di prova. Le seguenti formule coprono la modalità protetta e i codici di correzione di errore condivisi.

**GF(2^8)** utilizza il polinomio `0x11D` e l'elemento primitivo `α = 2`.

**Foglio interno e intestazione RS** utilizza codifica sistematica con generatore `∏(x − α^i)` per `i = 0..P−1`. I dati precedono la parità, il coefficiente di massimo grado prima. Ridurre gli ometti che portano gli zero.

**Scheda tecnica RS** usa una matrice del Cauchy. Competenze `parity[r] = Σ data[d] / ((D + r) ⊕ d)` byte byte in GF(2^8),

**CRC32** utilizza CRC-32/ISO-HDLC.

**Raster protetto** dimensioni sono 4960 × 7016 pixel. L'area dati inizia a (236, 472) con `W = 4488` e `H = 6070`. Per un modulo di `m` pixel, `gw = floor(W/m)` e `gh = floor(H/m)`.

**Indicatori di sincronizzazione** utilizzare `K = ceil((gw−7)/64)` e `L = ceil((gh−7)/64)`. Ogni marcatore inizia a `x = min(64k, gw−7)`, `y = min(64l, gh−7)` per `k = 0..K` e `l = 0..L`. La cella di marcatore (dx, dy) è nera quando `max(|dx−3|, |dy−3|) ≠ 2`.

**Parole chiave protette** utilizzare `M = (K+1)(L+1)`, `B = floor(floor((gw·gh − 49M)/8) / 255)`, `N = 255B` e `k = 255 − P`. Word `c` contiene fogli byte `[c·k, (c+1)·k)`.

**Masking** utilizza il flusso BLAKE3 XOF generato da `file_id (16 bytes) || page_index (u16 BE)`. Applicarlo in ordine di posizione fisica dopo l'interleaving. Riempire i bit di ricambio dopo `N` byte direttamente dallo stesso flusso.
