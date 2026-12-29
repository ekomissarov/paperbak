# PaperBak v1 · Modes protégé et simple

[English](FORMAT.en.md) · [Русский](FORMAT.md) · [Deutsch](FORMAT.de.md) · Français · [Español](FORMAT.es.md) · [Português (Brasil)](FORMAT.pt-BR.md) · [Italiano](FORMAT.it.md) · [Polski](FORMAT.pl.md) · [Українська](FORMAT.uk.md) · [简体中文](FORMAT.zh-CN.md)

> Traduction automatique. En cas de doute, consultez la version anglaise. [English](FORMAT.en.md)

Les spécifications de format et les vecteurs de test dans ce document sont dédiés au domaine public sous [CC0 1.0 Universal](LICENSE-CC0).

Les sections suivantes décrivent le profil protégé. La section [simple](#simple) spécifie les modifications aux champs d'en-tête, à la disposition des octets et à la grille. Tous les entiers ne sont pas signés et grand-endian. Les indices et les décalages commencent à zéro. Les fourchettes excluent la limite supérieure. Les haches sont stockées comme des octets bruts et détectent la corruption. Les archives chiffrées nécessitent également une vérification des étiquettes d'authentification.

## Conteneur

Écrivez les champs suivants dans l'ordre. Conservez la longueur du nom de fichier en octets (u16), le nom de fichier UTF-8 sans chemin ni terminaison null, la longueur du fichier en octets (u64), le digest BLAKE3-256 du fichier et exactement le nombre déclaré d'octets de fichier. Le nom du fichier doit être 1 – 255 octets. Refusez `.`, `..` et les noms contenant une barre oblique, une barre oblique inverse, un deux-points ou un caractère de contrôle. Les fichiers vides sont valides. La taille du conteneur est 42 + longueur du nom de fichier + longueur du fichier en octets.

## Données utiles

Les drapeaux 0 indiquent un conteneur historique sans transformation. Les drapeaux 1 indiquent un seul cadre zstd comprimé au niveau 19. Les drapeaux 3 indiquent le même cadre suivi d'un chiffrement. Les nouvelles archives utilisent 3 par défaut ou 1 avec `--no-encrypt`. Rejeter toutes les autres combinaisons. Laissez L être la longueur de charge utile en octets après toutes les transformations.

Pour les drapeaux 3, normaliser la phrase de passe en Unicode NFC et l'encoder en UTF-8. Argon2id version 0x13 dérive une clé 32-octet. Les valeurs par défaut sont m = 1,048,576 KiB, t = 3 et p = 4. Les maxima respectifs sont 4,194,304 KiB, 10 et 16. Générer un sel aléatoire et un nonce pour chaque archive. Appliquer XChaCha20-Poly1305 une fois sur l'ensemble du cadre. Formez les données supplémentaires authentifiées (AAD) par octets d'en-tête concaténant les gammes [0,7), [9,25) et [152,198) dans cet ordre. Ajouter l'étiquette 16-octet au code et l'inclure dans L et le hachage de la charge utile. Sans chiffrement, tous les octets de [152,198) doivent être zéro.

## Répartition des données sur les pages

Réglez P à 16, 32 ou 64 pour corriger les erreurs faibles, moyennes ou élevées, respectivement. Pour B mots de code, la capacité est de C = B × (255 − P) octets. Le nombre de pages de données D = ceil(L/C) doit être compris dans la fourchette 1…255. Diviser la charge utile en D blocs consécutifs de C octets, en rembourrant le dernier bloc à droite avec des zéros. Utilisez le même identifiant de 16-octet généré au hasard pour toutes les pages. Les valeurs par défaut sont un module-dot 5 et une correction d'erreur moyenne.

| Points m | ID | Grille | B | Faible | Moyenne | Élevée |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

Ajouter R blocs de récupération aux D blocs de données, avec D + R ≤ 255. Par défaut, R = 1 pour D ≥ 2 et 0 autrement. Pour chaque octet compensé à la ligne de récupération i = D + r, où 0 ≤ r < R, la somme `data[j] / (i XOR j)` sur j de 0 à D−1. Ici `data[j]` est l'octet à ce décalage dans le bloc de données j. Utilisez GF(256) avec les polynômes 0x11D et XOR pour ajouter. Appliquer le même encodage dans la page indépendamment de tous les D + R blocs.

## En-tête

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

## Codage Reed–Solomon et ordre des octets

Définir GF(256) en utilisant le polynôme 0x11D avec α = 2. Pour P octets de parité, le générateur est le produit de (x − α^i) pour i de 0 à P−1. Conservez d'abord le coefficient de degré le plus élevé. Ajouter aux données M exactement P octets représentant le reste de M(x) × x^P divisé par le générateur. L'en-tête utilise toujours P = 32. Prépendez 21 octets implicites zéro avant d'encoder l'en-tête et de les omettre sur papier.

Diviser le bloc en B morceaux consécutifs de 255 − P octets et codez chacun de façon indépendante. Concaténer les mots de code dans l'ordre dans le tableau A de la longueur N = 255 × B. Choisissez s comme la plus petite coprime entière à N qui est au moins floor(N × 6180339887 / 10000000000). Non signé 64-bit arithmétique suffit.

Générer le flux X en utilisant BLAKE3 XOF en mode ordinaire sans clé avec les octets 18 d'en-tête [9,27) comme entrée. Initialiser le tableau d'octets physiques avec ce flux. Pour chaque i en [0,N), XOR A[i] dans l'octet à la position (i × s) mod N. Pour les bits de rechange au-delà des N premiers octets, continuer le flux X de l'octet offset N. Émettre d'abord le morceau le plus significatif de chaque octet.

## Grille et impression

Utilisez une page A4 de 4960 × 7016 pixels à 600 dpi. L'origine est en haut à gauche. X croît vers la droite et Y vers le bas. La logique 1 est noire. Imprimez à la taille réelle sans échelle. Le décodeur ignore PDF légendes.

- Les quatre carrés d'angle mesurent 165 pixels de large et commencent à x ∈ {236,4559}, y ∈ {236,6615}. Le carré supérieur gauche est noir massif. Les trois autres utilisent le modèle de marqueur ci-dessous. Pour une coordonnée locale de pixel p, l'index cellulaire est floor(7p/165).
- Placez deux exemplaires de l'en-tête à (1098,256) et (1098,6570). Chaque copie comporte 234 colonnes et 8 lignes. Chaque octet occupe une colonne, la plus importante partie en haut. Sur chaque axe, la limite i se situe à floor((1500i+63)/127) pixels de l'origine de l'en-tête. Ne pas entrelacer ou masquer l'en-tête.
- La grille commence à (236,472). Chaque cellule mesure m × m pixels. La grille mesure floor(4488/m) cellules de largeur et floor(6070/m) cellules de hauteur.
- Sur chaque axe de longueur des cellules n, les points de départ des marqueurs sont min(64i,n−7) pour i de 0 à ceil((n−7)/64), inclusivement. Placez un carré 7 × 7 à chaque intersection. Dans les coordonnées des cellules locales (x, y), une cellule est blanche si et seulement si `max(|x−3|,|y−3|) = 2`.
- Pour M marqueurs, B = floor((width × height − 49M)/2040). Écrire le flux physique dans les cellules restantes de gauche à droite et de haut en bas, en sautant toutes les cellules de marqueur.

## Restauration

Appliquer la correction Reed–Solomon à chaque copie d'en-tête et vérifier sa CRC. Si les deux copies sont valides, elles doivent correspondre. Valider les champs, la taille et la cohérence entre les pages. Lisez N octets du flux physique. Pour chaque i en [0,N), lire l'octet à j = (i × s) mod N et XOR avec X[j] pour enlever le masque. Corriger les mots de code, la parité de bande et vérifier le hash du bloc. Pour les scans en double, conservez le bloc vérifié avec les corrections les plus rares.

Si aucune copie d'en-tête n'est lisible mais que les paramètres sont connus d'autres feuilles de la même archive, essayez les indices manquants en utilisant le masque et Reed–Solomon vérifications. Seule la vérification finale de la charge utile peut confirmer ces blocs.

Tous les blocs D distincts utilisables suffisent. Sélectionnez une ligne de parité pour chaque bloc de données manquant. Soustraire les contributions des blocs connus et résoudre le système pour les colonnes inconnues au-dessus de GF(256). Concaténer les blocs de données D dans l'ordre. Vérifiez que tous les octets de rembourrage au-delà de L sont zéro, retirez-les et vérifiez le hachage de la charge utile.

Pour les drapeaux 3, vérifiez l'étiquette et déchiffrez. Pour les drapeaux 1 ou 3, décompresser exactement un cadre avec une fenêtre de 128 MiB au plus. Rejeter les octets traînants, les tailles de données supérieures à 1 GiB et toute inadéquation avec la longueur déclarée. Vérifiez le hash du fichier. En cas d'échec, ne pas afficher un fichier récupéré.

**Exemple d’implémentation.** Le [Python décodeur](https://github.com/ekomissarov/paperbak/blob/main/recovery/paperbak_restore.py) lit les deux profils v1 indépendamment de l'application. Voir le document [instructions de récupération](https://github.com/ekomissarov/paperbak/blob/main/README.md#recover-with-python). Les implémentations peuvent choisir leurs propres algorithmes de reconnaissance de balayage.

## Vecteurs de test

Les [valeurs de référence](crates/core/vectors/protected-v1.txt) utilisent les drapeaux 0, nom de fichier `a`, les trois ASCII octets `abc` comme contenu de fichier, identifiant 00 01 … 0f, m = 5 et P = 32. Dans l'ordre des lignes, le fichier contient tous les 234 octets d'en-tête en hexagone, les premiers 32 octets de masque en hexagone, la foulée en décimale et le BLAKE3 digest des premiers N octets physiques après masquage. Le test `archive::tests::vector` vérifie ces valeurs.

Les vecteurs indépendants Reed–Solomon ont été calculés par division polynomiale pour la séquence d'octets 0…(254−P), inclusivement. Le test `independent_rs_vectors` de [archive.rs](crates/core/src/archive.rs) énumère les octets de parité attendus.

<a id="simple"></a>

## Simple

Utilisez un vecteur A4 page avec l'origine en haut à gauche. Placez les marqueurs d'angle et les deux copies d'en-tête comme dans protégé, convertissant les pixels en millimètres en multipliant par 25.4 / 600. Les octets 5 et 6 sont tous les deux 0. Le octet 7 détient le ID du tableau ci-dessous et le octet 8 est 32. L'octet 87 tient la longueur du nom de fichier en octets, de 1 à 64. Conservez le nom de fichier UTF-8 en [88,152), rembourré sur la droite avec des zéros. Tous les octets de [152,198) sont zéro. Les champs restants, l'encodage des en-têtes CRC et Reed–Solomon sont les mêmes que dans les champs protégés.

La charge utile se compose des octets originaux du fichier. L peut être zéro. Le hachage de la charge utile est le BLAKE3 digest du fichier. D = max(1, ceil(L/C)). Utilisez les règles protégées pour le rembourrage, les pages de récupération et le hachage de chaque bloc C-octet. Omettre la compression, le chiffrement, le masquage, la permutation et le conteneur supplémentaire.

| ID | m (mm) | W octets hors XOR | H lignes de données | Lignes RS | C | B |
|---:|---:|---:|---:|---:|---:|---:|
| 5 | 0.5 | 32 | 256 | 37 | 8192 | 37 |
| 6 | 0.7 | 24 | 182 | 27 | 4368 | 20 |
| 7 | 1.0 | 16 | 126 | 20 | 2016 | 10 |

C = W × H. B = ceil(C/223). Pour c de 0 à B−1, former un mot de code raccourci à partir des octets de blocs aux indices c, c+B, c+2B et ainsi de suite à la fin du bloc. Pour l'encodage Reed–Solomon, prépendez des zéros implicites pour atteindre 223 octets de données par mot. Calculez 32 octets de parité en utilisant les mêmes paramètres de champ et de générateur qu'en protégé. Conservez les octets de données dans leur ordre original sur papier. Dans le bloc RS séparé, la parité octet j du mot c a l'index jB+c. Remplissez les huit dernières positions inutilisées avec des zéros lorsque m = 0.7.

Divisez chaque bloc en rangées de W octets. Ajouter un octet sur la droite contenant les XOR des W valeurs. Les numéros de ligne imprimés commencent à 1 séparément dans chaque bloc. Les coordonnées ci-dessous sont en millimètres et les indices commencent à zéro. L'octet c de la rangée r commence aux coordonnées suivantes.

- x = 108 − (9W+8)m/2 + 9cm, où c = W pour le XOR octet.
- y = 35 + 1.5rm pour les données et 35 + 1.5(H+r)m + 4 pour RS.

Chaque octet comprend huit cellules carrées disposées horizontalement du côté m, le plus significatif sur la gauche. Le noir représente 1. L'écart entre les octets est de m. Les échelles verticales sont situées 2.5 mm à l'extérieur des bords de la grille gauche et droite. Centrer les tiques à y+m/2. Les lignes directrices, les numéros de rangée, les échantillons en noir et blanc et les étiquettes de texte ne contiennent aucune donnée.

Si les feuilles de récupération sont insuffisantes, conservez les octets disponibles à leur offset initial. La carte de récupération partielle est un tableau de JSON d'objets avec les champs `offset` (décompensation d'octets à base zéro), `len` (nombre d'octets), `page` (numéro de page à base unique) et `reason`. La valeur `missing_page` indique des octets remplis de zéro. La valeur `uncorrectable` indique des octets incertains dans des mots de code non corrigés. Si le hash de la page échoue mais que Reed–Solomon décodage n'a pas identifié de mot défectueux spécifique, marquez toute la page comme incertaine.
