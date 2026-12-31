# PaperBak — Como fazer backup em papel e restaurar arquivos com um scanner

[English](README.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · Português (Brasil) · [Italiano](README.it.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [Baixar](#download)

O PaperBak é um programa gratuito e de código aberto para fazer backups offline no macOS e no Ubuntu. Ele codifica um arquivo como uma grade em preto e branco em um PDF. Imprima as páginas em papel A4 e digitalize as folhas a 600 dpi para recuperar o arquivo byte por byte.

![Impressão de julia.png em três folhas A4 e recuperação exata a partir de digitalizações a 600 dpi](docs/images/paperbak.png)

O aplicativo e a ferramenta de linha de comando usam o mesmo formato de backup v1. Você pode criar o backup em um sistema e restaurá-lo no outro.

> Tradução automática. Em caso de dúvida, consulte a versão em inglês. [English](README.md)

[PaperBak](paperbak-spec.pt-BR.md) · [FORMAT v1](FORMAT.pt-BR.md)

[Folhas de recuperação](#how-many-recovery-sheets-do-i-need) · [macOS](#install-on-macos) · [Ubuntu](#install-on-ubuntu) · [Testar a demonstração](#try-it-without-a-printer) · [Imprimir um backup](#make-and-test-a-paper-backup) · [Linha de comando](#command-line) · [Python](#recover-with-python)

<a id="download"></a>

## Baixar PaperBak 0.1.3

Baixe o instalador e checksum da mesma linha. Gravar ambos os ficheiros numa pasta. Você não precisa do Rust para instalar um pacote pré-compilado.

| Sistema | Instalador | Soma de verificação | Instalação |
|---|---|---|---|
| macOS 13+ · Apple Silicon | [PaperBak-0.1.3-macOS-arm64.dmg](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/PaperBak-0.1.3-macOS-arm64.dmg.sha256) | [macOS](#install-on-macos) |
| Ubuntu 24.04 · Intel / AMD (amd64) | [paperbak_0.1.3_amd64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_amd64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |
| Ubuntu 24.04 · ARM64 | [paperbak_0.1.3_arm64.deb](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb) | [SHA-256](https://github.com/ekomissarov/paperbak/releases/download/v0.1.3/paperbak_0.1.3_arm64.deb.sha256) | [Ubuntu](#install-on-ubuntu) |

[Notas de lançamento e todos os arquivos](https://github.com/ekomissarov/paperbak/releases/tag/v0.1.3)

O PaperBak 0.1.3 está disponível em dez idiomas. Escolha o seu abaixo de “Ajuda” na barra lateral.

| Criar uma cópia | Restaurar e verificar |
|:---:|:---:|
| [![PaperBak — 2 folhas de dados e 1 de recuperação](docs/images/screenshots/pt-br-save.webp)](docs/images/screenshots/pt-br-save.webp) | [![PaperBak — As folhas 1 e 3 bastam para uma cópia idêntica](docs/images/screenshots/pt-br-restore.webp)](docs/images/screenshots/pt-br-restore.webp) |
| 2 folhas de dados e 1 de recuperação | As folhas 1 e 3 bastam para uma cópia idêntica |

Você também pode abrir o [PDF de exemplo](demo/parity-test.pdf) diretamente no PaperBak.

## Quais arquivos vale a pena guardar em papel por muitos anos?

Guarde, por exemplo, uma cópia impressa do arquivo de configuração de um equipamento junto com o manual de manutenção. Ao digitalizar as folhas, você recupera o arquivo com o nome salvo no backup. Para notas curtas, o modo Simples também permite transcrever os dados à mão.

Teste a restauração a partir do papel e mantenha uma cópia digital separada. Se o aplicativo ficar indisponível, o [decodificador independente em Python](#recover-with-python) pode restaurar backups v1 a partir de digitalizações ou de um PDF do PaperBak.

> **O PaperBak foi projetado para que os dados durem mais que o programa.**
>
> Você pode recuperar os dados mesmo que o software original, o código-fonte e os desenvolvedores não estejam mais disponíveis.

Guarde o guia com as folhas. Você precisará de folhas legíveis em número suficiente, dos parâmetros do arquivo, de implementações dos algoritmos listados e da senha, se houver criptografia.

**Formato v1 e guia de recuperação offline** · [PDF/A-2b](docs/recovery/PaperBak-v1.pt-BR.pdf) · [Markdown](FORMAT.pt-BR.md) · [Testes de recuperação · EN](RECOVERY-EXPERIMENTS.md)

## Escolher um modo

| | Compacto (padrão) | Simples |
|---|---|---|
| Melhor para | Imagens, documentos e outros pequenos arquivos binários | Notas curtas ou dados que você pode precisar para transcrever à mão |
| Modo CLI | `protected` | `simple` |
| Compressão | zstd | Nenhum |
| Criptografia | Ligado por omissão, opcional | Nenhum. Qualquer pessoa com uma folha pode ler o nome e os dados. |
| Capacidade por defeito por ficha de dados | 117,298 bytes de dados de arquivo comprimido | 2,016 bytes de arquivo originais |
| Recuperação | PaperBak reconstrói e verifica todo o arquivo | PaperBak ou transcrição manual utilizando as instruções impressas |

<a id="how-many-recovery-sheets-do-i-need"></a>

## Quantas folhas de recuperação são necessárias?

**Adicione uma folha de recuperação para cada folha que você admite perder.** Com 10 folhas de dados e 2 folhas de recuperação, PaperBak pode restaurar o arquivo de **quaisquer 10 das 12 folhas**. Você pode perder duas folhas de dados, uma de cada tipo ou as duas de recuperação. Se perder três, as nove restantes não bastam para a recuperação completa.

Cada folha de recuperação combina informações de todas as folhas de dados. Em ambos Compact e Simple, **correção de erro** repara células danificadas dentro de uma folha. Se uma folha ainda é ilegível após a correção, conta como faltando. **Folhas de recuperação** Deixe PaperBak reconstruir dados faltando das folhas distintas e legíveis que permanecem. Analisar a mesma folha duas vezes ainda conta como uma folha.

Se o seu arquivo leva 10 folhas de dados, cada folha de recuperação adiciona 10 % para a tarefa de impressão.

| Lençóis que você pode perder | Folhas de recuperação a adicionar | Total de folhas | Papel extra |
|---|---:|---:|---:|
| Nenhum | 0 | 10 | 0% |
| Qualquer 1 | 1 | 11 | 10% |
| Qualquer 2 | 2 | 12 | 20% |
| Qualquer 3 | 3 | 13 | 30% |
| Qualquer 5 | 5 | 15 | 50% |

**Auto** não adiciona folhas de recuperação para uma única folha de dados e adiciona exatamente uma para conjuntos maiores. Ele usa uma contagem fixa, independentemente do tamanho do arquivo. Para o exemplo 10 + 2, selecione **2** manualmente ou passe `--parity-pages 2` na linha de comando. O arquivo deve caber em 255 folhas, incluindo folhas de recuperação.

<a id="install-on-macos"></a>

## Instalar em macOS

O DMG é apenas para Apple Silicon Macs. No Terminal, vá para a pasta que contém ambos os downloads e verifique a imagem de disco.

```sh
shasum -a 256 -c PaperBak-0.1.3-macOS-arm64.dmg.sha256
```

1. Se o check informa `OK`, abra o arquivo `.dmg`.
2. Arraste **PaperBak.app** para **Pedidos**.
3. Ejete a imagem de disco e inicie **PaperBak** de Aplicações.

A versão 0.1.3 é assinada localmente e não foi autenticada pela Apple. Se macOS não puder verificar o desenvolvedor e você confiar na fonte, vá para **Configurações do sistema → Privacidade e segurança** após a primeira tentativa de lançamento e selecione **Abrir de qualquer forma** para PaperBak. Ver [instruções da Apple](https://support.apple.com/en-us/102445).

### Compilar o aplicativo macOS a partir do código fonte

Crie o aplicativo a partir do código fonte em macOS 13 ou posterior. Você precisa do Apple' s Command Line Tools e um atual estável [Cadeia de ferramentas Rust](https://www.rust-lang.org/tools/install) com Cargo. Se as ferramentas da Apple estiverem faltando, execute `xcode-select --install` e termine o instalador primeiro.

```sh
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-macos.sh
open dist/PaperBak.app
```

O script constrói e assina localmente `dist/PaperBak.app`. Você pode arrastá-lo para Aplicações. A primeira compilação pode baixar dependências. Codificação e recuperação trabalho offline. Escolha o idioma de interface abaixo de **Ajuda** na barra lateral. A aplicação lembra-se da sua escolha.

<a id="install-on-ubuntu"></a>

## Instalar em Ubuntu

Executar o `dpkg --print-architecture` e corresponder o resultado (`amd64` ou `arm64`) ao [tabela de download](#download). Para outro lançamento Ubuntu, [compilar o pacote localmente](#build-the-ubuntu-package).

Abra um terminal na pasta contendo os arquivos `.deb` e `.sha256`. Estes comandos verificam o checksum e instalam e lançam PaperBak apenas se corresponder.

```sh
pkg="paperbak_0.1.3_$(dpkg --print-architecture).deb"
sha256sum -c "$pkg.sha256" && sudo apt install "./$pkg" && paperbak-gui
```

O pacote inclui o GUI, CLI, Poppler PDF helper e v1 formato de referência. Você também pode iniciar **PaperBak** no menu de aplicativos. O comando `paperbak` executa o CLI. Tanto X11 quanto Wayland usam o portal de escolha de arquivos de desktop. Em Wayland nativos, use **Escolher arquivo** ou **Adicionar PDF ou imagens**. Arrastar e soltar está disponível em X11 e macOS. A configuração da língua vive em `$XDG_CONFIG_HOME/paperbak/language`, com o padrão de `~/.config/paperbak/language`. Use **Ctrl+V** para colar uma senha. A referência de formato offline é em `/usr/share/doc/paperbak/`.

<a id="build-the-ubuntu-package"></a>

### Compilar o pacote Ubuntu

Instale uma corrente estável [Cadeia de ferramentas Rust](https://www.rust-lang.org/tools/install) com Cargo. Em Ubuntu Desktop, execute o seguinte em um terminal. Construa como seu usuário normal.

```sh
sudo apt update
sudo apt install git build-essential pkg-config python3 libpoppler-glib-dev libwayland-dev libxkbcommon-dev
git clone https://github.com/ekomissarov/paperbak.git
cd paperbak
./scripts/build-ubuntu.sh
sudo apt install "./dist/paperbak_0.1.3_$(dpkg --print-architecture).deb"
```

Para uso de desenvolvimento `cargo run --locked --release -p paperbak-gui`. O GUI precisa de um driver OpenGL/ EGL funcionando e um portal de desktop XDG com uma infraestrutura de escolha de arquivos. Permitir memória para o desktop, renderização PDF e varreduras, além da alocação padrão 1 GiB Argon2id para arquivos criptografados. O pacote instala seu helper abaixo de `/usr/lib/paperbak/`. Mantenha-o com o GUI para PDF importação e pré-visualização. Arquivos usam o mesmo formato v1 em ambas as plataformas.

<a id="try-it-without-a-printer"></a>

## Experimente sem uma impressora

O repositório inclui um [demo de três folhas](demo/parity-test.pdf) não criptografado contendo [julia.png](demo/julia.png). Duas folhas contêm dados e a terceira fornece recuperação.

1. Abra **Restaurar**, clique em **Adicionar PDF ou imagens** e selecione `demo/parity-test.pdf`. Cada página PDF aparece como uma linha separada.
2. Remova a linha para **Página 2** usando **×**. Isto deixa a folha de dados 1 e a folha de recuperação 3. O PDF no disco permanece intacto.
3. Verifique se o aplicativo identifica **julia.png** e relata um tamanho de **111,175 bytes**. Escolha **Comparar com original…** e selecione `demo/julia.png` para verificar cada byte sem salvar uma cópia.
4. Para manter o resultado, escolha **Restaurar em pasta…** e selecione uma pasta vazia.

Você também pode tentar o [Arquivo de uma única folha](demo/paperbak-test.pdf) ou o [Simple exemplo de texto](demo/simple.pdf). Directo PDF recuperação testa o arquivo. Para verificar sua impressora e scanner, repita o teste com folhas físicas.

<a id="make-and-test-a-paper-backup"></a>

## Fazer e testar um backup de papel

1. **Escolher arquivo.** Em **Salvar**, clique em **Escolher arquivo**. Para um primeiro teste, use `demo/julia.png`. O aplicativo mostra a capacidade por folha, as contagens de dados e folha de recuperação, e o total antes de exportar. Para vários arquivos, primeiro os empacote em um arquivo.
2. **Escolha as configurações.** Comece com Compact, 5 pontos e correção média. Com a imagem da amostra, isto leva uma folha. Em 6 pontos é preciso duas folhas de dados mais uma folha de recuperação automática. Células maiores são mais fáceis de digitalizar, mas possuem menos bytes.
3. **Prepare o PDF.** Clique em **Preparar PDF**, registre e confirme a frase-passe, reveja as páginas e clique em **Salvar PDF…**. Guardar a frase-passe separadamente das folhas. **Não é possível recuperar uma frase secreta perdida.**
4. **Imprima e digitalize.** Imprima um lado em A4 à escala 100 % e 600 dpi. Desligue o ajuste à página, a gravação de tinta e o realce da imagem. Analise cada página completa, incluindo todas as quatro marcas de canto, em escala de cinza 8-bit em 600 ou 1200 dpi. Economize um PNG ou TIFF por folha. Desactivar o corte automático e as correcções.
5. **Verifique a cópia em papel.** Em **Restaurar**, adicione apenas os exames para este teste, em qualquer ordem. Para um arquivo criptografado, digite a frase-passe e clique em **Desbloquear / Abrir**. Verifique o nome do arquivo e tamanho original, em seguida, use **Comparar com original…**. Uma comparação bem-sucedida confirma que as varreduras reproduzem os bytes originais.

Para recuperação posterior, o aplicativo desktop pode combinar varreduras e PDF páginas do mesmo arquivo. Conta com folhas duplicadas uma vez. A PaperBak PDF pode conter até 255 páginas e ser até 128 MiB. O aplicativo suporta criptografia própria PaperBak ' s, mas não pode abrir um PDF bloqueado com uma senha de documento separada. Escolha **Cancelar** durante a importação para parar após a tarefa atual. As folhas já verificadas permanecem disponíveis.

### Cuidados na restauração

- O aplicativo desktop mantém blocos de página decodificados na memória. A gravação de um ficheiro verificado usa os mesmos bytes que previu. Para substituir uma varredura, adicione seu caminho novamente. Páginas sem cabeça são verificadas com a imagem original alinhada antes de serem reutilizadas.
- Os campos de senha descartam o histórico de desfazer e refazer. O aplicativo limpa diálogos de senha e desbloqueia resultados criptografados após cinco minutos de inatividade. Deixar a Restauração também limpa o resultado desbloqueado. Mantenha a frase-passe separada.
- Paradas de descompressão automáticas em 128 MiB. Para continuar com um arquivo maior, clique em **Desbloquear / Abrir**. O limite de saída total é 1 GiB. Verifique o requisito de memória Argon2 antes de abrir um arquivo criptografado.
- PDFs importados são renderizados por um processo local separado com um 120-segundo CPU orçamento por documento, um 20-segundo soquete inatividade tempoout e um 1 GiB limite de memória (registro de memória residente em macOS, endereço limite de espaço em Linux). Isso limita falhas, mas não fornece uma caixa de areia OS. Mantenha suas OS e PDF bibliotecas atualizadas. Uma verificação de byte bem- sucedida não estabelece quem criou um arquivo.
- Em macOS e Ubuntu novos arquivos de saída são somente proprietário (0600), e diretórios de saída recém-criados são privados (0700). Os diretórios existentes mantêm suas permissões. Os arquivos de saída são publicados apenas após uma gravação e sincronização bem-sucedidas, sem substituir os arquivos existentes.
- O aplicativo solicita um novo nome se um nome armazenado for oculto ou ambíguo. O CLI aceita um único nome de arquivo visível, por exemplo `./target/release/paperbak decode scans/p1.png scans/p3.png -o restored/copy --name recovered.png`. O conteúdo do arquivo e o formato do arquivo permanecem inalterados.

### Capacidade e limites

Compact capacidade depende do tamanho da célula e da quantidade de correção de erro. Cada valor abaixo é o número de bytes de carga útil em uma ficha de dados A4 em 600 dpi.

| Tamanho da célula | Baixa | Média | Alta |
|---|---:|---:|---:|
| 4 pontos | 196,458 | 183,306 | 157,002 |
| 5 pontos | 125,714 | **117,298** | 100,466 |
| 6 pontos | 87,235 | 81,395 | 69,715 |

O aplicativo usa KB decimal (1,000 bytes). Compact conta o arquivo comprimido e metadados, além de uma etiqueta de autenticação de 16-byte quando criptografada. Os arquivos já compactados podem crescer ligeiramente. O limite de entrada é 1 GiB, mas o arquivo processado ainda tem que caber dentro de 255 folhas, incluindo folhas de recuperação. A criptografia usa XChaCha20-Poly1305 com Argon2id, que usa 1 GiB de memória por padrão.

Simple usa correção média e armazena bytes em sua ordem original. Os nomes dos ficheiros mais longos do que 64 UTF-8 bytes são abreviados. O aplicativo mostra o nome que aparecerá no papel.

| Tamanho da célula | bytes de dados por linha | Bytes por folha |
|---|---:|---:|
| 1.0 mm (por omissão) | 16 | 2,016 |
| 0.7 mm | 24 | 4,368 |
| 0.5 mm | 32 | 8,192 |

<a id="command-line"></a>

## Linha de comando

O pacote Ubuntu inclui `paperbak`. Se você o instalou, pule o comando Cargo e substitua `./target/release/paperbak` por `paperbak` em todos os exemplos. Para uma compilação de código-fonte, execute estes comandos a partir da raiz do repositório.

```sh
cargo build --locked --release -p paperbak
./target/release/paperbak --help
./target/release/paperbak encode demo/julia.png -o sample.pdf
```

O comando padrão exibe cinco palavras aleatórias do pacote [Lista de palavras EFF](https://www.eff.org/files/2016/07/18/eff_large_wordlist.txt) e pede que você as repita. Em terminais compatíveis, o CLI usa a tela alternativa. O registro de terminal e a captura de tela ainda podem gravar a frase. Os prompts de senha requerem um terminal interativo.

| Opção | Efeito |
|---|---|
| `--words 7` | Gere uma frase-passe de sete palavras. O intervalo permitido é 5 – 32. |
| `--own-password` | Pede a tua própria senha duas vezes. |
| `--no-encrypt` | Mantenha a compressão, mas deixe qualquer um com o arquivo lê-lo. |
| `--module 5 --ecc medium` | Use as configurações padrão Compact. Outros tamanhos são 4 e 6 pontos. Outros níveis de correção são `low` e `high`. |
| `--parity-pages 2` | Adicione duas folhas de recuperação. Use 0 para desativar as folhas de recuperação. |

O CLI lê **PNG ou TIFF scans**. Use o aplicativo de desktop para importação direta PDF. Para reproduzir o demo de página em falta no papel, imprimir as páginas 1 e 3 de [parity-test.pdf](demo/parity-test.pdf) e salvar os exames como `scans/p1.png` e `scans/p3.png`.

```sh
./target/release/paperbak info scans/p1.png
./target/release/paperbak verify scans/p3.png scans/p1.png --original demo/julia.png
./target/release/paperbak decode scans/p3.png scans/p1.png -o restored/parity
```

`info` lê uma folha ' s cabeçalho. `verify` compara os bytes decodificados sem escrever um arquivo. `decode` escreve para um diretório. Arquivo exportação e recuperação se recusam a substituir arquivos existentes. Trate arquivos recuperados de fontes desconhecidas com cuidado.

<a id="recover-with-python"></a>

## Recuperação com Python

Baixar [paperbak_restore.py](recovery/paperbak_restore.py) para recuperar v1 Compact e Simple arquivos de PNG, TIFF ou PDF sem o aplicativo ou Rust. O script está disponível separadamente no repositório. Os 0.1.3 instaladores não o incluem.

Para experimentá-lo sem uma impressora, execute esses comandos a partir da raiz do repositório em macOS ou Ubuntu com Python 3.10 ou posterior e `venv`.

Este exemplo utiliza Python 3.12. Para outra versão suportada, substitua `python3.12` pelo comando correspondente do intérprete. Crie o ambiente uma vez. Em cada novo terminal, execute `source .venv/bin/activate` do root do projeto.

```sh
python3.12 -m venv .venv
source .venv/bin/activate
python -m pip install numpy 'Pillow>=9.1' pypdfium2 zstandard 'cryptography>=44'
python recovery/paperbak_restore.py -o restored/demo demo/parity-test.pdf
cmp demo/julia.png restored/demo/julia.png
```

Se `cmp` terminar sem mensagens com o código 0, todos os 111,175 bytes coincidem. As digitalizações exigem NumPy e Pillow, os PDFs exigem pypdfium2, os pacotes compactados precisam de zstandard e os criptografados, de cryptography com suporte a Argon2id. O script inclui BLAKE3, por isso o pacote `blake3` é opcional.

Se você tem apenas folhas 1 e 3 a partir deste exemplo, substitua seus próprios caminhos de varredura abaixo. A folha 3 fornece os dados de recuperação da folha 2.

```sh
python recovery/paperbak_restore.py -o restored/scans scans/p1.png scans/p3.png
```

Se você baixou apenas o script, substitua `recovery/paperbak_restore.py` por sua localização. Você pode passar uma pasta em vez de arquivos individuais. Entrada e saída padrão para o diretório atual. Use uma pasta vazia separada com `-o` e entradas confiáveis. A renderização PDF é executada em um processo separado sem uma caixa de areia OS completa.

Cada arquivo precisa de pelo menos um cabeçalho legível. Se o número de uma folha sem cabeçalho Simple é ambíguo, use `--page 2=unknown.png`. Os números das folhas começam em 1. Um prompt de arquivos criptografados para a frase- senha. Insuficientes Simple folhas podem produzir [ficheiros de recuperação parcial](#incomplete-simple-archives) e status de saída 1.

## Leia uma folha Simple à mão

O [Demos Simple](demo/simple.pdf) codifica um [Arquivo de texto 64-byte UTF-8](demo/пример.txt). Cada folha carrega instruções em inglês e russo. Você pode gerar uma cópia nova com o seguinte comando.

```sh
./target/release/paperbak encode --mode simple --module 1.0mm demo/пример.txt -o manual.pdf
```

1. Comece na linha 001 do bloco DATA. Cada grupo de oito células representa um byte. Da esquerda para a direita os pesos são 128, 64, 32, 16, 8, 4, 2 e 1. Adicione os pesos das células pretas.
2. No primeiro grupo, as células dois e quatro são pretas. O resultado é `01010000`, ou 64 + 16 = 80, hexadecimal `50`, a letra **P**. O próximo grupo dá `41`, a letra **A**.
3. Escreva cada byte como dois dígitos hex, incluindo `00` para um grupo vazio. Leia da esquerda para a direita, depois de cima para baixo. O grupo XOR mais à direita verifica a linha. XOR de todos os grupos, incluindo o bytes de verificação, devem dar zero. Deixe o bytes de cheque fora do arquivo.
4. A primeira linha deve ler-se `50 41 50 45 52 42 41 4B 20 53 49 4D 50 4C 45 0A`. Quatro linhas de 16 bytes completam este exemplo. Preservar os UTF-8 bytes originais.
5. Para arquivos maiores, leia DATA folhas em ordem. Saltar os Reed–Solomon blocos e PARITY folhas. Pare no tamanho do arquivo impresso. Para transformar seus pares de feitiços em um arquivo, execute `xxd -r -p bytes.hex > manual-copy.txt`. Compare seu hash BLAKE3 com o valor impresso.

<a id="incomplete-simple-archives"></a>

### Arquivos Simple incompletos

Se ambas as cópias de cabeçalho em uma planilha são ilegíveis, PaperBak precisa de pelo menos um cabeçalho válido em outro lugar no arquivo. Pode inferir uma única posição em falta. Para casos ambíguos, digite o número da página impressa no aplicativo ou use `--page` com `decode`.

```sh
./target/release/paperbak decode p1.png p3.png --page 2=p2.png -o restored/set
```

Se as folhas de recuperação não podem cobrir os dados em falta, Simple pode salvar um arquivo que termina em `.partial` e um mapa `.partial.json` correspondente enquanto relata um erro. Os intervalos em falta contêm zeros e os intervalos incertos contêm bytes não verificados. Mantenha sempre o mapa com o arquivo. O mapa é escrito primeiro. Se apenas um mapa permanecer após uma interrupção, tente novamente em um novo diretório. O tamanho exibido é o comprimento original completo. Compact só devolve um ficheiro completo e verificado.

## Calibrar sua impressora e scanner

Os exames de calibração `scans/calibration-4dots.png`, `scans/calibration-5dots.png` e `scans/calibration-6dots.png` contêm padrões de teste. Use `analyze` para estas folhas. Para recuperação de uma única folha, use `scans/julia-5dots.png`. Estas varreduras Epson são arquivos locais excluídos do repositório.

Abra **Calibração** no aplicativo ou execute os seguintes comandos. O segundo comando verifica o analisador contra uma imagem de referência sem imprimir nada.

```sh
./target/release/paperbak generate -o calibration
./target/release/paperbak analyze calibration/quick.png -o report/reference
```

Abra o `calibration/calibration.pdf` gerado. Página 1 compara três tamanhos de células. Páginas 2 – 4 teste 4, 5 e 6 pontos através de uma página inteira. Comece com as páginas 1 e 3. Analise cada um separadamente e use um diretório de relatório novo para cada execução. Ambos os comandos de calibração se recusam a sobrescrever saídas existentes.

```sh
./target/release/paperbak analyze scans/calibration-5dots.png -o report/scan-01
```

- `report.json` registra taxas de erro, marcadores detectados e contagens de erro por 255-byte codeword. `max_errors` é a pior contagem. `margin` é 16 menos essa contagem. `over_limit` e `over_limit_high` contam palavras superiores a 16 e 32 erros, respectivamente.
- `markers.png` mostra marcas de sincronização detectadas e ausentes. `aligned.png` mostra a varredura em escala de cinza alinhada. `errors.png` marca bits incorretos em preto.

Se a margem estiver próxima de zero, tente células maiores ou uma correção mais forte. Repita o teste de página inteira. No projeto s Epson L3210, 5 pontos com correção média funcionaram bem em 600 dpi. Verifique seu próprio hardware antes de escolher uma configuração mais densa.

## Desenvolvimento e referências

```sh
cargo test --locked --release --workspace
cargo clippy --locked --release --workspace --all-targets -- -D warnings
```

O [fluxo de trabalho de segurança](.github/workflows/security.yml) verifica macOS e Ubuntu builds e avisos RustSec em pushes, push requests e um cronograma semanal. Execute `cargo audit --deny warnings` localmente com a auditoria de carga instalada.

O script de compilação macOS é padrão para assinatura ad hoc local. Para distribuição, configure `PAPERBAK_SIGN_IDENTITY` para uma identidade do Developer ID Application. O script assina o ajudante e o aplicativo. A distribuição fora do Mac App Store também requer uma etapa de notarização separada antes da publicação.

Ubuntu CI constrói pacotes Debian nativos, os instala e lança o GUI sob Xvfb e Weston sem cabeça. Após a instalação do pacote, reproduza-o com `sudo apt install xvfb xauth xdotool weston desktop-file-utils dbus-x11 libgl1-mesa-dri` e `dbus-run-session -- ./scripts/test-ubuntu.sh`.

Testes que requerem varreduras locais de Epson são ignorados por padrão. Executar `cargo test --locked --release --workspace -- --include-ignored` para incluí-los quando as varreduras estão disponíveis. A especificação do projeto ([English](paperbak-spec.en.md) · [Русский](paperbak-spec.md)) lista os arquivos necessários. O formato v1 de referência ([English](FORMAT.en.md) · [Русский](FORMAT.md)) inclui o layout e os vetores de teste. Simple folhas usam [Liberation Mono](crates/core/fonts/LICENSE_LIBERATION) para o texto cirílico.

### Traduzindo a interface

Uma compilação de código usa suas preferências de idioma do sistema até que você escolha um idioma manualmente. O inglês é o recuo. O aplicativo incorpora traduções em tempo de compilação. A alteração da linguagem da interface deixa as folhas impressas e o formato v1 inalterado.

Para adicionar uma língua, copie [en.json](locales/en.json) a `locales/<code>.json` (por exemplo, `nl.json`). Em `locale.name`, escreva o nome do idioma na própria língua. Traduza os valores, mantendo chaves e placeholders como `{0}` e `{0:.2}` intactos. Você pode reordenar placeholders. Ver [ru.json](locales/ru.json), por exemplo, e executar `cargo test --locked --release -p paperbak-gui`. A reconstrução adiciona o idioma ao seletor automaticamente.

## Licenças

PaperBak é livre e de código aberto. O código fonte está disponível sob o [MIT License](LICENSE).

O [especificação do formato do arquivo](FORMAT.pt-BR.md), incluindo seus vetores de teste, é dedicado ao domínio público sob [CC0 1.0 Universal](LICENSE-CC0). Você pode usá-lo para construir e testar um decodificador independente sem depender do aplicativo PaperBak.

Componentes de terceiros mantêm suas próprias licenças. A fonte empacotada Liberation Mono é distribuída sob o [SIL Open Font License 1.1](crates/core/fonts/LICENSE_LIBERATION).

[Noto Sans SC](crates/gui/fonts/OFL.txt) · SIL Open Font License 1.1

## Suporte

PaperBak é livre de usar. Doações voluntárias são bem-vindas.

| Criptomoeda | Rede | Endereço da carteira |
|---|---|---|
| Bitcoin (BTC) | Bitcoin | `bc1qylpg50j5aqmuw3vjst499ca6lar8kpgthae0dk` |
| Ether (ETH) | Ethereum | `0xa8900c012c3CB51b71C1A135a77d5A8e15999e6C` |
| Solana (SOL) | Solana | `6RCHo3tqCpa8aacL9ZRPC6JPxfSRPB13uDCdPknox2c1` |
| Toncoin (TON) | TON | `UQA5MRLYZUrgEo8Guc9hBZdLyaAqgE5bl4rMpXsiVEIxYAhj` |
