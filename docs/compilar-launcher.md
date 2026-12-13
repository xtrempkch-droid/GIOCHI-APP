# Compilar o launcher

O launcher é a única parte deste repositório que precisa de toolchain: `node` para
o resto, `cargo` + SDL2 para ele.

```bash
bash scripts/compilar-launcher.sh          # cargo build --workspace
bash scripts/compilar-launcher.sh --release
```

O script resolve o SDL2 e, no fim, imprime as duas linhas de ambiente que faltam:
`LD_LIBRARY_PATH` para rodar e `--dump-frame` para conferir o desenho sem tela.

## O que o `cargo` encontra sozinho e o que não encontra

| Camada | Precisa de | Erro se faltar |
| --- | --- | --- |
| `crates/core` | nada | — |
| `crates/ui-sdl` — compilação | nada além do crate | — |
| `crates/ui-sdl` — **link** | `libSDL2.so`, `libSDL2_ttf.so` | `rust-lld: unable to find library -lSDL2` |

O `rustc` compila os dois crates sem SDL instalado; quem falha é o **link**. É uma
distinção que engana: a mensagem parece erro de código, mas é falta de biblioteca.

## Sem root

Em máquina onde não se pode instalar pacote, o script extrai os `.deb` num prefixo
local e aponta as variáveis para lá:

```text
~/.cache/giochi-sdl2/root/            # GIOCHI_SDL2_PREFIX
└── usr/lib/x86_64-linux-gnu/
    ├── libSDL2.so -> libSDL2-2.0.so.0
    ├── libSDL2-2.0.so.0 -> /usr/lib/x86_64-linux-gnu/libSDL2-2.0.so.0
    ├── libSDL2_ttf.so -> libSDL2_ttf-2.0.so.0.2400.0
    └── pkgconfig/{sdl2,SDL2_ttf}.pc
```

Três armadilhas que custaram tempo:

1. **`libSDL2.so` fica pendurado.** Ele aponta para `libSDL2-2.0.so.0`, que vem do
   pacote de *runtime*, não do `-dev`. Pendurado, o linker ignora o symlink e cai
   no `libSDL2.a` — aí falha com dezenas de símbolos do PulseAudio. O script
   aponta o link para a biblioteca do sistema.
2. **`pkg-config --exists sdl2 SDL2_ttf` mente.** O `SDL2_ttf.pc` declara
   `harfbuzz` e `freetype2` em `Requires.private`, e o pkg-config valida isso
   mesmo com link dinâmico. Use `--modversion`, que é o que o `sdl2-sys` faz.
3. **`LD_LIBRARY_PATH` na hora de rodar.** Linkar certo não basta: o carregador
   precisa achar `libSDL2_ttf.so.0` se ela não estiver no sistema.

## Fonte

O TTF não está no repositório (é arte de terceiro, e o `.gitignore` não o traz).
O launcher procura, nesta ordem:

```text
assets/fonts/DejaVuSans.ttf
/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf
/usr/share/fonts/TTF/DejaVuSans.ttf
app/device/launcher/assets/fonts/DejaVuSans.ttf
```

`--font <arquivo>` força outro caminho. Sem fonte, o launcher **roda e desenha**,
só não escreve texto — aviso único no console.

## Conferir o desenho sem tela

```bash
SDL_VIDEODRIVER=dummy SDL_RENDER_DRIVER=software \
  ./target/debug/giochi-launcher --dump-frame /tmp/frame.bmp
```

`--dump-frame` desenha a Home, grava um BMP de 1280×720 e sai com código 0. Foi
assim que a UI foi verificada pela primeira vez: sem aparelho, sem X, sem
screenshot. Um BMP de verdade tem centenas de cores distintas; um quadro em branco
ou preto é sinal de que algo parou antes do primeiro `render`.

## aarch64 — o aparelho

```bash
bash scripts/compilar-launcher-arm64.sh                        # compila
bash scripts/compilar-launcher-arm64.sh --instalar root@<ip>   # e instala
```

O script põe o binário em `app/device/launcher/bin/giochi-launcher` (que é o
`entrypoint` do `metadata.json`) e, com `--instalar`, em
`/opt/giochi/apps/launcher/bin/` no aparelho — o caminho que o `giochi-init`
espera para reiniciar o launcher quando um jogo termina.

### As quatro armadilhas do cross-compile

Nenhuma delas dá erro de código: todas falham no **link** ou no **runtime**.

| Sintoma | Causa | Solução |
| --- | --- | --- |
| `unable to find library -lgcc_s` | o sysroot do Ubuntu não traz `libgcc_s` | copiar do aparelho |
| `cannot find entry symbol _start` | `rust-lld` não é driver cc: não adiciona `crt1.o` | wrapper injeta `Scrt1.o`/`crti.o`/`crtn.o` |
| binário compila e dá **segfault imediato** | falta `PT_INTERP`: sem `--dynamic-linker` o kernel não sabe quem carregar | wrapper passa `--dynamic-linker /lib/ld-linux-aarch64.so.1` |
| `undefined reference: strlcat@GLIBC_2.38` | `libSDL2` e `libc` do aparelho são glibc **2.38**; o sysroot do Ubuntu é 2.35 | copiar `libc.so.6`/`libm.so.6` **do aparelho** |

O ponto do meio é o mais enganoso: `file` diz "ELF aarch64 válido" e o binário
simplesmente morre sem mensagem. Conferir com:

```bash
readelf -l app/device/launcher/bin/giochi-launcher | grep INTERP
```

Tem que aparecer `INTERP` com `/lib/ld-linux-aarch64.so.1`.

### Por que copiar as libs do aparelho

Parece errado linkar contra a biblioteca do alvo, mas é o que garante
compatibilidade: o aparelho é o **único** alvo que importa, e o glibc dele é
mais novo que o do sysroot do Ubuntu. Linkar contra 2.35 quando o `libSDL2`
instalado foi construído contra 2.38 produz símbolos que não resolvem.

O sysroot do Ubuntu continua sendo usado para os `crt*.o` e os stubs de libc
genéricos — só `libc.so.6`, `libm.so.6` e `libSDL2` vêm do aparelho.

## Sem SDL2_ttf: a feature `texto`

O aparelho **não tem** `libSDL2_ttf`, então o build para ele é:

```bash
cargo build -p giochi-launcher --no-default-features
```

Sem a feature `texto`, tudo é desenhado menos os glifos. O detalhamento do que
pedir ao Giochi System está em
[dependencias-aparelho.md](dependencias-aparelho.md).

**E o mixer ALSA?** Não tem feature e não entra no link: `volume.rs` resolve
`libasound.so.2` com `dlopen` e, se não achar, o volume mostra `—`. O mesmo
binário serve no R35S (sem a biblioteca) e no X55 (com). A primeira tentativa foi
uma feature `som` — resolvia o R35S e tirava o mixer do X55, que é a definição de
solução que não serve.

## `sdl2` 0.38 — o piso é SDL 2.0.18

O crate `sdl2` subiu de 0.37 para **0.38** em 13/12/2026 para o carrossel 3D
usar `SDL_RenderGeometry` (dois triângulos com cor por vértice). A chamada
existe no SDL **2.0.18** e o aparelho tem **2.30.12**; numa imagem mais antiga
que isso o desenho do carrossel não aparece — o resto da interface não usa a
função. Nenhuma outra API mudou no que o launcher usa: o bump compilou sem
uma linha de ajuste.

## Rotação para painel retrato

O painel do aparelho é **720×1280 (retrato)** e a UI é projetada em **1280×720**.
Sem girar, o resultado é a interface deitada dentro de tarjas pretas — medido: o
centro da tela saía `[0,0,0]`, ~40 % da área era letterbox.

O sentido importa e errar não dá erro: os dois sentidos diferem em **exatamente
180°**, então o sentido errado entrega a interface **de cabeça para baixo** — que
foi exatamente o sintoma observado no primeiro teste no X55.

A ordem de precedência é:

1. `GIOCHI_ROTATE` (`0`, `90`, `270`/`ccw`)
2. `/user/.config/giochi/rotation` com o mesmo valor
3. `/sys/class/graphics/fbcon/rotate` — a declaração do sistema
4. `/proc/cmdline` (`fbcon=rotate:N`), só quando o sysfs diz `0`
5. automático: output retrato → anti-horário no X55

> **A partir da imagem `main-1263fc60` (06/12/2026) o passo final é uma
> guarda:** o `libSDL2` do sistema gira o quadro sozinho e entrega uma janela
> lógica de 1280×720, então 90/270 só se aplicam se a janela veio **retrato**
> (`display::rotacao_aplicavel`). No aparelho novo o launcher loga
> `rotação: None (fonte: toolkit …)` e desenha certo; forçar o giro ali daria
> 180° fora. Ver [integracao.md](integracao.md) §2.8b.

O arquivo existe porque o `giochi-init` inicia o launcher **sem** variáveis de
ambiente: sem ele, trocar o sentido exigiria recompilar. Fica junto do brilho
salvo, que o init já usa.

```sh
echo 270 > /user/.config/giochi/rotation   # anti-horário (correto no X55)
echo 90  > /user/.config/giochi/rotation   # horário
echo 0   > /user/.config/giochi/rotation   # sem rotação
```

>`echo 270` numa imagem **com** o patch do toolkit é inerte: a janela já vem
>paisagem e a guarda descarta o valor. É o que se espera — o arquivo descreve o
>painel, e o painel continua 270.

**O arquivo é relido com o launcher aberto**, uma vez por segundo. Não precisa
reabrir: escrever o valor gira a tela na hora e o console registra
`rotação alterada em tempo real: Ccw90`. É assim que se confere o sentido no
aparelho — os dois diferem 180°, então quem olha sabe em um segundo. Só a
variável `GIOCHI_ROTATE` exige reiniciar, porque é lida na abertura. Valor que a
guarda descarta é anunciado **uma vez** (`rotação: … ignorada — a janela já veio
paisagem`), não a cada segundo.

Para exercitar o caminho girado numa máquina de desenvolvimento (e no CI), use
um tamanho **retrato**: `--tamanho 720x1280` com `GIOCHI_ROTATE=270`. Com um
tamanho paisagem o pedido seria inerte, e o `verificar-telas.mjs` recusa a
combinação em vez de medir o vazio.

Implementação: as primitivas recebem coordenadas de projeto e são mapeadas em
`map_rect` / `map_point`. Cada função pública mapeia **uma vez** e delega para uma
versão `*_dev` que opera em espaço de dispositivo — sem essa separação,
`stroke_round_rect` chamaria `fill_rect` e as coordenadas seriam giradas duas
vezes. O toque faz o caminho inverso (`unmap_point`).

Resultado no aparelho, verificado por contagem de pixels no frame capturado:

| Métrica | Sem rotação | Horário (errado) | Anti-horário (correto) |
| --- | --- | --- | --- |
| pixels pretos puros (letterbox) | ~40 % | 0 % | **0 %** |
| barra do topo na borda esperada | — | colunas 664..719 | **colunas 0..55** |
| comparação com a referência x86 | — | falha | **99,9 % igual** |

A comparação final é a que vale: o frame do aparelho foi des-rotacionado com o
inverso do anti-horário e comparado pixel a pixel com o render de 1280×720 do
PC. 99,9 % de acerto com tolerância 12 confirma que o layout está na orientação
certa, e não apenas "girou alguma coisa".
