# Giochi Loja

A loja do Giochi no PC: executável nativo para **Linux, Windows e macOS**.
Mostra o catálogo, mostra o preço, recebe o pagamento e entrega o `.giochi`.

```bash
bash scripts/compilar-loja.sh          # resolve o SDL2 e compila
app/pc/loja/bin/giochi-loja               # abre a janela

app/pc/loja/bin/giochi-loja --demo        # fluxo de pagamento de teste
app/pc/loja/bin/giochi-loja --dump-frame /tmp/q.bmp   # desenha sem tela
app/pc/loja/bin/giochi-loja --teclas down,down --dump-frame /tmp/q.bmp
app/pc/loja/bin/giochi-loja --clique 250,28 --dump-frame /tmp/q.bmp  # aba Biblioteca
app/pc/loja/bin/giochi-loja --tamanho 1600x900 --dump-frame /tmp/q.bmp
app/pc/loja/bin/giochi-loja --cartao /media/GIOCHI_USER --json       # instalados + espaço
```

## O layout é de PC — e isso é requisito, não gosto

Numa janela de monitor, o desenho de handheld (barra lateral de 208 px, cartão de
218 px, dica de 20 px, nada de mouse) lê como app de console rodando no PC. A
referência de layout é uma loja de desktop, e o resultado é este:

```text
┌──────────────────────────────────────────────────────────────┐
│ GIOCHI   Loja   Biblioteca   Integrações         12 app(s)    │  56 px
├──────────────────────────────────────────────────────────────┤
│ [buscar…]  Todos  Grátis  Pagos  Instalados        8 de 12   │  52 px
├──────────────────────────────────────────┬───────────────────┤
│  grade de cartões 200×206 (rolável)      │ SEU APARELHO      │
│                                          │ armazenamento     │
│                                          │ instalados        │
│                                          │ licenças          │
├──────────────────────────────────────────┴───────────────────┤
│ clique ou setas · Tab busca · roda rola · Q sai              │  30 px
└──────────────────────────────────────────────────────────────┘
```

| Recurso de PC | Onde |
| --- | --- |
| mouse (mover, clicar, roda) | `Estado::{mouse, clique, roda}` |
| teclado de texto (Tab, Backspace) | `Estado::{digitar, apagar}`, `Tecla::Busca` |
| rolagem com clip e indicador | `Pintor::clip`, `pc::limitar_rolagem` |
| janela redimensionável | `builder.resizable()`; layout recalculado por quadro |
| **alvo de clique = geometria do desenho** | `pc::{areas_das_abas, areas_dos_filtros, areas_da_grade, areas_da_biblioteca}` |

A última linha é a que evita o defeito clássico: duas geometrias separadas (uma
para desenhar, outra para acertar o clique) divergem no dia em que alguém mexe
numa margem — foi assim que o carrossel do launcher dessincronizou do foco.

`--clique x,y` existe para provar o caminho real sem mão humana: o alvo vem das
áreas publicadas pelo **desenho**, então o CI verifica desenhar → acertar → agir.

## A decisão que define tudo: três chaves, três perguntas

A preocupação que originou esta loja foi *"e se usarem a chave pública para
roubar os apps?"*. A resposta é que uma chave **pública** não permite nada além
de conferir assinaturas — o perigo nunca foi ela. O perigo é **confundir
"autêntico" com "comprado"**, porque aí um único pacote assinado serve para todo
mundo.

| Pergunta | Responde | Chave | Privada vive em |
| --- | --- | --- | --- |
| "veio da Giochi?" | assinatura do `.giochi` | catálogo | servidor |
| "este aparelho pagou?" | licença | **licença** (outra) | servidor |
| "é este aparelho?" | identidade | par gerado no aparelho | aparelho |

No código isso são **tipos diferentes**: `PacoteVerificado` prova origem e nada
mais; `LicencaAssinada` prova compra e carrega a chave do aparelho.

## De onde vem o "este aparelho pagou"

Não do nosso backend — **do provedor**. Duas formas, e a diferença decide se o
jogo é vendável:

| | **itch.io** | **Lemon Squeezy / Paddle / Gumroad** |
| --- | --- | --- |
| como se sabe que comprou | `game:view:ownership` | chave de licença |
| credencial | a **conta do usuário** | a chave |
| vínculo com o aparelho | **nenhum** | **sim**: `activation_limit` por instância |
| preço e catálogo | do itch.io | nossos |

O limite de instâncias do provedor é o que substitui o backend: a chave pública do
aparelho vira o `instance_name`, e o servidor *deles* conta quantas instalações
existem. Esgotado, a resposta é
`{"activated": false, "error": "This license key has reached the activation limit."}`.

```bash
app/pc/loja/bin/giochi-loja --ativar CHAVE-DE-TESTE-1        # provedor simulado
app/pc/loja/bin/giochi-loja --ativar <chave> --provedor lemonsqueezy
```

Saída em JSON; código 3 quando recusa. `--aparelho <b64|arquivo>` define a chave
do aparelho (sem ele, uma chave de demonstração derivada de semente).

**O itch.io está implementado mesmo sem vincular ao aparelho**, porque serve para
jogo grátis e conteúdo de terceiro — e porque dizer "não dá" sobre algo que dá
seria mentira.

## O que a loja não faz, de propósito

- **Não vê número de cartão.** Cartão é pago em checkout hospedado, no
  navegador. PIX é o caminho principal, e é uma string — não uma credencial.
- **Não se declara paga.** `Estado::Pago` só existe com uma licença assinada, e a
  chave de licença não está nesta máquina. Não é disciplina, é o compilador.
- **Não inventa código PIX.** Sem provedor configurado, a tela de compra diz
  "sem provedor de pagamento configurado". Com `--demo`, o código sai com um
  aviso vermelho dizendo que não é pagável.

## Como a lista de apps é preenchida

Não há lista escrita à mão. Publicar um app são **dois comandos**:

```bash
node scripts/empacotar.mjs app/meu-app --saida dist/pacotes
node scripts/gerar-catalogo-loja.mjs --pacotes dist/pacotes \
     --chave ~/.giochi/catalogo.pem --url-base https://cdn.giochi.example
```

O primeiro gera `<slug>.giochi` + `.sig` + `.manifest.json`; o segundo lê os
pacotes e produz `catalogo.json` **assinado** com a chave de catálogo. A loja lê
esse arquivo; o aparelho confia na chave pública dele e em mais nada.

O gerador **recusa** pacote sem assinatura, assinatura de tamanho errado (89
bytes = base64 gravado como texto) e hash que não bate com o manifesto. Slug,
título, versão, tamanho e sha256 vêm do pacote — nunca digitados.

## O layout: itch.io como referência visual

Barra lateral estreita, grade de cartões com capa, título e preço. Isso é
**desenho**, não integração: nenhuma chamada ao itch.io, nenhuma credencial,
nenhum `butlerd`. Ver decisão 2 em [`docs/loja.md`](../../../docs/loja.md).

As capas são **desenhadas** a partir do slug (matiz + detalhe + deslocamento), não
carregadas: o SDL2 puro não lê PNG, e a `capa.png` do pacote só existe depois do
download.

## Estrutura

```text
crates/core/     # sem SDL, sem rede: catálogo, chave, licença, pedido, pacote
  chave.rs       # Ed25519 nos 3 formatos que o projeto já usa
  licenca.rs     # assina/verifica licença; amarra ao aparelho
  catalogo.rs    # catálogo assinado + invalida_antes (revogação)
  pagamento.rs   # máquina de estados; só `Pago` libera, e exige licença
  pacote.rs      # confere hash + assinatura + ordem dos membros do tar
  baixador.rs    # trait + curl (com retomada) + simulado para teste
  grade.rs       # geometria da grade: desenho e navegação usam a MESMA
  http.rs        # curl mínimo; o que erra é a montagem, e ela tem teste
  provedor.rs    # LICENSE API: ativar/validar, o limite de instâncias do provedor
crates/ui-sdl/   # janela, desenho, 3 seções + 2 modais, mouse e teclado
  pc.rs          # geometria de PC: áreas clicáveis, rolagem, colunas (puro)
  ui.rs          # estado, telas e ligação entre desenho e clique
```

`cargo test` roda 134 testes. Os 100 do núcleo **não precisam de tela** — é a
mesma separação do launcher, pelo mesmo motivo: teste que precisa de GPU falha no
lugar errado. Dos 34 da interface, a maioria roda sem SDL: a geometria é função
pura sobre números (`pc.rs`).

## Por que SDL2 e não egui

Medição, não gosto: `egui/eframe` exige `libx11-dev`, `libxkbcommon-dev` e
`libwayland-dev`, e nenhum dos três está na máquina de desenvolvimento deste
projeto. SDL2 já é resolvido pelo `compilar-launcher.sh`.

A objeção do launcher ao `egui` ("desenho custom limitado") **não se transfere**:
ela era sobre imitar um console. Uma loja precisa de lista, texto e botão.

## Verificado

| Afirmação | Como |
| --- | --- |
| desenha | `--dump-frame` → BMP de 3.587.254 bytes (= 1180×760×4 + 54) |
| navega | `--teclas down,down` → seleção 2, e o BMP **difere** do primeiro |
| o mouse acerta | `--clique 250,28` → `"tela":"Biblioteca"`; `330,28` → `Integracoes`; `620,220` → `Ficha` com `selecao:2` |
| a grade se adapta | 1180×760 → 4 colunas · 1600×900 → 6 · 900×620 → 2 |
| as três seções desenham | BMP de 1180×760 conferido pixel a pixel: barra `#0f1621`, sublinhado da aba ativa `#66c0f4`, campo `#1a2436`, véu do modal escurecendo o fundo |
| build Linux | 525.456 bytes em release |
| emite e confere licença | `cargo run --example emitir_licenca` |
| Windows e macOS | **executado no CI** (run `42222562164`): os três desenharam quadro e navegaram |
| catálogo assinado | **provado ponta a ponta**: JS assina, o Rust verifica e carrega |
| grade | `down` de 0 vai a **3** (uma linha), não a 1 |
| tamanho dos binários | linux 280.621 · macos 241.678 · windows 202.296 bytes |
