# Star Dust — o launcher com a camada de efeitos

`app/device/launcher-star-dust` é o **launcher de produção** com os oito efeitos que
nasceram no antigo banco de prova `launcher-teste` (removido em 02/12/2026; a
camada e a medição ficaram). Medido em 10/11/2026.

```bash
bash scripts/verificar-star-dust.sh                                   # seis provas
bash scripts/compilar-launcher-arm64.sh --app launcher-star-dust --instalar
```

> **Não confundir com o antigo `launcher-teste`.** Aquele existia para
> responder *"o launcher desenhado sobre a GIOCHI-ENGINE sai igual ao de
> produção?"* — e a resposta, 100,0 % pixel a pixel, dependia de a camada de
> efeitos estar **desligada**. Este existe para o efeito, então a camada vem
> **ligada**.

## O Star Dust virou **tema** — e por que o app separado continua existindo

> Decisão da issue #11, 13/12/2026, medida no mesmo dia.

O Star Dust é hoje `Tema::StarDust` **dentro do launcher**: mesma paleta, mesma
interface, com os oito efeitos na camada de fundo. A camada mora em
`app/device/launcher/crates/ui-sdl/src/efeitos.rs`, e este app a inclui por
`#[path]` — a dependência vai do app para o launcher, nunca ao contrário. Quem
escolhe em Config › Aparência recebe a variante sem trocar de binário, e o
`launcher-star-dust` deixa de ser o único caminho para ver o efeito.

### Ordem das camadas — decisão do dono, 20/12/2026

Do fundo para frente:

1. fundo azul (`theme::bg()`);
2. efeitos de fundo: vinheta, scanlines, brasas, brilho, rastro e borda;
3. a **varredura** — a banda horizontal de ponta a ponta que desce a cada 10 s
   (300 quadros a 30 Hz);
4. caixas, cartões 3D e textos das telas;
5. halo do foco, em volta do retângulo focado (por fora dele).

Antes a camada inteira era desenhada depois das views, e a banda da varredura
atravessava o texto e os cartões 3D. Hoje `App::render` chama `Efeitos::desenhar`
antes das views; o halo continua depois porque lê `layout.hits`, o retângulo que
o desenho das views publicou, e as faixas ficam fora do retângulo focado — não
cobrem a caixa nem o texto.

A verificação mora em `scripts/verificar-star-dust.sh` e no CI do launcher: com
`GIOCHI_EFEITOS_SO=varredura --efeitos-quadros 162` a banda cruza o centro da
tela no quadro 163, e o miolo do quadro tem de ser **idêntico** ao de
`--sem-efeitos`, enquanto o fundo muda.

O app separado continua porque ele é a **prova**, não a vitrine:

| pergunta | quem responde |
| --- | --- |
| a variante visual desligada é o launcher de produção? | `--tema star-dust --sem-efeitos` × `--tema giochi-dark`, **byte a byte** |
| o efeito desenha o mesmo que desenhava antes de virar tema? | os dois binários, mesmo `--dump-frame` |
| o app de efeitos ainda compila sozinho? | o CI constrói os dois × as duas combinações de `texto` |

**O risco de trazer a camada para o processo de boot é real e foi aceito com
olhos abertos.** O launcher é o `::respawn:` do `inittab` e a única superfície
de recuperação do sistema; efeito animado é código novo rodando 30 vezes por
segundo ali dentro. Três coisas tornam isso aceitável, e nenhuma é opinião:

1. **é opt-in**: o tema padrão é `Giochi Dark` e `Tema::efeitos()` devolve
   `false` — sem escolha do usuário, nenhuma linha da camada executa;
2. **o desenho é determinístico**: nada lê relógio, a animação avança por
   contagem de quadros, e `--dump-frame` produz o mesmo BMP em toda execução —
   é o que permite comparar quadro com quadro;
3. **o custo é medido, não suposto**: `--desempenho` imprime as chamadas da
   camada separadas do resto (`efeitos N chamada(s)/quadro`), e a medição de
   23,8 fps no R35S com os oito efeitos é o teto conhecido.

Custo de bateria continua sendo o argumento de quem **não** escolhe: a camada
não anima no tema padrão, e a cadência é própria (30 Hz por padrão,
`GIOCHI_EFEITOS_FPS` para medir).

## O que é reusado, e o que é novo

O app é uma **cópia** de `app/device/launcher` — mesmo `crates/core`, mesmas telas,
mesmo `catalogo.rs`, `semfio.rs`, `energia.rs`, `power.rs`, `volume.rs`. Copiar e
não reusar por `#[path]` (como o antigo `launcher-teste` fazia) é deliberado: o Star Dust
troca **o binário**, não a camada de desenho, e um app que compartilha arquivos
com o processo de boot não pode ser instalado sozinho no aparelho.

| Peça | Origem |
| --- | --- |
| núcleo, telas, tema, ícones, catálogo, sistema | `app/device/launcher` (cópia) |
| `crates/ui-sdl/src/efeitos.rs` | o do antigo `launcher-teste`, sem mudança de lógica |
| `fill_rects`, `fill_circles`, `line`, `desenhos()` | **novo** no `Painter` desta cópia |
| cadência da animação no laço | **novo** no `App` desta cópia |

### As quatro primitivas novas, e por quê

A camada desenha 129 brasas e 11 brilhos num quadro de 640×480. Uma chamada por
partícula seria 140 chamadas ao backend **por quadro** — o mesmo defeito que o
antigo `launcher-teste` pagou com +7,3 ms por quadro antes de lotear.

| Primitiva | O que faz |
| --- | --- |
| `fill_rects` | N retângulos num `SDL_RenderFillRects` |
| `fill_circles` | as varreduras de N círculos num lote só |
| `line` | linha em espaço de projeto (os ícones já tinham a versão privada) |
| `desenhos()` | contador **no ponto em que se chama o backend** |

Com recorte ativo as três primeiras caem para uma por elemento: `fill_rects`
recebe uma cor para o lote inteiro e o `clip_rect` do canvas não é respeitado
por todo driver, então um efeito que ignorasse o recorte apareceria por cima de
um overlay que deveria cobri-lo.

O contador vive no `Painter`, e não dentro do módulo de efeitos. **É a terceira
vez que este projeto tropeça nisso**: no antigo `launcher-teste` o contador local
imprimia "25 desenhos" com 182 chamadas saindo, porque media a intenção. Um
número que mede intenção não mede custo.

### A cadência: 30 Hz, e não 60

A UI do launcher redesenha **só quando algo muda** (`dirty`) — é o que evita
gastar CPU e bateria desenhando uma tela idêntica 60 vezes por segundo. Um efeito
animado muda sempre, então alguém precisa marcar o quadro como sujo.

Quem marca é `App::tick`, com acumulador e cadência própria
(`GIOCHI_EFEITOS_FPS`, padrão 30). Não é 60 porque a diferença visual em brasas
de 1–3 px é nula e o custo não: a animação é contínua, não é interação. Valor
inválido vindo de fora cai no padrão — um número que não parseia não pode zerar
a animação em silêncio.

**Redesenhar para sempre expõe o que a tela parada escondia.** Em 27/12/2026 o
launcher do X55 morria de SIGSEGV a cada ~150 s com o tema ligado: `Painter::text`
criava uma `SDL_Texture` por texto por quadro e a `unsafe_textures` do `sdl2`
tira o `Drop` da `Texture`, então cada uma só morria com o canvas — 2,7 mappings
do panfrost por quadro até estourar `max_map_count`. Corrigido com `destroy()`
explícito em `draw.rs::text` (launcher e a cópia do Star Dust) e medido por
`scripts/verificar-vazamento.mjs`; os números estão em
[`docs/desempenho.md`](desempenho.md#memória-o-vazamento-de-uma-sdl_texture-por-texto--27122026).

## Medido no X35H (640×480, Mali-G52)

```text
instalado        /opt/giochi/apps/launcher-star-dust/bin/giochi-launcher-star-dust (748 728 B)
quadro           640x480 · 2099 cores · luminância 31,1 · quase-preto 29,92 %
camada inteira   29 chamadas de desenho · 129 brasas · 11 brilhos
muda no quadro   59,70 % dos bytes
```

E a comparação que fecha o argumento:

| | dentro de 12 níveis | byte a byte diferente |
| --- | --- | --- |
| **sem** efeitos, PC × aparelho | **98,10 %** | 2,99 % |
| **com** efeitos, PC × aparelho | **98,15 %** | 2,97 % |

A camada acrescenta **zero** divergência entre PC e aparelho. O resíduo de ~2 %
é anterior a ela e conhecido: `SDL2_ttf` **2.22** no aparelho contra **2.24** no
PC (registrado em `AGENTS.md` §24), mais texto de estado do sistema que difere
por máquina (volume 60 % no aparelho contra 87 % no PC).

![Home no X35H com os efeitos ligados](imagens/star-dust-home-x35h.png)

E o antes/depois no mesmo aparelho — `--sem-efeitos` à esquerda, efeitos à
direita:

![Antes e depois](imagens/star-dust-antes-depois.png)

## `scripts/verificar-star-dust.sh`

Cinco perguntas, e nenhuma se responde olhando a tela:

| # | Pergunta | Como |
| --- | --- | --- |
| 1 | desenhou? | compara com `--sem-efeitos` e exige diferença |
| 2 | é determinístico? | duas execuções dão o mesmo BMP byte a byte |
| 3 | **desligado é o launcher?** | compara com o binário de produção, byte a byte |
| 4 | cabe? | conta chamadas ao backend e reprova acima de 40 |
| 5 | cada efeito desenha? | `GIOCHI_EFEITOS_SO`, um por vez |
| 6 | a varredura fica atrás da UI? | no quadro 163 o miolo do cartão é idêntico ao de `--sem-efeitos` e o fundo muda |

Mais duas que só existem porque o defeito apareceu: `rastro` **com** comando
tem de desenhar, e **sem** comando não pode desenhar nada.

A 3 é a prova mais forte, e ela só existe porque a camada é desligável.

O relógio, a bateria e a temperatura são congelados nos dois lados
(`GIOCHI_HORA_FIXA`, `GIOCHI_BATERIA_FIXA`, `GIOCHI_TEMPERATURA_FIXA`). Sem
isso a comparação byte a byte falha por motivo que não é desenho — foi o que
derrubou o X35H para 99,5 % antes de essas variáveis existirem.

## Um defeito que o Star Dust encontrou, e o antigo `launcher-teste` não

A rajada de `rastro` estava ligada ao **estado mudar**, e não a uma tecla. No
antigo `launcher-teste` isso nunca apareceu porque lá a rajada só é chamada no caminho
de `--teclas`, e o laço dela não tem telemetria.

Aqui o `App` tem telemetria — bateria, temperatura, "controle conectado", aviso
de Wi-Fi. Medido: `rastro` sozinho custava **20 chamadas de desenho** num quadro
em que ninguém tinha apertado nada, e o efeito perdia o significado ("algo
aconteceu") virando ruído permanente.

A correção é uma guarda de uma linha, `cmd.is_user_input()` — a mesma função que
o modo sono usa desde 03/11 para separar "um dedo apertou" de "o sistema
reportou". E o teste que a fixa está no script (`sem comando o rastro não
aparece`), porque sem ele a guarda volta na primeira refatoração.

## O que continua sendo afirmação

| Alegação | Estado |
| --- | --- |
| FPS do Star Dust no aparelho | **não medido** — o número reportado é chamada de desenho, não fps |
| efeito com o controle na mão | **não exercitado** — a rajada foi medida por `--teclas`, não por dedo |
| energia gasta a 30 Hz | **não medida** — o argumento da cadência é de desenho, não de watt |
| custo em painel 720×1280 (X55) | **não medido** — só 640×480 do X35H |
