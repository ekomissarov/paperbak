# PaperBak — 将文件备份到纸上，从扫描件恢复原文件

[English](README.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Italiano](README.it.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · 简体中文 · [下载](#download)

PaperBak 是一款适用于 macOS 和 Ubuntu 的免费开源离线备份工具。它将文件编码为黑白网格，生成可打印的 PDF。用 A4 纸打印后，以 600 dpi 扫描纸张，即可逐字节还原原文件。

![将 julia.png 打印在三张 A4 纸上，以 600 dpi 扫描后逐字节还原原文件](docs/images/paperbak.png)

桌面应用和命令行工具使用相同的 v1 归档格式。你可以在一个系统上创建备份，在另一个系统上恢复文件。

> 本文为机器翻译，如有疑问请参阅英文原文。 [English](README.md)

[PaperBak](paperbak-spec.zh-CN.md) · [FORMAT v1](FORMAT.zh-CN.md)

[恢复页](#how-many-recovery-sheets-do-i-need) · [macOS](#install-on-macos) · [Ubuntu](#install-on-ubuntu) · [试用示例](#try-it-without-a-printer) · [打印备份](#make-and-test-a-paper-backup) · [命令行](#command-line) · [Python](#recover-with-python)

<a id="download"></a>

## 下载 PaperBak 0.1.3

从同一行下载安装器并校验和。 将这两个文件保存在一个文件夹中。 安装预编译软件包无需 Rust。

| 系统 | 安装器 | 校验和 | 安装 |
|---|---|---|---|
| macOS 13+ · Apple Silicon | [PaperBak-0.1.3-macOS-arm64.dmg](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg.sha256) | [macOS](#install-on-macos) |
| Ubuntu 24.04 · Intel / AMD (amd64) | [paperbak_0.1.3_amd64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |
| Ubuntu 24.04 · ARM64 | [paperbak_0.1.3_arm64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |

[释放笔记和所有文件](https://github.com/ekomissarov/paperbak/releases/tag/v0.1.3)

PaperBak 0.1.3 支持十种界面语言。请在侧边栏的“帮助”下方选择语言。

| 创建备份 | 恢复并验证 |
|:---:|:---:|
| [![PaperBak — 2 张数据页和 1 张恢复页](docs/images/screenshots/zh-cn-save.webp)](docs/images/screenshots/zh-cn-save.webp) | [![PaperBak — 仅用第 1 和第 3 页就能完整还原文件](docs/images/screenshots/zh-cn-restore.webp)](docs/images/screenshots/zh-cn-restore.webp) |
| 2 张数据页和 1 张恢复页 | 仅用第 1 和第 3 页就能完整还原文件 |

也可以直接在 PaperBak 中打开[示例 PDF](demo/parity-test.pdf)。

## 哪些文件适合用纸张长期保存？

例如，可以把设备配置文件的纸质备份夹在维修手册里。需要重新配置设备时，扫描这些纸张即可恢复文件，文件名与归档中保存的一致。对于简短的笔记，还可以使用“简单”模式，按纸上的说明手动抄录数据。

请先测试能否从纸质备份恢复文件，并另存一份数字副本。即使将来无法使用桌面应用，也可以通过[独立的 Python 解码器](#recover-with-python)从扫描件或 PaperBak 生成的 PDF 中恢复 v1 归档。

> **PaperBak 的设计目标是让数据比软件本身保存得更久。**
>
> 即使原始软件和源代码已遗失，也无法联系开发者，仍可恢复数据。

请将手册与纸张一起保存。恢复时需要足够的可读页面、归档参数和手册中所列算法的实现。加密归档还需要密码。

**v1 格式规范与离线恢复手册** · [PDF/A-2b](docs/recovery/PaperBak-v1.zh-CN.pdf) · [Markdown](FORMAT.zh-CN.md) · [恢复实验 · EN](RECOVERY-EXPERIMENTS.md)

## 选择模式

| | 紧凑（默认） | 简单 |
|---|---|---|
| 最好还是 | 图像、文档和其他小二进制文件 | 需要手抄的短条或数据 |
| CLI 模式 | `protected` | `simple` |
| 压缩 | zstd | 无 |
| 加密 | 默认情况下, 可选 | 没有,有纸张的人可以读取姓名和数据。 |
| 每个数据页的默认容量 | 压缩归档数据 117,298 字节 | 2,016 原始文件字节 |
| 恢复 | PaperBak 重建并检查整个文件 | PaperBak 或使用印刷说明书的人工抄录 |

<a id="how-many-recovery-sheets-do-i-need"></a>

## 需要多少张恢复页？

**希望能容忍丢失几页，就添加几张恢复页。** 拥有 10 个数据页和 2 个恢复页, PaperBak 可以从 **12 页中的任意 10 页** 恢复文件。 可以丢失两张数据页、一张数据页和一张恢复页，或两张恢复页。 如果丢失三页，剩下的九页就不足以完整恢复文件。

每个恢复页将来自所有数据页的信息结合起来。 在 Compact 和 Simple 中, **错误更正** 个修复了被单内损坏的牢房。 如果一个纸张在更正后仍然无法读取,则它算作缺失。 **恢复页** 允许 PaperBak 重新重建遗留的可读纸张中缺失的数据。 扫描同一个纸张两次仍为一个纸张。

如果您的文件需要 10 个数据页,每个恢复页都会为打印工作增加 10 %。

| 纸张可以丢失 | 要添加的恢复页 | 总页数 | 额外纸张 |
|---|---:|---:|---:|
| 无 | 0 | 10 | 0% |
| 任意 1 | 1 | 11 | 10% |
| 任意 2 | 2 | 12 | 20% |
| 任意 3 | 3 | 13 | 30% |
| 任意 5 | 5 | 15 | 50% |

**自动** 模式下，只有一张数据页时不添加恢复页，超过一张时只添加一张恢复页。 它使用一个固定的计数,而不管归档大小。 对于 10 + 2 的例子,手动选择 **2**,或在命令行上通过 `--parity-pages 2`。 归档必须装在 255 张纸中,包括恢复页。

<a id="install-on-macos"></a>

## 安装于 macOS

DMG 型仅供 Apple Silicon Macs使用。 在终端中,请访问包含下载内容的文件夹,并验证磁盘图像。

```sh
shasum -a 256 -c PaperBak-0.1.3-macOS-arm64.dmg.sha256
```

1. 如果检查报告为 `OK`,请打开 `.dmg` 文件。
2. 把 **PaperBak.app** 拖到 **应用程序** 号。
3. 弹出磁盘映像,并从应用程序中发射 **PaperBak**。

0.1.3 版本在当地签名,尚未由苹果公司公证。 如果 macOS 无法验证开发者,而你信任源,在第一次发射尝试后到 **系统设置 ~ 隐私和安全**,并选择 **无论如何打开** 为 PaperBak。 见 [Apple 说明](https://support.apple.com/en-us/102445)。

### 从源码构建 macOS 应用

从源代码构建应用程序于 macOS 13 或以后。 你需要苹果公司的 s 命令行工具 和 Cargo 的当前稳定型 [Rust 工具链](https://www.rust-lang.org/tools/install)。 如果缺少苹果工具,则运行 `xcode-select --install` 并先完成安装器。

```sh
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-macos.sh
open dist/PaperBak.app
```

剧本建立并在当地标注 `dist/PaperBak.app`。 你可以把它拖入应用程序中。 第一个构建可能下载依赖性。 编码与恢复工作下线。 在侧边栏中选择 **帮助** 以下的界面语言。 应用程序记得你的选择。

<a id="install-on-ubuntu"></a>

## 安装于 Ubuntu

跑 `dpkg --print-architecture` 并匹配结果(`amd64` 或 `arm64`) [下载表格](#download)。 Ubuntu 号, [本地构建软件包](#build-the-ubuntu-package) 号。

在包含 `.deb` 和 `.sha256` 文件的文件夹中打开一个终端。 这些命令核查校验和,并安装和发射 PaperBak,只有在匹配的情况下。

```sh
pkg="paperbak_0.1.3_$(dpkg --print-architecture).deb"
sha256sum -c "$pkg.sha256" && sudo apt install "./$pkg" && paperbak-gui
```

该套装包括 GUI, CLI, Poppler PDF 助攻和 v1 格式参考。 也可以从应用程序菜单中开始 **PaperBak**。 `paperbak` 号航站楼 CLI 号航站楼。 X11 和 Wayland 都使用桌面文件选择器门户网站。 在本地 Wayland 上,使用 **选择文件** 或 **添加 PDF 或扫描件**。 X11 号和 macOS 号可进行拖放。 语言设置在 `$XDG_CONFIG_HOME/paperbak/language` 生活,默认为 `~/.config/paperbak/language`。 使用 **Ctrl+V** 来粘贴密码。 离线格式参考文献为 `/usr/share/doc/paperbak/`。

<a id="build-the-ubuntu-package"></a>

### 构建 Ubuntu 套件

安装一个 [Rust 工具链](https://www.rust-lang.org/tools/install) 和 Cargo 的电流稳定。 在 Ubuntu 桌面上,在终端运行以下设备。 构建为您的正常用户。

```sh
sudo apt update
sudo apt install git build-essential pkg-config python3 libpoppler-glib-dev libwayland-dev libxkbcommon-dev
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-ubuntu.sh
sudo apt install "./dist/paperbak_0.1.3_$(dpkg --print-architecture).deb"
```

用于开发 `cargo run --locked --release -p paperbak-gui`。 GUI 需要工作型的OpenGL/ EGL 驱动程序,以及一个带有文件选择器后端的 XDG 桌面门户。 允许对桌面的内存,除了默认的 1 GiB Argon2id 加密归档分配外, PDF 渲染和扫描。 包在 `/usr/lib/paperbak/` 下安装了它的帮助器。 保留与 GUI 的 PDF 导入和预览。 归档馆在两个平台上都使用相同的 v1 格式。

<a id="try-it-without-a-printer"></a>

## 无需打印机即可试用

该存放处包括一个未加密的 [三张表格演示](demo/parity-test.pdf),包含 [julia.png](demo/julia.png)。 两张单子保存数据,第三张单子提供回收。

1. 打开 **恢复**,点击 **添加 PDF 或扫描件** 并选择 `demo/parity-test.pdf`。 每 PDF 页作为单独的一行出现。
2. 使用 **×** 来删除 **页码 2** 的行。 数据页 1 和恢复页 3。 磁盘上的 PDF 保持完好无损。
3. 请检查date=中的日期值 (帮助) 应用识别 **julia.png** 并报告大小为 **111,175 字节**。 选择 **与原件比较…** 并选择 `demo/julia.png` 来检查每个字节而不保存副本。
4. 要保存结果, 请选择 **恢复到文件夹…** 并选择一个空文件夹。

也可以试试 [单表归档](demo/paperbak-test.pdf) 或 [Simple 文本示例](demo/simple.pdf)。 直接 PDF 恢复测试存档。 为了检查打印机和扫描仪,请用物理纸张重复测试。

<a id="make-and-test-a-paper-backup"></a>

## 制作并测试纸质备份

1. **选择文件.** In **保存**, 点击 **选择文件**。 第一次测试,请使用 `demo/julia.png`。 应用程序显示每个纸张的容量,数据和恢复纸张的计数,以及导出前的总数。 对于几个文件,首先将它们捆绑到一个归档中。
2. **选择设置。** 从 Compact 开始, 5 点和中修正。 用样本图像,这需要一张纸张。 在 6 点,需要两个数据页加一个自动恢复页。 较大的单元格比较容易扫描,但持有的字节较少。
3. **准备 PDF。** 点击 **准备 PDF**,记录和确认密码句,审查各页,然后点击 **保存 PDF…**。 将密码句与纸张分开存储。 **口令丢失后无法找回。**
4. **打印并扫描。** 打印单边 A4 时间 100 比例和百分比 600 dpi。 关闭适页,保存墨水和增强图像。 扫描每个完整页,包括所有四个角标记,以 600 或 1200 dpi 的 8 - 位灰度表示。 每张单子省一幅 PNG 或 TIFF。 禁用自动裁剪和校正。
5. **验证纸质副本。** 在 **恢复** 中,只为本测试添加扫描,按任何顺序排列。 对于加密归档,请输入密码句并点击 **解锁 / 打开**。 请检查date=中的日期值 (帮助) 文件名称和原大小,然后使用 **与原件比较…**。 成功的比较证实了扫描复制了原来的字节。

为了以后的恢复,桌面app可以将扫描和同一归档的 PDF 页结合起来。 重复的床单一次。 PaperBak PDF 可以包含最多 255 页,最多 128 MiB 页。 该应用程序支持 PaperBak ' s 自己的加密,但无法打开一个单独文件密码锁定的 PDF。 在导入时选择 **取消** 在当前任务结束后停止。 已经检查过的表格仍然可用。

### 恢复时的安全措施

- 桌面应用程序在内存中保留解码的页面块。 保存已验证的文件使用与您预览的字节相同。 要替换扫描,请再次添加其路径。 无头页面在重新使用前会对照其原始对齐的图像进行检查。
- 密码输入框不保留撤销和重做记录。连续五分钟无操作后，应用会清除密码对话框和已解锁的加密归档结果。离开恢复页面也会清除已解锁的结果。请单独保存口令。
- 自动解压停止于 128 MiB。 要继续使用更大的归档,请点击 **解锁 / 打开**。 全部输出限值为 1 GiB。 在打开加密归档前检查 Argon2 内存要求。
- 进口的PDF是通过单独的本地程序提供的,每个文件的预算为 120 -秒 CPU, 20 -秒插座不活动超时和 1 - GiB 内存限制(macOS 上的居民内存监听, Linux 上的地址空间限制)。 这限制了故障,但没有提供 OS 个沙盒。 保持您的 OS 和 PDF 图书馆的最新发展。 成功的字节检查无法确定创建存档者。
- 在 macOS 和 Ubuntu 上,新的输出文件是只所有者(0600),而新创建的输出目录是私有的(0700)。 现有目录保留其权限。 输出文件只有在成功写入和同步后才会发布,而不替换已有文件。
- 如果存储的名称被隐藏或模糊, 应用程序会提示新名称。 CLI 接受一个单一可见的文件名称,例如 `./target/release/paperbak decode scans/p1.png scans/p3.png -o restored/copy --name recovered.png`。 文件内容和归档格式保持不变。

### 容量与限制

Compact 容量取决于单元格大小和错误校正量。 下面的每个值是 600 dpi 号一个 A4 数据页中的有效载荷字节数。

| 单元格大小 | 低 | 中 | 高 |
|---|---:|---:|---:|
| 4 点 | 196,458 | 183,306 | 157,002 |
| 5 点 | 125,714 | **117,298** | 100,466 |
| 6 点 | 87,235 | 81,395 | 69,715 |

该应用使用小数 KB (1,000 字节)。 Compact 计算压缩文件和元数据,加加密时的 16 字节认证标记。 已经压缩的文件可能稍有增长。 输入限制为 1 GiB,但处理过的归档仍必须装入 255 页,包括恢复页。 加密使用 XChaCha20-Poly1305 与 Argon2id,默认使用 1 GiB 的内存。

Simple 使用中修正,并按原顺序存储字节。 超过 64 UTF-8 字节的文件名称被缩短。 应用程序显示将出现在纸上的名称。

| 单元格大小 | 每行数据字节 | 每个纸张的字节 |
|---|---:|---:|
| 1.0 mm (违约) | 16 | 2,016 |
| 0.7 mm | 24 | 4,368 |
| 0.5 mm | 32 | 8,192 |

<a id="command-line"></a>

## 命令行

Ubuntu 套装包括 `paperbak`。 如果您安装了它,请跳过 Cargo 命令,并在所有例子中将 `./target/release/paperbak` 替换为 `paperbak`。 对于源构建,请从寄存器根运行这些命令。

```sh
cargo build --locked --release -p paperbak
./target/release/paperbak --help
./target/release/paperbak encode demo/julia.png -o sample.pdf
```

默认命令显示捆绑的 [EFF 字词列表](https://www.eff.org/files/2016/07/18/eff_large_wordlist.txt) 中五个随机的单词,并请求你重复。 在兼容的终端上, CLI 使用备用屏幕。 终端记录和屏幕抓取可能仍会记录该短语。 密码提示需要交互式终端。

| 选项 | 效果 |
|---|---|
| `--words 7` | 生成一个七个字的密码句。 允许的范围是 5 – 32。 |
| `--own-password` | 两次请求密码。 |
| `--no-encrypt` | 保持压缩,但让归档库的任何人读取。 |
| `--module 5 --ecc medium` | 使用默认的 Compact 设置。 其他大小为 4 和 6 点。 其他校正级别为 `low` 和 `high`。 |
| `--parity-pages 2` | 添加两个恢复纸张。使用 0 来禁用恢复纸张。 |

CLI 读作 **PNG 或 TIFF 扫描**。 使用桌面应用程序直接导入 PDF。 为了在纸面上复制缺失的页面演示,打印 [parity-test.pdf](demo/parity-test.pdf) 的 1 和 3 页,并将扫描保存为 `scans/p1.png` 和 `scans/p3.png`。

```sh
./target/release/paperbak info scans/p1.png
./target/release/paperbak verify scans/p3.png scans/p1.png --original demo/julia.png
./target/release/paperbak decode scans/p3.png scans/p1.png -o restored/parity
```

`info` 读了一张纸张' s 页头. `verify` 比较解码字节而不写文件. `decode` 写到目录。 归档导出和回收拒绝覆盖已有文件。 注意处理从陌生来源找到的文件。

<a id="recover-with-python"></a>

## 使用 Python 恢复

下载 [paperbak_restore.py](recovery/paperbak_restore.py),从 PNG, TIFF 或 PDF 中收回 v1, Compact 和 Simple 归档,没有app或 Rust。 脚本在寄存器中单独提供。 0.1.3 安装机不包括。

为了在没有打印机的情况下尝试,在 macOS 或 Ubuntu 上从寄存器根运行这些命令,使用 Python 3.10 或以后的 `venv`。

这个例子使用 Python 3.12。 对于另一个支持的版本,用相应的解释命令取代 `python3.12`。 创造环境一次。 每个新终点站,从项目根运行 `source .venv/bin/activate` 路。

```sh
python3.12 -m venv .venv
source .venv/bin/activate
python -m pip install numpy 'Pillow>=9.1' pypdfium2 zstandard 'cryptography>=44'
python recovery/paperbak_restore.py -o restored/demo demo/parity-test.pdf
cmp demo/julia.png restored/demo/julia.png
```

若 `cmp` 没有输出且退出码为 0，说明全部 111,175 字节都一致。读取扫描件需要 NumPy 和 Pillow，读取 PDF 需要 pypdfium2，处理压缩归档需要 zstandard，处理加密归档需要支持 Argon2id 的 cryptography。脚本内置 BLAKE3 实现，因此 `blake3` 软件包可选。

如果您仅从此示例中找到 1 和 3 的纸张,请在下面替换你自己的扫描路径。 第 3 号纸张提供了第 2 号纸张的回收数据。

```sh
python recovery/paperbak_restore.py -o restored/scans scans/p1.png scans/p3.png
```

如果您只下载了脚本,请将 `recovery/paperbak_restore.py` 替换为其位置。 您可以通过一个文件夹, 而不是单个文件。 输入和输出默认为当前目录。 使用单独的空文件夹, 包含 `-o` 和可信任的输入。 PDF 渲染在单独的过程中运行,没有完整的 OS 沙盒。

每个归档需要至少一个可读标题。 如果无头的 Simple 页的号码是模糊的,请使用 `--page 2=unknown.png`。 纸张号码从 1 开始。 密码句的加密文件提示。 Simple 张单子不足可产生 [部分恢复文件](#incomplete-simple-archives) 张,退出状态 1 张。

## 手动读取简单模式的纸张

[Simple 演示](demo/simple.pdf) 编码为 [64 - 字节 UTF-8 文本文件](demo/пример.txt)。 每张纸上都附有英文和俄文说明。 您可以使用以下命令生成新副本。

```sh
./target/release/paperbak encode --mode simple --module 1.0mm demo/пример.txt -o manual.pdf
```

1. 从 DATA 区域的第 001 行开始。每八格代表一个字节。从左到右的权值为 128、64、32、16、8、4、2 和 1。将黑格对应的权值相加。
2. 第一组的第二格和第四格为黑色。 结果为 `01010000`,或 64 + 16 = 80,十六进制 `50`,字母 **P**。 下一组给出 `41`,字母 **A**。
3. 将每个字节写成两个十六进制位数,包括一个空组的 `00`。 左读右读,然后上下读。 右侧 XOR 组检查排位。 所有组（含校验字节）异或的结果应为零。不要将校验字节写入文件。
4. 第一行改为 `50 41 50 45 52 42 41 4B 20 53 49 4D 50 4C 45 0A`。 四行 16 字节完成这个例子。 保留原有的 UTF-8 字节。
5. 较大文件,按顺序改为 DATA 页。 跳过 Reed–Solomon 块和 PARITY 张床单。 停止在打印的文件长度。 把你的六重奏对变成文件,运行 `xxd -r -p bytes.hex > manual-copy.txt`。 将它的 BLAKE3 哈希与印刷值比较。

<a id="incomplete-simple-archives"></a>

### 不完整的简单模式归档

如果纸张上的两个标题副本都无法读取, PaperBak 在存档的其他地方至少需要一个有效的标题。 可以推断出一个缺失的位置。 对于模棱两可的情况,请在app中输入打印的页码,或者使用 `--page` 与 `decode`。

```sh
./target/release/paperbak decode p1.png p3.png --page 2=p2.png -o restored/set
```

如果恢复页无法覆盖缺失的数据, Simple 可以在报告错误的同时保存一个以 `.partial` 结尾的文件和匹配的 `.partial.json` 映射。 缺失的区域包含零,不确定的区域包含未经验证的字节。 总是将地图与文件一起保存。 地图先写。 如果在中断后仅保留一个地图,请在新目录中重试。 显示的大小是完整的原始长度。 Compact 只返回一个完整,经过核实的文件。

## 校准打印机和扫描仪

校准扫描仪的 `scans/calibration-4dots.png`, `scans/calibration-5dots.png` 和 `scans/calibration-6dots.png` 包含测试模式。 使用 `analyze` 来做这些纸张。 单表回收,使用 `scans/julia-5dots.png`。 这些Epson扫描是本地文件,被排除在寄存器之外。

在app中打开 **校准** 或运行以下命令。 第二命令对照一个参考图像检查分析器,而不打印任何东西。

```sh
./target/release/paperbak generate -o calibration
./target/release/paperbak analyze calibration/quick.png -o report/reference
```

打开生成的 `calibration/calibration.pdf`。 第 1 页比较了三个单元格大小。 第 2 页 – 4 测试 4, 5 和 6 点横跨整页。 从第 1 页和第 3 页开始。 分别扫描,并为每次运行使用新报告目录。 两种校准命令都拒绝覆盖现有的输出。

```sh
./target/release/paperbak analyze scans/calibration-5dots.png -o report/scan-01
```

- `report.json` 记录误差率,检测到的标记和误差计数为每 255 -字节代号. `max_errors` 是最差的计数. `margin` 是 16 减去该计数. `over_limit` 和 `over_limit_high` 的计数字分别超过 16 和 32 的误差。
- `markers.png` 显示检测到并缺失同步标记. `aligned.png` 显示对齐的灰色比例扫描. `errors.png` 标记错误的位点用黑色表示。

如果比值接近零,请尝试较大的单元格或更强的校正。 复诵满文试。 在工程的 s Epson L3210上, 5 个中度校正点在 600 dpi 上效果良好。 在选择更密集的设置前先检查自己的硬件。

## 开发与参考资料

```sh
cargo test --locked --release --workspace
cargo clippy --locked --release --workspace --all-targets -- -D warnings
```

[安保工作流程](.github/workflows/security.yml) 次检查 macOS 和 Ubuntu 建造和 RustSec 关于推车、拉车请求和每周时间表的咨询。 在当地运行 `cargo audit --deny warnings` 路,安装货物审计装置。

macOS 构建脚本默认为本地临时签名。 为分发,设置 `PAPERBAK_SIGN_IDENTITY` 为开发者 ID 应用程序身份。 剧本在帮助器和app上签名。 在Mac App Store外的发行也要求出版前有单独的公证步骤。

Ubuntu CI 建造本土Debian包,安装后在Xvfb和无头的Weston下发射 GUI 型。 安装后,用 `sudo apt install xvfb xauth xdotool weston desktop-file-utils dbus-x11 libgl1-mesa-dri` 和 `dbus-run-session -- ./scripts/test-ubuntu.sh` 复制这个。

需要本地 Epson 扫描的测试默认会跳过。 运行 `cargo test --locked --release --workspace -- --include-ignored` 在扫描可用时包含它们。 项目规格([English](paperbak-spec.en.md) - [Русский](paperbak-spec.md))列出了所需的文件。 v1 格式参考文献([English](FORMAT.en.md) ~ [Русский](FORMAT.md))包括布局和测试矢量。 Simple 页对西里尔文本使用 [Liberation Mono](crates/core/fonts/LICENSE_LIBERATION)。

### 翻译界面

源构建会使用您的系统语言偏好, 直到您手动选择语言为止。 未匹配到支持的语言时使用英语。 应用程序在构建时嵌入翻译。 修改界面语言会留下打印的纸张和 v1 格式不变。

要添加一种语言,请复制 [en.json](locales/en.json) 至 `locales/<code>.json` (例如 `nl.json`。 将 `locale.name` 设为该语言的本地名称。 翻译值,保存密钥和占位符,如 `{0}` 和 `{0:.2}` 等,完好无损。 你可以重新排序占位符。 例如,见 [ru.json](locales/ru.json),运行了 `cargo test --locked --release -p paperbak-gui`。 重建自动添加到选择器中的语言。

## 许可协议

PaperBak 是自由开放的源码。 源代码可参见 [MIT License](LICENSE)。

[归档格式规格](FORMAT.zh-CN.md) 号机车,包括其测试矢量,在 [CC0 1.0 Universal](LICENSE-CC0) 号机车下专门用于公有领域。 您可以使用它来构建和测试独立的解码器,而无需依赖 PaperBak 应用程序。

第三方部件保留自己的许可证。 捆绑的 Liberation Mono 字体在 [SIL Open Font License 1.1](crates/core/fonts/LICENSE_LIBERATION) 下分配。

[Noto Sans SC](crates/gui/fonts/OFL.txt) · SIL Open Font License 1.1

## 支持

PaperBak 是免费使用。 欢迎自愿捐款。

| 币种 | 网络 | 钱包地址 |
|---|---|---|
| Bitcoin (BTC) | Bitcoin | `bc1qylpg50j5aqmuw3vjst499ca6lar8kpgthae0dk` |
| Ether (ETH) | Ethereum | `0xa8900c012c3CB51b71C1A135a77d5A8e15999e6C` |
| Solana (SOL) | Solana | `6RCHo3tqCpa8aacL9ZRPC6JPxfSRPB13uDCdPknox2c1` |
| Toncoin (TON) | TON | `UQA5MRLYZUrgEo8Guc9hBZdLyaAqgE5bl4rMpXsiVEIxYAhj` |
