# RetroArch — por que não estava, e como ficou

> Medido no X55 em 01/12 e 02/12/2026 (imagens `main-6831a69`, `main-b522faa3` e
> `main-32767e1`), kernel 6.12.0, aarch64. Tudo aqui foi executado no aparelho;
> nada é dedução. **Comece pelo §0**: hoje funciona. Do §0.1 para baixo é o
> histórico de 01/12, quando não rodava — serve para quem quiser saber por que
> cada peça existe, não como estado atual.

## 0. ESTADO ATUAL — 30/12/2026: **funciona, e a loja instala**

O `GIOCHI-SYSTEM` atendeu os pedidos 10, 11 e 13, e o RetroArch roda. Desde
20/12/2026 a **loja do PC** baixa o pacote e o aparelho instala pelo
`giochi-retro`: veja [`docs/pc.md`](pc.md) §"Emuladores de terceiro". Em
22/12/2026 o catálogo passou para o **r5** e ganhou os cores Flycast GLES3
(Dreamcast), ScummVM, LRPS2/PCSX2 (PS2) e Azahar (3DS, software). Em 30/12/2026
o RetroArch passou para o **r6** (release `emuladores-2`): a mesma árvore do
r5 compilada com o toolchain **ARMv8.0**, que roda no R35S (Cortex-A35) e no
X55/X35H; o r5 continua válido no X55, mas tem instruções ARMv8.1 que matam o
R35S com SIGILL. O que está do §0.1 para baixo é o histórico de 01/12, quando
ele não rodava.

### Instalar pelo PC (caminho de hoje)

```bash
bash scripts/aparelho.sh emulador retroarch
# baixa o r6 (release emuladores-2 do GIOCHI-APP), confere o sha256,
# envia para /user/.emuladores e roda:
#   giochi-retro --instalar /user/.emuladores/retroarch-1.22.2-aarch64-r6.tar.gz
#   giochi-retro --cores
```

O pacote é o **r6** (`retroarch-1.22.2-aarch64-r6.tar.gz`, sha256
`7e76d462064d350b49f7427474e6edad4a6c56762671bf512598d0a485102c73`), que traz
`video_driver = "glcore"`, `video_context_driver = ""` (o `gl_sdl` herdado
quebrava o `glcore` do ScummVM com `GLSL 0.00 is not supported`),
`core_updater_buildbot_url`, `libretro_directory = "/user/retroarch/cores"` e
`menu_driver = "rgui"`, e foi compilado com `--enable-opengles3_1` (o LRPS2/PS2
pede contexto OpenGL ES 3.1; o r4 recusava). O r4 e o r5 saíram na release
`emuladores-1`; o **r6** (30/12/2026) é a mesma árvore compilada com o toolchain
ARMv8.0 (`r35s`) e está na release `emuladores-2` — é o que roda no R35S e no
X55. O `r2` publicado na release do sistema (`runtime-retroarch-1.22.2`) ainda
tem `video_driver = "kms"`, nome que não existe no build — por isso a loja
publicou o r4, o r5 e o r6. O `--instalar` também escreve o mapa do controle
(o índice do SDL, não o `jsN` do sysfs — §0.0).

### Instalar à mão (sem a loja)

```bash
# 1. baixe o -r6 (ou use --arquivo com o tarball local)
curl -sL -o ra.tar.gz \
  https://github.com/xtrempkch-droid/GIOCHI-APP/releases/download/emuladores-2/retroarch-1.22.2-aarch64-r6.tar.gz
sha256sum ra.tar.gz     # 7e76d462064d350b49f7427474e6edad4a6c56762671bf512598d0a485102c73

# 2. envie e instale com o giochi-retro (ele confere o sha256 ao lado e mapeia o controle)
scp ra.tar.gz root@10.55.0.2:/user/ra.tar.gz
ssh root@10.55.0.2 'giochi-retro --instalar /user/ra.tar.gz && rm /user/ra.tar.gz'

# 3. confira
ssh root@10.55.0.2 'giochi-retro --status'    # → estado: pronto
```

### Por que funciona sem configurar nada

`/usr/bin/retroarch` é um **dispatcher** de ~20 linhas (MIT, nosso) que faz:

```sh
exec "$RA_BIN" --appendconfig "$RA_CFG" "$@"
```

e o `retroarch.cfg` que vem no tarball traz as chaves que o padrão errava neste
ambiente:

```ini
input_driver = "sdl2"          # o padrão é linuxraw, que não inicializa no sandbox
input_joypad_driver = "sdl2"
video_driver = "glcore"        # NÃO é "kms" nem "kmsdrm" — nenhum dos dois existe
```

`--appendconfig` vem **antes** de `"$@"`: um port que passe o próprio
`--appendconfig` depois vence estas linhas.

### Verificado, com o dispatcher e sem config extra

```console
$ ssh root@10.55.0.2 'retroarch --menu' &     # com o launcher parado
$ pidof retroarch → 2489
$ ls -l /proc/2489/fd | grep -c dri
6
$ grep -icE "error|fatal|cannot init" retroarch.log
0
```

## 0.0 O `giochi-retro`: o runtime mora em `/user`, e a mensagem diz o comando

> Do lado do sistema, presente desde a imagem `main-6f77ed5` (03/12/2026).
> Conferido no X55 em 13/12/2026 (`main-1263fc60`).

O RetroArch é GPL-3.0 e **não entra na imagem assinada** (§15 do `AGENTS.md`).
Ele vive em `/user/retroarch` — a partição de dados, que sobrevive a regravar o
cartão — e `/usr/bin/retroarch` é o dispatcher que injeta o `cfg`.

`/usr/bin/giochi-retro` é o que pergunta e o que conserta. É a ferramenta que o
app usa quando o runtime não está pronto, e cada subcomando responde a uma
pergunta diferente:

```bash
giochi-retro --status                     # instalado? cfg? controle mapeado? rede?
giochi-retro --instalar <pacote.tar.gz>   # extrai conferindo o sha256
giochi-retro --controle                   # escreve o mapa do pad no cfg
giochi-retro --cores                      # cores em /user e a URL do Core Downloader
giochi-retro --menu [rgui|ozone]          # rgui não precisa de assets
giochi-retro --log [--seguir]             # o log da última execução
giochi-retro --rodar <core|port>          # roda pelo dispatcher, com log
```

**O que o app faz quando o runtime não está instalado:** nada de "erro de
drivers". O `--status` imprime o motivo e o comando que resolve, e é esse texto
que vai para o log da ficha do port:

```console
$ giochi-retro --status
giochi-retro: runtime AUSENTE em /user/retroarch/bin/retroarch
       instale com: giochi-retro --instalar <pacote.tar.gz>
       (ele é GPL-3.0 e vem pela loja — não está na imagem, §15)
giochi-retro: controle NÃO mapeado: input_player1_a_btn = 'vazio'
       ... Corrija com: giochi-retro --controle
```

Os dois defeitos que o `--status` pega e que **não** são "falta instalar":

| sintoma | causa | comando |
| --- | --- | --- |
| nenhum botão responde | o `retroarch.cfg` padrão traz `input_player1_a_btn = "nul"`: ele espera um autoconfig que não existe para o nosso pad | `--controle` |
| jogador 1 sem botão nenhum | o índice do `SDL` **não é** o número do `jsN` do sysfs (`js2` → índice `1`, porque o SDL descarta o device sem eixos) | `--controle` (ele resolve o índice) |

Medido no X55 em 13/12/2026: o pad é `js2` do kernel e o índice que o RetroArch
usa é `1`; o `--status` lê o `cfg`, o sysfs e a lista do SDL, e escreve o mapa no
índice certo. Cravar o número do nó entrega o `adc-joystick` — que não tem botão
— ao jogador 1.

## 0.1 Em uma tela (medição de 01/12/2026, antes da correção) (medição de 01/12/2026, antes da correção)

| Pergunta | Resposta medida |
| --- | --- |
| está na imagem? | **não** — `command -v retroarch` → nada; sem `/usr/lib/libretro`; sem `/user/.config/retroarch` |
| o PortMaster traz? | **não** — `runtimes/` tem só `love_11.5` |
| o launcher precisa dele? | **não** — `runtime: retroarch` no `metadata.json` não muda nada; o launcher executa o `entrypoint` |
| o build oficial aarch64 roda? | **não** — 16 bibliotecas ausentes; o loader recusa na primeira |
| pode entrar na imagem assinada? | **não** — GPL-3.0 (`licenca_gpl_na_imagem`) |
| quem depende dele? | a família **libretro** de ports do PortMaster (`ports/2048/2048.sh` chama `retroarch -L …`) |

## 1. O launcher não sabe de `runtime` — e isso é correto

`runtime` é campo de **catálogo e classificação** (`apps.json`, `forge.json`,
`metadata.json`), não de execução. O detector lê `entrypoint` e o launcher faz
`fork`+`exec` desse arquivo. Medido: um app declarando `"runtime":
"retroarch"` foi lançado normalmente e falhou **dentro** do entrypoint:

```console
--lancar: pedido de lançamento para teste-retro
/user/apps/teste-retro/bin/teste-retro: exec: line 2: retroarch: not found
```

Ou seja: declarar `retroarch` num pacote não instala RetroArch, e não deveria —
quem entrega dependência é o pacote (ou a loja), não o campo.

## 2. O build oficial não carrega nesta imagem

O nightly oficial aarch64 é o único artefacto pronto que existe:

```console
$ curl -sL https://buildbot.libretro.com/nightly/linux/aarch64/2026-11-28_RetroArch.7z -o ra.7z
$ ls -l ra.7z && sha256sum ra.7z
6102013  ra.7z
f871a7a55dd4be915cbc471a7e2172e850a7c6f593c5e4ff69550109037010b8  ra.7z
```

Dentro: **um** binário `retroarch` (1.22.2, aarch64, 19 MB), sem cores. É um
build **de desktop**, e o `DT_NEEDED` dele mostra por quê:

```console
$ readelf -d retroarch | grep NEEDED | wc -l
27
```

| Presente na imagem (11) | Ausente (16) |
| --- | --- |
| `libc`, `libm`, `libstdc++`, `libgcc_s`, `libdrm`, `libgbm`, `libEGL`, `libSDL2-2.0`, `libfreetype`, `libasound`, `ld-linux-aarch64` | `libX11` + `libX11-xcb` + `libXxf86vm` + `libXinerama` + `libXrandr` + `libXi` + `libxcb`, `libwayland-client` + `-egl` + `-cursor`, `libxkbcommon`, `libGL`, `libpulse`, `libfontconfig`, `libudev`, `libv4l2` |

Rodando o binário no aparelho:

```console
$ /user/retroarch-teste --version
/user/retroarch-teste: error while loading shared libraries: libpulse.so.0:
  cannot open shared object file: No such file or directory
$ ldd /user/retroarch-teste | grep -c "not found"
16
```

A imagem é enxuta de propósito (KMSDRM, sem X11/Wayland/Pulse) — foi o que
permitiu 10 MiB de RSS no launcher. Arrastar o toolkit de desktop inteiro para
satisfazer um build que nem usa X11 na saída KMSDRM seria pagar o custo errado.

## 3. O que a família libretro espera, e o que ela acha aqui

O `control.txt` do PortMaster resolve onde o RetroArch mora **por CFW**:

```sh
if [[ -e "/usr/share/plymouth/themes/text.plymouth" ]]; then ...   # TheRA, RetroOZ
elif [ "${OS_NAME}" == "JELOS" ] || ...; then raloc="/usr/bin"
elif [[ -e "/storage/.config/.OS_ARCH" ]] || [ -z $ESUDO ]; then
    raloc="/usr/bin"
    raconf="--config /storage/roms/gamedata/retroarch/config/retroarch.cfg"
fi
```

No Giochi nenhum dos ramos anteriores casa: cai no último e `raloc` vira
`/usr/bin` — caminho **somente-leitura** dentro do `bwrap`, e vazio de
RetroArch. E `giochi-ports` não monta `runtimes/` no `PATH` (conferido: nenhuma
linha de `PATH` no wrapper).

Consequência: instalar o PortMaster **não** entrega os ports libretro. A GUI
mostra, o port baixa, e o script dele falha em `retroarch: not found`.

## 4. O que teria de existir, e onde

Três coisas, em ordem de dependência:

| # | O que | Onde | Estado |
| --- | --- | --- | --- |
| 1 | um RetroArch **construído para esta imagem** (`--disable-x11 --disable-wayland --disable-pulse --enable-kmsdrm`) | `GIOCHI-SYSTEM` (Buildroot) | **não existe** — pedido 10 do §17 |
| 2 | `giochi-ports` pôr esse binário no `PATH` do sandbox (ou honrar `raloc`) | `GIOCHI-SYSTEM` | **não existe** — mesmo pedido |
| 3 | o artefato chegar ao aparelho **sem** entrar na imagem assinada | este repositório | **a máquina existe**: `sideload.json` + `giochi-store terceiros`, a mesma do PortMaster (§7.1) |

O item 3 já está pronto e testado — mas declarar o RetroArch nele hoje seria
"declarado e nada funciona", exatamente o defeito que o §7.2 fechou. Ele entra
quando 1 e 2 existirem.

### E por que não usar o build oficial mesmo assim

Porque ele não é só "faltam bibliotecas": ele é **linkado contra X11 e Pulse**.
Adicionar as 16 bibliotecas ao rootfs custaria dezenas de MiB e um servidor
Pulse que ninguém usa, para um binário GPL-3.0 que ainda não poderia ir na
imagem assinada. Um build KMSDRM enxuto é menor que o conjunto de dependências
que ele evitaria.

## 5. O que **está** medido como funcionando

> **Atualizado em 20/12/2026:** o runtime existe, roda e a **loja o instala**
> (§0 e `docs/pc.md`). O texto original desta seção, de 01/12, dizia "nada de
> RetroArch" — era o estado daquele dia. O que continua valendo do parágrafo
> abaixo é o PortMaster e o `love_11.5` dos ports que não usam libretro.

PortMaster (incluindo o cartão que abre) e a loja de ports que **não** depende
de libretro — `love_11.5` está em `runtimes/`, e os ports que usam LÖVE rodam.

## 6. Como reconferir

```console
$ ssh root@10.55.0.2 'giochi-retro --status'
# ... estado: pronto
$ ssh root@10.55.0.2 'retroarch --version'
RetroArch 1.22.2
$ bash scripts/aparelho.sh emuladores      # catálogo + o que está em /user
#   instalado  retroarch
#   ...
$ ssh root@10.55.0.2 'ls /user/ports/PortMaster/runtimes/'
love_11.5
```

No aparelho, quem instala é `giochi-retro --instalar <tar.gz>`, que confere o
`.sha256` ao lado e escreve o mapa do controle; no PC, `aparelho.sh emulador
retroarch` faz o download, a conferência e o envio.

## 7. O mesmo muro, noutro formato: jogos Electron

Medido no mesmo dia, com um jogo ARM64 real da biblioteca do dono —
**PolyTrack 0.6.3** (`PolyTrack-v0.6.3-linux-arm64.tar.gz`, 124.959.180 bytes,
upload do itch.io). Ele importa, empacota (303 MB), instala, aparece no launcher
e então:

```console
$ --lancar: pedido de lançamento para polytrack
./PolyTrack: error while loading shared libraries: libnspr4.so:
  cannot open shared object file: No such file or directory
sistema: polytrack terminou (código 127)
```

A árvore é Electron (`chrome-sandbox`, `icudtl.dat`, `resources/app.asar`,
ANGLE em `libEGL.so`/`libGLESv2.so`). O `ldd` do binário acusa **20**
bibliotecas ausentes:

```text
libX11  libXcomposite  libXdamage  libXext  libXfixes  libXrandr  libxcb
libxkbcommon  libudev  libatspi  libpango  libnspr4  libnss3  …
```

Não é falta de configuração: **o Chromium não tem backend KMS/DRM**. Ele desenha
por X11 ou Wayland, e o console tem só KMS/DRM — de propósito, e é o que mantém
o launcher em 10 MiB de RSS. Trazer o toolkit de desktop para rodar jogo de
navegador custaria mais que o próprio console usa hoje.

### O que o app faz com isso, agora

O importador **reconhece a assinatura do Electron** e devolve `electron: true`
no resultado, com a frase que evita os 300 MB:

> jogo Electron/Chromium: ele desenha por X11 ou Wayland, e este console tem só
> KMS/DRM — vai instalar e falhar com bibliotecas ausentes (medido: 20,
> inclusive libX11 e libnspr4)

A tela mostra isso em **vermelho** no cartão do import, antes de instalar. Não é
recusa: o pacote é gerado (o usuário pode querer guardar), mas ninguém descobre
o problema no console depois de 20 minutos de `scp`.

### A diferença em relação ao RetroArch

O RetroArch é GPL-3.0 e **pode** rodar aqui com um build KMSDRM — o problema é
não existir esse build. O Electron não tem essa saída: nenhum build do Chromium
usa KMS/DRM sem uma camada (X11, Wayland ou um Ozone que não existe para jogos).
Por isso um é pedido (§17 pedido 10) e o outro é limite de plataforma,
documentado aqui e avisado na tela.
