# PaperBak — Spécification du projet v0.7

[English](paperbak-spec.en.md) · [Русский](paperbak-spec.md) · [Deutsch](paperbak-spec.de.md) · Français · [Español](paperbak-spec.es.md) · [Português (Brasil)](paperbak-spec.pt-BR.md) · [Italiano](paperbak-spec.it.md) · [Polski](paperbak-spec.pl.md) · [Українська](paperbak-spec.uk.md) · [简体中文](paperbak-spec.zh-CN.md)

> Traduction automatique. En cas de doute, consultez la version anglaise. [English](paperbak-spec.en.md)

PaperBak stocke un fichier dans un PDF de A4 feuilles. Il peut récupérer le fichier à partir de scans de feuilles imprimées. L'application de bureau macOS et Ubuntu accepte également l'original PaperBak PDF.

Ce document décrit l'application 0.1.2 et CLI, plus le décodeur autonome Python. Le format d'archive reste **v1**. Voir le [spécification de format](FORMAT.fr.md) pour les règles exactes d'encodage, les coordonnées et les vecteurs de test, et le [README](README.fr.md) pour les instructions de construction et les exemples. Les articles 13 à 14 portent sur les tests en suspens et les décisions futures.

## 1. Objectifs et portée

- La ligne de commande et les interfaces graphiques partagent une bibliothèque centrale.
- Les deux modes sont `protected` (par défaut) et `simple`.
- L'équipement cible est une imprimante monochrome ordinaire et un scanner à plat grand public.
- La première version exclut les codes de couleur, la capture de la caméra téléphonique et plusieurs fichiers d'entrée par travail. Mélanger plusieurs fichiers dans une archive tar d'abord.

## 2. Modes

| | protected | simple |
|---|---|---|
| Compression | zstd | Aucune |
| Chiffrement | Activé sauf désactivé avec `--no-encrypt` | Aucune |
| Taille du module | 4, 5 ou 6 points à 600 dpi | 0.5 / 0.7 / 1.0 mm |
| Par défaut | 5 points (0.21 mm) | 1.0 mm |
| Mise en page des octets | Interlevée | Données séquentielles |
| Récupération manuelle | Numéro | Oui |

## 3. Schéma de feuille commun

La surface imprimable est 190 × 277 mm avec 10 mm marges. Un module noir représente 1 et un module blanc représente 0.

```text
[■]───── header (copy 1) ─────[□]   10 mm
│                               │
│           data area           │  257 mm
│                               │
[□]───── header (copy 2) ─────[□]   10 mm
```

- **Marqueurs d'angle** mesure 7 × 7 mm. La partie supérieure gauche est noire. Les autres suivent la règle du marqueur de synchronisation dans l'article 15 avec 1 mm cellules. Cela permet au décodeur de déterminer l'orientation.
- **En-têtes lisibles par machine** toujours utiliser 0.5 mm modules afin que le décodeur puisse les lire avant de connaître les paramètres de la feuille. Une colonne représente un octet avec le plus significatif en haut. Chacune des deux copies mesure 117 × 4 mm.
  - Une copie est valide si sa CRC correspond après Reed–Solomon (RS) correction. Rejeter le scan si les deux copies sont valides mais diffèrent.
  - Si aucune des deux copies n'est lisible, obtenir les champs communs à partir d'autres feuilles de l'archive. Cela nécessite une archive multi-feuilles. En `protected`, essayez les valeurs du candidat `page_index` jusqu'à ce que RS réussisse, puisque le masque dépend de l'index. En `simple`, il n'y a pas de masque. Inférer le nombre seulement lorsqu'il reste une feuille sans en-tête et qu'il manque exactement un nombre parmi les D + R feuilles. Sinon, entrez le numéro imprimé avec `--page` ou le champ numéro de feuille dans le GUI. Seul le dernier contrôle `payload_hash` confirme une telle feuille.
- **Texte sous chaque en-tête** indique le nom du programme, la version format, le fichier ID, le numéro de feuille et le nombre total de feuilles. Les numéros imprimés commencent à 1 et le champ d'en-tête `page_index` commence à 0. En `protected`, le nom du fichier est omis de l'impression.

## 4. En-tête de feuille

Tous les entiers multi-octets utilisent l'ordre des octets big-endian.

| Champ | Octets | Désignation des marchandises |
|---|---|---|
| magic | 4 | `PBAK` |
| version | 1 | 1 |
| mode | 1 | 0 = simple, 1 = protected |
| flags | 1 | simple → 0 · protected → 0 (legacy), 1 (zstd), 3 (zstd + Chiffrement) |
| module_id | 1 | 1 (réservé) · 2–4 → 4 / 5 / 6 points · 5–7 → 0.5 / 0.7 / 1.0 mm |
| ecc_parity | 1 | Bytes de parité par mot de code |
| file_id | 16 | Identificateur aléatoire |
| page_index | 2 | Indice zéro, avec feuilles de parité après fiches de données |
| data_pages | 2 | D |
| parity_pages | 2 | R |
| payload_len | 8 | Durée de la charge utile |
| payload_hash | 32 | BLAKE3 de la charge utile, y compris l'étiquette pour le chiffrement chiffré |
| page_hash | 16 | Premiers 16 octets du digest BLAKE3 du bloc de feuilles (section 5.2) |
| name_len | 1 | Utilisé seulement en simple, zéro en protégé |
| name | 64 | UTF-8 Zéro rembourré. En simple, tronquer à la limite d'un caractère à au plus 64 octets. Préserver des extensions plus courtes que 60 octets y compris le point |
| salt | 16 | Argon2id |
| nonce | 24 | XChaCha20-Poly1305 |
| argon_m_kib | 4 | Mémoire |
| argon_t | 1 | Passes |
| argon_p | 1 | Parallélisme |
| crc32 | 4 | Couvre tous les champs précédents |

L'en-tête contient 202 octets plus 32 octets de Reed–Solomon parité, totalisant 234 octets. Sans chiffrement, les champs sel, nonce et Argon2 sont zéro.

## 5. Correction d'erreur

### 5.1. Dans une feuille

Reed–Solomon coder plus de GF(2^8) utilise des mots de code d'au plus 255 octets. L'option `--ecc` sélectionne le niveau de correction.

| Niveau | Parité octets | Erreurs d'octets corrigées par mot de code |
|---|---|---|
| Faible | 16 | 8 |
| moyen (par défaut) | 32 | 16 (environ 6 %) |
| Élevée | 64 | 32 (environ 12 %) |

### 5.2. Correction entre feuilles

Reed–Solomon effacement du codage utilise D feuilles de données et R feuilles de parité, avec D + R ≤ 255. Toute feuille R peut être perdue. Set R avec `--parity-pages R`. Par défaut R = 1 lorsque D ≥ 2 et 0 autrement. Ajouter la feuille de données finale avec des zéros. Pour la capacité en feuilles `C`, `D = max(1, ceil(payload_len / C))`. Même un fichier vide dans `simple` a une feuille de données.

Calculer `page_hash` sur le bloc `C`-octet après codage de feuille transversale, y compris le rembourrage zéro sur les feuilles de données, avant d'ajouter la parité à l'intérieur de la feuille, l'entrelacement ou le masquage. Appliquer la même règle aux feuilles de parité. Calculez `payload_hash` sans rembourrage.

Traiter une feuille dont `page_hash` échoue comme une effacement. Utilisez la parité ou un nouveau scan pour le récupérer.

Une archive se compose d'un seul groupe. Pour un R donné, la charge utile maximale est de `(255 − R) × C`. Avec R = 1 et correction moyenne, il s'agit d'environ 46.6 MB à 4 points, 29.8 MB à 5 points et 20.7 MB à 6 points. En simple avec R = 1 les limites sont 512,064 octets à 1.0 mm et 2,080,768 octets à 0.5 mm. La compression dans protégé peut accueillir un fichier original plus grand. Les lectures d'entrée sont limitées à 1 GiB dans les octets protégés et à 2,088,960 dans les octets simples. PaperBak vérifie également la limite D + R après lecture.

## 6. Mode protégé

### 6.1. Encodage du pipeline

```text
[name_len u16][name][size u64][blake3 32][file bytes]
  → zstd (level 19)
  → XChaCha20-Poly1305 (if encryption is enabled)
  → split into sheets and add parity sheets
  → within-sheet RS → interleaving → masking → raster
```

### 6.2. Chiffrement

- Dériver la clé avec Argon2id version 0x13 en utilisant un sel de 16-octet. Les valeurs par défaut sont m = 1 GiB, t = 3 et p = 4.
- XChaCha20-Poly1305 utilise un nonce de 24-octet aléatoire.
- AAD comprend magie, version, mode, drapeaux, fichier_id, sel, nonce et les paramètres Argon2.
- Par défaut, générer une phrase de passe 5-word à partir de la liste 7,776-word EFF (environ 64 bits). L'archive ne contient aucune copie de la phrase de passe. La sortie CLI peut rester dans le défilement terminal. L'utilisateur entre de nouveau la phrase de passe avant l'exportation PDF. Sélectionnez 5 à 32 mots dans le GUI ou avec `--words` dans le CLI.
- Les utilisateurs peuvent fournir leur propre mot de passe. Normalisez-le en Unicode NFC avant la dérivation des clés. Parler de mots de passe faibles.
- L'étiquette d'authentification 16-octet suit le chiffrement et compte vers `payload_len`.
- Utilisez `zeroize` pour effacer le mot de passe, la clé dérivée et les tampons de données principales lors de la publication. L'effacement complet des copies détenues par les bibliothèques, le OS et le terminal ne peut être garanti. Les champs de mot de passe rejettent l'historique d'annulation et de redécoupage.
- **Un mot de passe oublié est irrécupérable.**

Gardez le mot de passe séparé du PDF et des feuilles imprimées. Toute personne ayant une copie d'une archive non chiffrée peut lire son contenu.

### 6.3. Grille

- Utilisez un raster 1-bit à exactement 600 dpi.
- Les marqueurs de synchronisation sont des carrés concentriques mesurant 7 × 7 modules à intervalles de 64 modules. Alignez les marqueurs extérieurs avec les bords de la zone.
- Remplir les modules gratuits rang par rang, le plus significatif d'abord.
- **Entrelacement** places parte `i` de `N = 255 × B` à `(i × s) mod N`. Choisissez `s` comme première coprime entière à N à partir de `floor(N × 6180339887 / 10^10)`. Ici `i = c × 255 + j` pour les mots de code `c` et octet `j`.
- **Masque** applique XOR avec le cours d'eau BLAKE3 XOF généré à partir de `file_id || page_index` pour éviter de grandes zones uniformes.
- Remplir le reste de la zone après `N` octets du même ruisseau.

### 6.4. Capacité par feuille de données

| Module | faible, KB | moyenne, KB | haut, KB |
|---|---:|---:|---:|
| 4 points | 196.458 | 183.306 | 157.002 |
| 5 points | 125.714 | 117.298 | 100.466 |
| 6 points | 87.235 | 81.395 | 69.715 |

1 KB = 1000 octets. Mesures de capacité octets de charge utile. Dans la catégorie protégée, calculez D en utilisant la longueur réelle du conteneur comprimé plus 16 octets lorsqu'ils sont chiffrés. En simple, utilisez la longueur du fichier original. Les feuilles de récupération augmentent le nombre de feuilles sans changer la capacité de chaque feuille de données.

## 7. Mode Simple

### 7.1. Principes

- La charge utile est l'octets de fichier original sans conteneur ou masque.
- Chaque feuille affiche le nom de fichier, la longueur et BLAKE3 digest dans le texte en utilisant une police intégrée avec support cyrillique.
- Tous les éléments utilisent des graphiques vectoriels.
- Sans masque, les repères doivent être indépendants des données. Des écailles noires solides des deux côtés ont une tique à chaque rang. Les échelles de colonnes marquent les limites des octets en haut, en bas et toutes les 32 rangées. Les carrés de référence en noir et blanc fournissent des échantillons de contraste. Les feuilles restent lisibles même si chaque octet est `0x00` ou `0xFF`.

### 7.2. Grille

- Un octet occupe 8 modules horizontaux avec la partie la plus importante à gauche. Une ligne de guidage mince descend au milieu de l'écart de 1-module entre les octets.
- La hauteur de la ligne est de 1.5 modules, avec un diviseur plus épais toutes les 8 lignes.
- Les nombres décimaux apparaissent sur la gauche.
- La dernière colonne contient le XOR de tous les octets de données dans la rangée. Elle est ajoutée au nombre d'octets dans le tableau.
- Les lignes de données viennent en premier, suivies d'un bloc Reed–Solomon séparé.

RS mots de code sont des groupes logiques. Les données de l'octet `i` appartiennent au mot `i mod B` et restent en place sur papier. Parité octet `j` du mot `c` occupe la position `j × B + c` dans le bloc de parité. Utiliser `B = ceil(C / 223)`. Remplir les postes inutilisés (8 octets à 0.7 mm) avec des zéros et les inclure à la ligne XOR.

| Module | Bytes par rangée | Lignes de données | Lignes de parité | Données par feuille |
|---|---|---|---|---|
| 1.0 mm | 16 | 126 | 20 | 2016 octets |
| 0.7 mm | 24 | 182 | 27 | 4368 octets |
| 0.5 mm | 32 | 256 | 37 | 8192 octets |

Simple utilise toujours la correction d'erreur moyenne.

### 7.3. Lecture manuelle

Chaque feuille comprend de brèves instructions en russe et en anglais.

> Chaque rangée contient des octets. Chaque groupe de 8 cellules représente un octet. Noir signifie 1 et blanc signifie 0. De gauche à droite, les poids des cellules sont 128, 64, 32, 16, 8, 4, 2 et 1. Lire les rangées de haut en bas, les octets de gauche à droite et les feuilles par ordre numérique. Omettre le dernier groupe de chaque ligne, qui vérifie les autres groupes en utilisant XOR. Sautez le bloc Reed–Solomon et les feuilles de parité. Arrêtez après le nombre d'octets indiqué dans le champ de longueur du fichier.

## 8. Rust décodeur

1. Conversion de la source en échelle grise. Pour les PDF, le GUI utilise CoreGraphics sur macOS et Poppler /Le Caire sur Ubuntu pour traiter chaque page séparément en mémoire à 4960 × 7016 pixels. Il n'écrit pas de PNGs intermédiaires sur disque.
2. Normaliser le contraste, déterminer l'orientation à partir des marqueurs d'angle et aligner la feuille. Lire les deux copies d'en-tête comme décrit à l'article 3.
3. Dans les cas protégés, raffiner les emplacements des marqueurs de synchronisation, interpoler les décalages et déterminer un seuil à partir de la distribution de la luminosité de l'échantillon. Supprimer le masque, inverser la permutation et corriger les erreurs RS. En simple, les tiques de piste des deux côtés, lire les octets par rangée, vérifier le XOR et corriger les mots de code logiques RS.
4. Vérifiez les haches de feuille. Accepter les feuilles d'une seule archive dans n'importe quel ordre et compter les duplicatas une fois. Abandon de l'assemblage si les paramètres d'archive sont en conflit. Si possible, inclure des feuilles sans header avant de récupérer les blocs manquants de parité.
5. Vérifier le rembourrage zéro et `payload_hash`. Dans protégé, déchiffrer et décompresser le conteneur au besoin et vérifier le nom du fichier, la longueur et BLAKE3 digest du fichier. En simple, le hachage de la charge utile est déjà le hachage de fichier.

Les supports protégés ne peuvent être récupérés que complètement. En simple, si un en-tête est connu mais que trop peu de feuilles sont lisibles, enregistrer des tentatives pour écrire deux fichiers et rapporter une récupération incomplète. Prévisualiser et comparer avec l'original ne créent pas ces fichiers.

- `<name>.partial` conserve la longueur originale et les décalages, remplaçant les octets manquants par des zéros.
- `<name>.partial.json` enregistre des intervalles de `{offset, len, page, reason}`. La raison `missing_page` indique zéro remplissage. La raison `uncorrectable` indique une valeur enregistrée mais incertaine.

### 8.1. Limites d'entrée et garanties

- Argon2id les paramètres doivent satisfaire à m ≤ 4 GiB, t ≤ 10 et p ≤ 16.
- La dimension de balayage plus courte doit être d'au moins 2400 pixels. La superficie maximale est de 200 mégapixels. Un ensemble peut contenir jusqu'à 1000 sources, comptant chacune des PDF pages séparément.
- Le GUI accepte PaperBak PDF jusqu'à 128 MiB chacun avec 1 à 255 pages. Il prend en charge le chiffrement de la charge utile PaperBak mais ne peut pas ouvrir les documents PDF verrouillés par mot de passe.
- Parmi les duplicatas avec un `page_hash` valide, sélectionnez la copie avec le moins d'octets corrigés.
- Le décodeur zstd lit un cadre avec une fenêtre d'au plus 128 MiB, vérifie la taille déclarée et rejette les fichiers supérieurs à 1 GiB.
- Les noms de fichiers de sortie doivent être des chaînes UTF-8 sans chemin de 1 à 255 octets. Rejet `.`, `..`, séparateurs de chemin, colon et caractères de contrôle. Simple applique la règle de tronquage supplémentaire à l'article 4.
- PDF export, récupération et calibrage écrire et synchroniser un fichier temporaire avant de le publier sans remplacer un chemin existant. Sur macOS et Ubuntu, les permissions sont limitées à 0600 pour les nouveaux fichiers et à 0700 pour les nouveaux répertoires. Écrivez d'abord la carte pour obtenir des résultats partiels. Si elle est interrompue avec seulement la carte présente, réessayez dans un nouveau répertoire.
- Les noms cachés, les commandes de texte bidirectionnelles invisibles et les terminaisons ambiguës des noms de fichiers nécessitent un nom de remplacement sûr avant d'enregistrer. Utilisez `decode --name FILE_NAME` dans le CLI ou la boîte de dialogue de renommer dans le GUI. Les en-têtes hérités restent lisibles en vertu des règles originales.
- Un processus séparé `paperbak-render` gère les PDF d'entrée. Chaque document dispose d'un budget de 120 - deuxième CPU. E/S fois dehors après 20 secondes sans progrès. Sur macOS l'assistant vérifie périodiquement la mémoire résidente et sort au-dessus de 1 GiB. Sur Linux l'aide limite son espace d'adresse à 1 GiB, désactive les dumps de noyau et définit no_new_prips. Linux Les aperçus des PDF générés utilisent le même helper. Un processus distinct ne permet pas d'isoler complètement OS.
- Arrêt automatique de la décompression à 128 MiB. Le choix explicite de **Déverrouiller / Ouvrir** permet la décompression jusqu'à 1 GiB. Pour les archives chiffrées, le GUI affiche les exigences de mémoire Argon2id avant l'entrée du mot de passe.

### 8.2. Décodeur indépendant Python

[paperbak_restore.py](recovery/paperbak_restore.py) récupère les deux profils v1 sans Rust, Cargo ou une copie installée de PaperBak. Voir le [configuration et exemples](README.fr.md#recover-with-python) du README. Les limites prévues à l'article 8.1 s'appliquent à la mise en oeuvre de la directive Rust.

- Le script accepte les entrées PNG, TIFF, PDF et répertoire. Il regroupe les feuilles par des champs d'en-tête partagés et conserve le duplicata vérifié avec les corrections les moins nombreuses.
- Pour les feuilles protégées, il suit les déplacements des limites des cellules le long des lignes et des colonnes en utilisant des marques de synchronisation comme ancres. Pour Simple, il marque des octets appartenant à des mots de code non corrigés.
- Chaque archive nécessite au moins un en-tête lisible. Pour les feuilles protégées avec des en-têtes manquants, le décodeur essaie les indices en utilisant le masque et la correction d'erreur. Pour Simple, il indique le nombre lorsqu'il reste une feuille inconnue et une position ouverte. Autrement, fournir `--page N=SCAN` pour chaque feuille d'une seule archive. Les chiffres commencent à 1. Le hachage complet confirme les affectations provisoires.
- Les balayages peuvent contenir jusqu'à 200 mégapixels avec un côté plus court d'au moins 1,000 pixels. Les PDF peuvent contenir jusqu'à 255 pages. Un processus PDFium séparé rend les pages à échelle grise à 600 dpi jusqu'à 40 mégapixels. Chaque invocation a un délai de 35 secondes. Ce processus n'a pas de bac à sable complet OS.
- Utilisez un répertoire de sortie séparé sur un système de fichiers qui prend en charge les liens durs. Le script écrit et synchronise un fichier temporaire avant de le publier sans remplacer un chemin existant. Les nouveaux fichiers ont le mode `0600` sur macOS et Linux. Pour une sortie complète, il saute les fichiers identiques et ajoute un suffixe numérique lorsque le contenu diffère.
- L'état de sortie 0 signifie que toutes les archives reconnues ont été récupérées. Les entrées illisibles peuvent être ignorées. Lorsque Simple feuilles sont insuffisantes, le script écrit la carte et les données décrites à l'article 8 et renvoie 1. Les archives protégées ne produisent aucune sortie partielle.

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

- `encode` accepte les tailles de cellules `4`, `5` ou `6` en protection et `0.5mm`, `0.7mm` ou `1.0mm` en simple. Choisissez 0 à 254 feuilles de récupération sous réserve de D + R ≤ 255. Simple ne prend en charge que la correction moyenne et la sortie non chiffrée.
- `decode`, `info` et `verify` acceptent PNG et TIFF scans. Le GUI soutient l'importation de PDF. L'entrée du mot de passe est interactive. Le `--page` de `decode` utilise la numérotation à base unique.
- `info` lit un en-tête de feuille unique. Il rapporte la longueur de la charge utile dans protégé et aussi le nom du fichier et la taille originale en simple. `verify` compare les octets récupérés avec l'original sans enregistrer un fichier.
- `generate` crée un ensemble de calibrage en `calibration` par défaut. `analyze` traite un seul balayage de calibrage et enregistre les résultats en `report` par défaut. La forme longue de `-o` est `--output`.

## 10. Application de bureau pour macOS et Ubuntu

Source builds offre dix langues dans un menu déroulant. Le sélecteur de langue apparaît sous **Aide**. L'application stocke le choix en `~/Library/Application Support/PaperBak/language` sur macOS. Sur Linux il utilise `$XDG_CONFIG_HOME/paperbak/language` ou `~/.config/paperbak/language` par défaut. Tous les traitements sont locaux. Lecture, compression, création PDF, traitement de page, récupération et Argon2id exécuter dans les tâches de fond.

Dans la source actuelle construit le GUI utilise [JSON catalogues](locales/). Un code de langue sauvegardé prend la priorité. Au premier lancement, l'application vérifie macOS préférences linguistiques ou Linux variables locales, en essayant d'abord la balise exacte, puis une balise moins spécifique (par exemple `ru-RU` → `ru`). L'anglais, c'est l'échec.

La compilation intègre les catalogues et rejette les clés dupliquées ou inconnues, les valeurs blanches et les paramètres de formatage incompatibles. Les cordes manquantes reviennent à l'anglais et échouent au test d'exhaustivité de la traduction en CI. Le langage d'interface n'affecte pas les instructions imprimées.

### 10.1. Enregistrer

Sélectionnez un fichier dans la boîte de dialogue, faites-le glisser dans la fenêtre sur macOS ou X11, ou lancez l'application avec `--input <FILE>`. **Compact** correspond à protégé et **Simple** à simple. Avant la sélection du fichier, l'application affiche la capacité de la feuille en KB au-dessus de l'aperçu. Après le chargement, il montre la taille originale, la taille archivée, le nombre total de feuilles et la ventilation en données et feuilles de récupération. Si simple raccourcit le nom, l'application affiche le nom imprimé.

Changer la taille des cellules, le niveau de correction, le décompte des feuilles de récupération ou le chiffrement met à jour l'estimation. Sélectionnez les feuilles de récupération automatiquement ou manuellement. La préparation PDF est désactivée au-dessus de 255 feuilles. Par exemple, avec la correction moyenne, le chiffrement et la récupération automatique, `demo/julia.png` prend une feuille à 5 points et deux feuilles de données plus une feuille de récupération à 6 points.

L'aperçu montre une mise en page d'échantillon avant la préparation PDF. Avec le chiffrement activé, **Préparer le PDF** demandes de confirmation de phrase de passe. Une fois préparé, le PDF peut être prévisualisé, zoomé et sauvegardé. Changer les paramètres rejette la PDF préparée.

### 10.2. Restaurer

1. Ajouter un ou plusieurs fichiers à l'aide du PDF et scanner le scan ou glisser-déposer sur macOS ou X11. Combiner PDF, PNG et TIFF sources de la même archive. Chaque page PDF obtient sa propre ligne montrant sa position dans le document.
2. La liste montre chaque feuille de numéro d'archive s, le rôle et le nombre d'octets corrigés ou l'erreur. Le résumé montre le mode, le décompte distinct des feuilles utilisables, le décompte requis et l'indemnité de récupération. Supprimer les lignes individuelles ou effacer la liste. En simple, un champ numéro de feuille est disponible pour les scans avec des en-têtes manquants.
3. Le nom de fichier et la taille originale apparaissent sous la liste **avant la sélection du dossier**. Je vais voir un long nom en entier. Pour les fichiers d'au moins 1000 octets, le nombre exact d'octets apparaît aux côtés de KB ou MB.
4. **Comparer à l’original…** vérifie l'égalité des octets. **Restaurer dans un dossier…** invite à une destination. Le fichier récupéré reste hors disque jusqu'à cette action.

| Mode | Lorsque le nom et la taille du fichier deviennent disponibles |
|---|---|
| Simple | Dès que l'en-tête est lu. Avec les feuilles manquantes, la taille affichée est la longueur complète du fichier. L'enregistrement peut donner un résultat partiel tel que décrit dans la section 8. |
| Compact sans mot de passe | Après montage automatique et vérification en mémoire lorsque suffisamment de feuilles utilisables sont disponibles. Si un en-tête est lisible mais que trop peu de feuilles sont utilisables, **Déverrouiller / Ouvrir** commence une tentative de montage manuel. |
| Compact avec un mot de passe | Après avoir entré la phrase de passe, choisir **Déverrouiller / Ouvrir** et compléter la vérification. Un mauvais mot de passe ne révèle aucun champ. |

Dans les deux modes, l'application enregistre et compare le fichier vérifié conservé en mémoire. Importer des caches décodés. Pour les feuilles sans en-tête, l'application vérifie les lectures subséquentes contre le hash d'image aligné. L'ajout du même chemin remplace à nouveau ses pages précédentes. L'annulation arrête la file d'attente après la tâche actuelle. Cinq minutes d'inactivité ferme les dialogues de mot de passe et efface le résultat déchiffré. Modifier le jeu de page, effacer la liste ou les sections de commutation efface à la fois le résultat et le mot de passe entré.

### 10.3. Étalonnage et aide

**Calibrage** crée un ensemble de quatre feuilles et analyse un seul scan PNG ou TIFF. Chapitre 13.1 décrit l'ensemble et le rapport. **Aide** couvre la création d'archives, l'impression, la numérisation et la lecture manuelle.

## 11. Impression et numérisation

- Imprimez à l'échelle exactement 100 %.
- Désactiver l'enregistrement de toner et l'amélioration de l'image.
- Scanner en échelle de gris à 600 dpi ou plus sans corrections automatiques. Enregistrer les fichiers PNG ou TIFF.

## 12. Structure du projet

```text
paperbak/
  crates/core/  # format, ECC, cryptography, rendering, recognition
  crates/cli/   # clap, rpassword
  crates/gui/   # eframe/egui
  recovery/paperbak_restore.py
```

L'écriture [build-macos.sh](scripts/build-macos.sh) construit un `dist/PaperBak.app` signé localement pour macOS 13 ou une version ultérieure. Réglez en option `PAPERBAK_SIGN_IDENTITY` sur une identité de développeur ID. La notariation pour la distribution est une étape distincte. Construisez le CLI séparément avec `cargo build --release -p paperbak`.

Sur Ubuntu, [build-ubuntu.sh](scripts/build-ubuntu.sh) construit un paquetage natif AMD64 ou ARM64 Debian. Il installe le CLI comme `paperbak`, le GUI comme `paperbak-gui`, un lanceur de bureau et le PDF travailleur sous `/usr/lib/paperbak/`. La référence de format hors ligne est dans `/usr/share/doc/paperbak/`. Le GUI prend en charge X11 et Wayland, les dialogues de fichiers portail XDG et le presse-papiers système. Faites glisser et déposez est disponible sur X11 et macOS. Utilisez le sélectionneur de fichiers sur native Wayland. Voir [Ubuntu installation](README.fr.md#install-on-ubuntu).

Le noyau génère des PDF et des utilisations `image` pour les scans et `reed-solomon` pour la correction à l'intérieur de la feuille. [parity.rs](crates/core/src/parity.rs) implémente la récupération des feuilles transversales. Les GUI Utilisations `rfd` pour les dialogues de fichiers et les plateformes spécifiques PDF rendu. [Cargo.lock](Cargo.lock) pins de dépendance versions.

## 13. Étapes de développement

| Étape | Produit |
|---|---|
| 1 | Générateur de feuilles d'essai et analyseur de balayage sans GUI, chiffrement ou conteneur |
| 2 | Impression, numérisation et mesures d'erreurs |
| 3 | Sélection de la géométrie, des marqueurs et de la densité |
| 4 | Définition du format, RS, `FORMAT.md` et vecteurs d'essai |
| 5 | Cycle complet d'encodage et de récupération |
| 6 | Cryptage et fiches de parité |
| 7 | Simple mode et récupération manuelle |
| 8 | CLI, étalonnage et GUI |
| 9 | Safe écrit, protection par mot de passe, processus d'importation PDF séparé, tests de compatibilité et CI |
| 10 | Ubuntu bureau et CLI, PDF worker, paquets Debian et tests multiplateforme v1 |
| 11 | Format v1 et guide de restauration hors ligne · [PDF/A-2b](docs/recovery/PaperBak-v1.fr.pdf) · [Markdown](FORMAT.fr.md) |

**Test de validation sur papier.** Imprimer, numériser et récupérer un octet de fichier 500 KB pour octet. Cette course n'est toujours pas confirmée. Le plan de test couvre également les données aléatoires incompressibles, un fichier vide, tous- `0x00` et tous- `0xFF` entrées, dommages sur papier, scans dupliqués, un mauvais mot de passe et la perte d'une feuille lorsque `R ≥ 1`.

### 13.1. Jeu d ' étalonnage

- Utilisez la géométrie de l'article 15 et des données aléatoires reproductibles.
- La feuille rapide répète des échantillons des trois tailles trois fois à différents endroits. Trois feuilles complètes chacune testent une taille de module.
- Le rapport porte sur les marqueurs détectés, les taux d'erreur de bits et d'octets, les erreurs moyennes et maximales par mot de code, les nombres de mots dépassant les seuils moyens (16) et élevés (32) et la marge de correction moyenne restante par rapport au maximum.
- Les images diagnostiques montrent les marqueurs détectés, l'analyse alignée et une carte d'erreur.

L'ensemble contient `calibration.pdf` et quatre PNG de référence. L' analyse produit `report.json`, `markers.png`, `aligned.png` et `errors.png`.

### 13.2. Résultats vérifiés

- [Essais de restauration · EN](RECOVERY-EXPERIMENTS.md) · Les quatre essais ont reproduit les fichiers originaux octet par octet. Trois utilisaient des scans Epson et le quatrième une image numérique d’une archive chiffrée.
- Les tests Epson L3210 ont utilisé des PNG à échelle grise à 600 dpi. Sur les feuilles d'étalonnage complètes, le pire mot de code avait 26 octets incorrects à 4 points, 7 à 5 points et 2 à 6 points. Cette série a conduit au choix de 5 points et correction moyenne. La première série d'étalonnage avait une échelle effective d'environ 92 %. Utilisez 100 % pour les nouvelles impressions. Les archives n'utilisent plus le profil 3-dot. L'analyseur prend toujours en charge les anciennes feuilles d'étalonnage.
- Les balayages ont donné `julia.png` (111,175 octets), y compris la récupération des feuilles 1 et 3 avec la feuille 2 manquante, et `пример.txt` (64 octets) en simple. Voir [démo](demo/) pour les originaux et les PDF.
- Les tests automatisés couvrent le format, la récupération à partir de PDF et de PDF mixtes et les entrées de balayage, les estimations de feuille, le nom de fichier et l'affichage de la taille, et les mots de passe corrects et incorrects. Exécutez `cargo test --release --workspace` pour la suite régulière. Exécuter `cargo test --release --workspace -- --include-ignored` pour inclure les tests Epson lorsque `calibration-4dots.png`, `calibration-5dots.png`, `calibration-6dots.png`, `julia-5dots.png`, `p1.png`, `p3.png` et `simple.png` sont disponibles localement dans `scans/`.
- Ubuntu 24.04 paquets ont été installés et lancés avec X11 et Wayland dans ARM64 et ont émulé AMD64 conteneurs. Tous deux ont lu les trois pages de la démo macOS PDF et récupéré les fichiers originaux des scans Epson. macOS ont récupéré `julia.png` des pages 1 et 3 des archives créées par les deux Linux constructions. Le test d'aperçu complet chiffré avec une allocation 1 GiB Argon2id n'a été exécuté que sur macOS en raison de la mémoire limitée Docker.
- Le décodeur Python a récupéré `julia.png` (111,175 octets) à partir du scan Epson L3210 `julia-5dots.png` et séparément de `p1.png` et `p3.png` sans feuille 2. Il a récupéré `пример.txt` (64 octets) de `simple.png`. Tous les résultats correspondent à l'octet original pour octet.

## 14. Décisions ouvertes

- Séparer les grandes archives en groupes de feuilles indépendants.
- Test d'impression en duplex pour la mise en valeur. Il est actuellement recommandé d'imprimer un seul côté.
- Une carte de passphrase imprimable distincte reste une proposition.

## 15. Résumé des définitions de v1 format

Voir le [spécification complète](FORMAT.fr.md) pour les vecteurs d'essai. Les formules suivantes couvrent le mode protégé et les codes de correction d'erreur partagés.

**GF(2^8)** utilise le polynôme `0x11D` et l'élément primitif `α = 2`.

**Feuille intérieure et en-tête RS** utilise l'encodage systématique avec le générateur `∏(x − α^i)` pour `i = 0..P−1`. Les données précèdent d'abord la parité, le coefficient de degré le plus élevé. La réduction des omits mène à des zéros.

**Feuille transversale RS** utilise une matrice de Cauchy. Calculer `parity[r] = Σ data[d] / ((D + r) ⊕ d)` octet par octet en GF(2^8).

**CRC32** utilise CRC-32/ISO-HDLC.

**Raster protégé** dimensions sont 4960 × 7016 pixels. La zone de données commence à (236, 472) avec `W = 4488` et `H = 6070`. Pour un module de `m` pixels, `gw = floor(W/m)` et `gh = floor(H/m)`.

**Marqueurs de synchronisation** utiliser `K = ceil((gw−7)/64)` et `L = ceil((gh−7)/64)`. Chaque marqueur commence à `x = min(64k, gw−7)`, `y = min(64l, gh−7)` pour `k = 0..K` et `l = 0..L`. La cellule de marquage (dx, dy) est noire lorsque `max(|dx−3|, |dy−3|) ≠ 2`.

**Mots de code protégés** utiliser `M = (K+1)(L+1)`, `B = floor(floor((gw·gh − 49M)/8) / 255)`, `N = 255B` et `k = 255 − P`. Le mot `c` contient les octets de feuille `[c·k, (c+1)·k)`.

**Masque** utilise le flux BLAKE3 XOF généré à partir de `file_id (16 bytes) || page_index (u16 BE)`. Appliquer dans l'ordre de la position physique après l'entrelacement. Remplir les bits de rechange après `N` octets directement du même flux.
