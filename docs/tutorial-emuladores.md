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
- Depois de instalados, eles **aparecem na aba Apps** do launcher, cada um com
  seu ícone e seu cartão. Não é preciso reiniciar o console.
- Tudo abaixo foi medido no **X55** em 20/12/2026, com a matriz nova de
  emuladores medida em 22/12/2026. Em outro aparelho, as mesmas telas e pastas
  existem; a rotação da tela é ajustada pelo sistema.
- O **RetroArch** atual é o **r5** (`1.22.2-r5`). Ele aceita o contexto OpenGL ES
  3.1 que o core de PlayStation 2 pede e traz `video_context_driver` vazio no
  cfg do sistema, o que evita o `gl_sdl` do cfg do usuário quebrar o `glcore` do
  ScummVM. Atualize o RetroArch junto com os cores novos.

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
| `scummvm` | **ScummVM** | Core `ScummVM` para RetroArch; abre pastas de dados ou arquivos `.scummvm`. | GPL-3.0-or-later | `retroarch` (r5) |
| `ps2` | **PlayStation 2** | Core `LRPS2/PCSX2` para RetroArch; exige a **BIOS do PS2**. | GPL-3.0-or-later | `retroarch` (r5) e BIOS |
| `3ds` | **Nintendo 3DS** | Core `Azahar` para RetroArch em **renderizador de software** (não usa a GPU). | GPL-3.0 | `retroarch` |

Os cores **não** têm runtime próprio: todos rodam pelo RetroArch. Por isso o
instalador recusa um core enquanto o `retroarch` não estiver instalado, e o
launcher só mostra o cartão de um core quando acha os dois (o RetroArch e o
arquivo `.so` do core em `/user/retroarch/cores`).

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

Para atualizar o RetroArch r4 para o r5, rode o mesmo comando de instalação do
`retroarch`; o pacote novo vai por cima e o `giochi-retro --instalar` troca o
runtime **e** o cfg do sistema (com `video_context_driver = ""`).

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
bash scripts/aparelho.sh emulador ppsspp --arquivo ppsspp-2.0.1-aarch64-r1.tar.gz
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

Depois que a instalação termina, o launcher **cria os cartões sozinho** em
`/user/apps/<id>/` e mostra cada emulador como um ícone na aba **Apps**:

| id | Título no cartão | Ícone |
| --- | --- | --- |
| `retroarch` | RetroArch | letra **R** com anéis laranja |
| `ppsspp` | PPSSPP | portátil azul com a tela **PSP** |
| `n64` | Nintendo 64 | **N64** com faixas coloridas |
| `nds` | Nintendo DS | duas telas empilhadas turquesa/azul |
| `nes` | NES | controle cinza e vermelho com **NES** |
| `gba` | Game Boy Advance | portátil roxo com a tela **GBA** |
| `megadrive` | Mega Drive | **16 BIT** em azul, amarelo e vermelho |
| `dc` | Dreamcast | espiral laranja com **DC** |
| `scummvm` | ScummVM | janela de aventura verde-azul com **SCUMMVM** |
| `ps2` | PlayStation 2 | faixas azuis com **PS2** e console estilizado |
| `3ds` | Nintendo 3DS | duas telas empilhadas com **3DS** |

O launcher revisa o disco a cada **2 segundos**: se o emulador for instalado com
ele aberto, o cartão aparece na hora, sem reiniciar. O log do launcher confirma
o que entrou (`catálogo: entrou o app «retroarch»`).

Para abrir:

1. Pressione **L1** ou **R1** até chegar à aba **Apps**.
2. Use o direcional para destacar o ícone do emulador.
3. Pressione **A**.

Cada cartão tem um script próprio, que já prepara o ambiente do aparelho:

- **RetroArch** e os **cores do RetroArch** abrem com o driver `gl` +
  `gl_sdl`, que usa o SDL2 e respeita a rotação da tela do X55; o cfg base do
  pacote (`/user/retroarch/bin/retroarch.cfg`, no r5 com
  `video_context_driver = ""`) é mantido e recebe um overlay do cartão (driver
  de vídeo e contexto);
- os cores abrem o RetroArch já com o core carregado (`-L`), prontos para
  carregar uma ROM pelo menu;
- **PPSSPP** abre o menu com `HOME=/user/ppsspp`, roda de dentro de
  `/user/ppsspp` (para achar os assets e não abrir sem texto), carrega o SDL3
  de `/user/ppsspp/lib` e aplica a rotação lida de `/etc/giochi/rotacao`;
- **Dreamcast, ScummVM, PlayStation 2 e Nintendo 3DS** são cores libretro como
  os outros: abrem o RetroArch com `-L` no `.so` do core e o mesmo overlay `gl`
  + `gl_sdl`. O core de 3DS (Azahar) desenha em **software** — o RetroArch
  continua usando o SDL2 para apresentar e girar o quadro;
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
```

A saída mostra quantos emuladores foram encontrados, quantos cartões foram
criados/atualizados e as pastas sincronizadas. O mesmo comando existe no
Star Dust.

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

Dentro do RetroArch, use **Load Content** no menu para navegar até a pasta
onde a ROM foi copiada. O menu do RetroArch não usa uma pasta fixa de conteúdo;
ele abre o navegador de arquivos a partir do sistema de arquivos. A pasta
`/roms` é um atalho (symlink) para `/user`, então `/roms/roms/nes/` e
`/user/roms/nes/` são o mesmo lugar visto de dois jeitos.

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
runtime. O caminho definitivo é o RetroArch **r5**.

### 7.2 Atualizar um emulador

Rode o mesmo comando de instalação de novo (`aparelho.sh emulador <id>`). Ele
baixa o pacote atual do catálogo, confere o `sha256`, instala por cima e o
launcher atualiza o cartão na próxima revisão. Se o arquivo já estiver igual, a
sincronização do cartão não reescreve nada.

Para atualizar o RetroArch, rode `aparelho.sh emulador retroarch`: o catálogo
aponta para o **r5** e o `giochi-retro --instalar` substitui o runtime e o cfg.
Os cores novos (Flycast GLES3, ScummVM, PCSX2 e Azahar) foram fixados nos hashes
da release `emuladores-1` em 22/12/2026; se um core do buildbot mudar de noite
no upstream, o pacote da Giochi continua o mesmo que foi medido.

### 7.3 Remover

Remova a pasta do runtime e depois peça ao launcher para sincronizar (ou
reinicie o console):

```bash
ssh root@10.55.0.2 'rm -rf /user/retroarch'
# o cartão do RetroArch e o de todos os cores saem na próxima revisão (2 s)
# para remover só um core:
ssh root@10.55.0.2 'rm -f /user/retroarch/cores/mgba_libretro.so'
ssh root@10.55.0.2 'rm -f /user/retroarch/cores/flycast_gles_libretro.so'
ssh root@10.55.0.2 'rm -f /user/retroarch/cores/scummvm_libretro.so'
ssh root@10.55.0.2 'rm -f /user/retroarch/cores/pcsx2_libretro.so'
ssh root@10.55.0.2 'rm -f /user/retroarch/cores/azahar_libretro.so'
```

O launcher apaga somente os cartões que ele mesmo criou (os que têm
`.giochi-emulador`), não pastas de jogos ou apps instalados por outros meios.

## 8. Problemas comuns

| Sintoma | O que provavelmente é | O que fazer |
| --- | --- | --- |
| Instalei e o ícone não aparece na aba Apps | O launcher ainda não revisou o disco (espera até 2 s) ou a instalação falhou no meio | Rode `bash scripts/aparelho.sh emuladores` e depois `giochi-launcher --sincronizar-emuladores` (veja a seção 3.1) |
| O cartão aparece, mas não abre | O runtime foi apagado ou está sem `+x` / sem ELF aarch64 | Rode `giochi-retro --status` ou `giochi-psp --status` e reinstale com `aparelho.sh emulador <id>` |
| Tela preta ou "Error when switching mode" | Outro processo está segurando `/dev/dri/card0` (emulador órfão de execução anterior) | Feche o jogo pelo launcher ou `kill <pid>` do processo indicado no log; o DRM é exclusivo |
| Menu do RetroArch em pé/vertical no X55 | O cartão não usou o overlay `gl` + `gl_sdl` | Reinstale o cartão rodando `--sincronizar-emuladores`; o overlay fica em `/user/apps/retroarch/emulador.cfg` |
| Jogo abre sem controle | O mapa do controle ficou para trás (mudou o índice do pad) | `giochi-retro --controle` ou `giochi-psp --controle`; abra de novo pelo cartão |
| Botão A e B trocados | O SDL montou o mapa automático em vez do mapa do projeto | Confira `/etc/giochi/gamecontrollerdb.txt` e rode o `--controle` do wrapper |
| PPSSPP sem texto ou "Failed to load font_atlas" | O PPSSPP foi aberto fora de `/user/ppsspp` | Abra pelo cartão do launcher (o script faz `cd /user/ppsspp`) |
| Core de NDS não abre | Falta o `retroarch` ou o `melonDS` não foi configurado | Instale o `retroarch`, depois `aparelho.sh emulador nds`; rode `giochi-ds --status` |
| Core de NDS não responde ao toque | O modo de toque do melonDS não é `Joystick` | `giochi-ds --touch Joystick` (stick direito move o cursor, R3 toca) |
| PS2 para em `Could not find any valid PS2 BIOS File` | A BIOS do PS2 não está em `/user/retroarch/.config/retroarch/system/pcsx2/bios` (ela não vem na imagem nem no pacote) | Copie um dump legal do seu PS2 (ex.: `SCPH-*.bin`) para essa pasta; `giochi-ps2 --status` diz se a BIOS está presente |
| PS2 carrega o core mas cai no software | RetroArch r4 não aceita o contexto OpenGL ES 3.1 do LRPS2 | Instale o RetroArch **r5**: `aparelho.sh emulador retroarch`; confira com `giochi-retro --status` |
| ScummVM morre com `GLSL 0.00 is not supported` | `video_context_driver = "gl_sdl"` herdado do cfg do usuário vazou para o `glcore` | Instale o RetroArch r5 (cfg do sistema com `video_context_driver = ""`) ou rode `giochi-retro --cores`; no cartão do launcher o overlay `gl` + `gl_sdl` próprio já vence |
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
- **RetroArch r5** — `--enable-opengles3_1` e `video_context_driver = ""` no
  cfg do sistema; os cores novos foram instalados por
  `giochi-retro --instalar-core` e o r5 por `giochi-retro --instalar`.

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
