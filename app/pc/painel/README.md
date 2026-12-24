# Giochi Painel

Interface web **local** do computador: mostra os aparelhos reais, diz se um app
roda neles, empacota e assina o `.giochi`.

Existe porque as duas ferramentas de PC (`forge` e `store`) são de linha de
comando, e conferir à mão o que elas respondem — num terminal, com `--json`,
lendo código de saída — não é o que um usuário faz. O painel não reimplementa
nada: ele **chama** o forge e o store.

```bash
app/pc/painel/bin/giochi-painel          # abre em http://127.0.0.1:8710
app/pc/painel/bin/giochi-painel --porta 9000 --sem-navegador
```

## O que ele faz

| Ação | Quem executa |
| --- | --- |
| listar aparelhos e o display utilizável | `giochi_forge.profile` |
| classificar um app num aparelho | `giochi_forge.classify` |
| empacotar + assinar `.giochi` | `giochi_forge.package` |
| listar pacotes de uma pasta | `giochi_store.catalogo` |
| ficha: manifesto e membros do `.giochi` | `giochi_store.catalogo.validar` + `tarfile` |
| achar o console conectado | `giochi_store.destino` |
| **enviar** um `.giochi` ao console | `aparelho.sh instalar-pacote` (SSH) ou `giochi_store.cli.instalar` (cartão) |
| **importar do itch.io**: biblioteca, filtro arm64, `.giochi` sem `.sig` | `giochi_store.itch` + `giochi_forge.package` |
| **instalar emuladores de terceiro** (RetroArch, PPSSPP, cores) no console | catálogo `giochi_store.emuladores.json` + `aparelho.sh emulador <id>` |
| **estado dos emuladores** em `/user` | `POST /api/console/emuladores` com `apenas_estado` = marcadores lidos por SSH |

## Layout

A página tem **topo fixo** com o estado (`#status`) à direita, **navegação
lateral** por âncoras e o conteúdo em cartões:

- **Console conectado** abre a página — é o destino de tudo (envio, PortMaster,
  emuladores) — com o formulário à esquerda e o resultado à direita;
- **Pacotes (.giochi)** e **Publicar um app** dividem a linha em telas largas;
- **itch.io** e **Emuladores e PortMaster** ocupam a linha inteira, com os
  emuladores numa grade de cartões;
- explicações longas ficam em `<details>` fechados, sem esconder campos nem
  botões.

Abaixo de 1340 px os cartões viram uma coluna e abaixo de 900 px a navegação
lateral vira uma faixa de atalhos. O `app.js` só troca o conteúdo dos
`<div id="...">`; nenhum id ou botão mudou de nome.

## Enviar: copiar não é instalar

O botão **Enviar** tem dois modos, e a diferença é a que a interface precisa
deixar clara:

| Modo | O que faz | Instala? |
| --- | --- | --- |
| `ssh` | `aparelho.sh instalar-pacote`: verifica → envia → **extrai** → republica o catálogo | **sim**, na hora |
| `cartao` | copia o `.giochi` para `<cartão>/games` | só quando o aparelho rodar o `instalar-do-cartao` |

Copiar o `.giochi` sozinho **não instala**: o launcher procura *diretórios* em
`/user/games`, e quem transforma o pacote em diretório é o `extrair-pacote.sh`.
Medido em 01/12/2026 — a interface prometia instalação e entregava um arquivo
parado.

**E o modo cartão não se completa no boot.** A mensagem antiga dizia "o aparelho
extrai no próximo boot", e isso é falso: o `Giochi System` não tem serviço de
init que leia `.giochi`, e o `instalar-do-cartao` é um comando do **PC**
(`scripts/aparelho.sh`). O arquivo fica em `games/` para sempre. A mensagem agora
diz o que acontece e nomeia o comando que instala.

O modo `ssh` precisa do repositório (o `.pyz` não leva `scripts/aparelho.sh`) e
recusa com mensagem própria quando roda empacotado. O alvo vem de `GIOCHI_DEVICE`
— a **mesma** variável que o `aparelho.sh` consulta; o painel não inventa uma
segunda forma de escolher o console.

Falha de envio é **HTTP 200 com `ok: false`**: o pedido estava certo e o console
não respondeu, e a saída do comando é o que a tela precisa mostrar. Erro de
entrada (arquivo ausente, modo inválido) é 400.

## Por que só em `127.0.0.1`

O servidor escuta apenas no loopback e **confere o cabeçalho `Host`** contra
`127.0.0.1`, `localhost` e `[::1]`. Sem essa checagem, uma página qualquer na
internet poderia resolver um domínio para `127.0.0.1` e falar com o painel
(*DNS rebinding*) — a origem da requisição não protege nada nesse cenário.

Caminhos estáticos recusam `..` antes de tocar no disco. Foi testado com
`/%2e%2e/%2e%2e/etc/passwd` e `/..%2f..%2fetc%2fpasswd`: 404 nos dois.

## Estrutura

```text
src/giochi_painel/
├── acoes.py      # o que acontece (sem HTTP) — é o que os testes cobrem
├── servidor.py   # http.server, Host, estáticos, rotas
├── __main__.py   # argparse, --porta, --sem-navegador
└── estatico/     # index.html, estilo.css, app.js — sem framework
```

A separação `acoes` × `servidor` é de propósito: o que pode estar errado é
**o que acontece** (classificar, empacotar), não o roteamento. Os testes de
`acoes` rodam sem abrir socket; os do servidor sobem um de verdade em porta
efêmera.

## Os estáticos vêm por `importlib.resources`

Não por `Path(__file__)`. No `.pyz` (pacote de PC, um arquivo só) não existe
diretório ao lado do módulo: `__file__` aponta para dentro do zip e
`Path.exists()` devolve `False`. Com `Path`, o painel empacotado serviria **404
na própria página** — e só depois de distribuído alguém descobriria.

E o nome do pacote é **literal** (`resources.files("giochi_painel")`), não
`__package__`: em Python 3.9 o `zipimport` carrega por `load_module()` legado e
deixa `__package__` como `None`, então `files(None)` estoura. Só no `.pyz`, só
no piso — o 3.12 preenche a variável e esconde o problema.

## Empacotamento

```bash
node scripts/empacotar-pc.mjs --app painel --saida dist/pc
python3 dist/pc/giochi-painel.pyz
```

O `.pyz` do painel leva **três** pacotes: `giochi_painel`, `giochi_forge` e
`giochi_store`. Num zip não há `PYTHONPATH`, então os três têm de estar dentro
dele — é o que `extras` declara em `scripts/empacotar-pc.mjs`.

## Testes

```bash
bash scripts/testar-apps-pc.sh --painel
```

51 testes. Eles cobrem, entre outras coisas, duas regressões de 06/11/2026 que
só apareceram quando o painel chamou o forge de verdade:

- `sign_package` exige `version` (keyword-only). Sem ela o pacote saía **sem
  manifesto**, e o erro era um `TypeError` virando 500 no navegador;
- o `.sig` tem de ter **64 bytes crus** e o manifesto tem de **apontar o
  arquivo**, não carregar base64 — senão o `openssl pkeyutl -verify -rawin
  -sigfile` do outro lado recusa o pacote.
