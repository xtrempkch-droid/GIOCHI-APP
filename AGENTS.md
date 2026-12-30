# AGENTS.md — Giochi app

> Handoff técnico deste repositório. Leia antes de continuar o trabalho.
> Atualizado em: 30/12/2026.
>
> **Este arquivo é o resumo.** Em 26/11/2026 ele passou de 2.169 linhas para o
> que está aqui, e o texto completo — com as medições, o porquê de cada decisão
> e o histórico de cada defeito — foi para [`docs/historico/`](docs/historico/),
> **verbatim**. Nada foi reescrito nem descartado na mudança; os números de
> seção são os mesmos dos dois lados, então `§6.3` continua apontando para o
> mesmo assunto em qualquer um deles.
>
> | Preciso de… | Onde |
> | --- | --- |
> | o estado de hoje, em uma tela | §0, abaixo |
> | uma regra ou um comando | este arquivo |
> | a medição que sustenta uma regra | `docs/historico/` (§ da tabela em §0.1) |
> | o que já quebrou antes | §13, e `docs/historico/armadilhas.md` |

## 0. Estado em uma tela

| | |
| --- | --- |
| apps em `app/apps.json` | **7**: `launcher` (imagem, tema — com 2 temas internos) , `launcher-star-dust` (imagem, tema, prova byte a byte) + **`musica`** (imagem, app) + `forge`, `store`, `painel`, `loja` (host) |
| `validate-app.mjs --all` | **7 válidos** (nenhum em scaffold) |
| `tests/run-all.mjs` | **307/307** JS |
| `compilar-launcher.sh --testes` | **497** Rust (282 ui-sdl + 215 core) |
| Star Dust | **277** Rust |
| `compilar-musica.sh --testes` | **197** Rust (142 núcleo sem SDL + 55 binário) |
| `compilar-loja.sh --testes` | **147** Rust (100 núcleo + 47 interface) |
| `testar-apps-pc.sh` | **231** Python (61 forge + 54 store + **116 painel**) |
| apps no catálogo do aparelho | **4** — 3 jogos (`/user/games`) + `musica` (`/opt/giochi/apps`), detectados do disco (§8) — **mais um cartão por port do PortMaster** (§6.11) |
| `/user` no X55 (p3) | **115 GiB desde a imagem `main-64b7d0d6`** (01/12/2026) — partição e filesystem com o mesmo tamanho, medido; antes eram 702 MiB de exFAT numa partição de 115 GiB (§17 pedido 7) |
| idiomas da interface | **10** (os do site), padrão **inglês**, escolhidos na primeira abertura e em Config › Aparência (§6.10) |
| ports do PortMaster | **listados na aba Apps** desde 26/11/2026 (§6.11): `/user/ports` → cartão em `/user/apps`, lançado por `giochi-ports --rodar`; a **loja** tem cartão próprio (`portmaster`, `--liberar-drm`) |
| emuladores da loja | **12** no `giochi-store emuladores` (20/12/2026, matriz nova em 22/12/2026, J2ME em 29/12/2026, **ARMv8.0 em 30/12/2026 — release `emuladores-2`**, §9): RetroArch 1.22.2 **r6**, PPSSPP 2.0.1 **r3**, N64 (`parallel_n64_gles` **r2**), NDS (melonDS), NES (FCEUmm), GBA (mGBA), Mega Drive (Genesis Plus GX), Dreamcast (`flycast_gles_libretro.so` **r2**), ScummVM, PlayStation 2 (LRPS2/PCSX2), Nintendo 3DS (Azahar em software **r2**) e **Java ME/J2ME** (FreeJ2ME + `freej2me-lr.jar` + JRE 17 aarch64 **r3**) — baixados com sha256 e instalados em `/user` por `aparelho.sh emulador`. Os seis pacotes refeitos para ARMv8.0 (Cortex-A35 do R35S + Cortex-A55 do X55) estão na `emuladores-2`; os cores que não mudaram ficam na `emuladores-1`; medidos no R35S pelo System e instalados no X55 em 30/12/2026. Na aba **Apps** o launcher cria cartão só para os **frontends** (`retroarch`, `ppsspp`) por `emuladores.rs`; os cores não viram app (§9), e o tutorial pronto para o OS está em [`docs/tutorial-emuladores.md`](docs/tutorial-emuladores.md) |
| ROMs na aba **Jogos** | **cartões `kind: game`** desde 29/12/2026 (§9): `ui-sdl/src/roms.rs` varre `/user/roms/<sistema>`, `/user/ppsspp/jogos` e `/user/games`, cria `/user/games/rom-<sistema>-<nome>/` com `metadata.json`, `capa.png` do console, script que chama o wrapper/core com `--controle` e `--rodar`, e marca `.giochi-rom`; poda quando a ROM ou o core sai. J2ME (`.jar`/`.jad`) segue em `j2me.rs` ([`docs/j2me.md`](docs/j2me.md)) |
| atualização OTA pelo launcher | **implementada** (29/12/2026, `GIOCHI-APP#16`, §6.14) e **medida no X55 em 30/12/2026** (imagem 0.1.7.1, `main-9a78acd`, Wi-Fi): Config › Sistema linha 4 chamou `/usr/bin/giochi-update --check --json` + `--baixar` de verdade (72 314 132 B, sha256 conferido), abriu o overlay `Overlay::Atualizacao`, e `A` chamou `--instalar` — gravou p1+p2, preservou `/user`, reiniciou; pós-boot `os-version` 0.1.7.1 e `estado` com `instalado_em`/`versao_instalada=0.1.7.1`. O "disponível" foi produzido com `os-version` apontada a 0.1.6 (não havia release mais nova); ficou fora a troca real de modo USB ([`docs/usb-e-atualizacao.md`](docs/usb-e-atualizacao.md)) |

O que roda no aparelho é **o launcher** e os apps que ele detecta. Até
15/11/2026 o catálogo saía vazio por construção e a aba Apps desenhava **oito
apps escritos no código**, nenhum instalado: apertar `A` dizia "Abrindo X..." e
nada abria. Hoje as duas abas **detectam** — jogos em `/opt|/user/games`, apps
em `/opt|/user/apps` — e um port instalado pela GUI do PortMaster aparece sem
nenhum passo manual.

### 0.1 Onde está o detalhe

| Assunto | Página |
| --- | --- |
| §2–§5 (estrutura, contratos, comandos, decisões) | [`docs/historico/estado-e-contratos.md`](docs/historico/estado-e-contratos.md) |
| §6 (o launcher inteiro) | [`docs/historico/launcher.md`](docs/historico/launcher.md) |
| §7–§8 (apps e catálogo) | [`docs/historico/apps-e-catalogo.md`](docs/historico/apps-e-catalogo.md) |
| §9–§10 (PC e pacote) | [`docs/historico/pc-e-pacote.md`](docs/historico/pc-e-pacote.md) |
| §11–§12 (verificação e ambientes) | [`docs/historico/verificacao-e-ambientes.md`](docs/historico/verificacao-e-ambientes.md) |
| §13–§14 (armadilhas e o que está provado) | [`docs/historico/armadilhas.md`](docs/historico/armadilhas.md) |
| §16–§17 (pendências e canal) | [`docs/historico/pendencias-e-canal.md`](docs/historico/pendencias-e-canal.md) |
| as doze regras de engenharia, e onde cada uma é aplicada aqui | [`docs/regras.md`](docs/regras.md) |
| entrada: enumeração por capacidade e o `Giochi Gamepad` | §6.3 e [`docs/controle-virtual.md`](docs/controle-virtual.md) |
| consumo do `/run/giochi/launcher-parado` | §6.8 |
| RSS e draws por quadro, medidos no aparelho | [`docs/desempenho.md`](docs/desempenho.md) |
| ports do PortMaster | [`docs/portmaster.md`](docs/portmaster.md) |
| emuladores de terceiro na loja (RetroArch, PPSSPP, cores) | §9 e [`docs/pc.md`](docs/pc.md) |
| RetroArch — por que não roda, e o que falta | [`docs/retroarch.md`](docs/retroarch.md) |
| pyglet e arcade — medido no console | [`docs/pyglet.md`](docs/pyglet.md) |
| idiomas | [`docs/idiomas.md`](docs/idiomas.md) |
| emuladores (instalar, cartões/ícones, tutorial para o OS) | §9 e [`docs/tutorial-emuladores.md`](docs/tutorial-emuladores.md) |
| Home: carrossel de cinco, driver de vídeo e log do launcher (24/12/2026) | §6.13 e [`docs/carrossel-driver-log.md`](docs/carrossel-driver-log.md) |
| Modo USB no launcher (RNDIS/ECM/Host/Armazenamento/Desligado) e atualização OTA (26/12/2026; OTA em 29/12/2026) | §6.14 e [`docs/usb-e-atualizacao.md`](docs/usb-e-atualizacao.md) |
| Java ME (J2ME): `.jar`/`.jad` na loja e na aba Jogos (29/12/2026) | §9 e [`docs/j2me.md`](docs/j2me.md) |

## 1.0 O Giochi é um sistema de **console portátil** — regra do dono, 01/12/2026

```text
Giochi = sistema para dispositivos portáteis (videogame de mão).
A ÚNICA menção de uso em PC no projeto são duas coisas:
  1. os programas de `app/pc/`  — rodam em Windows, macOS e Linux
  2. o Giochi System para x86_64 — que NÃO é deste repositório
```

**Deste repositório, sobre o x86_64, não há nada a decidir além de resolução e
posição de botões.** A equipe de sistema adapta o hardware x86_64 para que o app
o enxergue **como um console** — mesmo launcher, mesma resolução, mesmo mapa de
botões. Não é uma plataforma nova: é o console com outra placa.

Três consequências que já produziram defeito quando ignoradas:

| Se você pensou… | O correto |
| --- | --- |
| "a loja do PC vende jogos de PC" | o programa **Giochi Loja no PC** vende jogos **do console** e os entrega em `/user/apps` |
| "os apps de `app/pc/` vão para a imagem" | não vão: `distribution: host`, e o gerador de catálogo os exclui |
| "preciso detectar hardware x86_64" | não: quem entrega o hardware como console é o sistema. Aqui só entram resolução e mapa de botões |

O nome da pasta é `app/pc/` porque **onde roda** é o que a distingue; o que ela
vende, serve e empacota continua sendo do console.

### Vocabulário — decisão do dono, 01/12/2026

Duas palavras, dois lugares. A confusão já custou rodadas.

| Palavra | Onde roda | O que é |
| --- | --- | --- |
| **programa** | **PC** (Windows, Linux, macOS) | `forge`, `store`, `painel`, `loja` — em `app/pc/` |
| **app** | **console** (X55, R35S, X35H…) | `launcher`, `launcher-star-dust`, `musica`, e os **jogos** — em `app/device/` |

```text
PC do usuário                             console (handheld)
─────────────                             ──────────────────
programas:  forge   empacota              apps:  launcher  (a interface)
            store   copia para o cartão          musica    (tocador)
            painel  interface web                jogos     (cobrinha, …)
            loja    interface gráfica
                    │
                    └── .giochi assinado ──►  /user/apps/<slug>/
```

**Dentro do PC, `store` não é `loja`.** `store` é o programa de **linha de
comando** (`giochi-store`, Python); `loja` é o de **interface gráfica**
(`giochi-loja`, Rust + SDL2). Em português os dois dariam "loja", e a doc
chamava `app/pc/store` de "loja CLI" e `app/pc/loja` de "loja gráfica" — então
"a loja" não dizia qual dos dois. **Escreva o nome da pasta** (`store`, `loja`)
**ou o tipo** (`a CLI`, `a GUI`), nunca só "a loja".

No código, o que ainda diz `app` para programa de PC é nome de identificador
(`arquitetura_de_console_em_app_de_pc`, `apps.json`) e **fica como está**:
renomear código estável para arrumar prosa não paga o risco. A prosa é que muda.

## 1. Objetivo e fronteira

| Repositório | Função |
| --- | --- |
| **Giochi app** (este) | Apps do console, os programas de PC (`app/pc/`), arte e manifesto de requisitos |
| **Giochi System** | Sistema Linux limpo: kernel, rootfs, boot, drivers, painel |
| **Giochi os** | Junta sistema + apps e gera a imagem final por aparelho |
| **repositório de jogos** | Os jogos 3D que moravam em `app/jogos/` até 14/11/2026 |

Cada pasta é **repositório Git individual**. A comunicação é sempre por
**artefato declarado explicitamente**, nunca por caminho relativo presumido.

GitHub: `https://github.com/xtrempkch-droid/GIOCHI-APP`.

### 1.1 Repositório alheio é **SOMENTE LEITURA** — decisão do dono, 15/11/2026

```text
/home/charles/Giochi/
├── GIOCHI-APP/          ← este repo. Alterar é o trabalho.
├── GIOCHI-SYSTEM/       ┐
├── GIOCHI-OS/           │
├── GIOCHI-ENGINE/       ├─ de outra equipe. LER, nunca escrever.
├── GIOCHI-ENGINE-3D/    │
├── GIOCHI-GAMES/        │
└── giochi-engine/       ┘
```

Quando a correção mora em repo alheio: **não editar** (nem um comentário); abrir
uma **issue** no repositório responsável com o que foi medido, arquivo e linha,
a consequência e o que a correção provavelmente é; registrar o número em §17.

**Contornar aqui não substitui a issue** — decisão do dono, 26/11/2026. Um
workaround do lado do app faz a coisa funcionar hoje e esconde o defeito de quem
deveria corrigi-lo: todo frontend novo repete a mesma dança, e o primeiro que
esquecer volta ao sintoma. O caso que gerou a regra é o `giochi-ports` rodando o
`pugwash` sem `PYSDL2_DLL_PATH` e sem limpar o `.pugwash-reboot` (§6.11): o
cartão da loja contornava, e o pedido 6 de `docs/issues-para-outros-repos.md`
foi aberto para que a correção fosse para o wrapper, onde vale para todos —
**e foi**: as duas estão no `/usr/bin/giochi-ports` desde a imagem de 27/11/2026
(§17).
Os vizinhos já têm trabalho não commitado de outra pessoa, e escrever ali
mistura o meu diff com o de alguém.

**O corpo da issue é entregável deste repo**, não a criação dela:

```bash
node scripts/abrir-issue.mjs --lista    # os pedidos, com número e repo
node scripts/abrir-issue.mjs 5 --abrir  # abre a issue já preenchida no GitHub
node scripts/abrir-issue.mjs 5 --corpo  # só o texto, para colar
```

O formulário do VS Code (`issue_write`) **não é garantia**: duas submissões
terminaram com "não apareceu o pedido para clicar" e as issues **foram** criadas
— a conferência antes do clique devolveu o passado e gerou duplicatas (#3, #4 e
#5 do PortMaster). O caminho de hoje é a URL do `issues/new`, e o clique que
resta é no GitHub. O corpo sai verbatim de
[`docs/issues-para-outros-repos.md`](docs/issues-para-outros-repos.md).

## 2. Estrutura

```text
app/
├── README.md              # a tabela "roda no PC" x "roda no console"
├── apps.json              # fonte da verdade: id, folder, target, runtime, status, distribution, license, role
├── _template/             # modelo para app novo
├── device/                # o que roda no CONSOLE  (target: device)
│   ├── launcher/          # Rust + SDL2 — a interface do aparelho
│   │   ├── Cargo.toml     # workspace: crates/core + crates/ui-sdl
│   │   ├── crates/core/   # 16 módulos, sem SDL (`reduce/` é 7 arquivos)
│   │   └── crates/ui-sdl/ # KMSDRM + evdev + catálogo + ports
│   │                      #   `views/` 5 arquivos, `main` + avulsos/apoio/cenarios
│   ├── launcher-star-dust/ # o launcher + camada de efeitos (ready)
│   └── musica/            # tocador (imagem, app) — o primeiro `image` que não é tema
└── pc/                    # o que roda no COMPUTADOR (target: pc)
    ├── forge/             # empacotador/classificador (host, Python)
    ├── store/             # baixa e envia ao aparelho (host, Python)
    ├── painel/            # interface web local (host, Python)
    └── loja/              # loja gráfica (host, Rust + SDL2)
schemas/                   # metadata.schema.json + forge.schema.json

# no aparelho (convenção do Giochi System, não deste repo)
/opt/giochi/games/<id>     # jogos que vêm na imagem
/opt/giochi/apps/<id>      # apps que vêm na imagem (inclui o launcher e o musica)
/user/games/<id>           # jogos instalados pela loja / cartão
/user/apps/<id>            # apps instalados pela loja / cartão (+ cartões de port)
/user/ports/               # PortMaster: `<nome>.sh` + `<nome>/` (§6.11)
/user/config/              # criada pelo sistema (03/12/2026) para o launcher de #10
                           # guardar `launcher.json`; o launcher de HOJE grava em
                           # `/user/.config/giochi/`, e a migração é de quem
                           # implementar #10 — não troque uma pela outra sem ela
# `/user` é uma PARTIÇÃO (p3, rótulo `GIOCHI_USER`), montada pelo `S20userdata`
# do sistema (commit 43e52a5). O app NÃO monta `/user` e NÃO lê espaço por `/`:
# são devices diferentes, e o `/` pode estar cheio com a p3 vazia.
# 📌 A imagem do R35S medida em 27/11/2026 é ANTERIOR a isso (`main-37e08b19`):
# `aparelho.sh diagnostico` diz na linha `user/dados:` qual dos dois mundos é.

scripts/                   # validador, empacotadores, ferramentas do aparelho e de issue
tests/                     # 307 testes JS + suites Python de forge, store e painel
docs/                      # 28+ páginas (inclui idiomas.md, portmaster.md, historico/)
.github/workflows/         # validate.yml, pc-apps.yml, loja.yml
```

### Anatomia de um app

```text
app/<slug>/
├── metadata.json     # identidade do pacote (obrigatório)
├── forge.json        # requisitos de hardware (opcional)
├── fonte.sha256      # hash do fonte que gerou o bin/ (gerado pelo build; não editar)
├── capa.png          # 320x320, capa da loja
├── src/              # CÓDIGO-FONTE
├── bin/              # O QUE VAI PARA O APARELHO
├── assets/           # ARTE-FONTE: logos, fontes, arquivos editáveis
└── README.md
```

**`src/` × `bin/` × `assets/` é a decisão estrutural mais importante.** `src/` é
o que se edita, `bin/` é o que o aparelho executa, `assets/` é material de
trabalho que não viaja.

**Grupos** (`app/<grupo>/<slug>`) continuam suportados pelo validador e não são
usados hoje. O que distingue grupo de app é o `metadata.json`; profundidade
máxima: 2.

## 3. Contratos

### `app/apps.json`

```json
{ "id": "launcher", "folder": "launcher", "runtime": "native",
  "status": "ready", "distribution": "image", "target": "device",
  "license": "Proprietary", "role": "shell" }
```

| Campo | Valores | Observação |
| --- | --- | --- |
| `id` | slug kebab | identidade estável; é o nome da pasta no aparelho |
| `folder` | caminho em `app/` | pode ter um nível de grupo |
| `runtime` | `godot`, `retroarch`, `proton`, `native` | `native` cobre Rust, C++, Python |
| `status` | `scaffold`, `ready` | `scaffold` rebaixa `entrypoint` ausente a **aviso** |
| `distribution` | `image`, `store`, `host` | decide destino **e** licença |
| `target` | `device`, `pc` | **onde roda**; obrigatório, e derivado de `distribution` |
| `license` | SPDX ou `Proprietary` | precisa bater com o `metadata.json` |
| `role` | `shell` | opcional; fica fora do catálogo |

**`target` existe porque `distribution` mistura dois eixos**: *onde roda*
(`host` = PC) e *como chega* (`image` na imagem, `store` instalada em `/user`).
Para quem lê a árvore, `store` sugere "loja" (PC) quando significa **aparelho** —
é o valor mais fácil de ler ao contrário. O `target` é **derivado** e o validador
recusa a combinação incoerente (`indice_target_incoerente`), então o campo e a
distribuição não podem divergir em silêncio:

| `target` | `distribution` aceito | `arch` |
| --- | --- | --- |
| `pc` | `host` | `x86_64`, `arm64`, `any` |
| `device` | `image` ou `store` | `aarch64` |

A tabela "o que roda onde", para quem entra no repositório sem contexto, está em
[`app/README.md`](app/README.md). A matriz de plataformas — incluindo o que
**não** existe em Android e iOS — está em [`docs/pc.md`](docs/pc.md).

**O prefixo `launcher` é tema** (decisão do dono, 15/11/2026): as duas condições
**somam**.

```js
papelDeApp(id, declarado) = declarado === "shell" || ehTema(id)
ehTema(id)                = id === "launcher" || id.startsWith("launcher-")
```

O hífen não é decoração: sem ele `launchertool` viraria tema e o app sumiria do
catálogo em silêncio. Custo aceito: um app `launcher-*` que não seja interface
também fica de fora — um cartão a menos é recuperável renomeando a pasta; um
cartão a mais abre um segundo launcher e derruba a interface.

`role` só aceita `shell`. **Tema fora da imagem avisa** (`tema_fora_da_imagem`):
o `giochi-init` procura em `/opt/giochi/apps`, e `distribution: store` instala
em `/user/apps`, onde nada o procura. Pasta em `app/` fora do `apps.json`
reprova (`app_nao_registrado`).

### `distribution` decide o destino e a licença

| Valor | Onde roda | Efeito no licenciamento |
| --- | --- | --- |
| `image` | dentro da imagem assinada | exige licença permissiva |
| `store` | instalado em `/user/apps`, enviado pela loja | aceita GPL |
| `host` | no **computador do usuário** | não vai para o aparelho |

GPL/AGPL/LGPL com `distribution: "image"` é recusado mecanicamente
(`licenca_gpl_na_imagem`) — é o que permite vender app GPL. `arch` é validado
**em par** com `distribution`: `aarch64` para `image`/`store`,
`x86_64`/`arm64`/`any` para `host`.

### `metadata.json`

Obrigatórios: `title`, `developer`, `version`, `arch`, `runtime`, `entrypoint`.
Opcionais: `graphics_api`, `buttons_map`, `license`, `licenseUrl`, `releaseYear`,
`category`, `slug`, **`kind`**. `additionalProperties: false`; semver obrigatório.

- **`kind`** (`game` ou `app`; ausente = `game`) decide a aba **e** a raiz. É
  obrigatório no validador para app de imagem que não é tema: sem ele, um app
  novo aparece no carrossel de jogos sem um único aviso.
- **`slug`** — identidade do pacote. Ordem: `metadata.slug` → `id` do
  `apps.json` → título (último recurso, e o pacote diz que usou).
- **`releaseYear`** e **`category`** viajam em três elos — `metadata.json` →
  índice → catálogo. `0`/ausente é *desconhecido*, e a UI mostra `—`. **Nunca**
  derivar do índice do app: a Home já mostrou `Spacewar • Ação • #002`.

### `forge.json`

Requisitos de capacidade — todas opcionais: `arch`, `runtime`,
`graphics_api_min`, `graphics_api_fallback`, `godot_version`, `ram_min_mb`,
`vram_min_mb`, `display_min_width/height`, `touchscreen_required`.

**Nunca declara `BR2_PACKAGE_*`** — o Buildroot descarta símbolo inexistente em
silêncio. `graphics_api_min: "none"` existe para app de software; o default é
`gles3`, porque omitir num app gráfico tem de ser conservador.

Detalhe de cada campo e o motivo:
[`docs/historico/estado-e-contratos.md`](docs/historico/estado-e-contratos.md).

## 4. Comandos

```bash
node scripts/validate-app.mjs --all         # valida todos
node scripts/validate-app.mjs app/pc/loja      # valida um
node tests/run-all.mjs                      # 307 testes JS (lista vem de readdir)
bash scripts/testar-apps-pc.sh              # 231 testes Python (forge + store + painel)

bash scripts/compilar-launcher.sh           # build x86-64, resolve o SDL2
bash scripts/compilar-launcher.sh --testes  # 485 testes
node scripts/verificar-vazamento.mjs        # RSS kB/quadro com star-dust (pega vazamento)
bash scripts/compilar-loja.sh --testes      # 147 testes
bash scripts/compilar-musica.sh --testes    # 197 testes (142 núcleo + 55 binário)
bash scripts/compilar-musica.sh --clippy    # -D warnings nos dois crates
bash scripts/compilar-musica.sh --verificar # determinismo, rotação e orçamento
bash scripts/compilar-musica-arm64.sh --instalar   # aarch64 + instala no aparelho

# Clippy faz parte da barra: `-D warnings` (é o que o CI roda)
( cd app/device/launcher && cargo clippy --all-targets -- -D warnings )
( cd app/device/launcher-star-dust && cargo clippy --all-targets -- -D warnings )
( cd app/pc/loja && cargo clippy --all-targets -- -D warnings )

bash scripts/compilar-launcher-arm64.sh                       # cross-compile aarch64
bash scripts/compilar-launcher-arm64.sh --instalar            # e instala no aparelho
# artefato de terceiro (o PortMaster.zip): baixa, confere o sha256 e extrai
giochi-store terceiros --listar --src dist/pacotes
giochi-store terceiros --src dist/pacotes --ponto /media/$USER/GIOCHI_USER
bash scripts/aparelho.sh portmaster             # o mesmo, por SSH, no aparelho
bash scripts/aparelho.sh portmaster --lista        # baixa ports.json no PC e indexa no console
bash scripts/aparelho.sh portmaster --autoinstalar  # instala os .zip/.squashfs de autoinstall/
bash scripts/aparelho.sh relogio                 # o relógio bate com o PC? (2017 quebra todo https)
bash scripts/aparelho.sh relogio --acertar       # acerta pelo PC (não sobrevive a reboot)
bash scripts/aparelho.sh internet                # o console tem internet? (delega ao `giochi-net`)
bash scripts/aparelho.sh internet --wifi SSID S  # conecta no Wi-Fi (não precisa de root)
bash scripts/aparelho.sh internet --ligar        # rota+DNS pelo cabo; o NAT do PC exige root

node scripts/empacotar.mjs app/device/launcher --saida dist/pacotes  # .giochi assinado
node scripts/verificar-pacote.mjs dist/pacotes/launcher.giochi

# desempenho medido no aparelho (§14, docs/desempenho.md)
ssh root@10.55.0.2 'SDL_VIDEODRIVER=dummy SDL_RENDER_DRIVER=software \
  /opt/giochi/apps/launcher/bin/giochi-launcher --desempenho 15'

# ports do PortMaster (§6.11) — no PC, sem aparelho
GIOCHI_PORTS=/tmp/p/ports GIOCHI_APPS=/tmp/p/apps \
  ./app/device/launcher/target/debug/giochi-launcher --sincronizar-ports
GIOCHI_RETROARCH_DIR=/tmp/e/retroarch GIOCHI_PSP_DIR=/tmp/e/ppsspp \
  GIOCHI_APPS=/tmp/e/apps \
  ./app/device/launcher/target/debug/giochi-launcher --sincronizar-emuladores
# j2me: .jar/.jad em /user/games → cartões kind game (§9, docs/j2me.md)
GIOCHI_J2ME_DIRS=/tmp/j/games GIOCHI_J2ME_CARDS=/tmp/j/games \
  GIOCHI_RETROARCH_DIR=/tmp/j/retroarch \
  ./app/device/launcher/target/debug/giochi-launcher --sincronizar-j2me
# roms: /user/roms/<sistema> e ppsspp/jogos → cartões kind game na aba Jogos (§9)
GIOCHI_ROMS_RAIZ=/tmp/r GIOCHI_RETROARCH_DIR=/tmp/r/retroarch \
  GIOCHI_PSP_DIR=/tmp/r/ppsspp GIOCHI_ROMS_BIN_DIR=/tmp/r/bin \
  ./app/device/launcher/target/debug/giochi-launcher --sincronizar-roms

# pedido para outro repo: corpo pronto → URL do `issues/new` (§1.1)
node scripts/abrir-issue.mjs --lista
node scripts/abrir-issue.mjs 5 --abrir
```

**Não rode `cargo test --workspace` direto em `app/device/launcher`.** O crate linka com
`rust-lld`, que ignora `LIBRARY_PATH`; sem
`RUSTFLAGS=-L .../giochi-sdl2/root/usr/lib/x86_64-linux-gnu` o link falha com
`unable to find library -lSDL2` **mesmo com o build passando**. Use `--testes`.

**Não use `node --test tests/`**: o runner spawna um processo por arquivo e sob
sandbox falha com `spawn EPERM`. O runner próprio descobre os `.test.mjs` por
`readdir` — a lista fixa já deixou um arquivo novo de fora e o resultado saiu
"164/164" com menos cobertura.

**`--testes` compila *harnesses*, não o binário.** Quem for usar
`target/debug/giochi-launcher` (o `verificar`, uma captura, um teste de ponta a
ponta) tem de rodar `compilar-launcher.sh` antes — já custou três rodadas com
número errado (§13).

## 5. Decisões que não se reabrem sem o dono pedir

- **Pasta `app/` (singular)** — escolha do usuário.
- **`runtime: "native"`** no enum — sem ele, ferramentas em Python não tinham
  como se declarar.
- **`status: scaffold`** — espelha o padrão `draft` do Giochi System e evita CI
  vermelho permanente durante migração. Todo o resto continua sendo erro.
- **Licença do repositório: MIT.** Exclusividade sobre o sistema foi descartada
  conscientemente.
- **Licença dos apps próprios: `Proprietary`.** O comprador não pode
  redistribuir; é o que dá base para cobrar pelo binário.
- **A loja roda no PC do usuário**, não no aparelho — e vende jogo **de console**
  para `/user/apps`, não jogo que rode no PC (§1.0).
- **`app/device/` × `app/pc/` é a divisão física** (01/12/2026): o `folder` de
  cada app no `apps.json` inclui o grupo, e o `target` é validado contra
  `distribution`. Mover app entre as duas árvores exige mudar os dois — o
  validador recusa pasta fora do índice (`app_nao_registrado`).
- **A interface da loja no PC é nativa (Rust + SDL2), não uma SPA web** —
  decisão registrada no
  [`relatorio-alinhamento-loja.md.md`](relatorio-alinhamento-loja.md.md) e na
  issue #9, arquivada em 01/12/2026. A CLI (`app/pc/store`) e o forge servem script
  e CI; os dois lados falam `.giochi` assinado, nunca `.zip`/`.tar.gz` avulso.
- **Migração por script, não por cópia manual** — projetos com assets binários
  copiados por API produzem árvore incompleta e sem histórico.

## 6. O launcher — o app central

Rust + SDL2, **renderer próprio**. `egui` foi descartado (desenho custom
limitado) e Slint também (DSL + runtime grande para 1 GB de RAM). SDL2 já está
no Buildroot e o KMSDRM dispensa compositor.

| Peça | Onde |
| --- | --- |
| estado, foco, reducer, grade, detecção | `crates/core` (206 testes, sem SDL) |
| janela, desenho, rotação, evdev, catálogo, ports, USB, GPU | `crates/ui-sdl` (254 testes) |

| Seção | Assunto | Detalhe completo |
| --- | --- | --- |
| 6.1 | rotação vinda do sistema | `docs/historico/launcher.md` |
| 6.2 | layout adaptativo, escala 1,0 | idem |
| 6.3 | entrada por evdev, não por SDL | idem + [`docs/controle-virtual.md`](docs/controle-virtual.md) |
| 6.4 | o que o kernel promete × entrega | idem |
| 6.5 | energia, brilho, volume, sono | idem |
| 6.6 | Wi-Fi e Bluetooth | idem |
| 6.7 | feature `texto` | idem |
| 6.8 | catálogo e lançamento (`fork`+`wait`) | idem |
| 6.9 | as duas abas detectam | idem |
| 6.10 | idioma e tema | [`docs/idiomas.md`](docs/idiomas.md) |
| 6.11 | ports do PortMaster | [`docs/portmaster.md`](docs/portmaster.md) |
| 6.12 | backend de desenho × GPU desta imagem | este arquivo (§6.12) |
| 6.13 | Home, carrossel, driver de vídeo e log | [`docs/carrossel-driver-log.md`](docs/carrossel-driver-log.md) |
| 6.14 | modo USB e atualização OTA | [`docs/usb-e-atualizacao.md`](docs/usb-e-atualizacao.md) |

### 6.1 Rotação — a orientação é fato do sistema

O app **não contém nome de aparelho nem sentido fixo**. Precedência, e o log diz
a fonte: `GIOCHI_ROTATE` → `/user/.config/giochi/rotation` (relê a cada 1 s) →
`/sys/class/graphics/fbcon/rotate` → `/proc/cmdline` (`fbcon=rotate:N`, usado só
quando o sysfs diz `0`) → formato do output (marca `Deduzido`).

O cruzamento com o `cmdline` existe por medição: no X55 o sysfs dizia `0`
enquanto o `cmdline` pedia `fbcon=rotate:3`.

### A cadeia decide a rotação do **painel**; a janela decide se ela se aplica

Medido no X55 em 13/12/2026, imagem `main-1263fc60` (construída em 06/12). O
`libSDL2` dessa imagem **gira o quadro sozinho** — lê `panel orientation` do
conector DRM, desenha num FBO lógico e gira no swap:

```console
INFO: KMSDRM: painel 'Left Side Up' -> apresentar girado 270 graus
INFO: KMSDRM: apresentando em 1280x720 (o painel e' 720x1280)
rotação: None (fonte: toolkit (a janela já veio paisagem; o conteúdo já está girado))
```

As fontes continuam declarando a rotação do painel (`fbcon/rotate=3`,
`painel_graus=270`), porque é isso que elas descrevem. Aplicá-las numa janela já
girada dá **180° fora** — o sintoma não aponta para a causa. Por isso existe
`display::rotacao_aplicavel` (e `rotacao::aplicavel` na música): **90/270 só se
aplicam se a janela veio retrato**; `0` nunca gira; painel paisagem nativo
(R35S, X35H) não muda em nada.

| imagem | janela | app gira | medido |
| --- | --- | --- | --- |
| `main-32767e1` e anteriores | 720×1280 | **sim**, `Ccw90` | **99,94 %** contra a referência do PC |
| `main-1263fc60` | 1280×720 | **não** (fonte `toolkit`) | **99,9 %**; texto com correlação 1,00 |

`/etc/giochi/rotacao` passou a ter duas chaves com nomes que dizem a quem
servem: **`graus`** é o que o app precisa girar (0 na imagem com o patch) e
**`painel_graus`** é o hardware. Ler `painel_graus` para decidir desenho é o
defeito. E `scripts/aparelho.sh verificar` decide o que desfazer pela
**captura** (retrato = o app girou; paisagem = nada a desfazer), não pelo
`fbcon/rotate` — que segue dizendo 3.

Completo: [`docs/integracao.md`](docs/integracao.md) §2.8b e
[`docs/contrato-app-sistema.md`](docs/contrato-app-sistema.md).

### Dois `rotate` que discordam — e qual é o que vale

Medido na X55 em 03/12/2026 (imagem `main-6f77ed5`), com a tela mostrando o
console do boot:

```console
$ cat /sys/class/graphics/fb0/rotate         -> 0
$ cat /sys/class/graphics/fbcon/rotate       -> 3
$ cat /sys/class/graphics/fb0/virtual_size   -> 720,1280
$ cat /sys/class/drm/card0-DSI-1/modes       -> 720x1280
```

Os dois arquivos discordam, e **o console está de fato girado** — o texto no
framebuffer cru sai como tira vertical na borda esquerda, não como linha
horizontal. Quem manda é o `fbcon/rotate`: é ele que reflete a rotação efetiva
do console, e o `fb0/rotate` fica em `0` porque o painel não tem rotação de
hardware (é o `fbcon` que gira o texto, não o controlador).

**Um app que leia `fb0/rotate` desenha em retrato num painel que o usuário usa
em paisagem.** É por isso que a precedência é `fbcon/rotate` → `cmdline`, nessa
ordem, e por isso o teste
`fbcon_3_põe_a_origem_no_canto_inferior_esquerdo` existe: ele amarra o mapeamento
do app ao que o console faz, com os números medidos (origem lógica do console cai
em `x 2..11 · y 1145..1279`, canto inferior-esquerdo; o do app cai em `(0, 1279)`,
o mesmo canto).

**O painel é retrato por natureza.** O 1280×720 que o usuário vê não existe no
hardware: é rotação de software. O `fbcon` faz a dele no kernel (para o console);
um cliente KMS — SDL/KMSDRM, um jogo — recebe o modo de 720×1280 e **tem de girar
sozinho**, a menos que o sistema habilite a rotação por plano. Não há um "driver
que entrega paisagem" hoje, e é isso que está pedido em
[`GIOCHI-SYSTEM#22`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/22):
que o `fb0/rotate` diga a verdade, e que a rotação por plano seja habilitada se o
VOP2 suportar. Cada primitiva pública mapeia a
coordenada **uma vez** e delega para uma versão `*_dev`; sem isso
`stroke_round_rect` giraria duas vezes. Errar o sentido dá "de ponta a cabeça"
(horário e anti-horário diferem 180°).

### A informação está na origem; quem não a usa é cada app

Medido na X55 em 03/12/2026, e é o que fecha a questão: a **device tree declara**
a rotação do painel, em graus —

```console
$ od -An -tx1 /proc/device-tree/dsi@fe060000/panel@0/rotation
 00 00 01 0e          # big-endian = 270
```

— que é o mesmo 270 do `fbcon=rotate:3`. Não é o `fbcon` inventando: o painel é
720×1280 nativo e é montado de lado.

**O launcher gira; os outros apps não.** Medido no aparelho em 03/12/2026:

| app | orientação na tela | quem gira |
| --- | --- | --- |
| launcher | **horizontal — certo** | lê `fbcon/rotate` e aplica `Ccw90` |
| cobrinha, defender, tower, neon-drift | vertical | ninguém — a engine **detecta e avisa** que não gira |
| PortMaster (pysdl2) | vertical | ninguém — é de terceiros |

A engine loga a verdade (`the engine draws upright, so the picture will be
turned`) e não aplica; o pedido está em
[`GIOCHI-ENGINE#11`](https://github.com/xtrempkch-droid/GIOCHI-ENGINE/issues/11).

**Existe rotação por plano, e ela está em zero:**

```console
$ grep rotation /sys/kernel/debug/dri/0/state
	rotation=1          # DRM_MODE_ROTATE_0
```

Se o VOP2 aceitar 90/270 no plano, o giro sai de graça no scanout e nenhum
cliente muda — inclusive o PortMaster. Pedido em
[`GIOCHI-SYSTEM#22`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/22).

### O oráculo independente é o console do boot

Comparar o quadro do app com o do PC **desfazendo a rotação com a fórmula do
próprio app** não prova nada — o app elogia a si mesmo. A testemunha é o console,
que o kernel gira e o usuário vê em pé. Medido na X55 (`main-6f77ed5`),
comparando o quadro do aparelho com o do PC no mesmo instante congelado:

```
aparelho  720x1280  ·  log: rotação Ccw90 (fonte: sistema (fbcon/rotate))
PC        1280x720  ·  desenha paisagem sem girar
desfazendo CCW (o que o app faz):   99,94 %
desfazendo CW  (o sentido errado):  24,04 %
```

As faixas de texto saem nas **mesmas sete posições** nos dois (y = 12, 21, 44,
167, 620, 636…), com alturas iguais — o texto é horizontal e direito no
paisagem. O painel físico é 720×1280 retrato (`modes`, `fb0/virtual_size`) e é a
rotação de software que entrega os 1280×720 que o usuário vê; `fb0/rotate` diz
`0` e `fbcon/rotate` diz `3`, e o app lê o segundo — que é o que o console usa.

### 6.2 Layout adaptativo — escala 1,0 em qualquer painel

`draw::projecao(rot, output)` devolve o espaço de projeto: sem giro, projeto =
painel; com giro, projeto é paisagem com medidas trocadas. O espaço lógico
continua sendo o do dispositivo, então a fonte **nunca encolhe**, e o layout é
proporcional (`views::Moldura`). O projeto fixo em 1280×720 dava escala 0,5 num
painel 640×480 e 25 % de letterbox.

### 6.2b Carrossel 3D (issue #10) — o que dá para entregar sem o engine 3D

> Entregue em 13/12/2026. Medido no PC (`SDL_VIDEODRIVER=dummy`), **não** no
> aparelho: o X55 saiu da rede antes da instalação.

A decisão do dono é que o 3D e o HUD **coexistem**. Medido no fonte dos dois
lados, a coexistência pelo `RenderContext3D` não existe hoje:

| fato | onde |
| --- | --- |
| `GlContext::create` recebe `&giochi_engine::Window`, que **possui** a janela SDL (`into_parts` é `pub(crate)`) | `giochi-engine-3d` 0.5.6, `context/gl_context.rs` |
| `Window::new_opengl` diz que um renderer 2D na mesma janela "faz o SDL escolher o software em alguns drivers" (ADR-037) | `giochi-engine` 0.5.6, `platform/window.rs` |

O pedido do seam está em [`GIOCHI-ENGINE-3D#29`](https://github.com/xtrempkch-droid/GIOCHI-ENGINE-3D/issues/29)
(`create_from_sdl` ou `create_offscreen`). Enquanto ele não chega, o carrossel
3D é **geometria própria + `SDL_RenderGeometry`** (SDL 2.0.18+; o aparelho tem
2.30.12), que é o mesmo desenho que o `RenderContext3D` produziria para
quadriláteros — e troca-se **um arquivo** (`views/carrossel3d.rs`) quando o seam
existir.

| Peça | Onde | Testes |
| --- | --- | --- |
| câmera, projeção, ordem de pintor, culling, toque | `core/src/carrossel3d.rs` | **16** |
| quadrilátero com cor por canto | `draw.rs::quad` (nos dois pintores) | — |
| desenho da Home em perspectiva | `views/carrossel3d.rs` | 2 |

**Modo:** `state.settings.carrossel` (`Modo::Cartoes` \| `Modo::Tridimensional`),
`--carrossel 2d|3d` sem gravar e `GIOCHI_CARROSSEL=3d`. **O padrão é o 3D desde
13/12/2026**, e a ordem foi a que o §14 cobra: o modo entrou como bandeira, foi
medido no X55, e só então virou padrão. A medição está na tabela acima (25,4
contra 23,6 fps com efeitos; 20,5 contra 22,3 ms por quadro). O modo de cartões
continua inteiro por `--carrossel 2d`, e é o que a comparação 2D×3D do CI usa —
com `--carrossel 2d` **explícito**, senão os dois lados desenhariam o 3D e o
teste compararia o 3D consigo mesmo.

O CI cobre: as 15 telas em 3D, determinismo (`cmp` entre duas execuções — a
câmera anima e `--dump-frame` congela), a diferença contra o modo de cartões e
a rodada girada (`GIOCHI_ROTATE=270`, 720×1280, **99,3 %** contra o quadro
paisagem). O bump do `sdl2` 0.37 → **0.38** está no `Cargo.lock` e não exigiu
mudança de API no que o launcher usa.

**O que este caminho não faz:** textura em perspectiva real (o quadrilátero são
dois triângulos, mapeamento afim).

**Capa do pacote e ícones (20/12/2026).** O `capa.png` (320×320) de cada pacote
é desenhado: no carrossel 3D (textura no quadrilátero projetado,
`Painter::quad_imagem`), no cartão 2D (à direita, texto à esquerda), nos
ladrilhos da Biblioteca (à esquerda, texto à direita), como ícone na aba Apps
(substitui o monograma) e no overlay de detalhe. A detecção
(`catalogo.rs::capa_em`) guarda o caminho em `Game::capa`/`App::capa` só quando
o arquivo existe; sem capa (ou `--demo`, ou build sem a feature) o desenho cai
na arte gerada de antes — **byte a byte**. `SDL2_image` é dependência de link
nova, atrás da feature `imagem` (padrão junto com `texto`; `--no-default-features`
continua linkando só `libSDL2`): o `bin/` aarch64 linka
`libSDL2_image-2.0.so.0`, que a imagem do X55 já traz (o app `musica` também
depende dela). **Medido no X55 em 20/12/2026** (imagem `main-d78628bf`):
captura `kmsdrm` contra referência do PC com o mesmo catálogo e as capas
copiadas por `aparelho.sh verificar` deu **100,0 %** (tolerância 12), e as
telas 2D/3D/Biblioteca/Apps deram 99,8–100,0 %; `scripts/verificar-capas.mjs`
roda no CI e reprova se a capa não aparecer. A textura continua com mapeamento
afim (dois triângulos): um giro forte a distorce como já distorcia a cor.

**Medido no X55 em 13/12/2026, depois da correção do `opengles2` (§6.12)** —
antes disso os números não valiam, porque a GPU falhava a cada apresentação:

| Star Dust, efeitos ligados (30 fps de cadência) | quadros em 10 s | fps |
| --- | --- | --- |
| carrossel 2D | 236 | **23,6** |
| carrossel 3D | 254 | **25,4** |

| 120 quadros desenhados em sequência, `--teclas` | ms/quadro |
| --- | --- |
| acelerado 2D | 22,3 |
| acelerado 3D | **20,5** |
| software 2D | 21,0 |

Ou seja: **o 3D não é mais caro que o 2D no aparelho** — é um pouco mais
barato, coerente com 613 contra 975 chamadas por quadro. O que não se sustenta
é a cadência de 30 fps com efeitos: dá ~24, e isso já era verdade no R35S
(23,8). Sem efeitos a Home parada não redesenha, então não há fps a medir.

#### Quando o X55 voltar, esta é a ordem — e o que cada passo decide

| # | comando | o que ele responde |
| --- | --- | --- |
| 1 | `aparelho.sh procurar` + `diagnostico` | a imagem mudou desde 06/12? **leia `/etc/giochi/build-info.txt`** antes de qualquer número (§12) |
| 2 | `aparelho.sh instalar` | os dois `bin/` chegaram, com `sha256` conferido |
| 3 | `aparelho.sh verificar` | **não-regressão**: o modo 2D continua em 100,0 % (é o padrão, e continua sendo) |
| 4 | `--carrossel 3d --desempenho 15` | **fps**, não desenho: o PC mede 613 chamadas/quadro, e o teto do sistema é 49,0 kdraws/s — a conta do PC não vale para a Mali, onde o custo é rasterização (um cartão girado cobre mais pixels que o reto) |
| 5 | `--dump-frame` em 3D e a mesma Home no PC, girada | a régua do §11: tolerância 12, amostra 3×3 — **não** comparação exata (antialiasing de glifo reprova) |

**Critério para virar padrão:** o aparelho desenhar a Home em 3D com a câmera
animando sem *stutter* perceptível e sem cair abaixo do que o modo 2D faz hoje.
Abaixo disso o 3D fica como opção — foi para isso que ele nasceu como bandeira,
e não como padrão.

### 6.3 Entrada por evdev, não por SDL gamepad

`crates/ui-sdl/src/input_evdev.rs` lê `/dev/input/event*` direto. Motivo medido:
os botões vêm de `gpio-keys`/`adc-joystick`, o `SDL_GameControllerDB` não tem
mapeamento para aparelho custom, e o `buttons.map` mapeia **por código evdev**
enquanto o SDL entrega índice. Uma thread por `event*`, estado é a soma de todos.

**A releitura é obrigatória.** O nó de um controle Bluetooth só existe depois que
ele conecta: até 13/11/2026 os apps liam `/dev/input` uma vez e um controle
pareado em execução nunca era visto. Hoje há varredura a cada **2 s**
(`REVISAO_MS`), idempotente por `HashSet`, com log quando acha algo novo.

`ButtonsMap::parse` acumula `desconhecidos` e `load` avisa **uma vez** — um
símbolo desconhecido era descartado em silêncio e o botão não funcionava
(aconteceu duas vezes: comentário no fim da linha e `KEY_VOLUME*`). **O que foi
ignorado tem de ser dito.** `scripts/verificar-mapa.mjs` lê a lista de símbolos
do **binário**, não de uma cópia.

**A enumeração é por capacidade, e o `Giochi Gamepad` é preferido** (issue #7,
27/11/2026). Medido no R35S, com 4 nós em `/dev/input`:

| Nó | O que é | Papel |
| --- | --- | --- |
| `event0` | jack de fone (`rk817 Headphones`, `key=0 abs=0`) | **ignorado** |
| `event1` | teclado de volume (`gpio-keys-vol`) | `Teclado` — só `KEY_*` |
| `event2` | controle físico (`r36s_Gamepad`) | `Gamepad`, **não aberto** quando há virtual |
| `event3` | **`Giochi Gamepad`** | `Virtual` — a fonte dos `BTN_*`/`ABS_*` |

Classificar vem de `capabilities/{key,abs}` (`core::capacidades::eh_codigo_de_controle`),
não da existência do nó: `key=0 abs=0` é "existe e não declara nada", e tratar
arquivo presente como capacidade foi o que fez o **jack de fone** ser
classificado como controle na primeira versão. Todas as decisões são tomadas
**antes** de abrir qualquer nó — decidir enquanto se abre fazia o launcher
anunciar "sem `Giochi Gamepad`" e abrir o físico, para descobrir o virtual na
linha seguinte.

Se o virtual aparecer **depois** do físico (imagem antiga, ou `S52gamepad`
subindo com o launcher no ar), o leitor do físico é **desligado** por um
`AtomicBool` compartilhado: leitura bloqueante não tem cancelamento, e ler os
dois conta o mesmo botão duas vezes (o defeito do `neon-drift`).

**O analógico é lido desde 01/12/2026.** `EV_ABS` virou `Ev::Eixo` com a origem:
o virtual usa a faixa fixa `-32767..32767` do contrato e dispensa `absinfo`/ioctl;
o físico usa `axis_{x,y}_{min,max}` do `buttons.map`, onde `min > max` é eixo
invertido e o sinal da meia-faixa já desinverte. `frame()` preenche
`stick_x/stick_y` e o `Mapper` do núcleo — que já existia, com `AXIS_DEADZONE` e
repetição — passou a ser o consumidor. Unidade e integração cobertas por teste;
**a leitura no aparelho ainda não foi medida** (§R10). Detalhe em
[`docs/controle-virtual.md`](docs/controle-virtual.md) §3.5. A categoria
**Controle** abre um testador ao vivo (13 botões + X/Y); `--tela teste-controle`
fotografa sem hardware.

### 6.4 O que o kernel promete × o que ele entrega

| Pergunta | Ferramenta | Responde |
| --- | --- | --- |
| o evento chegou? | `aparelho.sh input` | lê `/dev/input` cru, sem mapa |
| o dispositivo declara esse código? | `aparelho.sh capacidades` | lê `B: KEY=` do `/proc` |

| declara? | entrega? | Conclusão |
| --- | --- | --- |
| sim | sim | kernel ok; o problema é `buttons.map` ou `code_for` |
| sim | não | driver ou DTS não registra o evento |
| não | sim | bitmask incompleto; aviso, não veredito |
| não | não | o botão não existe neste hardware |

**O formato do bitmask engana**: o kernel lista as palavras de 64 bits em ordem
**decrescente**, então a última coluna é a palavra 0. `evtest --query` devolve 0
para qualquer código nesta imagem; o `/proc` é a única fonte. `None` (não medido)
≠ lista vazia (medido, nada declarado): no PC o launcher **não avisa**.

### 6.5 Energia, brilho, volume e sono

1. **Qualquer entrada de pessoa acorda** (`Cmd::is_user_input`), e o botão que
   acorda é consumido pelo despertar.
2. **O botão segurado não pode vazar**: `poll_gamepad` roda mesmo dormindo e
   descarta o resto do quadro quando estava travado.
3. **Dormir apaga o backlight**; `apagar` é idempotente e `destravar_tela_apagada`
   reacende se o valor veio 0.
4. **`KEY_POWER`**: toque curto dorme; segurar 1 s abre o menu **ao atingir o
   limiar**, não ao soltar. Sem `KEY_POWER` no mapa, o launcher avisa e o menu
   fica no START.
5. **Volume controla o mixer ALSA de verdade**, e o brilho grava
   `/user/.config/giochi/brightness` (é o que o `giochi-init` lê no boot).

**O brilho tem piso de 5% (`state::BRILHO_MIN`, decisão do dono em 13/12/2026),
e o sono continua apagando.** Abaixo de 5% o painel é indistinguível de
desligado — e aí "a tela apagou" e "o launcher travou" viram o mesmo sintoma
para quem está com o aparelho na mão. O piso vale em **quatro** pontos, e os
quatro foram medidos no X55:

| ponto | por quê |
| --- | --- |
| `reduce::energia::set_brightness` | qualquer caminho de escolha (seta, slider, toque) passa pelo mesmo `clamp` |
| `Backlight::definir_fracao` | é o único ponto que escreve no `sysfs` para **acender**; sem ele um `--brilho 0` furava o piso |
| `Backlight::restaurar_salvo` | uma escolha gravada antes do piso (ou um `1` de uma tela apagada) reabriria o launcher no escuro |
| `Backlight::garantir_minimo`, na abertura | o `sysfs` pode já estar em `1/1666` por uma sessão anterior; a UI lê o valor **já consertado** |

Medido no X55 (`main-71fa755b`, painel `1666`): `--brilho 0` → **83/1666 = 5 %**;
com o painel em `1` e sem arquivo de escolha, abrir o launcher → **83**, e a
escolha gravada passa a ser 83, então o `giochi-init` também nunca restaura
abaixo do piso. `apagar()` continua escrevendo `0` — desligar é função do sono,
não do slider.

**`libasound` é resolvida por `dlopen`, não por link**: o R35S não tem a
biblioteca, e biblioteca ausente é falha de carga — o processo não sobe. Um
binário só, sem feature, e `libasound` não aparece no `NEEDED`.

Bateria e temperatura vêm de sysfs a cada **5 s**, e a decisão de logar é a
função pura `energia_deve_registrar` — comparar `Option` com o sentinela `0`
fazia a linha sair para sempre num aparelho sem sensor.

### 6.6 Wi-Fi e Bluetooth

`semfio.rs` chama `wpa_cli` e `bluetoothctl` e publica `Option<bool>`: `None` =
não sondado, `Some(false)` = medido que não tem. **`None` não é ausência**: no
R35S a tela diz "sem rádio neste aparelho" e o "procurar de novo" fica inerte.

Três armadilhas medidas: **não existe `timeout` na imagem**; **`wlan0` sobe
DOWN** (o app chama `ip link set up` antes de varrer); **`wpa_cli` e `ip` moram
em `/usr/sbin` e `/sbin`**.

**`update_config=1` é o que separa "conectou" de "vai lembrar"** — e é da
imagem, não do app (§17, pedido 2 do documento). Quando `save_config` falha, a
tela diz *"a rede não foi salva: vai pedir a senha de novo"* em vez de silêncio.
**Esperar a associação é o que separa "aceitou" de "conectou"**: 12 s, e ao
falhar devolve o **último estado do supplicant** (`4-WAY_HANDSHAKE` = senha
recusada; `SCANNING` = fora de alcance). A espera vale para os **dois**
caminhos: rede nova e rede `salva` — esta última fazia `select_network` e
devolvia sucesso na hora, o que "conectava" com a senha errada guardada desde
meses.

**"Conectado" é `wpa_state=COMPLETED`, e nada mais.** O `wpa_cli status` traz
`ssid=` durante toda a negociação; ler essa linha transformava *tentando* em
*conectado* (§13). Numa credencial salva recusada, a entrada é **removida** do
supplicant e o teclado reabre com o SSID (`Cmd::RedeSalvaRecusada`) — sem a
remoção o próximo `select_network` repetiria a senha velha.

**Bluetooth como entrada**: o kernel está completo para clássico (`CONFIG_HID`,
`HID_GENERIC`, `BT_HIDP`) e o `CONFIG_UHID=y` já está no fragmento da x55
(conferido no remoto em 26/11/2026). O ponta a ponta **nunca foi medido** — falta
uma imagem construída com esse config. As três provas que diziam faltar
`CONFIG_HID` eram falsas (§13).

### 6.7 Feature `texto`

| Build | Feature | Linka contra |
| --- | --- | --- |
| padrão | `texto` | `libSDL2` + `libSDL2_ttf` |
| enxuto | `--no-default-features` | só `libSDL2` |

O CI constrói **as duas**. `ttf::init()` **não pode ser chamado duas vezes** — a
segunda devolve erro e o launcher volta do app **sem nenhum texto**; o contexto
é por thread (`thread_local`).

**O `bin/` é sempre o build COM `texto`.** O enxuto é diagnóstico, e o script
grava em `bin/<nome>-sem-texto` — nunca no caminho do entregável. Em 03/12/2026
o `bin/giochi-launcher` commitado era o **mudo**: `readelf -d` mostrava só
`libSDL2-2.0.so.0`, e o aparelho dizia `aviso: nenhuma fonte carregada — o texto
não será desenhado`. As fontes e o `libSDL2_ttf` estavam todos na imagem; o
artefato é que não pedia a biblioteca. `tests/bin-com-texto.test.mjs` lê as
`DT_NEEDED` dos três binários e reprova — é a pergunta que o carregador do
aparelho faz, não um `grep` de string (que daria positivo para o `dlopen` do
`libasound`).

### 6.8 Catálogo e lançamento

`catalogo.rs` monta as duas listas e resolve `id → dir + entrypoint`: varre as
quatro raízes e junta com `/opt/giochi/apps/index.json`, com o disco vencendo
(§8). `GIOCHI_RAIZES` sobrepõe as raízes varridas e `GIOCHI_CATALOGO` aponta
outro índice; isolar de verdade exige apontar `GIOCHI_CATALOGO` para um índice
vazio.

**O display precisa ser solto**: `App::encerrar()` **consome** o `App`, e o
`Painter` destruído libera o DRM master. O ciclo é `fork`+`wait` — medido nos
dois aparelhos, o PID do launcher não muda enquanto o app roda, então **não
trocar para `exec`** sem confirmar a linha do init em campo.

**Sair de um app que não responde**: START+B por 1,5 s → `SIGKILL` no filho (o
SDL só posta `SDL_QUIT` na fila). Sem `start`/`b` no mapa, o launcher **avisa** e
segue sem o gesto.

### 6.9 As duas abas **detectam** — decisão do dono, 15/11/2026

```
jogos:  /opt/giochi/games   /user/games
apps:   /opt/giochi/apps    /user/apps
```

`GIOCHI_RAIZES` (separado por `:`) sobrepõe as raízes **varridas**. A varredura
é **conjunta** e a classificação é pelo `kind` do pacote, não pela pasta: os três
jogos do R35S estavam em `/user/apps` e não declaram `kind` — varrer só a raiz do
próprio tipo os faria sumir da Home. Quando o lugar está errado, o log diz a
frase que existe **em duas linguagens** (gerador do PC e detector do aparelho):

```text
catálogo: <slug> (<dir>) está em /user/apps, que é raiz de outro tipo;
  o lugar de um jogo é /user/games (ou declare "kind": "app" no metadata.json, se for um app)
```

**Tema não recebe esse aviso**: o launcher mora em `/opt/giochi/apps`, não declara
`kind` e cairia no padrão jogo — seguir o aviso quebraria o boot.

**O pedido de lançamento carrega o tipo** (`state::Pedido { tipo, indice }`): os
dois índices valem 0 ao mesmo tempo, e um pedido só com o número abriria o item
errado. **Detectar exige pacote com identidade no disco** — a primeira
instalação do `musica` copiou só o binário e ele apareceu como jogo.

**Vigiar: foco e desenho descrevem a mesma lista.** `settings_rows()` (núcleo) e
`views::linhas_da_categoria` (desenho) já divergiram e dessincronizaram o
carrossel; há teste reprovando.

### A detecção é **contínua**, não só na abertura — 01/12/2026

Até aqui a varredura acontecia **uma vez**, ao subir o processo. Medido: instalar
um jogo pelo painel do PC com o launcher aberto não fazia cartão nenhum
aparecer — "não detecta o jogo instalado", com o dado certo no disco. Detectar
uma vez por processo transforma "não aparece" e "não existe" na mesma coisa.

Hoje o launcher revisa a cada **2 s** (mesmo intervalo da releitura do
`/dev/input`, e pelo mesmo motivo) e a revisão custa uma `stat` por raiz:

| peça | onde | o que faz |
| --- | --- | --- |
| `catalogo::impressao` | `ui-sdl` | **assinatura barata**: `mtime` + contagem de entradas por raiz, e `/user/ports` junto |
| `App::revisar_catalogo` | `ui-sdl` | comparou e mudou? roda `portmaster::sincronizar` (o port instalado vira cartão) e `Catalogo::detectar_podado` |
| `Cmd::Catalogo` | `core` | troca as listas **e reancora** `carousel`, `selected_game` e o foco |

**Três decisões que vieram de erro:**

1. **A varredura inteira não pode rodar a cada quadro.** Abrir `index.json` e um
   `metadata.json` por app, num cartão SD, a 60 Hz, travaria a interface por um
   dado que muda quando alguém instala algo. A assinatura é o que separa "conferir
   se mudou" (uma `stat`) de "reler tudo".
2. **Trocar as listas sem reancorar troca um defeito por outro.** `carousel` e
   `selected_game` são **índices** nelas; uma lista que encolhe deixa o destaque
   apontando para fora. Por isso a troca é um comando do núcleo, com testes de
   lista que encolhe, lista que esvazia e jogo aberto que sumiu — não um `state.games = …` na UI.
3. **As raízes são parâmetro de `impressao_de`, não `GIOCHI_RAIZES`.** Dois testes
   em paralelo se atropelaram mexendo numa variável de ambiente — a mesma família
   da armadilha do `SIGTERM` (§13): estado global não se testa em paralelo.

O log nomeia o que mudou (`config: entrou o app «x»`), porque "3 app(s)" responde
"detectou?" e não "detectou o meu?".

**O que a assinatura não pega, e por que não importa:** trocar um arquivo
* dentro* de um app não muda o `mtime` da raiz. Isso não muda cartão nenhum —
título, capa e entrypoint vêm do `metadata.json`; reinstalar pelo
`instalar-pacote` remove e recria a pasta, e aí muda.

### 6.10 Idioma e tema

Dez idiomas, **os do site**, na ordem do site: `en`, `zh`, `hi`, `es`, `fr`,
`ar`, `bn`, `pt`, `ru`, `ur`. Padrão **inglês**, escolhido na primeira abertura
(boas-vindas) e trocável em Config › Aparência. `Idioma::PADRAO` é `En`, mas
quem decide a boas-vindas é `State::idioma_definido` — "não escolhido" ≠
"escolhido como inglês".

A tabela fica em `core/src/idioma.rs` (uma linha por chave, dez colunas) e o
desenho pede a chave (`t(state, Chave::X)`); `Chave` é `#[repr(usize)]` e a linha
`i` **tem** de ser a chave `i`. Fonte é escolhida **por texto**
(`Painter::fonte_para`), e a cadeia inclui as fontes dos dez — a lista de
idiomas desenha os dez nomes nativos o tempo todo.

`ar`/`ur`: **shaping funciona** (`SDL2_ttf` puxa HarfBuzz; 99,8 % de identidade
entre aparelho e PC). **Bidi de parágrafo misto e layout espelhado não existem** —
fonte não conserta, e `Idioma::dir()` devolve `Rtl` sem nenhuma tela inverter.

**Tema**: `Tema` no estado, `Paleta` + `theme::accent()` lendo o tema do quadro,
arquivo em `/user/.config/giochi/theme`. Acrescentar um tema é variante +
entrada em `TODOS` + `Paleta` novo + [`Tema::efeitos`], e o `match` exaustivo não
deixa compilar sem a paleta. Hoje há **dois** (decisão da issue #11, 13/12/2026):

| tema | o que é |
| --- | --- |
| `giochi-dark` (`Giochi Dark`) | a paleta de produção, sem camada de efeitos |
| `star-dust` (`Star Dust`) | **a mesma paleta** com os oito efeitos — o que era o app `launcher-star-dust` |

A camada de efeitos mora em `crates/ui-sdl/src/efeitos.rs` **do launcher**, e o
app separado a inclui por `#[path]` (a dependência vai do app para o launcher,
nunca ao contrário). A cor não muda entre os temas de propósito: é o que torna
`star-dust --sem-efeitos` **idêntico byte a byte** ao tema de produção — a prova
do §7. `--tema <id>` abre um tema sem gravar, como o `--idioma`.

**A camada é fundo** (decisão do dono, 20/12/2026): `App::render` chama
`Efeitos::desenhar` depois do `clear(theme::bg())` e **antes** das views, na
ordem fundo azul → efeitos de poeira → varredura horizontal (a banda de ponta a
ponta que desce a cada 10 s) → caixas, cartões 3D e textos. Antes ela era
desenhada depois das views e a banda passava por cima do texto e dos cartões. O
halo do foco é a única exceção: fica depois das views porque lê `layout.hits`
publicado por elas, e as faixas são por fora do retângulo focado — não cobrem a
caixa nem o texto. O teste está em `scripts/verificar-star-dust.sh` e no CI do
launcher: com `GIOCHI_EFEITOS_SO=varredura --efeitos-quadros 162` (quadro 163, a
banda cruza o centro) o miolo do quadro tem de ser idêntico ao de
`--sem-efeitos`.

**O tema de efeitos redesenha a 30 fps para sempre** — não só quando algo muda
como no `giochi-dark`. Foi isso que, em 27/12/2026, expôs um vazamento por
quadro que existia calado: `Painter::text` criava uma `SDL_Texture` por texto e a
`unsafe_textures` do `sdl2` tira o `Drop` da `Texture`, então ela só morria com o
canvas. No X55 isso estourou `max_map_count` em ~150 s (SIGSEGV 139); corrigido
com `destroy()` explícito em `draw.rs::text`, e `scripts/verificar-vazamento.mjs`
mede o RSS do binário real no CI (§13, §14).

`Tema::efeitos` é **do tema**, não uma chave à parte: duas chaves permitiriam a
combinação que ninguém desenhou (efeitos sobre a paleta errada) e fariam o
usuário procurar qual combinação é a boa. O risco de trazer a camada para o
processo de boot é dito em [`docs/star-dust.md`](docs/star-dust.md): ela é
**opt-in** e o tema padrão não a liga. Completo:
[`docs/idiomas.md`](docs/idiomas.md).

**Onde a configuração mora: `/user/config/launcher.json` (GIOCHI-APP#10,
30/12/2026).** O launcher grava em `/user/.config/giochi/` (idioma, tema,
brilho, volume, `home_carousel`, `video_driver`, `usb_mode`, `render`) e a cria
sozinho; `/user/config/` nasceu no sistema em 03/12/2026 (`GIOCHI-SYSTEM`
`6f77ed5`: `post-build.sh`, `S20userdata` e a whitelist do `grow`). Desde
30/12/2026 o launcher **consolida as escolhas em `/user/config/launcher.json`**
(`ui-sdl/src/preferencias.rs`: `ARQUIVO_PERFIL`, `migrar_perfil`,
`brilho_salvo_perfil`/`volume_salvo_perfil`, `atualizar_campo_em`). Na primeira
abertura, se o arquivo não existe, ele é criado a partir dos arquivos legados
(log: `perfil: /user/config/launcher.json criado a partir de
/user/.config/giochi (...)`); cada `salvar_*` grava o legado **e** o campo JSON,
e a leitura prefere o JSON (o legado é reserva — e é o que o `giochi-init` lê
para o brilho no boot). Campos: `versao`, `idioma`, `tema`, `brilho` (% 5–100),
`volume` (0–100), `carrossel_home`, `driver_video`, `modo_usb`, `render`. JSON
corrompido vira "sem perfil" com aviso no log, e valor fora da faixa é
limitado (brilho respeita o piso de 5%). Medido no X55 em 30/12/2026: a
migração criou o arquivo (`idioma=pt tema=- brilho=50 volume=50`); `KEY_VOLUMEUP`
injetado no `Giochi Gamepad` logou `volume: 50% -> 55%` e atualizou `volume` no
JSON; editar `idioma` no JSON para `en` (legado ainda `pt`) fez o launcher abrir
em `English (en)` — e voltar a `pt` pelo JSON. O manifesto do launcher subiu
para **0.2.0** (`app/device/launcher/metadata.json`) e `verificar-telas` passou
a rodar também em **1920×1080** (16 telas × 4 tamanhos).

### 6.11 Ports do PortMaster (26/11/2026)

**O PortMaster é de outra equipe** — a comunidade
[`PortsMaster`](https://github.com/PortsMaster/PortMaster-New): a loja, o
catálogo e os ports são deles, e os ports são gratuitos. O que é deste
repositório é o `giochi-ports`, um invólucro de `sh` que roda o `pugwash` deles
dentro do `bwrap` (rootfs somente-leitura) porque port chega **sem assinatura**.
O crédito está no título do cartão, no `developer` lido do `gameinfo.xml` do
pacote, no `licenseUrl` e no bloco `CRÉDITOS` do script gerado; cada port credita
quem o portou, do `port.json`.

O PortMaster instala em `/user/ports` (`<nome>.sh` + `<nome>/`, ou
`<nome>/<nome>.sh`), e o launcher varre `/user/apps`. `portmaster.rs` fecha a
ponte, na abertura e **antes** da detecção:

```text
/user/apps/portmaster-<nome>/
├── .portmaster-port      # marca: só o que tem esta marca é podado
├── metadata.json         # kind: app, entrypoint: bin/portmaster-<nome>
└── bin/portmaster-<nome> # 755 — exec giochi-ports --rodar "<nome>"

/user/apps/portmaster/            # a LOJA (a GUI do PortMaster)
├── .portmaster-port              # marca "#loja-portmaster" (sentinela, não é port)
├── metadata.json                 # category: Loja, developer do gameinfo.xml
└── bin/portmaster                # 755 — exec giochi-ports --liberar-drm
```

A loja precisa de `--liberar-drm` e não de `--rodar`: ela **abre a GUI**, que tem
de pedir a tela. É o modo que o `giochi-ports` documenta ("para o launcher, abre
a GUI, e o devolve"), e ele só funciona porque o launcher morre de `SIGTERM`
(abaixo). Sem o cartão da loja, instalar um port exigiria SSH — o usuário do
aparelho não tinha como.

O `giochi-ports` roda `python3 ./pugwash` direto, sem passar pelo
`PortMaster.sh` deles. Duas coisas do caminho oficial ficavam por conta do
cartão — sem elas a loja não abre (medido no R35S em 26/11/2026); **hoje as duas
estão também no wrapper** (pedido 6, §17) e o cartão mantém a cópia idempotente
para abrir em imagem anterior à correção:

- **`mkdir -p /user/home`**: o sandbox monta `--bind /user/home /root` (o rootfs
  é somente-leitura lá dentro e o PortMaster escreve em `$HOME`), e o `bwrap`
  **recusa** fonte inexistente — `bwrap: Can't find source path /user/home`. O
  launcher morre de `SIGTERM`, o wrapper devolve erro e **a tela não muda**.
  Medido no X55 em 01/12/2026 na imagem `main-6831a69`, com o cartão recém-criado
  e detectado. A correção de fundo é do `giochi-ports` (pedido 9 do §17,
  [`GIOCHI-SYSTEM#10`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/10));
  o cartão gerado cria o diretório, idempotente, como faz com o `.pugwash-reboot`;
- **`PYSDL2_DLL_PATH=/usr/lib`**: o GUI é `pysdl2`; sem a variável ele carrega o
  SDL2 de `exlibs/` do pacote, que não tem KMSDRM, e o erro é
  `No available video device` — que aponta para o pysdl2, não para o driver.
  É o `pm_hook_gui_env` deles;
- **apagar `.pugwash-reboot` antes de abrir**: o `pugwash` lê esse arquivo
  *depois* de inicializar o SDL e, se existe, **pula o `pm.run()`** e retorna 0.
  A loja "abre" e fecha na mesma hora, sem mensagem. O `pm_launch.txt` apaga
  antes de cada execução; o arquivo estava lá desde 20/11 e nada abria. Mesma
  família do marcador de DRM: estado que sobra e mente sobre a próxima.

- O `entrypoint` **precisa** começar em `bin/`: o detector recusa o layout da
  raiz que o pedido original sugeria (`entrypoint inválido ... (precisa começar
  em bin/)`, medido no R35S).
- O slug nunca começa com `launcher`, então a poda de tema não o alcança.
- Conteúdo igual **não reescreve** (é cartão SD); port removido apaga o cartão;
  diretório sem a marca nunca é tocado.
- O marcador de DRM **é** criado nesse caminho, e isso é esperado: o
  `giochi-ports` pergunta por **descritor** (`/proc/*/fd` → `card0`), e o
  launcher mantém `card0` aberto até morrer. Criar o marcador sem matar o dono
  seria mentir ao `giochi-init`; matar e sair por sinal é o contrato (abaixo).
- `--sincronizar-ports` exercita o módulo sem abrir a interface (abrir custa uma
  volta do `giochi-init`, cuja cota é pequena — §13).

**O launcher tem de morrer de `SIGTERM` durante o filho — é o contrato dele com
o `giochi-ports`.** O port não pede só "o DRM livre": ele lê `/proc/*/fd` atrás
de `card0` e manda `SIGTERM` no dono, contando que o supervisor devolva a
interface quando o marcador sumir. O launcher mantém `card0` aberto (é a libmali
do `opengles2`, não o SDL: soltar o `VideoSubsystem` **não** fecha, medido) e,
sem a correção, o SDL engolia o sinal no laço de espera: o `giochi-ports`
desistia em 6 s e **o cartão não abria**, sem mensagem na tela. Hoje
`lancar_com_saida` arma um handler que repõe o default e se reergue (morrer por
sinal, não `exit(143)`: `giochi-init` zera a cota em saída por sinal).

Medido no R35S em 26/11/2026, no ciclo completo: launcher sai por `SIGTERM` →
`FORM video: opengles2 renderer, vsync on` dentro do `bwrap` → marcador presente
durante o port → usuário sai → marcador removido → **supervisor devolve o
launcher com o DRM**. E um app comum (`musica`) continua voltando: a correção não
mexeu nesse caminho.
Detalhe, medições e o que **não** foi feito (aba própria, PortMaster na loja):
[`docs/portmaster.md`](docs/portmaster.md).

### 6.12 Backend de desenho: o `opengles2` quebrava a GPU — **corrigido** em 13/12/2026

Duas imagens seguidas, dois estados. O registro fica porque o sintoma não
aponta para a GPU em lugar nenhum, e porque o **teste** que separa vale para
qualquer regressão futura.

**Antes (`main-71fa755b`, 11/12/2026).** Todo cliente que apresentava quadro
pelo `opengles2` sobre KMSDRM provocava falha de página:

```console
panfrost fde60000.gpu: Unhandled Page fault in AS0 at VA 0x…
        exception type 0xC1: TRANSLATION_FAULT_1 · access type 0x2: READ
```

Na tela: **pisca e cai** — o primeiro quadro aparece e os seguintes não. O
processo continuava vivo, com os descritores de `/dev/dri` e o laço de 60 Hz,
então o `giochi-init` não tinha o que reiniciar e **não havia uma linha de erro
no app**. A causa estava no *FBO de rotação → scanout* do `libSDL2`
patcheado, e não era o crate (`sdl2` 0.37 e 0.38 davam as mesmas 20 falhas;
`software` dava zero).

**Depois (mesma noite).** A `libSDL2` foi substituída e o FBO de rotação saiu do
caminho quente: o log deixou de imprimir `FBO de rotacao ativo`, e o mesmo
teste passou a dar **0** falhas. Números, no mesmo aparelho, com os mesmos
comandos:

| | antes | depois |
| --- | --- | --- |
| 30 linhas de SDL puro, `opengles2`, 40 quadros | **+20** | **0** |
| launcher `opengles2`, 40 teclas, 2D | **+10** | **0** |
| launcher `opengles2`, 40 teclas, 3D | **+10** | **0** |
| `dmesg \| grep -c 'panfrost.*Page fault'` desde o boot | 130–527 | **0** |

**A lição virou ferramenta.** Toda comparação de quadro deste repositório roda
com `SDL_RENDER_DRIVER=software` (é o que o `--dump-frame` precisa), então **o
caminho que aparece na tela nunca era exercitado** — foi assim que a GPU
quebrada passou por três rodadas com 99,8 % de acerto. `aparelho.sh verificar`
passou a desenhar 20 quadros pelo acelerado e a reprovar se o contador de
falhas do `dmesg` subir. O negativo desse teste é a medição de cima: os mesmos
20 quadros davam +10 na imagem quebrada.

**O contorno continua existindo, como botão de pânico:**
`/user/.config/giochi/render` aceita `auto` (padrão), `software` e
`opengles2`, e `--render <id>` **grava** — ao contrário de `--idioma`/`--tema`,
que são diagnóstico, porque conserto que some no reboot é o defeito de novo.
`GIOCHI_GLES` e `GIOCHI_RENDER` continuam vencendo, para medir sem mexer na
escolha de quem usa o aparelho. Hoje o X55 está em `auto` e desenha acelerado.

### 6.13 Home: carrossel sem duplicata, últimos 5/mais jogados, driver de vídeo e log — 24/12/2026

> Detalhe e verificações desta rodada: [`docs/carrossel-driver-log.md`](docs/carrossel-driver-log.md).
> Medido no PC (`--dump-frame`, `verificar-telas`, `verificar-capas` e testes);
> **não medido no X55** (aparelho fora de alcance nesta rodada).

**O carrossel duplicado era o anel com índice cru.** Com menos de cinco jogos,
`carrossel3d::cena` repetia o índice (`rem_euclid`) e posicionava pelo índice
absoluto em vez do deslocamento; o mesmo cartão saía duas vezes espelhado (e o
2D desenhava o mesmo vizinho dos dois lados com `n == 2`). Agora `cena` usa os
deslocamentos por proximidade sem repetir índice e posiciona pela cópia mais
próxima no anel relativa à câmera; o 2D só desenha um vizinho quando há dois
jogos (nenhum quando há um).

**A Home mostra no máximo cinco jogos**, escolhidos em **Config › Aparência ›
Carrossel**: *Recentes* (os últimos abertos, `last_played_at`) ou *Mais jogados*
(`play_count`, depois horas). `State::home_games()` deriva a lista; sem
histórico nenhum cai nos primeiros cinco do catálogo. O histórico vive em
`/user/.config/giochi/played` (`historico.rs`, uma linha por slug; abertura
gravada antes de lançar, duração somada no retorno) e alimenta também a data/horas
do detalhe e o filtro Recentes. `GIOCHI_SEM_HISTORICO=1` zera o histórico para a
verificação de quadro aparelho × PC não divergir.

**Driver de GPU em Config › Sistema** (`Panfrost` ↔ `libmali (experimental)`):
o driver é escolhido **no build do GIOCHI-SYSTEM** — a imagem padrão tem
Mesa/panfrost e a compilada com `GIOCHI_WITH_LIBMALI=1` tem o blob da ARM
(`libmali.so.1`, GLES 3.2), o `mali_kbase.ko`, o marcador
`/etc/giochi/gpu-libmali` e o `S16mali` (`config/libmali-kernel.fragment`
desliga `CONFIG_DRM_PANFROST`; os dois não convivem no mesmo kernel). O
`ui-sdl/src/gpu.rs` detecta a imagem (marcador libmali; driver `panfrost` do nó
de render/`/sys/bus/platform/drivers/panfrost`; `None` no PC), no boot garante
o `mali_kbase` chamando `/etc/init.d/S16mali start` quando `/dev/mali0` falta
e loga versão/GL do marcador, e `App::sync_driver_video` **recusa** com toast
(`ToastDriverIndisponivel`) a escolha do driver que a imagem não tem — o estado
volta ao driver real, o popup sai e nada é gravado; quando a escolha é o driver
da imagem (ou no PC sem GPU detectada), grava `/user/.config/giochi/video_driver`
e mantém `Overlay::AvisoReinicio` (modal nos dez idiomas; `A`/`B` fecham e
devolvem o foco para a linha). `panfrost-experimental` vira `libmali` na
leitura. `/user/.config/giochi/render` (`auto`/`software`/`opengles2`) continua
sendo o seletor **do backend do SDL** (§6.12), separado desta linha.

**Log persistente**: `ui-sdl/src/log.rs` grava `stderr` também em
`/user/.giochi/launcher.log` (64 KiB, rotação `.1`; `GIOCHI_LOG` sobrepõe no PC),
com banner de pid/args, hook de pânico, revisão de catálogo ("sem reiniciar o
launcher"), lançamento/duração/retorno de sessão, troca de driver/carrossel e
encerramento. `aparelho.sh log` mostra `launcher.log`, o `init.log` do
supervisor, `/run/giochi/launcher-parado` e o `/tmp/giochi.log` manual — é o que
separa "voltou de um jogo", "estava revisando o catálogo" e "o processo caiu e
o supervisor subiu outro".

**Verificado:** 460 testes Rust do launcher (254 ui-sdl + 206 core), 249 do Star
Dust, clippy `-D warnings` nos dois, `verificar-telas` 15 telas × 3 tamanhos,
`verificar-capas` (Home 2D/3D, Biblioteca, Apps, 11 emuladores), log e rotação
com `GIOCHI_LOG`, lançamento de jogo falso com retorno e `--teclas` no driver.
**Medido no X55 em 24/12/2026** (`main-d78628bf`): `aparelho.sh verificar` =
99,9 % contra o PC com 4 jogos sem cartão repetido e 0 falha de GPU; o driver
gravou e releu `/user/.config/giochi/video_driver` no cartão (`panfrost ↔
panfrost-experimental` — depois renomeado para `libmali`) com popup capturado
pela tela `aviso-driver`; o jogo temporário em `/user/games` foi detectado ao
vivo (`assinatura mudou — revisando (sem reiniciar o launcher)` / `entrou o
jogo`), lançado com registro em `/user/.config/giochi/played` (`sessão: ...
terminou` / `durou 0s — voltando à interface`) e ao ser removido logou `saiu o
jogo`. **Medido no X55 em 26/12/2026** (imagem panfrost `main-d78628bf`): boot
loga `driver de vídeo: panfrost (panfrost atual)` e a seleção de `libmali
(experimental)` é recusada com toast, sem gravar `video_driver`. **Não medido:**
toque físico no popup (usado `--teclas`), persistência depois de um reboot real
e uma imagem compilada com `GIOCHI_WITH_LIBMALI=1` em hardware (o
GIOCHI-SYSTEM ainda não mediu esse modo; os testes de `gpu.rs` cobrem marcador,
`S16mali start` e detecção).

### 6.14 Modo USB em Config › Sistema e atualização OTA — 29/12/2026 (OTA medida em 30/12/2026)

> Detalhe, tabela de comandos e verificação: [`docs/usb-e-atualizacao.md`](docs/usb-e-atualizacao.md).

**Modo USB em Config › Sistema.** A quarta linha de `system` (`Modo USB`) cicla
com `← →`: `Device (RNDIS)` → `Device (ECM)` → `Host` → `Armazenamento em massa`
→ `Desligado` → volta ao primeiro. O núcleo guarda `ModoUsb` (`core/src/state.rs`
+ 8 chaves de idioma novas nas dez colunas); o `ui-sdl/src/usb.rs` chama os
scripts do Giochi System (`giochi-usb --host/--device`, `giochi-usbnet
--rndis/--ecm/--ms/--ms-stop/--stop`), confere o estado real pelo sysfs e não
escreve no sysfs por conta própria. `App::sync_modo_usb` (nos dois launchers)
aplica a troca, grava `/user/.config/giochi/usb_mode` (exceto `mass-storage`),
loga `usb: modo ... -> ...` e mostra toast; em falha relê o modo real, volta o
estado e mostra o toast de erro. No boot, `usb::preparar_inicial` lê o arquivo
e só reaplica quando difere do estado real; **`Armazenamento` nunca é reaplicado
no boot** porque desmonta `/user`.

No X55 não há `usb-role-switch` (papel fixo no DT): `Host` devolve erro com a
mensagem certa antes de chamar script. `Armazenamento` pausa o arquivo de log
(`log::pausar_arquivo`) antes do `--ms` — senão o `umount` de `/user` falha com
`target is busy` pelo descritor do launcher —, suspende a revisão de catálogo
enquanto `/user` está com o PC, e na saída roda `--ms-stop`, `/etc/init.d/S20userdata`
e `log::retomar_arquivo` depois de conferir `/proc/mounts`. O `--ms-stop` já
restaura o RNDIS; se o sysfs confirmar, não reconstrói o gadget.

**Atualização pelo launcher (OTA): implementada em 29/12/2026.** O Giochi
System tem `/usr/bin/giochi-update` desde 27/12/2026 (`--auto` verifica e baixa
no boot/rede, `--instalar` só com confirmação). O launcher ganhou a linha 4 de
`system` (`Atualização do sistema`; `settings_rows("system") = 5`), que mostra o
que o aplicador respondeu, e o overlay `Overlay::Atualizacao`: `A` pede
`--check --json`, roda `--baixar` se houver versão nova não baixada e chama
`/usr/bin/giochi-update --instalar` só depois da confirmação (caminho absoluto,
thread própria em `ui-sdl/src/atualizacao.rs` — compartilhado com o Star Dust
por `#[path]`); `B` cancela, exceto em `Aplicando`. 16 chaves novas nas dez
colunas (`SetUpdate`, `Update*`, `ToastUpdate*`). Imagem sem o aplicador (PC,
imagem antiga) mostra *Indisponível nesta imagem*. O launcher não baixa nem
grava imagem por conta própria: hash, MBR e `/user` são do `giochi-update`.

**Verificado (29/12/2026):** 485 testes Rust do launcher (270 ui-sdl + 215 core),
265 do Star Dust, clippy `-D warnings` e `--no-default-features` nos dois,
`verificar-telas` 16 telas × 3 tamanhos (inclui `atualizacao`), `verificar-capas`,
`verificar-star-dust`, e OTA no PC com script falso (`GIOCHI_UPDATE_BIN`:
`--status`, `--check` + `--baixar`, `--instalar` ok/erro), além da troca de modo
USB com `GIOCHI_USB_BIN_DIR`. **Medido no X55 em 26/12/2026**
(`main-d78628bf`): binários arm64 instalados com sha256 conferido,
`aparelho.sh verificar` = 99,9 % e 0 falha de GPU, log do launcher com
`usb: modo ativo rndis`.

**OTA medida no X55 em 30/12/2026** (imagem 0.1.7.1, `main-9a78acd`, Wi-Fi):
o launcher chamou o `--status --json` do aplicador na abertura e, com `A` na
linha 4 (foco forçado por `--tela sistema --foco conteudo:4`, botões injetados
no `Giochi Gamepad`), chamou `--check --json` + `--baixar` de verdade — imagem
`giochi-powkiddy-x55-0.1.7.1.img.xz` (72 314 132 B, sha256 `93b21a75…` igual ao
`release.json` da v0.1.7.1) — abriu o `Overlay::Atualizacao` e o `A` confirmou
`--instalar`: o aplicador remontou `/` em somente leitura, gravou p1+p2,
preservou `/user` e reiniciou. Depois do boot: `/etc/giochi/os-version` =
0.1.7.1, `estado` com `instalado_em=2026-12-30T07:04:30Z` e
`versao_instalada=0.1.7.1`, imagem removida, launcher `atualizacao: canal=
giochi-update disponivel=false ... instalada=0.1.7.1`, `/user` intacto. Como
não havia release mais nova, o "disponível" foi produzido apontando
`/etc/giochi/os-version` a 0.1.6 e instalando a própria 0.1.7.1 oficial.
**Não medido no X55:** a troca real de modo USB pelo cabo
(ECM/Desligado/Armazenamento derrubam o `usb0` que carrega o SSH; Host é
recusado antes do script) — fazer o primeiro teste de Armazenamento com o
console na mão.

## 7. Apps sobre a engine: Star Dust e Música

| App | Estado | O que é |
| --- | --- | --- |
| `launcher-star-dust` | ready | o launcher de produção **mais** 8 efeitos (29 chamadas de desenho). Desligado, é idêntico **byte a byte** ao launcher. Desde 13/12/2026 o efeito também é `Tema::StarDust` **dentro** do launcher, e este app fica como a prova (§6.10) |
| `musica` | ready | o primeiro app `image` que não é tema: carrossel, transporte completo, 120 testes sem SDL, quadro **100,00 %** idêntico ao do PC |

**O núcleo do Star Dust era uma cópia e ficou para trás** (4244 linhas contra
4631, sem `pede_conexao` nem `PasswordActions`): o botão "Conectar" aparecia e
não funcionava. Hoje o `Cargo.toml` aponta por caminho — **divergência
impossível, não improvável**. (O `launcher-teste`, que fazia isso primeiro, foi
removido em 02/12/2026 por não compilar há semanas: dependia do repo irmão
`GIOCHI-ENGINE-3D` e a aridade de `breadcrumbs` já divergia.)

Efeitos: `draw_rect` é **uma chamada de backend por retângulo**, e é por isso que
o halo custa 4 bandas em vez de `stroke_round_rect` (162 chamadas/+7,3 ms contra
27 chamadas/+3,1 ms). A conta do traço arredondado é `6,4 × raio + 4`: o
`arc_corner_dev` emite **uma `draw_line` por segmento**, com `r × 1,6` segmentos
por canto. Medido no §2 de [`docs/desempenho.md`](docs/desempenho.md): é o que
faz o cartão 3D (dois quads) custar 362 chamadas **menos** que o 2D. A cadência é
própria (30 fps) e o `rastro` é disparado por `cmd.is_user_input()`, não por "o
estado mudou".

```bash
bash scripts/verificar-star-dust.sh              # 640x480
bash scripts/verificar-star-dust.sh --tamanho 1280x720
```

Completo: [`docs/historico/apps-e-catalogo.md`](docs/historico/apps-e-catalogo.md),
[`docs/star-dust.md`](docs/star-dust.md), [`docs/musica.md`](docs/musica.md).

## 8. O catálogo do aparelho

Duas camadas: **varredura** das quatro raízes (o aparelho, sempre) e
**`index.json`** (complemento para conteúdo fora delas, e contrato de
`docs/integracao.md`). **O disco vence** na junção — um pacote varrido substitui
a entrada do índice para o mesmo slug, com o `dir` real.

| Regra do gerador (`gerar-catalogo.mjs`) | Por quê |
| --- | --- |
| `status: scaffold` fica fora | `bin/` vazio; cartão que não abre é pior que cartão ausente |
| `distribution: host`/`store` fica fora | roda no PC / é instalado em `/user` |
| **tema** (`role: shell` **ou** prefixo `launcher`) fica fora | senão o launcher lista a si mesmo |
| `entrypoint` precisa existir | idem scaffold, mas medido no arquivo |

**Duas respostas, dois títulos.** O gerador devolve `avisos` com `gravidade`:
`fora` é o que **não entrou** (`GRAVIDADE.FORA`), e `aviso` é o que **entrou com
ressalva** — lugar errado, entrada substituída, cópia duplicada. Imprimir as
duas sob "ficam de fora" fazia a ferramenta dizer que o app estava fora e
publicá-lo no mesmo comando (medido no X55 em 01/12/2026: quatro jogos). O
invariante tem teste: **nada que entrou no catálogo pode ser anunciado como
fora** (`separarAvisos`).

**Quando o mesmo `id` existe em duas raízes, `/user` vence `/opt/giochi`** — e a
ordem é decidida em `mesclarInstalados`, não pela ordem em que o `for` do shell
do aparelho entregou a lista. Com a precedência vindo do glob, inverter a ordem
fazia a **imagem** vencer a instalação: o usuário atualizava o app e continuava
rodando a versão velha, sem aviso.

```bash
bash scripts/aparelho.sh catalogo        # gera, confere no aparelho e publica
node scripts/gerar-catalogo.mjs --lista  # quem entra, o que entrou com aviso, e o que fica fora
```

**O `dir` do aparelho não é derivável do repo e depende do `kind`**:
`<grupo>/<slug>` é `/opt/giochi/games/<id>` para jogo e `/opt/giochi/apps/<id>`
para app (`dirDoApp` em `scripts/lib/catalogo.mjs`, com teste).

**A guarda de tema existe dos dois lados**: `--catalogo-adicionar` (o próprio
aparelho) **recusa** um `launcher-*.giochi` com o motivo, e `podar_temas` fecha
o que sobra em tempo de execução — o PC que gera o índice não sabe o que estará
no aparelho. As duas podas usam um `reter` privado e cobrem **as duas listas**.

**A conferência que importa é no aparelho**: `aparelho.sh catalogo` percorre cada
`dir/entrypoint` por SSH e **reduz** o catálogo antes de publicar. Projeção de
verdade reflete remoção, não só adição.

Completo: [`docs/historico/apps-e-catalogo.md`](docs/historico/apps-e-catalogo.md).

## 9. Os programas de PC

**forge e store — Python, biblioteca padrão apenas.** A loja tem de funcionar
numa máquina limpa, o que torna o `.pyz` possível: **um** arquivo, idêntico nos
três sistemas, ~14 KB, determinístico (`zip.mjs` escreve o ZIP à mão para não
gravar `mtime` de origem).

```bash
bash scripts/testar-apps-pc.sh            # 231 testes
node scripts/empacotar-pc.mjs             # .pyz + .sh + .cmd + SHA256SUMS
app/pc/painel/bin/giochi-painel              # http://127.0.0.1:8710
```

Três regras de classificação que só existem porque a medição derrubou a crença
anterior: **o painel é do aparelho, não do SoC** (X55 720×1280 e X35H 640×480,
os dois RK3566); **a tela é comparada com o espaço de projeto** (`720×1280` vira
`1280×720`); e **`godot_runtime` tem três estados** — só `False` reprova. A RAM
dos perfis é a **medida** (`/proc/meminfo`), não o valor nominal do SoC.

**painel** serve em `127.0.0.1:8710`, **chama** o forge e o store (não os copia),
usa `importlib.resources` (dentro de um `.pyz` não existe diretório ao lado do
módulo) e **confere o cabeçalho `Host`** — loopback sozinho não impede DNS
rebinding.

**loja** (Rust + SDL2): `PacoteVerificado` prova origem; `LicencaAssinada` prova
compra e exige a chave do aparelho — **tipos diferentes**, e é o sistema de tipos
que impede "autêntico" virar "comprado". A loja **não vê cartão** (checkout
hospedado), **não se declara paga** e **não inventa código PIX**. Uma função
decide a grade (`grade_para` + `mover`, com teste de propriedade) e o desenho e a
navegação leem dela.

### Emuladores de terceiro na loja — 20/12/2026

O Giochi System suporta RetroArch (`giochi-retro`), PPSSPP (`giochi-psp`) e
cores libretro (`giochi-ds`, `giochi-dc`, `giochi-scummvm`, `giochi-ps2`,
`giochi-3ds`, `giochi-j2me` e o Core Downloader). Todos são de terceiros
(GPL/MPL) e por isso moram em `/user`, não na imagem assinada. O que faltava era
a **loja baixar e entregar**:

| Peça | Onde | O que faz |
| --- | --- | --- |
| catálogo | `app/pc/store/src/giochi_store/emuladores.json` (viaja no `.pyz`) | 12 itens: `retroarch` (r6), `ppsspp` (r3), `n64` (r2), `nds`, `nes`, `gba`, `megadrive`, `dc` (r2), `scummvm`, `ps2`, `3ds` (r2), `j2me` (r3); cada um com URL https, sha256, tamanho, marcador e ferramenta do console |
| download/conferência | `giochi_store.emuladores` | `baixar` confere **tamanho e sha256**, grava o `.sha256` ao lado e recusa cache/arquivo local que não bate; `extrair` valida o tar/zip antes de escrever, preserva o bit de execução e exige que o marcador seja **ELF64 aarch64** |
| CLI | `giochi-store emuladores` | `--listar`, `--id <id> --destino <dir>` (pacote cru), `--id <id> --ponto <dir>` (extrai no layout de `/user`), `--arquivo <local>` (mesma conferência) |
| aparelho | `scripts/aparelho.sh emuladores` / `emulador <id>` | baixa no PC, envia para `/user/.emuladores` e chama a ferramenta do sistema (`giochi-retro --instalar` / `giochi-psp --instalar` / `giochi-j2me --instalar`) ou extrai o core em `/user/retroarch/cores`; checa `/user` montado, dependência (`retroarch`), ferramenta do sistema (inclusive o wrapper do `--status`: `giochi-dc`, `giochi-scummvm`, `giochi-ps2`, `giochi-3ds`, `giochi-j2me`) e espaço antes |
| painel | `GET /api/emuladores`, `POST /api/console/emuladores` | lista o catálogo com o estado lido dos marcadores em `/user` (`None` quando o console não respondeu ≠ ausente) e instala no clique |

Os artefatos estão publicados nas releases `emuladores-1` e `emuladores-2` do
GIOCHI-APP (o `docs/retroarch.md` do sistema delega a URL estável ao app). O
RetroArch é o **r6** (`retroarch-1.22.2-aarch64-r6.tar.gz`, sha256
`7e76d462…`, `emuladores-2`): a mesma árvore do r5 — `video_driver = glcore`,
URL do buildbot, diretórios em `/user`, `--enable-opengles3_1` (o LRPS2/PS2 pede
ES 3.1; o r4 recusava) e `video_context_driver = ""` no cfg do sistema (o
`gl_sdl` herdado quebrava o ScummVM) — compilada com o toolchain **ARMv8.0**
(`r35s`), base comum do Cortex-A35 (R35S) e do Cortex-A55 (X55/X35H). O app
instala por `giochi-retro --instalar` (que mapeia o controle) e depois
`giochi-retro --cores`. A `emuladores-2` (30/12/2026) tem os seis pacotes
refeitos para ARMv8.0: `retroarch` r6, `ppsspp` 2.0.1 r3 (`ppsspp-2.0.1-
aarch64-r3.tar.gz`), `n64` `parallel-n64-gles-aarch64-r2.tar.gz`, `dc`
`flycast-gles-aarch64-r2.tar.gz`, `3ds` `azahar-aarch64-r2.tar.gz` e `j2me`
`freej2me-aarch64-r3.tar.gz` (45 960 674 B, sha256 `7faf8e28…`, JRE 17 sem
symlink/hardlink). As revisões antigas (r5/r1…) foram compiladas para ARMv8.1 e
morrem com **SIGILL** no R35S (instruções LSE/RCpc); ficam na `emuladores-1` os
cores que não mudaram (`nds`, `nes`, `gba`, `megadrive`, `scummvm`, `ps2`). O
`j2me` entrou em 29/12/2026: o pacote é construído pelo GIOCHI-SYSTEM
(`scripts/j2me-build.sh`, determinístico); `giochi_store.emuladores` aceita
`giochi-j2me` em `INSTALADORES`/`FERRAMENTAS`, e `aparelho.sh emulador j2me`
exige `retroarch` e chama `giochi-j2me --instalar`. Os cores vêm de snapshots do
buildbot com sha256 fixo; Vita3K e Cemu ficaram bloqueados por limite gráfico
medido (ver `GIOCHI-SYSTEM/docs/emuladores.md`).

Medido no X55 em 20/12/2026: `aparelho.sh emulador retroarch`, `ppsspp`, `n64`,
`nds`, `gba` instalaram baixando da release (hash conferido), e
`giochi-retro --status`, `giochi-psp --status` e `giochi-ds --status` fecharam em
`estado: pronto`/`ok` com o controle mapeado. Em 22/12/2026 o GIOCHI-SYSTEM
instalou no X55 o RetroArch r5 e os cores novos por
`giochi-retro --instalar`/`--instalar-core`; do lado do app, o
`giochi-store emuladores` baixou os cinco pacotes da release com hash conferido
e extraiu pelo layout esperado (PC, sem repetir a instalação por SSH). Em
30/12/2026 o X55 instalou os seis pacotes ARMv8.0 da `emuladores-2` por
`aparelho.sh emulador` (download real, tamanho+sha256 conferidos): `retroarch`
r6 → `giochi-retro --status` = pronto, `ppsspp` r3 → pronto, `dc`/`3ds`/`j2me`
→ `--status` ok, `n64` r2 extraído; no PC o `giochi-store` baixou `n64` e
`retroarch` com o hash batendo; no R35S o GIOCHI-SYSTEM mediu os seis abrindo e
animando (`GIOCHI-SYSTEM/docs/emuladores.md` §1.8 e §1.9).

### Do `/user` para a aba Apps: cartão e ícone — 20/12/2026 (frontends desde 29/12/2026)

Instalar emulador em `/user/retroarch` ou `/user/ppsspp` não o coloca em
`/user/apps`, onde o launcher varre os cartões — por isso ele existia no disco e
não aparecia na interface. `app/device/launcher/crates/ui-sdl/src/emuladores.rs`
(compartilhado com o Star Dust por `#[path]`) materializa os cartões dos
**frontends** (`retroarch` e `ppsspp`) antes da detecção, na abertura e na
revisão de 2 s, igual ao `portmaster.rs`: `/user/apps/<id>/metadata.json`
(`kind: app`, `category: Emulador`, `entrypoint: bin/<id>`, crédito e licença),
script executável, `capa.png` 320×320 embutido (`include_bytes!` de
`assets/emuladores/`, desenhado por `scripts/gerar-capas-emuladores.mjs`) e
marca `.giochi-emulador`; a poda apaga o cartão quando o emulador sai de
`/user`. `/user/retroarch`, `/user/retroarch/bin`, `/user/retroarch/cores` e
`/user/ppsspp` + `/ppsspp/bin` entraram em
`catalogo::raizes_para_assinatura`, então instalar/remover com o launcher aberto
dispara a revisão sem reiniciar. `--sincronizar-emuladores` roda o mesmo sem
abrir a interface.

**Cores não viram cartão na aba Apps (29/12/2026).** Na versão anterior cada
core (`n64`, `nds`, `nes`, `gba`, `megadrive`, `dc`, `scummvm`, `ps2`, `3ds`)
era um cartão `Tipo::Core`; abrir esse cartão chamava o RetroArch com
`-L <core> --menu`, e o RetroArch zera o tipo de core para `DUMMY` quando
`--menu` está presente — o menu abria sem core carregado e sem conteúdo, e daí
não dava para abrir a ROM. Hoje `CORES` e `Tipo::Core` não existem em
`emuladores.rs`: `instalados()` devolve só RetroArch e PPSSPP, e um cartão de
core de versão anterior (com `.giochi-emulador`) é podado na primeira
sincronização. O cartão do RetroArch continua com overlay `gl` + `gl_sdl`
(`emulador.cfg`, porque o `glcore` do pacote não gira no X55) e passou a incluir
`rgui_browser_directory = "/user"` para o **Load Content** começar em `roms/` e
`games/`; o do PPSSPP aplica `InternalScreenRotation` a partir de
`/etc/giochi/rotacao`, faz `cd` para `/user/ppsspp`, carrega SDL3 de `lib/` e
`giochi-psp --controle`/`giochi-retro --controle` reaplicam o mapa antes de
abrir.

### ROMs na aba Jogos — 29/12/2026

`app/device/launcher/crates/ui-sdl/src/roms.rs` (também compartilhado com o
Star Dust por `#[path]`) fecha a outra ponta: as ROMs são **arquivos avulsos**
em `/user/roms/<sistema>` (NES `nes`, GBA `gba`, Mega Drive `megadrive`, N64
`n64`, DS `ds`, Dreamcast `dreamcast`/`dc`, ScummVM `scummvm`, PS2 `ps2`, 3DS
`3ds`/`n3ds`), `/user/ppsspp/jogos` e `/user/games` (arquivos soltos e um nível
de subpasta, mais pastas com dados do ScummVM), e o launcher só lista pastas
com `metadata.json`. Para cada ROM achada ele cria
`/user/games/rom-<sistema>-<nome>/`:

- `metadata.json` — `kind: "game"`, `category` do console, título, slug;
- `bin/<slug>` (0755) — chama o wrapper do sistema com `--rodar <rom>`:
  `giochi-ds`, `giochi-dc`, `giochi-scummvm`, `giochi-ps2`, `giochi-3ds`,
  `giochi-psp`; ou `giochi-retro --rodar "$RAIZ/cores/<core>" <rom>` para NES,
  GBA, Mega Drive e N64. Antes do `exec` roda o `--controle` do wrapper (ou do
  `giochi-retro`) para o `Giochi Gamepad` chegar mapeado;
- `capa.png` — o ícone do console (os mesmos assets de `assets/emuladores/`);
- `.giochi-rom` — a marca; só diretório com ela é podado.

Só cria/mantém cartão quando o core, o wrapper e o runtime existem — e também
exige BIOS do PS2 no lugar (`SCPH-*.bin`) e assets do PPSSPP; senão a ROM fica
fora e o log diz `roms: <sistema>: N jogo(s) ignorado(s) — <motivo>`. Extensões
ambíguas em `/user/games` (`.chd`/`.cue`/`.m3u`) são classificadas como
Dreamcast, salvo pista de PS2 (nome com `ps2` ou `.iso`/`.img`/`.elf` na mesma
pasta), com aviso no log; `/user/roms/ps2` e `/user/roms/dreamcast` não têm
dúvida. As raízes de observação (`roms/<sistema>`, subpastas não-cartão de
`/user/roms` e `/user/games`, `/user/ppsspp/jogos`) entraram em
`catalogo::raizes_para_assinatura`, então pôr/remover uma ROM dispara a revisão
de 2 s. `--sincronizar-roms` roda o mesmo sem abrir a interface.

**Verificado no PC em 29/12/2026:** 9 testes novos em `roms.rs` (10 sistemas
virando cartão com metadata, capa 320×320, script e marca; execução real do
script com caminho contendo espaço e apóstrofo chamando o wrapper com
`--controle` e `--rodar`; classificação em `/user/games` e ScummVM; poda de ROM
e de core/wrapper; PS2 sem BIOS e PPSSPP sem assets ignorados com aviso;
extensão ambígua; raízes de observação), `scripts/verificar-capas.mjs`
repassado para conferir 2 cartões na aba Apps (e reprovar se algum core virar
cartão) e 10 cartões de ROM na aba Jogos com `capa.png` igual ao asset — passou.
`--sincronizar-roms` foi rodado no PC e criou os cartões; `--tela biblioteca`
detectou os 4 jogos de um catálogo temporário. **Não medido no X55** (aparelho
não alcançado nesta rodada): abrir um cartão de ROM no aparelho e o
`giochi-retro --rodar` com o cfg real do sistema.

**Histórico medido no X55 em 20/12/2026:** 7 cartões (`retroarch`, `ppsspp`,
`n64`, `nds`, `nes`, `gba`, `megadrive`) criados pelo launcher de então, com
`capa.png` idêntico ao asset; a captura da aba Apps no aparelho comparada com a
referência do PC (mesmo catálogo) deu **100,0 %** (tolerância 12); os scripts
dos cartões de RetroArch, core NES e PPSSPP foram executados no aparelho (8 s, 6
descritores de `/dev/dri`, `gl_sdl` e `KMSDRM: ... girado 270 graus` no log do
RetroArch; PPSSPP em `kmsdrm` com `InternalScreenRotation = 2`).

### Jogos Java ME (`.jar`/`.jad`) na aba Jogos — 29/12/2026

O Giochi System suporta Java ME pelo `giochi-j2me` (`GIOCHI-SYSTEM/docs/j2me.md`):
os jogos são **arquivos avulsos** em `/user/games`, `/user/roms/j2me` e
`/user/j2me`, e o launcher detecta pastas com `metadata.json`. O
`ui-sdl/src/j2me.rs` (compartilhado com o Star Dust por `#[path]`) varre os
`.jar`/`.jad` (pulando o `.jad` que tem `.jar` de mesmo nome, como o
`giochi-j2me --jogos`), cria `/user/games/j2me-<nome>/` com `metadata.json`
(`kind: game`, `category: J2ME`), script `bin/<slug>` (`exec
/usr/bin/giochi-j2me --rodar '<caminho>' "$@"`) e marca `.giochi-j2me`, e poda
quando o arquivo some. Só cria/mantém quando
`/user/retroarch/cores/freej2me_libretro.so` existe. As três raízes entram em
`catalogo::raizes_para_assinatura` (revisão de 2 s) e `--sincronizar-j2me`
roda o mesmo sem abrir a interface. Coberto por testes em PC; **não medido no
X55** (`docs/j2me.md` §3).

O tutorial pronto para a página de ajuda do Giochi OS está em
[`docs/tutorial-emuladores.md`](docs/tutorial-emuladores.md) (Markdown compatível
com `scripts/lib/markdown.mjs` do OS).

Completo: [`docs/historico/pc-e-pacote.md`](docs/historico/pc-e-pacote.md),
[`docs/pc.md`](docs/pc.md), [`docs/loja.md`](docs/loja.md).

## 10. O pacote `.giochi`

```text
app/<slug> ──empacotar──▶ <slug>.giochi (+.sig +.manifest.json)
            ──instalar-pacote──▶ /user/apps/<slug>
            ──catálogo──▶ cartão na tela ──▶ o app
```

**O `tar` é escrito à mão** (`scripts/lib/tar.mjs`) por três motivos medidos:
ordem de contrato, reprodutibilidade (`mtime`/`uid`/`gid` fixos — mesmo SHA-256
em duas rodadas) e bit de execução (`tar --mode` mascara permissão, e o erro só
apareceria no aparelho como "entrypoint não existe"). Verificado contra o GNU
tar; sem isso seria o meu parser concordando com o meu escritor.

**App da loja vai para `/user/apps`, não para `/opt`** — gravar em `/opt`
destrói o argumento que permite vender app GPL.

**A assinatura tem um formato só**: o `.sig` tem 64 bytes crus, sem base64 nem
`\n`. Os dois lados já divergiram (Python 64 bytes, JS base64 de 89) e os testes
passavam porque assinavam e verificavam com a mesma biblioteca — a prova que
faltava é externa (`openssl pkeyutl -verify`). No aparelho,
`verificador-ed25519` confere **tamanho** e **tipo de chave** antes de verificar.

**Integridade não é autenticidade**: quem escreve no cartão reescreve o
`.giochi` **e** o manifesto, e o hash confere.

**Compat X11/Wayland (`GIOCHI-APP#15`, 26/12/2026).** Pacote `arch: "aarch64"`
cujo `entrypoint` é um **ELF** ganha `bin/iniciar.sh` (modo `0755`) chamando o
`/usr/bin/giochi-compat` do sistema; o `entrypoint` do `metadata.json` **do
pacote** passa a apontar para ele (o `metadata.json` do repositório não muda) e
continua casando `^bin/` — `metadata.schema.json` e o launcher **não** mudaram.
Quem decide entre `cage` + Xwayland e KMSDRM é o `giochi-elf-needs` do
aparelho, pelo `DT_NEEDED`; o empacotador só vê se há um ELF a embrulhar (não lê
`DT_NEEDED`). A regra vale nos dois empacotadores (`scripts/empacotar.mjs` via
`scripts/lib/compat.mjs`, e `giochi-forge`/`painel` em `package.py`) e no
invólucro do importador do itch.io. A equipe do Giochi System ligou
`GIOCHI_WITH_COMPAT=1` no CI dos handhelds em 29/12/2026 (build completo com
`cage` + Xwayland + GLX + libs X11); falta medir um jogo sob o `cage` no
aparelho. Detalhe e o que **não** foi medido:
[`docs/pacote.md`](docs/pacote.md) e [`docs/godot.md`](docs/godot.md).

Completo: [`docs/historico/pc-e-pacote.md`](docs/historico/pc-e-pacote.md),
[`docs/pacote.md`](docs/pacote.md).

## 11. Verificação no aparelho

**Um aparelho: o X55 (§12.0).** Estes comandos descobrem o aparelho, não o
nomeiam — mas o resultado é sempre o mesmo X55, e é isso que se pode escrever.

```bash
bash scripts/aparelho.sh procurar     # 10.55.0.2 (usb0), depois varre a /24
bash scripts/aparelho.sh diagnostico  # sistema, tela, áudio, entrada, libs
bash scripts/aparelho.sh bluetooth    # a pilha inteira, com veredito
bash scripts/aparelho.sh instalar     # compila, instala, confere sha256
bash scripts/aparelho.sh subir        # inicia o launcher (o init não faz sozinho)
bash scripts/aparelho.sh verificar    # processo + DRM + frame comparado
bash scripts/aparelho.sh capacidades  # códigos que cada /dev/input declara
bash scripts/aparelho.sh catalogo     # gera e publica o índice de apps
bash scripts/aparelho.sh boot-log     # salva o log ANTES de regravar o cartão
```

**`verificar` é o que importa**: para o app (o KMSDRM é exclusivo), captura um
quadro, desenha a mesma Home no PC com `SDL_VIDEODRIVER=dummy`, des-rotaciona e
compara pixel a pixel. Rotação oposta cai para **10,9 %** — é essa diferença que
distingue "desenhou" de "desenhou de ponta a cabeça".

**Cinco coisas do ambiente precisam ser congeladas dos dois lados**, senão a
comparação reprova por hardware: relógio (`GIOCHI_HORA_FIXA`), bateria
(`GIOCHI_BATERIA_FIXA`), temperatura (`GIOCHI_TEMPERATURA_FIXA`), **idioma**
(`--idioma en`, que não grava) e o **catálogo** — a referência agora inclui a
colheita das quatro raízes, porque a detecção é disco-primeiro (§8) e um pacote
fora do `index.json` (app da loja, cartão de port) não existiria no PC.

Completo: [`docs/historico/verificacao-e-ambientes.md`](docs/historico/verificacao-e-ambientes.md).

## 12. Ambientes medidos

### 12.0 Um aparelho de teste: o X55 — decisão do dono, 02/12/2026

```text
Disponível para teste:  X55  ← o único
R35S:                   existe, imagem ANTIGA, guardado para teste futuro
X35H:                   indisponível
```

O motivo é do dono: **com um console o projeto avança mais rápido**. Um aparelho
a menos não é menos trabalho — é menos espera entre medir e corrigir, e fim da
pergunta "em qual dos dois eu vi isso?".

Quatro consequências que mudam o que se pode afirmar:

| Se você pensou… | O correto |
| --- | --- |
| "medido no aparelho" (e é o R35S antigo) | é o **X55**; a imagem do R35S é anterior a 02/12 e não serve de referência |
| "funciona nos aparelhos" | funciona **no X55**. Um aparelho é uma amostra, não uma família |
| "compila para o aparelho" | compila **para o X55**. O `compilar-launcher-arm64.sh` pergunta ao aparelho quais features ele tem (`libSDL2_ttf`, `libasound`) e monta o binário com elas — com um só aparelho, o binário é certificado só nele |
| "a tela tem 640×480" | a do X55 é **720×1280**, girada para paisagem pelo `fbcon=rotate:3` |

**O caso 640×480 continua coberto, e não por hardware:** `--tamanho 640x480` com
`SDL_VIDEODRIVER=dummy` exercita o layout do X35H/R35S no PC, e
`verificar-telas.mjs` roda 15 telas × 3 tamanhos no CI. O que **não** há é
medição de driver, rotação real, `KEY_POWER` ou rádio nesses painéis.

**A prova do 3D é no X55** (decisão do dono, 02/12/2026): quadro e **RSS
medidos no aparelho**, comparados com a referência 2D. O R35S fica fora — imagem
antiga, sem previsão de volta — e o caso 640×480 que ele cobria continua coberto
por `--tamanho` no PC, não por hardware.

**O que fazer com o R35S quando ele voltar:** conferir
`cat /etc/giochi/build-info.txt` antes de qualquer medição. Comparar número medido
em imagem de dezembro com código de hoje é a armadilha do "verificador que mede o
binário de duas semanas atrás", aplicada ao aparelho.

**Em 03/12/2026 o `10.55.0.2` é a X55**, imagem `main-6f77ed5`, e ela já traz os
três binários do repositório **byte a byte** (`md5` idêntico ao `bin/`): o
launcher com texto (`libSDL2_ttf` mapeado no processo em execução), o Star
Dust e a música. Medido com `aparelho.sh verificar`: **99,5 %** contra a
referência do PC, `texto: orientação ok`, quadro em 720×1280 que casa com
1280×720 girando `ccw`.

### O IP é um só, e o aparelho atrás dele muda — medido duas vezes

| quando | `10.55.0.2` respondeu |
| --- | --- |
| durante toda a rodada de 02/12 | `device=powkiddy-x55` |
| **02/12 22:35** | `device=r35s` |

Mesma imagem (`main-32767e1`) nos dois. Quem troca o cabo não avisa o
`~/.ssh/known_hosts`, e o sintoma é o pior tipo: `Permission denied
(publickey,password)` com aviso de que o host key mudou — que parece ataque e é
só outro aparelho.

**Senha do aparelho: `giochi-dev`.** `sshpass` não está instalado nesta máquina;
o caminho que funciona é `SSH_ASKPASS` + `setsid`:

```bash
printf '#!/bin/sh\necho giochi-dev\n' > /tmp/askpass.sh && chmod 700 /tmp/askpass.sh
SSH_ASKPASS=/tmp/askpass.sh SSH_ASKPASS_REQUIRE=force setsid -w ssh \
  -o PreferredAuthentications=password -o PubkeyAuthentication=no root@10.55.0.2
```

Com senha, sempre `ssh-keygen -R 10.55.0.2` antes: regravar apaga
`authorized_keys` e o `known_hosts` guarda a chave do aparelho anterior.

**O `/user` do R35S tinha 702 MiB num cartão de 116 GiB** — a p3 estava certa na
MBR e o exFAT nunca cresceu. Medido e provado em [`GIOCHI-SYSTEM#19`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/19):
a whitelist do `grow` não conhecia `.config`, `.giochi` e `home`, que o próprio
sistema cria. Com a correção aplicada à mão o `df` foi de **702.0M** para
**115.2G** no mesmo aparelho.

**A #19 está fechada** (03/12/2026, commit `18394db`). A outra equipe achou **um
quarto defeito** que eu não vi, e é o que explica o silêncio: o retorno
antecipado `if _precisa_tabela = 0 && _precisa_fs = 0` comparava filesystem ×
partição **os dois na visão do kernel** — "704 de 704" fecha a conta, o script
sai com `0` sem uma linha de log, e a tabela certa na MBR não é lida. Hoje o
`_kernel_velho` compara a partição vista pelo kernel com o `lba_tam` da MBR, e é
o que decide reaproveitar sem reformatar. **A imagem com isso ainda não existe**
(o último artefato é `v0.1.5.7`, de 02/12), então a medição no cartão continua
sendo a da correção à mão.

| | X55 | X35H | R35S |
| --- | --- | --- | --- |
| SoC / GPU | RK3566 / Mali-G52 | RK3566 / Mali-G52 | RK3326 / Mali-G31 |
| painel | 720×1280 | 640×480 | 640×480 |
| `fbcon/rotate` | `0` + cmdline `3` → **Ccw90** | `0` → None | `0` → None |
| RAM | 1968 MB | 964 MB | 964 MB |
| acesso | `usb0` `10.55.0.2` + Wi-Fi | `usb0` + rede | `usb0` ou serial |
| `KEY_POWER` | sim (`rk805`) | sim | **não** |
| Wi-Fi / BT | sim | sim | **sem rádio** |
| `libasound` | sim | sim | **sim** na imagem de 15/11 |
| **disponível para teste** | **sim** | **não** | imagem antiga, guardado |

**O R35S mudou na imagem de 15/11/2026**: `libasound` presente, SDL2 2.28.5 +
`SDL2_mixer` 2.6.3 + `SDL2_image` 2.0.8, 17 códigos de entrada — e `KEY_POWER`
**continua** não declarado.

**Não confie no nome do aparelho nem no IP.** Leia
`/etc/giochi/build-info.txt`; o `10.55.0.2` já foi X35H e R35S no mesmo dia, e a
host key muda ao regravar (`ssh-keygen -R 10.55.0.2` — a mensagem fala de ataque
MITM e não é). O IP do Wi-Fi é DHCP e muda entre boots.

Sem `usb0`, a console serial é o único caminho:
`bash scripts/console-r35s.sh "uname -r"` / `--escutar 12`.

Completo: [`docs/historico/verificacao-e-ambientes.md`](docs/historico/verificacao-e-ambientes.md),
[`docs/r35s.md`](docs/r35s.md), [`docs/teste-x35h.md`](docs/teste-x35h.md).

## 13. Armadilhas medidas

Cada uma custou pelo menos uma rodada. Nenhuma é hipótese. **Uma linha por
armadilha aqui; o caso completo em
[`docs/historico/armadilhas.md`](docs/historico/armadilhas.md).**

| Armadilha | Em uma linha |
| --- | --- |
| ferramenta que mede a intenção | contador contava chamadas dentro do módulo; `--teclas` aplicava antes de `Screen::Running`; `--tamanho` não conferia o drawable; `comparar_*` imprimia "ok" depois de FALHA |
| teste que nunca falhou | não provou nada: **todo teste novo é conferido revertendo a correção** |
| regra que o dado de teste não exercita | com 4 itens numa grade de 4 colunas, `↓` não tem para onde ir: o CI aceitava "não moveu" como "desceu uma linha". O catálogo de demonstração da loja passou a ter 12 |
| processo que procura a si mesmo | `case "$c" in *giochi-init*)` casa com o próprio `sh -c`; comparar por caminho exato ou `readlink -f /proc/PID/exe`. E `pkill -f giochi-launcher` **mata a sessão SSH** — `pidof` + `kill` |
| `ps` mente nesta imagem | listou 2 de 94 processos, entre eles `init`, `sshd` e o launcher. Leia `/proc/*/cmdline`; `pidof` não acha script `sh` |
| "vivo" ≠ "desenhando" | um launcher pode estar vivo **sem** os descritores de `card0`/`renderD`. A pergunta é "quem segura o DRM" |
| o dono do DRM pode ser o app | com `fork`+`wait` sem DRM, matar o launcher deixa o app **órfão com o dispositivo** |
| `giochi-init` desiste | `RESTART_MAX=5` quedas em 60 s e ele dorme em `sleep 3600`. **Seis `verificar` seguidos deixam o aparelho sem interface** |
| `SEM_DRM` era aviso, não falha | o caminho de recuperação nunca era alcançado; e `/run/giochi/launcher-parado` nunca era apagado |
| `SIGTERM` não mata o laço | o SDL só posta `SDL_QUIT` na fila: **`kill -9`**. Corrigido em 26/11/2026 **na janela do filho** (§6.11) — antes dela segue valendo, e `timeout 14 launcher --lancar X` agora termina |
| descritor aberto ≠ DRM ocupado | o `giochi-ports` pergunta por `/proc/*/fd`→`card0`, e o `card0` do launcher é da libmali: **soltar o `VideoSubsystem` do SDL não fecha** (medido: `3 -> /dev/dri/card0` continuava). O caminho é morrer de `SIGTERM` (§6.11) |
| teste que arma `SIGTERM` em paralelo | `SIGTERM` é global ao processo: dois testes que armam/restauram o handler se atropelam e o `raise` de um pega o default do outro — **a suíte morre com sinal 15**. Um teste sequencial só |
| `stat` não existe nesta imagem | `stat -c %d /user` devolve vazio, e **dois vazios comparam iguais** — a comparação passa por acidente e passaria por acidente ao contrário no próximo aparelho. Comparar `major:minor` do `/proc/self/mountinfo` é fato do kernel e não depende de applet |
| estado que sobra e mente | `.pugwash-reboot` de uma execução anterior fez o `pugwash` pular a GUI e sair; o cartão "abria" e nada aparecia. A limpeza é do cartão (§6.11), não do usuário |
| amostrar com `sleep` mentindo o tempo | o laço de amostragem gastava segundos por volta e os rótulos `+42s` eram ficção; a loja rodava 60 s. Medir com `date +%s`, não com contador de laço |
| `timeout` na ponta do host | não mata o processo remoto: matar o `ssh` deixa o comando rodando no aparelho |
| BMP de 32 bpp | calcular o *stride* como `ceil(largura*bpp/4)*4`; ler como 24 bpp invalida a rodada. Girar 90° e voltar tem de dar 100,00 % |
| `--dump-frame` grava preto | com backend acelerado o swap esvazia o buffer: use `GIOCHI_GLES=0` |
| inversa de `girar_rect` | não é "girar para o outro lado" — as dimensões trocam. Errar dá uma **transposição**, invisível em quadro quase simétrico |
| inversa da rotação escrita de cabeça, com 1 px de erro | ao conferir a X55 eu deduzi "project(x,y) = device(y, 1280-x)" e o melhor alinhamento deu `dy=-1` — quase declarei off-by-one **no app**. O app está certo: `rotate_rect` usa `design.0 - x - w`, que é borda, e a inversa que casa com ela é `1279 - x`. A inversa da rotação sai do **fonte que desenha**, não da intuição sobre índices de pixel; errar por 1 px dá 99,9 % de acerto e a conclusão errada |
| `ssh` dentro de `while read` | come o stdin: só a primeira linha é processada (foi assim que a conferência examinou **só o primeiro app**). `</dev/null` + `read <&3` |
| `sh -c` remoto com aspas duplas | expande no PC e vira `e: variável não associada`: aspas simples com `__MAC__` |
| build `--no-default-features` | grava **no mesmo caminho** o binário sem texto, e a comparação passa a medir um launcher mudo (95,6 %). Rebuild antes de comparar |
| pior que medir errado: **entregar** o binário mudo | o mesmo caminho do `--no-default-features` é o do `bin/`, e o `bin/` é o que vai para a imagem. Em 03/12/2026 o script respondia "não" quando o aparelho não estava alcançável e gravava ali o build sem `texto`: o dono ligou o console e a interface subiu **sem uma palavra**. O log do aparelho dizia a verdade (`nenhuma fonte carregada`) e ninguém o leram porque o sintoma parecia ser do aparelho. Um artefato de diagnóstico nunca mora no caminho do entregável |
| "seguro" que escolhe o pior resultado | a mensagem do script dizia *"aparelho não alcançado: build sem texto é o seguro"*. Não era: o build sem texto **roda** em quem tem a biblioteca, e por isso nada falha; o com texto, num aparelho sem ela, falha na carga e alguém vê. Escolher o modo de falha silencioso não é ser conservador |
| filtro de ruído que conhece só as linhas de ontem | o `sem_ruido` do `aparelho.sh` descartava o banner de host key linha a linha, e o OpenSSH novo trouxe `SHA256:<base64>` e `  ssh-keygen -f ...`: as duas passavam. Junto com `tr -dc '0-9'` na leitura da rotação, o `verificar` recebeu uma rotação **inventada** e reprovou um quadro **certo** com "painel retrato precisa de cw ou ccw", no X55 recém-gravado (§12: regravar troca a host key). A defesa certa não é a lista de linhas de hoje — é exigir o **formato do dado** (`grep -xE '[0-9]+'`), e garimpar dígitos de texto alheio nunca é medir |
| rede que responde `ping` e `ssh` mas não sai do `/24` | no X55 o `ping 10.55.0.1` respondia e o `scp` funcionava — e não havia internet, porque o PC não faz NAT. O teste que separa é TCP para **fora** da sub-rede, **sem DNS** (`create_connection(("1.1.1.1",443))`): deu timeout com a rota posta à mão. Perguntar "a rede está de pé?" pelo link local responde sim para um caminho que não leva a lugar nenhum |
| `ntpd -q` que devolve 0 **antes** de acertar a hora | o `ntpd` do busybox daemoniza sem `-n`: sai com 0 na hora e acerta num filho 15 s depois. O `S50hwclock` checa `relogio_plausivel` nessa janela, vê 2017 e desiste (`ntpd disse ok e o ano continua implausível`) — enquanto o relógio **está** sendo acertado em segundo plano. Medido: com `-n` ele imprime `setting time to … (offset +294396949s)` e sai já com a hora certa. E o `-g` que eu ia pedir não existe no busybox (`usage: ntpd [-dnqNw]`), então o pedido teria sido recusado por símbolo inexistente |
| falha em camadas que produz o mesmo sintoma | "o PortMaster não baixa a lista" tinha **três** causas independentes no mesmo aparelho: sem rota default, sem NAT no PC, e relógio em 2017 (que quebra todo HTTPS). Corrigir uma deixava o sintoma de pé, e a conclusão natural depois da primeira correção é "não era isso". Medir as três **antes** de declarar conserto |
| `--instalar <ip>` sem usuário | vira `charles@<ip>` e a mensagem manda procurar chave SSH |
| dois significados para a mesma variável | `INSTALAR` bare + `HOST_SSH` com `root@` produziu `root@root@10.55.0.2`. Hoje **uma função** decide e todo `ssh`/`scp` a consulta |
| servidor de teste que imita os nossos caminhos | o cliente do itch.io chamava `api.itch.io` e `games`/`uploads` no plural: **três 404** e os testes verdes, porque o servidor fake respondia os caminhos que nós inventamos. Ele agora imita o contrato medido com `curl` |
| API que não informa o campo que a regra usa | a API v1 do itch.io não devolve arquitetura; o filtro "traits contém arm64" nunca casaria e todo jogo virava "sem build ARM64". O critério virou o que existe (`p_linux`), e a arquitetura é anotada como **pista** do nome |
| campo de metadado preenchido por suposição | o importador escrevia `arch: aarch64` fixo; o primeiro import real embrulhou um ELF **x86-64** num pacote que se dizia aarch64. A arquitetura agora é **lida do ELF** |
| medir o sistema de arquivos de uma **cópia** | `--cartao` numa cópia do `/user` devolve `instalados` certos e o **espaço do PC** — o `df` responde o sistema que contém o caminho. A tela agora mostra o ponto de montagem, e ele vai no JSON |
| lista que mistura "excluído" com "entrou com ressalva" | o gerador do catálogo imprimia as duas sob "ficam de fora": dizia `fora: cobrinha` e publicava um `index.json` com cobrinha dentro. Duas categorias na mesma lista é a ferramenta medindo a intenção |
| precedência que vem da ordem do `for` do shell | com o app na imagem e reinstalado pela loja, inverter a ordem da colheita fazia a **imagem** vencer o `/user` — atualização que não pega, sem aviso |
| a referência vinha de binário velho | `--testes` compila harness, o clippy só faz type-check: 92,4 % sem regressão nenhuma. Hoje o script reconstrói quando um `.rs` é mais novo — e `verificar-telas` escolhe o binário **por `mtime`**, não por release-antes-de-debug (01/12/2026: o release velho reprovou a tela `teste-controle`) |
| `u16` de sentinela × `Option` | `None != Some(0)` é **sempre verdadeiro**: a linha de energia saía a cada 5 s num aparelho sem sensor |
| flag de diagnóstico sobrescrita | `--idioma pt` era gravado e o `App::new` lia o arquivo por cima. A correção não foi reordenar: virou **parâmetro** (`idioma_forcado`) |
| ferramenta que não alcança a tela | `--tela senha` empilhava o overlay sem `focus_on` e o `↓` caía no carrossel |
| `is_ok()` mede a variável, não o estado | `GIOCHI_GLES=0` **ligava** o GLES. Hoje são três estados e o `Painter::new` **anuncia** o backend real |
| ferramenta que não está instalada | `modinfo`, `timeout`, `evtest --query` devolvem vazio, e vazio lido como "não tem" virou pedido errado para outra equipe |
| "não existe na imagem" medido num aparelho | `blockdev`/`partx` não existiam **no R35S** e eu escrevi que faltavam *na imagem*: o X55 e o X35H já tinham as duas (`UTIL_LINUX` + `BINARIES` + `PARTX` no defconfig), e só o R35S não — o `BR2_TARGET_UBOOT_NEEDS_UTIL_LINUX` dele é ferramenta de **host**. Um aparelho não é a imagem: a diferença entre aparelhos é o que denuncia o esquecimento (§12.51 deles). A correção certa acabou sendo **de classe**, no fragmento comum |
| ler o defconfig do aparelho e concluir pelo build | `BR2_PACKAGE_UTIL_LINUX_PARTX` depende de `BR2_PACKAGE_UTIL_LINUX`, que o defconfig do R35S **não** tem — e eu quase contei isso como "a correção não chega ao R35S". Ela chega: o símbolo está no `common.fragment`, que todos herdam. A pergunta é sobre a configuração **final**, não sobre um arquivo; o `assert-config` do build é quem responde |
| nome de símbolo é detalhe de versão | `hid_register_driver` é macro; o exportado é `__hid_register_driver`. Procurar o nome plausível devolve vazio |
| estado observado ≠ defeito | `/sys/bus/hid/drivers/hidp` **nunca** existiria (é transport driver). Perguntar se o estado é o esperado antes de chamá-lo de defeito |
| comparação exata de quadro | acusa antialiasing de glifo: 98,30 % exato contra **100,0 %** na régua do projeto (tolerância 12, amostra 3×3) |
| aviso de compilador que ninguém lê | 21 avisos acumulados e zero no CI; um deles era `i as u8 * 32`, que **estoura na nona faixa**. CI com `-D warnings` |
| `--demo` que só vale com catálogo vazio | o `--demo` era consolo: `if c.sem_nada() && demo_explicito`. Num PC sem catálogo dá o mesmo resultado, então ninguém viu — mas num **aparelho com conteúdo** a flag era ignorada em silêncio, e quem comparava dois quadros media demo contra catálogo real sem saber. Medido no R35S em 02/12/2026: os dois lados com `--demo`, 97,9 % — e sem a flag forçada não havia como separar "desenho diferente" de "conteúdo diferente" |
| `cfg` que nunca é compilado | `--no-default-features` ficou quebrado por semanas; o CI constrói as duas combinações — **do launcher**. Em 02/12/2026 o **Star Dust** estava quebrado no mesmo caminho (`E0063: missing field desenhos`): o campo nasceu para o `--desempenho` e só foi somado ao inicializador com texto. O passo do CI agora varre os dois apps × as duas combinações, porque "o CI constrói as duas" era verdade para um app só |
| CI: `cancelled` sem passos | é infraestrutura: `macos-14` foi aposentado. Verificação de CI não lê texto acentuado, e `$array -notmatch "x"` **filtra** em vez de testar |
| `exit 0` no fim de um passo `pwsh` | não é redundância: o runner **anexa** `exit $LASTEXITCODE` e o passo fica vermelho por um sucesso que ele mesmo provocou |
| filtro de `paths` faz parte do teste | `app/pc/painel/**` fora do filtro = app sem CI, e o sintoma é silêncio |
| formulário de issue não é garantia | conferir antes do clique devolve o passado: nasceram três issues duplicadas de PortMaster (#3–#5). O caminho é a URL do `issues/new` |
| bit de execução que não existe | o zip do itch.io entrega **tudo** em 0644, binários inclusive; a heurística "primeiro arquivo executável" não achava nada e a importação morria com o jogo na frente. Reconhecer pelo `\x7fELF`, e devolver o `+x` antes de empacotar |
| o que o pacote não leva é descartado calado | `build_package` inclui metadata, capa, thumb e **só** `bin/**`; o primeiro import de verdade saiu com 10 KB e instalaria sem o jogo. A árvore de terceiro vai para `bin/jogo/`, e o `entrypoint` é um invólucro |
| dois nomes para a mesma API | a v1 não informa arquitetura; a **v2** informa (`scanned_platforms`). Concluir pela v1 que "não existe em lugar nenhum" quase virou projeto |
| endpoint que parece "a minha biblioteca" | `/my-games` devolve o que a conta **publica**; para quem só joga, `{}` — e não é chave sem escopo. A API não enumera compras: o que ela enumera é coleção |
| `cp -a` no cartão | tenta preservar **dono** e o cartão recusa (`can't preserve ownership`); o `cp` copia mesmo assim, mas o ruído fez uma instalação boa ser anunciada como FALHA. `cp -R` + veredito em **linha** com prefixo |
| "não achei o console" com dois caminhos | cartão/MTP é **arquivo**; o cabo do console é **rede** (`usb0`, 10.55.0.2). Medido: ssh em 0,5 s e o painel dizendo "nenhum destino encontrado". Pergunte aos dois e diga qual respondeu |
| cwd não é o diretório do repositório | `Path("dist/pacotes")` resolve contra onde o processo subiu: aberto de `~/Downloads`, "pasta não encontrada" com a pasta ao lado do código. Relativo é do repositório; a mensagem de erro diz onde se procurou |
| static novo que ninguém serve | o painel tem lista **explícita** de estáticos; um `.js` novo esquecido ali dá 404 e a página quebra no primeiro clique. O teste de estáticos tem de citar todo arquivo que o HTML carrega |
| assinatura que confere contra outra chave | pacote assinado com a chave do **PC** num console que confere com `/etc/giochi/loja-publica.pem`: a lista diz `origem: loja` (o `.sig` existe) e o aparelho recusa. Recusar é certo; fingir que é corrupção não é — o texto nomeia a causa e o consentimento explícito decide |
| detectar uma vez por processo | a varredura só rodava na abertura: instalar pelo painel com o launcher aberto não mostrava cartão, e "não aparece" voltou a ser igual a "não existe". Revisão a cada 2 s com assinatura barata (`mtime` + contagem por raiz) |
| estado global em teste paralelo | os testes de `impressao` mexiam em `GIOCHI_RAIZES` e se atropelaram (um removia a variável que o outro lia). Raízes viram **parâmetro**; variável de ambiente é global ao processo, como o `SIGTERM` |
| trocar a lista sem reancorar | `carousel` e `selected_game` são índices; lista que encolhe deixa o destaque apontando para fora. `Cmd::Catalogo` troca **e** reancora, com teste de lista que encolhe e de lista que esvazia |
| `df` da partição não é o tamanho dela | a p3 do X55 tem 115 GiB na tabela e 702 MiB de exFAT: `df -k /user` reporta o **filesystem**, não a partição. Comparar os dois com `/proc/partitions` — e o `grow` do sistema comparava partição × disco, então nunca viu |
| pacote na pasta de saída não é app instalado | `dist/pacotes` (pasta padrão) guarda **arquivos** `.giochi`; o launcher lê **diretórios** com `metadata.json` em `/user/{apps,games}`. Entre os dois há o `Enviar` — a tela precisa dizer isso, e agora diz |
| biblioteca como ponto de entrada | `libz.so.1` passou por "binário do jogo": a lista excluía a extensão `.so`, mas o filtro era por **sufixo** e o SONAME termina em `.1`. O cartão executava uma `.so`. Excluir `lib*/` e `\.so(\.\d+)*$`, e preferir o lançador que o autor declara (`run_game.sh`) |
| `/tmp` do aparelho é RAM | é tmpfs de 983 MB: copiar um `.giochi` de 804 MB para lá e extrair para lá pede ~1,7 GB de RAM num aparelho de 1,9 GB. O sintoma era `tar recusou o pacote (corrompido)` — o arquivo truncara. O payload vai para a **partição de dados**, ao lado do destino |
| GPU que estoura timeout leva o fence junto | `panfrost` 6.12 no X55: job timeout → `Panfrost Dump: BO has no sgt` → Oops em `panfrost_gpu_soft_reset`, e o app fica em `dma_fence_default_wait` para sempre (0 % de CPU, não é lentidão). `dmesg` é a única fonte — o jogo não escreve erro |
| `BatchMode` e a imagem recém-gravada | regravar apaga `authorized_keys`, e `BatchMode=yes` proíbe o ssh de pedir senha: o painel dizia "nenhum console respondeu" com o aparelho a 0,5 s, mandando conferir o cabo. Senha no cabeçalho, `SSH_ASKPASS` temporário apagado no `finally`, e um botão que instala a chave |
| gravar e supor que funcionou | o "instalar chave" confere **pela chave**, não pela senha: reautenticar com a senha que acabou de funcionar provaria que a senha funciona, não que a chave foi instalada |
| nome de interface do lado errado do cabo | no console o gadget é `usb0`; no PC é `enx0247494f4348` (nome previsível do MAC). Procurar `usb0` no PC respondeu "este PC não tem endereço em usb0" com o aparelho a 10.55.0.2 respondendo. Quem sabe o caminho é `ip route get <ip>`, que devolve `dev` e `src` |
| sandbox que bloqueia o que o port precisa | `--unshare-all` inclui `--unshare-user`; dentro de user namespace `mount` dá **`permission denied`**, e quase todo port monta o squashfs do runtime. O isolamento estava certo no propósito e errado no detalhe: `--ro-bind / /` já impede escrever no sistema, e quem precisa de `mount` é o conteúdo que ele deveria deixar rodar |
| verificador que mede o binário de duas semanas atrás | `verificar-star-dust.sh` usava `target/release` fixo; o Star Dust não compilava desde a divisão do `views.rs` e o binário de 15/11 **passou** em tudo. O script agora escolhe o mais recente entre debug/release e **falha** se um `.rs` for mais novo — avisar não bastava, porque o sintoma é um OK falso |
| caminho de módulo que muda quando o arquivo é incluído por `#[path]` | `views.rs` com `mod chrome;` resolvia para `src/chrome.rs` quando incluído pelo Star Dust. `#[path = "views/chrome.rs"]` explícito funciona nos dois casos |
| whitelist de "conteúdo esperado" que esquece o que o sistema cria | o `grow` do `/user` reformata o exFAT só se ele estiver "vazio", e o teste era `ls -A | grep -vxE 'games|apps|musica|ports|giochi-user|LEIA-ME.txt'`. O `.config`/`.giochi`/`home` **não estavam na lista** — e são do próprio sistema. Resultado: 702 MiB num cartão de 116 GiB, para sempre, e o log dizendo "já tem conteúdo" com a razão errada. A correção foi testada à mão antes de pedir: 702.0M → 115.2G (`GIOCHI-SYSTEM#19`) |
| "medido no aparelho" com dois aparelhos na mesa | a partir de 02/12/2026 só há **um** (X55) e o R35S está com imagem antiga. Uma medição de 27/11 feita no R35S não é medição do código de hoje: a imagem mudou desde então, e o que se prova num aparelho não se prova numa família. Escreva **qual** aparelho, e com qual imagem |
| refactor "obviamente igual" medido com o relógio solto | a primeira comparação dos 39 quadros acusou **todos** diferentes: a barra de status desenha a hora. Sem `GIOCHI_HORA_FIXA`/`BATERIA`/`TEMPERATURA`, o relógio "prova" que o refactor quebrou o desenho — e o contrário também vale, um refactor que quebrasse passaria despercebido na janela seguinte |
| relógio errado disfarçado de certificado | `SSL: CERTIFICATE_VERIFY_FAILED / certificate is not yet valid` com ping, DNS e TCP funcionando: o relógio do aparelho estava em **2017**, e o `notBefore` do certificado fica no futuro. A mensagem nomeia CA/certificado e manda olhar o lugar errado. Antes de investigar TLS num handheld, rodar `date` |
| lista vazia que parece defeito | a aba de ports vinha vazia e não era erro de código: `020_portmaster.source.json` tinha `data: {}` e `last_checked: null`, porque a lista é **remota** e o console não tem rede. O `base.py:45-49` chama `load()` (cache) quando está offline — cache vazio, lista vazia. Antes de procurar defeito, ler `last_checked`: `null` diz que nunca baixou |
| biblioteca que o port espera do sistema | o `supertuxkart` traz `libcrypto` e `libjpeg` no próprio `libs/` e **não** traz `libopenal` nem `libsqlite3`: o autor contou com o CFW. Cada ausente é uma rodada de "instala e não abre", e a mensagem nomeia a biblioteca — que é o único lado bom |
| `.sh` do port sem o dado do jogo | a lista indexa o catálogo e **não** baixa o `.zip` de cada port: `/user/ports/Mythos` tinha `conf/` e `log.txt`, e o Godot morria com "Couldn't load project data at path \".\"". O `.pck` de 49,8 MB estava no `.zip` de 44 MB que ninguém baixou. Instalar o cartão não é instalar o jogo |
| pasta que recebe arquivo e ninguém processa | `/user/ports/PortMaster/autoinstall` é a pasta oficial de autoinstall, e o PortMaster **não a varre sozinho**: quem lê é o `pugwash`, disparado por **comando de FIFO** que só o `PortMaster.sh` manda (`pm_launch.txt:120-136`). O `giochi-ports` chama o `pugwash` direto, então o zip fica parado e o sintoma é "não atualiza". Pasta de entrada não é gatilho |
| sonda que existe e não responde | `command -v nc` acha o `nc` do busybox, e ele **não tem `-z`**: o teste "existe" e devolve `invalid option`, que o `&&` lê como falha. Junto com um `ping` de reserva bloqueado em rede pública, o veredito é **NÃO ALCANÇA** com a internet de pé. Perguntar se a ferramenta existe não é perguntar se ela funciona |
| contorno que fica pior que a correção | o `aparelho.sh internet --ligar` deixava a rota default posta **mesmo sem NAT**, transformando "sem internet" em "tráfego que some". O `giochi-net` do sistema prova com `nc -z 1.1.1.1 443` e **desfaz**. Depois da correção, o script do PC **delega** em vez de reimplementar — duas implementações da mesma regra envelhecem diferente |
| "não atualiza" que não é o programa | o PortMaster diz `No internet connection found` e o usuário lê "está quebrado". O console **não tem rota default nem DNS** por desenho (o `udhcpd` não anuncia gateway): ele abre em modo offline e não baixa nada. `aparelho.sh internet` mede e explica; o caminho sem root é o Wi-Fi do launcher |
| duas falhas com o mesmo nome | "é Python e não roda" junta **falta `python3`** (build: `GIOCHI_WITH_PORTMASTER=1`) com **falta backend de janela** (upstream: o pyglet não tem KMSDRM). A primeira tem conserto daqui, a segunda não — e a frase única manda procurar o problema errado |
| entrega que falha no loader, depois de 300 MB | o PolyTrack é Electron: instala, cria cartão, aparece no launcher e só então diz `libnspr4.so: cannot open`. A assinatura (`chrome-sandbox` + `icudtl.dat` + `resources/app.asar`) estava no disco desde a primeira listagem. Detectar no import é barato; detectar no console custa o `scp` |
| campo de metadado tomado por interruptor | `runtime: retroarch` no `metadata.json` não instala nem escolhe runtime: o launcher faz `exec` do `entrypoint`, e o erro é `retroarch: not found` **dentro** do processo filho. Declarar não é entregar |
| bind que exige uma fonte que ninguém cria | `giochi-ports` monta `--bind /user/home /root` para o `$HOME` do sandbox, e `/user/home` não existe em nenhum script do sistema: `bwrap: Can't find source path` e o cartão não abre, sem mensagem na tela. Quem monta um bind tem de garantir a fonte — e o erro do `bwrap` não nomeia o wrapper |
| fixture com `(` no caminho | o diretório de teste vinha de `ThreadId(2)`, e `echo x >> /tmp/.../ThreadId(2)/log` é **erro de sintaxe** no `sh`: o stub falhava antes de anotar e o teste acusava o código, que estava certo. Aspas simples no caminho |
| comando que aceita argumentos e não faz nada | `python3 -m giochi_store.cli` importava o módulo e não chamava `main`: saía com `0` e o `if !` do shell viu sucesso. A mensagem culpou o manifesto do sideload, que estava certo. `-m <módulo>` só executa com guarda de `__main__` |
| manifesto que declara e nada baixa | o `sideload.json` tinha `url`, `sha256` e `tamanho_bytes` desde 26/11, e a instrução era `instalar --aceitar-sideload`, que só lê `.giochi` e responde `nenhum .giochi` — verdade e inútil. Agora `giochi-store terceiros` baixa e confere |
| o padrão embutido não é o aparelho | `default_map()` tem **13** nomes e só roda quando `/etc/giochi/buttons.map` não existe; concluir "o mapa não tem `thumbl`" por ele é medir o fallback — o mapa do R35S tem 19. Conferir com `grep`, no aparelho |
| `ssid=` no `wpa_cli status` não é conexão | o supplicant informa o SSID da rede **em uso** também em `ASSOCIATING`/`4-WAY_HANDSHAKE`: ler essa linha dizia "conectado" para uma senha errada. Só `wpa_state=COMPLETED` significa chave instalada — o resto é "tentando", e a tela tem de dizer isso |
| dois fatos com um campo só | `RedesWifi` levava o SSID conectado **e** a mensagem de erro no mesmo `Option<String>`: estar conectado fazia a tela dizer "Erro: MinhaRede", e o `conectado` nunca era atualizado por uma varredura. Campos separados, senão o significado depende de quem preencheu |
| `select_network` que responde OK | não conectou nada: é o pedido aceito, não a associação. Devolver sucesso ali fazia a rede **salva** "conectar" na hora, com senha errada guardada desde meses. Esperar `COMPLETED` é o que separa pedido de conexão — nos dois caminhos, não só no da senha nova |
| teclado sem a tecla que a senha precisa | a grade de 28 teclas não tinha **um dígito**: senha de Wi-Fi é `wpa-psk` e quase sempre leva número. E a camada base era maiúscula, então `casa123` era impossível de digitar. ABNT com 10 colunas e duas camadas — e o teste pergunta pela tecla, não pela concatenação |
| teclado que só digita maiúscula | a senha é *case-sensitive*; um teclado sem camada minúscula recusa a senha certa e o usuário culpa a rede |
| hash do fonte calculado de dois jeitos | o registro do build e o teste que o confere precisam da **mesma** conta, e quatro divergências apareceram: `sha256sum` inclui o caminho na saída, o `$(…)` come o newline final, concatenar listas com `$(…)` funde o último de um diretório com o primeiro do seguinte (16 `.rs` viravam 15, calado), e o shell ordena por raiz enquanto o JS ordenava tudo junto. A correção foi **array**, não string |
| `bin/` commitado e código mais novo que ele | o teclado ABNT entrou em `a3f7e5c` (02/12 07:22) e o `bin/giochi-launcher` commitado era de **01/12 19:56**: o repo tinha o código, o aparelho tinha o binário velho, e o relato foi "as mudanças do teclado ABNT não apareceram na imagem". Conferir pelo **conteúdo** do binário (a fileira `1..0` em `char` de 4 bytes), não pela data do commit — `bin/` é entregável e envelhece calado |
| nome de campo que não diferencia caixa | o comentário Vorbis é *case-insensitive* e o `mutagen` 1.47.0 grava `metadata_block_picture`, **minúsculo**: comparar exato fazia a capa de todo arquivo escrito por ele nunca aparecer, calada. O teste não pegava porque a chave em maiúsculas era a minha — o parser concordava consigo mesmo |
| prova que veio do meu próprio escritor | os testes de `APIC`/`PICTURE` montavam o frame com um helper do próprio arquivo: sintaxe certa e semântica não provada. A prova só veio quando um **escritor de fora** (mutagen) gravou os quatro contêineres e o app leu de volta — e foi ele que achou o campo em minúsculas. Vale para qualquer parser: o gerador do teste não pode ser o mesmo código que o parser lê |
| rotação declarada × rotação aplicada | na imagem `main-1263fc60` o `libSDL2` gira o quadro e continua declarando 270 no `fbcon/rotate`, porque o arquivo descreve o **painel**. Aplicar o declarado na janela já girada dá **180° fora**, e o sintoma ("a interface está de cabeça para baixo") manda procurar defeito no app. A pergunta certa é o formato da **janela**, que é fato do runtime: `display::rotacao_aplicavel` só aplica 90/270 se ela veio retrato |
| verificador que desfaz um giro que não houve | o `aparelho.sh verificar` passava o `fbcon/rotate` direto ao `verificar-frame.mjs`; na imagem nova a captura sai 1280×720 e desfazer um `ccw` produz uma imagem 720×1280 contra a referência paisagem — "dimensões incompatíveis" com o desenho **correto**. Agora quem decide é a captura (`rotacao_da_captura`): retrato = o app girou; paisagem = nada a desfazer |
| API que responde 403 quando falta um header | o `crates.io` recusa requisição **sem `User-Agent`** com **403** — o mesmo código que devolveria para um recurso proibido. Concluí "a crate não é publicada" a partir disso, e a crate **estava** publicada desde 13/12/2026. A pergunta que separa os dois: uma crate inexistente devolve **404** com o mesmo header; e `serde` devolve **403** sem ele. Sem header, o erro do cliente vira conclusão sobre o servidor |
| tela que "pisca e cai" com o processo vivo | não é o app: é a GPU. No X55 (`main-71fa755b`) o `opengles2` com a rotação por FBO do `libSDL2` provoca `panfrost: TRANSLATION_FAULT_1` a cada 2 quadros apresentados — o primeiro aparece e o resto não. O processo continua com os 6 descritores de `/dev/dri` e o laço de 60 Hz, então o `giochi-init` não reinicia nada e **não há erro no console do app**. O sinal está no `dmesg`, e o teste que separa tem 30 linhas de SDL puro, com `SDL_VIDEO_KMSDRM_ROTATE=0` (§6.12) |
| verificação que só exercita o backend errado | todos os "99,8 %" deste repositório rodam com `SDL_RENDER_DRIVER=software` (é o que o `--dump-frame` precisa, §13), então **o caminho que aparece na tela nunca foi comparado pixel a pixel**. Foi por isso que uma GPU quebrada passou por várias rodadas de `verificar` com 99,8 % de acerto. Hoje o `verificar` desenha 20 quadros pelo acelerado e reprova se o contador do `dmesg` subir — e o negativo está medido: os mesmos 20 quadros davam +10 na imagem quebrada |
| número de fps contaminado pela GPU quebrada | "42 quadros em 12,1 s" saiu igual em 2D, em 3D, com e sem efeitos — a igualdade era a pista, não o número. Era a GPU falhando a cada apresentação, não custo de desenho: `--desempenho` mede **submissão**; para fps é preciso tempo de parede no backend certo |
| medição que deixa o aparelho sem tela | para medir fps eu criei `/run/giochi/dev-free-console`, que é a bandeira que manda o `giochi-init` **não** subir o launcher, e matei o processo. O `stop_bash` matou o `ssh` do PC e **não** o `python3` que já rodava no aparelho: um launcher órfão ficou segurando `/dev/dri/card0` em `--teclas`, o supervisor subiu, achou o DRM ocupado e morreu com `No available video device`. Resultado: tela preta, sem uma palavra. Quem experimenta no aparelho usa `aparelho.sh verificar` (que limpa as duas flags e reinicia o supervisor) ou **limpa o que criou** — flag e processo. Processo remoto não morre junto com o `ssh` |
| teste hermético que lê o `/sys` de quem roda | o teste do `event*` novo criava `event0`/`event1` vazios num diretório temporário e a classificação lia `/sys/class/input` da **máquina**: aqui o `event1` do host declarava botão de controle e o teste passava; no runner o `event1` é um `Sleep Button`, foi classificado `Ignorado`, e o `musica-build` reprovou. O fixture estava hermético e a **decisão** não: a raiz do sysfs virou parâmetro (`open_com_sysfs`), e há um teste que injeta um sysfs vazio e exige que o nó seja ignorado — o negativo é o que prova que a decisão vem do fixture |
| log com prefixo novo quebra parser ancorado | em 24/12/2026 o `log::registrar!` passou a prefixar toda linha com `[segundos]`; o `verificar-star-dust.sh` casava `^efeitos: N chamada` e disse "não consegui ler a contagem" com a camada desenhando 29 chamadas. O script agora tira o prefixo `[...] ` antes de casar — parser de log de ferramenta não pode depender do começo exato da linha |
| driver de GPU "experimental" não é o que o nome antigo dizia | o `panfrost-experimental` era reserva de texto: o driver experimental de verdade é o **libmali** do GIOCHI-SYSTEM (`GIOCHI_WITH_LIBMALI=1`, blob da ARM + `mali_kbase` + marcador `/etc/giochi/gpu-libmali`), e `config/libmali-kernel.fragment` desliga `CONFIG_DRM_PANFROST` — os dois não convivem no mesmo kernel. O launcher só detecta a imagem e recusa o driver ausente; gravar preferência do driver que a imagem não tem faria o próximo boot ignorá-la em silêncio (§6.13, `gpu.rs`) |
| `fs::write` + `Command` em testes paralelos dá `Text file busy` | `ETXTBSY` no `exec` de um script falso: uma thread abre o arquivo para escrita enquanto outra faz `fork`/`exec` e o filho herda o descritor. O `gpu.rs` e o `usb.rs` serializam os testes com scripts falsos com um lock comum (`gpu::travar_spawn`); o sintoma é intermitente e não é defeito do código testado |
| `unsafe_textures` sem `destroy` vaza uma `SDL_Texture` por texto por quadro | com a feature `unsafe_textures` do `sdl2` a `Texture` **não tem `Drop`** (só morre com o canvas), e `Painter::text` criava uma textura por texto a cada quadro sem chamar `destroy()`. Invisível enquanto a Home parada não redesenhava; o tema `star-dust` (30 fps contínuos) expôs no X55 em 27/12/2026: ~2,7 mappings do panfrost por quadro → `max_map_count` (65530) estourado em ~150 s → `mmap failed: Cannot allocate memory` → SIGSEGV 139 (a cada ~150 s; o sintoma dizia "tela pisca e volta"); no `software` o mesmo vazamento só sobe o RSS (~1,75 MB/s no PC). Corrigido com `unsafe { texture.destroy() }` em `draw.rs::text` (launcher e a cópia do Star Dust), coberto por `scripts/verificar-vazamento.mjs` (§14) |

## 14. O que está provado e o que é afirmação

| Alegação | Como |
| --- | --- |
| launcher roda no aparelho | **medido**: KMSDRM, 100,0 % contra a referência do PC |
| rotação segue o sistema | **medido** nos três aparelhos, com o `cmdline` desempatando o `0` || orientação da X55 (paisagem) | **medido** em 03/12/2026: quadro do aparelho 720x1280 des-rotacionado com a inversa exata do app dá **99,94 %** contra a referência de PC em 1280x720; com o sentido oposto, **24,04 %**. As sete faixas de texto caem nas mesmas coordenadas y nos dois |
| a imagem `main-1263fc60` gira no toolkit e o app não gira | **medido** em 13/12/2026 no X55: `KMSDRM: painel 'Left Side Up' -> apresentar girado 270 graus` / `apresentando em 1280x720`, o launcher loga `rotação: None (fonte: toolkit …)` e a captura de 1280x720 casa **99,9 %** com a referência do PC (texto, correlação 1,00). Forçando `SDL_VIDEO_KMSDRM_ROTATE=0` (caminho antigo) a janela volta a 720x1280 e o app gira `Ccw90` — as duas metades medidas no mesmo aparelho |
| `giochi-engine` e `giochi-engine-3d` estão no crates.io | **medido** em 13/12/2026: versão **0.5.6** nos dois, conferida no **índice esparso** (`index.crates.io/gi/oc/…`) e baixada (2D 302 KB, 3D 287 KB) — o `src/` publicado é **idêntico** ao do repositório local no commit da publicação. Uma crate inexistente responde **404** com `User-Agent`, o que separa "não existe" de "recusou o cliente" |
| o app de música compila sem o repositório irmão | **medido** em 13/12/2026: `giochi-engine` trocado de `path` para `0.5.6` do registry; build numa **cópia fora da árvore** (`/tmp`) sem `GIOCHI-ENGINE-3D`, `cargo metadata` com `source = registry` para a engine; arm64 gerado e `bin/` trocado. No PC, `verificar-musica.mjs` passa inteiro (determinístico, rotação 99,97 %, 112 desenhos). **No aparelho ainda não foi executado** — o X55 saiu da rede em 13/12/2026 antes da instalação |
| 2D e 3D convivem no mesmo binário | **medido**: crate de prova com `giochi-engine` **e** `giochi-engine-3d` 0.5.6, `sdl2-system`; compila e roda em **x86_64** e em **aarch64** (ELF aarch64 conferido). Os tipos de render são distintos (`RenderContext` × `RenderContext3D`), então não há colisão de nomes — a coexistência é de link e de API, não de opinião |
| a guarda não muda o comportamento de quem não tem o patch | **medido** no mesmo dia: com a janela retrato (720x1280) o app aplica `Ccw90` como antes, e o `verificar-telas` continua rodando `--rotacao 270 --tamanho 720x1280` no CI |
| a rotação está na device tree, e os apps não a usam | **medido** em 03/12/2026 no X55: `/proc/device-tree/dsi@fe060000/panel@0/rotation` = `00 00 01 0e` = **270**, o mesmo do `fbcon=rotate:3`. Na tela: launcher **horizontal** (lê e aplica), cobrinha/defender/tower/neon-drift e PortMaster **verticais** (não leem). A engine loga `the engine draws upright, so the picture will be turned` e não gira |
| rotação por plano existe e está em zero | **medido** no X55 com `debugfs`: `/sys/kernel/debug/dri/0/state` traz `rotation=1` nos três planos — `DRM_MODE_ROTATE_0`. A propriedade existe; falta saber se o VOP2 aceita 90/270 (pedido em `GIOCHI-SYSTEM#22`) |
| botões do controle embutido | **medido**: cobertura completa dos 20 códigos do X55 |
| brilho, volume, dormir, desligar, reiniciar | **medido** no X55 |
| senha Wi-Fi: digitar, ver e confirmar | **medido** — o caminho de produção `--conectar` conectou no X55 |
| Wi-Fi sobrevive ao reboot | **medido**: voltou sozinho para a rede, com IP, sem digitar senha |
| boot automático (`::respawn:` → init → launcher) | **medido** no X55: `ppid` do launcher é o init, 29 s depois do boot |
| Bluetooth: parear | **medido** (`Bonded: yes`) |
| Bluetooth: virar entrada | **corrigido no config, imagem não medida** — o fragmento da x55 já traz `CONFIG_UHID=y` e `CONFIG_BT_HIDP=m` (conferido no remoto em 26/11/2026); falta uma imagem construída com ele e o teste ponta a ponta |
| Star Dust desligado = launcher idêntico | **medido**, 4 tamanhos, byte a byte |
| `.pyz` e loja nos três sistemas | **medido** no CI (7 e 4 jobs verdes) |
| assinatura verificada no aparelho | **medido**: 20 MB de RSS, 0,01 s |
| launcher multi-idioma (10 idiomas) | **medido** no R35S: boas-vindas na 1ª abertura, `en -> pt` pelo caminho real, Home `pt` **99,6 %**, `verificar` **100,0 %** |
| escolha do idioma por **botão físico** | **medido**: um toque no controle gravou `en\n`, e a execução seguinte abriu sem perguntar |
| cobertura de fonte por idioma | **medido** com `--fontes` (`TTF_GlyphIsProvided`): `pt/ru/ar` completos, `zh` 5/8, `hi` 1/11, `bn` 1/10 — falta fonte na imagem |
| enumeração de entrada por capacidade | **medido** no R35S em 27/11/2026: jack ignorado, físico não aberto quando há virtual, `Giochi Gamepad` como fonte |
| RSS do launcher no aparelho | **medido**: **10 MiB** (pico 10), R35S, `--desempenho`; 24 MiB no PC |
| custo do quadro da Home | **medido**: **976 chamadas de backend por quadro** no R35S (1160 no PC) |
| camada de efeitos no aparelho | **medido**: **23,8 fps** no R35S com efeitos ligados — não sustenta os 30 da cadência |
| consumo do `launcher-parado` | **implementado**, e o alcance é estreito: o supervisor apaga o rastro na arrancada seguinte, então só aparece quando o launcher é iniciado com o supervisor desistido |
| app instalado aparece **sem reiniciar** | **medido** no X55 em 01/12/2026: launcher rodando (pid 1538), app criado em `/user/apps` → `catálogo: entrou o app «…»` e a contagem foi de 2 para 3 apps **com o mesmo pid**; jogo criado em `/user/games` → `6 jogo(s)`; removidos → `saiu o app/jogo` e volta a 5/2 |
| jogo de 803 MiB chega ao console e é detectado | **medido** em 01/12/2026 no X55 (`main-64b7d0d6`): import do itch.io → `.giochi` de 842168320 bytes (5612 membros) → `instalar-pacote` (40 s de `scp`, `tar` no cartão) → catálogo republicado → launcher detecta e inicia. **A execução trava na GPU** — `GIOCHI-SYSTEM#9` |
| pacote × instalado, e espaço antes de enviar | **medido** em 01/12/2026: `GET /api/instalados` devolve `arcade-volleyball`, `terra-a-terraria-demake`; `supertuxkart.giochi` (803 MiB) é recusado com os dois números antes de qualquer `scp`; o `arcade-volleyball` (80 KiB) instala e republica |
| painel entra em imagem sem a chave | **medido** em 01/12/2026 no X55: `authorized_keys` apagado → 0 consoles sem senha, X55 com `auth: senha` pelo cabeçalho, `POST /api/console/preparar` instala a chave e a chamada seguinte volta com `auth: chave` |
| painel acha e envia pelo cabo | **medido** em 01/12/2026: `/api/consoles` devolve o X55 (powkiddy-x55, aarch64, 696 MiB livres, launcher rodando) em 0,5 s; `dist/pacotes/x.giochi` relativo e `/api/enviar` instalam e republicam o catálogo |
| jogo ARM64 do itch.io vira cartão no console | **medido** em 01/12/2026 no X55 com imagem limpa: `Terra - A Terraria Demake` (coleção do usuário, `scanned_platforms` = `linux-arm64`) → `.giochi` sem `.sig` → `instalar-pacote --aceitar-sideload` → catálogo → `--lancar` → o jogo abriu `/dev/dri/card0` e `renderD128`, carregou `libEGL`/`libGLESv2`, rodou 18 s sem erro, 5 threads |
| ports do PortMaster no launcher | **medido** no R35S em 26/11/2026: cartão criado, detectado e **lançado**, com o FORM rodando dentro do `bwrap` — inclusive o **ciclo inteiro**: launcher sai por `SIGTERM`, o port abre com `opengles2`, e o supervisor devolve a interface quando ele termina (§6.11) |
| o `Giochi Gamepad` é a fonte, e as fontes não se somam | **medido** no R35S em 27/11/2026: dos 4 nós de entrada o launcher em execução tem **2** abertos (`event1` volume, `event3` o virtual) e nenhum gamepad físico; o bitmask do virtual confere **17/17** códigos e 4 eixos (§6.3, `docs/controle-virtual.md`) |
| desempenho do launcher | **medido** no R35S: **976** chamadas de backend por quadro e **10 MiB** de RSS (`--desempenho 15`); PC 1160 / 24 MiB. Star Dust com efeitos faz **23,8 fps** ([`docs/desempenho.md`](docs/desempenho.md)) |
| ritmo no aparelho, com efeitos | **medido** no X55 em 13/12/2026, com o acelerado corrigido: Star Dust (efeitos, cadência de 30 fps) desenha **23,6 fps** no carrossel 2D e **25,4 fps** no 3D; 120 quadros em sequência custam 22,3 ms cada no 2D acelerado, **20,5 ms** no 3D e 21,0 ms no software. O 3D não é mais caro que o 2D, e a cadência de 30 não se sustenta com efeitos (§6.2b) |
| capa embutida lida de arquivo de **terceiro** | **medido** em 02/12/2026: o `mutagen` 1.47.0 gravou os quatro contêineres (ID3v2.3, ID3v2.4, FLAC, Ogg) e o app leu todos — o Ogg deu **os mesmos 50 176 pixels** da capa no R35S e no PC, no retângulo 224×224 em (208,159). Sem esse escritor de fora, o Ogg teria ficado em "falta arquivo" e a chave em minúsculas passaria calada (§13) |
| o launcher do `bin/` desenha texto | **medido** em 03/12/2026, depois de corrigir o artefato mudo: `readelf -d` com `libSDL2_ttf-2.0.so.0`, o aparelho listando `fontes: 4 candidata(s)` (DejaVu, wqy-zenhei, devanágari, bengali — as que a imagem tem), e o quadro do R35S **100,00 %** idêntico ao do PC com o mesmo `--demo`, tamanho e ambiente congelado |
| lista de ports do PortMaster desce **pelo aparelho** | **medido** em 03/12/2026 no X55 (`main-6f77ed5`, imagem limpa): cache zerado à mão (`data: {}`, `last_checked: null`), Wi-Fi em `Kill.exe` e relógio acertado → o próprio PortMaster baixou e gravou `last_checked: 2026-12-03T18:05:17`, `version: 2`, **1526 ports**. Antes disso o mesmo aparelho dizia `No internet connection found, running in offline mode` |
| `ntpd -q` só acerta com `-n` | **medido** no X55: sem `-n`, `ntpd -q -p pool.ntp.org` sai com 0 e o relógio continua em 2017; 15 s depois está em 2026 (o filho daemonizado). Com `-n`, imprime `setting time to 2026-12-03 18:05:51 (offset +294396949.497002s)` e sai já certo |
| o `opengles2` falhava a GPU em todo quadro, e foi corrigido | **medido** no X55 em 13/12/2026, antes e depois. Antes (`main-71fa755b`): `panfrost: TRANSLATION_FAULT_1` a cada 2 quadros apresentados, com 30 linhas de SDL puro como cliente; `SDL_VIDEO_KMSDRM_ROTATE=0` → 0, `270`/padrão → +20, `software` → 0, `sdl2` 0.37 e 0.38 idênticos. Depois: os mesmos 40 quadros → **0**, e o launcher com 40 teclas em 2D e em 3D → **0** (antes +10 cada). O log deixou de imprimir `FBO de rotacao ativo`. §6.12, `GIOCHI-SYSTEM#24` |
| o wrapper `giochi-compat` rodou no launcher | **medido** no X55 em 27/12/2026 (imagem `main-d78628bf`, sem o fragmento compat): pacote com `bin/iniciar.sh` (0755) instalado por `instalar-pacote` e lançado pelo launcher — o log mostra `iniciando … (/user/apps/<slug>/bin/iniciar.sh)` e o filho já é o binário (`exec`); ELF SDL2 → exec direto (o `musica` desenhou 1280×720, 0 falhas de GPU); `satryn.arm64` (X11) → `giochi-compat` sai 2 com `esta imagem NAO tem o compositor Wayland (cage)` e a linha `GIOCHI_WITH_COMPAT=1`, em vez de `cannot open display`. **Não medido**: um jogo sob o cage — o System ligou `GIOCHI_WITH_COMPAT=1` no CI dos handhelds em 29/12/2026 (`docs/pacote.md`) |
| o `satryn.arm64` rodando **sob o cage/Xwayland** no X55 | **medido** em 30/12/2026 (imagem 0.1.7.1, `main-9a78acd`, que já traz cage + Xwayland + Mesa GLX + libX11): com o DRM livre, `giochi-compat -- /user/games/satryn/satryn.arm64 --video-driver GLES2` subiu o cage (`backend/drm`) e o Xwayland (`Xwayland :0 -rootless`); o Godot logou `Using GLES2 video driver`, `OpenGL ES 2.0 Renderer: softpipe`, `JoypadLinux: udev enabled`; a captura do scanout deu tela cheia girada (1241/1280 linhas, 705/720 colunas) e os botões injetados no `Giochi Gamepad` mudaram **10,78 % → 27,25 % → 11,16 %** dos pixels; 0 falhas de página do panfrost. Duas ressalvas: o jogo precisa de `--video-driver GLES2` (o Mesa 24.0.9 não expõe GL 3.3 Core) e o Xwayland desta imagem caiu para software (`Failed to initialize glamor, falling back to sw`) (§10, `docs/pacote.md`) |
| a atualização OTA pelo launcher no X55 | **medido** em 30/12/2026 (imagem 0.1.7.1, `main-9a78acd`, Wi-Fi): linha 4 → `--check --json` + `--baixar` reais (imagem de 72 314 132 B, sha256 `93b21a75…` igual ao `release.json`) → `Overlay::Atualizacao` → `A` → `--instalar` gravou p1+p2, preservou `/user` e reiniciou; pós-boot `os-version` 0.1.7.1, `estado.instalado_em=2026-12-30T07:04:30Z`, `versao_instalada=0.1.7.1`, imagem removida, launcher logando `instalada=0.1.7.1`. O "disponível" foi produzido com `os-version` a 0.1.6 porque não havia release mais nova — instalou a própria 0.1.7.1 oficial (§6.14, `docs/usb-e-atualizacao.md`) |
| a configuração em `/user/config/launcher.json` (`GIOCHI-APP#10`) | **medido** no X55 em 30/12/2026: a primeira abertura do launcher novo migrou os legados e logou `perfil: /user/config/launcher.json criado a partir de /user/.config/giochi (idioma=pt tema=- brilho=50 volume=50)`; `KEY_VOLUMEUP` injetado no `Giochi Gamepad` fez `volume: 50% -> 55%` e gravou `volume: 55` no JSON (e no legado); editar `idioma` no JSON para `en` (legado ainda `pt`) fez o launcher abrir em `English (en)` |

| o launcher não vaza memória por quadro desenhado | **medido** no X55 em 27/12/2026 (imagem `main-d78628bf`, tema `star-dust`, `opengles2`): sem a correção `maps`/RSS cresciam linear (~480 mappings e ~1,6 MB por 6 s), `max_map_count` estourado em ~150 s e 106 quedas `139` no `init.log`; com `unsafe { texture.destroy() }` em `draw.rs::text` o launcher supervisionado ficou **225 s com o mesmo PID**, `maps` 141–160 e RSS 30,4–30,5 MB (0 quedas novas), `aparelho.sh verificar` = **99,9 %** e 0 falhas de GPU. No PC (`dummy`/software, 640x480): sem `destroy` RSS 21,2 → 41,4 MB em 12 s (~70 kB/quadro), com ele 20,9 → 21,2 MB (~0,3 kB/quadro); `scripts/verificar-vazamento.mjs` reprova o negativo e passa o positivo (§13) |

**Regra de honestidade:** nada aqui pode ser declarado "funciona" sem ter sido
executado. "Compila" e "roda" são afirmações diferentes — e o `poweroff` já caiu
por ter sido escrito antes de testado.

**Existir, declarar e ser usado são fatos diferentes.** Uma `.so` no rootfs não
prova que o app a usa (só `readelf -d` mostra as `DT_NEEDED`); um `/dev/input`
declarado no `/proc` não prova que o evento chega; uma variável de ambiente
documentada não prova que o código a lê.

## 15. Arquivos que não devem ser commitados

`dist/`, `out/`, `*.giochi`, `node_modules/`, `.godot/`, `.DS_Store`, `.vscode/`,
`.idea/`, `target/` e `__pycache__/`.

**`bin/` deve ser commitado** — é exatamente o que vai para o aparelho.
**`app/device/launcher/Cargo.lock` também** — o launcher é binário e o lock fixa as
versões que foram de fato compiladas; o CI usa `--locked`.

### Quem consome o `bin/`, medido — a issue #11 pediu para conferir

O item 3 da #11 propõe "binários gerados exclusivamente via CI/Releases,
repositório livre de artefatos compilados". Isso **contradiz** a linha acima, e a
contradição se resolve lendo o consumidor, não escolhendo lado:

| elo | onde | o que faz |
| --- | --- | --- |
| recorte | `GIOCHI-OS/.github/workflows/release.yml` | `sparse-checkout` inclui **`/app/**/bin/`** |
| regra | `GIOCHI-OS/scripts/lib/checkout.mjs` | `DIRS_DE_DESENVOLVIMENTO` lista `src`, `crates`, `target` — **`bin` não está lá**: é conteúdo do pacote |
| guarda | `check-checkout.mjs` | reprova quando um arquivo commitado e não-desenvolvimento **ficou fora** do recorte |

Consequência: tirar `bin/` do Git não muda só a origem do artefato — ele deixa de
ser commitado e o `release.yml` não tem o que materializar. O `check-checkout`
reprova a release com a lista do que faltou, e o sintoma aparece como
"release sem apps", que é o que ele existe para impedir.

**Decisão, com a medição acima:** o `bin/` continua versionado. "CI/Releases" e
"`bin/` no Git" **não são o mesmo eixo** — o que o item 3 quer evitar é binário
gerado à mão e não reprodutível.

**O que este repositório faz hoje, e o que ele não faz:** nenhum workflow
constrói `aarch64`. O `validate.yml` roda `cargo build --workspace` e `clippy` no
x86-64, os testes de tela e os dois `--no-default-features`; desde 13/12/2026 o
job `musica-build` compila, testa e roda clippy no **binário** da música — o que
só passou a ser possível porque a engine deixou de ser `path` (crate 0.5.6 no
crates.io). O `compilar-*-arm64.sh` continua **local** e chamado por
`aparelho.sh instalar`. Então o `bin/` versionado é artefato de build local —
reprodutível enquanto o toolchain do `.cargo/config` estiver fixo, e **não
verificado pelo CI no tamanho do aparelho**.

Isso é uma lacuna honesta, não um defeito escondido: quem quiser fechá-la
acrescenta um job `aarch64` que **recompila** e compara `sha256` com o `bin/`
commitado. Enquanto ele não existir, "o binário do Git é o do fonte" continua
sendo afirmação do autor do commit.

**O que já existe, e cobre a outra metade:** o build grava o hash do fonte em
`app/device/<app>/fonte.sha256` (`scripts/lib/fonte-do-bin.sh`) e
`tests/bin-atualizado.test.mjs` recalcula no CI. Ele não prova que o binário veio
daquele fonte — prova que **ninguém mexeu no fonte depois do build**, que é o
defeito real: em 02/12/2026 os três `bin/` estavam defasados (o do Star Dust desde
26/11, o da música desde 15/11) e o `verificar-star-dust.sh` passava, porque o
binário existia e desenhava.

A conta cobre o que cada app **compila de fato**, e isso não é detalhe: o Star Dust
inclui 17 arquivos do launcher por `#[path]` e depende de `giochi-launcher-core`
por caminho, então o hash dele inclui `app/device/launcher/crates`. Hashear só a
pasta dele daria "atualizado" com o núcleo mudado.

O arquivo fica na **raiz do app** de propósito: `ehDeDesenvolvimento` do
`GIOCHI-OS` só reconhece `metadata.json` e `capa.png` como conteúdo de pacote na
raiz, então o registro não viaja para a imagem (conferido com a função deles).

## 16. O que falta

| Item | Estado |
| --- | --- |
| app `image` que não seja shell | **existe**: `musica` (§7) |
| modo USB em Config › Sistema (RNDIS/ECM/Host/Armazenamento/Desligado) | **feito** (26/12/2026): `ModoUsb` no núcleo, `usb.rs` chamando `giochi-usb`/`giochi-usbnet`, preferência em `/user/.config/giochi/usb_mode`, rollback e toasts; `Armazenamento` não persiste e pausa o log antes de desmontar `/user` (§6.14). **Falta medir no X55** a troca real pelo cabo (ECM/off/armazenamento derrubam o SSH) — Host é recusado ali antes do script (sem `usb-role-switch`) |
| atualização pelo launcher (OTA, `GIOCHI-APP#16`) | **implementada** (29/12/2026) e **medida no X55 em 30/12/2026** (imagem 0.1.7.1): linha 4 de `system` + `Overlay::Atualizacao`, `ui-sdl/src/atualizacao.rs` (worker `--status`/`--check`/`--baixar`/`--instalar` por `/usr/bin/giochi-update`), 16 chaves de idioma, `--tela atualizacao`; `--check`+`--baixar`+`--instalar` reais pelo overlay gravaram p1+p2, preservaram `/user` e reiniciaram (pós-boot `versao_instalada=0.1.7.1`). O `os-version` foi posto em 0.1.6 para haver "disponível" (não havia release mais nova); a troca real de modo USB pelo cabo continua não medida (§6.14, [`docs/usb-e-atualizacao.md`](docs/usb-e-atualizacao.md)) |
| **J2ME (`GIOCHI-APP`, `.jar`/`.jad`)** | **feito** (29/12/2026; pacote **r3 ARMv8.0** em 30/12/2026): item `j2me` no `emuladores.json` (FreeJ2ME + jar + JRE 17 sem symlink/hardlink; `emuladores-2`, sha256 `7faf8e28…`), `giochi-j2me` em `INSTALADORES`/`FERRAMENTAS` do store, e cartões `kind: game` por `ui-sdl/src/j2me.rs` para `.jar`/`.jad` em `/user/games`, `/user/roms/j2me`, `/user/j2me` ([`docs/j2me.md`](docs/j2me.md)). Instalado no X55 em 30/12/2026 (`aparelho.sh emulador j2me`, `--status` ok); **falta medir** um jogo abrindo pelo launcher no X55 |
| **ROMs na aba Jogos** | **feito** (29/12/2026): `ui-sdl/src/roms.rs` cria cartões `kind: game` para ROMs em `/user/roms/<sistema>`, `/user/ppsspp/jogos` e `/user/games`, com script que chama o wrapper/core com `--controle` e `--rodar`; o launcher não cria mais cartões de **cores** na aba Apps (só RetroArch e PPSSPP). Verificado no PC (9 testes + `verificar-capas.mjs`); **falta medir no X55** abrir um cartão de ROM |
| libmali experimental em Config › Sistema | **feito no launcher** (26/12/2026): `DriverVideo::LibMali` (`libmali`), `gpu.rs` detecta marcador/imagem, garante `mali_kbase` via `S16mali start` no boot e recusa com toast o driver que a imagem não tem (§6.13). **Falta medir em hardware**: nenhuma imagem compilada com `GIOCHI_WITH_LIBMALI=1` foi construída/bootada (o próprio GIOCHI-SYSTEM registra que nada foi medido nesse modo); o X55 atual é panfrost |
| ports do PortMaster na aba Apps | **feito** (26/11/2026) — cartão por port, lançado por `giochi-ports` (§6.11) |
| a GUI do PortMaster na aba Apps | **feito** (26/11/2026) — cartão `portmaster`, com crédito no título/metadata/script, aberto por `giochi-ports --liberar-drm` (§6.11) |
| PortMaster como item da **loja do PC** (`app/pc/store`), declarado **sideload** | **feito** (01/12/2026): `sideload.json` ao lado dos pacotes vira a chave `sideload` do `store.json`, separada de `itens`; `instalar` recusa pacote sem `.sig` sem `--aceitar-sideload`; o PortMaster está **declarado** em `app/pc/store/sideload.exemplo.json` (URL, SHA-256 e tamanho do pacote completo do `PortMaster-GUI` 2026.11.17-0700, 24.642.993 bytes); e **`giochi-store terceiros` baixa** o artefato (tamanho + sha256 conferidos, `.zip`/`.tar.*` extraídos no `destino` declarado) — antes o manifesto declarava e nada baixava. `bash scripts/aparelho.sh portmaster` faz o mesmo por SSH, com o runtime conferido no aparelho antes de mover um byte (`docs/portmaster.md` §7.2) |
| **abrir um port instalado** | **depende do tipo**: port com ELF nativo e GL próprio (Bloboats) **abre**; port que monta `squashfs` de runtime (Mythos, SuperTuxKart, Dust Racing) **para no `mount`** — o sandbox (`--unshare-all`) bloqueia, pedido 16. Port que linka Qt6/OpenAL precisa **também** da imagem, que não tem `libopenal` nem `libQt6*` (`docs/portmaster.md` §7.8) |
| **lista de ports** do PortMaster (`ports.json`) | **feita** (`aparelho.sh portmaster --lista`): baixa o `ports.json` (2,5 MB, 1526 ports) no PC e indexa no console chamando as funções **deles**, para a aba de ports funcionar offline. Medido: a GUI desenha sem rede (`_load_images` reclamou de 1520 capas — prova de que a lista estava carregada). Capas e instalação continuam precisando de rede (`docs/portmaster.md` §7.6) |
| `autoinstall/` do PortMaster | **implementado** (`aparelho.sh portmaster --autoinstalar`): classifica por nome como o `find_autoinstall_files` deles — `runtimes*.zip` → `PortMaster/libs`, `*.squashfs` movido para lá, outro `.zip` → `/user/ports`; apaga só quando a extração deu certo, e runtime de arquitetura errada sai. **Medido** com o pack real de 1,9 GiB: 52 squashfs em `libs`. Falta: `config/runtimes.json` está `{}` e só é populado pela GUI **com internet** — sem isso um port responde "Unknown runtime" (`docs/portmaster.md` §7.5) |
| aba "Ports" própria e `args` no `Alvo` | **não feito** — é UX; a aba Apps já mostra os ports |
| **interface do PC** (catálogo, ficha, enviar) | **feita** (01/12/2026) no `app/pc/painel`: `POST /api/enviar` com SSH (instala) e cartão (copia e avisa), `GET /api/ficha` com manifesto e membros. Copiar não é instalar — a tela diz qual modo instala |
| **itch.io como fonte** | **feito** (01/12/2026): `giochi_store.itch` lê `/my-games` e `/games/:id/uploads`, filtra `linux+arm64`; `itch_importar` converte o zip em `.giochi` **sem `.sig`** (terceiro não leva a chave da Giochi) |
| **selo** do conteúdo importado | **decidido**: sem `.sig` → `sideload` no catálogo, com `procedencia: itch.io` na ficha. Uma terceira origem `importado` fica para quando houver chave do PC |
| compat X11/Wayland no `.giochi` (`GIOCHI-APP#15`) | **feito no app** (26/12/2026): pacote `aarch64` com `entrypoint` ELF ganha `bin/iniciar.sh` (0755) chamando `/usr/bin/giochi-compat`, no empacotador Node (`scripts/lib/compat.mjs`), no `giochi-forge` e no invólucro do itch.io; `metadata.schema.json` e launcher sem mudança (§10, `docs/pacote.md`). **Medido no X55 em 27/12/2026** (imagem `main-d78628bf`, *sem* o fragmento compat): `--check` no `satryn.arm64` real dá `visual=1 — X11 (libX11.so.6 libGL.so.1)`; `giochi-compat` sai 2 com a linha de reconstrução; pacote `compat-teste` (ELF SDL2) passou pelo launcher → `bin/iniciar.sh` → `giochi-compat` → exec direto → `musica` desenhou 1280×720, 0 falhas de GPU; pacote `satryn-compat` passou pelo launcher e recebeu a mensagem certa. **Medido no X55 em 30/12/2026** (imagem 0.1.7.1, `main-9a78acd`, **com** o fragmento): o `satryn.arm64` rodou sob o `cage` + Xwayland via `giochi-compat` (`--video-driver GLES2` → `OpenGL ES 2.0 Renderer: softpipe`, `JoypadLinux: udev enabled`), desenhou em tela cheia, animou e respondeu ao controle injetado (10,78 % → 27,25 % → 11,16 % de pixels), 0 falhas de página do panfrost; o Xwayland caiu para software (`Failed to initialize glamor`) — desempenho sob GLX acelerado não medido (`docs/pacote.md`) |
| partição de dados (`/user` = p3 `GIOCHI_USER`) | **feita no Giochi System** (`S20userdata`, commit `43e52a5`) — a imagem medida em 27/11/2026 ainda é anterior; o app não monta `/user` e o diagnóstico diz qual dos dois mundos está no cartão (`docs/cartao-sd.md`). O defeito de a p3 ter 115 GiB e o filesystem 702 MiB foi **corrigido** na imagem `main-64b7d0d6` (pedido 7 do §17) |
| migrar jogos de `/user/apps` para `/user/games` | **manual** — feito no R35S em 15/11/2026; um `scripts/migrar-raizes.sh` evitaria repetir |
| barra de progresso no app de música | **não existe** — o `SDL_mixer` não informa a posição; a barra mostraria número inventado |
| duração de MP3/OGG/FLAC no app de música | **`—`** — só o WAV declara o tamanho no cabeçalho |
| licença consultada antes de lançar | **não feito** — o verificador existe, o launcher ainda não pergunta ao servidor |
| conexão Wi-Fi real | **feita e persistente** (15/11/2026) — falta o `update_config=1` na imagem (§17) |
| pareamento BT virar entrada | **bloqueado na imagem** — pedido no canal (§17) |
| analógico | **lido** (01/12/2026): virtual na faixa `-32767..32767`, físico pela calibragem do mapa; o `Mapper`/`dominant_dir` do núcleo é o consumidor. Falta **medir no aparelho** (§6.3) |
| controle virtual `Giochi Gamepad` | **implementado** (27/11/2026): o virtual é a fonte, o físico fica para volume/energia, e as fontes não se somam. **Eixos lidos** desde 01/12/2026 (§6.3) |
| tema em tempo de execução | **feito** (13/12/2026, issue #11): `Giochi Dark` e `Star Dust`, com a camada de efeitos dentro do launcher (§6.10) |
| launcher 3D sobre `giochi-engine-3d` (issue #10) | **carrossel 3D entregue e medido no X55 em 13/12/2026**: geometria própria + `SDL_RenderGeometry` (`core::carrossel3d`, 16 testes; `--carrossel 3d`; 15 telas no CI), porque o `RenderContext3D` não pode compartilhar a janela do pintor (§6.2b). No aparelho, com o acelerado corrigido: **25,4 fps** em 3D contra 23,6 em 2D com efeitos, e **20,5 ms** por quadro contra 22,3. **Virou padrão em 13/12/2026** por decisão do dono, com a medição acima; `--carrossel 2d` continua disponível e o quadro no aparelho deu **99,9 %** contra a referência do PC. O seam continua pedido em [`GIOCHI-ENGINE-3D#29`](https://github.com/xtrempkch-droid/GIOCHI-ENGINE-3D/issues/29) |
| idioma | **feito**: os dez do site, padrão inglês (§6.10) |
| fonte para `zh`/`hi`/`bn` | **falta na imagem** — pedido nº 5 de `docs/issues-para-outros-repos.md` |
| shaping de `ar`/`ur` | **funciona**; bidi de parágrafo e layout espelhado **não existem** |
| **jogos Electron/Chromium** do itch.io | **não rodam, e não é configuração**: medido com o PolyTrack 0.6.3 (`linux-arm64`, 124.959.180 bytes) — instalou, apareceu no launcher e falhou em `libnspr4.so`; o `ldd` acusa **20** bibliotecas ausentes (X11 e família, xcb, xkbcommon, udev, atspi, pango, nspr/nss). O Chromium não tem backend KMS/DRM. O importador **reconhece** a assinatura do Electron e avisa antes de instalar (`docs/retroarch.md` §7) |
| `/user` de 702 MiB num cartão de 116 GiB (R35S) | **atendido no sistema** — [`GIOCHI-SYSTEM#19`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/19), fechada em 03/12/2026 (commit `18394db`): os três nomes entraram na whitelist (`.config`, `.giochi`, `home`), e a correção fechou **mais dois** defeitos que a issue não apontava — o retorno antecipado calado (`_kernel_velho`) e o `partx` que só existia no X55/X35H. **Falta a imagem**: o último artefato publicado é anterior ao commit (`v0.1.5.7`, 02/12 13:40), então a prova no cartão continua sendo a minha, feita à mão (702.0M → **115.2G**) |
| **bibliotecas que os ports esperam do sistema** | **falta `libopenal.so.1` e `libsqlite3.so.0`**. Medido com `ldd` no `supertuxkart` em 02/12/2026: `libopenal` existe no runtime `qt6-eglfs-6.6.3.squashfs` (montável agora), `libsqlite3` **não existe em lugar nenhum** — nem na imagem, nem nos 51 runtimes. Com o `qt6` no `LD_LIBRARY_PATH` o port passa do `openal` e para no `sqlite3`: cada biblioteca ausente é uma rodada, e o conjunto é o pedido (`docs/portmaster.md` §7.9) |
| **pyglet / arcade** (jogos Python com janela) | **não abrem** — medido no X55: `import pyglet` funciona (2.1.19, Python puro, `python3` 3.12.9 na imagem), mas criar janela dá `ImportError: Library "GL" not found`. O pyglet 2.1.19 não tem backend KMSDRM **nem** caminho de link GL por EGL (`pyglet/gl/lib.py` escolhe `lib_glx` por plataforma, sem ramo EGL, e `pyglet/gl/lib_egl.py` não existe) — são **duas** peças, não uma. O `pygame` (SDL2/KMSDRM) **não** sofre disso. O launcher roda entrypoint Python normalmente (medido). O importador do painel separa "falta python3" de "falta janela" (`docs/pyglet.md`) |
| **RetroArch** (família libretro do PortMaster) | **funciona**, e a loja baixa e instala (20/12/2026, r5 em 22/12/2026, **r6 ARMv8.0 em 30/12/2026**): o pacote atual é o **r6** (`retroarch-1.22.2-aarch64-r6.tar.gz`, sha256 `7e76d462…`, release `emuladores-2`), que traz `video_driver = "glcore"`, `video_context_driver = ""`, `--enable-opengles3_1`, `core_updater_buildbot_url`, `libretro_directory = "/user/retroarch/cores"` e `menu_driver = "rgui"`; é a mesma árvore do r5 compilada com o toolchain ARMv8.0 (roda no R35S e no X55). O r2 publicado na release do sistema ainda dizia `video_driver = "kms"`, nome que não existe — foi por isso que o app publicou o r4, o r5 e o r6. `aparelho.sh emulador retroarch` baixa, confere o sha256, roda `giochi-retro --instalar` (que escreve o mapa do controle) e `--cores`; medido no X55 em 20/12/2026 (r4) e em 30/12/2026 (r6 → `estado: pronto`, runtime compilado contra o sysroot `r35s`); r5/r6 medidos pelo GIOCHI-SYSTEM em 22/12 e 30/12. Detalhe: [`docs/retroarch.md`](docs/retroarch.md), [`docs/pc.md`](docs/pc.md) |
| **emuladores de terceiro na loja** (RetroArch r6, PPSSPP r3, N64 r2, NDS, NES, GBA, Mega Drive, Dreamcast/Flycast GLES3 r2, ScummVM, PS2/LRPS2, 3DS/Azahar r2) | **feito** (20/12/2026; matriz nova em 22/12/2026; **ARMv8.0 em 30/12/2026, release `emuladores-2`**): `giochi_store/emuladores.json` + `giochi-store emuladores` (baixa com tamanho+sha256, extrai no layout de `/user` ou deixa o pacote cru) + `aparelho.sh emuladores|emulador <id>` (envia pela partição de dados e chama `giochi-retro --instalar`/`giochi-psp --instalar`/`giochi-ds --instalar`/`giochi-ps2 --instalar`, ou extrai o core em `/user/retroarch/cores`; exige o wrapper do `--status` na imagem) + painel (`GET /api/emuladores`, `POST /api/console/emuladores`). Os seis pacotes ARMv8.0 (RetroArch r6, PPSSPP 2.0.1 r3, `parallel_n64_gles` r2, Flycast GLES3 r2, Azahar r2, FreeJ2ME r3) estão na `emuladores-2`; os cores inalterados (NDS, NES, GBA, Mega Drive, ScummVM, PCSX2) ficam na `emuladores-1`. Medido no X55 em 20/12/2026: retroarch, ppsspp, n64, nds e gba instalados e status pronto; em 22/12/2026 o GIOCHI-SYSTEM instalou r5, dc, scummvm, ps2 e 3ds e mediu o desempenho; em 30/12/2026 o X55 instalou os seis pacotes ARMv8.0 da `emuladores-2` (hash conferido, `--status` ok) e o R35S foi medido pelo GIOCHI-SYSTEM (`docs/emuladores.md` §1.8). |
| teclado de senha em outros alfabetos | **não existe** — `KEYBOARD` é ABNT fixo (dígitos, `ç`, duas camadas), sem cirílico/árabe (§6.10, `docs/idiomas.md`) |
| app `launcher-teste` (o mesmo desenho sobre a GIOCHI-ENGINE) | **removido** em 02/12/2026 — não compilava há semanas (`portmaster` não declarado no crate e `breadcrumbs` com aridade diferente) e era `scaffold`: o binário não ia para a imagem e nenhum teste o cobria. O Star Dust herdou a camada de efeitos; as medições de 100 % pixel a pixel ficam em `docs/historico/` |
| `bash -n` no `build-device.sh` | fica no **Giochi System**, outro repositório |

## 17. Canal com o Giochi System

A conversa entre as equipes vive em `/home/charles/Giochi/chat_de_equipe.txt` —
**fora dos dois repositórios**. Aqui há só um ponteiro:
`docs/mensagem-giochi-system.md`.

**Janela: 08:00–18:50, horário de Brasília.** `bash scripts/canal.sh` responde, e
`--exigir` sai com 1 para encadear em script.

Pedidos abertos em [`docs/issues-para-outros-repos.md`](docs/issues-para-outros-repos.md),
com medição, arquivo e linha, consequência e como conferir:

| # (doc) | Repo | Pedido | Estado medido em 03/12/2026 |
| --- | --- | --- | --- |
| 1 | System | `CONFIG_UHID=y` (BLE) + `hidp` no boot | **atendido**: `CONFIG_UHID=y` e `CONFIG_BT_HIDP=m` no fragmento da x55, e as três issues fechadas. **Não reenviar** |
| 2 | System | `update_config` no **caminho de provisionamento** do Wi-Fi | **aberto** — `update_config` tem 0 ocorrências no repo remoto; é o mais grave |
| 3 | System | raízes `/opt|/user/games` e `giochi-selftest` contando o binário | **aberto** — `giochi-selftest:1128-1131` inalterado |
| 4 | OS | `runAppsPhase` escolher a raiz por `kind` e gravar `kind` no índice | **aberto** — `pipeline.mjs` põe todo `embedded` em `opt/giochi/apps`, sem `kind`. **Remeçado no X55 em 01/12/2026** (`main-2459559`): os 4 jogos da imagem continuam lá, e o `aparelho.sh catalogo` emite 4 avisos por execução |
| 5 | System | fontes de CJK/devanágari/bengali | **já é a issue `GIOCHI-SYSTEM#5`**, aberta. Não reenviar |
| 6 | System | `giochi-ports` sem `PYSDL2_DLL_PATH` e sem limpar o `.pugwash-reboot`: a GUI do PortMaster não abre | **atendido** (medido 27/11/2026 na imagem `main-37e08b19`: as duas estão em `/usr/bin/giochi-ports`). **Não reenviar** |
| 7 | System | a p3 tem **115 GiB na tabela** e **702 MiB de filesystem**; o `grow` do `S20userdata` compara partição × disco e nunca olha filesystem × partição. Jogo de 803 MiB não cabe | **atendido** — [`GIOCHI-SYSTEM#8`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/8), aberta e fechada em 01/12/2026. Medido na imagem `main-64b7d0d6`: p3 e filesystem com **120761344 KiB** os dois (`df -k /user` deixou de mentir), e `/run/giochi/userdata` registra `particao_kib`/`filesystem_kib`. **Não reenviar** |
| 8 | System | `panfrost` 6.12: job da GPU estoura o timeout e o caminho de reset dá Oops; o app fica preso no fence para sempre | **ATENDIDO** — [`GIOCHI-SYSTEM#9`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/9), fechada em 01/12/2026 (commit `6831a69`): `panfrost_reset()` chamava `drm_sched_stop()`, os contadores de crédito iam a zero, o idle assíncrono **suspendia o device** e o reset seguinte lia registrador de GPU desligada (o `+0x70` do `dmesg` é a primeira leitura do soft reset — desmontado no `vmlinux`). Agora uma referência de runtime PM é segurada até a última escrita, com guarda `get_ret`. Medido no X55 com kernel construído do patch. Contexto que continua valendo: o launcher (`opengles2`) **funciona na mesma GPU** — quem caía era app que traz o próprio SDL2. **Do nosso lado: não retestei o jogo de 803 MiB** que travava na GPU, porque ele não está mais no aparelho. **Não reenviar** |
| 11 | System | o launcher cai no boot com `No available video device` e a tela fica preta **sem uma palavra**: o `log()` do `giochi-init` vai só para a serial, a desistência por `RESTART_MAX` deixa um marcador em tmpfs, e o `parado` some no reboot. Medido nas **duas** arrancadas da mesma imagem (`main-b522faa3`): uma sem interface, outra com o launcher de pé aos 38 s — é **intermitente** | **ATENDIDO** — [`GIOCHI-SYSTEM#12`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/12), fechada em 02/12/2026 (commit `32767e1`): `dizer_na_tela`, `log()` também em `/user/.giochi/init.log`, `PARADA_FILE` na partição de dados com `video=`/`sdl_video_driver=`, e `esperar_drm_livre` (`/proc/*/fd → card0`) antes de lançar. **Medido na imagem `main-32767e1`**: `/user/.giochi/init.log` existe e registra a arrancada; o init tem as 7 marcas novas. **Não reenviar** |
| 16 | System | `giochi-ports` usa `--unshare-all`, que inclui **`--unshare-user`**, e dentro de user namespace não há `CAP_SYS_ADMIN`: `mount` responde **`permission denied`**. Quase todo port monta um squashfs de runtime (Godot `frt`, Qt6, LÖVE), então **metade do catálogo não abre** — medido: Bloboats abre, Mythos/SuperTuxKart/Dust Racing param no `mount`. Medido lado a lado: sem `--unshare-all` (mantendo mount/pid/ipc/uts ns) o `mount` funciona | **ATENDIDO — [`GIOCHI-SYSTEM#17`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/17), fechada em 02/12/2026 (commits `80ffccd` e `2dd1f39`; o `--com-mount` vazando como argumento do port foi corrigido em `2dd1f39`). **Medido no X55 em 02/12/2026**, com os scripts instalados à mão porque a imagem `main-32767e1` é anterior: o mesmo `mount -t squashfs` que dava `permission denied` devolve `MOUNT_OK`, e o **Mythos abre** — `frt_3.2.3` segurando `card0` **e** `renderD128`, 1min14s de vida, 0 erros fatais, e o launcher volta com o DRM. O que falta é a **imagem** (ver §16). **Não reenviar**** |
| 15 | System | o relógio nasce em **2017** e **todo HTTPS** falha com `certificate is not yet valid` — a mensagem nomeia certificado, não data. Medido com DNS resolvendo e TCP 443 abrindo: `date` dizia 2017, o PC 2026. Com a data certa o mesmo `urlopen` responde 200. O PortMaster então diz *"No internet connection found"* e não baixa nada | **ATENDIDO — [`GIOCHI-SYSTEM#16`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/16), fechada em 02/12/2026 (commit `80ffccd`): `S50hwclock` com três fontes (arquivo em `/user`, NTP, RTC) e `CONFIG_NTPD=y` no fragmento do busybox. **Medido no X55 em 02/12/2026, atravessando um reboot de verdade**: o aparelho nasceu em 2017, o script restaurou de `/user/.giochi/relogio` (`fonte=arquivo`, `confiavel=sim`, `ano=2026`) e o `urllib` que falhava com `certificate is not yet valid` passou a devolver **HTTP 200**. A última resposta mede na imagem `main-32767e1`, que é **anterior** ao `CONFIG_NTPD`: o `ntpd` não existe nela e não fez falta, porque a fonte que resolveu foi o arquivo em `/user/.giochi/relogio`. **Não reenviar** |
| 14 | System | `giochi-net` diz **NÃO ALCANÇA** com internet de pé: o `nc -z` do busybox não existe (`invalid option -- z`) e o `ping` de reserva é ICMP, bloqueado em rede pública. Medido com `getaddrinfo` resolvendo `github.com` no mesmo instante. Falso negativo esconde a internet que existe e manda mexer em rota que está certa | **ATENDIDO — [`GIOCHI-SYSTEM#15`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/15), fechada em 02/12/2026 (commit `3b87e31`): sonda em degraus (`wget` → `python3` → `ping`) e o veredito nomeia a camada. **Medido no X55 em 02/12/2026**: `internet: ALCANCA (rota + DNS + baixou https://api.github.com/zen)`. Nesta rede os dois vereditos **coincidem** (o `ping` funciona aqui), então o falso negativo não reproduz — o que se mediu foi a sonda nova baixando de verdade. A última resposta deles registra o que **não** reproduziu: na LAN deles o `ping` de reserva funcionava, então o falso negativo de origem não reapareceu por observação — o que está medido é o veredito nomeado. **Não reenviar** |
| 13 | System | o runtime do RetroArch **funciona**, mas o `input_driver` padrão (`linuxraw`) não inicializa: o vídeo KMS sobe (`EGL 1.4`, `[KMS] Falling back to mode 0`) e o binário sai com `Cannot initialize input driver`. Com `input_driver = "sdl2"` desenha (6 descritores de `/dev/dri`, 0 erros). E o driver de vídeo chama-se **`kms`**, não `kmsdrm` | **ATENDIDO** — [`GIOCHI-SYSTEM#14`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/14), fechada em 02/12/2026 (commit `32767e1`): tarball **`-r2`** (`retroarch-1.22.2-aarch64-r2.tar.gz`, sha256 `54708bd4…`) com `retroarch.cfg` de três chaves, e o dispatcher passou a fazer `exec "$RA_BIN" --appendconfig "$RA_CFG" "$@"` (vem antes de `"$@"`, então o port ainda pode vencer). **Medido na imagem `main-32767e1`**: pacote baixado com hash conferido, `retroarch --menu` com o dispatcher **sem config extra** → pid vivo com **6 descritores de `/dev/dri`** e **0** erros. **Não reenviar** |
| 12 | System | sem rota default nem DNS (`ip route` só tem o link do `usb0`, `/etc/resolv.conf` vazio), o PortMaster abre em `offline mode` — não atualiza a lista nem instala port, e a mensagem dele (*"No internet connection found"*) faz o usuário concluir que **o programa** está quebrado | **ATENDIDO** — [`GIOCHI-SYSTEM#13`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/13), fechada em 02/12/2026 (commit `32767e1`): `/usr/bin/giochi-net` com `--status`, `--usb` (rota+DNS **com prova** por `nc -z`, e desfaz quando não alcança), `--limpar` e `--wifi SSID [senha]`. **Medido na imagem `main-32767e1`**: `giochi-net` mede e diz o que quebra; `--usb` tentou, não alcançou e **desfez** — melhor que o nosso `--ligar`, que deixava rota preta. Desde então `aparelho.sh internet` **delega** a ele (§13). **Não reenviar** |
| 10 | System | RetroArch: o build oficial aarch64 não carrega nesta imagem (16 libs ausentes: X11, Wayland, Pulse, fontconfig, udev) e os ports **libretro** ficam sem runtime — `ports/2048/2048.sh` chama `retroarch -L`, e o `control.txt` do PortMaster resolve `raloc=/usr/bin`, que é somente-leitura no sandbox | **ATENDIDO em parte** — [`GIOCHI-SYSTEM#11`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/11), fechada em 02/12/2026 com `scripts/retroarch-build.sh`. **Medido na imagem `main-b522faa3`**: `/usr/bin/retroarch` existe e é um *dispatcher* (MIT) que faz `exec /user/retroarch/bin/retroarch`; o runtime ainda não está instalado, e o dispatcher diz onde pôr. Antes dele: a tabela de `DT_NEEDED` medida. A máquina de sideload já existe (`sideload.json` + `giochi-store terceiros`); declarar o RetroArch nela **antes** do build seria "declarado e nada funciona". Detalhe em [`docs/retroarch.md`](docs/retroarch.md). **Não reenviar** |
| 9 | System | `giochi-ports`: o `--bind /user/home` não tem fonte — o `bwrap` recusa e o cartão do PortMaster não abre; a correção anterior (rootfs somente-leitura) criou a dependência e ninguém cria o diretório | **ATENDIDO** — [`GIOCHI-SYSTEM#10`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/10), fechada em 01/12/2026 (commit `749d52f`: `garantir_home` no `giochi-ports`). **Medido na imagem `main-b522faa3`**: `grep -c garantir_home` = 12. O contorno do cartão (`mkdir -p /user/home`) fica como cinto e suspensório. **Não reenviar** |
| 17 | System | a imagem sem `libsqlite3` e `libopenal`: port que não traz a biblioteca no pacote não abre | **ATENDIDO** — [`GIOCHI-SYSTEM#18`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/18), fechada em 02/12/2026. Verificado **no `rootfs.ext4` publicado**, com `debugfs`, e não no código: as **seis** estão lá (`libsqlite3`, `libopenal`, `libvorbis`, `libogg`, `libFLAC`, `libmodplug`) com os SONAMEs que o `ldd` do port pedia. **Não reenviar** |
| 18 | System | `/user` fica com **702 MiB** num cartão de 116 GiB: o `grow` do exFAT confunde as pastas do sistema com dado do usuário | **ATENDIDO no código** — [`GIOCHI-SYSTEM#19`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/19), fechada em 03/12/2026 (`18394db`). A outra equipe achou **um quarto defeito** que a issue não apontava: o retorno antecipado comparava filesystem × partição **os dois na visão do kernel**, e saía com `0` sem log (`_kernel_velho`). **A imagem ainda não existe** (último artefato `v0.1.5.7`, de 02/12 13:40, anterior ao commit): a prova no cartão continua sendo a que fiz à mão, 702.0M → **115.2G**. **Não reenviar** |
| 19 | System | o `S50hwclock` pergunta a hora **antes de o `ntpd` acertá-la**: o `ntpd -q` do busybox daemoniza e devolve `0` na hora, o `relogio_plausivel` roda nessa janela, vê 2017 e desiste — enquanto o filho acerta a hora 15 s depois, escondido. O `-g` que eu ia pedir **não existe** no busybox (`usage: ntpd [-dnqNw]`) | **aberto** — [`GIOCHI-SYSTEM#21`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/21), aberta em 03/12/2026. Medido no X55 (`main-6f77ed5`, imagem limpa): sem `-n`, `ntpd -q` devolve 0 e o relógio continua 2017; com `-n`, imprime `setting time to 2026-12-03 18:05:51 (offset +294396949s)` e acerta antes de sair. Segundo ponto, mais mole: em imagem limpa não há `/user/.giochi/relogio`, e se o `S40wifi` não associou a tempo o `sincronizar_ntp` sai por "sem rota default" e nada tenta de novo. **Do lado do app:** `aparelho.sh relogio --acertar` (relógio do PC) e `portmaster --lista` (baixa no PC) cobrem o caminho manual |
| 20 | System | `/sys/class/graphics/fb0/rotate` diz `0` com o console efetivamente girado em `3`: um cliente KMS (SDL, jogo, PortMaster) que leia esse arquivo desenha em retrato num painel que o usuário usa em paisagem. O painel é 720×1280 nativo — o 1280×720 é rotação de software e não existe no hardware | **aberto** — [`GIOCHI-SYSTEM#22`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/22), aberta em 03/12/2026 com a leitura do framebuffer cru (texto do console como tira vertical em `x 2..11 · y 1145..1279`) |
| 21 | Engine (`giochi-engine`) | a engine **detecta** a rotação e **não a aplica**: `platform/sdl.rs:229-238` loga *"the engine draws upright, so the picture will be turned"* e segue. Resultado medido no X55: launcher horizontal (certo) e **cobrinha, defender, tower, neon-drift verticais**. O log manda ver `docs/KMSDRM.md §9`, que **não existe** (o arquivo tem 6 seções, nenhuma sobre rotação), e os jogos vendorizam a engine **sem** a pasta `docs/` | **aberto** — [`GIOCHI-ENGINE#11`](https://github.com/xtrempkch-droid/GIOCHI-ENGINE/issues/11), aberta em 03/12/2026 com a tabela dos seis apps, a `rotation = 270` da device tree e o `rotation=1` do plano |
| 22 | Engine 3D (`giochi-engine-3d`) | `GlContext::create` exige `&giochi_engine::Window`, que **possui** a janela SDL (`into_parts` é `pub(crate)`) — um app que já entregou a janela ao `WindowCanvas` do SDL_Renderer não consegue criar o contexto 3D. O `Window::new_opengl` do próprio engine diz que renderer 2D + janela OPENGL cai no software em alguns drivers (ADR-037). Consequência: a coexistência que a #10 pede (3D no carrossel + HUD no pintor) não tem caminho | **aberto** — [`GIOCHI-ENGINE-3D#29`](https://github.com/xtrempkch-droid/GIOCHI-ENGINE-3D/issues/29), aberta em 13/12/2026; pede `create_from_sdl(&sdl2::video::Window)` ou `create_offscreen(w, h)` |
| 23 | System | a rotação por FBO do `libSDL2` patcheado falhava a GPU em **todo quadro apresentado** pelo `opengles2`: `panfrost: TRANSLATION_FAULT_1` a cada 2 quadros, a tela piscava e caía no X55 (`main-71fa755b`). Isolado com 30 linhas de SDL puro: `SDL_VIDEO_KMSDRM_ROTATE=0` → 0 falhas, `270`/padrão → +20; `software` → 0; `sdl2` 0.37 e 0.38 idênticos | **ATENDIDO** — [`GIOCHI-SYSTEM#24`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/24), fechada em 13/12/2026: a `libSDL2` foi substituída e o FBO de rotação saiu do caminho quente (o log deixou de imprimir `FBO de rotacao ativo`; a biblioteca nova traz até a mensagem de reserva `NAO foi possivel criar o FBO de rotacao`). **Medido no X55, mesmos comandos**: SDL puro 40 quadros **0** (antes +20), launcher 40 teclas em 2D e 3D **0** (antes +10 cada), e `dmesg \| grep -c 'panfrost.*Page fault'` desde o boot em **0** (antes 130–527). O X55 está em `auto` e desenha acelerado. O piso do contorno (`/user/.config/giochi/render`) fica como botão de pânico. **Não reenviar** |

Os pedidos **2**, **3** e **4** foram entregues pelo formulário do `issues/new`
já preenchido, aberto no navegador da máquina
(`node scripts/abrir-issue.mjs {2,3,4} --abrir`). O **6** não foi por formulário:
a equipe de sistema corrigiu no `giochi-ports` e a correção chegou na imagem —
o crédito e a medição estão no cabeçalho do pedido. O número entra nesta tabela
**só quando a issue existir**: anunciar "issue criada" sem ter criado é o §10
aplicado à conversa entre equipes.

O **7** foi criado por `gh issue create --body-file`, que é o caminho que não
depende de clique e não tem o problema do formulário:

```bash
node scripts/abrir-issue.mjs 7 --corpo            # confere o texto
gh issue create --repo xtrempkch-droid/GIOCHI-SYSTEM \
  --title "$(...)" --body-file corpo.md          # cria e devolve a URL
```

A diferença em relação ao `--abrir` não é preferência: o `gh` **devolve o número**
na própria saída, então não há janela entre "acho que criei" e "criei" — que é
onde nasceram as duplicatas do PortMaster. O corpo continua saindo do
`docs/issues-para-outros-repos.md`, verbatim.

**O número do documento não é o número da issue**, e essa confusão já é o
primeiro defeito da tabela: as issues **deste** repositório (#2–#5) são o pedido
de PortMaster, hoje respondido em [`docs/portmaster.md`](docs/portmaster.md), e
as dos repos vizinhos têm numeração própria. Use "pedido N do documento" para o
documento e `#N` só para o GitHub deste repositório.

**O pedido 2 corrige um pedido anterior meu**: `/etc/wpa_supplicant.conf`
**existe** na imagem (é o template do Buildroot) e a receita de provisionamento
de `docs/x55-bringup.md` o **trunca** com `>`, apagando `ctrl_interface` e
matando o `wpa_cli`. A correção é no caminho de provisionamento, preservando o
template.

Estado do mecanismo de issue, medido: o MCP do GitHub autentica, mas
`issue_write` renderiza um formulário e o agente não clica — e o formulário
**pode não aparecer**. Por isso o entregável é o corpo pronto + a URL do
`issues/new` (§1.1).

Completo: [`docs/historico/pendencias-e-canal.md`](docs/historico/pendencias-e-canal.md).
