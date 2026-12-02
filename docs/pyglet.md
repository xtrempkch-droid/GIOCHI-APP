# pyglet e arcade — medido no console, não estimado

> Medido no X55 em 01/12/2026, imagem `main-6831a69`. O `GIOCHI-SYSTEM` já tem
> uma avaliação longa (`docs/evaluacao-pyglet-arcade.md`, 494 linhas) feita por
> **leitura de código**. Esta página é a medição no aparelho, e corrige um item
> do custo estimado lá.

## 0. Em uma tela

| Pergunta | Resposta medida |
| --- | --- |
| `import pyglet` funciona no console? | **sim** — pyglet 2.1.19 é Python puro; o `python3` 3.12.9 já está na imagem |
| dá para criar janela? | **não** — `ImportError: Library "GL" not found` |
| o modo `headless` escapa? | **não** — falha no mesmo ponto, antes de qualquer EGL |
| o pyglet tem backend KMSDRM? | **não** — 2.1.19 traz `xlib`, `cocoa`, `win32`, `headless` (offscreen) |
| e o arcade? | herda tudo, e ainda pede `GL_EXT_geometry_shader`, que o panfrost não expõe |
| o `pygame` (SDL2) sofre disso? | **não** — SDL2 tem KMSDRM e está na imagem |
| o launcher roda entrypoint Python? | **sim** — medido, `python no console ok`, código 0 |

## 1. O que roda, e o que não roda

```console
$ ssh root@10.55.0.2 'python3 -c "import pyglet; print(pyglet.version)"'
2.1.19

$ ssh root@10.55.0.2 'python3 -c "import pyglet; pyglet.window.Window(640,480)"'
  File "/user/tmp-pyg/pyglet/gl/lib_glx.py", line 12, in <module>
    gl_lib = pyglet.lib.load_library('GL')
ImportError: Library "GL" not found.
```

O `python3` existe porque a imagem foi construída com `GIOCHI_WITH_PORTMASTER=1`
(§7.2 do `portmaster.md`). **Numa imagem sem esse fragmento, nem o `import`
funciona** — é a primeira das duas falhas abaixo.

E um app com entrypoint Python é lançado normalmente pelo launcher:

```console
$ --lancar: pedido de lançamento para teste-py
sistema: iniciando teste-py (/user/apps/teste-py/bin/teste-py)
python no console ok
sistema: teste-py terminou (código 0)
```

Ou seja: **o launcher não é o obstáculo.** Ele executa o que o pacote declara.

## 2. A correção de custo: faltam *duas* peças, não uma

`GIOCHI-SYSTEM/docs/evaluacao-pyglet-arcade.md` §7(c) estima **200–400 linhas**
num `pyglet/display/kmsdrm.py`, porque "o pyglet já tem tudo de que precisa,
menos a última milha" (`pyglet/libs/egl/` e `headless.py`).

Medido agora, no pyglet **2.1.19** (a versão de hoje, não o `3.0.dev11` que a
avaliação considerou), a última milha são **duas**:

| Peça | Onde | Existe? |
| --- | --- | --- |
| backend de **display/canvas** em KMSDRM | `pyglet/display/kmsdrm.py` (novo) | não — e é a peça que a avaliação já previu |
| caminho de link das **funções GL** por EGL | `pyglet/gl/lib_egl.py` (novo) + ramo em `pyglet/gl/lib.py` | **não existe**, e não estava contabilizado |

Porque a segunda peça é necessária:

```python
# pyglet/gl/lib.py, linhas 94-102 — escolha em tempo de import, por plataforma
if pyglet.compat_platform in ('win32', 'cygwin'):
    from pyglet.gl.lib_wgl import link_GL, link_WGL
elif pyglet.compat_platform == 'darwin':
    from pyglet.gl.lib_agl import link_AGL, link_GL
else:
    from pyglet.gl.lib_glx import link_GL, link_GLX      # ← Linux, sempre
```

- não há ramo para EGL: no Linux, `link_GL` vem de `lib_glx.py`, que é quem faz
  `load_library('GL')`;
- `pyglet/gl/lib_egl.py` **não existe** — o único `lib_egl.py` da árvore está em
  `pyglet/libs/egl/` (bindings EGL, não linker de GL);
- a decisão é **nível de módulo**, sem hook: nem `pyglet.options["headless"] =
  True` a evita (medido — falha igual).

Consequência prática: um backend de janela sozinho **não** faz o pyglet subir no
console. Quem for fazer o trabalho precisa acrescentar o linker EGL e um jeito de
escolhê-lo (variável de ambiente, `pyglet.options`, ou fork). É mais que
200–400 linhas, e o fork é o caminho mais provável — o upstream recusa backend
que não tenha como ser testado na CI deles.

## 3. As duas falhas, e só uma tem conserto aqui

| Falha | Sintoma no console | Tem saída? |
| --- | --- | --- |
| falta `python3` | `env: python3: not found` | **sim** — `GIOCHI_WITH_PORTMASTER=1` na build |
| falta backend de janela | `ImportError: Library "GL" not found` | **não hoje** — as duas peças acima |

Juntar as duas em "é Python, não roda" manda procurar o problema errado: a
primeira é build, a segunda é upstream.

## 4. O que este repositório faz com isso

O importador do painel **reconhece a árvore Python** e separa as duas falhas:

```text
jogo Python com `pyglet`: essa biblioteca não tem backend de janela em KMS/DRM
(só X11, Wayland ou offscreen), e o console não tem servidor gráfico — medido no
aparelho: `ImportError: Library "GL" not found`. Vai instalar e não abrir
```

E **não** acusa `pygame`: ele é SDL2, que tem KMSDRM na imagem. Dizer "não abre"
para um jogo `pygame` seria mentira com aparência de diagnóstico.

O pacote é gerado do mesmo jeito — a tela avisa em vermelho, não recusa. É a
mesma escolha do Electron (§7 do `retroarch.md`): o usuário pode querer guardar,
mas ninguém descobre com a tela preta.

## 5. O que faria o pyglet rodar, em ordem de custo

| # | Caminho | Custo | Serve para |
| --- | --- | --- | --- |
| a | **não usar pyglet**: `pygame`/`PySDL2` (SDL2 + KMSDRM já na imagem) | **zero** | jogos Python de verdade, hoje |
| b | X server na imagem | alto e **proibido por teste** (`BR2_PACKAGE_XORG7` reprova o build) | pyglet e arcade de uma vez |
| c | backend KMSDRM **+ linker EGL** no pyglet | 400–800 linhas + manutenção contra upstream | a biblioteca de alto nível |

A ordem não mudou com a medição; o que mudou é o número de (c) — e a certeza de
que (a) é o único caminho que entrega jogo Python **hoje**.

## 6. Como reconferir

```console
$ ssh root@10.55.0.2 'python3 -c "import pyglet; print(pyglet.version)"'
2.1.19
$ ssh root@10.55.0.2 'python3 -c "import pyglet; pyglet.window.Window(640,480)"'
ImportError: Library "GL" not found.
$ ssh root@10.55.0.2 'ls /usr/lib/libGL* /usr/lib/libGLESv2* 2>&1'
# `libGL` ausente é o que quebra o import; `libGLESv2` e `libEGL` estão lá
$ # e um entrypoint Python, que **funciona**:
$ ssh root@10.55.0.2 'giochi-launcher --lancar <app-python-sem-janela>'
```

Quando (c) existir, esta página muda de "por que não" para "como usar" — e o
número a conferir passa a ser uma janela aberta por KMSDRM.
