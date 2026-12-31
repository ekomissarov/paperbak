# PaperBak — Sauvegarder des fichiers sur papier et les restaurer par numérisation

[English](README.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · Français · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Italiano](README.it.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [Télécharger](#download)

PaperBak est un logiciel libre et gratuit de sauvegarde hors ligne pour macOS et Ubuntu. Il encode un fichier sous forme de grille en noir et blanc dans un PDF. Imprimez les pages au format A4, puis numérisez-les à 600 ppp pour retrouver le fichier à l’octet près.

![Impression de julia.png sur trois feuilles A4 et restauration à l’identique à partir de scans à 600 dpi](docs/images/paperbak.png)

L’application et l’outil en ligne de commande utilisent le même format d’archive v1. Vous pouvez créer une sauvegarde sur un système et la restaurer sur l’autre.

> Traduction automatique. En cas de doute, consultez la version anglaise. [English](README.md)

[PaperBak](paperbak-spec.fr.md) · [FORMAT v1](FORMAT.fr.md)

[Feuilles de secours](#how-many-recovery-sheets-do-i-need) · [macOS](#install-on-macos) · [Ubuntu](#install-on-ubuntu) · [Essayer la démo](#try-it-without-a-printer) · [Imprimer une sauvegarde](#make-and-test-a-paper-backup) · [Ligne de commande](#command-line) · [Python](#recover-with-python)

<a id="download"></a>

## Télécharger PaperBak 0.1.3

Téléchargez l'installateur et le somme de contrôle de la même ligne. Enregistrer les deux fichiers dans un seul dossier. L’installation d’un paquet précompilé ne nécessite pas Rust.

| Système | Installateur | Sommes de contrôle | Installation |
|---|---|---|---|
| macOS 13+ · Apple Silicon | [PaperBak-0.1.3-macOS-arm64.dmg](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg.sha256) | [macOS](#install-on-macos) |
| Ubuntu 24.04 · Intel / AMD (amd64) | [paperbak_0.1.3_amd64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |
| Ubuntu 24.04 · ARM64 | [paperbak_0.1.3_arm64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |

[Release notes et tous les fichiers](https://github.com/ekomissarov/paperbak/releases/tag/v0.1.3)

PaperBak 0.1.3 est disponible en dix langues. Choisissez la vôtre sous « Aide » dans la barre latérale.

| Créer une sauvegarde | Restaurer et vérifier |
|:---:|:---:|
| [![PaperBak — 2 feuilles de données et 1 de secours](docs/images/screenshots/fr-save.webp)](docs/images/screenshots/fr-save.webp) | [![PaperBak — Les feuilles 1 et 3 suffisent pour une copie exacte](docs/images/screenshots/fr-restore.webp)](docs/images/screenshots/fr-restore.webp) |
| 2 feuilles de données et 1 de secours | Les feuilles 1 et 3 suffisent pour une copie exacte |

Vous pouvez aussi ouvrir le [PDF de démonstration](demo/parity-test.pdf) directement dans PaperBak.

## Quels fichiers archiver sur papier à long terme ?

Glissez par exemple la copie papier du fichier de configuration d’un appareil dans son manuel d’entretien. En numérisant les feuilles, vous retrouverez le fichier sous le nom enregistré dans l’archive. Pour les notes courtes, le mode Simple permet aussi de retranscrire les données à la main.

Testez la restauration à partir du papier et gardez une copie numérique séparée. Si l’application devient indisponible, le [décodeur Python indépendant](#recover-with-python) peut restaurer les archives v1 à partir des pages numérisées ou d’un PDF PaperBak.

> **Les données sont conçues pour survivre à PaperBak.**
>
> Vous pouvez les restaurer même si le logiciel, son code source et ses développeurs ne sont plus disponibles.

Conservez ce guide avec les feuilles. La restauration exige suffisamment de feuilles lisibles, les paramètres de l’archive, des implémentations des algorithmes indiqués et, en cas de chiffrement, la phrase secrète.

**Format v1 et guide de restauration hors ligne** · [PDF/A-2b](docs/recovery/PaperBak-v1.fr.pdf) · [Markdown](FORMAT.fr.md) · [Essais de restauration · EN](RECOVERY-EXPERIMENTS.md)

## Choisir un mode

| | Compact (par défaut) | Simple |
|---|---|---|
| Meilleur pour | Images, documents et autres petits fichiers binaires | Notes courtes ou données à transcrire à la main |
| Mode CLI | `protected` | `simple` |
| Compression | zstd | Aucune |
| Chiffrement | Sur par défaut, optionnel | Aucune. Toute personne avec une feuille peut lire le nom et les données. |
| Capacité par défaut par fiche de données | 117,298 octets de données d'archives compressées | 2,016 octets du fichier original |
| Restauration | PaperBak reconstitue et vérifie l'ensemble du dossier | PaperBak ou transcription manuelle utilisant les instructions imprimées |

<a id="how-many-recovery-sheets-do-i-need"></a>

## Combien de feuilles de secours faut-il ?

**Ajoutez une feuille de secours par feuille que vous souhaitez pouvoir perdre.** Avec 10 feuilles de données et 2 feuilles de récupération, PaperBak peut restaurer le fichier à partir de **n’importe quelles 10 feuilles sur les 12**. Vous pouvez perdre deux feuilles de données, une de chaque type ou les deux feuilles de secours. Si vous en perdez trois, les neuf restantes ne suffisent plus pour tout restaurer.

Chaque feuille de récupération combine les informations de toutes les feuilles de données. Dans Compact et Simple, **correction d'erreur** réparent les cellules endommagées dans une feuille. Si une feuille est encore illisible après correction, elle compte comme manquante. **Feuilles de secours** laisser PaperBak reconstruire les données manquantes des feuilles distinctes et lisibles qui restent. Scanner la même feuille deux fois compte toujours comme une feuille.

Si votre fichier prend 10 feuilles de données, chaque feuille de récupération ajoute 10 % à la tâche d'impression.

| Des feuilles que vous pouvez perdre | Feuilles de récupération à ajouter | Total des feuilles | Papier supplémentaire |
|---|---:|---:|---:|
| Aucune | 0 | 10 | 0% |
| N'importe lequel 1 | 1 | 11 | 10% |
| N'importe lequel 2 | 2 | 12 | 20% |
| N'importe lequel 3 | 3 | 13 | 30% |
| N'importe lequel 5 | 5 | 15 | 50% |

**Auto** n’ajoute aucune feuille de secours pour une seule feuille de données et en ajoute exactement une au-delà. Il utilise un nombre fixe, quelle que soit la taille de l'archive. Pour l'exemple 10 + 2, sélectionnez **2** manuellement ou passez `--parity-pages 2` sur la ligne de commande. L'archive doit s'inscrire à l'intérieur de 255 feuilles, y compris les feuilles de récupération.

<a id="install-on-macos"></a>

## Installer sur macOS

Le DMG est pour Apple Silicon Macs seulement. Dans Terminal, allez dans le dossier contenant les téléchargements et vérifiez l'image du disque.

```sh
shasum -a 256 -c PaperBak-0.1.3-macOS-arm64.dmg.sha256
```

1. Si la vérification indique `OK`, ouvrez le fichier `.dmg`.
2. Faites glisser **PaperBak.app** dans **Demandes**.
3. Éjectez l'image disque et lancez **PaperBak** de Applications.

La version 0.1.3 est signée localement et n'a pas été notariée par Apple. Si macOS ne peut pas vérifier le développeur et que vous faites confiance à la source, allez à **Paramètres du système → Confidentialité et sécurité** après la première tentative de lancement et sélectionnez **Ouvrir de toute façon** pour PaperBak. Voir [instructions d’Apple](https://support.apple.com/en-us/102445).

### Construisez l'application macOS à partir de source

Construisez l'application à partir de la source sur macOS 13 ou plus tard. Vous avez besoin d'outils de ligne de commande d'Apple s et d'un courant stable [Rust chaîne d'outils](https://www.rust-lang.org/tools/install) avec Cargo. Si les outils Apple manquent, exécutez `xcode-select --install` et terminez l'installateur en premier.

```sh
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-macos.sh
open dist/PaperBak.app
```

Le script construit et signe localement `dist/PaperBak.app`. Vous pouvez le traîner dans Applications. La première compilation peut télécharger des dépendances. Le codage et la récupération fonctionnent hors ligne. Choisissez la langue d'interface ci-dessous **Aide** dans la barre latérale. L'application se souvient de votre choix.

<a id="install-on-ubuntu"></a>

## Installer sur Ubuntu

Exécutez `dpkg --print-architecture` et joignez le résultat (`amd64` ou `arm64`) au [tableau de téléchargement](#download). Pour une autre sortie Ubuntu, [construire le paquet localement](#build-the-ubuntu-package).

Ouvrez un terminal dans le dossier contenant les fichiers `.deb` et `.sha256`. Ces commandes vérifient la somme de contrôle et installent et lancent PaperBak seulement si elle correspond.

```sh
pkg="paperbak_0.1.3_$(dpkg --print-architecture).deb"
sha256sum -c "$pkg.sha256" && sudo apt install "./$pkg" && paperbak-gui
```

Le paquet comprend les références GUI, CLI, Poppler PDF et v1. Vous pouvez également démarrer **PaperBak** à partir du menu Applications. La commande du terminal `paperbak` exécute la CLI. X11 et Wayland utilisent le portail de sélection de fichiers de bureau. Sur natif Wayland, utilisez **Choisir un fichier** ou **Ajouter PDF ou scans**. Faites glisser et déposez est disponible sur X11 et macOS. Le réglage de la langue vit dans `$XDG_CONFIG_HOME/paperbak/language`, par défaut à `~/.config/paperbak/language`. Utilisez **Ctrl+V** pour coller un mot de passe. La référence de format hors ligne est dans `/usr/share/doc/paperbak/`.

<a id="build-the-ubuntu-package"></a>

### Construisez le paquet Ubuntu

Installez un courant stable [Rust chaîne d'outils](https://www.rust-lang.org/tools/install) avec Cargo. Sur Ubuntu Desktop, exécutez ce qui suit dans un terminal. Construisez comme votre utilisateur normal.

```sh
sudo apt update
sudo apt install git build-essential pkg-config python3 libpoppler-glib-dev libwayland-dev libxkbcommon-dev
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-ubuntu.sh
sudo apt install "./dist/paperbak_0.1.3_$(dpkg --print-architecture).deb"
```

Pour le développement `cargo run --locked --release -p paperbak-gui`. Le GUI a besoin d'un pilote OpenGL/ EGL fonctionnel et d'un portail de bureau XDG avec un moteur de sélection de fichiers. Autoriser la mémoire pour le bureau, le rendu PDF et les scans en plus de l'allocation par défaut 1 GiB Argon2id pour les archives chiffrées. Le paquet installe son helper sous `/usr/lib/paperbak/`. Gardez-le avec le GUI pour l'importation et l'aperçu PDF. Les archives utilisent le même format v1 sur les deux plateformes.

<a id="try-it-without-a-printer"></a>

## Essayez sans imprimante

Le dépôt comprend un [Démo à trois feuilles](demo/parity-test.pdf) non chiffré contenant [julia.png](demo/julia.png). Deux feuilles contiennent des données et la troisième fournit la récupération.

1. Ouvrez **Restaurer**, cliquez **Ajouter PDF ou scans** et sélectionnez `demo/parity-test.pdf`. Chaque page de PDF apparaît comme une ligne séparée.
2. Supprimer la ligne pour **Page 2** en utilisant **×**. Cela laisse la feuille de données 1 et la feuille de récupération 3. Le PDF sur disque reste intact.
3. Vérifiez que l'application identifie **julia.png** et indique une taille de **111,175 octets**. Choisissez **Comparer à l’original…** et sélectionnez `demo/julia.png` pour vérifier chaque octet sans enregistrer de copie.
4. Pour conserver le résultat, choisissez **Restaurer dans un dossier…** et sélectionnez un dossier vide.

Vous pouvez également essayer le [archive à une feuille](demo/paperbak-test.pdf) ou le [Simple exemple de texte](demo/simple.pdf). Direct PDF récupération teste l'archive. Pour vérifier votre imprimante et scanner, répétez le test avec des feuilles physiques.

<a id="make-and-test-a-paper-backup"></a>

## Faire et tester une sauvegarde papier

1. **Choisir un fichier.** Dans **Enregistrer**, cliquez sur **Choisir un fichier**. Pour un premier essai, utilisez `demo/julia.png`. L'application affiche la capacité par feuille, les données et les comptes de feuille de récupération, et le total avant que vous exportiez. Pour plusieurs fichiers, mettez-les d'abord en une seule archive.
2. **Choisissez les paramètres.** Commencez par Compact, 5 points et correction moyenne. Avec l'image de l'échantillon, cela prend une feuille. À 6 points, il faut deux feuilles de données plus une feuille de récupération automatique. Les cellules plus grandes sont plus faciles à scanner mais tiennent moins d'octets.
3. **Préparez le PDF.** Cliquez sur **Préparer le PDF**, enregistrez et validez la phrase de passe, examinez les pages, puis cliquez sur **Enregistrer le PDF…**. Entreposez la phrase de passe séparément des feuilles. **Une phrase secrète perdue est irrécupérable.**
4. **Imprimez et numérisez.** Imprimez sur une face unique sur A4 à l'échelle de 100 % et 600 dpi. Éteignez l'ajustement à la page, l'enregistrement de l'encre et l'amélioration de l'image. Scanner chaque page complète, y compris les quatre marques de coin, en 8-bit graysscale à 600 ou 1200 dpi. Épargnez un PNG ou TIFF par feuille. Désactiver le recadrage automatique et les corrections.
5. **Vérifiez la copie papier.** Dans **Restaurer**, ajouter seulement les scans pour ce test, dans n'importe quel ordre. Pour une archive chiffrée, entrez la phrase de passe et cliquez sur **Déverrouiller / Ouvrir**. Vérifiez le nom du fichier et la taille originale, puis utilisez **Comparer à l’original…**. Une comparaison réussie confirme que les scans reproduisent les octets originaux.

Pour une récupération ultérieure, l'application de bureau peut combiner des scans et PDF pages de la même archive. Il compte des feuilles en double une fois. A PaperBak PDF peut contenir jusqu'à 255 pages et être jusqu'à 128 MiB. L'application prend en charge PaperBak ' s propre chiffrement, mais ne peut pas ouvrir un PDF verrouillé avec un mot de passe de document séparé. Choisissez **Annuler** pendant l'importation pour s'arrêter après la tâche actuelle. Les feuilles déjà vérifiées restent disponibles.

### Précautions de restauration

- L'application de bureau conserve les blocs de page décodés en mémoire. Enregistrer un fichier vérifié utilise les mêmes octets que vous avez prévisualisés. Pour remplacer un scan, ajoutez à nouveau son chemin. Les pages sans en-têtes sont vérifiées par rapport à leur image alignée originale avant réutilisation.
- Les champs de mot de passe rejettent l'historique d'annulation et de redécoupage. L'application efface les dialogues de mot de passe et déverrouille les résultats chiffrés après cinq minutes d'inactivité. Le fait de quitter Restore efface également le résultat déverrouillé. Gardez votre phrase de passe séparément.
- Arrêt automatique de la décompression à 128 MiB. Pour continuer avec une archive plus grande, cliquez sur **Déverrouiller / Ouvrir**. La limite de sortie totale est 1 GiB. Vérifiez l'exigence de mémoire Argon2 avant d'ouvrir une archive chiffrée.
- Les PDF importés sont rendus par un processus local séparé avec un budget 120-seconde CPU par document, un délai d'inactivité 20-seconde socket et une limite de mémoire 1 GiB (chien de mémoire résident sur macOS, limite d'espace d'adresse sur Linux). Cela limite les défaillances, mais ne fournit pas de bac à sable OS. Gardez vos bibliothèques OS et PDF à jour. Un contrôle d'octets réussi n'établit pas qui a créé une archive.
- Sur macOS et Ubuntu nouveaux fichiers de sortie sont propriétaires seulement (0600), et les répertoires de sortie nouvellement créés sont privés (0700). Les répertoires existants conservent leurs permissions. Les fichiers de sortie ne sont publiés qu'après une écriture et une synchronisation réussies, sans remplacer les fichiers existants.
- L'application invite à un nouveau nom si un nom stocké est caché ou ambigu. Le CLI accepte un seul nom de fichier visible, par exemple `./target/release/paperbak decode scans/p1.png scans/p3.png -o restored/copy --name recovered.png`. Le contenu du fichier et le format d'archive restent inchangés.

### Capacité et limites

La capacité de Compact dépend de la taille des cellules et de la correction des erreurs. Chaque valeur ci-dessous est le nombre d' octets de charge utile sur une feuille de données A4 à 600 dpi.

| Taille de cellule | Faible | Moyenne | Élevée |
|---|---:|---:|---:|
| 4 points | 196,458 | 183,306 | 157,002 |
| 5 points | 125,714 | **117,298** | 100,466 |
| 6 points | 87,235 | 81,395 | 69,715 |

L'application utilise la virgule KB (1,000 octets). Compact compte le fichier et les métadonnées compressés, plus une balise d'authentification 16-octet lorsqu'elle est chiffrée. Les fichiers déjà compressés peuvent croître légèrement. La limite d'entrée est de 1 GiB, mais l'archive traitée doit toujours s'inscrire dans les 255 feuilles, y compris les feuilles de récupération. Le chiffrement utilise XChaCha20-Poly1305 avec Argon2id, qui utilise 1 GiB de mémoire par défaut.

Simple utilise la correction moyenne et stocke les octets dans leur ordre original. Les noms de fichiers plus longs que 64 UTF-8 octets sont raccourcis. L'application affiche le nom qui apparaîtra sur papier.

| Taille de cellule | octets de données par ligne | Les octets par feuille |
|---|---:|---:|
| 1.0 mm (par défaut) | 16 | 2,016 |
| 0.7 mm | 24 | 4,368 |
| 0.5 mm | 32 | 8,192 |

<a id="command-line"></a>

## Ligne de commande

Le paquet Ubuntu comprend `paperbak`. Si vous l'avez installé, sautez la commande Cargo et remplacez `./target/release/paperbak` par `paperbak` dans tous les exemples. Pour construire une source, exécutez ces commandes à partir de la racine du dépôt.

```sh
cargo build --locked --release -p paperbak
./target/release/paperbak --help
./target/release/paperbak encode demo/julia.png -o sample.pdf
```

La commande par défaut affiche cinq mots aléatoires de l'ensemble [EFF liste de mots](https://www.eff.org/files/2016/07/18/eff_large_wordlist.txt) et vous demande de les répéter. Sur les terminaux compatibles, le CLI utilise l'écran alternatif. L'enregistrement terminal et la capture d'écran peuvent encore enregistrer la phrase. Les invites de mot de passe nécessitent un terminal interactif.

| Option | Effet |
|---|---|
| `--words 7` | Générer une phrase de passe de sept mots. La plage autorisée est 5 – 32. |
| `--own-password` | Prompt pour votre propre mot de passe deux fois. |
| `--no-encrypt` | Gardez la compression, mais laissez quiconque avec l'archive le lire. |
| `--module 5 --ecc medium` | Utilisez les paramètres Compact par défaut. D'autres tailles sont 4 et 6 points. D'autres niveaux de correction sont `low` et `high`. |
| `--parity-pages 2` | Ajoutez deux feuilles de récupération. Utilisez 0 pour désactiver les feuilles de récupération. |

Le CLI lit **PNG ou TIFF scans**. Utilisez l'application de bureau pour l'importation directe PDF. Pour reproduire la démo de pages manquantes sur papier, imprimez les pages 1 et 3 de [parity-test.pdf](demo/parity-test.pdf) et enregistrez les scans sous `scans/p1.png` et `scans/p3.png`.

```sh
./target/release/paperbak info scans/p1.png
./target/release/paperbak verify scans/p3.png scans/p1.png --original demo/julia.png
./target/release/paperbak decode scans/p3.png scans/p1.png -o restored/parity
```

`info` lit une feuille' s en-tête. `verify` compare les octets décodés sans écrire un fichier. `decode` écrit à un répertoire. L'exportation et la récupération d'archives refusent d'écraser les fichiers existants. Traiter les fichiers récupérés de sources inconnues avec soin.

<a id="recover-with-python"></a>

## Restauration avec Python

Télécharger [paperbak_restore.py](recovery/paperbak_restore.py) pour récupérer v1 Compact et Simple archives de PNG, TIFF ou PDF sans l'application ou Rust. Le script est disponible séparément dans le dépôt. Les installateurs 0.1.3 ne l'incluent pas.

Pour l'essayer sans imprimante, lancez ces commandes depuis la racine du dépôt sur macOS ou Ubuntu avec Python 3.10 ou plus tard et `venv`.

Cet exemple utilise Python 3.12. Pour une autre version prise en charge, remplacer `python3.12` par la commande d'interprète correspondante. Créez l'environnement une fois. Dans chaque nouveau terminal, exécutez `source .venv/bin/activate` depuis la racine du projet.

```sh
python3.12 -m venv .venv
source .venv/bin/activate
python -m pip install numpy 'Pillow>=9.1' pypdfium2 zstandard 'cryptography>=44'
python recovery/paperbak_restore.py -o restored/demo demo/parity-test.pdf
cmp demo/julia.png restored/demo/julia.png
```

Si `cmp` se termine sans message avec le code 0, les 111,175 octets sont identiques. Les scans nécessitent NumPy et Pillow, les PDF pypdfium2, les archives compressées zstandard et les archives chiffrées cryptography avec prise en charge d’Argon2id. Le script intègre BLAKE3, le paquet `blake3` est donc facultatif.

Si vous n'avez que les feuilles 1 et 3 de cet exemple, remplacez vos propres chemins de balayage ci-dessous. La feuille 3 fournit les données de récupération pour la feuille 2.

```sh
python recovery/paperbak_restore.py -o restored/scans scans/p1.png scans/p3.png
```

Si vous n'avez téléchargé que le script, remplacez `recovery/paperbak_restore.py` par son emplacement. Vous pouvez passer un dossier au lieu de fichiers individuels. Entrée et sortie par défaut dans le répertoire actuel. Utilisez un dossier vide séparé avec `-o` et des entrées de confiance. Le rendu PDF se déroule dans un processus séparé sans boîte à sable complète OS.

Chaque archive a besoin d'au moins un en-tête lisible. Si le numéro d'une feuille Simple sans en-tête est ambigu, utilisez `--page 2=unknown.png`. Les numéros de feuille commencent à 1. Les archives chiffrées demandent la phrase de passe. Insuffisance Simple feuilles peuvent produire [fichiers de récupération partiels](#incomplete-simple-archives) et le statut de sortie 1.

## Lire une feuille Simple à la main

Le [Démonstration Simple](demo/simple.pdf) code un [64-octet UTF-8 fichier texte](demo/пример.txt). Chaque feuille contient des instructions en anglais et en russe. Vous pouvez générer une nouvelle copie avec la commande suivante.

```sh
./target/release/paperbak encode --mode simple --module 1.0mm demo/пример.txt -o manual.pdf
```

1. Commencez à la ligne 001 du bloc DATA. Chaque groupe de huit cellules représente un octet. De gauche à droite, les poids sont 128, 64, 32, 16, 8, 4, 2 et 1. Ajouter les poids des cellules noires.
2. Dans le premier groupe, les cellules deux et quatre sont noires. Le résultat est `01010000`, ou 64 + 16 = 80, hexadécimal `50`, la lettre **P**. Le groupe suivant donne `41`, la lettre **A**.
3. Écrire chaque octet en deux chiffres hexagonaux, dont `00` pour un groupe vide. Lire de gauche à droite, puis de haut en bas. Le groupe XOR le plus droit vérifie la rangée. XOR de tous les groupes, y compris l'octet de contrôle, devrait donner zéro. Laissez l'octet de vérification hors du dossier.
4. La première ligne doit se lire `50 41 50 45 52 42 41 4B 20 53 49 4D 50 4C 45 0A`. Quatre rangées de 16 octets complètent cet exemple. Préservez les UTF-8 octets originaux.
5. Pour les fichiers plus gros, lisez DATA feuilles dans l'ordre. Sautez les blocs Reed–Solomon et PARITY feuilles. Arrêtez à la longueur du fichier imprimé. Pour transformer vos paires de hexagones en un fichier, lancez `xxd -r -p bytes.hex > manual-copy.txt`. Comparez son hachage BLAKE3 avec la valeur imprimée.

<a id="incomplete-simple-archives"></a>

### Incomplet Simple archives

Si les deux copies d'en-tête sur une feuille sont illisibles, PaperBak a besoin d'au moins un en-tête valide ailleurs dans l'archive. Il peut déduire une seule position manquante. Pour les cas ambigus, inscrivez le numéro de page imprimé dans l'application ou utilisez `--page` avec `decode`.

```sh
./target/release/paperbak decode p1.png p3.png --page 2=p2.png -o restored/set
```

Si les feuilles de récupération ne peuvent pas couvrir les données manquantes, Simple peut enregistrer un fichier se terminant par `.partial` et une carte correspondant à `.partial.json` tout en signalant une erreur. Les plages manquantes contiennent des zéros et les plages incertaines contiennent des octets non vérifiés. Gardez toujours la carte avec le fichier. La carte est d'abord écrite. Si seulement une carte reste après une interruption, réessayez dans un nouveau répertoire. La taille affichée est la longueur originale complète. Compact ne renvoie qu'un fichier complet et vérifié.

## Étalonner votre imprimante et scanner

Les scans d'étalonnage `scans/calibration-4dots.png`, `scans/calibration-5dots.png` et `scans/calibration-6dots.png` contiennent des schémas d'essai. Utilisez `analyze` pour ces feuilles. Pour la récupération d'une feuille, utilisez `scans/julia-5dots.png`. Ces analyses Epson sont des fichiers locaux exclus du dépôt.

Ouvrez **Calibrage** dans l'application ou exécutez les commandes suivantes. La seconde commande vérifie l'analyseur sur une image de référence sans imprimer quoi que ce soit.

```sh
./target/release/paperbak generate -o calibration
./target/release/paperbak analyze calibration/quick.png -o report/reference
```

Ouvrez le `calibration/calibration.pdf` généré. La page 1 compare trois tailles de cellules. Pages 2 – 4 test 4, 5 et 6 points sur toute une page. Commencez par les pages 1 et 3. Scannez chacun séparément et utilisez un nouveau répertoire de rapports pour chaque exécution. Les deux commandes d'étalonnage refusent d'écraser les sorties existantes.

```sh
./target/release/paperbak analyze scans/calibration-5dots.png -o report/scan-01
```

- `report.json` enregistre les taux d'erreur, les marqueurs détectés et le nombre d'erreurs par mot de code 255-octet. `max_errors` est le moins élevé. `margin` est 16 moins le nombre de mots `over_limit` et `over_limit_high` dépassant respectivement 16 et 32.
- `markers.png` montre des marques de synchronisation détectées et manquantes. `aligned.png` montre l'échelle de gris alignée. `errors.png` marque des bits incorrects en noir.

Si la marge est proche de zéro, essayez des cellules plus grandes ou une correction plus forte. Répéter l'essai en pleine page. Sur le projet s Epson L3210, 5 points avec correction moyenne ont bien fonctionné à 600 dpi. Vérifiez votre propre matériel avant de choisir un réglage plus dense.

## Développement et références

```sh
cargo test --locked --release --workspace
cargo clippy --locked --release --workspace --all-targets -- -D warnings
```

Le [flux de travail de sécurité](.github/workflows/security.yml) vérifie macOS et Ubuntu construit et RustSec avis sur les pousses, les demandes de tirage et un horaire hebdomadaire. Exécutez `cargo audit --deny warnings` localement avec l'audit du fret installé.

Le script macOS build est par défaut à la signature locale ad hoc. Pour la distribution, définissez `PAPERBAK_SIGN_IDENTITY` à un développeur ID Identité de l'application. Le script signe l'aide et l'application. La distribution à l'extérieur du Mac App Store nécessite également une étape de notation séparée avant la publication.

Ubuntu CI construit des paquets Debian natifs, les installe et lance le GUI sous Xvfb et Weston sans tête. Après l'installation du paquet, reproduire ceci avec `sudo apt install xvfb xauth xdotool weston desktop-file-utils dbus-x11 libgl1-mesa-dri` et `dbus-run-session -- ./scripts/test-ubuntu.sh`.

Les tests qui nécessitent des scans Epson locaux sont ignorés par défaut. Exécutez `cargo test --locked --release --workspace -- --include-ignored` pour les inclure lorsque les scans sont disponibles. La spécification du projet ([English](paperbak-spec.en.md) · [Русский](paperbak-spec.md)) énumère les fichiers requis. La référence de format v1 ([English](FORMAT.en.md) · [Русский](FORMAT.md)) comprend les vecteurs de mise en page et d'essai. Simple feuilles utilisent [Liberation Mono](crates/core/fonts/LICENSE_LIBERATION) pour le texte cyrillique.

### Traduire l'interface

Une compilation de sources utilise les préférences de votre langue système jusqu'à ce que vous choisissez une langue manuellement. L'anglais, c'est l'échec. L'application intègre les traductions au moment de la construction. Changer le langage de l'interface laisse les feuilles imprimées et le format v1 inchangé.

Pour ajouter une langue, copie [en.json](locales/en.json) à `locales/<code>.json` (par exemple `nl.json`). Indiquez le nom de la langue dans cette langue sous `locale.name`. Traduire les valeurs, garder les clés et les placeholders tels que `{0}` et `{0:.2}` intacts. Vous pouvez réorganiser les lieux. Voir [ru.json](locales/ru.json) pour un exemple et courir `cargo test --locked --release -p paperbak-gui`. Reconstruire ajoute automatiquement le langage au sélecteur.

## Licences

PaperBak est libre et open source. Le code source est disponible sous le [MIT License](LICENSE).

Le [spécification de format d'archive](FORMAT.fr.md), y compris ses vecteurs de test, est dédié au domaine public sous [CC0 1.0 Universal](LICENSE-CC0). Vous pouvez l'utiliser pour construire et tester un décodeur indépendant sans compter sur l'application PaperBak.

Les composants tiers conservent leurs propres licences. La police Liberation Mono groupée est distribuée sous la [SIL Open Font License 1.1](crates/core/fonts/LICENSE_LIBERATION).

[Noto Sans SC](crates/gui/fonts/OFL.txt) · SIL Open Font License 1.1

## Appui

PaperBak est libre d'utilisation. Les dons volontaires sont les bienvenus.

| Cryptomonnaie | Réseau | Adresse du portefeuille |
|---|---|---|
| Bitcoin (BTC) | Bitcoin | `bc1qylpg50j5aqmuw3vjst499ca6lar8kpgthae0dk` |
| Ether (ETH) | Ethereum | `0xa8900c012c3CB51b71C1A135a77d5A8e15999e6C` |
| Solana (SOL) | Solana | `6RCHo3tqCpa8aacL9ZRPC6JPxfSRPB13uDCdPknox2c1` |
| Toncoin (TON) | TON | `UQA5MRLYZUrgEo8Guc9hBZdLyaAqgE5bl4rMpXsiVEIxYAhj` |
