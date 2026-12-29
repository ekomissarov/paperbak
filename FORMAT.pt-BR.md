# PaperBak v1 · Modos protegido e simples

[English](FORMAT.en.md) · [Русский](FORMAT.md) · [Deutsch](FORMAT.de.md) · [Français](FORMAT.fr.md) · [Español](FORMAT.es.md) · Português (Brasil) · [Italiano](FORMAT.it.md) · [Polski](FORMAT.pl.md) · [Українська](FORMAT.uk.md) · [简体中文](FORMAT.zh-CN.md)

> Tradução automática. Em caso de dúvida, consulte a versão em inglês. [English](FORMAT.en.md)

As especificações de formato e os vectores de ensaio neste documento são dedicados ao domínio público sob [CC0 1.0 Universal](LICENSE-CC0).

As secções seguintes descrevem o perfil protegido. A seção [simple](#simple) especifica alterações nos campos do cabeçalho, layout de byte e grade. Todos os números inteiros são não assinados e big-endian. Índices e offsets começam em zero. Os intervalos excluem o limite superior. Os hashes são armazenados como bytes brutos e detectam corrupção. Arquivos criptografados também requerem verificação de etiquetas de autenticação.

## Contêiner

Escreva os seguintes campos em ordem. Armazene o comprimento do arquivo em bytes (u16), o nome do arquivo UTF-8 sem um caminho ou terminando nulo, o comprimento do arquivo em bytes (u64), o digest BLAKE3-256 do arquivo e exatamente o número declarado de bytes de arquivo. O nome do arquivo deve ter 1 – 255 bytes de comprimento. Rejeite `.`, `..` e nomes que contenham barra, barra invertida, dois-pontos ou caracteres de controle. Os ficheiros vazios são válidos. O tamanho do recipiente é 42 + comprimento do nome do arquivo + comprimento do arquivo em bytes.

## Carga útil

Bandeiras 0 indicam um recipiente legado sem transformações. Bandeiras 1 indicam um único quadro zstd comprimido no nível 19. Bandeiras 3 indicam o mesmo quadro seguido de criptografia. Novos arquivos usam 3 por padrão ou 1 com `--no-encrypt`. Rejeite todas as outras combinações. Que L seja o comprimento da carga útil em bytes depois de todas as transformações.

Para bandeiras 3, normalize a frase-passe para Unicode NFC e codifica-o como UTF-8. Argon2id versão 0x13 deriva uma chave 32-byte. Os padrões são m = 1,048,576 KiB, t = 3 e p = 4. Os respectivos máximos são 4,194,304 KiB, 10 e 16. Gerar um sal e um nonce aleatórios para cada arquivo. Aplicar XChaCha20-Poly1305 uma vez em toda a moldura. Forme os dados autenticados adicionais (AAD) concatenando header byte intervalos [0,7), [9,25) e [152,198) nessa ordem. Anexe a etiqueta 16-byte ao texto cifrado e inclua-a tanto no L quanto no hash de carga útil. Sem criptografia, todos os bytes em [152,198) devem ser zero.

## Divisão dos dados em páginas

Conjunto P a 16, 32 ou 64 para correção de erro baixa, média ou alta, respectivamente. Para B palavras de código, a capacidade é de C = B × (255 − P) bytes. A contagem da página de dados D = ceil(L/C) deve estar na faixa 1…255. Dividir a carga em D blocos consecutivos de C bytes, estofando o último bloco à direita com zeros. Use o mesmo identificador de 16-byte gerado aleatoriamente para todas as páginas. Os padrões são um módulo 5-dot e correção de erro médio.

| Pontos m | ID | Grade | B | Baixa | Média | Alta |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

Adicione R blocos de recuperação aos D blocos de dados, com D + R ≤ 255. Por padrão, R = 1 para D ≥ 2 e 0 de outra forma. Para cada compensação de byte na linha de recuperação i = D + r, em que 0 ≤ r < R, soma `data[j] / (i XOR j)` sobre j entre 0 e D−1. Aqui `data[j]` é o byte nesse offset no bloco de dados j. Use GF(256) com polinômio 0x11D e XOR para adição. Aplicar a mesma codificação dentro da página independentemente para todos os D + R blocos.

## Cabeçalho

| Deslocamento | Bytes | Valor |
|---:|---:|---|
| 0 | 4 | ASCII PBAK |
| 4 | 1 | Versão 1 |
| 5 | 1 | Modo 1 |
| 6 | 1 | flags ∈ {0, 1, 3} |
| 7 | 1 | Módulo ID, valor 1 reservado |
| 8 | 1 | P |
| 9 | 16 | Identificador do ficheiro |
| 25 | 2 | Índice do bloco em [0,D+R) |
| 27 | 2 | D |
| 29 | 2 | Número de folhas de recuperação R |
| 31 | 8 | L |
| 39 | 32 | BLAKE3-256 da carga útil sem preenchimento |
| 71 | 16 | Primeiros 16 bytes do hash BLAKE3 do bloco preenchido até C bytes |
| 87 | 65 | Zeros, reservados para o nome do arquivo no modo simple |
| 152 | 16 | Salt do Argon2id |
| 168 | 24 | XChaCha20-Poly1305 nonce |
| 192 | 4 | Memória m em KiB |
| 196 | 1 | Número de iterações t |
| 197 | 1 | Paralelismo p |
| 198 | 4 | CRC-32/ISO-HDLC [0,198) · ASCII 123456789 → CBF43926 |
| 202 | 32 | Paridade Reed–Solomon dos primeiros 202 bytes |

## Codificação Reed–Solomon e ordem dos bytes

Defina GF(256) usando polinômio 0x11D com α = 2. Para P bytes de paridade, o gerador é o produto de (x − α^i) para i de 0 a P−1. Armazene primeiro o coeficiente de mais alto grau. Anexar aos dados M exatamente P bytes representando o restante de M(x) × x^P dividido pelo gerador. O cabeçalho sempre usa P = 32. Prepend 21 bytes zero implícitos antes de codificar o cabeçalho e omiti-los no papel.

Dividir o bloco em B blocos consecutivos de 255 − P bytes e codificar cada um independentemente. Concatena as palavras de código em ordem em array A de comprimento N = 255 × B. Escolha s como o copime inteiro menor a N que é pelo menos floor(N × 6180339887 / 10000000000). A aritmética 64-bit não assinada é suficiente.

Gerar fluxo X usando BLAKE3 XOF no modo não-keyed comum com os bytes do cabeçalho 18 [9,27) como entrada. Inicialize o array de bytes físicos com este fluxo. Para cada i em [0,N), XOR A[i] no byte na posição (i × s) mod N. Para bits sobressalentes além dos primeiros N bytes, continue fluxo X de deslocamento de byte N. Emite primeiro o pedaço mais significativo de cada byte.

## Grade e impressão

Use uma página A4 de 4960 × 7016 pixels em 600 dpi. A origem está no topo esquerdo. X aumenta para a direita e Y para baixo. O lógico 1 é preto. Imprima em tamanho real sem escalar. O descodificador ignora PDF legendas.

- Os quatro quadrados de canto têm 165 pixels de largura e começam em x ∈ {236,4559}, y ∈ {236,6615}. O quadrado superior esquerdo é preto sólido. Os outros três usam o padrão de marcação abaixo. Para uma coordenada local de pixels p, o índice de células é floor(7p/165).
- Coloque duas cópias do cabeçalho em (1098,256) e (1098,6570). Cada cópia ocupa 234 colunas e 8 linhas. Cada byte ocupa uma coluna, o bit mais significativo no topo. Em cada eixo, o limite i encontra-se a floor((1500i+63)/127) pixels da origem do cabeçalho. Não entrelace ou mascara o cabeçalho.
- A grade começa em (236,472). Cada célula mede m × m pixels. A grade tem floor(4488/m) células de largura e floor(6070/m) células de altura.
- Em cada eixo de comprimento n células, o marcador inicia-se min(64i,n−7) para i de 0 a ceil((n−7)/64), inclusive. Coloque um 7 × 7 quadrado em cada intersecção. Nas coordenadas das células locais (x, y), uma célula é branca se e somente se `max(|x−3|,|y−3|) = 2`.
- Para M marcadores, B = floor((width × height − 49M)/2040). Escreva o bitstream físico para as células restantes da esquerda para a direita e de cima para baixo, saltando todas as células marcadores.

## Recuperação

Aplicar correção Reed–Solomon para cada cópia de cabeçalho e verificar o seu CRC. Se ambas as cópias forem válidas, elas devem corresponder. Validar os campos, tamanho e consistência entre páginas. Leia N bytes do fluxo físico. Para cada i em [0,N), leia o byte em j = (i × s) mod N e XOR com X[j] para remover a máscara. Corrija as palavras de código, tira paridade e verifique o hash do bloco. Para varreduras duplicadas, mantenha o bloco verificado com as poucas correções.

Se nenhuma cópia de cabeçalho é legível, mas parâmetros são conhecidos de outras folhas do mesmo arquivo, tente os índices ausentes usando a máscara e as verificações Reed–Solomon. Apenas a verificação final da carga útil pode confirmar tais blocos.

Qualquer D blocos utilizáveis distintos bastam. Selecione uma linha de paridade para cada bloco de dados em falta. Subtrair as contribuições dos blocos conhecidos e resolver o sistema para as colunas desconhecidas sobre GF(256). Concatenar os D blocos de dados em ordem. Verifique se todos os bytes de enchimento além de L são zero, remova-os e verifique o hash de carga útil.

Para bandeiras 3, verifique a etiqueta e descriptografar. Para bandeiras 1 ou 3, em seguida, descomprimir exatamente um quadro com uma janela de no máximo 128 MiB. Rejeitar bytes de rastreamento, tamanhos de dados acima de 1 GiB e qualquer incompatibilidade com o comprimento declarado. Verifique o hash do arquivo. Em falha, não saída de um arquivo recuperado.

**Exemplo de implementação.** O [Python descodificador](https://github.com/ekomissarov/paperbak/blob/main/recovery/paperbak_restore.py) lê ambos os v1 perfis independentemente do aplicativo. Ver o [instruções de recuperação](https://github.com/ekomissarov/paperbak/blob/main/README.md#recover-with-python). Implementos podem escolher seus próprios algoritmos de reconhecimento de varredura.

## Vetores de teste

Os [valores de referência](crates/core/vectors/protected-v1.txt) utilizam bandeiras 0, nome de arquivo `a`, os três bytes ASCII `abc` como conteúdo do arquivo, identificador 00 01 … 0f, m = 5 e P = 32. Em ordem de linha, o arquivo contém todos os 234 bytes de cabeçalho em hex, os primeiros 32 bytes de máscara em hex, a passada em decimal e o BLAKE3 digerem os primeiros N bytes físicos após mascaramento. O teste `archive::tests::vector` verifica esses valores.

Os vetores independentes Reed–Solomon foram computados por divisão polinomial para a sequência de byte 0…(254−P), inclusive. O teste `independent_rs_vectors` em [archive.rs](crates/core/src/archive.rs) lista os bytes de paridade esperados.

<a id="simple"></a>

## Simple

Use uma página do vetor A4 com a origem no canto superior esquerdo. Coloque os marcadores de canto e ambas as cópias de cabeçalho como em protegidos, convertendo pixels em milímetros, multiplicando por 25.4 / 600. Os bytes de cabeçalho 5 e 6 são ambos 0. O Byte 7 detém o ID da tabela abaixo e o byte 8 é 32. Byte 87 possui o comprimento do nome do arquivo em bytes, de 1 a 64. Armazene o nome do arquivo UTF-8 em [88,152), acolchoado à direita com zeros. Todos os bytes em [152,198) são zero. Os restantes campos, cabeçalho CRC e codificação do cabeçalho Reed–Solomon são os mesmos que em protegidos.

A carga útil consiste nos bytes de arquivo originais. L pode ser zero. O haxixe de carga útil é o digest BLAKE3 do arquivo. D = max(1, ceil(L/C)). Use as regras protegidas para estofamento, páginas de recuperação e o hash de cada bloco C-byte. Omitir compressão, criptografia, mascaramento, permutação e o recipiente adicional.

| ID | m (mm) | W bytes sem XOR | H linhas de dados | Linhas RS | C | B |
|---:|---:|---:|---:|---:|---:|---:|
| 5 | 0.5 | 32 | 256 | 37 | 8192 | 37 |
| 6 | 0.7 | 24 | 182 | 27 | 4368 | 20 |
| 7 | 1.0 | 16 | 126 | 20 | 2016 | 10 |

C = W × H. B = ceil(C/223). Para c de 0 a B−1, forme uma palavra de código encurtada dos bytes de bloco nos índices c, c+B, c+2B e assim por diante através do final do bloco. Para a codificação Reed–Solomon, prepretende zeros implícitos para atingir 223 bytes de dados por palavra. Calcular 32 bytes de paridade usando os mesmos parâmetros de campo e gerador como em protegido. Mantenha os bytes de dados em sua ordem original no papel. No bloco RS separado, o byte de paridade j da palavra c tem índice jB+c. Preencha as últimas oito posições não utilizadas com zeros quando m = 0.7.

Dividir cada bloco em linhas de W bytes. Adicionar um byte à direita contendo o XOR de todos os valores W. Os números das linhas impressas começam em 1 separadamente em cada bloco. As coordenadas abaixo estão em milímetros e os índices começam em zero. Byte c na linha r começa nas seguintes coordenadas.

- x = 108 − (9W+8)m/2 + 9cm, onde c = W para o byte XOR.
- y = 35 + 1.5rm para dados e 35 + 1.5(H+r)m + 4 para RS.

Cada byte compreende oito células quadradas dispostas horizontalmente do lado m, mais significativo bit à esquerda. Preto representa 1. A diferença entre os bytes é de m. Escalas verticais se sentam 2.5 mm fora das bordas da grade esquerda e direita. Centralize as marcas em y+m/2. Linhas de guia, números de linha, amostras a preto e branco e etiquetas de texto não carregam dados.

Se as folhas de recuperação forem insuficientes, mantenha os bytes disponíveis nos seus offsets originais. O mapa de recuperação parcial é uma matriz JSON de objetos com campos `offset` (zero-based byte offset), `len` (byte count), `page` (uma página baseada número) e `reason`. O valor `missing_page` indica bytes cheios de zero. O valor `uncorrectable` indica bytes incertos em palavras de código incorrigíveis. Se o hash da página falhar, mas Reed–Solomon decodificação não identificou nenhuma palavra defeituosa específica, marque a página inteira como incerta.
