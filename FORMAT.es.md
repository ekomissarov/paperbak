# PaperBak v1 · Modos protegido y simple

[English](FORMAT.en.md) · [Русский](FORMAT.md) · [Deutsch](FORMAT.de.md) · [Français](FORMAT.fr.md) · Español · [Português (Brasil)](FORMAT.pt-BR.md) · [Italiano](FORMAT.it.md) · [Polski](FORMAT.pl.md) · [Українська](FORMAT.uk.md) · [简体中文](FORMAT.zh-CN.md)

> Traducción automática. En caso de duda, consulta la versión en inglés. [English](FORMAT.en.md)

La especificación de formato y los vectores de prueba en este documento están dedicados al dominio público bajo [CC0 1.0 Universal](LICENSE-CC0).

Las secciones siguientes describen el perfil protegido. La sección [simple](#simple) especifica cambios en los campos de cabecera, distribución de byte y cuadrícula. Todos los enteros son insignos y grandes-endianos. Los índices y las compensaciones comienzan a cero. Los rangos excluyen el límite superior. Las cenizas se almacenan como bytes crudos y detectan la corrupción. Los archivos cifrados también requieren verificación de etiquetas de autenticación.

## Contenedor

Escriba los siguientes campos en orden. Almacene la longitud de nombre de archivo en bytes (u16), el nombre de archivo UTF-8 sin una ruta o null terminante, la longitud de archivo en bytes (u64), el BLAKE3-256 digest del archivo y exactamente el número declarado de bytes de archivos. El nombre de archivo debe ser de 1 – 255 bytes de largo. Rechaza `.`, `..` y los nombres que contengan barra, barra inversa, dos puntos o caracteres de control. Los archivos vacíos son válidos. El tamaño del contenedor es 42 + longitud de nombre de archivo + longitud de archivo en bytes.

## Carga útil

Las banderas 0 indican un contenedor legado sin transformaciones. Las banderas 1 indican un solo marco de zstd comprimido a nivel 19. Las banderas 3 indican el mismo marco seguido de encriptación. Los nuevos archivos utilizan 3 por defecto o 1 con `--no-encrypt`. Rechazar todas las otras combinaciones. Dejar L ser la longitud de la carga útil en bytes después de todas las transformaciones.

Para las banderas 3, normalizar la contraseña a Unicode NFC y codificarla como UTF-8. Argon2id versión 0x13 deriva una llave de 32 byte. Los defectos son m = 1,048,576 KiB, t = 3 y p = 4. Las máximas respectivas son 4,194,304 KiB, 10 y 16. Generar una sal aleatoria y una noción para cada archivo. Aplicar XChaCha20-Poly1305 una vez al marco completo. Forma los datos autenticados adicionales (AAD) por concatenación de los rangos de encabezado [0,7), [9,25) y [152,198) en ese orden. Apéndice la etiqueta 16-byte al criptotexto e incluyéndola en el L y el hash de la carga útil. Sin encriptación, todos los bytes en [152,198) deben ser cero.

## División de los datos en páginas

Set P a 16, 32 o 64 para corrección de error baja, media o alta, respectivamente. Para B palabras clave, la capacidad es de C = B × (255 − P) bytes. La página de datos cuenta D = ceil(L/C) debe estar en el rango 1…255. Dividir la carga útil en D bloques consecutivos de C bytes, padding el último bloque a la derecha con ceros. Utilice el mismo identificador generado aleatoriamente 16-byte para todas las páginas. Los defectos son un módulo 5-dot y corrección media de error.

| Puntos m | ID | Grid | B | Baja | Media | Alta |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

Añadir R bloques de recuperación a los bloques de datos D, con D + R ≤ 255. Por defecto, R = 1 para D ≥ 2 y 0 de lo contrario. Para cada byte offset en la fila de recuperación i = D + r, donde 0 ≤ r < R, suma `data[j] / (i XOR j)` sobre j de 0 a D−1. Aquí `data[j]` es el byte en ese offset en el bloque de datos j. Use GF(256) con polinomio 0x11D y XOR para su adición. Aplicar el mismo encoding dentro de página de forma independiente a todos los D + R bloques.

## Cabecera

| Desplazamiento | Bytes | Valor |
|---:|---:|---|
| 0 | 4 | ASCII PBAK |
| 4 | 1 | Versión 1 |
| 5 | 1 | Modo 1 |
| 6 | 1 | flags ∈ {0, 1, 3} |
| 7 | 1 | Módulo ID, valor 1 reservado |
| 8 | 1 | P |
| 9 | 16 | Identificador de archivos |
| 25 | 2 | Índice de bloque en [0,D+R) |
| 27 | 2 | D |
| 29 | 2 | Número de hojas de recuperación R |
| 31 | 8 | L |
| 39 | 32 | BLAKE3-256 de la carga útil sin relleno |
| 71 | 16 | Primeros 16 bytes del hash BLAKE3 del bloque rellenado hasta C bytes |
| 87 | 65 | Ceros, reservados para el nombre del archivo en modo simple |
| 152 | 16 | Sal de Argon2id |
| 168 | 24 | XChaCha20-Poly1305 nonce |
| 192 | 4 | Memoria m en KiB |
| 196 | 1 | Número de pasadas t |
| 197 | 1 | Paralelismo p |
| 198 | 4 | CRC-32/ISO-HDLC [0,198) · ASCII 123456789 → CBF43926 |
| 202 | 32 | Paridad Reed–Solomon de los primeros 202 bytes |

## Codificación Reed–Solomon y orden de bytes

Definir GF(256) utilizando polinomio 0x11D con α = 2. Para P bytes de paridad, el generador es el producto de (x − α^i) para i de 0 a P−1. Almacene el coeficiente de más alto grado primero. Apéndice a los datos M exactamente P bytes que representan el resto de M(x) × x^P dividido por el generador. El encabezado siempre utiliza P = 32. Prependiente 21 implícito cero bytes antes de encoder el encabezado y omitirlos en papel.

Dividir el bloque en B pedazos consecutivos de 255 − P bytes y codificar cada uno de forma independiente. Concatenar las palabras clave para el array A de longitud N = 255 × B. Elija s como el más pequeño integer coprime a N que es por lo menos floor(N × 6180339887 / 10000000000). Sin firmar 64-bit aritmética basta.

Generar flujo X utilizando BLAKE3 XOF en modo ordinario sin llave con los 18 portacabezas [9,27) como entrada. Inicia la matriz de byte físico con este flujo. Para cada i en [0,N), XOR A[i] en el byte en la posición (i × s) mod N. Para los trozos de repuesto más allá de los primeros N bytes, siga la corriente X de byte offset N. Emitir el bit más significativo de cada byte primero.

## Cuadrícula e impresión

Utilice una página A4 de 4960 × 7016 píxeles a 600 dpi. El origen está en la parte superior izquierda. X aumenta hacia la derecha e Y hacia abajo. Lógica 1 es negra. Imprima en tamaño real sin escalar. El decodificador ignora PDF capciones.

- Las cuatro plazas de esquina son de 165 píxeles de ancho y comienzan en x ∈ {236,4559}, y ∈ {236,6615}. La plaza superior izquierda es negra sólida. Los otros tres usan el patrón de marcador a continuación. Para una coordenadas local de píxel p, el índice de celda es floor(7p/165).
- Coloque dos copias del encabezado a las (1098,256) y (1098,6570). Cada copia ocupa 234 columnas y 8 filas. Cada byte ocupa una columna, la más significativa en la parte superior. En cada eje, el límite i miente floor((1500i+63)/127) píxeles del origen de la cabecera. No entrelazar o enmascarar el encabezado.
- La cuadrícula comienza en (236,472). Cada célula mide m × m píxeles. La cuadrícula es de floor(4488/m) células de ancho y floor(6070/m) células de alto.
- En cada eje de longitud n celdas, el marcador empieza a ser min(64i,n−7) para i de 0 a ceil((n−7)/64), incluyendo. Coloque un cuadrado de 7 × 7 en cada intersección. En las coordenadas de las celdas locales (x, y), una célula es blanca si y sólo si `max(|x−3|,|y−3|) = 2`.
- Para M marcadores, B = floor((width × height − 49M)/2040). Escriba el bitstream físico en las células restantes de izquierda a derecha y superior a abajo, saltando todas las células marcadoras.

## Recuperación

Aplicar la corrección Reed–Solomon a cada copia del encabezado y comprobar su CRC. Si ambas copias son válidas, deben coincidir. Validar los campos, tamaño y consistencia a través de páginas. Lea N bytes de la corriente física. Para cada i en [0,N), leer el byte en j = (i × s) mod N y XOR con X[j] para quitar la máscara. Corregir las palabras clave, la paridad de tiras y verificar el hash bloque. Para los escaneos duplicados, retenga el bloque verificado con las más pocas correcciones.

Si ninguna copia de cabecera es legible pero los parámetros son conocidos de otras hojas del mismo archivo, prueba los índices que faltan usando la máscara y Reed–Solomon cheques. Sólo el cheque de carga útil final puede confirmar tales bloques.

Cualquier D bloques utilizables distintos basta. Seleccione una fila de paridad para cada bloque de datos perdido. Subir las contribuciones de los bloques conocidos y resolver el sistema para las columnas desconocidas más de GF(256). Concatenar los bloques de datos D en orden. Verifique que todos los bytes de padding más allá de L son cero, eliminarlos y comprobar el hash de la carga útil.

Para las banderas 3, verifique la etiqueta y descifrar. Para las banderas 1 o 3, luego descomprimir exactamente un marco con una ventana de al menos 128 MiB. Rechazar los bytes de seguimiento, tamaños de datos por encima de 1 GiB y cualquier desajuste con la longitud declarada. Verifica el archivo hash. En caso de fallo, no se produce un archivo recuperado.

**Ejemplo de implementación.** El [Python decodificador](https://github.com/ekomissarov/paperbak/blob/main/recovery/paperbak_restore.py) lee ambos v1 perfiles independientemente de la aplicación. Ver el [Instrucciones de recuperación](https://github.com/ekomissarov/paperbak/blob/main/README.md#recover-with-python). Las implementaciones pueden elegir sus propios algoritmos de reconocimiento de escaneo.

## Vectores de prueba

El [valores de referencia](crates/core/vectors/protected-v1.txt) utiliza banderas 0, nombre de archivo `a`, los tres ASCII bytes `abc` como contenido de archivos, identificador 00 01 … 0f, m = 5 y P = 32. En el orden de línea, el archivo contiene todos los 234 bytes de cabecera en hex, los primeros 32 bytes de máscara en hex, la zancada en decimal y el BLAKE3 digest de los primeros N bytes físicos después de enmascarar. La prueba `archive::tests::vector` verifica estos valores.

Los vectores independientes Reed–Solomon fueron computados por división polinomio para la secuencia de byte 0…(254−P), inclusive. En la prueba `independent_rs_vectors` en [archive.rs](crates/core/src/archive.rs) se enumeran los bytes de paridad esperados.

<a id="simple"></a>

## Simple

Utilice una página vector A4 con el origen en la parte superior izquierda. Coloque los marcadores de esquina y ambas copias de cabecera como en protegido, convirtiendo píxeles a milímetros multiplicando por 25.4 / 600. Los bytes 5 y 6 son ambos 0. Byte 7 sostiene el ID del cuadro de abajo y byte 8 es 32. Byte 87 tiene la longitud de nombre de archivo en bytes, de 1 a 64. Almacene el nombre de archivo UTF-8 en [88,152), acolchado a la derecha con ceros. Todos los bytes en [152,198) son cero. Los campos restantes, la cabecera CRC y la cabecera Reed–Solomon codificación son los mismos que en protegidos.

La carga útil consiste en los bytes de archivo originales. L puede ser cero. El hash de carga útil es el BLAKE3 digesto del archivo. D = max(1, ceil(L/C)). Utilice las reglas protegidas para el relleno, las páginas de recuperación y el hash de cada bloque C-byte. Compresión de Omit, encriptación, enmascaramiento, permutación y el contenedor adicional.

| ID | m (mm) | W bytes sin XOR | H filas de datos | Filas RS | C | B |
|---:|---:|---:|---:|---:|---:|---:|
| 5 | 0.5 | 32 | 256 | 37 | 8192 | 37 |
| 6 | 0.7 | 24 | 182 | 27 | 4368 | 20 |
| 7 | 1.0 | 16 | 126 | 20 | 2016 | 10 |

C = W × H. B = ceil(C/223). Para c de 0 a B−1, formar una palabra clave acortada de bytes bloque en los índices c, c+B, c+2B y así sucesivamente hasta el final del bloque. Para Reed–Solomon codificación, los ceros implícitos prependientes para alcanzar 223 bytes de datos por palabra. Compute 32 bytes paridad utilizando los mismos parámetros de campo y generador que en protegidos. Mantenga los bytes de datos en su orden original en papel. En el bloque RS separado, paridad byte j de palabra c tiene índice jB+c. Llenar las últimas ocho posiciones sin usar con ceros cuando m = 0.7.

Divide cada bloque en filas de W bytes. Apéndice un byte sobre el derecho que contiene el XOR de los W valores. Los números de filas impresos comienzan en 1 por separado en cada bloque. Las coordenadas a continuación están en milímetros y los índices comienzan a cero. Byte c en la fila r comienza en las siguientes coordenadas.

- x = 108 − (9W+8)m/2 + 9cm, donde c = W para el XOR byte.
- y = 35 + 1.5rm para datos y 35 + 1.5(H+r)m + 4 para RS.

Cada byte consta de ocho celdas cuadradas horizontalmente dispuestas de lado m, más importante bit en la izquierda. Negro representa 1. La brecha entre los bytes es m. Las escalas verticales se sitúan 2.5 mm fuera de los bordes de la red izquierda y derecha. Centro las marcas de garrapatas en y+m/2. Las líneas de guía, los números de fila, las muestras blancas y negras y las etiquetas de texto no contienen datos.

Si las hojas de recuperación son insuficientes, mantenga los bytes disponibles en sus compensaciones originales. El mapa de recuperación parcial es un conjunto de JSON objetos con los campos `offset` (contraste de byte), `len` (conteo de bytes), `page` (número de página único) y `reason`. El valor `missing_page` indica los bytes sin relleno. El valor `uncorrectable` indica bytes inciertos en palabras clave incorregibles. Si la página ha fallado pero Reed–Solomon decodificación no identificó ninguna palabra defectuosa específica, marque toda la página como incierta.
