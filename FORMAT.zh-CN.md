# PaperBak v1 · 格式规范与恢复手册

<!-- navigation -->

[English](FORMAT.en.md) · [Русский](FORMAT.md) · [Deutsch](FORMAT.de.md) · [Français](FORMAT.fr.md) · [Español](FORMAT.es.md) · [Português (Brasil)](FORMAT.pt-BR.md) · [Italiano](FORMAT.it.md) · [Polski](FORMAT.pl.md) · [Українська](FORMAT.uk.md) · 简体中文

[PDF/A-2b](docs/recovery/PaperBak-v1.zh-CN.pdf) · [CC0 1.0](LICENSE-CC0)

> 本文为机器翻译，如有疑问请参阅英文原文。 [English](FORMAT.en.md)

<!-- /navigation -->

这是纸质数字档案。请保留所有纸张，包括标有 PARITY、SKIP 的页和重复页。不要在网格上书写。

1. 完整保留四角，以至少 600 dpi 灰度扫描。关闭自动裁剪、锐化、缩放和对比度调整。原图保存为无损 PNG 或 TIFF，在副本上操作。

2. 按印刷的归档标识和页码分组。加密档案需要准确的口令，请另行保管。

3. 带编号的 SIMPLE 网格可按第 7 节手工读取。密集点阵需要计算机及第 14 节的算法。

| §§ | PaperBak v1 |
|---|---|
| 02 | 纸张与网格 |
| 03 | 机器可读页头 |
| 04 | 紧凑模式 protected |
| 05 | 文件容器与加密 |
| 06 | 简单模式 Simple |
| 07 | 手工读取 Simple |
| 08 | 扫描定位 |
| 09 | 校正打印变形 |
| 10 | 里德所罗门纠错 |
| 11 | 重组和校验 |
| 12 | 测试向量与纠错 |
| 13 | 有效载荷示例 |
| 14 | 长期保存 |

> 趁原文件尚在，用纸质副本实际恢复一次并逐字节比较。另存一份数字副本。纸张寿命没有保证。

---

## 02 / 纸张与网格

整数为无符号大端序，索引从零开始，区间不含上界。摘要按原始字节存储。左上角为原点，向右为 x 正方向，向下为 y 正方向。黑色为 1，白色为 0。按实际大小打印。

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

左上角为实心黑块，其他三角采用图中的方环。两条页头各列存一个字节，高位在上。各轴的边界相对条带起点取整。页头不加掩码，不重排。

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

仅紧凑模式在两轴起点的每个交点放置 7×7 标记。仅当 max(|x−3|,|y−3|)=2 时为白色。按从上到下、从左到右的顺序跳过全部标记，高位先写。忽略说明文字。

---

## 03 / 机器可读页头

| 偏移量 | 字节数 | 值 |
|---:|---:|---|
| 0 | 4 | ASCII PBAK |
| 4 | 1 | 版本 1 |
| 5 | 1 | 模式 1 |
| 6 | 1 | flags ∈ {0, 1, 3} |
| 7 | 1 | 模块 ID，保留值 1 |
| 8 | 1 | P |
| 9 | 16 | 文件标识符 |
| 25 | 2 | 块索引，范围 [0,D+R) |
| 27 | 2 | D |
| 29 | 2 | 恢复页数 R |
| 31 | 8 | L |
| 39 | 32 | 未填充有效载荷的 BLAKE3-256 |
| 71 | 16 | 填充至 C 字节后，取该块 BLAKE3 摘要的前 16 字节 |
| 87 | 65 | 全为零，保留给 simple 模式的文件名字段 |
| 152 | 16 | Argon2id 盐值 |
| 168 | 24 | XChaCha20-Poly1305 随机数（nonce） |
| 192 | 4 | 内存 m（KiB） |
| 196 | 1 | 迭代次数 t |
| 197 | 1 | 并行度 p |
| 198 | 4 | CRC-32/ISO-HDLC [0,198) · ASCII 123456789 → CBF43926 |
| 202 | 32 | 前 202 字节的 Reed–Solomon 校验字节 |

每条 234 字节的页头左补 21 个零，按第 10 节纠正 RS(255,223)，要求前缀仍为零。去除前缀和校验字节，对前 198 字节按下式检查反射 CRC。一份有效即可，两份有效时必须相同。

各页公共字段必须相同。小于 D 的索引是数据页，其余是恢复页。印刷页码为索引加一。只接受表中模式 1 和第 6 节模式 0 及相应 ID。分配内存前检查长度。

```text
CRC-32/ISO-HDLC   init=xorout=FFFFFFFF   reflected=EDB88320
mode 1: L >= {0:43, 1:1, 3:17}[flags]
common = H[0:25] || H[27:71] || H[87:198]
```

---

## 04 / 紧凑模式 protected

低、中、高纠错级别分别取 P=16、32、64。每页 C=B×(255−P) 字节。D=ceil(L/C)，1≤D≤D+R≤255。末块右补零。每份归档随机生成 16 字节标识。默认 5 点、中级，至少两张数据页时 R=1，否则为 0。

| 点数 m | ID | 网格 | B | 低 | 中 | 高 |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 2 | 1122 × 1517 | 822 | 196458 | 183306 | 157002 |
| 5 | 3 | 897 × 1214 | 526 | 125714 | 117298 | 100466 |
| 6 | 4 | 748 × 1011 | 365 | 87235 | 81395 | 69715 |

恢复页 i 从 D 到 D+R−1，每一位置对 j=0…D−1 的 data[j]/(i XOR j) 在第 10 节的域内求和。每块分为 B 段，每段 255−P 字节。最高次系数在前。每段追加 P 个余数字节，将码字依次拼接成 A。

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

用 64 位计算，BLAKE3 不加密钥。剩余位直接使用掩码流。掩码不保密。读取从格 (7,0) 开始。失败时重扫或用恢复页替换。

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

## 05 / 文件容器与加密

文件名为 1 至 255 字节 UTF-8，不含路径和末尾零。禁止名称 . 和 .. 以及正反斜杠、冒号和控制字符。允许空文件。只接受下列标志，默认 3，禁用加密时为 1。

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

标志 3 每次使用新的随机盐和 nonce，其余情况 [152,198) 全零。口令非空，保留空格，不附加换行。使用页头中的参数，Argon2 不使用额外秘密或关联数据。H 表示纠正后的页头。

```text
K = Argon2id(UTF8(NFC(password)), H[152:168], m,t,p, v=19, out=32)
V = H[168:192]
AAD = H[0:7] || H[9:25] || H[152:198]
K2 = HChaCha20(K, V[0:16])
V2 = 00 00 00 00 || V[16:24]
frame = IETF_ChaCha20_Poly1305_open(K2, V2, payload, AAD)
```

可直接使用 XChaCha 或采用上述等价构造。HChaCha20 将常量、密钥和 nonce 读作 16 个小端字。运行 20 轮，不加初始状态，按小端输出第 0 至 3 和 12 至 15 个字。标签验证失败时禁止解压。

---

## 06 / 简单模式 Simple

角标和页头沿用第 2 节，像素乘 25.4/600 得毫米。页头 [5:7] 为零，[7] 为 ID，[8] 为 32，[87] 为文件名长度 1 至 64，[88:152] 为右补零的 UTF-8 名称，[152:198] 全零。载荷即原文件，可为空。补零、恢复页和块摘要同第 4 节。

| ID | m (mm) | W 字节，不含 XOR | H 行数据 | RS 行数 | C | B |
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

数据和 RS 分别按每行 W 字节排列，右侧另附整行 XOR。0.7 毫米时 RS 最后八个位置填零。数据不重排。每字节八格，高位在左，字节间隔 m。标尺位于两侧外 2.5 毫米，刻度中心为 y+m/2。

去掉用于诊断的 XOR 列。按上式分配前 32B 个校验字节，纠正缩短码字，检查隐含零，将数据放回原位并验证块摘要。

部分恢复时保持原偏移并另存。JSON 数组记录 offset（从零起）、len（字节数）、page（从一起）和 reason。缺页用零补齐并标记 missing_page，存疑字节标记 uncorrectable。摘要失败且不能定位错误时标记整页。

---

## 07 / 手工读取 Simple

按页码读取 DATA。先跳过 PARITY 和底部 RS 区。每组八格包括白格，跳过组间空隙，累加黑格权重。

```text
      128   64   32   16    8    4    2    1
       .    #    #    .    .    .    .    #    = 97 = 61 hex

     01       02       03       04 ... 16      XOR
 .##....# .##...#. .##...##   00 ... 00     .##.....
 01100001 01100010 01100011                  01100000
    61       62       63                     60  (hex)
     a        b        c
```

W=16 时前三字节后有 13 个零。十六进制 61 XOR 62 XOR 63 = 60。已知只有一组不可读时，将校验值与其他组异或即可求出。多处错误可能相互抵消。

排除 XOR 列，仅取前 L 字节，保留真实尾零。L=3 得到 abc，无换行。L=0 为空文件。即使页头损坏，也可按印刷长度和 BLAKE3 检验。

---

## 08 / 扫描定位

灰度范围 0 至 255。以 T 分两组，最大化 w0 w1 (u0−u1)²，w 为占比，u 为平均灰度。每角搜索边长为图像短边 27% 的区域，找八连通暗区。

期望边长为短边的 165/4960，允许 0.6 至 1.6 倍，宽高比 0.8 至 1.25。实心填充率超过 75%，外环约 30% 至 65%，中心独立。优先取离角最近者。竖放，实心角朝左上。必要时手选中心。

```text
x in {318.5, 4641.5}      y in {318.5, 6697.5}
q = g*x + h*y + 1
u = (a*x + b*y + c)/q     v = (d*x + e*y + f)/q
```

将各标称点映射到实测中心 (u,v)，同乘 q 解八个方程。在 (u−0.5,v−0.5) 双线性插值。页头取圆整后边界的中点及四个对角偏移 ±0.2 格的平均值。低于 T 判黑。

即使图像尺寸不同，也要用角标中心校正比例。以标称像素为单位分别搜索两份页头。先试 (0,0)，再依次尝试下列其余组合，直到 RS 和 CRC 均通过。一份有效即可。两份都有效时，全部 202 字节必须一致。

```text
dy = [0,-1,1,-2,2,-3,3,-6,6,-9,9]   dx = [0,-3,3,-6,6]
for y in dy: for x in dx: sample H0 or H1 at (X+x, Y+y)
```

在 Simple 模式下（第 9 节），沿每条刻度的垂直线采样，权重为 max(0,128−灰度)。偏移量限制在 ±12 个标称像素内。初值为零，缺少刻度时沿用上次的偏移量。沿表格宽度插值。

---

## 09 / 校正打印变形

### Simple

同第 8 节取五点。在两侧标尺内移 0.85 毫米处，以预测点 ±0.68m 内的暗像素重心跟踪刻度。下一行沿用偏移估计，行内线性插值。

### Compact

在每个标记附近测试整数偏移，网格外留足搜索边距。最大化白格与黑格均值之差，并列取平均。插值可靠偏移。若仍漂移，在各标记列两侧取条带，逐像素边界累加相邻行亮度差的平方得到 E。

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

增减 2π 的整数倍使相位连续，以标记中心（起点加三）定位。条带间线性插值，转置求横向偏移。十字均值取四个轴向点。

条带和相位窗口限制在网格内。没有锚点时采用最近的有锚点条带的路径。若块校验失败，跟踪两个轴后重新校验。若多个阈值同为最小值，取最长连续段中最靠前的一段，取其中点并向上取整。

```text
V = (2*center+4*meanCross(0.18*m))/6 - 0.42*(meanCross(0.85*m)-100)
V = floor(clamp(V,0,255))    # first 2040*B bits, excluding markers
T = 6..250,  1/3 <= count(V < T) / count(V) <= 2/3
minimize count(T-6 <= V < T+6)
if no candidate: T = 128     # bit = (V < T) everywhere
[0,0,60,255,255] -> 158     [0,0,127,128,255,255] -> 64
```

---

## 10 / 里德所罗门纠错

位 k 表示 x^k 的系数。加减均为 XOR。除以非零 b 等于乘 b^254。中间值至少用九位。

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

左补零到 255 字节。对 j=0…254 在域内求和 S[k]=Σ y[j] × (2^(254−j))^k，k=0…P−1。全零则返回码字，否则执行下列步骤。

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

交换行取得非零主元，整行除以主元，以 XOR 消去其他行。找不到主元则矩阵奇异。即使综合值全零仍须核对摘要。

---

## 11 / 重组和校验

记录无法读取的扫描件，继续处理其他副本。每个已验证的索引只计一次。暂存数据应单独保存。输出文件前验证全部载荷。

每个索引保留通过验证且纠正最少的块。需要 D 个不同块。每缺一个数据块选一行恢复数据，对 C 字节同时做行运算。

```text
U = missing data indices, sorted
I = any count(U) distinct usable recovery indices (i >= D)
A[i,j] = inverse(i XOR j)                          for i in I, j in U
rhs[i] = block[i] XOR sum(block[k] / (i XOR k) for known data k)
solve A * missing = rhs                            over GF(256)
```

D=2、R=1 时 61 和 62 得 6B。02 和 03 的逆元为 8E 和 F4。mul(03,6B XOR mul(61,8E))=62。无页头时取其他有效页的公共字段。紧凑模式在 [25,27) 尝试缺失索引。简单模式仅在唯一缺号与唯一未知页时自动配对，否则用印刷页码减一。

按序拼接数据，确认 L 之后全零，截断至 L，核对 [39,71) 的 BLAKE3。简单模式到此结束。标志 3 先认证解密，1 或 3 解压单个无字典 zstd 帧，窗口不超过 128 MiB。检查容器、长度、文件摘要和 1 GiB 上限。剩余字节或任一错误均不得输出完整文件。

---

## 12 / 测试向量与纠错

以下十六进制续行直接拼接，忽略空白。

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

数据为 0 至 254−P，含端点。下方为校验字节。对 i=0…P/2−1 在位置 (37i+254) mod 255 异或 AD，应能完全纠正。

```text
RS16 = 3d4a1daccc4a4caa43488e7b4f6559c4
RS32 = 41841183b11fdb537421939696cda70e1db5c86684af222564b89cc6069f172e
RS64 = 8c1be694d057757c84ad114737f11751d3d433c6e33e536ff7bbc6d136ae4bd0
       15626fbc94c52cc5abebe53fdcf0a24e22fa2387d87449c7bed4ceeb9c94c6f9
```

### D / Simple · D = 2, R = 1

按 S 取 61、2015 个零及 62，L=2017。去掉第 2 页。第 3 页为 6B 后接 2015 个零。按第 11 节恢复。

```text
pageHash    = 04f56603bc77e568c36e67c40d667c5d
payloadHash = 8770eb44626b763d78144f4f8312d1eb671f1d06b13d83075b134b16e93966db
```

---

## 13 / 有效载荷示例

### B / Compact · flags = 1 · L = 55

直接使用以下帧。不同压缩器可能生成不同的有效帧。

```text
frame = 28b52ffd202e71010000016100000000000000036437b3ac38465133ffb63b75
        273a8db548c558465d79db03fd359c6cd5bd9d85616263
payloadHash = 0f8b7643225ba9343976c375fa480ab15fecd53b7e178c38cd6d77447257f673
pageHash = b07d433991b0c0920fcb90e52df16031
CRC = 365e6cdb
physical = 3b50d619b864da73e2c681364ba6eb550fc937dc8186c60f02c08403e47e4a36
```

### C / Compact · flags = 3 · L = 71

用第 5 节 AAD 加密 B。固定值仅供测试。结果含标签，修改标签必须失败。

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

同 A，模式 0，名长 1。S.hash 为 2016 字节块摘要的前 16 字节。S.RS.hash 覆盖 320 个校验字节，不含行 XOR。

```text
S.hash = 816b38115fdb257ef6e19945c045a6b1
S.CRC = 2016b6d5
S.RS[0:32] = 777384000000000000002f373f00000000000000fa1ab100000000000000379f
S.RS.hash = 9965d9ef4ddbf3f863eadea1fcb62c0331bc5ae5028e456f105c173573f97402
```

---

## 14 / 长期保存

保留全部 14 节。无需 PaperBak 仓库。若要从头实现通用算法，另存下列规范和可用的库。

| § | PaperBak v1 |
|---|---|
| 3, 10 | CRC-32/ISO-HDLC, GF(256), Reed–Solomon |
| 4, 6 | BLAKE3-256, XOF, draft-aumasson-blake3-00 |
| 5, 6 | UTF-8 (RFC 3629), NFC (Unicode Standard Annex #15) |
| 5 | Zstandard (RFC 8878), Argon2id (RFC 9106) |
| 5 | XChaCha20-Poly1305, draft-irtf-cfrg-xchacha-03, RFC 8439 |

页头失败时检查方向、裁边和对比度。块错误时检查模块、位序和标记。载荷错误时检查标识、顺序、填充与恢复运算。公共字段丢失可能无法恢复。

摘要不能证明发送者身份。限制内存，使用空目录和安全文件名，不执行或覆盖文件。扫描方法仅供参考。

> PaperBak v1 · 02 · CC0 1.0 Universal · §§1–14
