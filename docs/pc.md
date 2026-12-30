# Programas de PC: forge, store, painel e loja

> Medido em 06/11/2026. **Os três sistemas: executados no GitHub Actions** —
> run `42214382640`, commit `f12051e`, sete jobs verdes incluindo macOS e
> Windows. Ver [o que está provado](#o-que-está-provado-e-o-que-não-está).

> **O Giochi é um sistema de console portátil.** Os programas de `app/pc/` são a
> única menção de PC neste repositório, junto com o Giochi System para x86_64
> (que é de outro repositório). Eles rodam em Windows, macOS e Linux, e servem
> ao **console**: empacotam, compram e entregam em `/user/apps`. Nada aqui vende
> ou executa jogo de PC. A regra completa está no `AGENTS.md` §1.0.

Quatro **programas** com `distribution: "host"` rodam no computador do usuário,
não no console. Três são Python (`.pyz`); o quarto é nativo.

| Pasta | Nome | Tipo | O que faz |
| --- | --- | --- | --- |
| `app/pc/forge` | Giochi Forge | programa, CLI (Python) | classifica e empacota em `.giochi` assinado |
| `app/pc/store` | Giochi Store | programa, CLI (Python) | baixa, confere e **copia** o pacote para o cartão |
| `app/pc/painel` | Giochi Painel | programa, web local (Python) | interface: classifica, empacota e **envia** por SSH |
| `app/pc/loja` | Giochi Loja | programa, GUI (Rust + SDL2) | loja gráfica: catálogo, licença e entrega |

> **`store` × `loja` não são sinônimos neste repositório.** `store` é o nome da
> pasta do programa de **linha de comando**; `loja` é o da **interface
> gráfica**. Em português os dois dariam "loja", e era essa a confusão: a doc
> chamava `app/pc/store` de "loja CLI" e `app/pc/loja` de "loja gráfica", então
> "a loja" não dizia qual dos dois. **Use o nome da pasta** (`store`, `loja`) ou
> o tipo (`a CLI`, `a GUI`).

A divisão entre `store` e `loja` é de **público**, não de função: a CLI serve
script e CI, a GUI serve pessoa. As duas leem o **mesmo formato** de catálogo;
quem escreve é o backend, nunca um cliente.

```text
PC do usuário                                  aparelho
─────────────                                  ────────
giochi-store  ── baixa/paga ──►  .giochi  ──►  /user/apps/<slug>/
giochi-forge  ── classifica e empacota ──► .giochi
```

Nenhum dos dois vai para a imagem do aparelho, e o catálogo do console os exclui
por isso mesmo:

```text
$ node scripts/gerar-catalogo.mjs --lista
  forge   distribution host: roda no PC, não vai para o aparelho
  store   distribution host: roda no PC, não vai para o aparelho
```

## O que roda no console vindo da loja — e o que não roda

Duas classes de jogo chegam pelo itch.io e **não** abrem neste console. As duas
foram medidas em 01/12/2026 no X55, e o programa de PC avisa sobre a primeira:

| Classe | Como se reconhece | O que acontece | Tem saída? |
| --- | --- | --- | --- |
| **Electron/Chromium** | `chrome-sandbox` + `icudtl.dat` + `resources/app.asar` | instala, cria cartão, e falha no loader: `libnspr4.so: cannot open` (20 bibliotecas ausentes) | **não** — o Chromium não desenha em KMS/DRM |
| **RetroArch** (família libretro) | o port chama `retroarch -L …` | `retroarch: not found` | **sim** — a loja baixa o runtime (`giochi-store emuladores` e `aparelho.sh emulador retroarch`); mora em `/user`, não na imagem |
| **pyglet / arcade** (jogo Python com janela) | `import pyglet` / `import arcade` no código | `ImportError: Library "GL" not found` | **não hoje** — o pyglet não tem backend KMSDRM nem link GL por EGL ([pyglet.md](pyglet.md)) |

O importador **detecta a assinatura do Electron** e devolve `electron: true` com
a frase do motivo; a tela mostra em vermelho antes de instalar. Não recusa — o
pacote é gerado —, mas ninguém descobre o problema depois de mover 300 MB.
Detalhe medido: [retroarch.md](retroarch.md) §7.

O que roda: jogo **nativo** com ELF aarch64 (o SuperTuxKart, o Terra), port do
PortMaster que use LÖVE, jogo Python com **`pygame`** (é SDL2), e apps Giochi.
Um entrypoint Python puro também roda — medido: o launcher executa e o processo
sai com código 0.

## O que existe hoje

| Peça | Onde | Estado |
| --- | --- | --- |
| `giochi-store` / `giochi-forge` | `app/*/bin/` | lançador POSIX: roda o módulo de `../src` |
| `giochi-painel` | `app/pc/painel/bin/` | idem; abre a interface web em `127.0.0.1:8710` |
| `.pyz` (um arquivo, três sistemas) | `dist/pc/` | gerado por `scripts/empacotar-pc.mjs` |
| `.sh` e `.cmd` | `dist/pc/` | atalhos por sistema |
| `SHA256SUMS` | `dist/pc/` | o que o usuário confere antes de rodar |
| Workflow matriz | `.github/workflows/pc-apps.yml` | empacota uma vez, **executa** nos três |

## Por que `.pyz` e não PyInstaller

Os dois apps usam **só a biblioteca padrão** — nenhuma dependência de terceiro,
por decisão de projeto: a loja tem de funcionar numa máquina limpa, e um
`pip install` que falha atrás de proxy é o primeiro suporte que ninguém quer dar.

Isso muda a conta:

| | `.pyz` (zipapp) | PyInstaller |
| --- | --- | --- |
| artefatos | **um**, idêntico nos três sistemas | um por sistema **e** por arquitetura |
| precisa compilar no sistema | não | sim (matriz obrigatória) |
| determinístico | **sim**, com ZIP próprio | não |
| tamanho | ~14 KB | ~10 MB |
| precisa de Python instalado | **sim** (3.9+) | não |

A troca é explícita e está no produto: **quem tem Python roda um arquivo só;
quem não tem precisa do binário nativo.** Se a loja for distribuída para um
público sem Python, o passo seguinte é PyInstaller — o workflow já tem a matriz
pronta, e é uma etapa a mais no job `empacotar`.

## Multiplataforma: até onde vai, e onde para

"Multiplataforma" aqui tem de ser medido, não prometido. O que existe:

| Plataforma | `forge`/`store`/`painel` (`.pyz`) | `loja` (Rust+SDL2) | Interface web (HTML) |
| --- | --- | --- | --- |
| Windows | **provado** no CI (`windows-2022`) | **provado** (`loja.yml`) | sim |
| macOS (arm64) | **provado** (`macos-15`) | **provado**, com `codesign` | sim |
| Linux (x86-64) | **provado**, inclusive **Python 3.9** (o piso) | **provado** | sim |
| Android | **não** | **não** (SDL2 existe; falta o empacotamento APK + NDK) | **sim** — é só abrir a página |
| iOS | **não** | **não** (exige Xcode, assinatura e revisão da App Store) | **sim**, em Safari |

Por que o `.pyz` não vai para o celular: ele **não é** um binário — é código
Python que precisa de um interpretador. Em Android daria para embarcar um
(Chaquopy/BeeWare) ao custo de um APK grande e de um segundo caminho de build;
em iOS o interpretador embarcado é permitido, mas a loja da Apple restringe o que
ele pode executar e a conta de desenvolvedor é obrigatória.

### O que isso significa para a decisão da loja

**A interface web é a única forma barata de estar nos cinco sistemas.** O mesmo
HTML/CSS/JS do `painel` abre em Windows, macOS, Linux, Android e iOS sem build
por plataforma. O que muda é o que ele **consegue** fazer:

| Onde | Consulta catálogo | Empacota | Instala no console |
| --- | --- | --- | --- |
| desktop, com o painel rodando | sim | sim | sim (via `aparelho.sh instalar-pacote`) |
| celular, sem backend local | sim (catálogo estático) | **não** | **não** |

Escrever num cartão SD a partir do navegador do celular não é possível; e em iOS
não há acesso a sistema de arquivos. Então o celular é **companheiro de
consulta**, não estação de instalação. Declarar o contrário seria a promessa que
este repositório evita.

O caminho nativo em cada plataforma (Rust com SDL2 no Android via NDK; iOS com
Xcode e assinatura) é possível e está fora de escopo: cada um é um projeto com
seu próprio CI, e nenhum dos dois resolve "instalar no console" — que é trabalho
de sistema de arquivos, onde o desktop já ganha.

## Como gerar

```bash
node scripts/empacotar-pc.mjs              # os dois apps em dist/pc/
node scripts/empacotar-pc.mjs --app store  # só um
```

```text
giochi-store.pyz
  tamanho:  14032 bytes
  sha256:   90315c6bcc7517a45d91c1b021c55f29be71d6c9552383639656db0deb4968fd
giochi-forge.pyz
  tamanho:  13704 bytes
  sha256:   12a86742dc3cbdc82746b24d707a28e5e37fe2866b67547409c72600a50f435b
```

Rodar duas vezes dá o **mesmo SHA-256**. Isso não é detalhe: o checksum publicado
identifica o conteúdo, e o `zipapp` oficial do Python não serve aqui porque grava
o `mtime` de cada arquivo de origem. O ZIP é escrito à mão em
`scripts/lib/zip.mjs`, com data fixa e ordem por caminho — é a mesma razão pela
qual o `.giochi` usa um `tar` escrito à mão.

## Como usar em cada sistema

### Linux e macOS

```bash
python3 giochi-forge.pyz --version
./giochi-forge.sh --version          # o atalho faz o mesmo, com o Python do PATH
```

Do repositório clonado, sem empacotar nada:

```bash
app/pc/forge/bin/giochi-forge --version
```

### Windows

```bat
py -3 giochi-store.pyz --help
giochi-store.cmd --help
```

O `.cmd` tenta `py` (o lançador oficial) e depois `python`, e diz o que instalar
se nenhum dos dois existir — um duplo-clique que abre e fecha sem texto é o pior
resultado possível. **Ele não executa `sh`**, e por isso o `bin/` do repositório
não serve no Windows: ali o caminho é o artefato da release.

### Conferir antes de rodar

```bash
sha256sum -c SHA256SUMS           # Linux
shasum -a 256 -c SHA256SUMS       # macOS
certutil -hashfile giochi-store.pyz SHA256   # Windows
```

## Assinado e sideload: o que a interface precisa distinguir

O catálogo da loja é assinado com **duas chaves**, e o que não foi assinado por
elas não pode aparecer com o mesmo selo. Duas regras mecânicas, e nenhuma delas
depende de alguém lembrar:

| Regra | Onde | O que ela impede |
| --- | --- | --- |
| `.sig` de **64 bytes** ao lado do `.giochi` = `origem: loja`; sem ele = `sideload` | `catalogo.tem_assinatura` | um `.sig` em base64 (89 caracteres) passando por assinado |
| artefato de terceiro vai para a chave **`sideload`** do `store.json`, nunca para `itens` | `sideload.ler` | o PortMaster (GPL dentro, `.zip` sem assinatura) aparecendo como conteúdo da loja |

```bash
# o que veio assinado, e o que foi copiado à mão
giochi-store listar --src dist/pacotes
#   App Nativo de Teste   1.0.0  native   10 KB  loja
#   PortMaster                                        24065 KB  TERCEIRO (sem .sig) -> ports
#   (a segunda linha vem do `sideload.json`: a pasta tinha só o manifesto e a
#    resposta era `nenhum .giochi`, o que é verdade e engana — o item existia)

# sideload não entra sem confirmação explícita
giochi-store instalar --src dist/pacotes
#   SIDELOAD app-nativo.giochi   sem .sig — nao instala sem --aceitar-sideload
giochi-store instalar --src dist/pacotes --aceitar-sideload

# e o artefato de terceiro **em si** (o PortMaster.zip): baixa, confere e extrai
giochi-store terceiros --listar --src dist/pacotes      # o que ele declara
giochi-store terceiros --src dist/pacotes --ponto /media/$USER/GIOCHI_USER
```

O `terceiros` existe porque `instalar` só lê `.giochi`, e um item de terceiro é
uma **URL**. Durante um mês o manifesto declarava `url`/`sha256` e nada baixava:
a instrução era copiar o `sideload.json` e rodar `instalar --aceitar-sideload`,
que responde `nenhum .giochi` — verdade, e inútil. Hoje o download compara
**tamanho e sha256** e, se não bater, apaga o que baixou e recusa: sem
assinatura, o hash do manifesto é a única coisa que separa o artefato declarado
de qualquer coisa que o servidor devolva.

O manifesto de terceiro é um `sideload.json` ao lado dos pacotes, validado
**campo por campo**: `https` obrigatório (a loja recusa `http`), `sha256` de 64
hex, `licenca` e `aviso` não vazios, e campo desconhecido é **erro** — `sha` no
lugar de `sha256` seria ignorado em silêncio e o item passaria sem hash. O
PortMaster já está declarado em
[`app/pc/store/sideload.exemplo.json`](../app/pc/store/sideload.exemplo.json), com URL
e SHA-256 medidos; copie para `dist/pacotes/sideload.json`. O formato está em
[portmaster.md](portmaster.md) §7.

## Emuladores de terceiro: RetroArch, PPSSPP e cores (20/12/2026, matriz nova em 22/12/2026)

O Giochi System suporta **RetroArch** (`giochi-retro`), **PPSSPP**
(`giochi-psp`) e cores libretro (`giochi-ds`, `giochi-dc`, `giochi-scummvm`,
`giochi-ps2`, `giochi-3ds` e o Core Downloader). São todos de terceiros
(GPL/MPL), então não entram na imagem assinada: vivem em `/user`, que é a
partição de dados que sobrevive a regravar o cartão. O que a loja faz é o que
faltava — **baixar, conferir e entregar**.

O catálogo é
[`app/pc/store/src/giochi_store/emuladores.json`](../app/pc/store/src/giochi_store/emuladores.json)
e viaja dentro do `.pyz` (`importlib.resources`, como os estáticos do painel).
São doze itens:

| id | o que é | licença | onde cai em `/user` |
| --- | --- | --- | --- |
| `retroarch` | RetroArch 1.22.2 r6 (KMSDRM, GLES 3.1, `video_context_driver` vazio; ARMv8.0) | GPL-3.0 | `/user/retroarch` |
| `ppsspp` | PPSSPP 2.0.1 r3 (GLES2, SDL3 embutido; ARMv8.0) | GPL-2.0-or-later | `/user/ppsspp` |
| `n64` | core `parallel_n64_gles` (GLES3, r2 ARMv8.0) | GPL-2.0-or-later | `/user/retroarch/cores` |
| `nds` | core melonDS | GPL-3.0-or-later | `/user/retroarch/cores` |
| `nes` | core FCEUmm | GPL-2.0 | `/user/retroarch/cores` |
| `gba` | core mGBA | MPL-2.0 | `/user/retroarch/cores` |
| `megadrive` | core Genesis Plus GX | não comercial | `/user/retroarch/cores` |
| `dc` | core Flycast GLES3 próprio (Dreamcast; BIOS opcional via `reios`; r2 ARMv8.0) | GPL-2.0 | `/user/retroarch/cores` |
| `scummvm` | core ScummVM (~150 MB) | GPL-3.0-or-later | `/user/retroarch/cores` |
| `ps2` | core LRPS2/PCSX2 (exige BIOS do PS2) | GPL-3.0-or-later | `/user/retroarch/cores` |
| `3ds` | core Azahar em renderizador de software (sem GPU; r2 ARMv8.0) | GPL-3.0 | `/user/retroarch/cores` |
| `j2me` | Java ME (`.jar`/`.jad`) pelo core FreeJ2ME + `freej2me-lr.jar` + JRE 17 aarch64 (r3 ARMv8.0, 30/12/2026) | GPL-3.0-or-later | `/user/retroarch` |

Cada item declara **URL https, tamanho e sha256 fixos**, o nome do arquivo, o
formato (`tar`/`zip`), o marcador que prova a instalação (um ELF64 aarch64) e a
ferramenta do console que sabe instalar. O `retroarch` é o **r6** — a mesma
árvore do r5 (o r4 tinha `glcore`, a URL do buildbot e os diretórios em
`/user`, mas não aceitava o contexto OpenGL ES 3.1 que o LRPS2 (PS2) pede nem
trazia `video_context_driver = ""` no cfg do sistema; o `gl_sdl` herdado
quebrava o `glcore` do ScummVM com `GLSL 0.00 is not supported`) compilada com
o toolchain **ARMv8.0**, que roda no Cortex-A35 do R35S e no Cortex-A55 do
X55/X35H. É a mesma razão das revisões novas de `ppsspp` (r3), `n64` (r2), `dc`
(r2), `3ds` (r2) e `j2me` (r3): as revisões anteriores usavam o toolchain do
X55 (ARMv8.1) e morrem com **SIGILL** no R35S (`ldapr`/`ldadd*`/`cas*`…). O
`dc` usa o core GLES3 próprio (`flycast_gles_libretro.so`), porque o
`flycast_libretro.so` do buildbot pede GL de desktop e `libgomp.so.1`; o `3ds`
usa o `azahar_libretro.so` de software, porque o Citra do buildbot pede OpenGL
de desktop 4.3 e o GLES do Azahar pede ES 3.2 contra o ES 3.1 do panfrost. Os
pacotes ARMv8.0 estão na release
[`emuladores-2`](https://github.com/xtrempkch-droid/GIOCHI-APP/releases/tag/emuladores-2)
do GIOCHI-APP, com `.sha256` ao lado de cada um; os cores que não mudaram
(`nds`, `nes`, `gba`, `megadrive`, `scummvm`, `ps2`) continuam na
[`emuladores-1`](https://github.com/xtrempkch-droid/GIOCHI-APP/releases/tag/emuladores-1).
O `j2me` (FreeJ2ME) foi acrescentado em 29/12/2026 e recompilado para ARMv8.0
com o JRE 17 repacotado sem symlink/hardlink (r3, 30/12/2026): o pacote é
construído pelo GIOCHI-SYSTEM (`scripts/j2me-build.sh`, determinístico); o
detalhe do app está em [j2me.md](j2me.md). Vita3K e Cemu ficaram de fora:
os bloqueios gráficos medidos (Vulkan/GL 4.4/4.5, `libudev` no Cemu) estão em
`GIOCHI-SYSTEM/docs/emuladores.md`.

### Linha de comando

```bash
giochi-store emuladores --listar
#   3ds        Nintendo 3DS (Azahar, software)            9.9 MiB  GPL-3.0
#   dc         Dreamcast (Flycast GLES3)                  2.6 MiB  GPL-2.0
#   ...
#   scummvm    ScummVM                                   53.8 MiB  GPL-3.0-or-later

# pacote cru + .sha256 (para enviar ao console pelo aparelho.sh)
giochi-store emuladores --id retroarch --destino /tmp/emu

# extrair no layout de /user (cartão montado no PC; não instala o mapa do controle)
giochi-store emuladores --id dc --ponto /media/$USER/GIOCHI_USER

# usar o tarball do build irmão sem publicar antes (mesma conferência)
giochi-store emuladores --id ppsspp --arquivo \
  ../GIOCHI-SYSTEM/out/ppsspp/ppsspp-2.0.1-aarch64-r3.tar.gz --destino /tmp/emu
```

O download vai para o temporário **do próprio destino** (mesmo sistema de
arquivos) e é substituído no fim; um arquivo pela metade com o nome certo é pior
que ausente. No aparelho, o `aparelho.sh` envia o tarball para
**`/user/.emuladores/`** (partição de dados, nunca `/tmp`, que é tmpfs de
983 MB), onde a ferramenta do sistema o consome e apaga.

`--arquivo` é uma porta de entrada local, não uma porta dos fundos: o arquivo
passa pela mesma conferência de tamanho e sha256 do catálogo. Serve ao build do
repositório irmão (que ainda não tem release própria para PPSSPP/N64) e aos
testes sem rede.

### No console, uma ferramenta do sistema instala

```bash
bash scripts/aparelho.sh emuladores        # catálogo + o que já está em /user
bash scripts/aparelho.sh emulador retroarch
bash scripts/aparelho.sh emulador ppsspp
bash scripts/aparelho.sh emulador nds      # precisa do retroarch primeiro
bash scripts/aparelho.sh emulador dc
bash scripts/aparelho.sh emulador scummvm
bash scripts/aparelho.sh emulador ps2
bash scripts/aparelho.sh emulador 3ds
bash scripts/aparelho.sh emulador j2me     # core FreeJ2ME + jar + JRE 17 (45,7 MB)
```

O PC **não duplica** o que é do aparelho: quem instala o runtime é
`giochi-retro --instalar` / `giochi-psp --instalar`, que também escrevem o mapa
do controle no lugar certo (o índice do SDL, não o `jsN` do sysfs — §6.3), e o
`giochi-retro --cores` completa a URL do Core Downloader. Os cores são
extraídos em `/user/retroarch/cores` (o `melonDS` ainda chama
`giochi-ds --instalar` para escrever as opções Top/Bottom e touch; o `ps2`
chama `giochi-ps2 --instalar`, que imprime as instruções da BIOS). Os pacotes
`dc` e `3ds` trazem `retroarch/cores/` no tar e são extraídos na raiz de `/user`.
Antes de enviar, o script confere `/user` montado (não grava no rootfs), a
dependência (`retroarch`), a presença do wrapper do sistema que atende o core
(`giochi-dc`, `giochi-scummvm`, `giochi-ps2`, `giochi-3ds`, `giochi-j2me`) e o espaço livre.

O painel expõe o mesmo:

| Rota | O que faz |
| --- | --- |
| `GET /api/emuladores` | catálogo do `.pyz` (sem tocar no console) |
| `POST /api/console/emuladores` com `{"apenas_estado":true}` | catálogo + `instalado` lido dos marcadores em `/user`; **`null` quando o console não respondeu** (não medido ≠ ausente) |
| `POST /api/console/emuladores` com `{"id":"retroarch"}` | chama `aparelho.sh emulador retroarch` (mesma implementação da CLI) |

### O que foi medido no X55 — 20/12/2026

`aparelho.sh emulador` para `retroarch`, `ppsspp`, `n64`, `nds` e `gba`, com o
download real da release `emuladores-1` e hash conferido em todos:

```text
RetroArch:  giochi-retro --status → estado: pronto
            (runtime 1.22.2, driver glcore, controle mapeado: joypad 1, A = SDL 0)
PPSSPP:     giochi-psp --status → estado: pronto
            (versão 2.0.1, assets 34, SDL3/SDL3_ttf em lib/, controle device 10)
Nintendo DS: giochi-ds --status → core melonDS, tela Top/Bottom, touch Joystick
N64:        /user/retroarch/cores/parallel_n64_gles_libretro.so (ELF64 aarch64)
GBA:        /user/retroarch/cores/mgba_libretro.so (ELF64 aarch64)
```

O `aparelho.sh emuladores` lista `instalado`/`ausente` por id lendo os
marcadores em `/user`.

**Matriz nova (22/12/2026).** O Giochi System mediu no X55 o core Azahar em
software (homebrew 3DShell 400×480 a 13,7–14,5 fps; jogos 3D ficam lentos) e o
Flycast GLES3 abrindo Crazy Taxi 2 (`reios`, geometria 640×480, captura 720×540
no buffer retrato); o ScummVM abriu `/user/games/bass` em software a 1280×720; o
core LRPS2/PCSX2 (11 MB) instalou e o `--status` acusou a BIOS ausente, como
esperado. O RetroArch r5 e os cores foram instalados por
`giochi-retro --instalar` / `--instalar-core`; o `giochi-store emuladores`
baixa os cinco pacotes novos desta release com hash conferido (validado no PC).

### Emuladores ARMv8.0 no X55 — 30/12/2026

A release `emuladores-2` publicou os seis pacotes refeitos com o toolchain
ARMv8.0 (R35S + X55). O catálogo (`emuladores.json`) aponta para eles e a
conferência de tamanho/sha256 foi feita nas duas pontas:

- **PC**: `giochi-store emuladores --id n64 --destino` e `--id retroarch`
  baixaram da release `emuladores-2` os 2 423 000 B e 6 470 238 B declarados,
  com sha256 batendo (`edc19473…`, `7e76d462…`);
- **X55** (`giochi-store` + `aparelho.sh emulador`, download real e hash
  conferido): `retroarch` r6 → `giochi-retro --status` = pronto (runtime
  1.22.2, compilado contra o sysroot `r35s`); `n64` r2 extraído; `dc` r2 →
  `giochi-dc --status` = ok (core 33 552 840 B); `3ds` r2 → `giochi-3ds
  --status` = ok (core 35 607 888 B); `ppsspp` r3 → `giochi-psp --status` =
  pronto; `j2me` r3 → `giochi-j2me --status` = ok (JRE sem links, 46 583 734 B).

No **R35S** (Cortex-A35) o GIOCHI-SYSTEM mediu os seis pacotes abrindo e
animando (`GIOCHI-SYSTEM/docs/emuladores.md` §1.8), e repetiu a matriz no X55
(§1.9) — o mesmo pacote serve nos dois SoCs.

### No launcher: cartão com ícone na aba Apps (20/12/2026)

Instalar um emulador em `/user/retroarch` ou `/user/ppsspp` não o coloca em
`/user/apps`, que é onde o launcher varre os cartões. Por isso o launcher
materializa os cartões sozinho antes da detecção:
`app/device/launcher/crates/ui-sdl/src/emuladores.rs` (compartilhado com o Star
Dust por `#[path]`) cria `/user/apps/<id>/` com `metadata.json` (`kind: "app"`,
`category: "Emulador"`, `entrypoint: "bin/<id>"`, crédito e licença), o script
executável, o `capa.png` 320×320 (embutido no binário a partir de
`assets/emuladores/`, desenhado por `scripts/gerar-capas-emuladores.mjs`) e a
marca `.giochi-emulador`. O cartão é podado quando o emulador sai de `/user`, e
`/user/retroarch` + `/user/ppsspp` entraram na assinatura periódica do catálogo
para o ícone aparecer em até 2 s sem reiniciar.

Os cartões da aba Apps são só os **frontends**: `retroarch` e `ppsspp`. Os cores
libretro (`n64`, `nds`, `nes`, `gba`, `megadrive`, `dc`, `scummvm`, `ps2`,
`3ds`) **não** viram cartão de app: abrir um core sem conteúdo só levava ao
menu do RetroArch sem core carregado (o RetroArch ignora `-L` quando `--menu`
está junto). Um cartão de core de versão anterior é podado na próxima revisão
pela marca `.giochi-emulador`. O script do RetroArch usa `gl` + `gl_sdl`
(overlay `emulador.cfg` no cartão, porque o `glcore` do pacote não gira no X55)
e aponta `rgui_browser_directory = "/user"`; o do PPSSPP aplica
`InternalScreenRotation` e abre de dentro de `/user/ppsspp`.

No lugar dos cores, as **ROMs** viram cartões `kind: game` na aba Jogos:
`ui-sdl/src/roms.rs` varre `/user/roms/<sistema>`, `/user/ppsspp/jogos` e
`/user/games` e grava `/user/games/<slug>/` com `metadata.json` (`kind: game`,
`category` do console), `capa.png` (ícone do console em `assets/emuladores/`),
script executável e marca `.giochi-rom`. O script chama o wrapper do sistema
(`giochi-retro --rodar <core> <rom>`, `giochi-psp --rodar`, `giochi-ds --rodar`,
`giochi-dc --rodar`, `giochi-scummvm --rodar`, `giochi-ps2 --rodar` ou
`giochi-3ds --rodar`) com `--controle` antes. Só cria cartão quando o core e o
wrapper existem (e BIOS no PS2, assets no PPSSPP); a poda acompanha a remoção da
ROM ou do emulador. Os jogos J2ME (`.jar`/`.jad` avulsos em `/user/games`,
`/user/roms/j2me` e `/user/j2me`) seguem no mesmo padrão por
`ui-sdl/src/j2me.rs`, com script que chama `giochi-j2me --rodar <arquivo>`; ver
[j2me.md](j2me.md).

`scripts/verificar-capas.mjs` confere os 2 cartões da aba Apps (e reprova se
algum core aparecer lá) e os 10 cartões de ROM na aba Jogos, com `capa.png`
igual ao asset. O texto pronto para a página de ajuda do Giochi OS está em
[`docs/tutorial-emuladores.md`](tutorial-emuladores.md).

## Espaço: a pergunta é sobre `/user`, não sobre `/`

Desde 26/11/2026 `/user` é a **p3** (`GIOCHI_USER`), um device diferente do
rootfs. `df /` responde a pergunta errada nos dois sentidos — pode dizer que não
há espaço com a p3 vazia, e que há com a p3 cheia. O store pergunta ao
**destino**, que segue o caminho certo sem ninguém precisar lembrar do device:

```bash
giochi-store espaco                       # descobre o cartão/MTP
giochi-store espaco --games /media/eu/GIOCHI_USER/games
#   /media/eu/GIOCHI_USER/games
#     livre: 108.4 GiB
#     usado: 7.1 GiB de 115.5 GiB (6%)
#     (particao de dados em /user, nao o rootfs)
```

`instalar` confere o espaço **antes** de copiar e recusa quando não cabe:
encher a p3 no meio de um `copyfile` deixa um `.giochi` truncado com o nome
certo, que é pior que não copiar. O painel mostra o livre em cada destino e não
emite opinião sobre `/`.

## O workflow

`.github/workflows/pc-apps.yml`, dois jobs em série e um de publicação:

```text
empacotar (ubuntu)            executar (matriz)                  publicar
──────────────────            ──────────────────                  ────────
gera dist/pc/*.pyz            linux       Python 3.12             em tag de
confere determinismo          linux-3.9   Python 3.9 (o piso)     release,
publica o artefato            windows     Python 3.12             anexa tudo
                              macos       Python 3.12 (arm64)
```

**Por que um pacote e três execuções**, e não três pacotes: o `.pyz` é idêntico
byte a byte em qualquer sistema, então empacotar três vezes só produziria três
hashes para o mesmo código. O que muda de sistema para sistema é o que o Python
**faz** com ele — `pathlib` com `\`, `os.replace` entre volumes, CRLF no `print`,
permissão de execução no macOS. Isso não aparece num job que só roda
`ubuntu-latest`, então a matriz **executa**:

1. confere o `SHA256SUMS` publicado (o mesmo comando que o usuário faria);
2. abre os dois apps com `--help` — prova que o `zipimport` resolveu tudo;
3. o forge empacota um app de verdade (`tests/fixtures/app-nativo`);
4. o store lê o pacote que o forge acabou de fazer (um app consome o outro);
5. o store gera `store.json`;
6. roda o atalho do sistema (`.sh` no Unix, `.cmd` no Windows).

O passo 4 é o que pegou o defeito de 06/11/2026: o forge e o store tinham **duas
cópias** da lista de `runtime`, e as duas divergiam do schema. Hoje
`tests/consistencia-runtimes.test.mjs` exige que as quatro cópias concordem.

## O painel: interface web local

A loja e o forge são CLI, e conferir à mão o que eles respondem — num terminal,
com `--json`, lendo código de saída — não é o que um usuário faz. O painel é uma
página servida por `http.server`, sem framework e sem dependência de terceiro.

```bash
app/pc/painel/bin/giochi-painel            # http://127.0.0.1:8710
app/pc/painel/bin/giochi-painel --porta 9000 --sem-navegador
python3 dist/pc/giochi-painel.pyz       # a versão empacotada, igual
```

**O painel não reimplementa o forge nem o store**: ele chama. Classificar é
`giochi_forge.classify`, empacotar é `giochi_forge.package`, listar pacotes é
`giochi_store.catalogo`. Uma segunda cópia da regra de compatibilidade
envelheceria diferente da primeira — e a primeira é a que decide o que o usuário
pode comprar.

### Layout: topo fixo, seções navegáveis e cartões agrupados

Desde 24/12/2026 a página tem um topo fixo com o estado à direita, uma navegação
lateral por âncoras (`Console`, `Pacotes`, `Publicar app`, `itch.io`,
`Emuladores`) e os cartões em grade: **Console conectado** abre a página com o
formulário à esquerda e o resultado à direita; **Pacotes** e **Publicar app**
dividem a linha em telas largas; **itch.io** e **Emuladores e PortMaster** ocupam
a linha inteira (emuladores em grade de cartões). Abaixo de 1340 px os cartões se
empilham em uma coluna e abaixo de 900 px a navegação lateral vira uma faixa de
atalhos acima do conteúdo. Explicações longas ficam em `<details>` fechados,
sem esconder nenhum campo ou botão.

### Três decisões que vieram de erro real

1. **`importlib.resources`, não `Path(__file__)`.** Dentro de um `.pyz` não
   existe diretório ao lado do módulo: `__file__` aponta para dentro do zip e
   `Path.exists()` devolve `False`. Com `Path`, o painel empacotado serve **404
   na própria página** — e só depois de distribuído alguém descobriria.
2. **O `.pyz` do painel leva três pacotes.** Num zip não há `PYTHONPATH`, então
   `giochi_painel`, `giochi_forge` e `giochi_store` têm de estar dentro dele. É o
   campo `extras` de `ALVOS` em `scripts/empacotar-pc.mjs`, e dois testes
   reprovam se um dos três faltar — um lê o índice do zip, o outro **executa**.
3. **Só `127.0.0.1`, com o `Host` conferido.** Sem essa checagem, uma página
   qualquer resolve um domínio para o loopback e fala com o painel (*DNS
   rebinding*). Caminhos estáticos recusam `..` antes de tocar no disco.

### O que o painel faz, e o que ele ainda não faz

Desde 01/12/2026 ele **envia** — e diz qual modo instala:

| Modo | O que faz | Instala? |
| --- | --- | --- |
| `ssh` | chama `aparelho.sh instalar-pacote` (verifica → envia → extrai → republica) | **sim** |
| `cartao` | copia para `<cartão>/games` | **não** — nada no aparelho extrai sozinho |

Copiar sozinho não instala: o launcher procura diretórios em `/user/games` e
quem extrai é o `extrair-pacote.sh`.

A seção **Emuladores e PortMaster** também traz o bloco **Emuladores** (desde
20/12/2026, onze itens desde 22/12/2026): lista o catálogo com estado (`instalado` / `não
instalado` / `estado não medido`) e instala no clique via
`POST /api/console/emuladores` — o mesmo `aparelho.sh emulador` da CLI, sem uma
segunda implementação. O PortMaster fica na mesma seção, pelo mesmo motivo:
conteúdo de terceiro não vira `.giochi` assinado.

**A mensagem antiga mentia, e foi medido em 01/12/2026:** ela dizia "o aparelho
extrai no próximo boot". Não extrai — o `Giochi System` não tem serviço de init
que leia `.giochi`, e o `instalar-do-cartao` é um comando do **PC**. O arquivo
fica parado em `games/`, e o launcher nunca o vê. O modo cartão continua
existindo porque copiar sem cabo é útil; agora ele promete o que faz.

### Pacote em `dist/pacotes` **não** é app instalado

A pasta padrão de saída é `dist/pacotes`, e ela guarda **arquivos**. O launcher
lê **diretórios** em `/user/{apps,games}`. Entre um e outro há o `Enviar` — e
era exatamente aí que a tela deixava a dúvida: medido em 01/12/2026, o
`supertuxkart.giochi` estava lá desde o import e a pergunta foi "o jogo não
aparece no launcher".

Hoje a tabela ganhou a coluna **no console**, conferida por SSH (`GET
/api/instalados` lista `/user/{apps,games}` com `metadata.json`), com três
estados: `instalado`, `só arquivo` e `não conferido` (o console não respondeu —
que **não** é "não instalado").

### Espaço é conferido **antes** de mover o arquivo

O mesmo caso tinha um segundo problema: o pacote tem 803 MiB e o `/user` do
aparelho tinha 696 MiB livres. O `scp` levaria o arquivo inteiro para falhar no
`tar` com `no space left on device` — dezenas de minutos de cabo USB para uma
resposta que o painel tem numa linha. Agora `enviar` mede `df -Pk /user` por SSH
e recusa com os dois números. Quando a medida **falha**, ele tenta mesmo assim:
`None` é "não sei", e bloquear por falta de dado é pior que tentar.

### Achar o console: são **dois** caminhos, e a tela antiga só conhecia um

`giochi_store.destino` responde "onde eu copio arquivos": cartão montado pelo
udisks ou MTP pelo gvfs. Com o X55 ligado no cabo, porém, ele **não** aparece
como volume — o cabo dá uma **interface de rede** (`usb0` no aparelho, 10.55.0.2;
o PC fica com 10.55.0.1) e o ssh responde em meio segundo. Medido em 01/12/2026:
aparelho acessível por `ssh` e o painel dizendo "nenhum destino encontrado".

O painel agora pergunta aos dois (`GET /api/consoles`) e diz **qual** respondeu:

```text
consoles:  Powkiddy X55 · powkiddy-x55 · aarch64 · build main-2459559
           SSH root@10.55.0.2 · launcher rodando · 696.3 MiB livres de 702.0 MiB
cartoes:   (nenhum montado)
cabo:      conectado — enx0247494f4348 10.55.0.1/24
```

O campo `cabo` existe porque "não achei" e "o cabo não está plugado" levam a
remédios diferentes: sem ele, o usuário confere o cabo duas vezes à toa. Ele lê
`ip -4 -o addr` e a faixa `10.55.0.0/24`; sem o comando (Windows/macOS) fica
`null`, e `null` **não** é "cabo fora".

O botão **usar este console** leva o endereço achado para o campo **Console (IP)**
da seção **Console conectado** — digitar o IP de novo era o passo em que se
errava.

### Imagem recém-gravada: a chave não está lá, e `BatchMode` proíbe pedir senha

**Medido em 01/12/2026.** Regravar o cartão apaga `/root/.ssh/authorized_keys`
— o reflash troca a imagem inteira. Com `BatchMode=yes` (postura certa para
script) o ssh **não pede** senha, então o painel respondia "nenhum console
respondeu" com o aparelho a **0,5 s** de distância, e a tela mandava conferir o
cabo. O `aparelho.sh` já resolvia com `GIOCHI_SENHA`; o painel não tinha como
receber a senha de quem está na frente do aparelho.

A seção **Console conectado** ganhou um campo de senha e o botão **Instalar
minha chave**:

| situação | o que a tela mostra |
| --- | --- |
| chave deste PC no aparelho | selo verde **chave** |
| entrou com a senha digitada | selo amarelo **senha** + o aviso de que a chave falta |
| sem senha e sem chave | "nenhum console respondeu" + os endereços tentados |

O botão instala a chave pública de `~/.ssh/id_*.pub`, confere **pela chave** (não
pela senha — gravar e supor que funcionou é a ferramenta medindo a intenção) e
devolve o endereço já autenticado. A instalação é idempotente (`grep -qxF || >>`):
repetir não duplica linha e não apaga chave de outra máquina.

**A senha não é guardada.** Ela vai no cabeçalho `X-Giochi-Senha` (URL fica em
histórico, log de proxy e `Referer`) e, quando o `sshpass` não existe, num
arquivo `SSH_ASKPASS` temporário com `0700` que é **apagado** no `finally` do
mesmo processo. Senha em disco é credencial que sobra.

A senha padrão da imagem de desenvolvimento é `giochi-dev` — está em
[`checklist-imagem.md`](checklist-imagem.md) e no `build-device.sh` do
`GIOCHI-SYSTEM`. A tela a cita como dica quando a instalação falha; o campo
nasce vazio.

### Caminho relativo é do **repositório**, não do cwd

`dist/pacotes` digitado no painel significa o `dist/` do repositório. A primeira
versão resolvia contra o **cwd do processo**: aberto de `~/Downloads`, o mesmo
texto procurava `~/Downloads/dist/pacotes` e a tela dizia "pasta não encontrada"
com a pasta existindo ao lado do código. Agora relativo resolve pela raiz do
repositório (absoluto fica como está), e a mensagem de erro mostra onde se
procurou.

### "Não enviado" por causa da chave tem saída, e ela diz o que se perde

O caso mais comum: pacote assinado com a **chave do PC** (é o que
`empacotar.mjs` gera) chegando a um console que confere com
`/etc/giochi/loja-publica.pem`. A lista mostra `origem: loja` porque o `.sig`
existe; o console recusa porque a chave é outra.

A tela mostra a recusa com o motivo e oferece **enviar assim mesmo**. O que
acontece então, escrito na própria tela: a **estrutura** já foi conferida, a
**procedência** não. O pacote corrompido continua recusado — assinatura errada é
procedência, bytes errados são corrupção.

O que ele continua **sem** fazer: baixar de um servidor (isso é o `store`) e
guardar chave privada — recebe o caminho de uma existente e repassa ao
`sign_package`.

### O label do runner também envelhece

`macos-14` foi **aposentado em 02/11/2026**. Com o label morto o job não recebe
runner e é **cancelado em 1 segundo, sem nenhum passo** — o log fica vazio e a
leitura natural é "a matriz foi cancelada", não "não existe máquina". Agora é
`macos-15` (arm64, o Mac que o usuário tem hoje).

Vale como regra: um `cancelled` sem passos é **infraestrutura**, não código.
Antes de procurar defeito no app, verifique se o label ainda existe.

### O filtro de `paths` faz parte do teste

O workflow só roda quando um caminho listado muda. `app/pc/painel/**` ficou de fora
na primeira versão e a correção do 3.9 **não rodou** — o workflow que existe para
provar os programas de PC não era acionado por um deles. Um app fora do filtro é um
app sem CI, e o sintoma é silêncio, não falha.

## O que está provado, e o que não está

| Afirmação | Como foi verificado |
| --- | --- |
| os três `.pyz` rodam | **executado**, Linux, `python3` 3.14 |
| o painel serve página, estáticos e API | **executado**: `/`, `/app.js`, `/estilo.css`, `/itch-render.js`, `/api/aparelhos`, `/api/consoles`, `/api/emuladores` |
| a loja baixa e instala emuladores de terceiro | **executado** em 20/12/2026: `aparelho.sh emulador` instalou RetroArch (r4), PPSSPP 2.0.1, N64, NDS e GBA no X55 a partir da release `emuladores-1`; `giochi-retro/psp/ds --status` = pronto |
| o catálogo novo baixa e extrai os cinco pacotes | **executado** no PC em 22/12/2026: `giochi-store emuladores --arquivo <local> --ponto <dir>` para RetroArch r5, `dc`, `3ds`, `scummvm` e `ps2`, com tamanho e sha256 conferidos e marcador ELF64 aarch64; a instalação por `aparelho.sh` no X55 não foi repetida nesta rodada |
| o catálogo ARMv8.0 baixa da release `emuladores-2` e instala no X55 | **executado** em 30/12/2026: os seis pacotes (RetroArch r6, PPSSPP r3, N64 r2, Flycast r2, Azahar r2, FreeJ2ME r3) baixados com tamanho+sha256 conferidos e instalados por `aparelho.sh emulador`; `--status` de todos ok; o R35S foi medido pelo GIOCHI-SYSTEM (`docs/emuladores.md` §1.8) |
| o painel acha o console pelo cabo | **executado** em 01/12/2026: `/api/consoles` devolveu o X55 (`powkiddy-x55`, aarch64, 696 MiB livres) em 0,5 s |
| o painel entra numa imagem **sem a chave** | **executado** em 01/12/2026: `authorized_keys` apagado → `/api/consoles` sem senha devolveu 0; com `X-Giochi-Senha` devolveu o X55 com `auth: senha`; `POST /api/console/preparar` instalou a chave e a chamada seguinte voltou com `auth: chave` |
| o painel envia um jogo importado | **executado**: API key → coleção → `.giochi` → `/api/enviar` → extraído no aparelho e catálogo republicado |
| o painel recusa `Host` estrangeiro e `..` | **executado**: 403 e 404 |
| um `.giochi` assinado pelo painel verifica | **executado**: `openssl pkeyutl -verify` aceita |
| o forge empacota um jogo | **executado**: `av.giochi`, 81920 bytes, sha256 conferido |
| o store lê e cataloga | **executado**: `1 de 1 pacote(s) no catalogo` |
| o `.sh` funciona | **executado** |
| o empacotamento é reprodutível | **executado**: mesmo SHA-256 em duas rodadas |
| sintaxe compatível com 3.9 | **verificado**: `ast.parse(feature_version=(3, 9))` nos 12 arquivos |
| **roda no Windows** | **executado** no CI (`windows-2022`), 15 passos verdes |
| **roda no macOS** | **executado** no CI (`macos-15`, arm64), 15 passos verdes |
| **roda em Python 3.9 de verdade** | **executado** em 3.9.25: três `.pyz`, passo HTTP e 32 testes |

Isso fechou em 06/11/2026, e as duas correções que faltavam não eram de código
de aplicação: **saída em UTF-8** (o Windows escrevia `Compat?vel` e a verificação
por texto acentuado falhava — o `mojibake` era do usuário também, não só do CI) e
**label de runner aposentado** (`macos-14` saiu do ar em 02/11/2026).

## Pendente

- **Assinatura de código no macOS** (notarização) e no Windows (Authenticode) só
  fazem falta quando existir binário nativo — um `.pyz` é dado, não executável.
- **PyInstaller**, se a loja for distribuída a quem não tem Python.
- **Instalar no aparelho pelo painel** (hoje termina no `.giochi` assinado).
- **Assinatura de código** só faz falta com binário nativo; um `.pyz` é dado.
