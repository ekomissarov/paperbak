# PaperBak v1 · Format et restauration

<!-- navigation -->

[English](FORMAT.en.md) · [Русский](FORMAT.md) · [Deutsch](FORMAT.de.md) · Français · [Español](FORMAT.es.md) · [Português (Brasil)](FORMAT.pt-BR.md) · [Italiano](FORMAT.it.md) · [Polski](FORMAT.pl.md) · [Українська](FORMAT.uk.md) · [简体中文](FORMAT.zh-CN.md)

[PDF/A-2b](docs/recovery/PaperBak-v1.fr.pdf) · [CC0 1.0](LICENSE-CC0)

> Traduction automatique. En cas de doute, consultez la version anglaise. [English](FORMAT.en.md)

<!-- /navigation -->

Vous avez trouvé une archive papier. Gardez toutes les feuilles, y compris les doubles et celles marquées PARITY ou SKIP. Ne marquez pas la grille.

1. Numérisez la feuille entière avec les quatre coins en niveaux de gris à 600 ppp ou plus. Désactivez recadrage, redimensionnement, netteté et contraste automatiques. Conservez les PNG ou TIFF sans perte et travaillez sur des copies.

2. Regroupez les feuilles par identifiant et numéro imprimés. Conservez la phrase secrète à part.

3. Pour les lignes numérotées SIMPLE, voir §7. Pour une grille dense, utilisez un ordinateur et les algorithmes du §14.

| §§ | PaperBak v1 |
|---|---|
| 02 | Géométrie de la feuille |
| 03 | En-tête binaire |
| 04 | Mode Compact |
| 05 | Conteneur et chiffrement |
| 06 | Mode Simple |
| 07 | Lecture manuelle |
| 08 | Repérage sur le scan |
| 09 | Correction des déformations |
| 10 | Correction Reed–Solomon |
| 11 | Reconstitution du fichier |
| 12 | Vecteurs de contrôle |
| 13 | Exemples de charges utiles |
| 14 | Conservation |

> Testez la restauration sur papier et comparez chaque octet. Gardez aussi une copie numérique. La durée de conservation dépend des conditions.

---

## 02 / Géométrie de la feuille

Entiers non signés, octet de poids fort en premier. Indices à partir de zéro, borne supérieure exclue. Empreintes binaires. Origine en haut à gauche, x vers la droite, y vers le bas. Noir (#) = 1. Imprimez à taille réelle.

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

Le coin supérieur gauche est plein, les autres portent le motif illustré. Chaque colonne des deux en-têtes contient un octet, bit de poids fort en haut. Les limites arrondies sont relatives à chaque bande sur les deux axes. Aucun masque ni permutation.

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

En Compact seulement, placez une mire 7×7 à chaque croisement des départs. Seules les cases où max(|x−3|,|y−3|)=2 sont blanches. Sautez les mires, parcourez les lignes de gauche à droite puis de haut en bas, bit fort en premier. Ignorez les légendes.

---

## 03 / En-tête binaire

| Décalage | Octets | Valeur |
|---:|---:|---|
| 0 | 4 | ASCII PBAK |
| 4 | 1 | Version 1 |
| 5 | 1 | Mode 1 |
| 6 | 1 | flags ∈ {0, 1, 3} |
| 7 | 1 | Module ID, valeur 1 réservée |
| 8 | 1 | P |
| 9 | 16 | Identifiant de fichier |
| 25 | 2 | Indice du bloc dans [0,D+R) |
| 27 | 2 | D |
| 29 | 2 | Nombre de feuilles de secours R |
| 31 | 8 | L |
| 39 | 32 | BLAKE3-256 des données utiles sans bourrage |
| 71 | 16 | Les 16 premiers octets du hachage BLAKE3 du bloc complété à C octets |
| 87 | 65 | Zéros, réservés aux champs du nom de fichier en mode simple |
| 152 | 16 | Sel Argon2id |
| 168 | 24 | XChaCha20-Poly1305 nonce |
| 192 | 4 | Mémoire m en KiB |
| 196 | 1 | Nombre de passes t |
| 197 | 1 | Parallélisme p |
| 198 | 4 | CRC-32/ISO-HDLC [0,198) · ASCII 123456789 → CBF43926 |
| 202 | 32 | Parité Reed–Solomon des 202 premiers octets |

Préfixez chaque bande de 234 octets de 21 zéros. Corrigez RS(255,223) selon §10. Vérifiez les zéros puis retirez préfixe et parité. Vérifiez le CRC réfléchi des 198 premiers octets. Une copie valide suffit, deux doivent être identiques.

Les champs communs ci-dessous doivent coïncider. Les indices inférieurs à D désignent les données, les autres la parité. Numéro imprimé = indice + 1. Seuls les modes 1 et 0 (§6) et les ID indiqués sont admis. Contrôlez les tailles avant allocation.

```text
CRC-32/ISO-HDLC   init=xorout=FFFFFFFF   reflected=EDB88320
mode 1: L >= {0:43, 1:1, 3:17}[flags]
common = H[0:25] || H[27:71] || H[87:198]
```

---

## 04 / Mode Compact

P vaut 16, 32 ou 64 selon le niveau croissant de correction. C=B×(255−P) octets, D=ceil(L/C), 1≤D≤D+R≤255. Complétez le dernier bloc à droite par des zéros. Identifiant aléatoire de 16 octets par archive. Par défaut 5 points, P=32 et R=1 si D≥2, sinon 0.

| Points m | ID | Grille | B | Faible | Moyenne | Élevée |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

À chaque position du bloc de secours i=D…D+R−1, additionnez data[j]/(i XOR j) pour j=0…D−1 dans le corps du §10. Découpez chaque bloc en B segments de 255−P octets. Coefficient dominant en premier. Ajoutez à chacun les P octets du reste et concaténez les mots dans A.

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

Calcul sur 64 bits, BLAKE3 sans clé. Les bits restants gardent le masque. Il ne protège pas le secret. Lisez dès la case (7,0). En cas d’échec, renumérisez ou remplacez le bloc.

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

## 05 / Conteneur et chiffrement

Nom UTF-8 de 1 à 255 octets sans chemin ni zéro final. Refusez les noms . et .. ainsi que les barres obliques, les contre-obliques, les deux-points et les caractères de contrôle. Fichier vide admis. Seuls les indicateurs ci-dessous sont valides, 3 par défaut et 1 sans chiffrement.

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

Pour 3, tirez un sel et un nonce aléatoires par archive. Sinon [152,198) reste nul. Phrase non vide, espaces conservés, sans ajout de saut de ligne. Utilisez les paramètres enregistrés sans secret ni données associées supplémentaires pour Argon2. H est l’en-tête corrigé.

```text
K = Argon2id(UTF8(NFC(password)), H[152:168], m,t,p, v=19, out=32)
V = H[168:192]
AAD = H[0:7] || H[9:25] || H[152:198]
K2 = HChaCha20(K, V[0:16])
V2 = 00 00 00 00 || V[16:24]
frame = IETF_ChaCha20_Poly1305_open(K2, V2, payload, AAD)
```

Utilisez XChaCha directement ou la construction équivalente ci-dessus. HChaCha20 lit constantes, clé et nonce en 16 mots petit-boutistes. Après 20 tours sans ajout de l’état initial, sérialisez les mots 0–3 et 12–15 dans ce même ordre d’octets. Arrêtez avant décompression si le tag est invalide.

---

## 06 / Mode Simple

Coins et en-tête selon §2, pixels × 25.4/600 en mm. [5:7] nul, [7] ID, [8] 32, [87] longueur du nom 1–64, [88:152] nom UTF-8 complété à droite par des zéros, [152:198] nul. Charge utile égale au fichier brut, même vide. Bourrage, parité entre feuilles et empreintes selon §4.

| ID | m (mm) | W octets hors XOR | H lignes de données | Lignes RS | C | B |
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

Données et RS en lignes distinctes de W octets suivies de leur XOR. À 0.7 mm, les huit dernières places RS valent zéro. Données dans l’ordre naturel. Huit carrés par octet, bit fort à gauche, intervalle m. Échelles à 2.5 mm des bords extérieurs, graduations à y+m/2.

Retirez la colonne XOR de diagnostic. Répartissez les 32B premiers octets de parité comme indiqué. Corrigez les mots raccourcis, contrôlez les zéros implicites, replacez les données aux mêmes indices et vérifiez l’empreinte du bloc.

En récupération partielle, gardez les positions. Tableau JSON séparé avec offset depuis 0, len en octets, page depuis 1, reason missing_page pour les zéros de remplacement ou uncorrectable pour les octets douteux. Si seule l’empreinte échoue, signalez tout le bloc.

---

## 07 / Lecture manuelle

Lisez les feuilles DATA dans l’ordre. Ignorez provisoirement PARITY et la partie RS inférieure. Comptez huit cases, blanches comprises, sautez l’intervalle et additionnez les poids des cases noires.

```text
      128   64   32   16    8    4    2    1
       .    #    #    .    .    .    .    #    = 97 = 61 hex

     01       02       03       04 ... 16      XOR
 .##....# .##...#. .##...##   00 ... 00     .##.....
 01100001 01100010 01100011                  01100000
    61       62       63                     60  (hex)
     a        b        c
```

Avec W=16, les trois octets sont suivis de 13 zéros. En hexadécimal 61 XOR 62 XOR 63 = 60. Si un seul emplacement connu manque, faites le XOR des autres, contrôle compris. Plusieurs erreurs peuvent s’annuler.

Gardez L octets sans la colonne XOR, y compris les vrais zéros finaux. L=3 donne abc sans saut de ligne, L=0 un fichier vide. Même sans en-tête, utilisez la longueur et l’empreinte BLAKE3 imprimées.

---

## 08 / Repérage sur le scan

Sur 0–255, choisissez le seuil T maximisant w0 w1 (u0−u1)², avec proportions w et moyennes u des deux classes. Cherchez les composantes sombres à huit voisins dans chaque coin sur 27% du petit côté.

Côté prévu 165/4960 du petit côté, facteur 0.6–1.6, rapport largeur/hauteur 0.8–1.25. Remplissage supérieur à 75% ou anneau de 30–65% avec centre séparé. Choisissez le candidat le plus proche du coin. Portrait, carré plein en haut à gauche. Au besoin pointez les centres à la main.

```text
x in {318.5, 4641.5}      y in {318.5, 6697.5}
q = g*x + h*y + 1
u = (a*x + b*y + c)/q     v = (d*x + e*y + f)/q
```

Associez chaque centre nominal au centre mesuré (u,v), multipliez par q et résolvez huit équations. Interpolez bilinéairement en (u−0.5,v−0.5). Pour chaque case d’en-tête, moyenne du milieu des bords arrondis et de quatre points diagonaux à ±0.2 case. Sous T, lire 1.

Corrigez l’échelle à partir des centres des repères d’angle même si les dimensions varient. Cherchez chaque en-tête séparément en pixels nominaux. Essayez (0,0) puis les autres couples jusqu’au premier succès de RS et du CRC. Une copie valide suffit. Si les deux sont valides, leurs 202 octets doivent coïncider.

```text
dy = [0,-1,1,-2,2,-3,3,-6,6,-9,9]   dx = [0,-3,3,-6,6]
for y in dy: for x in dx: sample H0 or H1 at (X+x, Y+y)
```

En mode Simple (§9), échantillonnez une verticale par graduation avec le poids max(0,128−gris). Limitez le décalage à ±12 pixels nominaux. Partez de zéro et gardez la valeur précédente si le trait manque. Interpolez sur la largeur du tableau.

---

## 09 / Correction des déformations

### Simple

Échantillonnez comme au §8. Suivez le barycentre sombre des graduations à 0.85 mm vers l’intérieur dans ±0.68m. Reportez le décalage à la ligne suivante et interpolez entre les côtés.

### Compact

Testez les décalages entiers autour des mires, marge extérieure comprise. Maximisez la différence blanc moins noir, moyennez les ex æquo. Interpolez les décalages fiables. En cas de dérive, par bande verticale centrée sur les mires, calculez E à chaque frontière de pixels par somme des carrés des différences entre lignes adjacentes.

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

Déroulez la phase par multiples de 2π. Ancrez aux centres des mires (départ+3). Interpolez entre bandes et transposez pour x. Moyenne de quatre points en croix.

Limitez les bandes et les fenêtres de phase à la grille. Sans repère, prenez la trajectoire de la bande la plus proche munie de repères. Si le bloc échoue, suivez les deux axes et vérifiez à nouveau. En cas d’égalité, prenez le milieu arrondi au supérieur de la première suite consécutive de minima de longueur maximale.

```text
V = (2*center+4*meanCross(0.18*m))/6 - 0.42*(meanCross(0.85*m)-100)
V = floor(clamp(V,0,255))    # first 2040*B bits, excluding markers
T = 6..250,  1/3 <= count(V < T) / count(V) <= 2/3
minimize count(T-6 <= V < T+6)
if no candidate: T = 128     # bit = (V < T) everywhere
[0,0,60,255,255] -> 158     [0,0,127,128,255,255] -> 64
```

---

## 10 / Correction Reed–Solomon

Le bit k est le coefficient de x^k. Addition et soustraction par XOR. Diviser par b non nul revient à multiplier par b^254. Utilisez au moins neuf bits.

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

Préfixez de zéros jusqu’à 255 octets. Pour k=0…P−1, S[k]=Σ y[j] × (2^(254−j))^k sur j=0…254 dans le corps. Acceptez le mot si tous les syndromes sont nuls, sinon procédez ainsi.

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

Permutez les lignes pour trouver un pivot non nul, divisez sa ligne par ce pivot puis éliminez par XOR des lignes multipliées. Sans pivot, système singulier. Vérifiez toujours les empreintes.

---

## 11 / Reconstitution du fichier

Signalez chaque image illisible et poursuivez avec les autres copies. Ne comptez chaque indice vérifié qu’une fois. Isolez les données provisoires. Vérifiez toute la charge utile avant de livrer le fichier.

Gardez par indice le bloc vérifié le moins corrigé. Il faut D blocs distincts. Prenez une ligne de secours par bloc absent et appliquez les opérations aux C octets.

```text
U = missing data indices, sorted
I = any count(U) distinct usable recovery indices (i >= D)
A[i,j] = inverse(i XOR j)                          for i in I, j in U
rhs[i] = block[i] XOR sum(block[k] / (i XOR k) for known data k)
solve A * missing = rhs                            over GF(256)
```

D=2, R=1, les octets 61 et 62 donnent 6B. Inverses de 02 et 03 en hexadécimal, 8E et F4. mul(03,6B XOR mul(61,8E))=62. Sans en-tête, reprenez les champs communs d’une autre feuille valide. Testez les indices manquants dans [25,27) en Compact. En Simple associez seulement un scan inconnu à un unique indice libre, sinon prenez le numéro imprimé moins un.

Concaténez les données dans l’ordre, vérifiez le bourrage nul et tronquez à L. Comparez BLAKE3 à [39,71). Simple est terminé. Pour 3 authentifiez et déchiffrez, pour 1 ou 3 décompressez une seule trame zstd sans dictionnaire, fenêtre maximale 128 MiB. Vérifiez conteneur, taille, limite de 1 GiB et empreinte. Refusez tout surplus ou erreur.

---

## 12 / Vecteurs de contrôle

Concaténez les lignes hexadécimales sans espaces. Paramètres communs ci-dessous.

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

Données de 0 à 254−P inclus. Parité attendue ci-dessous. Appliquez XOR AD hex aux positions (37i+254) mod 255 pour i=0…P/2−1. Retrouvez le mot initial.

```text
RS16 = 3d4a1daccc4a4caa43488e7b4f6559c4
RS32 = 41841183b11fdb537421939696cda70e1db5c86684af222564b89cc6069f172e
RS64 = 8c1be694d057757c84ad114737f11751d3d433c6e33e536ff7bbc6d136ae4bd0
       15626fbc94c52cc5abebe53fdcf0a24e22fa2387d87449c7bed4ceeb9c94c6f9
```

### D / Simple · D = 2, R = 1

Comme S avec 61, 2015 zéros et 62. L=2017. Retirez la feuille 2. La troisième contient 6B puis 2015 zéros. Vérifiez selon §11.

```text
pageHash    = 04f56603bc77e568c36e67c40d667c5d
payloadHash = 8770eb44626b763d78144f4f8312d1eb671f1d06b13d83075b134b16e93966db
```

---

## 13 / Exemples de charges utiles

### B / Compact · flags = 1 · L = 55

Utilisez exactement cette trame. Un autre compresseur peut produire un encodage valide différent.

```text
frame = 28b52ffd202e71010000016100000000000000036437b3ac38465133ffb63b75
        273a8db548c558465d79db03fd359c6cd5bd9d85616263
payloadHash = 0f8b7643225ba9343976c375fa480ab15fecd53b7e178c38cd6d77447257f673
pageHash = b07d433991b0c0920fcb90e52df16031
CRC = 365e6cdb
physical = 3b50d619b864da73e2c681364ba6eb550fc937dc8186c60f02c08403e47e4a36
```

### C / Compact · flags = 3 · L = 71

Chiffrez B avec les données associées du §5. Valeurs fixes réservées aux tests. Le résultat inclut le tag. Toute modification du tag doit échouer.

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

Comme A, mode 0, nom de longueur 1. S.hash contient les 16 premiers octets de l’empreinte du bloc de 2016 octets. S.RS.hash couvre 320 octets sans XOR de ligne.

```text
S.hash = 816b38115fdb257ef6e19945c045a6b1
S.CRC = 2016b6d5
S.RS[0:32] = 777384000000000000002f373f00000000000000fa1ab100000000000000379f
S.RS.hash = 9965d9ef4ddbf3f863eadea1fcb62c0331bc5ae5028e456f105c173573f97402
```

---

## 14 / Conservation

Gardez les 14 sections et une copie hors ligne des spécifications et bibliothèques suivantes pour réimplémenter les algorithmes généraux sans le dépôt PaperBak.

| § | PaperBak v1 |
|---|---|
| 3, 10 | CRC-32/ISO-HDLC, GF(256), Reed–Solomon |
| 4, 6 | BLAKE3-256, XOF, draft-aumasson-blake3-00 |
| 5, 6 | UTF-8 (RFC 3629), NFC (Unicode Standard Annex #15) |
| 5 | Zstandard (RFC 8878), Argon2id (RFC 9106) |
| 5 | XChaCha20-Poly1305, draft-irtf-cfrg-xchacha-03, RFC 8439 |

En cas d’échec vérifiez orientation, cadrage et contraste, puis module, ordre des bits et mires. Vérifiez identifiant, ordre des pages, bourrage et parité. La perte des champs communs peut empêcher toute restauration.

Les empreintes ne prouvent pas l’identité de l’expéditeur. Limitez la mémoire. Utilisez un dossier vide et un nom sûr. Ne lancez ni ne remplacez aucun fichier. La méthode de numérisation est indicative.

> PaperBak v1 · 02 · CC0 1.0 Universal · §§1–14
