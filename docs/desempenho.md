# Desempenho medido no aparelho

> Responde ao **item 5** da [issue #7](https://github.com/xtrempkch-droid/GIOCHI-APP/issues/7):
> *"medir RSS e draws por quadro **no aparelho**, não no desktop"*.
>
> Medido em 27/11/2026 no **R35S** (`built_at_utc` da imagem `main-37e08b19`,
> 981 MiB de RAM, Mali-G31 MP2, painel 640×480) e no PC como contraprova.
>
> O comando que produz cada número está em cada seção. Onde não medi, está
> escrito (R10).

---

## 1. O comando

```bash
SDL_VIDEODRIVER=dummy SDL_RENDER_DRIVER=software \
  /opt/giochi/apps/launcher/bin/giochi-launcher --desempenho 15
```

Ele roda 15 s, imprime uma linha e sai:

```text
desempenho: 2929 chamada(s) de desenho em 3 quadro(s) desenhado(s) de 873
            (15.0 s) — 976 por quadro · RSS 10 MiB (pico 10 MiB)
```

Três detalhes que fazem o número valer:

- **conta chamada de backend**, não chamada de função pública: `fill_round_rect`
  são várias bandas, e cada banda é uma submissão ao SDL. É a submissão que
  limita este aparelho (49,0 kdraws/s medidos pelo Giochi System, contra 90,7 na
  X55, com 4000 retângulos pequenos);
- **divide por quadro desenhado, não por iteração do laço**: o `render()` sai
  cedo quando nada mudou (`dirty`), e o Home parado desenha 3 quadros em 873.
  Dividir pelas iterações dava **10 por quadro** num quadro que custa 976 — a
  régua medindo a intenção (R4 do documento de regras);
- **RSS vem de `/proc/self/status`** (`VmRSS` e `VmHWM`), que é o que o kernel
  contabiliza — não é estimativa nem soma de `malloc`.

## 2. Os números

| | R35S (640×480) | PC (1280×720, `dummy`) |
| --- | --- | --- |
| chamadas por quadro (Home, 4 jogos + 1 app) | **976** | **1160** |
| RSS do launcher | **10 MiB** | **24 MiB** |
| pico de RSS | **10 MiB** | 24 MiB |
| quadros desenhados em 15 s, tela parada | 3 de 873 | 2 de 239 |

O RSS do aparelho é **menor** que o do PC, e isso não é erro de medida: o
binário é `release` (884 KB contra 18 MB de `debug`) e a resolução é um quarto.

**O que isso quer dizer para o orçamento.** 976 chamadas a 49,0 kdraws/s dão
**~50 fps** de teto se o launcher redesenhasse sem parar. Ele não redesenha: o
Home parado custa **zero** submissão por quadro. O teto só importa quando algo
força quadro novo — e é exatamente o que a camada de efeitos faz.

### A camada de efeitos (Star Dust, mesmo aparelho)

```bash
/opt/giochi/apps/launcher-star-dust/bin/giochi-launcher-star-dust \
  --desempenho 12 [--efeitos|--sem-efeitos]
```

| Modo | chamadas/quadro | quadros desenhados em 12 s | fps efetivo |
| --- | --- | --- | --- |
| efeitos **desligados** | 976 | 4 de 696 | desenha só quando muda |
| efeitos **ligados** | 975 | **286** de 344 | **23,8** |

Duas conclusões, e a segunda é a que importa:

1. a **camada** custa ~0 chamada por quadro além da Home — ela não infla o
   quadro, ela **força** quadro novo;
2. com efeitos ligados o aparelho faz **23,8 fps**, e não os 30 que a cadência
   pede. Ou seja: no R35S a camada **não sustenta** os 30 fps. Isso não aparecia
   em nenhuma medição anterior porque todas eram de desenho correto, não de
   ritmo.

### O carrossel 3D (`--carrossel 3d`)

Duas medidas diferentes, e as duas importam.

**Submissão** (reprodutível, independe da GPU): mesmo binário, catálogo
controlado (`GIOCHI_CATALOGO` sobre um índice de 1, 5 e 9 jogos).

| catálogo | 2D (cartões) | 3D | diferença |
| --- | --- | --- | --- |
| 1 jogo, 1280×720 | **975** | **613** | −362 |
| 5 jogos, 1280×720 | **979** | **614** | −365 |
| 9 jogos, 1280×720 | **983** | **617** | −366 |
| 1 jogo, 640×480 | **462** | **295** | −167 |

Cartão a mais custa ≲1 chamada nos dois modos, então a diferença é **fixa** e
mora em como **um** cartão é preenchido. A atribuição foi medida, não deduzida:
trocando `BAND` de 4 para 8 no `vgradient_round_rect` (rodada descartável,
revertida) o 2D caiu de 975 para 885 — **180 chamadas** são as faixas do
gradiente. As outras ~182 são a borda arredondada, e a conta fecha porque
`arc_corner_dev` emite **uma `draw_line` por segmento**: `6,4 × raio + 4` por
traço. No 3D o gradiente vem da cor do vértice e a borda é um quad expandido.

**Ritmo no X55**, medido em 13/12/2026 depois que o acelerado voltou a
funcionar (§6.12 do `AGENTS.md` — antes disso os números não valiam, porque a
GPU falhava a cada apresentação):

| Star Dust com efeitos (cadência de 30 fps) | quadros em 10 s | fps |
| --- | --- | --- |
| carrossel 2D | 236 | **23,6** |
| carrossel 3D | 254 | **25,4** |

| 120 quadros em sequência (`--teclas`) | ms por quadro |
| --- | --- |
| acelerado 2D | 22,3 |
| acelerado 3D | **20,5** |
| software 2D | 21,0 |

O 3D **não é mais caro que o 2D** no aparelho — é um pouco mais barato, como a
contagem de submissão previa. E a camada de efeitos não sustenta 30 fps: dá
~24, no X55 e no R35S (23,8).

### Memória: o vazamento de uma `SDL_Texture` por texto — 27/12/2026

O tema `star-dust` redesenha a 30 fps **para sempre** (o `giochi-dark` só
redesenha quando algo muda), e foi isso que expôs um vazamento que existia
calado: `Painter::text` cria uma textura por texto para desenhar o glifo, e o
`launcher` usa o `sdl2` com a feature `unsafe_textures`, na qual `Texture`
**não tem `Drop`** — ela só é destruída quando o `Canvas` morre. Em 12 s no PC
(`SDL_VIDEODRIVER=dummy`, `software`, 640×480, `--desempenho 12`):

| `Painter::text` | RSS em 12 s | taxa |
| --- | --- | --- |
| sem `destroy()` (o defeito) | 21,2 → 41,4 MB | ~70 kB por quadro |
| com `unsafe { texture.destroy() }` | 20,9 → 21,2 MB | ~0,3 kB por quadro |

No X55 (tema `star-dust`, `opengles2`): sem a correção, `maps` e RSS cresciam
linear (~480 mappings e ~1,6 MB a cada 6 s), o `max_map_count` (65530) estourava
em **~150 s** e o launcher morria de SIGSEGV 139 — 106 quedas no `init.log` do
boot. Com a correção, o launcher supervisionado ficou **225 s com o mesmo PID**,
`maps` 141–160 e RSS 30,4–30,5 MB, 0 quedas novas; `aparelho.sh verificar` deu
**99,9 %** e 0 falhas de GPU.

A régua virou script e está no CI do launcher (`--bin` opcional):

```bash
node scripts/verificar-vazamento.mjs --bin app/device/launcher/target/debug/giochi-launcher
```

## 3. O que **não** foi medido

- **Uso de GPU**: `--desempenho` roda com `SDL_RENDER_DRIVER=software` para ser
  reprodutível, e a contagem de submissão não depende do backend. O **tempo**
  de GPU foi medido por fora (tempo de parede com o acelerado, acima), não pelo
  contador: `--desempenho` mede submissão.
- **RSS com um jogo aberto** (launcher + jogo somados): o launcher destrói o
  `Painter` e espera o filho, então a soma nunca acontece ao mesmo tempo. O que
  importa é o RSS do jogo, que não é deste repositório.
- **X35H**: não há aparelho. O X55 foi medido em 13/12/2026; o caso 640×480
  continua coberto por `--tamanho` no PC, não por hardware.
- **`musica`**: não tem `--desempenho`; o contador existe no `Painter`, mas não
  há flag que o exponha.

## 4. Como repetir

```bash
bash scripts/compilar-launcher-arm64.sh --instalar
# submissão (reprodutível, driver software)
ssh root@10.55.0.2 'SDL_VIDEODRIVER=dummy SDL_RENDER_DRIVER=software \
  /opt/giochi/apps/launcher/bin/giochi-launcher --desempenho 15'
# ritmo, no backend que aparece na tela — o DRM é exclusivo, então o launcher
# tem de estar parado (é o que o `aparelho.sh verificar` faz por dentro)
ssh root@10.55.0.2 'SDL_VIDEODRIVER=kmsdrm \
  /opt/giochi/apps/launcher-star-dust/bin/giochi-launcher-star-dust \
  --efeitos --carrossel 3d --desempenho 10'
```

**`--desempenho` conta submissão, não tempo.** "Quantos quadros em N segundos"
só vale se o backend for o de verdade; com `software` o número mede o software.
O vazamento de memória (acima) se repete com `node scripts/verificar-vazamento.mjs`
— ele mede o RSS do processo real depois do aquecimento, em kB por quadro.

O número muda com o catálogo: **cada cartão a mais custa ~80 chamadas** (é o
orçamento que o `draw.rs` documenta). Comparar duas medições exige o mesmo
catálogo — a mesma armadilha que o `verificar` já resolve congelando o índice.
