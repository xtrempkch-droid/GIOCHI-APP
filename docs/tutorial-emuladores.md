# Tutorial — emuladores de terceiro no Giochi

Este tutorial explica como instalar, abrir e configurar os emuladores que o
Giochi suporta: **RetroArch**, **PPSSPP** e os cores libretro (Nintendo 64,
Nintendo DS, NES, Game Boy Advance e Mega Drive).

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
- Tudo abaixo foi medido no **X55** em 20/12/2026. Em outro aparelho, as
  mesmas telas e pastas existem; a rotação da tela é ajustada pelo sistema.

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

Os cores **não** têm runtime próprio: todos rodam pelo RetroArch. Por isso o
instalador recusa um core enquanto o `retroarch` não estiver instalado, e o
launcher só mostra o cartão de um core quando acha os dois (o RetroArch e o
arquivo `.so` do core em `/user/retroarch/cores`).

## 2. Como instalar

### 2.1 Pelo painel no PC (recomendado)

1. Abra o painel no PC (`app/pc/painel/bin/giochi-painel`) e conecte o console
   pelo cabo USB ou pela rede.
2. Vá até a seção **Console** e encontre o bloco **Emuladores**.
3. Cada item mostra `instalado` ou `não instalado`. Clique em
   **Instalar no console** no emulador desejado.
4. Para os cores, instale primeiro o **RetroArch**. Depois instale `n64`,
   `nds`, `nes`, `gba` ou `megadrive` na ordem que quiser.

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
```

Cada comando:

- baixa o pacote **no PC** e confere o `sha256` antes de enviar;
- envia para `/user/.emuladores` e chama o instalador do sistema
  (`giochi-retro --instalar`, `giochi-psp --instalar`) ou extrai o core em
  `/user/retroarch/cores`;
- apaga o pacote temporário do console no fim;
- confere o marcador de instalação (`/user/retroarch/bin/retroarch`,
  `/user/ppsspp/bin/PPSSPPSDL` ou o `.so` do core).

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
  (`giochi-retro`, `giochi-psp` ou `giochi-ds`) — imagens antigas demais para
  o emulador;
- não há espaço livre em `/user`;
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
  pacote (`/user/retroarch/bin/retroarch.cfg`) é mantido e recebe um overlay do
  cartão (driver de vídeo e contexto);
- os cores abrem o RetroArch já com o core carregado (`-L`), prontos para
  carregar uma ROM pelo menu;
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

As pastas de `/user/roms/` não existem de fábrica: crie apenas a do sistema que
vai usar, por exemplo:

```bash
ssh root@10.55.0.2 'mkdir -p /user/roms/nes /user/ppsspp/jogos /user/roms/ds'
scp meu-jogo.nes root@10.55.0.2:/user/roms/nes/
scp jogo.iso root@10.55.0.2:/user/ppsspp/jogos/
```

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
```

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
| Sair de um jogo travado | Segure **Start + B** por 1,5 s: o launcher mata o filho |
| Dormir ou acordar | Toque em **Power** (ou o botão de energia) |
| Volume | Botões de volume continuam controlando o mixer real |

No app **Música**, o mesmo esquema de controle vale. Se um botão parecer
trocado no RetroArch ou no PPSSPP, rode no console:

```bash
giochi-retro --controle
giochi-psp --controle
```

Isso reescreve o mapa do controle para o índice atual do pad virtual. Os
cartões fazem isso automaticamente antes de abrir, mas os comandos servem para
conferir ou corrigir sem abrir a interface.

## 6. Onde ficam configuração, saves e logs

| O que | Onde |
| --- | --- |
| Runtime do RetroArch | `/user/retroarch/bin/retroarch` |
| Config do RetroArch | `/user/retroarch/bin/retroarch.cfg` |
| Cores libretro | `/user/retroarch/cores/*.so` |
| Configuração do usuário (RetroArch) | `/user/retroarch/.config/retroarch/` |
| Saves do RetroArch | junto das ROMs e em `/user/retroarch/.config/retroarch/` |
| Runtime do PPSSPP | `/user/ppsspp/bin/PPSSPPSDL` |
| Jogos do PPSSPP | `/user/ppsspp/jogos/` |
| Config/saves do PPSSPP | `/user/ppsspp/.config/ppsspp/` |
| Config do melonDS (`giochi-ds`) | `/user/retroarch/.config/retroarch/config/melonDS/melonDS.opt` |
| Log do RetroArch | `/user/.giochi/retroarch.log` |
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
```

O `--status` de cada wrapper verifica o binário, as dependências, o controle e,
no caso do RetroArch, o driver de vídeo e o Core Downloader.

### 7.2 Atualizar um emulador

Rode o mesmo comando de instalação de novo (`aparelho.sh emulador <id>`). Ele
baixa o pacote atual do catálogo, confere o `sha256`, instala por cima e o
launcher atualiza o cartão na próxima revisão. Se o arquivo já estiver igual, a
sincronização do cartão não reescreve nada.

### 7.3 Remover

Remova a pasta do runtime e depois peça ao launcher para sincronizar (ou
reinicie o console):

```bash
ssh root@10.55.0.2 'rm -rf /user/retroarch'
# o cartão do RetroArch e o de todos os cores saem na próxima revisão (2 s)
# para remover só um core:
ssh root@10.55.0.2 'rm -f /user/retroarch/cores/mgba_libretro.so'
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
| `aparelho.sh emulador` recusa "não é uma partição montada" | `/user` não subiu | Ligue o console normalmente ou rode `/etc/init.d/S20userdata start` por SSH |
| Falta uma ferramenta do sistema | A imagem é anterior a 03/12/2026 | Atualize a imagem do console; o emulador depende de `giochi-retro`/`giochi-psp`/`giochi-ds` em `/usr/bin` |
| Erro de SHA-256 ao baixar | O pacote baixado está corrompido ou o catálogo mudou | Tente de novo com `aparelho.sh emulador <id>`; não instale ignorando o erro |

## 9. O que foi medido — e o que ainda não foi

Testado no X55 em 20/12/2026:

- instalação dos sete itens pelo PC, com `sha256` conferido: `retroarch`,
  `ppsspp`, `n64`, `nds`, `nes`, `gba` e `megadrive`;
- `giochi-retro --status`, `giochi-psp --status` e `giochi-ds --status` com
  estado pronto;
- os cartões com ícone na aba Apps, abertos pelo launcher, e o launcher
  descobrindo os emuladores nos 2 s seguintes à instalação;
- a gravação dos cartões em `/user/apps` com `metadata.json`, `capa.png`,
  script de entrada executável e marca `.giochi-emulador`.

Ainda **não** foi medido com o aparelho na mão:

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

Os emuladores e os cores não são obra da Giochi e não vão para a imagem
assinada; o que este repositório faz é baixá-los, conferir integridade,
instalar em `/user` e materializar o cartão com crédito no
`metadata.json` e no próprio script.
