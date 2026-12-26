# Giochi Launcher

Interface do console. **Reescrito em Rust**, a partir de um protótipo HTML.

- **Runtime:** `native` (Rust + SDL2)
- **Distribuição:** `image` — vai dentro da imagem assinada
- **Licença:** `Proprietary`
- **Entrypoint:** `bin/giochi-launcher`

## Stack

**SDL2 + renderer próprio** (decidido em 02/11/2026).

| Alternativa | Por que não |
| --- | --- |
| egui | desenho custom (gradiente, glow) fica limitado |
| Slint | DSL própria e runtime grande para 1 GB de RAM |
| **SDL2** | já está no Buildroot; backend KMSDRM dispensa compositor; controle total do desenho |

O custo é desenhar a UI, mas o layout é simples — cartões, gradientes, texto — e
não justifica carregar um toolkit.

## Estrutura

```text
launcher/
├── Cargo.toml                  # workspace
├── prototipo/
│   └── launcher.html           # protótipo corrigido — abre no navegador
└── crates/
    ├── core/                   # núcleo puro: sem pixel, janela ou GPU
    │   └── src/
    │       ├── cmd.rs          # comandos como enum
    │       ├── state.rs        # estado completo
    │       ├── focus.rs        # zonas e navegação espacial
    │       ├── reduce.rs       # estado + comando → estado
    │       ├── idioma.rs       # os 10 idiomas: tabela de textos e nomes
    │       ├── tema.rs         # temas registrados (um hoje) e o ciclo
    │       ├── gamepad.rs      # controle → comandos
    │       └── viewport.rs     # escala e área segura
    └── ui-sdl/                 # SDL2 + renderer próprio
        └── src/
            ├── main.rs         # janela, laço, controle
            ├── app.rs          # eventos → comandos → desenho
            ├── atualizacao.rs  # esqueleto comentado da atualização pelo launcher
            ├── theme.rs        # paleta por tema e métricas
            ├── draw.rs         # primitivas: retângulo, gradiente, círculo, texto
            ├── icons.rs        # ícones vetoriais (dados, não PNG)
            ├── views.rs        # telas + áreas tocáveis
            ├── backlight.rs    # brilho do painel: dormir, acordar, persistir
            ├── display.rs      # orientação declarada pelo sistema
            ├── historico.rs    # últimos abertos/mais jogados em /user/.config/giochi/played
            ├── log.rs          # log persistente em /user/.giochi/launcher.log
            ├── power.rs        # botão de energia: toque dorme, segurar abre menu
            ├── preferencias.rs # idioma, tema, carrossel, driver e modo USB em /user/.config/giochi
            ├── portmaster.rs   # /user/ports → cartões na aba Apps
            ├── emuladores.rs   # /user/retroarch + /user/ppsspp → cartões com ícone
            ├── gpu.rs          # driver de GPU: panfrost × libmali (marcador + S16mali)
            ├── system.rs       # poweroff/reboot de verdade, e diagnóstico
            ├── usb.rs          # modo USB: giochi-usb/giochi-usbnet + sysfs
            └── volume.rs       # teclas de volume → mixer ALSA, com repetição
```

## Decisões de desenho

**Ícones da interface são vetoriais.** Cada ícone de UI (abas, volume, play)
é uma lista de linhas, polilinhas e círculos no espaço 24×24, igual ao SVG do
protótipo. O `capa.png` 320×320 do pacote é a exceção: quando existe, é
desenhado no carrossel da Home (2D e 3D), nos ladrilhos da Biblioteca, como
ícone da aba Apps e no detalhe, via `libSDL2_image` (feature `imagem`). Sem
`capa.png`, cai na arte gerada/monograma de antes.

**Emuladores instalados viram cartões com ícone.** RetroArch, PPSSPP e os cores
instalados pelo PC em `/user/retroarch` e `/user/ppsspp` (incluindo Dreamcast,
ScummVM, PS2 e 3DS) ganham um cartão em `/user/apps/<id>/` com `capa.png`
320×320 embutido no binário (desenhado por
`scripts/gerar-capas-emuladores.mjs`), script que cuida de rotação e controle, e
marca `.giochi-emulador`. O texto de uso pronto para a ajuda do Giochi OS está
em [`docs/tutorial-emuladores.md`](../../../docs/tutorial-emuladores.md).

**Sem shader para gradiente.** `SDL_Renderer` não tem gradiente; ele é
aproximado por faixas de 4 px. Com 4 px a diferença é invisível e o custo é
~80 chamadas por cartão.

**Escala pelo SDL, não à mão.** `set_logical_size(1280, 720)` faz o letterbox.
O protótipo calculava à mão e cortava 106 px de cada lado em 640×480.

**Toque escolhe alvo direto.** Cada elemento interativo registra seu retângulo
durante o desenho; o toque consulta essa lista. Quem desenha sabe onde o
elemento está, então é quem registra — separar os dois garante que fiquem
dessincronizados.

## Home, driver de vídeo, modo USB e log

O carrossel da Home mostra até cinco jogos — os últimos abertos ou os mais
jogados, escolhido em **Config › Aparência › Carrossel** — com o histórico em
`/user/.config/giochi/played`. **Config › Sistema › Driver de vídeo** alterna
`Panfrost` ↔ `libmali (experimental)` e grava
`/user/.config/giochi/video_driver`. O driver é escolhido no build do Giochi
System (imagem padrão Mesa/panfrost; `GIOCHI_WITH_LIBMALI=1` instala o blob da
ARM, o `mali_kbase` e o marcador `/etc/giochi/gpu-libmali`, e os dois não
convivem no mesmo kernel): `gpu.rs` detecta a imagem, chama
`/etc/init.d/S16mali start` se `/dev/mali0` faltar e recusa com toast o driver
que a imagem não tem; quando a troca é o driver da imagem (ou no PC sem GPU
detectada), a preferência é gravada e o popup avisa que é preciso reiniciar. O `render` de
`/user/.config/giochi/render` continua sendo o backend do SDL (botão de pânico
por `--render`/`GIOCHI_RENDER`/`GIOCHI_GLES`), separado desta linha. O launcher
grava log em `/user/.giochi/launcher.log` (rotação em 64 KiB; `GIOCHI_LOG`
sobrepõe no PC), que `aparelho.sh log` mostra junto com o `init.log` do
supervisor. Medido no X55 em 24/12/2026 (ver `docs/carrossel-driver-log.md`
§5): Home sem duplicata com 4 jogos, driver gravado/reledo do cartão, histórico
de lançamento e revisão de catálogo que não reinicia o launcher. Detalhes:
[`docs/carrossel-driver-log.md`](../../../docs/carrossel-driver-log.md).

**Config › Sistema › Modo USB** cicla `Device (RNDIS)` ↔ `Device (ECM)` ↔
`Host` ↔ `Armazenamento em massa` ↔ `Desligado` chamando `giochi-usb` e
`giochi-usbnet` do Giochi System (`usb.rs`), com preferência em
`/user/.config/giochi/usb_mode` (o `Armazenamento` não persiste e pausa o log
antes de desmontar `/user`). Em falha o estado volta ao modo real e aparece o
toast de erro; no X55, `Host` é recusado porque o aparelho não tem
`usb-role-switch`. A linha de **atualização pelo launcher** está só como
esqueleto comentado (`atualizacao.rs` + comentários em `views/telas.rs`,
`reduce/navegacao.rs` e `reduce/confirmar.rs`), desligada de propósito. Detalhes:
[`docs/usb-e-atualizacao.md`](../../../docs/usb-e-atualizacao.md).

## Idiomas e tema

Dez idiomas (os mesmos do site), com **inglês** como padrão: a escolha acontece
na primeira abertura e depois em **Config › Aparência**, onde o tema também se
troca. `--idioma <código>` abre em outro idioma sem gravar nada, e `--fontes`
mostra a cadeia de fontes resolvida para a escrita escolhida.

O texto sai de uma tabela em `core/src/idioma.rs` — uma linha por chave, dez
colunas — e o desenho pede a chave (`views::t`). A escolha de fonte é **por
string**, porque uma fonte não cobre as quatro escritas da lista.

Detalhes, limites declarados (shaping árabe, teclado de senha) e como acrescentar
um tema: [`docs/idiomas.md`](../../../docs/idiomas.md).

## Rodar

```bash
# PC (x86-64), resolve o SDL2 inclusive sem root:
bash scripts/compilar-launcher.sh

# Aparelho (aarch64), cross-compile + instala em /opt/giochi/apps/launcher/bin:
bash scripts/aparelho.sh instalar
```

`aparelho.sh instalar` acha o aparelho na rede (o IP muda a cada boot), delega o
cross-compile e confere o sha256 do que ficou instalado. Detalhes e armadilhas em
[docs/compilar-launcher.md](../../../docs/compilar-launcher.md).
Se o SDL2 já está instalado no sistema:

```bash
cd app/device/launcher
cargo run                     # janela 1280x720
cargo run -- --fullscreen     # tela cheia
cargo run -- --font caminho/para/fonte.ttf
bash scripts/compilar-launcher.sh --testes   # 460 testes, sem tela e sem placa
```

Fonte: **DejaVu Sans**. O código procura nesta ordem:

1. `assets/fonts/DejaVuSans.ttf` — junto do app, vai para o aparelho
2. `/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf` (Debian/Ubuntu)
3. `/usr/share/fonts/TTF/DejaVuSans.ttf` (Arch)
4. `app/device/launcher/assets/fonts/DejaVuSans.ttf` (rodando da raiz)

Ou `--font /caminho/DejaVuSans.ttf`.

**O arquivo não foi incluído no repositório** — copie `DejaVuSans.ttf` para
`assets/fonts/`. Detalhes e licença em
[assets/fonts/README.md](assets/fonts/README.md).

Sem a fonte, o desenho continua e o texto é omitido, com aviso no console.

> DejaVu é mais larga que Inter/Segoe. Se algum rótulo estourar — o rodapé é o
> candidato — reduza `F_TINY`/`F_SMALL` em `theme.rs`.

No aparelho: `GIOCHI_GLES=1` seleciona o backend `opengles2`. No desktop, deixe
vazio.

## O que está verificado e o que não está

Verificado em 03/11/2026, no PC (x86-64) **e no aparelho** (aarch64, Buildroot
2024.02, SDL2 2.28.5, painel DSI 720×1280):

| Item | Estado |
| --- | --- |
| `prototipo/launcher.html` | funciona — HTML puro, abre no navegador |
| `crates/core` — 64 testes | **passam** |
| `crates/ui-sdl` — 57 testes | **passam** |
| `cargo build --workspace` | **sem erro e sem aviso**, com e sem a feature `texto` |
| x86-64 | **roda** — Home desenhada e gravada em BMP |
| **aarch64** | **roda no aparelho** — `KMSDRM` real, frame capturado |
| Rotação para painel retrato | **funciona** — 0 % de letterbox, 99,9 % igual à referência x86 |
| Mapa de botões do aparelho | **parseia 13/13** (antes 1/13, por causa de comentário na linha) |
| Cobertura das capacidades do kernel | **20/20** códigos declarados têm entrada no app |
| Despertar por botão | **corrigido** — qualquer entrada acorda e é consumida |
| Backlight ao dormir | **apaga e restaura** — verificado no painel (833 → 0 → 833) |
| Brilho do painel | **controlado e persistido** — 333/1166/833 em 20/70/50 % |
| Orientação do painel | **lida do sistema** (`fbcon/rotate`), sem nome de aparelho no código |
| Botão de energia físico | **funciona** — toque dorme, segurar 1 s abre o menu |
| Teclas de volume | **funcionam** — passo de 5 %, repetição ao segurar, mixer real |
| Desligar / reiniciar | **desliga de verdade** — `poweroff` cortou a energia no teste |
| Volume no mixer ALSA | **confirmado por `alsactl`** — 70→100 % virou 255/255 |
| Entrada por evdev no aparelho | **exercitada** — power, volume e os 13 botões mapeados |
| Texto no aparelho | **não** — falta `libSDL2_ttf`; ver [docs/dependencias-aparelho.md](../../../docs/dependencias-aparelho.md) |
| Analógico | **não lido** — calibração parseada, eixos sem `absinfo` |

As três suposições de API do `sdl2` 0.37 anotadas como risco foram resolvidas:

1. `load_font` devolver `Font<'static, 'static>` — **procede**; o caminho vai para
   `Box::leak` para satisfazer o tempo de vida.
2. `GameControllerSubsystem::open` — **não é usado**: a entrada é por evdev.
3. `Canvas::window_to_logical` — **não existe** na 0.37. A conversão foi refeita
   em `Painter::window_to_logical`, com a mesma matemática do
   `SDL_RenderWindowToLogical`.

Falta validar: backend GLES2 (o testado foi o renderer software sobre KMSDRM),
leitura dos eixos analógicos e o desempenho no RK3326.

Para exercitar no aparelho sem passar pela UI:

```bash
bash scripts/aparelho.sh subir
bash scripts/aparelho.sh verificar          # processo + DRM + frame comparado
bash scripts/aparelho.sh input 20           # o que o kernel entrega
bash scripts/aparelho.sh capacidades        # o que o kernel promete
```

O guia das ferramentas está em [docs/ferramentas.md](../../../docs/ferramentas.md).

## Relação com o protótipo

O HTML e o Rust usam a **mesma** arquitetura: mesmos nomes de comando, reducer
puro, foco `(zona, índice)`, overlays separados da aba. O port é mecânico, não
reinterpretação. O diagnóstico dos defeitos do mockup original está em
[docs/diagnostico-prototipo.md](../../../docs/diagnostico-prototipo.md).

## O que falta

- **Texto no aparelho** — depende de `SDL2_ttf` + freetype + uma fonte na imagem
  ([docs/dependencias-aparelho.md](../../../docs/dependencias-aparelho.md)).
- **Backend GLES2** e medição de FPS no RK3326.
- **Fonte TTF** dentro do pacote (`assets/fonts/DejaVuSans.ttf`).
- **Leitura real** de bateria, temperatura e apps instalados; hoje a UI mostra
  `—` onde não há sensor.
- **Lançar apps de verdade** — o código registra a intenção e mostra aviso.
- **Empacotar** para `bin/` no alvo aarch64.
