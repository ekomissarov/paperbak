# PaperBak v1 · Formato e recuperação

<!-- navigation -->

[English](FORMAT.en.md) · [Русский](FORMAT.md) · [Deutsch](FORMAT.de.md) · [Français](FORMAT.fr.md) · [Español](FORMAT.es.md) · Português (Brasil) · [Italiano](FORMAT.it.md) · [Polski](FORMAT.pl.md) · [Українська](FORMAT.uk.md) · [简体中文](FORMAT.zh-CN.md)

[PDF/A-2b](docs/recovery/PaperBak-v1.pt-BR.pdf) · [CC0 1.0](LICENSE-CC0)

> Tradução automática. Em caso de dúvida, consulte a versão em inglês. [English](FORMAT.en.md)

<!-- /navigation -->

Você encontrou um arquivo em papel. Guarde todas as folhas, inclusive cópias e páginas PARITY ou SKIP. Não escreva na grade.

1. Digitalize a folha inteira com os quatro cantos em tons de cinza a 600 dpi ou mais. Desative corte, escala, nitidez e contraste automáticos. Guarde os originais em PNG ou TIFF sem perdas e trabalhe com cópias.

2. Agrupe as folhas pelo identificador e pelo número impresso. Guarde a senha separadamente.

3. Para linhas numeradas SIMPLE consulte §7. Uma grade densa requer computador e os algoritmos de §14.

| §§ | PaperBak v1 |
|---|---|
| 02 | Geometria da folha |
| 03 | Cabeçalho binário |
| 04 | Modo Compacto |
| 05 | Contêiner e criptografia |
| 06 | Modo Simples |
| 07 | Leitura manual |
| 08 | Alinhamento da digitalização |
| 09 | Correção de distorções |
| 10 | Correção Reed–Solomon |
| 11 | Reconstrução do arquivo |
| 12 | Vetores de teste |
| 13 | Exemplos de carga útil |
| 14 | Preservação |

> Teste a recuperação do papel e compare cada byte. Guarde outra cópia digital. A vida útil do papel não é garantida.

---

## 02 / Geometria da folha

Inteiros sem sinal em ordem big-endian, índices a partir de zero, limite superior excluído. Hashes binários. Origem no canto superior esquerdo, x à direita e y para baixo. Preto (#) = 1. Imprima em tamanho real.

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

Canto superior esquerdo preenchido, demais com o padrão indicado. Um byte por coluna nas duas faixas de cabeçalho, bit mais significativo no topo. Bordas arredondadas em relação à origem da faixa nos dois eixos. Sem máscara ou permutação.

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

Só no modo Compacto, em cada cruzamento dos inícios coloque uma marca 7×7. São brancas apenas as células com max(|x−3|,|y−3|)=2. Pule todas as marcas e percorra as linhas da esquerda para a direita e de cima para baixo, bit mais significativo primeiro. Ignore legendas.

---

## 03 / Cabeçalho binário

| Deslocamento | Bytes | Valor |
|---:|---:|---|
| 0 | 4 | ASCII PBAK |
| 4 | 1 | Versão 1 |
| 5 | 1 | Modo 1 |
| 6 | 1 | flags ∈ {0, 1, 3} |
| 7 | 1 | Módulo ID, valor 1 reservado |
| 8 | 1 | P |
| 9 | 16 | Identificador do arquivo |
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

Acrescente 21 zeros à esquerda de cada faixa de 234 bytes. Corrija RS(255,223) conforme §10. Confira os zeros e remova prefixo e paridade. Confira o CRC refletido dos primeiros 198 bytes. Uma cópia válida basta, duas válidas devem coincidir.

Os campos comuns abaixo devem coincidir. Índices menores que D indicam dados, os demais indicam recuperação. Número impresso = índice + 1. Aceite apenas os modos 1 e 0 (§6) e os IDs indicados. Confira tamanhos antes de alocar memória.

```text
CRC-32/ISO-HDLC   init=xorout=FFFFFFFF   reflected=EDB88320
mode 1: L >= {0:43, 1:1, 3:17}[flags]
common = H[0:25] || H[27:71] || H[87:198]
```

---

## 04 / Modo Compacto

P=16/32/64 para correção baixa/média/alta. C=B×(255−P) bytes. D=ceil(L/C), 1≤D≤D+R≤255. Complete o último bloco com zeros à direita. Identificador aleatório de 16 bytes por arquivo. Padrão de 5 pontos, P=32 e R=1 para D≥2, caso contrário 0.

| Pontos m | ID | Grade | B | Baixa | Média | Alta |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

Em cada posição do bloco de recuperação i=D…D+R−1 some data[j]/(i XOR j) para j=0…D−1 no corpo de §10. Divida cada bloco em B partes de 255−P bytes. Coeficiente de maior grau primeiro. Acrescente P bytes do resto a cada parte e concatene as palavras em A.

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

Use 64 bits e BLAKE3 sem chave. Os bits restantes mantêm a máscara, que não fornece sigilo. Leia a partir de (7,0). Em caso de falha digitalize novamente ou substitua o bloco.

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

## 05 / Contêiner e criptografia

Nome UTF-8 de 1–255 bytes sem caminho ou zero final. Rejeite os nomes . e .., barras normais ou invertidas, dois-pontos e caracteres de controle. Arquivo vazio permitido. Apenas os indicadores abaixo são válidos, 3 por padrão e 1 sem criptografia.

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

Para 3 gere salt e nonce aleatórios por arquivo. Caso contrário zere [152,198). Senha não vazia, preserve espaços e não acrescente quebra de linha. Use os parâmetros gravados sem segredo extra ou dados associados no Argon2. H é o cabeçalho corrigido.

```text
K = Argon2id(UTF8(NFC(password)), H[152:168], m,t,p, v=19, out=32)
V = H[168:192]
AAD = H[0:7] || H[9:25] || H[152:198]
K2 = HChaCha20(K, V[0:16])
V2 = 00 00 00 00 || V[16:24]
frame = IETF_ChaCha20_Poly1305_open(K2, V2, payload, AAD)
```

Use XChaCha diretamente ou a construção acima. HChaCha20 lê constantes, chave e nonce em 16 palavras little-endian. Após 20 rodadas sem somar o estado inicial, grave as palavras 0–3 e 12–15 em little-endian. Se a autenticação falhar, pare antes de descompactar.

---

## 06 / Modo Simples

Cantos e cabeçalho conforme §2, pixels × 25.4/600 em mm. [5:7] zero, [7] ID, [8] 32, [87] tamanho do nome 1–64, [88:152] nome UTF-8 com zeros à direita, [152:198] zero. A carga é o arquivo original, mesmo vazio. Preenchimento, reserva e hashes conforme §4.

| ID | m (mm) | W bytes sem XOR | H linhas de dados | Linhas RS | C | B |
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

Dados e RS em linhas separadas de W bytes mais seu XOR à direita. Para 0.7 mm complete as oito últimas posições RS com zeros. Dados na ordem original. Oito células por byte, bit alto à esquerda, intervalo m. Escalas 2.5 mm para fora, marcas em y+m/2.

Remova a coluna XOR de diagnóstico. Distribua os primeiros 32B bytes de paridade conforme a fórmula. Corrija as palavras encurtadas, confira zeros implícitos, recoloque os bytes em suas posições e confira o hash do bloco.

Na recuperação parcial mantenha posições. Lista JSON com offset a partir de 0, len em bytes, page a partir de 1 e reason missing_page para zeros substitutos ou uncorrectable para bytes duvidosos. Se apenas o hash falhar, marque todo o bloco.

---

## 07 / Leitura manual

Leia DATA em ordem. Pule PARITY e a área RS inferior. Conte oito células, inclusive brancas. Pule o intervalo e some os pesos das pretas.

```text
      128   64   32   16    8    4    2    1
       .    #    #    .    .    .    .    #    = 97 = 61 hex

     01       02       03       04 ... 16      XOR
 .##....# .##...#. .##...##   00 ... 00     .##.....
 01100001 01100010 01100011                  01100000
    61       62       63                     60  (hex)
     a        b        c
```

W=16 deixa 13 zeros após os três bytes. Em hexadecimal 61 XOR 62 XOR 63 = 60. Se apenas uma posição conhecida estiver ilegível, aplique XOR às demais incluindo a verificação. Vários erros podem se anular.

Retenha L bytes sem a coluna XOR e preserve zeros finais reais. L=3 dá abc sem quebra de linha, L=0 dá arquivo vazio. Sem cabeçalho use tamanho e BLAKE3 impressos.

---

## 08 / Alinhamento da digitalização

Em cinza 0–255 escolha T que maximize w0 w1 (u0−u1)² para proporções w e médias u das classes. Busque componentes escuras com oito vizinhos em cantos de 27% do lado curto.

Lado previsto 165/4960 do lado curto, fator 0.6–1.6, proporção 0.8–1.25. Preenchimento acima de 75% ou anel de 30–65% com centro separado. Prefira a marca mais próxima do canto. Folha vertical, quadrado sólido no alto à esquerda. Se preciso indique centros à mão.

```text
x in {318.5, 4641.5}      y in {318.5, 6697.5}
q = g*x + h*y + 1
u = (a*x + b*y + c)/q     v = (d*x + e*y + f)/q
```

Associe centros nominais aos medidos (u,v), multiplique por q e resolva oito equações. Interpole bilinearmente em (u−0.5,v−0.5). No cabeçalho tire a média do centro entre bordas arredondadas e quatro diagonais a ±0.2 célula. Abaixo de T leia 1.

Corrija a escala pelos centros das marcas de canto mesmo que as dimensões variem. Procure cada cabeçalho separadamente em pixels nominais. Teste (0,0) e depois os outros pares até RS e CRC passarem. Basta uma cópia válida. Se ambas forem válidas, os 202 bytes devem coincidir.

```text
dy = [0,-1,1,-2,2,-3,3,-6,6,-9,9]   dx = [0,-3,3,-6,6]
for y in dy: for x in dx: sample H0 or H1 at (X+x, Y+y)
```

Em Simple (§9), amostre uma vertical por marca com peso max(0,128−cinza). Limite o deslocamento a ±12 pixels nominais. Comece em zero e mantenha o valor anterior se faltar a marca. Interpole ao longo da largura da tabela.

---

## 09 / Correção de distorções

### Simple

Use cinco amostras conforme §8. Siga o centro de massa escuro das marcas 0.85 mm para dentro em ±0.68m. Leve o deslocamento à linha seguinte e interpole entre lados.

### Compact

Teste deslocamentos inteiros nas marcas com margem exterior. Maximize a média branca menos a preta e tire a média dos empates. Interpole os deslocamentos confiáveis. Se persistir o desvio, em faixas verticais centradas nas marcas calcule E a cada limite de pixel somando quadrados das diferenças entre linhas adjacentes.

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

Ajuste a fase por múltiplos de 2π para evitar saltos. Ancore nos centros (início+3). Interpole entre faixas e transponha para x. Use quatro pontos em cruz.

Limite as faixas e as janelas de fase à grade. Sem referências, use a trajetória da faixa mais próxima com referências. Se o bloco falhar, acompanhe os dois eixos e verifique de novo. Em caso de empate, use o centro arredondado para cima da primeira sequência consecutiva mais longa de mínimos.

```text
V = (2*center+4*meanCross(0.18*m))/6 - 0.42*(meanCross(0.85*m)-100)
V = floor(clamp(V,0,255))    # first 2040*B bits, excluding markers
T = 6..250,  1/3 <= count(V < T) / count(V) <= 2/3
minimize count(T-6 <= V < T+6)
if no candidate: T = 128     # bit = (V < T) everywhere
[0,0,60,255,255] -> 158     [0,0,127,128,255,255] -> 64
```

---

## 10 / Correção Reed–Solomon

O bit k representa o coeficiente de x^k. Soma e subtração por XOR. Dividir por b não nulo equivale a multiplicar por b^254. Use pelo menos nove bits.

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

Complete à esquerda com zeros até 255 bytes. Para k=0…P−1 calcule S[k]=Σ y[j] × (2^(254−j))^k para j=0…254 no corpo. Se todos forem zero, aceite a palavra.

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

Troque linhas para obter pivô não nulo. Divida a linha pelo pivô e elimine com XOR das linhas multiplicadas. Sem pivô o sistema é singular. Sempre verifique os hashes.

---

## 11 / Reconstrução do arquivo

Registre cada imagem ilegível e prossiga com as outras cópias. Conte cada índice verificado uma única vez. Separe os dados provisórios. Verifique toda a carga útil antes de entregar o arquivo.

Por índice use o bloco verificado com menos correções. Bastam D distintos. Selecione uma linha de paridade por bloco perdido e opere nos C bytes.

```text
U = missing data indices, sorted
I = any count(U) distinct usable recovery indices (i >= D)
A[i,j] = inverse(i XOR j)                          for i in I, j in U
rhs[i] = block[i] XOR sum(block[k] / (i XOR k) for known data k)
solve A * missing = rhs                            over GF(256)
```

D=2, R=1, os bytes 61 e 62 dão 6B. Inversos de 02 e 03 em hex, 8E e F4. mul(03,6B XOR mul(61,8E))=62. Sem cabeçalho copie os campos comuns de outro válido. No Compacto teste índices ausentes em [25,27). No Simples associe só uma folha desconhecida a uma única vaga, senão use o número impresso menos um.

Concatene dados em ordem, confira zeros a partir de L, corte em L e compare BLAKE3 com [39,71). Simples termina aqui. Para 3 autentique e decifre. Para 1 ou 3 descompacte um único quadro zstd sem dicionário, janela máxima 128 MiB. Confira contêiner, tamanho, limite de 1 GiB e hash. Não entregue arquivos com erros ou bytes extras.

---

## 12 / Vetores de teste

Junte as linhas hexadecimais sem espaços. Parâmetros comuns dos testes.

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

Dados de 0 a 254−P inclusive. Paridade esperada abaixo. Aplique XOR AD hex em (37i+254) mod 255 para i=0…P/2−1. Recupere a palavra original.

```text
RS16 = 3d4a1daccc4a4caa43488e7b4f6559c4
RS32 = 41841183b11fdb537421939696cda70e1db5c86684af222564b89cc6069f172e
RS64 = 8c1be694d057757c84ad114737f11751d3d433c6e33e536ff7bbc6d136ae4bd0
       15626fbc94c52cc5abebe53fdcf0a24e22fa2387d87449c7bed4ceeb9c94c6f9
```

### D / Simple · D = 2, R = 1

Como S com 61, 2015 zeros e 62. L=2017. Remova a folha 2. A terceira contém 6B e 2015 zeros. Verifique conforme §11.

```text
pageHash    = 04f56603bc77e568c36e67c40d667c5d
payloadHash = 8770eb44626b763d78144f4f8312d1eb671f1d06b13d83075b134b16e93966db
```

---

## 13 / Exemplos de carga útil

### B / Compact · flags = 1 · L = 55

Use exatamente este quadro. Outros compactadores podem gerar quadros válidos diferentes.

```text
frame = 28b52ffd202e71010000016100000000000000036437b3ac38465133ffb63b75
        273a8db548c558465d79db03fd359c6cd5bd9d85616263
payloadHash = 0f8b7643225ba9343976c375fa480ab15fecd53b7e178c38cd6d77447257f673
pageHash = b07d433991b0c0920fcb90e52df16031
CRC = 365e6cdb
physical = 3b50d619b864da73e2c681364ba6eb550fc937dc8186c60f02c08403e47e4a36
```

### C / Compact · flags = 3 · L = 71

Cifre B com AAD de §5. Valores fixos apenas para testes. Inclui a etiqueta de autenticação, cuja alteração deve causar rejeição.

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

Como A, modo 0, nome de tamanho 1. S.hash contém os 16 primeiros bytes do hash do bloco de 2016 bytes. S.RS.hash cobre 320 bytes sem XOR de linha.

```text
S.hash = 816b38115fdb257ef6e19945c045a6b1
S.CRC = 2016b6d5
S.RS[0:32] = 777384000000000000002f373f00000000000000fa1ab100000000000000379f
S.RS.hash = 9965d9ef4ddbf3f863eadea1fcb62c0331bc5ae5028e456f105c173573f97402
```

---

## 14 / Preservação

Guarde as 14 seções e cópias locais das especificações e bibliotecas abaixo para implementar os algoritmos sem o repositório PaperBak.

| § | PaperBak v1 |
|---|---|
| 3, 10 | CRC-32/ISO-HDLC, GF(256), Reed–Solomon |
| 4, 6 | BLAKE3-256, XOF, draft-aumasson-blake3-00 |
| 5, 6 | UTF-8 (RFC 3629), NFC (Unicode Standard Annex #15) |
| 5 | Zstandard (RFC 8878), Argon2id (RFC 9106) |
| 5 | XChaCha20-Poly1305, draft-irtf-cfrg-xchacha-03, RFC 8439 |

Se o cabeçalho falhar confira orientação, corte e contraste. Para blocos confira módulo, bits e marcas. Para a carga confira identificador, ordem, preenchimento e paridade. Perder os campos comuns pode impedir a recuperação.

O hash não identifica o remetente. Limite a memória, use pasta vazia e nome seguro. Não execute nem sobrescreva arquivos. O método de digitalização é uma sugestão.

> PaperBak v1 · 02 · CC0 1.0 Universal · §§1–14
