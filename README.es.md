# PaperBak — Copias de seguridad en papel y recuperación desde escaneos

[English](README.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · Español · [Português (Brasil)](README.pt-BR.md) · [Italiano](README.it.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [Descargar](#download)

PaperBak es una herramienta gratuita y de código abierto para hacer copias de seguridad sin conexión en macOS y Ubuntu. Codifica un archivo como una cuadrícula en blanco y negro en un PDF. Imprime las hojas en A4 y escanéalas a 600 ppp para recuperar el archivo byte por byte.

![Impresión de julia.png en tres hojas A4 y recuperación exacta a partir de escaneos a 600 ppp](docs/images/paperbak.png)

La aplicación de escritorio y la herramienta de línea de comandos usan el mismo formato de archivo v1. Puedes crear una copia en un sistema y restaurarla en el otro.

> Traducción automática. En caso de duda, consulta la versión en inglés. [English](README.md)

[PaperBak](paperbak-spec.es.md) · [FORMAT v1](FORMAT.es.md)

[Hojas de recuperación](#how-many-recovery-sheets-do-i-need) · [macOS](#install-on-macos) · [Ubuntu](#install-on-ubuntu) · [Probar la demo](#try-it-without-a-printer) · [Imprimir una copia](#make-and-test-a-paper-backup) · [Línea de comandos](#command-line) · [Python](#recover-with-python)

<a id="download"></a>

## Descargar PaperBak 0.1.3

Descargue el instalador y el checksum de la misma fila. Guarda ambos archivos en una carpeta. No necesitas Rust para instalar un paquete precompilado.

| Sistema | Installer | Checksum | Instalación |
|---|---|---|---|
| macOS 13+ · Apple Silicon | [PaperBak-0.1.3-macOS-arm64.dmg](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg.sha256) | [macOS](#install-on-macos) |
| Ubuntu 24.04 · Intel / AMD (amd64) | [paperbak_0.1.3_amd64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |
| Ubuntu 24.04 · ARM64 | [paperbak_0.1.3_arm64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |

[Notas de lanzamiento y todos los archivos](https://github.com/ekomissarov/paperbak/releases/tag/v0.1.3)

PaperBak 0.1.3 está disponible en diez idiomas. Elige el tuyo debajo de «Ayuda» en la barra lateral.

| Crear una copia | Restaurar y verificar |
|:---:|:---:|
| [![PaperBak — 2 hojas de datos y 1 de recuperación](docs/images/screenshots/es-save.webp)](docs/images/screenshots/es-save.webp) | [![PaperBak — Las hojas 1 y 3 bastan para una copia idéntica](docs/images/screenshots/es-restore.webp)](docs/images/screenshots/es-restore.webp) |
| 2 hojas de datos y 1 de recuperación | Las hojas 1 y 3 bastan para una copia idéntica |

También puedes abrir el [PDF de ejemplo](demo/parity-test.pdf) directamente en PaperBak.

## ¿Qué archivos conviene conservar en papel a largo plazo?

Por ejemplo, guarda una copia impresa del archivo de configuración de un equipo junto con su manual de mantenimiento. Al escanear las hojas, recuperarás el archivo con el nombre guardado en la copia. Para notas breves, el modo Simple también permite transcribir los datos a mano.

Prueba la restauración desde el papel y guarda una copia digital aparte. Si la aplicación deja de estar disponible, el [decodificador independiente en Python](#recover-with-python) puede recuperar copias v1 desde escaneos o un PDF de PaperBak.

> **PaperBak está diseñado para que los datos perduren más que el programa.**
>
> Puedes recuperar los datos aunque ya no estén disponibles el programa original, su código fuente ni sus desarrolladores.

Guarda la guía con las hojas. Necesitarás suficientes hojas legibles, los parámetros del archivo, implementaciones de los algoritmos indicados y, si hay cifrado, la contraseña.

**Formato v1 y guía de recuperación sin conexión** · [PDF/A-2b](docs/recovery/PaperBak-v1.es.pdf) · [Markdown](FORMAT.es.md) · [Pruebas de recuperación · EN](RECOVERY-EXPERIMENTS.md)

## Elegir un modo

| | Compacto (por defecto) | Simple |
|---|---|---|
| Mejor para | Imágenes, documentos y otros pequeños archivos binarios | Notas cortas o datos que necesite transcribir a mano |
| Modo CLI | `protected` | `simple` |
| Compresión | zstd | Ninguno |
| Cifrado | Por defecto, opcional | Cualquier persona con una hoja puede leer el nombre y los datos. |
| Capacidad predeterminada por hoja de datos | 117,298 bytes de datos de archivos comprimidos | 2,016 bytes de archivo original |
| Recuperación | PaperBak reconstruye y comprueba todo el archivo | PaperBak o transcripción manual usando las instrucciones impresas |

<a id="how-many-recovery-sheets-do-i-need"></a>

## ¿Cuántas hojas de recuperación necesito?

**Añade una hoja de recuperación por cada hoja que quieras poder perder.** Con 10 hojas de datos y 2 hojas de recuperación, PaperBak puede restaurar el archivo de **cualesquiera 10 de las 12 hojas**. Puedes perder dos hojas de datos, una de cada tipo o las dos de recuperación. Si pierdes tres, las nueve restantes no bastan para recuperarlo todo.

Cada hoja de recuperación combina información de todas las hojas de datos. En Compact y Simple, **corrección** repara las células dañadas dentro de una hoja. Si una hoja sigue siendo inalcanzable después de la corrección, cuenta como falta. **Hojas de recuperación** dejar PaperBak reconstruir datos perdidos de las hojas distintas y legibles que permanecen. Escaneando la misma hoja dos veces todavía cuenta como una hoja.

Si su archivo toma 10 hojas de datos, cada hoja de recuperación añade 10 % al trabajo de impresión.

| Hojas que puedes perder | Hojas de recuperación para añadir | Total de hojas | Papel extra |
|---|---:|---:|---:|
| Ninguno | 0 | 10 | 0% |
| Cualquier 1 | 1 | 11 | 10% |
| Cualquier 2 | 2 | 12 | 20% |
| Cualquier 3 | 3 | 13 | 30% |
| Cualquier 5 | 5 | 15 | 50% |

**Auto** no añade hojas de recuperación si solo hay una hoja de datos y añade una si hay más. Utiliza un recuento fijo sin importar el tamaño del archivo. Para el ejemplo 10 + 2, seleccione **2** manualmente o pasar `--parity-pages 2` en la línea de comandos. El archivo debe caber dentro de 255 hojas, incluyendo hojas de recuperación.

<a id="install-on-macos"></a>

## Instala en macOS

El DMG es sólo para Apple Silicon Macs. En Terminal, vaya a la carpeta que contiene ambas descargas y verifique la imagen del disco.

```sh
shasum -a 256 -c PaperBak-0.1.3-macOS-arm64.dmg.sha256
```

1. Si el cheque informa `OK`, abra el archivo `.dmg`.
2. Arrastre **PaperBak.app** en **Aplicaciones**.
3. Echa la imagen del disco y el lanzamiento **PaperBak** de Aplicaciones.

La versión 0.1.3 está firmada localmente y no ha sido notariada por Apple. Si macOS no puede verificar el desarrollador y usted confía en la fuente, vaya a **Configuración del sistema → Privacidad &amp; Seguridad** después del primer intento de lanzamiento y seleccione **Abran de todos modos** para PaperBak. Véase [instrucciones de Apple](https://support.apple.com/en-us/102445).

### Construir la aplicación macOS de la fuente

Construir la aplicación de la fuente en macOS 13 o posterior. Usted necesita Apple' s Herramientas de línea de comandos y un establo actual [Rust cadena de herramientas](https://www.rust-lang.org/tools/install) con Cargo. Si faltan las herramientas de Apple, ejecute `xcode-select --install` y termine el instalador primero.

```sh
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-macos.sh
open dist/PaperBak.app
```

El script construye y localmente firmas `dist/PaperBak.app`. Puedes arrastrarlo a Aplicaciones. La primera compilación puede descargar dependencias. Trabajo de codificación y recuperación fuera de línea. Elija el idioma de la interfaz debajo de **Ayuda** en la barra lateral. La aplicación recuerda tu elección.

<a id="install-on-ubuntu"></a>

## Instala en Ubuntu

Correr `dpkg --print-architecture` y coincidir con el resultado (`amd64` o `arm64`) al [descarga de mesa](#download). Para otra liberación de Ubuntu, [construir el paquete localmente](#build-the-ubuntu-package).

Abra una terminal en la carpeta que contenga los archivos `.deb` y `.sha256`. Estos comandos verifican la suma de comprobación e instalan y lanzan PaperBak sólo si coinciden.

```sh
pkg="paperbak_0.1.3_$(dpkg --print-architecture).deb"
sha256sum -c "$pkg.sha256" && sudo apt install "./$pkg" && paperbak-gui
```

El paquete incluye la referencia GUI, CLI, Poppler PDF ayudante y v1 formato. También puede iniciar **PaperBak** en el menú de aplicaciones. El comando terminal `paperbak` ejecuta el CLI. Tanto X11 como Wayland utilizan el portal de selección de archivos de escritorio. En nativo Wayland, utilice **Elegir archivo** o **Añadir PDF o escaneos**. La arrastre y la caída están disponibles en X11 y macOS. La configuración del idioma vive en `$XDG_CONFIG_HOME/paperbak/language`, por defecto a `~/.config/paperbak/language`. Use **Ctrl+V** para pegar una contraseña. La referencia en formato offline es en `/usr/share/doc/paperbak/`.

<a id="build-the-ubuntu-package"></a>

### Construir el paquete Ubuntu

Instala un establo actual [Rust cadena de herramientas](https://www.rust-lang.org/tools/install) con Cargo. En Ubuntu Desktop, ejecute lo siguiente en una terminal. Construya como usuario normal.

```sh
sudo apt update
sudo apt install git build-essential pkg-config python3 libpoppler-glib-dev libwayland-dev libxkbcommon-dev
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-ubuntu.sh
sudo apt install "./dist/paperbak_0.1.3_$(dpkg --print-architecture).deb"
```

Para uso del desarrollo `cargo run --locked --release -p paperbak-gui`. El GUI necesita un controlador OpenGL/ EGL que funcione y un portal de escritorio XDG con un backend selector de archivos. Permitir la memoria para el escritorio, PDF renderización y escaneos además de la asignación por defecto 1 GiB Argon2id para archivos cifrados. El paquete instala su ayudante bajo `/usr/lib/paperbak/`. Mantenlo con el GUI para PDF importación y vista previa. Los archivos utilizan el mismo formato v1 en ambas plataformas.

<a id="try-it-without-a-printer"></a>

## Pruébalo sin una impresora

El repositorio incluye un [demo de tres hojas](demo/parity-test.pdf) no cifrado que contiene [julia.png](demo/julia.png). Dos hojas contienen datos y el tercero proporciona recuperación.

1. Abra **Restaurar**, haga clic en **Añadir PDF o escaneos** y seleccione `demo/parity-test.pdf`. Cada página PDF aparece como una fila separada.
2. Retire la fila para **Página 2** utilizando **×**. Esto deja hoja de datos 1 y hoja de recuperación 3. El PDF en disco permanece intacto.
3. Compruebe que la aplicación identifica **julia.png** e informa de un tamaño de **111,175 bytes**. Elija **Comparar con el original…** y seleccione `demo/julia.png` para comprobar cada byte sin guardar una copia.
4. Para mantener el resultado, elija **Restaurar en carpeta…** y seleccione una carpeta vacía.

También puede probar el [archivo de hoja única](demo/paperbak-test.pdf) o el [Ejemplo de texto Simple](demo/simple.pdf). La recuperación directa PDF prueba el archivo. Para comprobar su impresora y escáner, repita el examen con hojas físicas.

<a id="make-and-test-a-paper-backup"></a>

## Hacer y probar una copia de seguridad de papel

1. **Elegir archivo.** En **Guardar**, haga clic en **Elegir archivo**. Para una primera prueba, use `demo/julia.png`. La aplicación muestra la capacidad por hoja, los datos y las hojas de recuperación cuentan, y el total antes de exportar. Para varios archivos, primero los envases en un archivo.
2. **Elige los ajustes.** Comience con Compact, 5 puntos y corrección media. Con la imagen de la muestra, esto toma una hoja. En 6 puntos se necesitan dos hojas de datos más una hoja de recuperación automática. Las células más grandes son más fáciles de escanear pero tienen menos bytes.
3. **Prepara el PDF.** Haga clic en **Preparar PDF**, registre y confirme la contraseña, revise las páginas y haga clic en **Guardar PDF…**. Guarde la contraseña separada de las hojas. **No se puede recuperar una frase de acceso perdida.**
4. **Imprime y escanea.** Imprima una cara sola en A4 a escala 100 % y 600 dpi. Apaga el ajuste a página, ahorro de tinta y mejora de imagen. Escríbase cada página completa, incluyendo las cuatro marcas de esquina, en 8-bit grayscale en 600 o 1200 dpi. Guardar un PNG o TIFF por hoja. Desactivar el cropping automático y las correcciones.
5. **Verifica la copia en papel.** En **Restaurar**, añadir sólo los escaneos para esta prueba, en cualquier orden. Para un archivo cifrado, introduzca la contraseña y haga clic en **Desbloquear / Abrir**. Compruebe el nombre del archivo y el tamaño original, luego utilice **Comparar con el original…**. Una comparación exitosa confirma que los escaneos reproducen los bytes originales.

Para la recuperación posterior, la aplicación de escritorio puede combinar escaneados y PDF páginas del mismo archivo. Cuenta las hojas duplicadas una vez. Un PaperBak PDF puede contener hasta 255 páginas y ser hasta 128 MiB. La aplicación admite PaperBak ' s encriptación propia pero no puede abrir un PDF bloqueado con una contraseña de documento separada. Elija **Cancelar** durante la importación para detenerse después de la tarea actual. Las hojas ya comprobadas permanecen disponibles.

### Precauciones al restaurar

- La aplicación de escritorio mantiene bloques de página decodificados en memoria. Salvar un archivo verificado utiliza los mismos bytes que previsó. Para reemplazar un escaneo, agregue su camino de nuevo. Las páginas sin cabeza se revisan contra su imagen alineada original antes de reutilizar.
- Campos de contraseña descartan el deshacer y rehacer la historia. La aplicación aclara los diálogos de contraseña y desbloquea los resultados cifrados después de cinco minutos de inactividad. Dejar la Restauración también aclara el resultado desbloqueado. Mantenga su contraseña separadamente.
- La descompresión automática se detiene en 128 MiB. Para continuar con un archivo más grande, haga clic en **Desbloquear / Abrir**. El límite de salida total es 1 GiB. Compruebe el requisito de memoria Argon2 antes de abrir un archivo cifrado.
- Los PDF importados se realizan por un proceso local independiente con un presupuesto 120-segundo CPU por documento, un cronograma de inactividad 20-segundo y un límite de memoria 1 GiB (residente de memoria en macOS, dirección límite del espacio en Linux). Esto limita las fallas pero no proporciona una caja de arena OS. Mantenga sus OS y PDF bibliotecas al día. Un cheque de byte exitoso no establece quién creó un archivo.
- En macOS y Ubuntu los nuevos archivos de salida son sólo propietario (0600), y los directorios de salida recién creados son privados (0700). Los directorios existentes mantienen sus permisos. Los archivos de salida se publican sólo después de una escritura y sincronización exitosa, sin reemplazar los archivos existentes.
- La aplicación pide un nuevo nombre si un nombre almacenado es oculto o ambiguo. El CLI acepta un solo nombre de archivo visible, por ejemplo `./target/release/paperbak decode scans/p1.png scans/p3.png -o restored/copy --name recovered.png`. Contenido de archivo y formato de archivo permanecen sin cambios.

### Capacidad y límites

La capacidad de Compact depende del tamaño de la célula y de la cantidad de corrección de errores. Cada valor a continuación es el número de bytes de carga útil en una hoja de datos A4 a 600 dpi.

| Tamaño de celda | Baja | Media | Alta |
|---|---:|---:|---:|
| 4 puntos | 196,458 | 183,306 | 157,002 |
| 5 puntos | 125,714 | **117,298** | 100,466 |
| 6 puntos | 87,235 | 81,395 | 69,715 |

La aplicación utiliza decimal KB (1,000 bytes). Compact cuenta el archivo comprimido y los metadatos, además de una etiqueta de autenticación de 16 bytes cuando está encriptada. Los archivos ya comprimidos pueden crecer ligeramente. El límite de entrada es 1 GiB, pero el archivo procesado todavía tiene que encajar en 255 hojas incluyendo hojas de recuperación. Encryption utiliza XChaCha20-Poly1305 con Argon2id, que utiliza 1 GiB de memoria por defecto.

Simple utiliza los bytes de correcciones medias y tiendas en su orden original. Los nombres de archivos más largos de 64 UTF-8 bytes se acortan. La aplicación muestra el nombre que aparecerá en papel.

| Tamaño de celda | bytes de datos por fila | Bytes por hoja |
|---|---:|---:|
| 1.0 mm (por defecto) | 16 | 2,016 |
| 0.7 mm | 24 | 4,368 |
| 0.5 mm | 32 | 8,192 |

<a id="command-line"></a>

## Línea de comandos

El paquete Ubuntu incluye `paperbak`. Si lo instala, omita el comando Cargo y reemplace `./target/release/paperbak` con `paperbak` en todos los ejemplos. Para construir una fuente, ejecute estos comandos de la raíz del repositorio.

```sh
cargo build --locked --release -p paperbak
./target/release/paperbak --help
./target/release/paperbak encode demo/julia.png -o sample.pdf
```

El comando predeterminado muestra cinco palabras aleatorias del paquete [EFF lista de palabras](https://www.eff.org/files/2016/07/18/eff_large_wordlist.txt) y le pide que las repita. En los terminales compatibles el CLI utiliza la pantalla alterna. El registro de la terminal y la captura de la pantalla aún pueden registrar la frase. Los avisos de contraseña requieren un terminal interactivo.

| Opción | Efecto |
|---|---|
| `--words 7` | Generar una contraseña de siete palabras. El rango permitido es 5 – 32. |
| `--own-password` | Promueve para su propia contraseña dos veces. |
| `--no-encrypt` | Mantenga la compresión pero deje que cualquiera con el archivo lo lea. |
| `--module 5 --ecc medium` | Utilice el predeterminado Compact configuración. Otros tamaños son 4 y 6 otros niveles de corrección `low` y `high`, |
| `--parity-pages 2` | Añadir dos hojas de recuperación. Use 0 para desactivar las hojas de recuperación. |

El CLI dice **PNG ó TIFF escaneados**. Utilice la aplicación de escritorio para importación directa PDF. Para reproducir la demo de página desaparecida en papel, imprimir páginas 1 y 3 de [parity-test.pdf](demo/parity-test.pdf) y guardar los escaneos como `scans/p1.png` y `scans/p3.png`.

```sh
./target/release/paperbak info scans/p1.png
./target/release/paperbak verify scans/p3.png scans/p1.png --original demo/julia.png
./target/release/paperbak decode scans/p3.png scans/p1.png -o restored/parity
```

`info` lee un encabezado de hoja s. `verify` compara los bytes decodificados sin escribir un archivo. `decode` escribe a un directorio. La exportación de archivos y la recuperación se niegan a sobreescribir los archivos existentes. Trate de archivos recuperados de fuentes desconocidas con cuidado.

<a id="recover-with-python"></a>

## Recuperación con Python

Descargar [paperbak_restore.py](recovery/paperbak_restore.py) para recuperar v1 Compact y Simple archivos de PNG, TIFF o PDF sin la aplicación o Rust. El script está disponible por separado en el repositorio. Los 0.1.3 instaladores no lo incluyen.

Para probarlo sin una impresora, ejecute estos comandos desde la raíz del repositorio en macOS o Ubuntu con Python 3.10 o posterior y `venv`.

Este ejemplo utiliza Python 3.12. Para otra versión compatible, sustituya `python3.12` por el comando correspondiente del intérprete. Crea el medio ambiente una vez. En cada nueva terminal, ejecutar `source .venv/bin/activate` desde la raíz del proyecto.

```sh
python3.12 -m venv .venv
source .venv/bin/activate
python -m pip install numpy 'Pillow>=9.1' pypdfium2 zstandard 'cryptography>=44'
python recovery/paperbak_restore.py -o restored/demo demo/parity-test.pdf
cmp demo/julia.png restored/demo/julia.png
```

Si `cmp` termina sin mostrar mensajes y devuelve el código 0, los 111,175 bytes coinciden. Los escaneos requieren NumPy y Pillow, los PDF requieren pypdfium2, las copias comprimidas necesitan zstandard y las cifradas, cryptography con soporte para Argon2id. El script incluye BLAKE3, por lo que el paquete `blake3` es opcional.

Si sólo tiene hojas 1 y 3 de este ejemplo, sustituya sus propias rutas de exploración a continuación. La hoja 3 suministra los datos de recuperación para la hoja 2.

```sh
python recovery/paperbak_restore.py -o restored/scans scans/p1.png scans/p3.png
```

Si descargas sólo el script, reemplace `recovery/paperbak_restore.py` con su ubicación. Puedes pasar una carpeta en lugar de archivos individuales. Entrada y salida predeterminado al directorio actual. Utilice una carpeta vacía separada con `-o` y entradas de confianza. PDF El renderizado se ejecuta en un proceso separado sin una caja de arena completa OS.

Cada archivo necesita al menos un encabezado legible. Si el número de una hoja sin cabecera Simple es ambiguo, utilice `--page 2=unknown.png`. Los números de hoja comienzan en 1. Los archivos cifrados son necesarios para la contraseña. Las hojas Simple insuficientes pueden producir [archivos de recuperación parcial](#incomplete-simple-archives) y el estado de salida 1.

## Lea una hoja de Simple a mano

El [Simple demo](demo/simple.pdf) codifica un [64-byte UTF-8 archivo de texto](demo/пример.txt). Cada hoja lleva instrucciones en inglés y ruso. Puede generar una copia nueva con el siguiente comando.

```sh
./target/release/paperbak encode --mode simple --module 1.0mm demo/пример.txt -o manual.pdf
```

1. Comienza en la fila 001 del bloque DATA. Cada grupo de ocho células representa un byte. De izquierda a derecha los pesos son 128, 64, 32, 16, 8, 4, 2 y 1. Añadir los pesos de las células negras.
2. En el primer grupo, las células dos y cuatro son negras. El resultado es `01010000`, o 64 + 16 = 80, hexadecimal `50`, la carta **P**. El siguiente grupo da `41`, la carta **A**.
3. Escribe cada byte como dos dígitos hex, incluyendo `00` para un grupo vacío. Lea a la izquierda a la derecha, luego arriba a abajo. El grupo más adecuado XOR comprueba la fila. XOR de todos los grupos, incluyendo que el byte de verificación debe dar cero. Deje el byte de cheque fuera del archivo.
4. La primera fila debe leer `50 41 50 45 52 42 41 4B 20 53 49 4D 50 4C 45 0A`. Cuatro filas de 16 bytes completan este ejemplo. Preserve el original UTF-8 bytes.
5. Para archivos más grandes, lea DATA hojas en orden. Pasar los Reed–Solomon bloques y PARITY hojas. Deténgase en la longitud del archivo impreso. Para convertir tus pares hex en un archivo, ejecute `xxd -r -p bytes.hex > manual-copy.txt`. Compare su BLAKE3 hash con el valor impreso.

<a id="incomplete-simple-archives"></a>

### Archivo incompleto Simple

Si ambas copias de encabezado en una hoja no son legibles, PaperBak necesita al menos un encabezado válido en otro lugar del archivo. Puede inferir una sola posición perdida. Para casos ambiguos, introduzca el número de página impreso en la aplicación o utilice `--page` con `decode`.

```sh
./target/release/paperbak decode p1.png p3.png --page 2=p2.png -o restored/set
```

Si las hojas de recuperación no pueden cubrir los datos faltantes, Simple puede guardar un archivo que termina en `.partial` y un mapa que coincida con `.partial.json` mientras se informa de un error. Los rangos perdidos contienen ceros y rangos inciertos contienen bytes no verificados. Mantenga siempre el mapa con el archivo. El mapa está escrito primero. Si sólo un mapa permanece después de una interrupción, reingrese en un nuevo directorio. El tamaño mostrado es la longitud original completa. Compact sólo devuelve un archivo completo y verificado.

## Calibrar su impresora y escáner

Los escaneos de calibración `scans/calibration-4dots.png`, `scans/calibration-5dots.png` y `scans/calibration-6dots.png` contienen patrones de prueba. Use `analyze` para estas hojas. Para la recuperación de una sola hoja, utilice `scans/julia-5dots.png`. Estos escaneos de Epson son archivos locales excluidos del repositorio.

Abra **Calibración** en la aplicación o ejecute los siguientes comandos. El segundo comando comprueba el analizador contra una imagen de referencia sin imprimir nada.

```sh
./target/release/paperbak generate -o calibration
./target/release/paperbak analyze calibration/quick.png -o report/reference
```

Abra el generado `calibration/calibration.pdf`. Página 1 compara tres tamaños de celda. Páginas 2 – 4 prueba 4, 5 y 6 puntos en toda una página. Comience con las páginas 1 y 3. Escríbase cada uno por separado y utilice un directorio de reportaje nuevo para cada ejecución. Ambos comandos de calibración se niegan a sobreescribir las salidas existentes.

```sh
./target/release/paperbak analyze scans/calibration-5dots.png -o report/scan-01
```

- `report.json` registra tasas de error, marcadores detectados y conteos de errores por 255-byte codeword. `max_errors` es el peor conteo. `margin` es 16 menos que cuenta. `over_limit` y `over_limit_high` cuentan palabras superiores a 16 y 32 errores respectivamente.
- `markers.png` muestra marcas detectadas y faltantes de sincronización. `aligned.png` muestra el escaneo de grayscale alineado. `errors.png` marcas incorrectos en negro.

Si el margen está cerca de cero, prueba células más grandes o una corrección más fuerte. Repita la prueba de página completa. En el proyecto' s Epson L3210, 5 puntos con corrección media funcionaron bien en 600 dpi. Revise su propio hardware antes de elegir un ajuste denser.

## Desarrollo y referencias

```sh
cargo test --locked --release --workspace
cargo clippy --locked --release --workspace --all-targets -- -D warnings
```

El [flujo de trabajo de seguridad](.github/workflows/security.yml) comprueba macOS y Ubuntu construye y RustSec asesorías sobre empujes, solicitudes de tiradas y un horario semanal. Correr `cargo audit --deny warnings` localmente con la auditoría de carga instalada.

El script macOS construye predeterminados a la firma ad hoc local. Para su distribución, establece `PAPERBAK_SIGN_IDENTITY` a un desarrollador ID Identidad de aplicación. El script firma el ayudante y la aplicación. La distribución fuera de Mac App Store también requiere un paso de notarización separado antes de la publicación.

Ubuntu CI construye paquetes nativos de Debian, los instala y lanza el GUI bajo Xvfb y sin cabeza Weston. Después de instalar el paquete, reproducirlo con `sudo apt install xvfb xauth xdotool weston desktop-file-utils dbus-x11 libgl1-mesa-dri` y `dbus-run-session -- ./scripts/test-ubuntu.sh`.

Las pruebas que requieren los escaneos locales de Epson se saltan por defecto. Ejecute `cargo test --locked --release --workspace -- --include-ignored` para incluirlos cuando los escaneos estén disponibles. La especificación del proyecto ([English](paperbak-spec.en.md) · [Русский](paperbak-spec.md)) enumera los archivos requeridos. La referencia en formato v1 ([English](FORMAT.en.md) · [Русский](FORMAT.md)) incluye el diseño y los vectores de prueba. Simple hojas usan [Liberation Mono](crates/core/fonts/LICENSE_LIBERATION) para texto cirílico.

### Traduciendo la interfaz

Una compilación de fuentes utiliza las preferencias del lenguaje del sistema hasta que elija un idioma manualmente. El inglés es el retroceso. La aplicación incrusta traducciones en tiempo de construcción. Cambiar el lenguaje de la interfaz deja hojas impresas y el formato v1 sin cambios.

Para añadir un idioma, copiar [en.json](locales/en.json) a `locales/<code>.json` (por ejemplo, `nl.json`). Escribe el nombre del idioma en su propia lengua en `locale.name`. Traducir los valores, mantener intactas las teclas y los marcadores de posición como `{0}` y `{0:.2}`. Puede reordenar los titulares de los puestos. Véase [ru.json](locales/ru.json) por ejemplo y ejecutar `cargo test --locked --release -p paperbak-gui`. La reconstrucción añade el idioma al selector automáticamente.

## Licencias

PaperBak es libre y de código abierto. El código fuente está disponible en el [MIT License](LICENSE).

El [especificación del formato de archivo](FORMAT.es.md), incluyendo sus vectores de prueba, está dedicado al dominio público bajo [CC0 1.0 Universal](LICENSE-CC0). Puede utilizarlo para construir y probar un decodificador independiente sin depender de la aplicación PaperBak.

Los componentes de terceros conservan sus propias licencias. La fuente enganchada Liberation Mono se distribuye bajo la [SIL Open Font License 1.1](crates/core/fonts/LICENSE_LIBERATION).

[Noto Sans SC](crates/gui/fonts/OFL.txt) · SIL Open Font License 1.1

## Apoyo

PaperBak es libre de uso. Las donaciones voluntarias son bienvenidas.

| Criptomoneda | Red | Dirección de la billetera |
|---|---|---|
| Bitcoin (BTC) | Bitcoin | `bc1qylpg50j5aqmuw3vjst499ca6lar8kpgthae0dk` |
| Ether (ETH) | Ethereum | `0xa8900c012c3CB51b71C1A135a77d5A8e15999e6C` |
| Solana (SOL) | Solana | `6RCHo3tqCpa8aacL9ZRPC6JPxfSRPB13uDCdPknox2c1` |
| Toncoin (TON) | TON | `UQA5MRLYZUrgEo8Guc9hBZdLyaAqgE5bl4rMpXsiVEIxYAhj` |
