# PaperBak v1 · Modalità protetta e semplice

[English](FORMAT.en.md) · [Русский](FORMAT.md) · [Deutsch](FORMAT.de.md) · [Français](FORMAT.fr.md) · [Español](FORMAT.es.md) · [Português (Brasil)](FORMAT.pt-BR.md) · Italiano · [Polski](FORMAT.pl.md) · [Українська](FORMAT.uk.md) · [简体中文](FORMAT.zh-CN.md)

> Traduzione automatica. In caso di dubbi, consulta la versione inglese. [English](FORMAT.en.md)

Le specifiche del formato e i vettori di prova in questo documento sono dedicati al pubblico dominio sotto [CC0 1.0 Universal](LICENSE-CC0).

Le seguenti sezioni descrivono il profilo protetto. La sezione [simple](#simple) specifica le modifiche ai campi dell'intestazione, il layout byte e la griglia. Tutti gli interi sono senza firma e di gran lunga. Gli indici e gli offset iniziano a zero. Le gamme escludono il limite superiore. Le ceneri vengono memorizzate come byte grezze e rilevano la corruzione. Gli archivi crittografati richiedono anche la verifica del tag di autenticazione.

## Contenitore

Scrivi i seguenti campi in ordine. Conservare la lunghezza del nome del file in byte (u16), il nome del file UTF-8 senza un percorso o terminare null, la lunghezza del file in byte (u64), il BLAKE3-256 digest del file e esattamente il numero dichiarato di byte. Il nome del file deve essere lungo 1 – 255 byte. Rifiuta `.`, `..` e i nomi contenenti barra, barra inversa, due punti o caratteri di controllo. I file vuoti sono validi. La dimensione del contenitore è 42 + lunghezza del nome del file + lunghezza del file in byte.

## Dati utili

Bandiere 0 indicano un contenitore legacy senza trasformazioni. Bandiere 1 indicano un singolo frame zstd compresso al livello 19. Bandiere 3 indicano la stessa cornice seguita dalla crittografia. I nuovi archivi usano 3 per impostazione predefinita o 1 con `--no-encrypt`. Rifiuta tutte le altre combinazioni. Lasciare L essere la lunghezza di carico in byte dopo tutte le trasformazioni.

Per le bandiere 3, normalizzare il passphrase a Unicode NFC e codificarlo come UTF-8. Argon2id versione 0x13 deriva una chiave 32-byte. I default sono m = 1,048,576 KiB, t = 3 e p = 4. I rispettivi massimi sono 4,194,304 KiB, 10 e 16. Generare un sale casuale e nonce per ogni archivio. Applicare XChaCha20-Poly1305 una volta all'intera cornice. Formare i dati autentici aggiuntivi (AAD) concatenando intestazioni byte intervalli [0,7), [9,25) e [152,198) in tale ordine. Appendere il 16-byte tag al testo cifrato e includerlo sia nel L che nell'hash payload. Senza crittografia, tutti i byte nel [152,198) devono essere zero.

## Suddivisione dei dati in pagine

Impostare P a 16, 32 o 64 per la correzione di errore bassa, media o alta, rispettivamente. Per B codewords, la capacità è C = B × (255 − P) byte. La pagina di dati conteggio D = ceil(L/C) deve essere nell'intervallo 1…255. Dividere il carico utile in D blocchi consecutivi di C byte, imbottindo l'ultimo blocco a destra con zero. Utilizzare lo stesso identificatore di 16 byte generato casualmente per tutte le pagine. I default sono un modulo 5-dot e correzione di errore medio.

| Dots m | ID | Griglia | B | Bassa | Media | Alta |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

Aggiungi R blocchi di recupero ai D blocchi di dati, con D + R ≤ 255. Per impostazione predefinita, R = 1 per D ≥ 2 e 0 altrimenti. Per ogni byte offset nella riga di recupero i = D + r, dove 0 ≤ r < R, somma `data[j] / (i XOR j)` su j da 0 a D−1. Qui `data[j]` è il byte a quel offset nel blocco dati j. Utilizzare GF(256) con polinomio 0x11D e XOR per l'aggiunta. Applicare la stessa codifica all'interno della pagina indipendentemente a tutti i D + R blocchi.

## Intestazione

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

## Codifica Reed–Solomon e ordine dei byte

Definire GF(256) usando il polinomio 0x11D con α = 2. Per P byte di parità, il generatore è il prodotto di (x − α^i) per i da 0 a P−1. Conservare il coefficiente di massimo grado prima. Appendice ai dati M esattamente P byte che rappresentano il resto del M(x) × x^P diviso dal generatore. L'intestazione utilizza sempre P = 32. Prepend 21 implicita zero byte prima di codificare l'intestazione e ometterli su carta.

Spaccare il blocco in B pezzi consecutivi di 255 − P byte e codificare ciascuno in modo indipendente. Concatena le parole chiave in ordine in array A della lunghezza N = 255 × B. Scegliere s come il coprime più piccolo integer a N che è almeno floor(N × 6180339887 / 10000000000). Non firmata 64-bit aritmetica basta.

Genera il flusso X usando BLAKE3 XOF in modalità normale non tasti con l'intestazione 18 byte [9,27) come input. Inizializzare l'array di byte fisico con questo flusso. Per ogni i in [0,N), XOR A[i] in byte in posizione (i × s) mod N. Per i pezzi di ricambio oltre i primi N byte, continuare il flusso X da byte offset N. Emettere il bit più significativo di ogni byte prima.

## Griglia e stampa

Utilizzare una pagina A4 di 4960 × 7016 pixel a 600 dpi. L'origine è in alto a sinistra. X cresce verso destra e Y verso il basso. Logical 1 è nero. Stampa a dimensioni reali senza scaling. Il decoder ignora PDF didascalie.

- I quattro quadrati d'angolo sono di 165 pixel di larghezza e iniziano a x ∈ {236,4559}, y ∈ {236,6615}. Il quadrato superiore sinistro è nero solido. Gli altri tre usano il modello di marcatore qui sotto. Per una coordinazione di pixel locale p, l'indice di cella è floor(7p/165).
- Posizionare due copie dell'intestazione a (1098,256) e (1098,6570). Ogni copia occupa 234 colonne e 8 righe. Ogni byte occupa una colonna, il bit più significativo in alto. Su ogni asse, il limite i è di floor((1500i+63)/127) pixel dall'origine dell'intestazione. Non intrecciare o mascherare l'intestazione.
- La griglia inizia al (236,472). Ogni cella misura m × m pixel. La griglia è larga floor(4488/m) celle e alta floor(6070/m) celle.
- Su ogni asse di lunghezza n celle, il marcatore inizia è min(64i,n−7) per i da 0 a ceil((n−7)/64), inclusi. Posizionare un quadrato 7 × 7 ad ogni incrocio. Nelle coordinate cellulari locali (x, y), una cella è bianca se e solo se `max(|x−3|,|y−3|) = 2`.
- Per M marcatori, B = floor((width × height − 49M)/2040). Scrivere il bitstream fisico nelle celle rimanenti da sinistra a destra e dall'alto verso il basso, saltando tutte le celle del marcatore.

## Recupero

Applicare Reed–Solomon correzione a ogni copia dell'intestazione e controllare il suo CRC. Se entrambe le copie sono valide, devono corrispondere. Convalida i campi, le dimensioni e la consistenza delle pagine. Leggi N byte dal flusso fisico. Per ogni i in [0,N), leggere il byte a j = (i × s) mod N e XOR con X[j] per rimuovere la maschera. Correggere le codewords, strip parity e verificare l'hash del blocco. Per le scansioni duplicate, mantenere il blocco verificato con le poche correzioni.

Se nessuna copia dell'intestazione è leggibile, ma i parametri sono noti da altri fogli dello stesso archivio, provare gli indici mancanti utilizzando la maschera e Reed–Solomon controlli. Solo il controllo del carico di pagamento finale può confermare tali blocchi.

Sono sufficienti D blocchi utilizzabili distinti. Selezionare una riga di parità per ogni blocco dati mancante. Sottrarre i contributi dei blocchi noti e risolvere il sistema per le colonne sconosciute oltre GF(256). Concatena i D blocchi di dati in ordine. Verificare che tutti i byte di imbottitura oltre L sono zero, rimuoverli e controllare l'hash payload.

Per le bandiere 3, verificare il tag e decifrare. Per le bandiere 1 o 3, poi decomprimere esattamente una cornice con una finestra di al massimo 128 MiB. Rifiutare i byte trailing, le dimensioni dei dati superiori a 1 GiB e qualsiasi errore con la lunghezza dichiarata. Verifica l'hash file. In caso di guasto, non emettere un file recuperato.

**Esempio di implementazione.** Il [Python decoder](https://github.com/ekomissarov/paperbak/blob/main/recovery/paperbak_restore.py) legge sia v1 profili indipendentemente dall'app. Vedere il [istruzioni di recupero](https://github.com/ekomissarov/paperbak/blob/main/README.md#recover-with-python). Le implementazioni possono scegliere i propri algoritmi di riconoscimento della scansione.

## Vettori di test

Il [valori di riferimento](crates/core/vectors/protected-v1.txt) usa bandiere 0, nome file `a`, i tre ASCII byte `abc` come contenuto di file, identificativo 00 01 … 0f, m = 5 e P = 32. In ordine di linea, il file contiene tutti i 234 byte in testa in esago, la prima 32 byte maschera in esago, il passo in decimale e il BLAKE3 digest dei primi N byte fisici dopo la mascheratura. Il test `archive::tests::vector` controlla questi valori.

I vettori indipendenti Reed–Solomon sono stati calcolati dalla divisione polinomiale per la sequenza byte 0…(254−P), inclusi. Il test `independent_rs_vectors` nel [archive.rs](crates/core/src/archive.rs) elenca i byte di parità attesi.

<a id="simple"></a>

## Simple

Utilizzare una pagina vettoriale A4 con l'origine in alto a sinistra. Posizionare i marcatori di angolo e entrambe le copie di intestazione come in protetto, convertire i pixel a millimetri moltiplicando per 25.4 / 600. Gli auricolari 5 e 6 sono entrambi 0. Byte 7 detiene il ID dalla tabella sottostante e byte 8 è 32. Byte 87 detiene la lunghezza del nome del file in byte, da 1 a 64. Conservare il nome file UTF-8 in [88,152), imbottito a destra con zero. Tutti i byte nel [152,198) sono zero. I campi rimanenti, l'intestazione CRC e la codifica Reed–Solomon sono uguali a quelli protetti.

Il payload è costituito dal file byte originale. L potrebbe essere zero. L'hash payload è il BLAKE3 digest del file. D = max(1, ceil(L/C)). Utilizzare le regole protette per l'imbottitura, le pagine di recupero e l'hash di ogni blocco C-byte. Omit compressione, crittografia, mascheramento, permutazione e il contenitore aggiuntivo.

| ID | m (mm) | W byte escluso XOR | H righe dati | Righe RS | C | B |
|---:|---:|---:|---:|---:|---:|---:|
| 5 | 0.5 | 32 | 256 | 37 | 8192 | 37 |
| 6 | 0.7 | 24 | 182 | 27 | 4368 | 20 |
| 7 | 1.0 | 16 | 126 | 20 | 2016 | 10 |

C = W × H. B = ceil(C/223). Per c da 0 a B−1, formare una parola di codice abbreviata da byte di blocco a indici c, c+B, c+2B e così via attraverso la fine del blocco. Per la codifica Reed–Solomon, prepend implicita zeri per raggiungere 223 byte di dati per parola. Computo 32 parity byte utilizzando lo stesso campo e parametri generatore come in protetto. Tenere i byte di dati nel loro ordine originale su carta. Nel blocco separato RS, la parità byte j della parola c ha l'indice jB+c. Riempire le ultime otto posizioni non utilizzate con zeri quando m = 0.7.

Dividere ogni blocco in file di W byte. Appendere un byte sulla destra contenente i XOR di tutti i W valori. I numeri di riga stampati iniziano a 1 separatamente in ogni blocco. Coordinate qui sotto sono in millimetri e indici iniziano a zero. Byte c nella riga r inizia alle seguenti coordinate.

- x = 108 − (9W+8)m/2 + 9cm, dove c = W per il XOR byte.
- y = 35 + 1.5rm per dati e 35 + 1.5(H+r)m + 4 per RS.

Ogni byte comprende otto celle quadrate orizzontalmente di lato m, bit più significativo sulla sinistra. Il nero rappresenta 1. Il divario tra byte è m. Le scale verticali siedono 2.5 mm al di fuori dei bordi della griglia destra e sinistra. Centro i segni di spunta a y+m/2. Linee guida, numeri di riga, campioni bianchi e neri e etichette di testo non portano dati.

Se i fogli di recupero sono insufficienti, conservare i byte disponibili ai loro offset originali. La mappa di recupero parziale è una serie di oggetti JSON con campi `offset` (zero-based byte offset), `len` (byte count), `page` (un-based page number) e `reason`. Il valore `missing_page` indica i byte riempiti a zero. Il valore `uncorrectable` indica byte incerte in parole di codice non corretti. Se l'hash della pagina fallisce, ma Reed–Solomon decodifica non ha identificato alcuna parola difettosa specifica, contrassegnare l'intera pagina come incerta.
