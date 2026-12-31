# PaperBak — Especificação do projeto v0.7

[English](paperbak-spec.en.md) · [Русский](paperbak-spec.md) · [Deutsch](paperbak-spec.de.md) · [Français](paperbak-spec.fr.md) · [Español](paperbak-spec.es.md) · Português (Brasil) · [Italiano](paperbak-spec.it.md) · [Polski](paperbak-spec.pl.md) · [Українська](paperbak-spec.uk.md) · [简体中文](paperbak-spec.zh-CN.md)

> Tradução automática. Em caso de dúvida, consulte a versão em inglês. [English](paperbak-spec.en.md)

PaperBak armazena um arquivo em um PDF de A4 folhas. Ele pode recuperar o arquivo de varreduras de folhas impressas. O aplicativo desktop para macOS e Ubuntu também aceita o original PaperBak PDF.

Este documento descreve o aplicativo 0.1.2 e CLI, além do decodificador autônomo Python. O formato do arquivo permanece **v1**. Veja o [especificação do formato](FORMAT.pt-BR.md) para regras exatas de codificação, coordenadas e vetores de teste, e o [README](README.pt-BR.md) para instruções de compilação e exemplos. As secções 13 – 14 abrangem testes pendentes e decisões futuras.

## 1. Objectivos e âmbito de aplicação

- A linha de comando e interfaces gráficas compartilham uma biblioteca central.
- Os dois modos são `protected` (padrão) e `simple`.
- Equipamento alvo é uma impressora monocromática comum e um scanner de mesa de consumo.
- A primeira versão exclui códigos de cores, captura de câmera de telefone e vários arquivos de entrada por trabalho. Coloque vários arquivos em um arquivo tar primeiro.

## 2. Modos

| | protected | simple |
|---|---|---|
| Compressão | zstd | Nenhum |
| Criptografia | Activado, a menos que esteja desactivado com `--no-encrypt` | Nenhum |
| Tamanho do módulo | 4, 5 ou 6 pontos em 600 dpi | 0.5 / 0.7 / 1.0 mm |
| Predefinição | 5 pontos (0.21 mm) | 1.0 mm |
| Disposição do Byte | Intercalados | Dados sequenciais |
| Recuperação manual | Não | Sim |

## 3. Disposição da folha comum

A área de impressão é 190 × 277 mm com 10 mm margens. Um módulo preto representa 1 e um módulo branco representa 0.

```text
[■]───── header (copy 1) ─────[□]   10 mm
│                               │
│           data area           │  257 mm
│                               │
[□]───── header (copy 2) ─────[□]   10 mm
```

- **Marcadores de canto** medida 7 × 7 mm. A parte superior esquerda é preta sólida. Os outros seguem a regra do marcador de sincronização na seção 15 com 1 mm células. Isso permite que o decodificador determine a orientação.
- **Cabeçalhos legíveis por máquina** sempre usar 0.5 mm módulos para que o decodificador pode lê-los antes de conhecer os parâmetros da folha. Uma coluna representa um byte com o bit mais significativo no topo. Cada uma das duas cópias mede 117 × 4 mm.
  - Uma cópia é válida se a sua CRC corresponder após Reed–Solomon (RS) correção. Rejeite a verificação se ambas as cópias forem válidas, mas diferirem.
  - Se nenhuma cópia for legível, obtenha campos comuns de outras folhas no arquivo. Isto requer um arquivo de várias folhas. Em `protected`, tente os valores do candidato `page_index` até RS ter sucesso, uma vez que a máscara depende do índice. Em `simple`, não há máscara. Infer o número apenas quando uma folha sem cabeçalho permanece e exatamente um número entre todas as D + R folhas está faltando. Caso contrário, digite o número impresso com `--page` ou o campo do número da folha no GUI. Só o último cheque `payload_hash` confirma tal folha.
- **Texto abaixo de cada cabeçalho** dá o nome do programa, versão de formato, arquivo ID, número de folha e contagem total de folha. Os números impressos começam em 1 e o campo de cabeçalho `page_index` começa em 0. Em `protected`, o nome do arquivo é omitido da impressão.

## 4. Cabeçalho da folha

Todos os inteiros multi-byte usam ordem de byte big-endian.

| Campo | Bytes | Designação das mercadorias |
|---|---|---|
| magic | 4 | `PBAK` |
| version | 1 | 1 |
| mode | 1 | 0 = simple, 1 = protected |
| flags | 1 | simple → 0 · protected → 0 (legacy), 1 (zstd), 3 (zstd + Criptografia) |
| module_id | 1 | 1 (reservado) · 2–4 → 4 / 5 / 6 pontos · 5–7 → 0.5 / 0.7 / 1.0 mm |
| ecc_parity | 1 | bytes de paridade por palavra de código |
| file_id | 16 | Identificador aleatório |
| page_index | 2 | Índice baseado em zero, com folhas de paridade após folhas de dados |
| data_pages | 2 | D |
| parity_pages | 2 | R |
| payload_len | 8 | Comprimento da carga útil |
| payload_hash | 32 | BLAKE3 da carga útil, incluindo a etiqueta para cifragem encriptada |
| page_hash | 16 | Primeiro 16 bytes do BLAKE3 digerir do bloco da folha (secção 5.2) |
| name_len | 1 | Apenas utilizado em simples, zero em protegido |
| name | 64 | UTF-8 acolchoado a zero. Em simples, truncar em um limite de caracteres para no máximo 64 bytes. Preservar extensões menores que 60 bytes, incluindo o ponto |
| salt | 16 | Argon2id |
| nonce | 24 | XChaCha20-Poly1305 |
| argon_m_kib | 4 | Memória |
| argon_t | 1 | Passagens |
| argon_p | 1 | Paralelismo |
| crc32 | 4 | Abrange todos os campos anteriores |

O cabeçalho contém 202 bytes mais 32 bytes de Reed–Solomon paridade, totalizando 234 bytes. Sem criptografia, os campos sal, nonce e Argon2 são zero.

## 5. Correção de erro

### 5.1. Dentro de uma folha

Reed–Solomon codificação sobre GF(2^8) usa palavras de código de no máximo 255 bytes. A opção `--ecc` seleciona o nível de correção.

| Nível | bytes de paridade | Erros de bytes correccionáveis por palavra de código |
|---|---|---|
| Baixa | 16 | 8 |
| meio (por omissão) | 32 | 16 (cerca de 6 %) |
| Alta | 64 | 32 (cerca de 12 %) |

### 5.2. Correção entre folhas

Reed–Solomon a codificação do apagamento utiliza D fichas de dados e R folhas de paridade, com D + R ≤ 255. Qualquer R folhas podem ser perdidas. Conjunto R com `--parity-pages R`. Por padrão R = 1 quando D ≥ 2 e 0 de outra forma. Pad a ficha de dados final com zeros. Para a capacidade da folha `C`, `D = max(1, ceil(payload_len / C))`. Até mesmo um arquivo vazio em `simple` tem uma folha de dados.

Compute `page_hash` sobre o bloco `C`-byte após codificação de folhas cruzadas, incluindo o preenchimento zero em folhas de dados, antes de adicionar paridade de folhas internas, intercalando ou mascarando. Aplicar a mesma regra nas folhas de paridade. Calcular `payload_hash` sem estofamento.

Tratar uma folha cuja `page_hash` falha como um apagamento. Use paridade ou uma nova varredura para recuperá-lo.

Um arquivo consiste em um único grupo. Para um dado R a carga útil máxima é `(255 − R) × C`. Com R = 1 e correção média, isto é cerca de 46.6 MB em 4 pontos, 29.8 MB em 5 pontos e 20.7 MB em 6 pontos. Em simples com R = 1 os limites são 512,064 bytes em 1.0 mm e 2,080,768 bytes em 0.5 mm. A compressão em protegido pode acomodar um arquivo original maior. As leituras de entrada são limitadas a 1 GiB em bytes protegidos e 2,088,960 em simples. PaperBak também verifica o limite D + R após a leitura.

## 6. Modo protegido

### 6.1. Oleoduto de codificação

```text
[name_len u16][name][size u64][blake3 32][file bytes]
  → zstd (level 19)
  → XChaCha20-Poly1305 (if encryption is enabled)
  → split into sheets and add parity sheets
  → within-sheet RS → interleaving → masking → raster
```

### 6.2. Criptografia

- Derive a chave com Argon2id versão 0x13 usando um sal 16-byte. Os padrões são m = 1 GiB, t = 3 e p = 4.
- XChaCha20-Poly1305 usa um nonce aleatório 24-byte.
- AAD compreende magia, versão, modo, bandeiras, file_id, salt, nonce e os parâmetros Argon2.
- Por padrão, gerar uma frase-passe 5-palavra da lista 7,776-palavra EFF (cerca de 64 bits). O arquivo não contém nenhuma cópia da frase- senha. A saída CLI pode permanecer em rolagem de terminal. O usuário re-entrou na frase-passe antes de PDF exportar. Selecione 5 a 32 palavras na GUI ou com `--words` na CLI.
- Os usuários podem fornecer sua própria senha. Normalize-o para Unicode NFC antes da derivação da chave. Avisar sobre senhas fracas.
- A etiqueta de autenticação 16-byte segue o texto cifrado e conta para `payload_len`.
- Use `zeroize` para limpar a senha, chave derivada e buffers de dados principais quando liberado. A eliminação completa de cópias detidas pelas bibliotecas, o OS e o terminal não podem ser garantidos. Os campos de senha descartam o histórico de desfazer e refazer.
- **Não é possível recuperar uma senha esquecida.**

Mantenha a senha separada da PDF e das folhas impressas. Qualquer pessoa com uma cópia de um arquivo não criptografado pode ler seu conteúdo.

### 6.3. Grade

- Use uma raster 1-bit em exatamente 600 dpi.
- Os marcadores de sincronização são quadrados concêntricos medindo 7 × 7 módulos em intervalos de 64 módulos. Alinhar os marcadores exteriores com as bordas da área.
- Preencha os módulos livres linha por linha, primeiro o bit mais significativo.
- **Interligação** coloca o byte `i` de `N = 255 × B` em `(i × s) mod N`. Escolha `s` como o primeiro coprime inteiro a N começando em `floor(N × 6180339887 / 10^10)`. Aqui `i = c × 255 + j` para o codeword `c` e byte `j`.
- **Mascaramento** aplica-se XOR com o fluxo BLAKE3 XOF gerado a partir de `file_id || page_index` para evitar grandes áreas uniformes.
- Preencha a área restante após `N` bytes com o mesmo fluxo.

### 6.4. Capacidade por folha de dados

| Módulo | baixo, KB | média, KB | alto, KB |
|---|---:|---:|---:|
| 4 pontos | 196.458 | 183.306 | 157.002 |
| 5 pontos | 125.714 | 117.298 | 100.466 |
| 6 pontos | 87.235 | 81.395 | 69.715 |

1 KB = 1000 bytes. A capacidade mede os bytes de carga útil. Em protegido, calcular D usando o comprimento real do recipiente comprimido mais 16 bytes quando criptografado. Em simples, use o tamanho do arquivo original. As folhas de recuperação aumentam a contagem da folha sem alterar a capacidade de cada folha de dados.

## 7. Modo Simple

### 7.1. Princípios

- A carga útil é o bytes do arquivo original sem um recipiente ou máscara.
- Cada folha exibe o nome do arquivo, comprimento e BLAKE3 digerir em texto usando uma fonte incorporada com suporte cirílico.
- Todos os elementos usam gráficos vetoriais.
- Sem máscara, as marcas de referência devem ser independentes dos dados. Balanças pretas sólidas em ambos os lados têm um tique em cada linha. Escalas de colunas marcam limites de byte na parte superior, inferior e a cada 32 linhas. Os quadrados de referência preto e branco fornecem amostras de contraste. As folhas permanecem legíveis mesmo que cada byte seja `0x00` ou `0xFF`.

### 7.2. Grade

- Um byte ocupa 8 módulos horizontais com o bit mais significativo à esquerda. Uma linha de guia fina percorre o meio da lacuna 1 - módulo entre bytes.
- A altura da linha é 1.5 módulos, com um divisor mais grosso a cada 8 linhas.
- Os números de linha decimais aparecem à esquerda.
- A coluna final contém o XOR de todos os bytes de dados na linha. É adicional às contagens de byte na tabela.
- As linhas de dados vêm primeiro, seguidas de um bloco Reed–Solomon separado.

RS palavras de código são grupos lógicos. Data byte `i` pertence à palavra `i mod B` e permanece no lugar no papel. Paridade byte `j` da palavra `c` ocupa posição `j × B + c` no bloco paridade. Utilizar `B = ceil(C / 223)`. Preencha posições não utilizadas (8 bytes a 0.7 mm) com zeros e inclua-as na linha XOR.

| Módulo | Bytes por linha | Linhas de dados | Linhas de paridade | Dados por folha |
|---|---|---|---|---|
| 1.0 mm | 16 | 126 | 20 | 2016 bytes |
| 0.7 mm | 24 | 182 | 27 | 4368 bytes |
| 0.5 mm | 32 | 256 | 37 | 8192 bytes |

Simple sempre usa correção de erro médio.

### 7.3. Leitura manual

Cada folha inclui instruções breves em russo e inglês.

> Cada linha contém bytes. Cada grupo de 8 células representa um byte. Preto significa 1 e branco significa 0. Da esquerda para a direita os pesos celulares são 128, 64, 32, 16, 8, 4, 2 e 1. Leia linhas de cima para baixo, bytes da esquerda para a direita e folhas em ordem numérica. Omitir o último grupo em cada linha, que verifica os outros grupos usando XOR. Saltar o bloco Reed–Solomon e folhas de paridade. Parar após o número de bytes mostrados no campo de comprimento do arquivo.

## 8. Rust descodificador

1. Converta a fonte para escala de cinza. Para PDFs, o GUI usa CoreGraphics em macOS e Poppler /Cairo em Ubuntu para processar cada página separadamente em memória em 4960 × 7016 pixels. Ele não escreve PNGs intermediários para o disco.
2. Normalize o contraste, determine a orientação a partir dos marcadores de canto e alinha a folha. Leia ambas as cópias de cabeçalho como descrito na seção 3.
3. Em locais protegidos, refinar marcadores de sincronização, interpolar offsets e determinar um limiar a partir da distribuição do brilho da amostra. Remova a máscara, reverta a permutação e corrija RS erros. Em simples, tiques de faixa em ambos os lados, ler bytes por linha, verificar o XOR e corrigir palavras de código lógicas RS.
4. Verifique os hashes de folhas. Aceite folhas de um único arquivo em qualquer ordem e conte duplicatas uma vez. Interromper a montagem se os parâmetros do arquivo estiverem em conflito. Sempre que possível, incluir folhas sem cabeçalho antes de recuperar blocos em falta de paridade.
5. Verificar enchimento zero e `payload_hash`. Em protegido, descriptografar e descomprimir o recipiente conforme necessário e verificar o nome do arquivo, comprimento e BLAKE3 digerir do arquivo. Em simples, o hash de carga útil já é o hash de arquivo.

Suportes protegidos apenas recuperação completa. Em simples, se um cabeçalho é conhecido, mas poucas folhas são legíveis, salvando tentativas de escrever dois arquivos e relatórios de recuperação incompleta. Antevisão e comparação com o original não criar esses arquivos.

- `<name>.partial` mantém o comprimento e deslocamentos originais, substituindo bytes perdidos por zeros.
- `<name>.partial.json` registros variam como `{offset, len, page, reason}`. A razão `missing_page` indica preenchimento zero. A razão `uncorrectable` indica um valor registrado, mas incerto.

### 8.1. Limites de entrada e salvaguardas

- Argon2id parâmetros devem satisfazer m ≤ 4 GiB, t ≤ 10 e p ≤ 16.
- A dimensão mais curta da varredura deve ser de pelo menos 2400 pixels. A área máxima é 200 megapixels. Um conjunto pode conter até 1000 fontes, contando cada PDF páginas separadamente.
- O GUI aceita PaperBak PDFs até 128 MiB cada com 1 a 255 páginas. Ele suporta criptografia de carga útil PaperBak, mas não pode abrir PDF documentos bloqueados por senha.
- Entre duplicatas com um válido `page_hash`, selecione a cópia com os bytes mais poucos corrigidos.
- O decodificador zstd lê um quadro com uma janela de no máximo 128 MiB, verifica o tamanho declarado e rejeita arquivos maiores que 1 GiB.
- Os nomes de arquivos de saída devem ser cadeias UTF-8 livres de caminho de 1 a 255 bytes. Rejeitar `.`, `..`, separadores de caminho, cólons e caracteres de controle. Simple aplica a regra de truncamento adicional na secção 4,
- PDF exportar, recuperar e calibrar escrever e sincronizar um arquivo temporário antes de publicá-lo sem substituir um caminho existente. Em macOS e Ubuntu, as permissões são restritas a 0600 para novos arquivos e 0700 para novos diretórios. Escreva o mapa primeiro para resultados parciais. Se interrompido com apenas o mapa presente, tente novamente em um novo diretório.
- Nomes ocultos, controles de texto bidirecionais invisíveis e terminações de arquivos ambíguos requerem um nome de substituição seguro antes de salvar. Use `decode --name FILE_NAME` no CLI ou na janela de renomear no GUI. Os cabeçalhos legados permanecem legíveis sob as regras originais.
- Um processo `paperbak-render` separado lida com PDFs de entrada. Cada documento tem um orçamento 120 - segundo CPU. E/S vezes fora após 20 segundos sem progresso. Em macOS o ajudante verifica periodicamente a memória residente e sai acima de 1 GiB. Em Linux o helper limita seu espaço de endereço para 1 GiB, desativa despejos de núcleo e define no_new_privs. Linux pré-visualizações de PDFs gerados usam o mesmo ajudante. Um processo separado não fornece isolamento completo OS.
- Paradas de descompressão automáticas em 128 MiB. Escolher explicitamente **Desbloquear / Abrir** permite descompressão até 1 GiB. Para arquivos criptografados, o GUI exibe Argon2id requisitos de memória antes da entrada da senha.

### 8.2. Decodificador Python independente

[paperbak_restore.py](recovery/paperbak_restore.py) recupera ambos os v1 perfis sem Rust, Cargo ou uma cópia instalada de PaperBak. Ver o [configuração e exemplos](README.pt-BR.md#recover-with-python) no README. Os limites do ponto 8.1 aplicam-se à aplicação do ponto Rust.

- O script aceita PNG, TIFF, PDF e entradas de diretório. Ele agrupa folhas por campos de cabeçalho compartilhados e mantém a duplicata verificada com as poucas correções.
- Para folhas protegidas, ele rastreia deslocamentos de contorno de células ao longo de linhas e colunas usando marcas de sincronização como âncoras. Para Simple, marca bytes pertencentes a palavras de código incorrigíveis.
- Cada arquivo requer pelo menos um cabeçalho legível. Para folhas protegidas com cabeçalhos faltando, o decodificador tenta índices usando a máscara e correção de erro. Para Simple, infere-se o número quando uma folha desconhecida e uma posição aberta permanecem. Caso contrário, fornecer `--page N=SCAN` para cada tal folha de um único arquivo. Os números começam em 1. O hash de carga completa confirma as missões provisórias.
- As varreduras podem conter até 200 megapixels com um lado mais curto de pelo menos 1,000 pixels. PDFs podem conter até 255 páginas. Um processo de PDFium separado torna as páginas em escala de cinza em 600 dpi até 40 megapixels. Cada invocação tem um intervalo de 35 segundos. Este processo não tem caixa de areia OS.
- Use um diretório de saída separado em um sistema de arquivos que suporta links rígidos. O script escreve e sincroniza um arquivo temporário antes de publicá-lo sem substituir um caminho existente. Novos arquivos têm modo `0600` em macOS e Linux. Para a saída completa, ele ignora arquivos idênticos e adiciona um sufixo numérico quando o conteúdo difere.
- O status de saída 0 significa que todos os arquivos reconhecidos foram recuperados. Entradas ilegíveis podem ser ignoradas. Quando Simple folhas são insuficientes, o roteiro escreve o mapa e os dados descritos na seção 8 e retorna 1. Arquivos protegidos não produzem saída parcial.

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

- `encode` aceita tamanhos de células `4`, `5` ou `6` em protegidos e `0.5mm`, `0.7mm` ou `1.0mm` em simples. Escolha 0 a 254 folhas de recuperação sujeitas a D + R ≤ 255. Simple suporta apenas correção média e saída não criptografada.
- `decode`, `info` e `verify` aceitam PNG e TIFF scans. O GUI suporta a importação PDF. Entrada de senha é interativa. A dica `--page` em `decode` usa uma numeração baseada.
- `info` lê um cabeçalho de uma única folha. Ele relata o comprimento da carga útil em protegido e também o nome do arquivo e tamanho original em simples. `verify` compara os bytes recuperados com o original sem salvar um arquivo.
- `generate` cria um conjunto de calibração em `calibration` por padrão. `analyze` processa uma única varredura de calibração e salva resultados em `report` por padrão. A forma longa de `-o` é `--output`.

## 10. Aplicativo de desktop para macOS e Ubuntu

Os builds de fonte oferecem dez idiomas em um dropdown. O seletor de idioma aparece abaixo de **Ajuda**. O aplicativo armazena a escolha em `~/Library/Application Support/PaperBak/language` em macOS. Em Linux usa `$XDG_CONFIG_HOME/paperbak/language` ou `~/.config/paperbak/language` por padrão. Todo o processamento é local. Leitura, compressão, criação PDF, processamento de página, recuperação e Argon2id executar em tarefas de fundo.

Na fonte atual constrói o GUI usa [JSON catálogos](locales/). Um código de idioma salvo tem prioridade. No primeiro lançamento o aplicativo verifica macOS preferências de idioma ou Linux variáveis de localização, tentando a tag exata primeiro e, em seguida, uma tag menos específica (por exemplo, `ru-RU` → `ru`). O inglês é o recuo.

A compilação incorpora os catálogos e rejeita chaves duplicadas ou desconhecidas, valores em branco e parâmetros de formatação incompatíveis. As cordas desaparecidas voltam para o inglês e falham no teste de completude da tradução em CI. A linguagem da interface não afeta as instruções impressas.

### 10.1. Salvar

Selecione um arquivo na janela, arraste-o para a janela em macOS ou X11, ou iniciar o aplicativo com `--input <FILE>`. **Compact** corresponde a protegido e **Simple** para simples. Antes da seleção de arquivos, o aplicativo mostra a capacidade da planilha em KB acima da visualização. Após o carregamento, ele mostra o tamanho original, tamanho arquivado, contagem total de folhas e desagregação em dados e folhas de recuperação. Se o nome for abreviado, o aplicativo mostra o nome impresso.

Mudar o tamanho da célula, nível de correção, contagem de folha de recuperação ou criptografia atualiza a estimativa. Selecione as folhas de recuperação automaticamente ou manualmente. PDF preparação está desactivada acima de 255 folhas. Por exemplo, com correção média, criptografia e recuperação automática, `demo/julia.png` leva uma folha em 5 pontos e duas folhas de dados mais uma folha de recuperação em 6 pontos.

A pré-visualização mostra um layout de amostra antes da preparação PDF. Com a criptografia ativada, **Preparar PDF** solicita confirmação da frase-passe. Uma vez preparado, o PDF pode ser visualizado, ampliado e salvo. A alteração de definições elimina o preparado PDF.

### 10.2. Restaurar

1. Adicione um ou mais arquivos usando o PDF e escaneador ou arrastar e soltar em macOS ou X11. Combine PDF, PNG e TIFF fontes do mesmo arquivo. Cada página PDF recebe sua própria linha mostrando sua posição no documento.
2. A lista mostra o número de arquivo s de cada planilha, o papel e a contagem ou erro de byte corrigidos. O resumo mostra o modo, a contagem de folhas utilizáveis distintas, contagem necessária e subsídio de recuperação. Remover linhas individuais ou limpar a lista. Em simples, um campo de número de folha está disponível para varreduras com cabeçalhos faltando.
3. O nome do ficheiro e o tamanho original aparecem abaixo da lista **antes da seleção da pasta**. Passar para ver um nome longo na íntegra. Para arquivos de pelo menos 1000 bytes, a contagem exata de bytes aparece ao lado de KB ou MB.
4. **Comparar com original…** verifica a igualdade byte-for-byte. **Restaurar em pasta…** prompts para um destino. O arquivo recuperado permanece fora do disco até esta ação.

| Modo | Quando o nome do ficheiro e o tamanho estiverem disponíveis |
|---|---|
| Simple | Assim que o cabeçalho é lido. Com as folhas em falta, o tamanho exibido é o comprimento completo do arquivo. Salvar pode produzir um resultado parcial, como descrito na seção 8. |
| Compact sem senha | Após montagem automática e verificação na memória, quando estão disponíveis folhas utilizáveis o suficiente. Se um cabeçalho for legível, mas poucas folhas forem utilizáveis, **Desbloquear / Abrir** inicia uma tentativa manual de montagem. |
| Compact com uma senha | Depois de inserir a frase-passe, escolhendo **Desbloquear / Abrir** e completando a verificação. Uma senha errada não revela nenhum campo. |

Em ambos os modos, o aplicativo salva e compara o arquivo verificado mantido na memória. Importar caches decodificados blocos. Para as folhas sem cabeçalho, o aplicativo verifica as leituras subsequentes contra o hash de imagem alinhado. Adicionando o mesmo caminho novamente substitui suas páginas anteriores. O cancelamento interrompe a fila após a tarefa atual. Cinco minutos de inatividade fecha diálogos de senha e limpa o resultado descriptografado. Alterar o conjunto de páginas, limpar a lista ou alternar as seções limpa tanto o resultado como a senha inserida.

### 10.3. Calibração e ajuda

**Calibração** cria um conjunto de quatro folhas e analisa uma única varredura PNG ou TIFF. A secção 13.1 descreve o conjunto e o relatório. **Ajuda** abrange a criação de arquivos, impressão, digitalização e leitura manual.

## 11. Impressão e digitalização

- Imprima exatamente em escala de 100 %.
- Desactivar a gravação do toner e o realce da imagem.
- Digitalize em escala de cinza em 600 dpi ou superior sem correções automáticas. Salve arquivos PNG ou TIFF.

## 12. Estrutura do projecto

```text
paperbak/
  crates/core/  # format, ECC, cryptography, rendering, recognition
  crates/cli/   # clap, rpassword
  crates/gui/   # eframe/egui
  recovery/paperbak_restore.py
```

O script [build-macos.sh](scripts/build-macos.sh) constrói um `dist/PaperBak.app` assinado localmente para macOS 13 ou mais tarde. Opcionalmente configure `PAPERBAK_SIGN_IDENTITY` para uma identidade do desenvolvedor ID. Notarização para distribuição é um passo separado. Construa o CLI separadamente com `cargo build --release -p paperbak`.

Em Ubuntu, [build-ubuntu.sh](scripts/build-ubuntu.sh) constrói um pacote Debian nativo AMD64 ou ARM64. Instala o CLI como `paperbak`, o GUI como `paperbak-gui`, um lançador de desktop e o PDF trabalhador abaixo de `/usr/lib/paperbak/`. A referência de formato offline é em `/usr/share/doc/paperbak/`. O GUI suporta X11 e Wayland, XDG diálogos de arquivos de portal e a área de transferência do sistema. Arrastar e soltar está disponível em X11 e macOS. Use o coletor de arquivos no nativo Wayland. Ver [Ubuntu instalação](README.pt-BR.md#install-on-ubuntu).

O núcleo gera PDFs e usa `image` para varreduras e `reed-solomon` para correção de folhas internas. [parity.rs](crates/core/src/parity.rs) implementa recuperação de folhas cruzadas. O GUI usa `rfd` para diálogos de arquivos e renderização PDF específica de plataforma. [Cargo.lock](Cargo.lock) pins versões de dependência.

## 13. Fases de desenvolvimento

| Etapa | Entregas |
|---|---|
| 1 | Gerador de folha de teste e analisador de varredura sem GUI, criptografia ou recipiente |
| 2 | Medidas de impressão, digitalização e erro |
| 3 | Seleção de geometria, marcadores e densidade |
| 4 | Definição do formato, RS, `FORMAT.md` e vetores de teste |
| 5 | Ciclo completo de codificação e recuperação |
| 6 | Folhas de criptografia e paridade |
| 7 | Simple modo e recuperação manual |
| 8 | CLI, calibração e GUI |
| 9 | Gravações seguras, proteção de senha, processo de importação PDF separado, testes de compatibilidade e CI |
| 10 | Ubuntu desktop e CLI, PDF worker, pacotes Debian e testes entre plataformas v1 |
| 11 | Formato v1 e guia de recuperação offline · [PDF/A-2b](docs/recovery/PaperBak-v1.pt-BR.pdf) · [Markdown](FORMAT.pt-BR.md) |

**Teste de validação em papel.** Imprima, escaneie e recupere um byte de arquivo 500 KB para byte. Esta corrida não está confirmada. O plano de teste também abrange dados aleatórios incompressíveis, um arquivo vazio, tudo- `0x00` e todos- `0xFF` entradas, danos de papel, varreduras duplicadas, uma senha errada e perda de qualquer folha quando `R ≥ 1`.

### 13.1. Conjunto de calibração

- Use a geometria na seção 15 e dados aleatórios reprodutíveis.
- A folha rápida repete amostras de todos os três tamanhos três vezes em locais diferentes. Três folhas completas cada teste de tamanho de um módulo.
- O relatório abrange os marcadores detectados, as taxas de erro de bits e bytes, os erros médios e máximos por palavra de código, as contagens de palavras que excedem os limiares médios (16) e elevados (32) e a margem de correcção média restante em relação ao máximo.
- As imagens de diagnóstico mostram marcadores detectados, a verificação alinhada e um mapa de erros.

O conjunto contém `calibration.pdf` e quatro PNGs de referência. A análise produz `report.json`, `markers.png`, `aligned.png` e `errors.png`.

### 13.2. Resultados verificados

- [Testes de recuperação · EN](RECOVERY-EXPERIMENTS.md) · Os quatro testes reproduziram os arquivos originais byte por byte. Três usaram digitalizações da Epson e um usou a imagem digital de um arquivo criptografado.
- Os testes de Epson L3210 utilizaram PNGs em escala de cinza a 600 dpi. Em folhas de calibração completas, o pior codeword tinha 26 bytes incorretos em 4 pontos, 7 em 5 pontos e 2 em 6 pontos. Essa série levou à escolha de 5 pontos e correção média. A primeira série de calibração teve uma escala efetiva de cerca de 92 %. Usar 100 % para novas impressões. Arquivos não usam mais o perfil 3-dot. O analisador ainda suporta folhas de calibração mais antigas.
- As varreduras produziram `julia.png` (111,175 bytes), incluindo a recuperação das folhas 1 e 3 com folha 2 faltando, e `пример.txt` (64 bytes) em simples. Ver [demo](demo/) para originais e PDFs.
- Testes automatizados cobrem o formato, recuperação de PDFs e PDF mistos e entradas de digitalização, estimativas de folha, exibição de nome de arquivo e tamanho, e senhas corretas e incorretas. Corre `cargo test --release --workspace` para a suite normal. Executar `cargo test --release --workspace -- --include-ignored` para incluir testes Epson quando `calibration-4dots.png`, `calibration-5dots.png`, `calibration-6dots.png`, `julia-5dots.png`, `p1.png`, `p3.png` e `simple.png` estão disponíveis localmente em `scans/`.
- Ubuntu 24.04 pacotes foram instalados e lançados com X11 e Wayland em ARM64 e emulados AMD64 contêineres. Ambos leram todas as três páginas da demo macOS PDF e recuperaram os arquivos originais das varreduras Epson. macOS recuperou `julia.png` das páginas 1 e 3 dos arquivos criados por ambos Linux builds. O teste completo criptografado de pré-visualização com uma alocação 1 GiB Argon2id foi executado apenas em macOS devido à memória limitada do Docker.
- O decodificador Python recuperou `julia.png` (111,175 bytes) da varredura Epson L3210 `julia-5dots.png` e separadamente de `p1.png` e `p3.png` sem folha 2. Recuperou `пример.txt` (64 bytes) de `simple.png`. Todos os resultados corresponderam ao byte original para byte.

## 14. Decisões em aberto

- Dividindo grandes arquivos em grupos independentes de folhas.
- Testando impressão duplex para mostrar. A impressão unilateral é atualmente recomendada.
- Um cartão de frase-passe para impressão separado continua a ser uma proposta.

## 15. Resumo das v1 definições de formato

Veja o [especificação completa](FORMAT.pt-BR.md) para vetores de teste. As seguintes fórmulas cobrem o modo protegido e os códigos de correção de erros compartilhados.

**GF(2^8)** utiliza polinômio `0x11D` e elemento primitivo `α = 2`.

**Folha interna e cabeçalho RS** utiliza codificação sistemática com gerador `∏(x − α^i)` para `i = 0..P−1`. Os dados precedem a paridade, primeiro o coeficiente de maior grau. O encurtamento omite zeros.

**Folha cruzada RS** usa uma matriz Cauchy. Calcular `parity[r] = Σ data[d] / ((D + r) ⊕ d)` byte by byte em GF(2^8).

**CRC32** utiliza CRC-32/ISO-HDLC.

**Raster protegido** dimensões são 4960 × 7016 pixels. A área de dados começa em (236, 472) com `W = 4488` e `H = 6070`. Para um módulo de `m` pixels, `gw = floor(W/m)` e `gh = floor(H/m)`.

**Marcadores de sincronização** use `K = ceil((gw−7)/64)` e `L = ceil((gh−7)/64)`. Cada marcador começa em `x = min(64k, gw−7)`, `y = min(64l, gh−7)` para `k = 0..K` e `l = 0..L`. A célula marcadora (dx, dy) é preta quando `max(|dx−3|, |dy−3|) ≠ 2`.

**Palavras de código protegidas** utilizar `M = (K+1)(L+1)`, `B = floor(floor((gw·gh − 49M)/8) / 255)`, `N = 255B` e `k = 255 − P`. Palavra `c` contém bytes de folha `[c·k, (c+1)·k)`.

**Mascaramento** utiliza o fluxo BLAKE3 XOF gerado a partir de `file_id (16 bytes) || page_index (u16 BE)`. Aplique-o em ordem de posição física após a saída. Encha bits de reposição após `N` bytes diretamente do mesmo fluxo.
