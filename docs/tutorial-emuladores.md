# Tutorial — emuladores de terceiro no Giochi

Este tutorial explica como instalar, abrir e configurar os emuladores que o
Giochi suporta: **RetroArch**, **PPSSPP** e os cores libretro (**Nintendo 64**,
**Nintendo DS**, **NES**, **Game Boy Advance**, **Mega Drive**, **Dreamcast**,
**ScummVM**, **PlayStation 2** e **Nintendo 3DS**).

> **Para a equipe do Giochi OS:** o texto foi escrito como fonte de ajuda.
> Ele usa só Markdown simples (títulos `##`/`###`, listas, tabelas, blocos de
> código e citação), compatível com `scripts/lib/markdown.mjs` e
> `scripts/build-help.mjs`. O arquivo original está em
> `GIOCHI-APP/docs/tutorial-emuladores.md`.

## O que você precisa saber primeiro

- Os emuladores são **de terceiros** (GPL/MPL e uma licença não comercial) e
  por isso moram em `/user`, fora da imagem assinada do Giochi.
- Quem **baixa e instala** é o PC: o painel, o `giochi-store` ou o
  `aparelho.sh`. O console **não precisa de internet** para receber os arquivos.
- Depois de instalados, os **frontends** (RetroArch e PPSSPP) **aparecem na aba
  Apps** do launcher, cada um com seu ícone e seu cartão. As **ROMs** viram
  cartões na aba **Jogos**, já abrindo no emulador do sistema. Não é preciso
  reiniciar o console.
- Tudo abaixo foi medido no **X55** em 20/12/2026, com a matriz nova de
  emuladores medida em 22/12/2026 e os pacotes ARMv8.0 (que também rodam no
  R35S) medidos em 30/12/2026. Em outro aparelho, as mesmas telas e pastas
  existem; a rotação da tela é ajustada pelo sistema.
- O **RetroArch** atual é o **r6** (`1.22.2-r6`, release `emuladores-2`). Ele
  aceita o contexto OpenGL ES 3.1 que o core de PlayStation 2 pede, traz
  `video_context_driver` vazio no cfg do sistema (o que evita o `gl_sdl` do cfg
  do usuário quebrar o `glcore` do ScummVM) e é compilado com o toolchain
  ARMv8.0 — roda no R35S (Cortex-A35) e no X55/X35H. Atualize o RetroArch junto
  com os cores novos.

## 1. Quais emuladores existem

| id | Nome no launcher | O que é | Licença | Precisa de |
| --- | --- | --- | --- | --- |
| `retroarch` | **RetroArch** | Frontend libretro com menu RGUI e KMSDRM; abre o menu e carrega cores e ROMs. | GPL-3.0 | — |
| `ppsspp` | **PPSSPP** | Emulador de PlayStation Portable com GLES2; lê `.iso` e `.cso`. | GPL-2.0-or-later | — |
| `n64` | **Nintendo 64** | Core `parallel_n64_gles` para RetroArch. | GPL-2.0-or-later | `retroarch` |
| `nds` | **Nintendo DS** | Core `melonDS` para RetroArch, com tela Top/Bottom e toque pelo stick direito. | GPL-3.0-or-later | `retroarch` |
| `nes` | **NES** | Core `FCEUmm` para RetroArch. | GPL-2.0 | `retroarch` |
| `gba` | **Game Boy Advance** | Core `mGBA` para RetroArch (também Game Boy/Color). | MPL-2.0 | `retroarch` |
| `megadrive` | **Mega Drive** | Core `Genesis Plus GX` para RetroArch (também Master System). | Licença não comercial | `retroarch` |
| `dc` | **Dreamcast** | Core `Flycast GLES3` próprio para RetroArch; sem GL de desktop e sem `libgomp`. BIOS opcional (usa o HLE `reios`). | GPL-2.0 | `retroarch` |
| `scummvm` | **ScummVM** | Core `ScummVM` para RetroArch; abre pastas de dados ou arquivos `.scummvm`. | GPL-3.0-or-later | `retroarch` (r6) |
| `ps2` | **PlayStation 2** | Core `LRPS2/PCSX2` para RetroArch; exige a **BIOS do PS2**. | GPL-3.0-or-later | `retroarch` (r6) e BIOS |
| `3ds` | **Nintendo 3DS** | Core `Azahar` para RetroArch em **renderizador de software** (não usa a GPU). | GPL-3.0 | `retroarch` |

Os cores **não** têm runtime próprio: todos rodam pelo RetroArch. Por isso o
instalador recusa um core enquanto o `retroarch` não estiver instalado. Na aba
Apps do launcher só ficam o **RetroArch** e o **PPSSPP** (os frontends); os
cores não viram cartão de app — quem vira cartão `kind: game` na aba Jogos é
cada ROM, já com o core certo (seção 4).

Alguns emuladores desta família **não** entram porque foram medidos e barrados
no Giochi System: **Vita3K** (pede Vulkan ou OpenGL 4.4), **Cemu** (Vulkan/GL
4.5 e `libudev` ausente) e o **Citra** do buildbot (OpenGL de desktop 4.3). O
Azahar, sucessor do Citra para 3DS, roda aqui porque existe em renderizador de
software — é mais lento, mas funciona sem GPU.

## 2. Como instalar

### 2.1 Pelo painel no PC (recomendado)

1. Abra o painel no PC (`app/pc/painel/bin/giochi-painel`) e conecte o console
   pelo cabo USB ou pela rede.
2. Vá até a seção **Console** e encontre o bloco **Emuladores**.
3. Cada item mostra `instalado` ou `não instalado`. Clique em
   **Instalar no console** no emulador desejado.
4. Para os cores, instale primeiro o **RetroArch**. Depois instale `n64`,
   `nds`, `nes`, `gba`, `megadrive`, `dc`, `scummvm`, `ps2` ou `3ds` na ordem
   que quiser. O `ps2` pede a BIOS do PS2; o `3ds` é o core de software.

O painel baixa no PC, confere o tamanho e o `sha256` do pacote e só então envia
para `/user` no console. Se o console não responder, a tela diz o que faltou —
não fica um botão mudo.

### 2.2 Pela linha de comando do PC

Os mesmos passos, em comandos:

```bash
# 1. confira se o console está visível e o que já está instalado
bash scripts/aparelho.sh procurar
bash scripts/aparelho.sh emuladores

# 2. instale o RetroArch primeiro (os cores dependem dele)
bash scripts/aparelho.sh emulador retroarch

# 3. instale o PPSSPP, se quiser
bash scripts/aparelho.sh emulador ppsspp

# 4. instale os cores um a um
bash scripts/aparelho.sh emulador n64
bash scripts/aparelho.sh emulador nds
bash scripts/aparelho.sh emulador nes
bash scripts/aparelho.sh emulador gba
bash scripts/aparelho.sh emulador megadrive
bash scripts/aparelho.sh emulador dc
bash scripts/aparelho.sh emulador scummvm
bash scripts/aparelho.sh emulador ps2
bash scripts/aparelho.sh emulador 3ds
```

Para atualizar o RetroArch para o r6 (ARMv8.0, R35S + X55), rode o mesmo
comando de instalação do `retroarch`; o pacote novo vai por cima e o
`giochi-retro --instalar` troca o runtime **e** o cfg do sistema (com
`video_context_driver = ""`).

Cada comando:

- baixa o pacote **no PC** e confere o `sha256` antes de enviar;
- envia para `/user/.emuladores` e chama o instalador do sistema
  (`giochi-retro --instalar`, `giochi-psp --instalar`) ou extrai o core em
  `/user/retroarch/cores` (os pacotes `dc` e `3ds` já trazem
  `retroarch/cores/` e são extraídos na raiz de `/user`);
- apaga o pacote temporário do console no fim;
- confere o marcador de instalação (`/user/retroarch/bin/retroarch`,
  `/user/ppsspp/bin/PPSSPPSDL` ou o `.so` do core);
- no `ps2`, roda `giochi-ps2 --instalar` depois da extração: ele confirma o
  core e imprime as instruções da BIOS do PS2.

Os cores novos usam os wrappers do Giochi System (`giochi-dc`,
`giochi-scummvm`, `giochi-ps2`, `giochi-3ds`). Numa imagem anterior a
22/12/2026 esses wrappers não existem e o `aparelho.sh` recusa antes de enviar
qualquer byte, dizendo qual ferramenta falta; atualize a imagem do console.

Para usar um pacote já baixado, sem internet no PC:

```bash
bash scripts/aparelho.sh emulador ppsspp --arquivo ppsspp-2.0.1-aarch64-r3.tar.gz
```

Também dá para listar o catálogo e baixar um pacote sem console conectado:

```bash
app/pc/store/bin/giochi-store emuladores --listar
app/pc/store/bin/giochi-store emuladores --id retroarch --destino /tmp/pacotes
```

### 2.3 O que o instalador verifica

O `aparelho.sh emulador` **recusa** antes de mover qualquer byte quando:

- `/user` não é uma partição montada (instalar no rootfs perderia tudo ao
  regravar a imagem);
- falta uma dependência (um core sem o `retroarch`);
- o aparelho não tem a ferramenta do sistema que faz a instalação
  (`giochi-retro`, `giochi-psp`, `giochi-ds`, `giochi-dc`, `giochi-scummvm`,
  `giochi-ps2` ou `giochi-3ds`) — imagens antigas demais para o emulador;
- não há espaço livre em `/user` (o ScummVM descompactado tem cerca de 150 MB);
- o `sha256` do pacote não confere com o catálogo.

## 3. Onde os emuladores aparecem no launcher

Depois que a instalação termina, o launcher cria os cartões dos **frontends**
em `/user/apps/<id>/` e mostra cada um como ícone na aba **Apps**:

| id | Título no cartão | Ícone |
| --- | --- | --- |
| `retroarch` | RetroArch | letra **R** com anéis laranja |
| `ppsspp` | PPSSPP | portátil azul com a tela **PSP** |

Os **cores libretro** (`n64`, `nds`, `nes`, `gba`, `megadrive`, `dc`, `scummvm`,
`ps2`, `3ds`) **não** têm cartão na aba Apps. Eles são componentes internos do
RetroArch: um cartão de core abria o menu do RetroArch sem core carregado (o
RetroArch ignora `-L` quando `--menu` está junto) e não deixava abrir a ROM. Um
cartão de core de versão anterior é apagado pelo launcher na próxima revisão.
As ROMs é que viram cartões `kind: game` na aba **Jogos** — veja a seção 4.

O launcher revisa o disco a cada **2 segundos**: se o emulador for instalado com
ele aberto, o cartão aparece na hora, sem reiniciar. O log do launcher confirma
o que entrou (`catálogo: entrou o app «retroarch»`).

Para abrir o RetroArch ou o PPSSPP:

1. Pressione **L1** ou **R1** até chegar à aba **Apps**.
2. Use o direcional para destacar o ícone do emulador.
3. Pressione **A**.

Cada cartão tem um script próprio, que já prepara o ambiente do aparelho:

- **RetroArch** abre com o driver `gl` + `gl_sdl`, que usa o SDL2 e respeita a
  rotação da tela do X55; o cfg base do pacote
  (`/user/retroarch/bin/retroarch.cfg`, no r6 com
  `video_context_driver = ""`) é mantido e recebe um overlay do cartão (driver
  de vídeo, contexto e `rgui_browser_directory = "/user"`, para **Load Content**
  começar onde estão `roms/` e `games/` em vez de `/`);
- **PPSSPP** abre o menu com `HOME=/user/ppsspp`, roda de dentro de
  `/user/ppsspp` (para achar os assets e não abrir sem texto), carrega o SDL3
  de `/user/ppsspp/lib` e aplica a rotação lida de `/etc/giochi/rotacao`;
- antes de abrir, o script pede ao wrapper do sistema para reaplicar o mapa do
  controle (`giochi-retro --controle` ou `giochi-psp --controle`), então o
  `Giochi Gamepad` já chega mapeado.

Os cartões gerados levam a marca `.giochi-emulador`. Se o emulador for removido
de `/user`, o launcher apaga o cartão correspondente na próxima revisão; ele
nunca mexe em pastas de `/user/apps` que não tenham essa marca.

### 3.1 Conferir sem abrir a interface

```bash
bash scripts/aparelho.sh emuladores               # catálogo + o que está no console
bash scripts/aparelho.sh diagnostico              # estado geral do aparelho
```

Pelo SSH, dá para pedir ao launcher que sincronize e saia, sem subir a tela:

```bash
/opt/giochi/apps/launcher/bin/giochi-launcher --sincronizar-emuladores
/opt/giochi/apps/launcher/bin/giochi-launcher --sincronizar-roms
```

A saída mostra quantos emuladores/ROMs foram encontrados, quantos cartões foram
criados/atualizados e os avisos (core ausente, BIOS ausente etc.). O mesmo
comando existe no Star Dust.

## 4. Onde colocar os jogos (ROMs)

O console não baixa jogos: você copia os arquivos para `/user`, pelo cabo USB
ou pelo cartão SD. As pastas recomendadas são:

| Emulador | Formatos comuns | Onde colocar |
| --- | --- | --- |
| PPSSPP | `.iso`, `.cso` | `/user/ppsspp/jogos/` |
| Nintendo DS | `.nds` | `/user/roms/ds/` ou `/user/games/` |
| NES | `.nes` | `/user/roms/nes/` (uma pasta sua em `/user/roms/`) |
| Game Boy Advance | `.gba`, `.gb`, `.gbc` | `/user/roms/gba/` |
| Mega Drive | `.md`, `.gen`, `.bin`, `.sms` | `/user/roms/megadrive/` |
| Nintendo 64 | `.n64`, `.z64`, `.v64` | `/user/roms/n64/` |
| Dreamcast | `.gdi` (com os `.bin` ao lado), `.cue`, `.chd`, `.cdi`, `.m3u` | `/user/games/` ou `/user/roms/dreamcast/` |
| ScummVM | pasta com os dados do jogo, ou um arquivo `.scummvm` | `/user/games/` ou `/user/roms/scummvm/` |
| PlayStation 2 | `.iso`, `.chd`, `.m3u`, `.cue`, `.img`, `.elf` | `/user/games/` ou `/user/roms/ps2/` |
| Nintendo 3DS | `.3ds`, `.cia`, `.cci`, `.app`, `.3dsx` | `/user/games/` ou `/user/roms/3ds/` |

**As ROMs viram cartões na aba Jogos.** O launcher
(`app/device/launcher/crates/ui-sdl/src/roms.rs`) varre as pastas acima na
abertura e na revisão de 2 s, e cria `/user/games/<slug>/` com
`metadata.json` (`kind: "game"`, `category` do console), script executável,
`capa.png` (o ícone do console) e a marca `.giochi-rom`. O script chama o
wrapper certo com o caminho da ROM: `giochi-retro --rodar <core> <rom>` (NES,
GBA, Mega Drive e N64) ou `giochi-ds --rodar`, `giochi-dc --rodar`,
`giochi-scummvm --rodar`, `giochi-ps2 --rodar`, `giochi-3ds --rodar` e
`giochi-psp --rodar`; o cfg do sistema, o mapa do controle e o DRM exclusivo
ficam no wrapper. Antes do `exec`, o script roda `--controle`.

O cartão só é criado quando o core e o wrapper do sistema existem — e, no PS2,
quando há BIOS na pasta; no PPSSPP, quando há assets. Faltando algum, a ROM fica
fora e o log do launcher diz o motivo (`roms: ... ignorado(s) — ...`). O cartão
é podado quando a ROM ou o emulador sai.

Extensões ambíguas em `/user/games`: `.iso` é tratado como PS2 (o PSP só é
lido em `/user/ppsspp/jogos`), `.gdi`/`.cdi` como Dreamcast, e
`.chd`/`.cue`/`.m3u` como Dreamcast quando não há pista de PS2 (nome com `ps2`
ou um `.iso`/`.img`/`.elf` na mesma pasta). Para não depender da heurística,
ponha o jogo na pasta do sistema: `/user/roms/ps2/`, `/user/roms/dreamcast/`
etc.

As pastas de `/user/roms/` não existem de fábrica: crie apenas a do sistema que
vai usar, por exemplo:

```bash
ssh root@10.55.0.2 'mkdir -p /user/roms/nes /user/ppsspp/jogos /user/roms/ds /user/roms/ps2'
scp meu-jogo.nes root@10.55.0.2:/user/roms/nes/
scp jogo.iso root@10.55.0.2:/user/ppsspp/jogos/
scp jogo-ps2.iso root@10.55.0.2:/user/roms/ps2/
```

Os wrappers procuram jogos tanto em `/user/games` quanto nas pastas de
`/user/roms/`: `giochi-dc --jogos`, `giochi-scummvm --jogos`,
`giochi-ps2 --jogos` e `giochi-3ds --jogos` mostram a lista numerada
encontrada. No Dreamcast, um `.gdi` precisa dos arquivos `.bin` (trilhas) na
mesma pasta; no ScummVM, a "ROM" é a pasta com os dados do jogo (por exemplo
`/user/games/bass`) ou o arquivo `.scummvm`.

Dentro do RetroArch, **Load Content** também abre o navegador — o cartão do
RetroArch configura `rgui_browser_directory = "/user"`, então ele começa onde
estão `roms/` e `games/`. A pasta `/roms` é um atalho (symlink) para `/user`,
então `/roms/roms/nes/` e `/user/roms/nes/` são o mesmo lugar visto de dois
jeitos.

### 4.1 Abrir um jogo direto pelo terminal do PC

Quando o console está acessível por SSH, dá para abrir um jogo específico sem
passar pelo menu:

```bash
# RetroArch com um core: o que vem depois de `--` vai para o RetroArch
ssh root@10.55.0.2 \
  'giochi-retro --rodar /user/retroarch/cores/fceumm_libretro.so -- /user/roms/nes/meu-jogo.nes'

# Nintendo DS: o giochi-ds acha o core e as opções do melonDS
ssh root@10.55.0.2 'giochi-ds --jogos'
ssh root@10.55.0.2 'giochi-ds --rodar /user/roms/ds/meu-jogo.nds'

# PPSSPP: lista numerada e abre pelo número ou pelo caminho
ssh root@10.55.0.2 'giochi-psp --jogos'
ssh root@10.55.0.2 'giochi-psp --rodar /user/ppsspp/jogos/jogo.iso'

# Dreamcast (Flycast GLES3)
ssh root@10.55.0.2 'giochi-dc --jogos'
ssh root@10.55.0.2 'giochi-dc --rodar 1'

# ScummVM
ssh root@10.55.0.2 'giochi-scummvm --jogos'
ssh root@10.55.0.2 'giochi-scummvm --rodar "/user/games/bass"'

# PlayStation 2 (exige a BIOS em /user/retroarch/.config/retroarch/system/pcsx2/bios)
ssh root@10.55.0.2 'giochi-ps2 --status'
ssh root@10.55.0.2 'giochi-ps2 --jogos'
ssh root@10.55.0.2 'giochi-ps2 --rodar /user/roms/ps2/jogo.iso'

# Nintendo 3DS (Azahar em software)
ssh root@10.55.0.2 'giochi-3ds --jogos'
ssh root@10.55.0.2 'giochi-3ds --rodar 1'
```

Os wrappers dos cores novos delegam o `--rodar` ao `giochi-retro --rodar`: o
DRM exclusivo, o log e o mapa do controle ficam num lugar só. `--rodar` aceita
o número da lista do `--jogos` ou o caminho completo do arquivo/pasta.

Duas exigências que não vêm no pacote:

- **PlayStation 2**: a BIOS é dump do seu próprio console (conteúdo da Sony) e
  deve ser copiada para
  `/user/retroarch/.config/retroarch/system/pcsx2/bios`. Sem ela o core para em
  `Could not find any valid PS2 BIOS File`, e o `giochi-ps2 --jogos`/`--rodar`
  avisa antes de abrir;
- **Dreamcast**: a BIOS é opcional; sem ela o Flycast usa o HLE `reios` (foi
  assim que o Crazy Taxi 2 abriu no X55). Com BIOS, o caminho é
  `/user/retroarch/.config/retroarch/system/dc/` (`dc_boot.bin`,
  `dc_flash.bin`).

O **3DS** é o caso especial de desempenho: o core Azahar que o Giochi entrega
foi compilado com **renderizador de software** (`ENABLE_SOFTWARE_RENDERER=ON`,
sem OpenGL/Vulkan). Ele não usa a GPU do aparelho — homebrew e jogos 2D são o
alvo; jogos 3D ficam lentos.

Antes de abrir um jogo pelo launcher, feche o que estiver aberto: o DRM da
tela é exclusivo, e dois emuladores ao mesmo tempo disputam `/dev/dri/card0`.
O launcher já solta o DRM antes de lançar um app, e o supervisor do Giochi
devolve a interface quando o app sai.

## 5. Controles

O console publica o *Giochi Gamepad* como controle virtual; o sistema já
escreve o mapeamento do RetroArch e do PPSSPP quando instala os emuladores.

| Situação | O que fazer |
| --- | --- |
| Abrir o menu de pausa do PPSSPP | **Select + Start** (o combo `Pause` do `controls.ini`) |
| Sair do PPSSPP pelo controle | **Select + Start** (o `Exit App` do PPSSPP também usa o combo) |
| Sair de um jogo travado | Segure **Start + B** por 1,5 s: o launcher mata o filho |
| Dormir ou acordar | Toque em **Power** (ou o botão de energia) |
| Volume | Botões de volume continuam controlando o mixer real |

No app **Música**, o mesmo esquema de controle vale. Se um botão parecer
trocado no RetroArch, no PPSSPP ou num dos cores novos, rode no console:

```bash
giochi-retro --controle
giochi-psp --controle
```

Isso reescreve o mapa do controle para o índice atual do pad virtual. Os
cartões fazem isso automaticamente antes de abrir, mas os comandos servem para
conferir ou corrigir sem abrir a interface. Os wrappers `giochi-dc`,
`giochi-scummvm`, `giochi-ps2` e `giochi-3ds` delegam ao `giochi-retro`, então
o mesmo `giochi-retro --controle` vale para eles.

## 6. Onde ficam configuração, saves e logs

| O que | Onde |
| --- | --- |
| Runtime do RetroArch | `/user/retroarch/bin/retroarch` |
| Config do RetroArch | `/user/retroarch/bin/retroarch.cfg` |
| Cores libretro | `/user/retroarch/cores/*.so` |
| Configuração do usuário (RetroArch) | `/user/retroarch/.config/retroarch/` |
| Saves do RetroArch | junto das ROMs e em `/user/retroarch/.config/retroarch/` |
| BIOS do Dreamcast (opcional) | `/user/retroarch/.config/retroarch/system/dc/dc_boot.bin` |
| BIOS do PlayStation 2 (obrigatória) | `/user/retroarch/.config/retroarch/system/pcsx2/bios/` |
| Dados do Nintendo 3DS (Azahar) | `/user/retroarch/.config/retroarch/saves/Azahar/Azahar/` |
| Runtime do PPSSPP | `/user/ppsspp/bin/PPSSPPSDL` |
| Jogos do PPSSPP | `/user/ppsspp/jogos/` |
| Config/saves do PPSSPP | `/user/ppsspp/.config/ppsspp/` |
| Config do melonDS (`giochi-ds`) | `/user/retroarch/.config/retroarch/config/melonDS/melonDS.opt` |
| Log do RetroArch (também dos cores dc/scummvm/ps2/3ds) | `/user/.giochi/retroarch.log` |
| Log do PPSSPP | `/user/.giochi/ppsspp.log` |
| Cartões criados pelo launcher | `/user/apps/<id>/` (marca `.giochi-emulador`) |

Tudo o que é configurável fica em `/user`, que é a partição de dados e
sobrevive quando a imagem do sistema é regravada. Nada foi parar em `/root`.

## 7. Atualizar, remover e conferir

### 7.1 Conferir o estado

```bash
bash scripts/aparelho.sh emuladores     # catálogo do PC + marcadores no console
ssh root@10.55.0.2 'giochi-retro --status'
ssh root@10.55.0.2 'giochi-psp --status'
ssh root@10.55.0.2 'giochi-ds --status'
ssh root@10.55.0.2 'giochi-dc --status'
ssh root@10.55.0.2 'giochi-scummvm --status'
ssh root@10.55.0.2 'giochi-ps2 --status'
ssh root@10.55.0.2 'giochi-3ds --status'
```

O `--status` de cada wrapper verifica o binário, as dependências, o controle e,
no caso do RetroArch, o driver de vídeo e o Core Downloader. Os wrappers novos
também dizem o que falta: o `giochi-ps2 --status` acusa a BIOS ausente, o
`giochi-dc --status` avisa se há o `flycast_libretro.so` do buildbot (que não
roda aqui), o `giochi-3ds --status` avisa se há um `citra_libretro.so` no lugar
do Azahar e lembra que o renderizador é de software.

Se o `giochi-retro --status` acusar cfg sem `video_context_driver = ""` (o
efeito do `gl_sdl` herdado que quebra o `glcore` do ScummVM), rode
`giochi-retro --cores`: ele escreve a linha vazia e conserta sem reinstalar o
runtime. O caminho definitivo é o RetroArch **r6**.

### 7.2 Atualizar um emulador

Rode o mesmo comando de instalação de novo (`aparelho.sh emulador <id>`). Ele
baixa o pacote atual do catálogo, confere o `sha256`, instala por cima e o
launcher atualiza o cartão na próxima revisão. Se o arquivo já estiver igual, a
sincronização do cartão não reescreve nada.

Para atualizar o RetroArch, rode `aparelho.sh emulador retroarch`: o catálogo
aponta para o **r6** e o `giochi-retro --instalar` substitui o runtime e o cfg.
Os pacotes ARMv8.0 (RetroArch r6, PPSSPP r3, N64 r2, Flycast r2, Azahar r2,
FreeJ2ME r3) foram fixados nos hashes da release `emuladores-2` em 30/12/2026;
os cores que não mudaram (NDS, NES, GBA, Mega Drive, ScummVM, PS2) continuam na
`emuladores-1`. Se um core do buildbot mudar de noite no upstream, o pacote da
Giochi continua o mesmo que foi medido.

### 7.3 Remover

Remova a pasta do runtime e depois peça ao launcher para sincronizar (ou
reinicie o console):

```bash
ssh root@10.55.0.2 'rm -rf /user/retroarch'
# o cartão do RetroArch e os cartões de ROM que dependem dos cores saem na
# próxima revisão (2 s); o PPSSPP continua se estiver instalado
# para remover só um core (os cartões de ROM daquele sistema saem):
ssh root@10.55.0.2 'rm -f /user/retroarch/cores/mgba_libretro.so'
ssh root@10.55.0.2 'rm -f /user/retroarch/cores/flycast_gles_libretro.so'
ssh root@10.55.0.2 'rm -f /user/retroarch/cores/scummvm_libretro.so'
ssh root@10.55.0.2 'rm -f /user/retroarch/cores/pcsx2_libretro.so'
ssh root@10.55.0.2 'rm -f /user/retroarch/cores/azahar_libretro.so'
```

O launcher apaga somente os cartões que ele mesmo criou (os que têm
`.giochi-emulador` ou `.giochi-rom`), não pastas de jogos ou apps instalados por
outros meios.

## 8. Problemas comuns

| Sintoma | O que provavelmente é | O que fazer |
| --- | --- | --- |
| Instalei e o ícone não aparece na aba Apps | O launcher ainda não revisou o disco (espera até 2 s) ou a instalação falhou no meio | Rode `bash scripts/aparelho.sh emuladores` e depois `giochi-launcher --sincronizar-emuladores` (veja a seção 3.1) |
| Copiei uma ROM e não aparece na aba Jogos | O core/emulador do sistema não está instalado, é PS2 sem BIOS, o PPSSPP está sem assets ou o arquivo tem extensão ambígua | Veja o log do launcher (`roms: ... ignorado(s) — ...`) e rode `giochi-launcher --sincronizar-roms`; ponha a ROM em `/user/roms/<sistema>/` |
| O ícone de um core aparecia na aba Apps e sumiu | Correto: core não é app; o cartão de um core de versão anterior foi apagado | Copie a ROM na pasta do sistema e abra o cartão dela na aba Jogos |
| O cartão aparece, mas não abre | O runtime foi apagado ou está sem `+x` / sem ELF aarch64 | Rode `giochi-retro --status` ou `giochi-psp --status` e reinstale com `aparelho.sh emulador <id>` |
| Tela preta ou "Error when switching mode" | Outro processo está segurando `/dev/dri/card0` (emulador órfão de execução anterior) | Feche o jogo pelo launcher ou `kill <pid>` do processo indicado no log; o DRM é exclusivo |
| Menu do RetroArch em pé/vertical no X55 | O cartão não usou o overlay `gl` + `gl_sdl` | Reinstale o cartão rodando `--sincronizar-emuladores`; o overlay fica em `/user/apps/retroarch/emulador.cfg` |
| Jogo abre sem controle | O mapa do controle ficou para trás (mudou o índice do pad) | `giochi-retro --controle` ou `giochi-psp --controle`; abra de novo pelo cartão |
| Botão A e B trocados | O SDL montou o mapa automático em vez do mapa do projeto | Confira `/etc/giochi/gamecontrollerdb.txt` e rode o `--controle` do wrapper |
| PPSSPP sem texto ou "Failed to load font_atlas" | O PPSSPP foi aberto fora de `/user/ppsspp` | Abra pelo cartão do launcher (o script faz `cd /user/ppsspp`) |
| Core de NDS não abre | Falta o `retroarch` ou o `melonDS` não foi configurado | Instale o `retroarch`, depois `aparelho.sh emulador nds`; rode `giochi-ds --status` |
| Core de NDS não responde ao toque | O modo de toque do melonDS não é `Joystick` | `giochi-ds --touch Joystick` (stick direito move o cursor, R3 toca) |
| PS2 para em `Could not find any valid PS2 BIOS File` | A BIOS do PS2 não está em `/user/retroarch/.config/retroarch/system/pcsx2/bios` (ela não vem na imagem nem no pacote) | Copie um dump legal do seu PS2 (ex.: `SCPH-*.bin`) para essa pasta; `giochi-ps2 --status` diz se a BIOS está presente |
| PS2 carrega o core mas cai no software | RetroArch r4 não aceita o contexto OpenGL ES 3.1 do LRPS2 | Instale o RetroArch **r6**: `aparelho.sh emulador retroarch`; confira com `giochi-retro --status` |
| ScummVM morre com `GLSL 0.00 is not supported` | `video_context_driver = "gl_sdl"` herdado do cfg do usuário vazou para o `glcore` | Instale o RetroArch r6 (cfg do sistema com `video_context_driver = ""`) ou rode `giochi-retro --cores`; o cartão do RetroArch usa o overlay `gl` + `gl_sdl`, e os cartões de ROM chamam os wrappers (que aplicam o cfg do sistema) |
| Dreamcast não abre com o core do buildbot | O `flycast_libretro.so` do buildbot pede GL de desktop e `libgomp.so.1`, que a imagem não tem | Remova o core do buildbot e use o pacote GLES3: `aparelho.sh emulador dc`; o marcador correto é `retroarch/cores/flycast_gles_libretro.so` |
| Dreamcast mostra `Unable to find bios ... Exiting...` no log e continua | É o `msgboxf` do Flycast; sem BIOS ele segue para o HLE `reios` | Não é fatal — se o jogo abrir, ignore; para usar BIOS, ponha `dc_boot.bin`/`dc_flash.bin` em `/user/retroarch/.config/retroarch/system/dc/` |
| Core de 3DS não abre ou falta `giochi-3ds` | O pacote precisa do core Azahar (`azahar_libretro.so`), não do `citra_libretro.so` do buildbot | `aparelho.sh emulador 3ds`; `giochi-3ds --status` avisa se houver `citra` no lugar e confirma o renderizador de software |
| Jogo de 3DS lento (3D ou comercial) | O Azahar roda em **software** (sem GPU): homebrew e jogos 2D são o alvo; jogos 3D ficam abaixo do jogável | Não há ajuste de GPU para este core nesta imagem; é o custo do renderizador de software no RK3566 |
| `aparelho.sh emulador dc`/`scummvm`/`ps2`/`3ds` diz que falta `giochi-dc` (ou outro) | A imagem do console é anterior a 22/12/2026 e não tem os wrappers novos | Atualize a imagem do console; o `aparelho.sh` recusa antes de enviar arquivos |
| Core instalado com 0 byte ou `NÃO é ELF64 aarch64` | Download interrompido ou arquivo errado no lugar do `.so` | Rode de novo `aparelho.sh emulador <id>`; o `--status` do wrapper acusa o arquivo inválido e reinstala |
| `aparelho.sh emulador` recusa "não é uma partição montada" | `/user` não subiu | Ligue o console normalmente ou rode `/etc/init.d/S20userdata start` por SSH |
| Falta uma ferramenta do sistema | A imagem é anterior a 03/12/2026 | Atualize a imagem do console; o emulador depende de `giochi-retro`/`giochi-psp`/`giochi-ds` em `/usr/bin` |
| Erro de SHA-256 ao baixar | O pacote baixado está corrompido ou o catálogo mudou | Tente de novo com `aparelho.sh emulador <id>`; não instale ignorando o erro |

## 9. O que foi medido — e o que ainda não foi

Testado no X55 em 20/12/2026:

- instalação dos sete itens originais pelo PC, com `sha256` conferido:
  `retroarch`, `ppsspp`, `n64`, `nds`, `nes`, `gba` e `megadrive`;
- `giochi-retro --status`, `giochi-psp --status` e `giochi-ds --status` com
  estado pronto;
- os cartões com ícone na aba Apps, abertos pelo launcher, e o launcher
  descobrindo os emuladores nos 2 s seguintes à instalação;
- a gravação dos cartões em `/user/apps` com `metadata.json`, `capa.png`,
  script de entrada executável e marca `.giochi-emulador`.

Matriz nova, medida no X55 em 22/12/2026 pelo Giochi System (detalhe em
`GIOCHI-SYSTEM/docs/emuladores.md`):

- **Azahar (3DS)** — o core de software desenhou o homebrew 3DShell a 400×480;
  o throughput no Cortex-A55 no renderizador de software foi de **13,7–14,5 fps**
  (60 quadros em 4 127 ms; 300 em 21 908 ms). Um jogo comercial/3D fica abaixo
  disso;
- **Flycast GLES3 (Dreamcast)** — abriu o Crazy Taxi 2 (`.gdi`) pelo
  `giochi-dc --rodar`, pediu contexto OpenGL ES 3.1, caiu no HLE `reios`
  (`Did not load bios, using reios`) e desenhou; a captura do scanout mostrou
  720×540 (4:3) no buffer retrato 720×1280, sem rotação — o mesmo caminho do
  `glcore` do RetroArch;
- **ScummVM** — abriu `/user/games/bass` (Beneath a Steel Sky), escolheu o
  jogo e seguiu no renderizador de software (o RetroArch GLES recusou o GL de
  desktop do core), a 1280×720;
- **PCSX2/LRPS2** — core de 11 MB instalado, `giochi-ps2 --status` OK e BIOS
  ausente (como esperado); o core carrega e para na falta da BIOS;
- **RetroArch r6** — ARMv8.0; o r5 já trazia `--enable-opengles3_1` e
  `video_context_driver = ""` no cfg do sistema; os cores novos foram
  instalados por `giochi-retro --instalar-core` e o r6 por
  `giochi-retro --instalar`. Em 30/12/2026 o X55 instalou os seis pacotes
  ARMv8.0 da release `emuladores-2` por `aparelho.sh emulador` com hash
  conferido, e o R35S (Cortex-A35) foi medido pelo GIOCHI-SYSTEM.

Em 29/12/2026 o launcher passou a **não** criar cartões de core na aba Apps e a
criar cartões `kind: game` para as ROMs na aba Jogos (`ui-sdl/src/roms.rs`). No
PC foram cobertos: 10 sistemas virando cartão com `metadata.json`, `capa.png`
do console, script executável e marca `.giochi-rom`; poda ao remover a ROM ou o
core; aviso de core/wrapper/BIOS/assets ausentes; extensão ambígua; caminho com
espaço e apóstrofo executando o wrapper com `--controle` e `--rodar`; e
`scripts/verificar-capas.mjs` passou a conferir 2 cartões na aba Apps (sem os
cores) e 10 cartões de ROM na aba Jogos. **Não medido no X55** nesta rodada (o
aparelho não foi alcançado): abrir um cartão de ROM no aparelho e o caminho
`giochi-retro --rodar` com o cfg real do sistema.

Ainda **não** foi medido com o aparelho na mão:

- PS2 com BIOS e um jogo rodando: faltou a BIOS e as extensões GLES que o
  LRPS2 exige (`GL_EXT_shader_io_blocks`, `glDrawElementsBaseVertex`) não foram
  lidas no panfrost;
- Flycast com um jogo indo até o menu/partida; só o boot do REIOS com o Crazy
  Taxi 2 foi medido;
- Azahar com jogo comercial ou 3D (o número é do 3DShell, homebrew 2D);
- jogar uma ROM de NES, GBA, Mega Drive e N64 do começo ao fim pelo cartão;
- N64 com jogo 3D — o core está instalado, mas o desempenho não foi medido;
- um jogo de PSP aberto pelo **cartão** (o menu abre; o jogo pelo comando
  `giochi-psp --rodar` foi o que se testou antes);
- modo DSi do melonDS e save state/save de cartucho num ciclo completo;
- outros aparelhos além do X55.

## 10. Créditos e licenças

| Projeto | Onde | Licença |
| --- | --- | --- |
| RetroArch / libretro | [github.com/libretro/RetroArch](https://github.com/libretro/RetroArch) | GPL-3.0 |
| PPSSPP | [github.com/hrydgard/ppsspp](https://github.com/hrydgard/ppsspp) | GPL-2.0-or-later |
| parallel-n64 | [github.com/libretro/parallel-n64](https://github.com/libretro/parallel-n64) | GPL-2.0-or-later |
| melonDS | [github.com/libretro/melonDS](https://github.com/libretro/melonDS) | GPL-3.0-or-later |
| FCEUmm | [github.com/libretro/libretro-fceumm](https://github.com/libretro/libretro-fceumm) | GPL-2.0 |
| mGBA | [github.com/libretro/mgba](https://github.com/libretro/mgba) | MPL-2.0 |
| Genesis Plus GX | [github.com/libretro/genesis-plus-gx](https://github.com/libretro/genesis-plus-gx) | licença não comercial |
| Flycast / parallel-dc | [github.com/libretro/parallel-dc](https://github.com/libretro/parallel-dc) | GPL-2.0 |
| ScummVM | [github.com/libretro/scummvm](https://github.com/libretro/scummvm) | GPL-3.0-or-later |
| PCSX2 / LRPS2 | [github.com/libretro/pcsx2](https://github.com/libretro/pcsx2) | GPL-3.0-or-later |
| Azahar | [github.com/azahar-emu/azahar](https://github.com/azahar-emu/azahar) | GPL-3.0 |

Os emuladores e os cores não são obra da Giochi e não vão para a imagem
assinada; o que este repositório faz é baixá-los, conferir integridade,
instalar em `/user` e materializar o cartão com crédito no
`metadata.json` e no próprio script.
