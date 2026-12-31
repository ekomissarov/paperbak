# PaperBak — Especificación del proyecto v0.7

[English](paperbak-spec.en.md) · [Русский](paperbak-spec.md) · [Deutsch](paperbak-spec.de.md) · [Français](paperbak-spec.fr.md) · Español · [Português (Brasil)](paperbak-spec.pt-BR.md) · [Italiano](paperbak-spec.it.md) · [Polski](paperbak-spec.pl.md) · [Українська](paperbak-spec.uk.md) · [简体中文](paperbak-spec.zh-CN.md)

> Traducción automática. En caso de duda, consulta la versión en inglés. [English](paperbak-spec.en.md)

PaperBak almacena un archivo en un PDF de A4 hojas. Puede recuperar el archivo de escaneos de hojas impresas. La aplicación de escritorio para macOS y Ubuntu también acepta el original PaperBak PDF.

Este documento describe la aplicación 0.1.2 y CLI, más el decodificador independiente Python. El formato de archivo sigue siendo **v1**. Vea el [especificación del formato](FORMAT.es.md) para reglas exactas de codificación, coordenadas y vectores de prueba, y el [README](README.es.md) para construir instrucciones y ejemplos. Las secciones 13 – 14 cubren pruebas pendientes y decisiones futuras.

## 1. Objetivos y alcance

- Las interfaces de línea de comandos y gráficos comparten una biblioteca de núcleo.
- Los dos modos son `protected` (por defecto) y `simple`.
- El equipo de destino es una impresora monocroma ordinaria y un escáner de cama plana de consumo.
- La primera versión excluye códigos de color, captura de la cámara telefónica y múltiples archivos de entrada por trabajo. Enrollar archivos múltiples en un archivo de tar primero.

## 2. Modos

| | protected | simple |
|---|---|---|
| Compresión | zstd | Ninguno |
| Cifrado | Habilitado a menos que esté incapacitado con `--no-encrypt` | Ninguno |
| Tamaño del módulo | 4, 5 o 6 puntos a 600 dpi | 0.5 / 0.7 / 1.0 mm |
| Default | 5 puntos (0.21 mm) | 1.0 mm |
| Diseño Byte | Interleaved | Datos secuenciales |
| Recuperación manual | No | Sí |

## 3. Diseño de hoja común

El área imprimible es de 190 × 277 mm con 10 márgenes mm. Un módulo negro representa 1 y un módulo blanco representa 0.

```text
[■]───── header (copy 1) ─────[□]   10 mm
│                               │
│           data area           │  257 mm
│                               │
[□]───── header (copy 2) ─────[□]   10 mm
```

- **Marcadores de esquina** Medida 7 × 7 mm. La parte superior izquierda es negra sólida. Los demás siguen la regla del marcador de sincronización en la sección 15 con 1 mm células. Esto permite que el decodificador determine la orientación.
- **Cabeceras legibles a máquina** utilizar siempre 0.5 mm módulos para que el decodificador pueda leerlos antes de conocer los parámetros de la hoja. Una columna representa un byte con el bit más significativo en la parte superior. Cada una de las dos copias mide 117 × 4 mm.
  - Una copia es válida si sus CRC partidos después de Reed–Solomon (RS) corrección. Rechazar el escaneo si ambas copias son válidas pero difieren.
  - Si ninguna copia es legible, obtenga campos comunes de otras hojas en el archivo. Esto requiere un archivo de hoja múltiple. En `protected`, pruebe los valores de candidato `page_index` hasta RS éxitos, ya que la máscara depende del índice. En `simple`, no hay máscara. Infiere el número sólo cuando una hoja sin cabecera permanece y exactamente un número entre las D + R hojas falta. De lo contrario, introduzca el número impreso con `--page` o el número de hoja en el GUI. Sólo el cheque final `payload_hash` confirma tal hoja.
- **Texto debajo de cada encabezado** da el nombre del programa, versión de formato, archivo ID, número de hoja y cuenta de hoja total. Los números impresos comienzan en 1 y el campo de cabecera `page_index` comienza en 0. En `protected`, el nombre de archivo se omite de la impresión.

## 4. Cabeza de hoja de cálculo

Todos los enteros multi-byte usan orden de byte de gran fin.

| Campo | Bytes | Descripción |
|---|---|---|
| magic | 4 | `PBAK` |
| version | 1 | 1 |
| mode | 1 | 0 = simple, 1 = protected |
| flags | 1 | simple → 0 · protected → 0 (legacy), 1 (zstd), 3 (zstd + Cifrado) |
| module_id | 1 | 1 (reservado) · 2–4 → 4 / 5 / 6 puntos · 5–7 → 0.5 / 0.7 / 1.0 mm |
| ecc_parity | 1 | bytes de paridad por palabra clave |
| file_id | 16 | Identificador aleatorio |
| page_index | 2 | Índice basado en cero, con hojas de paridad después de hojas de datos |
| data_pages | 2 | D |
| parity_pages | 2 | R |
| payload_len | 8 | Longitud de carga |
| payload_hash | 32 | BLAKE3 de la carga útil, incluyendo la etiqueta para el cifertexto cifrado |
| page_hash | 16 | Primero 16 bytes del BLAKE3 digesto del bloque de la hoja (sección 5.2) |
| name_len | 1 | Sólo se utiliza en simple, cero en protegido |
| name | 64 | Cero-padded UTF-8. En simple, truncate en un límite de caracteres a la mayoría de 64 bytes. Extensiones prescindibles más cortos que 60 bytes incluyendo el punto |
| salt | 16 | Argon2id |
| nonce | 24 | XChaCha20-Poly1305 |
| argon_m_kib | 4 | Memoria |
| argon_t | 1 | Pasos |
| argon_p | 1 | Paralelismo |
| crc32 | 4 | Cubre todos los campos anteriores |

El encabezado contiene 202 bytes más 32 bytes de Reed–Solomon paridad, totalizando 234 bytes. Sin encriptación, los campos de sal, nonce y Argon2 son cero.

## 5. Corrección de errores

### 5.1. Dentro de una hoja

Reed–Solomon codificación más de GF(2^8) utiliza las palabras clave de la mayoría de los 255 bytes. La opción `--ecc` selecciona el nivel de corrección.

| Nivel | Paridad bytes | Errores de byte correctables por palabra clave |
|---|---|---|
| Baja | 16 | 8 |
| medio (por defecto) | 32 | 16 (alrededor del 6 %) |
| Alta | 64 | 32 (alrededor del 12 %) |

### 5.2. Corrección entre hojas

La codificación de borrado Reed–Solomon utiliza D hojas de datos y R hojas de paridad, con D + R ≤ 255. Se pueden perder R hojas. Set R con `--parity-pages R`. Por defecto R = 1 cuando D ≥ 2 y 0 de lo contrario. Pad la hoja de datos final con ceros. Para la capacidad de hoja `C`, `D = max(1, ceil(payload_len / C))`. Incluso un archivo vacío en `simple` tiene una hoja de datos.

Compute `page_hash` sobre el bloque `C`-byte después de la codificación de hojas cruzadas, incluyendo cero relleno en hojas de datos, antes de añadir paridad dentro de hojas, entrelazado o enmascarado. Aplicar la misma regla a las hojas de paridad. Compute `payload_hash` sin relleno.

Trate una hoja cuyo `page_hash` falla como un borrado. Use la paridad o un nuevo escaneo para recuperarla.

Un archivo consta de un grupo único. Para un R dado la carga máxima es `(255 − R) × C`. Con R = 1 y corrección media, se trata de 46.6 MB en 4 puntos, 29.8 MB en 5 puntos y 20.7 MB en 6 puntos. En simple con R = 1 los límites son 512,064 bytes a 1.0 mm y 2,080,768 bytes a 0.5 mm. La compresión en protegido puede acomodar un archivo original más grande. Las lecturas de entrada se limitan a 1 GiB en los bytes protegidos y 2,088,960 en simple. PaperBak también comprueba el límite D + R después de la lectura.

## 6. Modo protegido

### 6.1. Cobertura de tuberías

```text
[name_len u16][name][size u64][blake3 32][file bytes]
  → zstd (level 19)
  → XChaCha20-Poly1305 (if encryption is enabled)
  → split into sheets and add parity sheets
  → within-sheet RS → interleaving → masking → raster
```

### 6.2. Cifrado

- Destruir la llave con Argon2id versión 0x13 usando una sal de 16 byte. Los incumplimientos son m = 1 GiB, t = 3 y p = 4.
- XChaCha20-Poly1305 utiliza un nonce al azar 24-byte.
- AAD comprende magia, versión, modo, banderas, file_id, sal, nonce y los parámetros Argon2.
- Por defecto, generar una contraseña de 5 de la lista 7,776-palabra EFF (alrededor de 64 bits). El archivo no contiene ninguna copia de la contraseña. La salida CLI puede permanecer en el desplazamiento terminal. El usuario vuelve a entrar en la contraseña antes de la exportación PDF. Seleccione 5 a 32 palabras en el GUI o con `--words` en el CLI.
- Los usuarios pueden suministrar su propia contraseña. Normalizarlo a Unicode NFC antes de la derivación clave. Advierta sobre contraseñas débiles.
- La etiqueta de autenticación de 16-byte sigue el cifertexto y cuenta con hacia `payload_len`.
- Utilice `zeroize` para despejar la contraseña, clave derivada y los principales búferes de datos cuando se publique. No se puede garantizar la eliminación completa de las copias de las bibliotecas, el OS y el terminal. Campos de contraseña descartan el deshacer y rehacer la historia.
- **No se puede recuperar una contraseña olvidada.**

Mantenga la contraseña separada de la PDF y las hojas impresas. Cualquier persona con una copia de un archivo no cifrado puede leer su contenido.

### 6.3. Grid

- Use un raster de 1-bit exactamente 600 dpi.
- Los marcadores de sincronización son cuadrados concéntricos que miden 7 × 7 módulos a intervalos de 64 módulos. Alinear los marcadores más externos con los bordes de la zona.
- Llenar módulos libres fila por fila, la parte más significativa primero.
- **Interleaving** plazas byte `i` de `N = 255 × B` a `(i × s) mod N`. Elija `s` como el primer coprime entero a N a partir de `floor(N × 6180339887 / 10^10)`. Aquí `i = c × 255 + j` para la palabra clave `c` y byte `j`.
- **Masking** aplica XOR con la corriente BLAKE3 XOF generada a partir de `file_id || page_index` para evitar grandes áreas uniformes.
- Llena el área restante después de `N` bytes con la misma corriente.

### 6.4. Capacidad por hoja de datos

| Módulo | baja, KB | médium, KB | alta, KB |
|---|---:|---:|---:|
| 4 puntos | 196.458 | 183.306 | 157.002 |
| 5 puntos | 125.714 | 117.298 | 100.466 |
| 6 puntos | 87.235 | 81.395 | 69.715 |

1 KB = 1000 bytes. Medidas de capacidad de carga útil. En protegido, calcula D utilizando la longitud de contenedor comprimido real más 16 bytes cuando se encriptan. En simple, utilice la longitud del archivo original. Las hojas de recuperación aumentan el recuento de las hojas sin cambiar la capacidad de cada hoja de datos.

## 7. Modo Simple

### 7.1. Principios

- La carga útil es el archivo original bytes sin un contenedor o máscara.
- Cada hoja muestra el nombre de archivo, longitud y BLAKE3 digestión en texto utilizando una fuente incrustada con soporte cirílico.
- Todos los elementos utilizan gráficos vectoriales.
- Sin máscara, las marcas de referencia deben ser independientes de los datos. Las escalas negras sólidas en ambos lados tienen una garrapata en cada fila. Las escalas de columna marcan límites de byte en la parte superior, inferior y cada 32 filas. Los cuadrados de referencia blanco y negro proporcionan muestras de contraste. Las hojas siguen siendo legibles incluso si cada byte es `0x00` o `0xFF`.

### 7.2. Grid

- Un byte ocupa 8 módulos horizontales con el bit más significativo de la izquierda. Una línea guía delgada se extiende por el centro de la brecha de 1-módulo entre bytes.
- El campo de fila es de 1.5 módulos, con un separador más grueso cada 8 filas.
- Los números de fila decimales aparecen a la izquierda.
- La columna final contiene el XOR de todos los bytes de datos en la fila. Es adicional a los recuentos de byte en la mesa.
- Las filas de datos vienen primero, seguido de un bloque Reed–Solomon separado.

RS codewords son grupos lógicos. Data byte `i` pertenece a la palabra `i mod B` y permanece en su lugar en papel. Parity byte `j` de palabra `c` ocupa posición `j × B + c` en el bloque de paridad. Use `B = ceil(C / 223)`. Llenar posiciones no utilizadas (8 bytes a 0.7 mm) con ceros e incluirlos en la fila XOR.

| Módulo | Bytes per row | Renglones de datos | Renglones de paridad | Datos por hoja |
|---|---|---|---|---|
| 1.0 mm | 16 | 126 | 20 | 2016 bytes |
| 0.7 mm | 24 | 182 | 27 | 4368 bytes |
| 0.5 mm | 32 | 256 | 37 | 8192 bytes |

Simple siempre usa corrección media de error.

### 7.3. Lección manual

Cada hoja incluye instrucciones breves en ruso e inglés.

> Cada fila contiene bytes. Cada grupo de 8 células representa un byte. Negro significa 1 y blanco significa 0. De izquierda a derecha los pesos celulares son 128, 64, 32, 16, 8, 4, 2 y 1. Leer filas de arriba a abajo, bytes de izquierda a derecha y sábanas en orden numérico. Omitir el último grupo en cada fila, que comprueba los otros grupos utilizando XOR. Saltar el bloque Reed–Solomon y las hojas de paridad. Pare después del número de bytes mostrado en el campo de longitud de archivo.

## 8. Rust decodificador

1. Convertir la fuente en grayscale. Para PDFs el GUI utiliza CoreGraphics en macOS y Poppler /Cairo en Ubuntu para procesar cada página por separado en memoria a 4960 × 7016 píxeles. No escribe PNGs intermedios al disco.
2. Normalizar el contraste, determinar la orientación de los marcadores de esquina y alinear la hoja. Lea ambas copias de encabezado como se describe en la sección 3.
3. En las ubicaciones de marcadores de sincronización protegidas, interpolar los offsets y determinar un umbral de la distribución del brillo de la muestra. Quitar la máscara, revertir la permutación y corregir errores RS. En simple, las garrapatas de pista en ambos lados, leer bytes por fila, comprobar el XOR y correcto lógica RS codewords.
4. Verifica los hashes de la hoja. Aceptar hojas de un solo archivo en cualquier orden y contar duplica una vez. Abortar la asamblea si los parámetros de archivo son conflictivos. Cuando sea posible, incluya hojas sin cabeza antes de recuperar bloques perdidos de la paridad.
5. Verificar cero relleno y `payload_hash`. En protegido, descifrar y descomprimir el contenedor según sea necesario y verificar el nombre de archivo, longitud y BLAKE3 digestión del archivo. En simple, el hash de la carga de pago ya es el hash del archivo.

Protegido soporta sólo la recuperación completa. En simple, si un encabezado es conocido pero son muy pocas hojas legibles, guardando intentos de escribir dos archivos e informes de recuperación incompleta. Vista previa y comparación con el original no crear estos archivos.

- `<name>.partial` conserva la longitud original y los offsets, reemplazando los bytes perdidos con ceros.
- `<name>.partial.json` registros rangos como `{offset, len, page, reason}`. La razón `missing_page` indica cero llenado. La razón `uncorrectable` indica un valor registrado pero incierto.

### 8.1. Límites de entrada y salvaguardias

- Argon2id parámetros deben satisfacer m ≤ 4 GiB, t ≤ 10 y p ≤ 16.
- La dimensión de escaneo más corta debe ser por lo menos 2400 píxeles. La superficie máxima es de 200 megapíxeles. Un conjunto puede contener hasta 1000 fuentes, contando cada página PDF por separado.
- El GUI acepta PaperBak PDFs hasta 128 MiB cada uno con 1 a 255 páginas. Soporta PaperBak encriptación de carga de pago pero no puede abrir contraseña PDF documentos.
- Entre los duplicados con un `page_hash` válido, seleccione la copia con los bytes más breves corregidos.
- El decodificador zstd lee un marco con una ventana de al menos 128 MiB, verifica el tamaño declarado y rechaza archivos mayores de 1 GiB.
- Los nombres de archivo de salida deben ser sin trayectoria UTF-8 cadenas de 1 a 255 bytes. Rechazar `.`, `..`, separadores de caminos, colones y caracteres de control. Simple aplica la norma de truncación adicional en la sección 4.
- PDF exportación, recuperación y calibración escriben y sincronizan un archivo temporal antes de publicarlo sin reemplazar una ruta existente. En macOS y Ubuntu, los permisos se limitan a 0600 para nuevos archivos y 0700 para nuevos directorios. Escribe el mapa primero para resultados parciales. Si se interrumpe con sólo el mapa presente, reingrese en un nuevo directorio.
- Los nombres ocultos, los controles de texto bidireccional invisibles y los finales ambiguos de nombre de archivo requieren un nombre de reemplazo seguro antes de guardar. Use `decode --name FILE_NAME` en el CLI o el diálogo de renombre en el GUI. Los encabezados de Legacy siguen siendo legibles bajo las reglas originales.
- Un proceso separado `paperbak-render` maneja PDFs de entrada. Cada documento tiene un presupuesto 120-segundo CPU. I / O veces fuera después de 20 segundos sin progreso. En macOS el ayudante revisa periódicamente la memoria residente y sale por encima de 1 GiB. En Linux el ayudante limita su espacio de dirección a 1 GiB, deshabilita los vertederos centrales y establece no_new_privs. Linux Las previsualizaciones de los PDF generados utilizan el mismo ayudante. Un proceso separado no proporciona el aislamiento total OS.
- La descompresión automática se detiene en 128 MiB. La elección explícita **Desbloquear / Abrir** permite la descompresión hasta 1 GiB. Para archivos cifrados, el GUI muestra Argon2id requisitos de memoria antes de la entrada de contraseña.

### 8.2. Decodificador independiente Python

[paperbak_restore.py](recovery/paperbak_restore.py) recupera ambos v1 perfiles sin Rust, Cargo o una copia instalada de PaperBak. Ver el [configuración y ejemplos](README.es.md#recover-with-python) en el README. Los límites de la sección 8.1 se aplican a la aplicación Rust.

- El script acepta PNG, TIFF, PDF y entradas del directorio. Se agrupan hojas por campos de cabecera compartidos y mantiene el duplicado verificado con las más pocas correcciones.
- Para hojas protegidas, rastrea los desplazamientos de los límites de las celdas a lo largo de filas y columnas usando marcas de sincronización como anclas. Para Simple, marca bytes pertenecientes a codewords incorregibles.
- Cada archivo requiere al menos un encabezado legible. Para hojas protegidas con cabeceras desaparecidas, el decodificador intenta índices usando la máscara y corrección de errores. Para Simple, se infiere el número cuando una hoja desconocida y una posición abierta permanecen. De lo contrario, el suministro `--page N=SCAN` para cada una de esas hojas de un solo archivo. Los números comienzan en 1. El hash de carga completa confirma las asignaciones provisionales.
- Los escaneos pueden contener hasta 200 megapíxeles con un lado más corto de al menos 1,000 píxeles. Los PDF pueden contener hasta 255 páginas. Un proceso de PDFio separado hace páginas en escala gris a 600 dpi hasta 40 megapíxeles. Cada invocación tiene un tiempo de 35-segundo. Este proceso no tiene una caja de arena completa OS.
- Utilice un directorio de salida separado en un sistema de archivos que soporta enlaces duros. El script escribe y sincroniza un archivo temporal antes de publicarlo sin reemplazar una ruta existente. Los nuevos archivos tienen el modo `0600` en macOS y Linux. Para la salida completa, se salta los archivos idénticos y añade un sufijo numérico cuando el contenido difiere.
- El estado de salida 0 significa que todos los archivos reconocidos fueron recuperados. Las entradas no legibles pueden ser saltadas. Cuando Simple hojas son insuficientes, el script escribe el mapa y los datos descritos en la sección 8 y devuelve 1. Los archivos protegidos no producen salida parcial.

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

- `encode` acepta los tamaños de las celdas `4`, `5` o `6` en protegidos y `0.5mm`, `0.7mm` o `1.0mm` en simple. Elija 0 a 254 hojas de recuperación sujetas a D + R ≤ 255. Simple solo admite corrección media y salida no cifrada.
- `decode`, `info` y `verify` aceptar PNG y TIFF escaneados. El GUI es compatible con PDF importaciones. La entrada de contraseña es interactiva. La indicación `--page` en `decode` utiliza numeración de una sola base.
- `info` lee un solo encabezado de hoja. Informa la longitud de la carga útil en protegido y también el nombre de archivo y el tamaño original en simple. `verify` compara los bytes recuperados con el original sin guardar un archivo.
- `generate` crea una calibración establecida en `calibration` por defecto. `analyze` procesa un solo escaneo de calibración y ahorra resultados en `report` por defecto. La larga forma de `-o` es `--output`.

## 10. Aplicación de escritorio para macOS y Ubuntu

Las construcciones de fuentes ofrecen diez idiomas en un desplegable. El selector de idiomas aparece a continuación **Ayuda**. La aplicación almacena la opción en `~/Library/Application Support/PaperBak/language` el macOS. En Linux utiliza `$XDG_CONFIG_HOME/paperbak/language` o `~/.config/paperbak/language` por defecto. Todo el procesamiento es local. Lectura, compresión, creación PDF, procesamiento de páginas, recuperación y Argon2id se ejecutan en tareas de fondo.

En la fuente actual construye el GUI usos [JSON catálogos](locales/). Un código de lenguaje guardado tiene prioridad. En el primer lanzamiento la aplicación comprueba macOS preferencias de idiomas o Linux variables locale, probando la etiqueta exacta primero y luego una etiqueta menos específica (por ejemplo, `ru-RU` → `ru`). El inglés es el retroceso.

La construcción incorpora los catálogos y rechaza llaves duplicadas o desconocidas, valores en blanco y parámetros de formato incompatibles. Las cuerdas perdidas se remontan al inglés y fallan en la prueba de integridad de la traducción en CI. El lenguaje de interfaz no afecta las instrucciones impresas.

### 10.1. Guardar

Seleccione un archivo en el cuadro de diálogo, arrastrelo en la ventana en macOS o X11, o lanzar la aplicación con `--input <FILE>`. **Compact** corresponde a protegido y **Simple** a simple. Antes de la selección de archivos, la aplicación muestra la capacidad de la hoja en KB encima de la vista previa. Después de la carga, muestra el tamaño original, tamaño archivado, cuenta de la hoja total y desglose en los datos y hojas de recuperación. Si simple abre el nombre, la aplicación muestra el nombre impreso.

Cambio de tamaño celular, nivel de corrección, recuento de hojas de recuperación o encriptación actualiza la estimación. Seleccione las hojas de recuperación de forma automática o manual. La preparación de PDF es deshabilitada por encima de 255 hojas. Por ejemplo, con corrección media, cifrado y recuperación automática, `demo/julia.png` toma una hoja en 5 puntos y dos hojas de datos más una hoja de recuperación en 6 puntos.

La vista previa muestra un diseño de muestra antes de la preparación PDF. Con el cifrado habilitado, **Preparar PDF** solicitudes de confirmación de la contraseña. Una vez preparado, el PDF se puede prever, ampliar y guardar. Cambiar la configuración descarta el preparado PDF.

### 10.2. Restaurar

1. Agregue uno o más archivos usando el PDF y escaneado o arrastrar y soltar en macOS o X11. Combine PDF, PNG y TIFF fuentes del mismo archivo. Cada página PDF obtiene su propia fila mostrando su posición en el documento.
2. La lista muestra cada número de archivo de la hoja s, papel y corregido byte count o error. El resumen muestra el modo, el recuento de hojas utilizables, el recuento requerido y el subsidio de recuperación. Quitar filas individuales o borrar la lista. En simple, un campo número de hoja está disponible para escaneos con cabeceras desaparecidas.
3. El nombre de archivo y el tamaño original aparecen debajo de la lista **antes de la selección de carpetas**. Hover para ver un nombre largo en su totalidad. Para los archivos de al menos 1000 bytes, el recuento de byte exacto aparece junto con KB o MB.
4. **Comparar con el original…** comprueba la igualdad byte por byte. **Restaurar en carpeta…** solicita una carpeta de destino. El archivo recuperado se mantiene fuera del disco hasta esta acción.

| Modo | Cuando el nombre de archivo y el tamaño estén disponibles |
|---|---|
| Simple | Tan pronto como se lee el encabezado. Con hojas desaparecidas, el tamaño mostrado es la longitud total del archivo. Ahorrar puede producir un resultado parcial como se describe en la sección 8. |
| Compact sin contraseña | Después del montaje y verificación automáticos en memoria cuando hay suficientes hojas utilizables. Si un encabezado es legible pero son pocas las hojas utilizables, **Desbloquear / Abrir** inicia un intento de montaje manual. |
| Compact con contraseña | Después de entrar en la contraseña, eligiendo **Desbloquear / Abrir** y completando la verificación. Una contraseña incorrecta no revela ningún campo. |

En ambos modos, la aplicación guarda y compara el archivo verificado que se mantiene en memoria. Importar caches bloques decodificados. Para hojas sin cabeza, la aplicación comprueba lecturas posteriores contra el hash de la imagen alineada. Agregar el mismo camino reemplaza de nuevo sus páginas anteriores. La cancelación detiene la cola después de la tarea actual. Cinco minutos de inactividad cierra los diálogos de contraseña y despeja el resultado descifrado. Cambiar el conjunto de la página, borrar la lista o cambiar secciones despeja tanto el resultado como la contraseña introducida.

### 10.3. Calibración y ayuda

**Calibración** crea un conjunto de cuatro hojas y analiza un solo PNG o TIFF escaneado. La sección 13.1 describe el conjunto e informe. **Ayuda** cubre la creación de archivos, la impresión, el escaneo y la lectura manual.

## 11. Impresión y escaneo

- Imprima exactamente 100 % escala.
- Desactivar el ahorro de toner y el realce de imagen.
- Escáner en grayscale a 600 dpi o superior sin correcciones automáticas. Guardar archivos PNG o TIFF.

## 12. Estructura del proyecto

```text
paperbak/
  crates/core/  # format, ECC, cryptography, rendering, recognition
  crates/cli/   # clap, rpassword
  crates/gui/   # eframe/egui
  recovery/paperbak_restore.py
```

El script [build-macos.sh](scripts/build-macos.sh) construye un `dist/PaperBak.app` firmado localmente para macOS 13 o posterior. Opcionalmente establece `PAPERBAK_SIGN_IDENTITY` a un desarrollador ID identidad. La notarización para la distribución es un paso separado. Construir el CLI por separado con `cargo build --release -p paperbak`.

En Ubuntu, [build-ubuntu.sh](scripts/build-ubuntu.sh) construye un paquete Debian nativo AMD64 o ARM64. Instala el CLI como `paperbak`, el GUI como `paperbak-gui`, un lanzador de escritorio y el PDF trabajador bajo `/usr/lib/paperbak/`. La referencia en formato offline es en `/usr/share/doc/paperbak/`. El GUI admite X11 y Wayland, XDG diálogos de archivos portales y el portapapeles del sistema. La arrastre y la caída están disponibles en X11 y macOS. Utilice el buscador de archivos en nativo Wayland. Véase [Instalación Ubuntu](README.es.md#install-on-ubuntu).

El núcleo genera PDFs y utiliza `image` para escaneos y `reed-solomon` para la corrección dentro de la hoja. [parity.rs](crates/core/src/parity.rs) implementa la recuperación de la hoja cruzada. El GUI usos `rfd` para diálogos de archivos y plataformas específicas PDF renderizado. [Cargo.lock](Cargo.lock) versiones de dependencia de pins.

## 13. Etapas de desarrollo

| Etapa | Entrega |
|---|---|
| 1 | Generador de hojas de prueba y analizador de escaneo sin GUI, cifrado o contenedor |
| 2 | Impresión, escaneo y mediciones de errores |
| 3 | Selección de geometría, marcadores y densidad |
| 4 | Definición de formato, RS, `FORMAT.md` y vectores de prueba |
| 5 | Ciclo completo de codificación y recuperación |
| 6 | Hojas de encriptación y paridad |
| 7 | Simple modo y recuperación manual |
| 8 | CLI, calibración y GUI |
| 9 | Escribidos seguros, protección de contraseñas, proceso de importación independiente PDF, pruebas de compatibilidad y CI |
| 10 | Ubuntu escritorio y CLI, PDF trabajadores, paquetes Debian y pruebas multiplataforma v1 |
| 11 | Formato v1 y guía de recuperación sin conexión · [PDF/A-2b](docs/recovery/PaperBak-v1.es.pdf) · [Markdown](FORMAT.es.md) |

**Prueba de aceptación en papel.** Imprimir, escanear y recuperar un 500 KB byte de archivo para byte. Esta carrera no está confirmada. El plan de prueba también incluye datos incompresibles al azar, un archivo vacío, todos- `0x00` y todos- `0xFF` entradas, daño en papel, escaneos duplicados, una contraseña incorrecta y la pérdida de cualquier hoja cuando `R ≥ 1`.

### 13.1. Conjunto de calibración

- Utilice la geometría en la sección 15 y datos aleatorios reproducibles.
- La hoja rápida repite muestras de los tres tamaños tres veces en diferentes lugares. Tres hojas completas cada prueba de tamaño de un módulo.
- El informe abarca los marcadores detectados, las tasas de error de bits y bytes, los errores medios y máximos por palabra clave, los recuentos de palabras superiores a los umbrales medios (16) y altos (32) y el margen de corrección medio restante relativo al máximo.
- Las imágenes diagnósticas muestran marcadores detectados, el escaneo alineado y un mapa de error bit.

El conjunto contiene `calibration.pdf` y cuatro PNG de referencia. El análisis produce `report.json`, `markers.png`, `aligned.png` y `errors.png`.

### 13.2. Resultados verificados

- [Pruebas de recuperación · EN](RECOVERY-EXPERIMENTS.md) · Las cuatro pruebas reprodujeron los archivos originales byte por byte. Tres usaron escaneos de Epson y una, la imagen digital de un archivo cifrado.
- Pruebas Epson L3210 utilizaron PNGs a escala gris en 600 dpi. En las hojas de calibración completas, la peor palabra clave tenía 26 bytes incorrectos en 4 puntos, 7 en 5 puntos y 2 en 6 puntos. Esta serie llevó a la elección de 5 puntos y corrección media. La primera serie de calibración tuvo una escala efectiva de alrededor del 92 %. Utilice el 100 % para nuevas impresiones. Los archivos ya no utilizan el perfil 3-dot. El analizador sigue soportando hojas de calibración antiguas.
- Los escaneos rindieron `julia.png` (111,175 bytes), incluyendo la recuperación de las hojas 1 y 3 con la hoja 2 desaparecidos, y `пример.txt` (64 bytes) en simple. Véase [demo](demo/) para originales y PDFs.
- Las pruebas automatizadas cubren el formato, la recuperación de PDFs y las entradas mixtas PDF y las imágenes de escaneado, las estimaciones de hojas, el nombre de archivo y la pantalla de tamaño, y contraseñas correctas e incorrectas. Corre `cargo test --release --workspace` para la suite regular. Ejecutar `cargo test --release --workspace -- --include-ignored` para incluir pruebas de Epson cuando `calibration-4dots.png`, `calibration-5dots.png`, `calibration-6dots.png`, `julia-5dots.png`, `p1.png`, `p3.png` y `simple.png` están disponibles localmente en `scans/`.
- Ubuntu Se instalaron 24.04 paquetes y se lanzaron con X11 y Wayland en ARM64 y se emularon AMD64 contenedores. Ambos leen las tres páginas de la demo macOS PDF y recuperan los archivos originales de los escaneos Epson. macOS recupera `julia.png` de las páginas 1 y 3 de los archivos creados por ambas obras Linux. La prueba de vista previa encriptada completa con una asignación 1 GiB Argon2id sólo funcionó en macOS debido a la memoria limitada de Docker.
- El decodificador Python se recuperó `julia.png` (111,175 bytes) del escaneo Epson L3210 `julia-5dots.png` y separado de `p1.png` y `p3.png` sin hoja 2. Recuperó `пример.txt` (64 bytes) de `simple.png`. Todos los resultados coinciden con el byte original para byte.

## 14. Decisiones abiertas

- Dividir grandes archivos en grupos independientes de hojas.
- Prueba de impresión dúplex para mostrar-a través. Actualmente se recomienda la impresión unilateral.
- Una tarjeta de transfrase imprimible independiente sigue siendo una propuesta.

## 15. Resumen de las definiciones de formato v1

Vea el [especificación completa](FORMAT.es.md) para los vectores de prueba. Las siguientes fórmulas cubren el modo protegido y los códigos de corrección de errores compartidos.

**GF(2^8)** utiliza polinomio `0x11D` y elemento primitivo `α = 2`.

**Hoja interior y cabecera RS** utiliza codificación sistemática con generador `∏(x − α^i)` para `i = 0..P−1`. Los datos preceden a la paridad, el coeficiente de mayor grado primero. Acortar los omits que llevan ceros.

**Hoja cruzada RS** utiliza una matriz Cauchy. Compute `parity[r] = Σ data[d] / ((D + r) ⊕ d)` byte by by byte in GF(2^8).

**CRC32** usos CRC-32/ISO-HDLC.

**Raster protegido** dimensiones son 4960 × 7016 píxeles. El área de datos comienza en (236, 472) con `W = 4488` y `H = 6070`. Para un módulo de `m` píxeles, `gw = floor(W/m)` y `gh = floor(H/m)`.

**Marcadores de sincronización** uso `K = ceil((gw−7)/64)` y `L = ceil((gh−7)/64)`. Cada marcador comienza en `x = min(64k, gw−7)`, `y = min(64l, gh−7)` para `k = 0..K` y `l = 0..L`. La célula de marcado (dx, dy) es negra cuando `max(|dx−3|, |dy−3|) ≠ 2`.

**Palabras clave protegidas** uso `M = (K+1)(L+1)`, `B = floor(floor((gw·gh − 49M)/8) / 255)`, `N = 255B` y `k = 255 − P`. La palabra `c` contiene bytes de hoja `[c·k, (c+1)·k)`.

**Masking** utiliza la corriente BLAKE3 XOF generada a partir de `file_id (16 bytes) || page_index (u16 BE)`. Aplíquelo en orden de posición física después de entrelazar. Rellene las piezas de repuesto después de `N` bytes directamente desde la misma corriente.
