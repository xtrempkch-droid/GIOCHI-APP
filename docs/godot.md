# Godot no aparelho: por que `runtime: godot` sai Incompatível

> Medido em 06/11/2026 no X55 (RK3566, glibc 2.38, kernel 6.12), com Godot
> **4.7.2-stable** oficial. Esta página existe porque o `forge` precisa
> justificar o veredito que dá — e porque a conclusão não é óbvia.

## A conclusão, em uma linha

**Nenhum build oficial do Godot tem driver de vídeo KMSDRM.** O aparelho não tem
X11 nem Wayland, então um app Godot exportado para aarch64 abre, tenta `X11` →
falha, tenta `Wayland` → falha, cai em `Headless` → **não desenha nada**.

Por isso `forge.json` com `runtime: "godot"` é classificado **Incompatível** em
qualquer perfil com `godot_runtime: false` (X55, X35H, X35S), e o caminho
recomendado é `runtime: "native"`.

## A medição

### 1. O aparelho desenha por DRM/GBM, não por servidor gráfico

```text
$ ssh root@<ip> 'ls /run/wayland* /tmp/.X11-unix; command -v Xorg weston sway'
(nenhum servidor grafico rodando)
Xorg: nao    weston: nao    sway: nao

libX11:            AUSENTE
libwayland-client: AUSENTE
libwayland-server: AUSENTE
libxkbcommon:      AUSENTE

libGLESv2: libGLESv2.so     ← presentes: é o que o KMSDRM usa
libEGL:    libEGL.so
libgbm:    libgbm.so
libdrm:    libdrm.so
```

É o mesmo caminho que o launcher usa via `SDL_VIDEODRIVER=kmsdrm`.

### 2. O motor não sabe desenhar assim

```text
$ strings Godot_v4.7.2-stable_linux.x86_64 | grep -oE 'DisplayServer[A-Za-z]+' | sort -u
DisplayServerEnums
DisplayServerHeadless
DisplayServerWayland
DisplayServerX

$ strings ... | grep -ic kmsdrm
0
```

E o template de exportação aarch64 é o mesmo binário com outro alvo:

```text
$ strings templates/linux_release.arm64 | grep -oE 'DisplayServer[A-Za-z]+'
DisplayServerHeadless  DisplayServerWayland  DisplayServerX
$ strings templates/linux_release.arm64 | grep -ic kmsdrm
0
```

**Não é falta de configuração** — é uma plataforma compilada fora do build.

## As três saídas possíveis

| Saída | O que custa | De quem é |
| --- | --- | --- |
| **`runtime: "native"`** (o que este repositório faz) | escrever/portar em Rust, C++ ou Python sobre SDL2 | do app |
| Recompilar o Godot com driver KMSDRM | horas de cross-compile de um motor inteiro; não é build oficial, então cada atualização repete o trabalho | caro, e recomeça a cada versão |
| X11 ou Wayland no rootfs | ~40 MB de imagem, mais um compositor para manter | **Giochi System** |

A escolha é `native` porque o launcher já provou que SDL2 + KMSDRM funciona nos
três aparelhos, e porque um binário nativo não pede nada à imagem além do que já
está lá. Trocar por Godot compilado sob medida só faria sentido se o número de
apps Godot crescer ao ponto de manter o motor valer a pena.

## Compat X11/Wayland (`GIOCHI_WITH_COMPAT=1`) — 26/12/2026

O `GIOCHI-SYSTEM` passou a oferecer um **fragmento opt-in** que põe `cage`
(compositor Wayland) + Xwayland + Mesa GLX + bibliotecas X11 na imagem. Com
uma imagem construída com `GIOCHI_WITH_COMPAT=1`, um jogo Godot/desktop arm64
que pede X11/Wayland deixa de morrer em `cannot open display` e roda via
Xwayland.

O caminho é por um wrapper do sistema, `/usr/bin/giochi-compat` — que existe
em **toda** imagem (fora do fragmento, ele explica que falta cage e sai 2).
Ele lê o `DT_NEEDED` do ELF do jogo (`giochi-elf-needs`) e decide:

| `DT_NEEDED` | O que faz |
| --- | --- |
| `libX11` / `libxcb` / `libGL` / `libwayland-client` | sobe `cage` + Xwayland e roda o jogo dentro |
| `libSDL2` / `libSDL3` | executa direto no KMSDRM (o SDL2 do aparelho só tem KMSDRM) |
| nenhum dos acima (nativo, script) | executa direto |

No empacotador: um `.giochi` `arch: "aarch64"` cujo `entrypoint` é um ELF
ganha `bin/iniciar.sh` (modo `0755`) e o `entrypoint` do `metadata.json` **do
pacote** passa a apontar para ele; o script chama
`/usr/bin/giochi-compat -- "$(dirname "$0")/<binário>" "$@"`. O `metadata.json`
do repositório continua apontando o binário real.

**O que NÃO mudou:**

- o wrapper **não substitui o launcher**: a interface continua no launcher
  (SDL2 + KMSDRM), e o `giochi-compat` só envolve o jogo que o launcher lança;
- `metadata.schema.json` **não mudou**: `entrypoint` continua casando `^bin/`
  (`bin/iniciar.sh`);
- o launcher **não mudou**: ele já executa entrypoint de shell
  (`dir/entrypoint`, `cwd = dir`, shebang honrado pelo `Command::new`);
- a imagem **sem** `GIOCHI_WITH_COMPAT=1` continua sem X11/Wayland — para ela o
  `giochi-compat` sai 2 com a causa, e um jogo de SDL2/nativo continua rodando
  direto;
- o veredito do `forge` para `runtime: "godot"` continua o do perfil
  (`godot_runtime: false` → **Incompatível**): o compat é caminho opt-in de
  imagem, não uma promessa de que todo build Godot roda.

Detalhe do formato e das regras do `.giochi` em [pacote.md](pacote.md). Pedido:
[`GIOCHI-APP#15`](https://github.com/xtrempkch-droid/GIOCHI-APP/issues/15);
adotado no commit
[`d7025e8`](https://github.com/xtrempkch-droid/GIOCHI-APP/commit/d7025e826bdd42277a1da278a8491a5fbf855c81).
Lado do sistema: `docs/compat-x11-wayland.md` do `GIOCHI-SYSTEM`.

**Medido no X55 em 27/12/2026** (imagem `main-d78628bf`, *sem* o fragmento):
o `giochi-compat` recebeu o `satryn.arm64` real e decidiu
`visual=1 — X11 (libX11.so.6 libGL.so.1)`; sem `cage` na imagem, saiu **2** com
a linha de reconstrução. Um ELF SDL2 empacotado com `bin/iniciar.sh` foi
lançado pelo launcher, caiu no `exec` direto e desenhou (0 falhas de GPU).
Passo a passo em [pacote.md](pacote.md), seção *Compat X11/Wayland*.

**Atualização de 29/12/2026:** a equipe do Giochi System ligou
`GIOCHI_WITH_COMPAT=1` no CI dos handhelds (além dos testes de fragmento, o
build completo passou a incluir cage + Xwayland + GLX + libs X11).

**Medido no X55 em 30/12/2026** (imagem 0.1.7.1, `main-9a78acd`, **com** o
fragmento): o `satryn.arm64` rodou sob o `cage` + Xwayland via `giochi-compat`
— o cage abriu o DRM, o Xwayland subiu, o Godot iniciou com
`--video-driver GLES2` (`OpenGL ES 2.0 Renderer: softpipe`, `JoypadLinux: udev
enabled`), desenhou em tela cheia (captura do scanout), animou e respondeu ao
controle injetado (10,78 % → 27,25 % → 11,16 % de pixels mudados), com **0**
falhas de página do panfrost. Duas ressalvas: o `satryn` precisa de
`--video-driver GLES2` porque o Mesa 24.0.9 não expõe GL 3.3 Core, e o
Xwayland desta imagem caiu para software (`Failed to initialize glamor`) —
desempenho sob GLX acelerado não foi medido. Detalhe em
[pacote.md](pacote.md), seção *Compat X11/Wayland*.

## O que isso significa para o `forge`

| `godot_runtime` no perfil | veredito para `runtime: "godot"` |
| --- | --- |
| `false` (medido que não tem) | **Incompatível**, com o motivo escrito |
| `true` (medido que tem) | segue a checagem de versão |
| `None` (não medido) | **não reprova** — não medir não é reprovar |

Os perfis genéricos (`rk3326-1gb`, `rk3326-2gb`, `rk3566-2gb`) declaram `None`
de propósito: o número do chip não prova nada sobre o motor. Ver
[forge.md](./forge.md) e [AGENTS.md](../AGENTS.md) §9.
