# Loja e multi-lojas — o que existe, o que não existe

Estado em **01/12/2026**. Este documento existe para não repetir o erro de
chamar de pronto o que não foi executado.

> **Resumo:** o caminho `pasta de app → .giochi assinado → aparelho → jogo
> rodando` **funciona e foi medido no X55**. O que **não** existe é o download:
> login em loja, OAuth, butler/butlerd. Nada disso foi escrito, e não faz sentido
> escrever sem uma credencial e uma rede para testar.

> **Decisão sobre a issue #9 (Frontend Web):** a loja **não** vira uma SPA no
> navegador com backend REST local. A stack única continua `app/pc/loja` (Rust +
> SDL2) no PC, com `app/pc/store` e `app/pc/forge` como CLIs. O registro completo da
> comparação e do plano alinhado está em
> [`relatorio-alinhamento-loja.md.md`](../relatorio-alinhamento-loja.md.md):
> entrega no formato `.giochi`, detecção de cartão/MTP e validação de licença
> valem; conectores externos e split de pagamento ficam fora até o ciclo básico
> estar fluido. Ver [§0.1](#01-a-issue-9-e-o-relatório-de-alinhamento).

---

## 0. O desenho, em uma frase

**A loja roda no computador do usuário.** O cliente compra o jogo lá; a loja baixa,
prepara o `.giochi` e entrega o pacote pronto para o aparelho com o Giochi
instalado (X55 e outros) apenas **executar**. Todo o trabalho pesado — download,
análise de dependências, empacotamento — acontece no PC. O console é reprodutor
de pacotes.

```text
[PC]                                    [aparelho]
loja ──▶ baixa ──▶ prepara ──▶ .giochi ──▶ /user/apps/<slug> ──▶ executa
                                       (+ assinatura Ed25519)
```

| Peça | Onde roda | Estado |
| --- | --- | --- |
| `app/pc/loja/` — a interface | **PC** (`distribution: host`) | **escrita**: Rust + SDL2, 3 seções + modal, 147 testes |
| `app/pc/store/` — a CLI | **PC** (`distribution: host`) | **escrita**: catálogo, espaço, sideload e cópia; 19 testes Python |
| `app/pc/forge/` — empacotador | **PC** (`distribution: host`) | **escrito**: 58 testes Python |
| pacote `.giochi` assinado | PC → aparelho | **funciona** (`empacotar.mjs`) |
| instalação no aparelho | PC → aparelho | **funciona** (`aparelho.sh instalar-pacote` e `giochi-store instalar`) |
| execução | aparelho | **funciona** (launcher + catálogo) |

O aparelho **não baixa nada** e **não compila nada**: ele extrai e executa. É o
que mantém o rootfs pequeno e o sistema substituível.

## 0.0 O Giochi **no** PC — e o layout que isso exige

> **Regra do projeto (`AGENTS.md` §1.0):** o Giochi é um sistema para
> **dispositivos portáteis**. A única menção de PC são os programas de
> `app/pc/` e o Giochi System para x86_64, de outro repositório. Deste
> repositório, sobre o x86_64, não há o que decidir além de **resolução e
> posição de botões** — a equipe de sistema entrega o hardware como console.

A loja não vende jogo de PC. Ela é o Giochi **no** PC: a pessoa compra, organiza
e manda para o **console** (aarch64, `/user/apps`). O PC é a bancada; o console é
o destino.

Isso não é detalhe de redação: a primeira versão do layout dizia, no rodapé de
cada ficha, "PC · Linux · Windows · macOS" como se o jogo rodasse ali. Era a
loja **do** PC. O layout foi refeito do zero.

### A estrutura

```text
Loja            destaque + fontes ativas + filtros + grade de cartões
Minha Conta     o console primeiro (dispositivo, /user, espaço, sincronizar)
                e abaixo biblioteca / instalados / histórico de licenças
Lojas Externas  itch.io, repositório comunitário e Steam (ponte, não binário)
```

### O que veio da referência, e o que não veio

A referência de layout é uma página de loja de desktop. O que foi adotado é a
**arquitetura de informação**; o que foi recusado é tudo o que seria promessa
sem lastro.

| Veio | Por quê |
| --- | --- |
| barra superior com três seções e selos de contagem | cabe em 64 px e devolve a largura toda ao conteúdo |
| bloco de destaque com painel de fontes ao lado | diz de onde vem o catálogo **antes** de comprar |
| faixa de filtros + seletor + busca | três controles, todos com efeito real |
| grade de cartões 16:9 | mais itens por tela que a capa 3:4 do handheld |
| "Minha Conta" com o console no topo | é o conceito do produto: o destino é o aparelho |
| tabela de histórico de licenças | é o que um usuário de PC espera de "minhas compras" |

| Não veio | Por quê |
| --- | --- |
| "owned por clique", "instalar em 650 ms", "feed comunitário", "Steam" | não existem. `owned` só com `LicencaAssinada`; a loja não se declara dona de nada |
| banner de destaque escolhido a dedo | sem editor, é conteúdo inventado. O destaque é o **primeiro item do catálogo** |
| filtro por origem (Giochi / itch / comunidade) | o `Item` assinado não carrega origem, e um filtro que adivinha é pior que não ter |
| seletor de "tipo" (jogo/app) | o campo `kind` mora no `metadata.json`, não no catálogo assinado |
| Tailwind, Google Fonts, webview | a pilha é Rust + SDL2, com desenho primitivo |

No lugar das duas últimas entrou o que **é** derivável: filtro por preço e por
"está no console" (lido do disco) e ordenação por nome, preço ou tamanho.

### O que o hardware de PC exige, e o código faz

| Recurso | Onde |
| --- | --- |
| mouse (mover, clicar, roda) | `Estado::{mouse, clique, roda}` em [`ui.rs`](../app/pc/loja/crates/ui-sdl/src/ui.rs) |
| teclado de texto (Tab, Backspace) | `Estado::{digitar, apagar}`, `Tecla::Busca` |
| rolagem com clip e indicador | `Pintor::clip`, `pc::limitar_rolagem` |
| janela redimensionável, página limitada a 1280 px | `builder.resizable()`, `pc::{largura_util, x0}` |
| alvo de clique coerente com o desenho | `pc::areas_*` — **uma** geometria para os dois |

### A regra que impede repetir o erro

**A mesma lista de áreas que o desenho publica é a que o clique consulta.** Duas
geometrias separadas é o defeito que já dessincronizou o carrossel do launcher.
As áreas vêm de funções puras em [`pc.rs`](../app/pc/loja/crates/ui-sdl/src/pc.rs),
consumidas pelo desenho **e** pelos testes; `--clique x,y` no binário exercita o
caminho real (desenhar → acertar → agir), e é o que o CI verifica nos três
sistemas.

### Onde o número do espaço foi medido

O painel de "Minha Conta" mostra o espaço do cartão. O número vem de `df -kP`
sobre o caminho que `--cartao` aponta — e é por isso que ele **também** carrega
o ponto de montagem.

Medido em 01/12/2026, apontando `--cartao` para uma **cópia** do `/user` do X55:
os apps instalados vieram certos (`musica`), e o espaço veio do `tmpfs` do
`/tmp` — o disco do PC, não o cartão. O rótulo diria "Cartão do console" com o
número do computador, que é a mesma família de mentira do `0 %` num aparelho sem
sensor.

Hoje o rótulo diz onde mediu: `Cartão do console (/user)` em cinza quando é o
cartão, `Sistema de arquivos <ponto>` em âmbar quando é outra coisa. E o JSON de
verificação leva `espaco_montagem`, então isso é afirmável em teste, não só
visível.

O parser do `df` é função pura (`interpretar_df`), com teste — inclusive para
ponto de montagem com espaço no nome, que `split_whitespace` a seco perderia.

### O que não foi medido

- **Nada disto foi aberto numa janela de verdade**, só com
  `SDL_VIDEODRIVER=dummy` e `--dump-frame`. O `TextInput` do SDL, em particular,
  só existe com janela real e **não foi visto na tela**.
- Os quadros de referência do CI são os de **1180×760**; 1600×900 e 900×620
  foram conferidos só quanto ao número de colunas (4 e 2).
- "Sincronizar" **não copia nada**: a mensagem diz que quem envia é o
  `giochi-store`/painel. Copiar `.giochi` para o cartão não instala — o console
  é que extrai.

### 0.1 A issue #9 e o relatório de alinhamento

A [issue #9](https://github.com/xtrempkch-droid/GIOCHI-APP/issues/9) propunha
uma SPA no navegador consumindo um backend HTTP local (`/api/store`,
`/api/device/sideload`, `/api/integrations/itch/sync`, split de pagamento). Isso
duplicaria a loja nativa, quebraria o formato `.giochi` assinado e prometeria
integrações que o próprio desenho já tinha descartado.

O relatório de alinhamento foi **adotado como registro da decisão**: a issue #9
foi arquivada como *not planned*, e o plano que vale é o de fases abaixo.

| Fase | Estado (01/12/2026) |
| --- | --- |
| **1. painel vira a interface do PC** — catálogo, ficha, console e **enviar** | **feito**: `POST /api/enviar` com dois modos (SSH instala; cartão copia e diz que falta extrair) e `/api/ficha` com o manifesto e os membros na ordem do contrato |
| **2. itch.io como fonte** — biblioteca do usuário, filtro ARM64, `.giochi` | **feito**: `giochi_store.itch` (biblioteca/uploads/URL assinada) e `itch_importar` (zip → `.giochi` **sem `.sig`**), com teste contra servidor local |
| **3. `app/loja` nativo** | **mantido** como cliente offline mínimo; o caminho principal passou a ser o painel, que é a única superfície que roda nos cinco sistemas |
| **4. árvore `app/device` × `app/pc`** | **feito** em `abe342f`, com `target` validado no `apps.json` |

O que **não** muda: o aparelho continua reprodutor de pacotes, o `.giochi` é o
único formato que ele instala, e o sideload continua declarado como sideload.

### 0.2 itch.io como fonte, e por que ele não vira revenda

O itch.io é a maior biblioteca de jogos independentes, e muitos têm build Linux
ARM64. O fluxo que o repositório adota não é vender: é **importar**.

```text
usuário compra no itch.io            ← o dinheiro nunca passa por nós
        ↓ API key dele
/my-games → jogo com build Linux     ← plataforma é fato (p_linux)
        ↓ upload escolhido
URL assinada → baixa → lê o ELF → .giochi   ← arch medida; x86 recusado
```

| O que ganhamos | O que **não** ganhamos |
| --- | --- |
| catálogo enorme sem negociar com editora | vínculo com o aparelho — a credencial é a **conta**, então quem copiar a chave leva a biblioteca |
| `.giochi` verificado e instalado em `/user` | vender o jogo: a compra é do itch, não nossa |
| unificação da biblioteca com a Giochi | jogos sem build Linux (a minoria) |

A limitação do vínculo está registrada em
`app/pc/loja/crates/core/src/provedor.rs` desde antes — e é por isso que o
itch.io serve para **jogo grátis ou de terceiro**, não como o caminho de
receita própria. O cliente está em [`giochi_store.itch`](../app/pc/store/src/giochi_store/itch.py),
com testes contra um servidor local (o protocolo, não um mock).

Conteúdo de terceiro empacotado por nós **não** leva o `.sig` da Giochi: sai
sem assinatura e entra como sideload, com a procedência à mostra.

### O contrato da API, medido em 01/12/2026

Os três caminhos estavam **errados**, e o erro passou por todos os testes porque
o servidor de teste imitava os nossos caminhos em vez de imitar os deles:

| chamada | correto (medido) | o código usava | resposta |
| --- | --- | --- | --- |
| biblioteca | `/api/1/<chave>/my-games` | `api.itch.io/my-games` | 404 |
| uploads | `/api/1/<chave>/game/<id>/uploads` | `…/games/<id>/uploads` | 404 |
| download | `/api/1/<chave>/upload/<id>/download` | `…/uploads/<id>/download` | 404 |

Duas coisas que não são óbvias:

- **a chave vai no caminho**, não em `Authorization` — medido: com o caminho
  certo o `Bearer` é dispensável e a resposta é a mesma. Como ela viaja na URL,
  `_redigir()` tira a chave de qualquer mensagem de erro, e a suíte confere.
- **a API v1 não informa arquitetura.** As chaves de um upload real são
  `p_linux`, `p_windows`, `p_osx`, `p_android`, `channel_name`, `filename`,
  `size`, `storage`, `build`… e **nenhum campo de arquitetura**. O filtro
  anterior ("traits contém arm64") não podia funcionar: nenhum upload casava, e
  todo jogo virava "sem build ARM64", inclusive os que têm.

> **Correção de 01/12/2026, e ela importa.** A frase acima vale para a **v1**.
> A **v2** (`api.itch.io`, `Authorization: Bearer`) informa arquitetura, sim —
> por jogo, no campo `scanned_platforms`:
>
> ```text
> GET https://api.itch.io/profile/collections              -> as coleções
> GET https://api.itch.io/collections/<id>/collection-games -> os jogos
>
> "scanned_platforms": ["linux-amd64", "linux-arm", "linux-arm64",
>                       "linux-arm64-handheld", "osx-arm64", ...]
> ```
>
> São **duas APIs com o mesmo nome e contratos diferentes**, e olhar só a v1 fez
> a conclusão "a arquitetura não vem em lugar nenhum" — que custou uma rodada e
> quase virou projeto.

### `/my-games` não é "a minha biblioteca" — é "o que eu publico"

Medido com uma chave real de conta de jogador: `/api/1/<chave>/my-games`
devolve `{"games":{}}` **com 4 jogos nas coleções da mesma conta**. Não é falta
de escopo nem chave errada: **a API do itch.io não enumera compras**. Quem só
joga nunca tem nada ali.

O que a API enumera é **coleção**. Então a descoberta de jogo ARM64 passa por
uma coleção do usuário, e é isso que `acoes.itch_colecoes` lê — coleções →
`collection-games` → `scanned_platforms` → uploads da v1 → `baixar` →
`.giochi`.

O critério dos uploads passou a ser o que é fato — **build para Linux** — e a
arquitetura é anotada por upload como **pista** tirada do nome, com a tela
dizendo isso. O veredito é o ELF lido no download. Quem quiser só o declarado
usa `so_arm64=True` e recebe a lista curta sabendo que é curta.

### A arquitetura se lê do arquivo, não se presume

O importador escrevia `"arch": "aarch64"` fixo, com o comentário "o filtro já
garantiu arm64". **Não garantia.** O primeiro import de verdade produziu um
`.giochi` com `arch: aarch64` embrulhando um ELF **x86-64** — no console, um
cartão que abre e morre.

Hoje o `e_machine` do ELF é lido dos bytes (stdlib, sem `file`/`readelf`, que
não existem no Windows). Binário que não é aarch64 **recusa** a importação com
o nome do jogo e a arquitetura encontrada. Entrypoint que é *script* não tem o
que medir: vai como `aarch64` por destino, e a resposta leva um `aviso` dizendo
que não foi verificado.

### O que o `.giochi` leva é `bin/` — e nada mais

`build_package` inclui `metadata.json`, `capa.png`, `thumb.png` e **tudo em
`bin/`**. O resto da árvore é descartado **sem aviso**: o primeiro import de
verdade saiu com 10 KB — invólucro e capa, sem o jogo — e teria instalado e
morrido no console com o log limpo.

Por isso o importador monta o pacote com a árvore do jogo em `bin/jogo/` e o
`entrypoint` em `bin/<slug>`, um invólucro que faz `cd` para a pasta do jogo e
executa o binário pelo `/usr/bin/giochi-compat` (o wrapper de compat
X11/Wayland; ver [pacote.md](pacote.md)). **A árvore não é movida**: mover o executável
para `bin/` quebra jogo que resolve os dados ao lado do próprio `argv[0]` — o
Terra traz `data.pod` ao lado de três binários.

Um efeito colateral que o invólucro obriga a tratar: o zip do itch.io entrega
**tudo em 0644**, binários inclusive, e o `.giochi` copia o modo do disco. Sem
devolver o `+x` a todo arquivo que seja ELF, o console responde "Permission
denied". O `+x` é dado pelo cabeçalho, não pela extensão.

**O que ainda falta**: o selo do pacote importado. Hoje ele sai sem `.sig`
(sideload); a alternativa é assinar com a chave do PC do usuário e marcar a
origem `importado`, que é decisão de produto e não está tomada. Instalar um
desses no aparelho exige `aparelho.sh instalar-pacote --aceitar-sideload`, e a
verificação diz em letras que conferiu a **estrutura**, não a procedência.

### O caminho inteiro, do jeito que se testa

Foi assim que a importação foi provada, em 01/12/2026, com o X55 na imagem
limpa. Tudo pelo **painel**, sem terminal:

```text
1. app/pc/painel/bin/giochi-painel          abre http://127.0.0.1:8710
2. seção itch.io → colar a API key → "Ler coleções"
   → lista os jogos da coleção com build ARM64 de Linux
3. "importar <arquivo>" → escolher a pasta de saída
   → sai <slug>.giochi SEM .sig (procedência: itch.io)
4. "Listar" nos pacotes → a linha aparece com origem "sideload"
5. "Enviar" → a tela pergunta se aceita instalar sem assinatura
   → o painel roda instalar-pacote --aceitar-sideload, extrai e republica o catálogo
6. o launcher lê o catálogo na abertura: o cartão está lá
```

Da linha de comando, sem o painel, o passo 3 é `acoes.itch_importar(upload_id,
chave, "dist/pacotes", titulo="<nome>")` com `PYTHONPATH` apontando para
`app/pc/painel/src:app/pc/store/src:app/pc/forge/src`, e o 5 é:

```bash
bash scripts/aparelho.sh instalar-pacote --aceitar-sideload dist/pacotes/<slug>.giochi
```

**O que foi medido no aparelho**: o cartão aparece, `--lancar` abre o jogo, e o
jogo abre `/dev/dri/card0` e `renderD128` com `libEGL`/`libGLESv2` — prova de
que ele desenhou, não só de que o processo subiu.

## 1. O que funciona hoje

```text
app/pc/loja ──empacotar──▶ loja.giochi ──instalar-pacote──▶ X55 ──▶ app
                     + .sig
                     + .manifest.json
```

Medido no aparelho:

```text
287  giochi-launcher --lancar pacman     ← pai
300  giochi-pacman                       ← filho, iniciado pelo launcher
```

Ver [`pacote.md`](pacote.md) para o formato, a assinatura e por que o `tar` é
escrito à mão.

---

## 2. O que existe e o que não existe na loja

| Peça | Estado | Por que não foi feita |
| --- | --- | --- |
| itch.io como **fonte** | **funciona** (01/12/2026, medido no X55): `giochi_store.itch` lê **coleções** pela v2 (`scanned_platforms` é fato), lista uploads pela v1, e `acoes.itch_importar` baixa, confere o ELF, empacota sem `.sig` e o `aparelho.sh instalar-pacote --aceitar-sideload` instala. Painel: `POST /api/itch/colecoes` e `POST /api/itch/importar`. `/my-games` fica para quem **publica** — não lista compras |
| butler / butlerd | **decidido não usar** | pacotes de 81 KB; ver §4 decisão 2 |
| Gerador de catálogo | **existe**: `scripts/gerar-catalogo-loja.mjs` |
| Backend de pagamento | **não existe** | exige conta no provedor, CNPJ e servidor; ver §4.2 |
| Interface gráfica da loja | **escrita** — `app/pc/loja`, Rust + SDL2, 3 seções + modal | decisão de stack em §4 |
| Transferência para o console | **funciona na CLI**: `app/pc/store/destino.py` acha cartão/MTP por assinatura de conteúdo e `instalar` copia; a **loja gráfica** ainda não tem o botão de um clique |
| Compra/checkout | **modelo pronto, backend não** | `pagamento.rs` tem a máquina de estados; falta o servidor |

`app/pc/store/` (CLI) e `app/pc/forge/` rodam no PC com `distribution: host`. A
**interface gráfica** é `app/pc/loja/`, um binário nativo por sistema, também
`host`. A separação é de propósito: a CLI serve script e CI, a loja serve pessoa.

**Emuladores de terceiro (20/12/2026, matriz nova em 22/12/2026):** RetroArch,
PPSSPP e os cores libretro (N64, NDS, NES, GBA, Mega Drive, Dreamcast/Flycast,
ScummVM, PS2/PCSX2 e 3DS/Azahar) são GPL/MPL e **não** viram `itens` assinados.
A loja os baixa pelo mesmo padrão do sideload do PortMaster: catálogo próprio em
[`app/pc/store/src/giochi_store/emuladores.json`](../app/pc/store/src/giochi_store/emuladores.json),
`giochi-store emuladores` (download com tamanho + sha256, pacote cru ou extração
no layout de `/user`), `aparelho.sh emulador <id>` para instalar por SSH no
console e o bloco **Emuladores** no painel. A `loja` gráfica continua mostrando
o catálogo assinado; instalar emulador é sideload, e a tela que faz isso é a do
painel. Depois de instalado, o launcher cria o cartão com ícone na aba Apps
(`/user/apps/<id>/`), e o texto de ajuda fica em
[`tutorial-emuladores.md`](tutorial-emuladores.md). Detalhe medido:
[`pc.md`](pc.md) §"Emuladores de terceiro".

---

## 3. As limitações que o relatório arquitetural identificou

Valem como restrição de projeto, não como pendência de código:

| Limitação | Consequência |
| --- | --- |
| itch.io não **enumera compras** por API | o botão "Comprar" abre o navegador; a descoberta usa **coleção** (o que a API expõe), e o download depende de a conta ter direito ao arquivo |
| itch.io só entrega builds, nunca fonte | empacotar é copiar binário, não compilar |
| `jpackage` não faz cross-build | jogo Java ou vem pronto para aarch64, ou o JRE fica no sistema |
| Steam não tem download oficial por terceiros | no máximo "importar biblioteca", sem baixar |
| Editoras podem não publicar build Linux ARM | sem build aarch64 não há o que empacotar — e isso não é resolvível do nosso lado |

Sobre a última: é a limitação mais dura e a menos discutida. Um catálogo de apps
de PC não é um catálogo de apps ARM64 — sem build aarch64 não há o que empacotar.
E o acervo é o que existe: os apps deste repositório são **de PC ou de
interface**, não conteúdo vendável. Encher a loja depende do repositório de
jogos.

---

## 4. As quatro decisões — tomadas em 06/11/2026

### 1. Onde a loja roda, e em que stack

**No PC, como executável nativo em Rust + SDL2.** Um binário por sistema, gerado
pelo CI em runner nativo.

A medição veio antes da escolha. `egui`/`eframe` seria a escolha natural para uma
interface de PC — formulário, lista, rolagem —, mas `winit` exige
`libx11-dev`, `libxkbcommon-dev` e `libwayland-dev`, e **nenhum dos três está
nesta máquina de desenvolvimento**. SDL2 já está resolvido por
`scripts/compilar-launcher.sh`, e é a mesma stack do launcher.

Isso não é escolher o conhecido por preguiça. É que a objeção do launcher ao
`egui` ("desenho custom limitado") **não se transfere**: ela era sobre imitar um
console, com layout próprio e navegação por controle. Uma loja precisa de lista,
texto e botão — exatamente o que o renderer de primitivas já faz.

O que se perde: campo de texto nativo e IME. A consequência está na decisão
seguinte, e ela é boa.

### 2. `butlerd` — **não**. `curl` com retomada.

O `butlerd` é um daemon JSON-RPC do itch.io que faz download incremental por
blocos. Ele resolve um problema que **não temos**, e o número é medido:

```text
arcade-volleyball.giochi    81.408 bytes  (81 KB)
```

Baixar 81 KB de novo não é problema. O `butlerd` acrescentaria um daemon para
empacotar, supervisionar, versionar e explicar no suporte, para economizar zero.

| | butlerd | curl com retomada |
| --- | --- | --- |
| peças a empacotar e supervisionar | daemon + protocolo + estado | **nenhuma** |
| retomada de download interrompido | sim | **sim** (`-C -`) |
| ganho com 81 KB | zero | zero |
| ganho com 5 GB | grande | nenhum |

**A regra para reconsiderar, escrita para não ser redescoberta por intuição:
quando o catálogo tiver pacotes acima de ~500 MB.** Antes disso, é peça a mais.

`curl` e não uma crate de HTTP: ele existe nos três sistemas que a loja suporta
(Linux, macOS, e Windows desde a 10 1803). Trocar uma dependência de sistema **já
presente** por uma árvore de crates de TLS aumenta a superfície de atualização de
um binário que o usuário baixa e executa. O preço é traduzir código de saída em
mensagem, e é o que `baixador.rs` faz.

### 3. A chave: **três**, não uma

Esta era a pergunta mais importante, e a resposta está em
[§4.1](#41-a-segurança-três-perguntas-três-chaves).

### 4. A chave pública no rootfs — e por que ela não é o risco

A preocupação do dono do projeto foi: *"usarem essa chave para ter acesso aos
dados e roubarem os apps via rede"*.

**Uma chave pública não dá acesso a nada.** Ela só confere assinaturas: não
decifra, não abre catálogo, não emite licença, não autentica. Publicá-la na
imagem é o mesmo que publicar um cadeado aberto.

O risco real é outro, e tem nome:

| Risco | Consequência | Mitigação implementada |
| --- | --- | --- |
| **chave privada vaza** do servidor | qualquer um publica pacote "oficial" | `invalida_antes` no catálogo: tudo assinado antes do corte deixa de valer |
| **"autêntico" tratado como "comprado"** | um pacote copiado serve para todos | licença separada, amarrada ao aparelho |
| **catálogo trocado no meio da rede** | app do atacante aparece na loja | catálogo assinado; item sem assinatura válida não entra |
| servidor de pacote comprometido | binário diferente do publicado | SHA-256 do catálogo + assinatura Ed25519 do `.giochi` |

O segundo é o que realmente rouba jogo, e é o mais fácil de errar sem perceber.
É por isso que `pacote.rs` e `licenca.rs` são módulos diferentes, com tipos
diferentes: `PacoteVerificado` prova **origem** e nada mais;
`LicencaVerificada` prova **compra** e exige o aparelho.

---

## 4.1 A segurança: três perguntas, três chaves

```text
                     servidor (nunca no cliente)
                     ┌──────────────────────┐
                     │ chave de CATÁLOGO    │ assina a lista e os pacotes
                     │ chave de LICENÇA     │ assina "este aparelho pagou"
                     └──────────────────────┘
                                │ públicas
                                ▼
   PC (loja)                                    aparelho
   ┌────────────────────┐                      ┌──────────────────────┐
   │ verifica catálogo  │  ── baixa .giochi ─► │ verifica pacote      │
   │ verifica pacote    │  ── envia ─────────► │ verifica licença     │
   │ NÃO assina nada    │                      │ tem a privada DELE   │
   └────────────────────┘                      └──────────────────────┘
```

| Pergunta | Quem responde | Chave | Onde a privada vive |
| --- | --- | --- | --- |
| "veio da Giochi?" | assinatura do pacote | catálogo | servidor |
| "este aparelho pagou?" | licença | licença (**outra**) | servidor |
| "é este aparelho?" | identidade | par gerado **no aparelho** | aparelho, nunca sai |

### Por que a licença é o que impede a cópia

Copiar `pacman.giochi` e o arquivo de licença para o aparelho do vizinho não
funciona: a licença carrega a **chave pública do aparelho de origem**, e a
verificação compara com a do aparelho que está rodando.

```text
licença.aparelho == aparelho.base64()   → válida
senão                                   → OutroAparelho  (recusa)
```

Testado nos dois sentidos, em `licenca.rs`: `copiar_o_pacote_e_a_licenca_para_outro_aparelho_falha`.

### O que isto **não** garante

Não é DRM inquebrável, e não fingimos que seja. Quem tem root no aparelho pode:

- copiar a chave privada do aparelho junto com a licença;
- rodar `bin/pacman` direto, sem passar pelo launcher.

**Em aparelho que o usuário controla, qualquer trava no cliente é contornável.**
O objetivo é outro e mais honesto:

1. a **cópia casual** para, que é o que acontece de verdade;
2. a proteção real é o **pagamento no servidor** — o pacote só é liberado depois
   do webhook do provedor;
3. nenhuma chave privada viaja para o cliente, então vazar binário não vaza
   capacidade de emitir licença.

Gastar esforço em ofuscação aqui seria teatro. O que dá para fazer bem, foi
feito.

### Um aparelho sem relógio, e o piso que salva a licença

Medido no R35S em 06/11/2026: **o relógio diz 2017** (sem RTC) e **não há rádio
nem rede**, então ele nunca sincroniza. Com o relógio atrás da emissão, o
veredito era `NaoSei` — e `NaoSei` não libera. Consequência: **nenhuma licença
com prazo funcionaria nesse aparelho, jamais.**

A saída não é afrouxar a checagem. É usar um instante que **provadamente** já
passou: o `gerado_em` do **catálogo assinado**, que está sob a assinatura da
Giochi e cujo catálogo adulterado já foi recusado antes de chegar ali.

```rust
verificar_em(chave, aparelho, agora, piso_confiavel)  // agora = max(agora, piso)
```

Dois testes fixam o comportamento:

- relógio em 2017 **com** piso do catálogo → `Valida`; **sem** piso → `NaoSei`;
- piso **depois** do vencimento → `Expirada` (o piso não ressuscita licença
  vencida: ele diz "pelo menos este instante", não "agora é este instante").

### Cinco estados, não dois

`Veredito` tem `Valida`, `AssinaturaInvalida`, `OutroAparelho`, `OutroApp`,
`Expirada` e `NaoSei`. O último existe por um motivo concreto: **o aparelho liga
sem RTC** e o NTP corrige segundos depois. Sem hora confiável, uma licença
vencida parece válida e uma válida parece vencida.

`NaoSei` **não libera**. É a escolha conservadora: um verificador que aceita o que
não entendeu transforma qualquer falha de configuração em porta aberta. E licença
perpétua (`expira_em: None`) não depende do relógio — robustez de graça.

---

## 4.2 O pagamento: **o provedor faz o checkout e conta as instalações**

A pergunta do dono do projeto foi: *"não tem como o provedor do jogo dar ao
backend o meio de pagamento? Ex.: logado no itch.io e o site dá o meio de
pagamento."*

Tem — de **duas** formas, e a diferença entre elas decide se o jogo é vendável.

### As duas formas

| | **A. Provedor é a loja** (itch.io) | **B. Provedor é o caixa** (Lemon Squeezy, Paddle, Gumroad) |
| --- | --- | --- |
| quem faz o checkout | o itch.io | o provedor |
| quem cuida de imposto e nota | o itch.io | o provedor (é *merchant of record*) |
| como se sabe que comprou | `GET api.itch.io/games/{id}/ownership` | chave de licença |
| credencial | a **API key do usuário** | a chave de licença |
| **vínculo com o aparelho** | **nenhum** | **sim**, `activation_limit` por instância |
| preço e catálogo | do itch.io | **nossos** |
| backend nosso | não precisa | **não precisa** |

### Por que (A) não resolve, mesmo funcionando

O itch.io tem a API e ela funciona: `game:view:ownership` responde "esta conta
possui este jogo". Mas a credencial é **a conta do usuário**. Quem compartilhar a
API key compartilha a biblioteca inteira, em qualquer aparelho — e não há o que
verificar contra isso, porque o itch.io responde "o usuário possui", nunca "o
aparelho possui".

É um **verificador de posse**, não um vínculo. Para um portátil de mão, é a
diferença entre vender e não vender.

Está implementado assim mesmo (`provedor::ItchIo`), porque serve para jogo grátis
e para conteúdo de terceiro — e porque dizer "não dá" sobre algo que dá seria
mentira. O que não se pode é chamar isso de proteção.

### Por que (B) resolve, e sem backend

A API de licença do Lemon Squeezy tem `activation_limit` e `activation_usage` **no
servidor deles**, e cada ativação cria uma *instância* com nome. Nós passamos a
chave pública do aparelho como nome da instância. Esgotado o limite, a resposta é:

```json
{ "activated": false, "error": "This license key has reached the activation limit." }
```

Isso é **contagem de instalações aplicada por terceiro** — exatamente o que um
backend nosso faria, sem um backend nosso. É o modelo escolhido.

```text
1. usuário compra no checkout do provedor (cartão, PIX do provedor, boleto)
2. o provedor emite uma chave de licença com limite N
3. na loja, o usuário digita a chave
4. a loja chama /v1/licenses/activate com instance_name = "giochi-<8 chars da chave do aparelho>"
5. o provedor conta a instalação; recusa se passar do limite
6. a ativação fica gravada em disco, com prazo de revalidação
```

O passo 5 é a resposta à pergunta "e se copiarem para o vizinho?". A resposta não
está no nosso código: está no servidor de quem vendeu.

### O que continua na loja, e não no provedor

| Item | Onde |
| --- | --- |
| preço, catálogo, descrição, ano | **nosso** catálogo assinado |
| assinatura do `.giochi` (é da Giochi?) | nossa chave de catálogo |
| de onde baixar | nosso CDN |
| **"este aparelho pagou?"** | **o provedor**, via limite de instâncias |
| imposto, nota, reembolso | o provedor |

### Cinco estados, de novo

`Situacao` tem `Ativa`, `NaoAtivada`, `Invalida`, e `NaoSei`. O último é para
falta de rede, e **não** invalida: punir quem está sem sinal com "sua licença é
falsa" é o erro oposto ao de aceitar tudo.

`Ativacao::revalidar_em` existe porque a licença pode ser desativada no painel do
provedor (reembolso, fraude). Lemon Squeezy: 30 dias. itch.io: 7 — lá não há
limite de instâncias, então revalidar é a única chance de perceber.

### O que ainda falta para cobrar

| Item | Estado |
| --- | --- |
| cliente da License API | **escrito e testado** (HTTP real contra socket local) |
| conta no provedor, produto cadastrado | **não existe** — é do dono do projeto |
| tela para digitar a chave | **não** — hoje é `--ativar <chave>` na linha de comando |
| revalidação periódica automática | **não** — o campo de prazo existe, o agendador não |

E a limitação honesta de sempre: quem tem root no aparelho edita o arquivo de
ativação. A proteção real é o limite no servidor do provedor, não um cadeado no
cliente.

---

## 4.2.1 O pagamento: a loja não vê cartão

**PIX é o caminho principal.** O pagamento é um *pedido* — uma string que a loja
mostra sem manipular credencial nenhuma.

**Cartão vai para checkout hospedado**, aberto no navegador. O dado do cartão
nunca passa pelo processo da loja. Não é preciosismo: implementar formulário de
cartão significa assumir PCI-DSS SAQ D; redirecionar significa SAQ A. É a
diferença entre uma auditoria e nenhuma.

O desenho é o mesmo nos dois casos:

```text
1. loja   ── cria pedido ──────────────────────────►  backend
2. backend ── cria cobrança ───────────────────────►  provedor (PIX/Stripe)
3. loja   ◄── código PIX / URL de checkout ───────  backend
4. usuário paga
5. provedor ── webhook ────────────────────────────►  backend
6. loja   ── "já caiu?" ───────────────────────────►  backend
7. loja   ◄── licença ASSINADA (amarrada ao aparelho)
8. loja   ── baixa pacote, verifica, envia ao aparelho
```

O passo 7 é o único que produz `Estado::Pago`, e o tipo garante: `Pago` carrega
uma `LicencaAssinada`, que só existe com a chave do servidor. **O cliente não
consegue se declarar pago** — não é disciplina, é o compilador.

Teste que prova: `a_tela_de_pagamento_nao_se_declara_paga` aperta "Já paguei" dez
vezes e exige que o pedido continue em `Aguardando`.

### O que falta para cobrar de verdade

| Item | Estado |
| --- | --- |
| cliente do backend | **não escrito** — a loja hoje tem catálogo e demonstração |
| provedor (PIX/Stripe) | **não integrado** — exige conta, credencial e backend |
| webhook de confirmação | **do backend**, que não existe |
| contrato de API | **não escrito** — é o próximo documento |

Nada disso é deste repositório sozinho: cobrar exige CNPJ, conta no provedor e um
servidor. O que dá para fazer aqui — e está feito — é o **cliente correto** para
esse backend e o modelo de dados que ele vai usar.

---

## 4.3 A licença no aparelho: quem confere

O verificador de pacote já roda no aparelho (`verificador-ed25519`, §18 do
AGENTS). Falta o mesmo para licença, e falta o **launcher consultar**:

```text
launcher ── app tem licença válida? ── sim ──► lança
                                     └─ não ─► explica e oferece comprar
```

O binário de licença é o mesmo formato e a mesma `libcrypto`, então é trabalho
pequeno. Falta decidir **onde a chave pública de licença mora** — e é a mesma
pergunta já enviada ao Giochi System sobre `loja-publica.pem`.

---

## 4.4 Como a lista de apps é preenchida

**Não é escrita à mão em lugar nenhum.** É o resultado de um pipeline, e cada
etapa deixa um artefato que se pode conferir:

```text
app/<slug>/                     src/, metadata.json, capa.png, forge.json
     │
     │  node scripts/empacotar.mjs app/<slug> --saida dist/pacotes
     ▼
dist/pacotes/<slug>.giochi      pacote assinado
                .sig            64 bytes crus
                .manifest.json  sha256, versão, tamanho
     │
     │  node scripts/gerar-catalogo-loja.mjs --pacotes dist/pacotes
     ▼
dist/loja/catalogo.json         lista assinada por uma **segunda** chave
     │
     │  upload para o CDN
     ▼
loja no PC  ──►  aparelho
```

Quem publica um jogo roda **dois comandos**. Não existe tabela em banco para
editar e esquecer, nem JSON de catálogo mantido a olho — foi assim que o catálogo
do aparelho já ficou desatualizado neste projeto, com o usuário vendo um jogo só
depois de dois instalados.

### O que o gerador se recusa a fazer

| Situação | O que acontece | Por quê |
| --- | --- | --- |
| pacote sem `.sig` | fica de fora, código de saída 1 | anunciar pacote que ninguém verifica é pior que não anunciar |
| `.sig` com 89 bytes | fica de fora, com a mensagem do tamanho | é base64 gravado como texto; a assinatura não vale |
| sha256 do manifesto ≠ arquivo | fica de fora | o comprador receberia "download corrompido" e o defeito estaria aqui |
| sem `--url-base` | URL relativa **e aviso** | não inventa host: um host errado é um 404 para todo mundo |
| URL em `http://` | nunca gerada | a própria loja recusa `http://` |

### Metadados do item: de onde vêm

| Campo | Origem |
| --- | --- |
| `slug`, `titulo`, `versao`, `tamanho`, `sha256` | do pacote — **nunca digitados** |
| `preco` | `--preco <slug>=<centavos>`, ou `price_cents` no metadata |
| `ano` | `--ano <slug>=<ano>`, ou `releaseYear` do metadata |
| `descricao` | `--descricao`, ou `description` do metadata |
| `chave_pacote` | a pública do catálogo (jogo da Giochi) ou a do desenvolvedor |
| `url` | `--url-base` + nome do arquivo |

Preço fica em **centavos**: `1990` é `R$ 19,90`. Ponto flutuante em dinheiro
produz centavo que aparece e desaparece, e o bug só é notado na reclamação.

### O contrato que já quebrou uma vez

A mensagem assinada é montada **duas vezes**: no Rust (que verifica) e no JS
(que assina). Na primeira execução o Rust escrevia `item=<slug>|…` e o JS
`item|<slug>|…` — um caractere, e o catálogo assinado **nunca** verificava, com a
mensagem "assinatura inválida — não foi a Giochi", que manda procurar no lugar
errado.

A defesa é o literal fixo nos dois lados:

```rust
// catalogo.rs — a_mensagem_bate_byte_a_byte_com_o_literal_do_gerador_js
"giochi-catalogo-v1\ngerado=1700000000\ninvalida_antes=-\nitem=b|B|0|100|BRL|...\n"
```

```js
// tests/catalogo-loja.test.mjs — a mensagem bate byte a byte com o literal do Rust
"giochi-catalogo-v1\ngerado=1700000000\ninvalida_antes=-\nitem=b|B|0|100|BRL|...\n"
```

Divergir passa a ser impossível sem reprovar um dos dois. E há o caminho de
diagnóstico: `giochi-loja --catalogo x.json --mensagem-catalogo` imprime os bytes
que o binário usa.

---

## 4.5 O layout: itch.io como **referência visual**, não como integração

A referência é o itch.io, e ela é de **desenho**: barra lateral estreita com
navegação, grade de cartões com capa, título e preço embaixo. Nada mais.

O que **não** existe e não vai existir neste caminho:

| Item | Estado |
| --- | --- |
| OAuth no itch.io | não — a loja é da Giochi |
| `butler`/`butlerd` | não — ver decisão 2 (pacotes de 81 KB) |
| API do itch.io | não — não há compra por API de terceiros |
| qualquer chamada de rede ao itch.io | **nenhuma** |

Ou seja: nenhuma credencial, nenhum download, nenhuma dependência. O itch.io
empresta a **forma**; a lista vem do catálogo assinado da Giochi, e o dinheiro
passa pelo provedor que a Giochi contratar.

### A grade é decidida em um lugar só

`grade_para(espaco, cartao)` mora no núcleo e é usada **pelo desenho e pela
navegação**. Num layout de grade, `↓` desce uma **linha** (não um item) e `←`/`→`
param no fim da linha. No launcher este projeto já teve o bug oposto: navegação
supondo 4 colunas enquanto a tela calculava 2 — a seta para baixo não ia a lugar
nenhum e a para a direita pulava na diagonal, sem erro nenhum.

Aqui são 11 testes, incluindo um de **propriedade** (nenhuma tecla produz índice
fora da lista, em nenhuma grade, com qualquer total) e um que reprova se `↓`
voltar a andar 1.

### As capas são desenhadas, e o motivo é medido

O SDL2 puro lê BMP, não PNG; ler PNG exigiria `SDL2_image` (mais uma biblioteca
para empacotar nos três sistemas). E a `capa.png` do pacote só existe **depois**
do download, enquanto a grade desenha antes disso.

Então a capa é derivada do slug: matiz, matiz do detalhe e deslocamento da faixa,
tirados de bytes diferentes de um FNV-1a. Determinística — a mesma slug dá sempre
a mesma arte, e `DefaultHasher` do Rust **não** serviria porque não é estável
entre versões do compilador.

A colisão foi medida de verdade em 06/11/2026, com o catálogo da época: `volley`
e `painel` caíam na **mesma matiz** (116) — com 12 itens, ~23 % de chance por
aniversário. Com os sete slugs de hoje as matizes são
`112, 116, 119, 137, 142, 207, 209` e não há colisão, mas isso é sorte do
conjunto, não da função.

Por isso a cor não é o único diferenciador: há o deslocamento e as iniciais do
título, e o teste exige que o **conjunto** seja único. Um teste separado
*documenta* a colisão da matiz sozinha, para ninguém "consertar" isso achando que
é bug.

Caminho para arte de verdade, quando houver: `SDL2_image` + cache local da capa
baixada, e esta função passa a ser o *fallback* de item sem arte.

---

## 5. Estado, medido em 06/11/2026 e recontado em 01/12/2026

| Peça | Estado |
| --- | --- |
| Núcleo (catálogo, chave, licença, pedido, pacote, baixador, grade, http, provedor) | **100 testes**, sem SDL |
| Interface (SDL2, 3 seções, capa procedural) | **43 testes** + prova de quadro |
| `app/pc/store` (CLI do PC) | **19 testes** Python: catálogo, espaço, sideload, cópia |
| `app/pc/forge` (empacotador) | **58 testes** Python |
| Cliente da License API | **escrito**: HTTP real contra socket local, com os JSON da documentação |
| `--ativar` | **executado**: chave válida → exit 0; inválida → exit 3; curta → exit 3 |
| Gerador de catálogo assinado | **9 testes** JS, e o Rust **verifica** o que ele produz |
| Layout em grade | **medido**: `down` de 0 vai a 3 (uma linha), não a 1 |
| `--dump-frame` / `--teclas` | **executado**: quadro de 3.587.254 bytes, navegação muda o quadro |
| Build Linux, Windows e macOS | **executado no CI**, run `42222562164`: quatro jobs verdes |
| Tamanho por sistema | linux 280.621 · macos 241.678 · windows 202.296 bytes |
| Desenho nos três | **provado**: quadro de tamanho exato em cada runner |
| Emissão de licença (ferramenta de teste) | **executado**: emite e **confere** o que emitiu |
| Gerador de catálogo | **existe**: `scripts/gerar-catalogo-loja.mjs` |
| Conta no provedor (Lemon Squeezy / Paddle) | **não existe** — do dono do projeto |
| Tela para digitar a chave | **não** — hoje `--ativar <chave>` |
| Licença validada no aparelho | **não** — só no PC |

## 6. O que este documento não promete

Não promete cobrança funcionando: sem backend e conta no provedor, não há
pagamento. O que existe hoje é o **cliente** — catálogo assinado, licença amarrada
ao aparelho, verificação de pacote, baixador com retomada — e a interface que o
mostra. A parte que não existe está listada como ausente, com o motivo.
