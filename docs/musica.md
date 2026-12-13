# Música — o primeiro app de imagem que não é interface

O `app/device/musica/` é o app que faltava para a aba de apps do launcher ter o que
mostrar. Até ele, os sete apps do `apps.json` eram `host` (rodam no PC) ou
**tema** do launcher (`role: shell` / prefixo `launcher-*`), e o catálogo do
aparelho saía **vazio por construção** — correto pelas regras, e visível como
"Nenhum jogo instalado." na tela.

Medido em 15/11/2026:

```bash
$ node scripts/gerar-catalogo.mjs --lista
entram no catálogo (1):
  musica                   /opt/giochi/apps/musica/bin/giochi-musica
```

## 1. O que ele é

Um tocador de música sobre a **GIOCHI-ENGINE** (o crate 2D do
`GIOCHI-ENGINE-3D`, versão **0.5.6** — do crates.io desde 13/12/2026), com:

| Peça | Como |
| --- | --- |
| biblioteca | lê uma pasta (`/user/musica` no aparelho, `~/Música` no PC), aceita `wav, ogg, flac, mp3, mod, xm, it, s3m` |
| ordem | **natural**: `Faixa 2` antes de `Faixa 10` |
| capas | **geradas** do nome do arquivo (FNV-1a → matiz), sem PNG no pacote |
| navegação | carrossel com volta nas duas pontas, foco com borda, selo da faixa que está no mixer |
| transporte | tocar/pausar, próxima, anterior, parar, volume em passos de 5 |
| entrada | evdev (o mesmo leitor e o mesmo mapa de botões do launcher) + teclado |
| tela vazia | diz **o motivo** e o caminho procurado |

A referência do app de exemplo que originou o pedido está no histórico da
conversa: ele misturava desenho, leitura de gamepad e áudio num `update` só, não
tinha pausa, não tinha volume, não dava a volta no carrossel e morria no primeiro
asset ausente. O que mudou, peça por peça, está no README do app.

## 2. As três camadas, e por que separadas

| Camada | Onde | Sabe o quê | Testes |
| --- | --- | --- | --- |
| decisão | `app/device/musica/crates/core` | ordem, foco, o que tocar, layout, rotação | **120**, sem SDL |
| desenho | `src/pintor.rs`, `src/tela.rs` | pixels, glifos, texturas | — |
| mundo | `src/audio.rs`, `src/entrada.rs` | mixer e `/dev/input` | 40 (junto do resto do binário) |

`crates/core` **não tem nenhuma dependência** e roda em qualquer runner. O
binário depende da engine (do **crates.io** desde 13/12/2026) e do SDL2 — que o
`libsdl2-dev` fornece —, então desde aquela data o CI também compila e testa o
binário (job `musica-build`). Antes, a dependência era `path` para o
repositório irmão e só o núcleo rodava no CI. A mesma divisão do
`giochi-launcher-core`, pelo mesmo motivo.

O reducer devolve um `Efeito` (`Tocar(i)`, `Pausar`, `Retomar`, `Parar`,
`Volume(n)`, `Recarregar`, `Sair`) em vez de agir: assim "apertar A na faixa em
foco troca de música" é testável sem placa de som.

## 3. O que reusa, e o que não reusa

| Peça | Origem | Por quê |
| --- | --- | --- |
| `theme.rs` | `app/device/launcher/crates/ui-sdl` — **o mesmo arquivo**, `#[path]` | uma paleta só no sistema; uma segunda divergiria na primeira correção |
| `icons.rs` | idem | o traço de 2 px é o que dá a espessura; copiar coordenadas sem o traço produz dois pesos de linha |
| `input_evdev.rs` | idem | o mapa é **do aparelho**; um segundo arquivo apontaria para outro botão |
| `Mapper` | `giochi-launcher-core` | borda e repetição com a curva medida (230 ms / 100 ms) |
| pintor | **novo** | ver abaixo |

O pintor **não** foi reusado do `launcher-teste` (o banco de prova da engine,
removido em 02/12/2026), que tinha um pronto: aquele app existia para ser
alterado por experimento, e um app de produção que dependesse dele herdaria cada
experimento. O pintor daqui é a única peça que não podia ser compartilhada sem
inverter a direção da dependência.

Três ícones novos entraram em `icons.rs` (`nota`, `pause`, `anterior`,
`proximo`) porque o glifo pertence à tabela compartilhada, não ao app.

## 3.5 A capa que o arquivo traz — feito em 02/12/2026

Até aqui a capa era **gerada do nome** (`capa::capa_de` + `arte::pintar`): mesma
cor para a mesma faixa, sempre. O comentário original dizia que ler a capa
embutida "exigiria um decodificador de metadados por formato" — e isso era
verdade pela metade. **Achar** a imagem é um parser pequeno; o que exige
biblioteca é **decodificar** JPEG/PNG.

A divisão ficou assim, e é a mesma do resto do app:

| peça | onde | o que faz |
| --- | --- | --- |
| achar os bytes | `crates/core/src/capa_embutida.rs` | ID3v2.2 `PIC`, ID3v2.3/2.4 `APIC`, FLAC `PICTURE` (RFC 9639 §8.8) e Ogg `METADATA_BLOCK_PICTURE`. **Sem dependência**, testável no CI sem SDL |
| decodificar | `src/arte.rs` → `SDL2_image` | JPEG/PNG → RGBA, e reduz para 96×96 por média de blocos |
| desenhar | `src/tela.rs` | capa embutida se houver; senão a gerada do nome |

**Por que reduzir no CPU:** uma capa de 1000×1000 é 4 MB de VRAM por textura, e o
cache guarda **16** — 64 MB num aparelho de 1 GB. Reduzida a 96×96 são 36 KB, o
mesmo orçamento de antes, agora com a imagem certa.

### O que foi verificado, e como

Dois arquivos construídos à mão (PNG 64×64 na cor `200,40,90`, dentro de um FLAC
e de um MP3 com ID3v2.3):

```text
$ ./giochi-musica --pasta /tmp/musicacapa --tamanho 640x480 --dump-frame q.bmp
$ # o quadro tem 50176 pixels exatamente nessa cor, num retângulo de 224x224
```

Depois disso, a prova que faltava: **um escritor de fora**. Os quatro contêineres
foram gravados pelo [`mutagen`](https://mutagen.readthedocs.io/) 1.47.0 — que não
conhece este código — e lidos de volta pelo app:

| arquivo | como nasceu | resultado |
| --- | --- | --- |
| `v3.mp3` | mutagen, ID3v2.3 + `APIC` | `image/png`, 74 B, 8×8 |
| `v4.mp3` | mutagen, ID3v2.4 + `APIC` (tamanho **syncsafe**) | idem |
| `teste.flac` | mutagen + bloco `PICTURE` num FLAC real | idem |
| `teste.ogg` | mutagen + `metadata_block_picture` numa `.ogg` **real** (um som do PortMaster) | idem |

O Ogg foi o que rendeu: **o nome do campo é comparado sem diferenciar
maiúsculas**, porque o mutagen grava `metadata_block_picture` em minúsculas e a
especificação Vorbis diz que o nome não diferencia caixa. Com comparação exata, a
capa de **todo** arquivo escrito por ele nunca apareceria — e o teste não pegava,
porque a chave em maiúsculas era a minha: o parser concordava consigo mesmo.

No aparelho (R35S) o mesmo Ogg dá **os mesmos 50176 pixels**, no mesmo retângulo
224×224 em (208,159) — o caminho `SDL2_image` do console decodifica igual ao do
PC.

**Limite declarado:** o app lê os primeiros **256 KiB** do arquivo. Uma capa
maior que ~190 KB em Ogg (base64 cresce 4/3) não cabe nessa janela e simplesmente
não aparece — sem erro, caindo na capa do nome. É deliberado: ler 500 MB de música
num cartão SD para achar uma imagem é o custo que trava a abertura. Capas de
30–100 KB, que é o caso comum, cabem com folga.

Sem capa embutida, o log diz `capa: nenhum arquivo trouxe imagem embutida; usando
a gerada do nome` e o quadro cai na capa do nome (0 pixels naquela cor). **A
mensagem existe para "a capa não aparece" dizer em qual dos dois caminhos o app
está** — sem ela, os dois casos são o mesmo sintoma.

O que **não** é lido, e por quê: `GEOB` (é objeto, não capa) e `TXXX` com
`Cover Art (Front)` (convenção de alguns escritores, não especificação).

## 4. O que foi medido

| Medida | Resultado | Como |
| --- | --- | --- |
| núcleo | **120 testes** | `cargo test` em `crates/core` |
| binário | **38 testes** | `cd app/device/musica && cargo test` |
| quadro 640×480 PC × R35S | **100,00% idênticos** | `--demo --sem-som --dump-frame`, comparação pixel a pixel |
| retrato × paisagem | **99,96%** (o `verificar-musica.mjs` mede **99,97%**) | 720×1280 des-rotacionado contra 1280×720 |
| determinismo | 2 quadros, bytes iguais | idem |
| desenhos por quadro | **96** (640×480) a **112** (1080p) | contador do pintor |
| áudio no R35S | mixer **2.6.3**, `Playing → Stopped` em **2,5 s** num WAV de 2,5 s | `--testar-som` |
| binário aarch64 | **736 KB** `strip`ado | `compilar-musica-arm64.sh` |

### O que **não** foi medido, e por quê

- **Abrir no painel real.** Na bancada a tentativa direta recebeu
  `kmsdrm not available`: o DRM master é exclusivo e o `::respawn:` do inittab
  reiniciou o launcher (pid novo) antes de o app abrir a janela. No fluxo de
  produção quem libera o DRM é o **próprio launcher**, que fecha a janela antes
  do `fork` (§6.8 do `AGENTS.md`) — e esse caminho não é acionável por SSH sem
  apertar `A` no aparelho. O que foi medido no aparelho é o **desenho** (driver
  `dummy`, 100% idêntico ao PC) e o **áudio**; a abertura de janela KMSDRM é a
  mesma chamada que o antigo `launcher-teste` já fizera, verificada no aparelho
  em 07/11.
- **Som audível pelo alto-falante.** `--testar-som` prova que o mixer consome o
  fluxo (o relógio dele anda exatamente a duração do arquivo), não que o
  amplificador está ligado.
- **Giro num aparelho retrato real.** O X55 não estava na bancada; o giro foi
  verificado contra a rotação do próprio quadro (99,97%), não contra o painel.

O `--testar-som` é o que separa "o mixer aceitou a faixa" de "o áudio está
correndo": o relógio do mixer anda exatamente a duração do arquivo. **Não** foi
medido som audível pelo alto-falante.

```bash
bash scripts/compilar-musica.sh --testes
bash scripts/compilar-musica.sh --clippy
bash scripts/compilar-musica.sh --verificar
GIOCHI_DEVICE=root@10.55.0.2 node scripts/verificar-musica.mjs --aparelho root@10.55.0.2
```

## 5. Dependência de imagem

O binário pede quatro bibliotecas no carregamento:

```text
libSDL2-2.0.so.0  libSDL2_ttf-2.0.so.0  libSDL2_mixer-2.0.so.0  libSDL2_image-2.0.so.0
```

Medido na imagem do R35S de 15/11/2026: **todas presentes** (`SDL2` 2.28.5,
`SDL2_mixer` 2.6.3, `SDL2_image` 2.0.8, `SDL2_ttf` 2.24.0), com `libasound` e
`/dev/snd`.

Isso corrige uma leitura antiga: `docs/dependencias-aparelho.md` diz que
`libSDL2_mixer` não está na imagem — verdade para o launcher, que não usa mixer,
e **falso** para esta imagem. É requisito deste app, e biblioteca ausente aqui é
falha de carga (o processo não sobe), não degradação. O
`compilar-musica-arm64.sh --instalar` **pergunta ao aparelho** antes de copiar e
avisa quando falta.

## 6. O que falta

| Item | Por quê |
| --- | --- |
| barra de progresso | o `SDL_mixer` não informa a posição da música; qualquer barra seria um número inventado |
| duração de MP3/OGG/FLAC | só o WAV declara o tamanho no cabeçalho; a ficha mostra `—` em vez de adivinhar |
| ~~ler ID3/FLAC picture~~ | **feito em 02/12/2026** (§3.5): `capa_embutida.rs` acha os bytes sem dependência, `SDL2_image` decodifica. Medido no PC e no R35S: 50 176 pixels da capa, o mesmo número nos dois |
| ~~capa embutida em Ogg (`METADATA_BLOCK_PICTURE`)~~ | **feito em 02/12/2026**: o arquivo real apareceu — o `mutagen` gravou o campo numa `.ogg` de verdade e o app leu. Foi ele que mostrou que o **nome do campo vem em minúsculas** e a comparação tem de ignorar caixa (§3.5) |
| playlists, busca, favoritos | não existem |
| trocar de pasta pela interface | não existe — `--pasta` ou `GIOCHI_MUSICA` |
