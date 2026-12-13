# PortMaster — a loja e os ports na aba Apps

> Implementado em 26/11/2026. Responde ao **pedido de PortMaster** registrado
> nas issues #2–#5 deste repositório (as #3, #4 e #5 eram duplicatas da #2; a #5
> foi fechada como `NOT_PLANNED` e as #3/#4 apagadas).
>
> **A #2 foi respondida em 27/11/2026**, ponto por ponto: o pedido 1 (wrapper em
> `/user/apps`) está feito, com quatro divergências em relação à forma sugerida
> — `entrypoint` tem de começar em `bin/`, o `metadata.json` precisa dos seis
> campos obrigatórios, a marca `.portmaster-port` é o que permite podar sem
> tocar no que não é nosso, e o `--rodar` só funciona porque o launcher morre de
> `SIGTERM` (§3b). O pedido 3 está feito **no aparelho** (§3c) e **no PC**
> (`app/pc/store`, §7): o PortMaster está declarado no manifesto de terceiro, com
> URL e SHA-256 medidos do artefato publicado. O pedido 2 (`args` no `Alvo` e
> aba "Ports" própria) foi recusado por ora, com o custo de cada caminho medido.
>
> Guia do sistema: `docs/evaluacao-portmaster.md` e `docs/entrada-para-equipes.md`
> no **GIOCHI-SYSTEM** (somente leitura — §1.1 do `AGENTS.md`).

## 0. Créditos — de quem é o quê

**O PortMaster é obra da comunidade [PortsMaster][pm]**, não deste repositório.
A loja, o catálogo de ports, o trabalho de portar cada jogo e os ports em si são
deles; a maior parte é software livre e os ports são **gratuitos**.

O que este repositório escreveu é uma coisa só: o `giochi-ports`, um invólucro de
~370 linhas de `sh` que roda o PortMaster dentro do `bubblewrap` com o rootfs
somente-leitura — porque ele baixa `.zip` **sem assinatura** e executa o `.sh` de
dentro como root. O invólucro não substitui nem reimplementa nada: ele chama o
`pugwash` deles.

O crédito é gravado onde não depende de alguém lembrar:

| Onde | O que diz |
| --- | --- |
| cartão da loja na aba Apps | título **PortMaster** |
| `metadata.json` do cartão | `developer` lido do `gameinfo.xml` do próprio pacote (`Community`, medido no R35S) e `licenseUrl` para o projeto |
| script do cartão | o bloco `CRÉDITOS`, com a URL |
| cartão de cada port | `developer` = **quem portou**, lido do `port.json` |

A URL não é de memória: `github.com/PortsMaster/PortMaster-New` e
`.../PortMaster-GUI` aparecem **dentro do pacote instalado** (medido com `grep`
no R35S em 26/11/2026).

[pm]: https://github.com/PortsMaster/PortMaster-New

---

## 1. O que o PortMaster faz e onde ele instala

O PortMaster é uma loja de ports que roda **no aparelho**, em `/user/ports`:

```text
/user/ports/<nome>.sh   + /user/ports/<nome>/     ← o instalado pela GUI
/user/ports/<dir>/<nome>.sh                       ← o feito à mão
```

O nome do diretório e o do arquivo **não coincidem sempre** (`FORM.sh` mora em
`form/`, `stardewvalley/StardewValley.sh`). A comparação é sem caixa, e é o que
o `giochi-ports --rodar` já faz.

O launcher varre `/opt|/user/{games,apps}` (§6.9 do `AGENTS.md`). Um port
instalado pela GUI ficaria **invisível**: existe no disco e em nenhum cartão.

---

## 2. O que foi implementado

`app/device/launcher/crates/ui-sdl/src/portmaster.rs`, compartilhado por `#[path]` com
o Star Dust. Na abertura — e antes da detecção — o launcher:

1. lista `/user/ports` (os dois layouts, ignora `PortMaster/` e nomes ocultos);
2. para cada port, escreve um pacote de app em `/user/apps/<slug>/`:

```text
/user/apps/portmaster-form/
├── .portmaster-port          # marca: "FORM" — só o que tem esta marca é podado
├── metadata.json             # kind: app, entrypoint: bin/portmaster-form
└── bin/portmaster-form       # 755, exec giochi-ports --rodar "FORM"
```

3. apaga os cartões marcados cujo port sumiu.

O slug é `portmaster-<nome normalizado>` e **nunca** começa com `launcher`, então
não cai na poda de tema (§8 do `AGENTS.md`). Nome sem nenhum ASCII recebe um
sufixo FNV-1a determinístico.

**Carimbo, como o sistema pediu no pedido de 03/12/2026:** adotado em
`659eb25` (26/11/2026), com a loja em `34bb29e` e a morte por `SIGTERM` em
`985f968`; medido no R35S em 26/11/2026 e conferido no X55 em 01/12/2026
(imagem `main-6831a69`). O wrapper (`/usr/bin/giochi-ports`) é do
`GIOCHI-SYSTEM` e já traz as três correções: `PYSDL2_DLL_PATH`, limpeza do
`.pugwash-reboot` e `garantir_home` (§17, pedidos 6 e 9).

### Por que no launcher, e não num script do PC

Quem instala o port é a GUI **no aparelho**, sem PC por perto. A GUI roda com o
KMSDRM livre — o launcher não pode estar no ar — e o `giochi-init` reinicia o
launcher quando ela sai. Portanto o launcher é a única peça que está no
aparelho, sobe logo depois da instalação e já sabe lançar um app sem argumentos.

### Por que `entrypoint` em `bin/` e não na raiz

O pedido original sugeria `entrypoint: "<slug>"` na raiz do app. **Não
funciona**: o detector recusa `entrypoint` que não comece em `bin/` — medido no
R35S em 26/11/2026:

```text
catálogo: /user/apps/portmaster-form: entrypoint inválido no metadata.json
          (`portmaster-form` (precisa começar em bin/)) — fora do catálogo
```

O layout que funciona é `bin/<slug>`, e é o que o módulo escreve.

---

## 3. O caminho do lançamento, sem mudar o `Alvo`

`Alvo` continua sem `args`: o launcher executa o `entrypoint` com `cwd` na pasta
do app e **sem argumentos** (`docs/integracao.md` §4). A escolha do port vai
dentro do script gerado:

```sh
#!/bin/sh
exec giochi-ports --rodar "FORM"
```

`giochi-ports` resolve o resto: acha o `.sh` nos dois layouts, confere o DRM,
roda dentro do `bwrap` com o rootfs somente-leitura e devolve ao sair.

**O marcador de DRM não é criado nesse caminho**, e isso é de propósito: o
launcher destrói o `Painter` antes do `spawn` (§6.8), então quando o filho chega
não há processo com `card0` aberto. Criar `/run/giochi/dev-free-console` ali
seria mentir para o `giochi-init` sobre um console que está livre — se o port
morresse com o marcador, o launcher não voltaria.

---

## 3b. Por que o cartão não abria — e a correção de 26/11/2026

A primeira versão **funcionava no papel e não abria o FORM**. Medido no R35S:

```text
sistema: iniciando portmaster-form (/user/apps/portmaster-form/bin/portmaster-form)
giochi-ports: rodando FORM.sh (de /user/ports)
giochi-ports: liberando o DRM: parando o PID 5881 (o launcher) — o supervisor o trará de volta ao sair
```

E o FORM nunca aparecia. A tela ficava onde estava, sem mensagem nenhuma.

### A causa, em três elos

1. **O `giochi-ports` pergunta "o DRM está livre?" lendo `/proc/*/fd`** atrás de
   `/dev/dri/card0` — não pergunta quem tem o *master*. Basta um descritor
   aberto para ele concluir que o launcher está com a tela.
2. **O launcher mantinha `card0` aberto**, mesmo depois de `App::encerrar()`
   soltar o `Painter` e devolver o *master*. Quem segura o descritor é o driver
   gráfico (`libmali`) carregado pelo renderer `opengles2`, e ele só fecha quando
   o processo morre. **Soltar o `VideoSubsystem` do SDL não resolve** — foi a
   primeira correção tentada, e a medida mostrou que o fd continuava:
   `1 descritor(es) ... 3 -> /dev/dri/card0`.
3. **O launcher não morria com `SIGTERM`.** O SDL instala um handler que só
   posta `SDL_QUIT` na fila de eventos, e durante o filho ninguém bombeia essa
   fila. O `giochi-ports` esperava 6 s, desistia, removia o marcador e saía.

O terceiro elo é o que o **próprio `giochi-ports` documenta**: ele manda
`SIGTERM` de propósito porque o `giochi-init` zera a cota de reinício em saída
por sinal, e conta com o supervisor para devolver a interface quando o port
terminar. O lado do app é que não cumpria a parte dele.

### A correção, no app

`system::lancar_com_saida` arma um handler de `SIGTERM` durante a espera do
filho; quando o sinal chega, ele **repõe o handler padrão e se reergue**
(`raise`), morrendo por sinal de verdade — `exit(143)` contaria como queda e
gastaria a cota de cinco. O filho fica órfão e vivo, que é o desejado: o port
assume a tela, e o supervisor devolve o launcher quando o marcador some.

O log diz o que aconteceu, com a medida que explica o pedido:

```text
sistema: SIGTERM durante portmaster-form — saindo para quem pediu devolver a
  interface (1 descritor(es) de /dev/dri neste processo: 3 -> /dev/dri/card0)
```

Fora da janela do filho, o comportamento do SDL continua o de antes: o handler é
restaurado assim que o app termina normalmente.

### Verificação (R35S, 26/11/2026)

| Passo | Resultado |
| --- | --- |
| abre o cartão pelo caminho do botão A | o launcher **sai por `SIGTERM`**, como o `giochi-ports` pede |
| o port | `FORM video: opengles2 renderer, vsync on` — GPU de verdade, dentro do `bwrap` |
| durante o port | `/run/giochi/dev-free-console` presente (o supervisor não devolve no meio) |
| o usuário sai do FORM | `giochi-ports` sai, **o marcador some** |
| depois | o supervisor sobe o launcher, com `card0` aberto — a interface volta sozinha |
| app comum (`musica`) | abre, termina e o launcher volta: a correção não mudou esse caminho |

Teste que prende a correção: `sigterm_arma_no_lancamento_e_e_anotado`, em
`system.rs`. Ele falha se o `sigterm::instalar()` sair de `lancar_com_saida`
(conferido revertendo de propósito), e roda em **um** teste só porque `SIGTERM` é
global ao processo: dois testes que armam e restauram o handler em paralelo fazem
o `raise` de um pegar o handler padrão do outro e **a suíte morre com sinal 15**.

## 3c. A loja do PortMaster também é um app

Antes disto, a GUI do PortMaster só abria por SSH: o usuário do aparelho não
tinha como instalar um port. Agora ela tem cartão próprio na aba Apps.

```text
/user/apps/portmaster/
├── .portmaster-port      # marca: "#loja-portmaster"
├── metadata.json         # kind: app, entrypoint: bin/portmaster, category: Loja
└── bin/portmaster        # 755 — exec giochi-ports --liberar-drm
```

Diferenças em relação ao cartão de um port, e o motivo de cada uma:

| | port | loja |
| --- | --- | --- |
| script | `giochi-ports --rodar "<nome>"` | `giochi-ports --liberar-drm` |
| por quê | rodar um jogo já instalado | abrir a GUI, que precisa pedir a tela |
| marca | o nome do port | `#loja-portmaster` — sentinela, para a poda não confundir com um port |
| contagem no log | entra em `N port(s)` | aparece como `; loja: PortMaster` |

`--liberar-drm` é o modo que o próprio `giochi-ports` documenta ("para o
launcher, abre a GUI, e o devolve"): ele cria o marcador, manda `SIGTERM` no
launcher, espera o `card0` liberar e sobe a GUI; ao sair, remove o marcador e o
`giochi-init` devolve a interface. Só funciona porque o launcher passou a morrer
de `SIGTERM` (§3b).

### Duas coisas que o cartão precisa fazer, e por quê

O `giochi-ports` roda `python3 ./pugwash` direto. O caminho **oficial** do
PortMaster (`PortMaster.sh` → `utils/pm_launch.txt`) faz duas coisas antes, e
sem elas a loja não abre — as duas foram medidas no R35S em 26/11/2026:

| Falta | Sintoma | Por quê |
| --- | --- | --- |
| `PYSDL2_DLL_PATH=/usr/lib` | `SDLError: … No available video device` | sem a variável o `pysdl2` carrega o SDL2 de `exlibs/` do pacote, que não tem KMSDRM. É o `pm_hook_gui_env` deles |
| apagar `.pugwash-reboot` | abre e **fecha na mesma hora**, sem mensagem | o `pugwash` lê esse arquivo **depois** de inicializar o SDL e, se ele existe, pula o `pm.run()` e retorna 0. É o pedido de "reinicie-me" do auto-update. O `pm_launch.txt` apaga antes de cada execução |

O arquivo estava em `/user/ports/PortMaster/.pugwash-reboot` **desde 20/11** (de
uma execução anterior da GUI) e a loja nunca abria. É a mesma família do
marcador de DRM: estado que sobra de uma execução e mente sobre a próxima.

O cartão gerado faz as duas coisas antes do `exec`. O laço de reexecução do
`pm_launch.txt` (para quando o `pugwash` pede reinício de verdade) **não** foi
reproduzido: aqui, um pedido de reinício exige que o usuário feche e abra a loja
de novo — um toque, e evita repetir a dança do DRM no meio de um app.

**As duas passaram a existir também no `/usr/bin/giochi-ports`** — o pedido 6 de
[`issues-para-outros-repos.md`](issues-para-outros-repos.md) foi atendido, medido
em 27/11/2026 na imagem `main-37e08b19` (`PYSDL2_DLL_PATH=/usr/lib` na linha 235,
`rm -f "$PUGWASH_REBOOT"` na 254). O cartão **mantém a cópia** e as duas são
idempotentes (`VAR=valor` não acumula, `rm -f` de arquivo ausente é no-op): é o
que faz o cartão abrir numa imagem anterior à correção, sem que ninguém precise
saber qual imagem está no cartão. Não é contorno de defeito vivo — se um dia
divergirem, quem manda é o wrapper, e o teste do cartão é o que avisa.

### Medido no R35S em 26/11/2026

```text
catálogo: 4 jogo(s) e 3 app(s) detectado(s) em ...   ← era 2, agora inclui a loja
sistema: iniciando portmaster (/user/apps/portmaster/bin/portmaster)
giochi-ports: liberando o DRM: parando o PID 1557 (o launcher) — o supervisor o trará de volta ao sair
sistema: SIGTERM durante portmaster — saindo para quem pediu devolver a interface
```

Com as duas correções, amostrado com relógio de verdade: a GUI ficou **de t=15 s
a t=99 s** no ar (a janela inteira do teste), com o marcador do supervisor
presente, o launcher morto, `pugwash` vivo e **zero** erro de vídeo. Antes:
`No available video device` (sem a variável) e saída imediata (com o marcador
velho).

Quando a GUI termina, `giochi-ports` encerra, o marcador some e o supervisor
devolve o launcher com o DRM — medido: `19698 ppid=4177` com `card0` aberto. As
passadas seguintes de `--sincronizar-ports` dizem `2 igual(es)` — não reescreve,
que é o comportamento certo num cartão SD.

## 4. Medido no R35S em 26/11/2026

Imagem `e0d74e6` (com `GIOCHI_WITH_PORTMASTER=1`), port `FORM` instalado:

| Passo | Resultado |
| --- | --- |
| `--sincronizar-ports` com um port | `1 novo(s)` |
| segunda passada | `1 igual(es)` — não reescreve (é cartão SD) |
| port removido do disco | `1 removido(s)` e o cartão some |
| port devolvido | `1 novo(s)` de novo |
| detecção com o cartão | `4 jogo(s) e 2 app(s)` |
| `--lancar portmaster-form` (o mesmo campo do botão A) | `sistema: iniciando portmaster-form (...)`, `giochi-ports: rodando FORM.sh (de /user/ports)` |
| o port dentro do sandbox | `FORM 5 s: chip 52.9 C, frames 13.5 ms, held buttons 00000` |
| `aparelho.sh verificar` com o cartão | **99.5%** — e **99.5%** sem ele (a diferença de 0,5% é anterior e não é do desenho) |

O port rodou com `renderer: software` porque o teste subiu o launcher com
`SDL_VIDEODRIVER=dummy`, e a variável foi herdada. Na produção o launcher roda
em KMSDRM e o port pega `opengles2` — foi o que o Giochi System mediu (60 fps).

---

## 5. A referência do `verificar` passou a incluir o disco

O `gerar_referencia` montava o catálogo do PC **só** a partir de
`/opt/giochi/apps/index.json`. Desde 15/11/2026 a detecção é disco-primeiro
(§6.9), então todo pacote instalado fora do índice — um app da loja, o cartão de
um port — existia no aparelho e não na referência.

Medido: **98,6%** com o cartão de port, e **99,5%** depois de somar a colheita
das quatro raízes (`colher_instalados`, a mesma de
`aparelho.sh catalogo`). O disco vence o índice, como no aparelho.

---

## 6. Como verificar

```bash
# no PC: exercita o módulo sem tocar no aparelho
GIOCHI_PORTS=/tmp/p/ports GIOCHI_APPS=/tmp/p/apps \
  ./app/device/launcher/target/debug/giochi-launcher --sincronizar-ports

# no aparelho, sem abrir a interface (abrir custa uma volta do giochi-init)
ssh root@<ip> '/opt/giochi/apps/launcher/bin/giochi-launcher --sincronizar-ports'

# o cartão e o script gerados
ssh root@<ip> 'cat /user/apps/portmaster-*/metadata.json'
ssh root@<ip> 'cat /user/apps/portmaster-*/bin/*'

# o caminho de lançamento de produção (o mesmo do botão A)
ssh root@<ip> 'SDL_VIDEODRIVER=dummy /opt/giochi/apps/launcher/bin/giochi-launcher --lancar portmaster-form'
```

---

## 7. O que **não** foi feito, e por quê

| Pedido da issue #2 | Estado |
| --- | --- |
| ports listados na aba Apps | **feito** — cartão por port, detectado do disco |
| formato do alvo sem mudar o launcher | **feito** — wrapper em `bin/`, sem `args` no `Alvo` |
| aba "Ports" própria e `args` no `Alvo` | **não feito** — é UX; a aba Apps já mostra os ports, e `args` mexe no contrato do `Alvo` sem necessidade hoje |
| a GUI do PortMaster na aba Apps | **feito** (§3c) — cartão próprio, com crédito, aberto por `giochi-ports --liberar-drm` |
| PortMaster como item da **loja do PC** (`app/pc/store`) | **feito** (01/12/2026) — `sideload.json` → chave `sideload` do `store.json`, separada de `itens`; `giochi-store instalar` recusa pacote sem `.sig` sem `--aceitar-sideload`; o painel mostra a coluna **origem**; e o PortMaster está declarado em `app/pc/store/sideload.exemplo.json`, com URL e SHA-256 medidos (§7.1) |
| assinatura dos ports | **não existe, de propósito** — port é código de terceiro; o que o sistema garante é o sandbox, não o conteúdo |

Dois detalhes do sistema que quem for instalar por outro caminho precisa
repetir, medidos pela equipe do System:

1. O `gamecontrollerdb.txt` do PortMaster tem 472 KB e o `control.txt` o exporta
   inteiro em `SDL_GAMECONTROLLERCONFIG`; `MAX_ARG_STRLEN` é 128 KB e **todo
   `exec`** falha com `Argument list too long`. O `giochi-ports` monta o nosso
   DB (2 KB) por cima.
2. O zip do PortMaster sai com modo `600` sob `umask 077`; `entrypoint` `.sh`
   precisa de `+x` e shebang.

## 7.1 O manifesto de sideload — o formato, e o PortMaster declarado

O `app/pc/store` ganhou a distinção que o pedido 3 da issue #2 exige, e ela é
**mecânica**, não de disciplina:

```text
dist/pacotes/
├── app-nativo.giochi          ← tem .sig de 64 bytes → origem: loja
├── app-nativo.giochi.sig
└── sideload.json              ← artefatos de terceiro, chave própria no store.json
```

```json
{
  "schema_version": "1.0",
  "itens": [{
    "id": "portmaster",
    "titulo": "PortMaster",
    "developer": "PortsMaster (comunidade)",
    "url": "https://github.com/PortsMaster/PortMaster-GUI/releases/download/2026.11.17-0700/PortMaster.zip",
    "sha256": "d96a921ed3110f3c1b56b1f5b88d34539241723bd2fb003f29edbce5402a4fef",
    "tamanho_bytes": 24642993,
    "destino": "ports",
    "licenca": "GPL-2.0 / LGPL-2.1 dentro",
    "aviso": "codigo de terceiro sem assinatura; roda em sandbox (bwrap, rootfs ro)"
  }]
}
```

O que o validador recusa, e por que cada um:

| Recusa | Motivo |
| --- | --- |
| `url` sem `https://` | a loja recusa `http` (`Item::url_valida`); um manifesto com http geraria lista que ela não abre |
| `sha256` que não é 64 hex | "baixar e confiar" é exatamente o que este caminho não pode exigir de nós |
| `aviso` ou `licenca` vazios | a interface precisa da frase; sem ela o item apareceria com o selo dos assinados |
| campo desconhecido | `sha` no lugar de `sha256` passaria **sem hash** — o mesmo silêncio do `buttons.map` |
| `id` repetido | o mesmo artefato apareceria duas vezes, possivelmente com destinos diferentes |

E o `instalar` fecha o outro lado: pacote sem `.sig` é pulado com
`SIDELOAD ... sem .sig — nao instala sem --aceitar-sideload`, e só entra com a
bandeira. Copiar em silêncio era o defeito, não o comportamento.

**O PortMaster está declarado** em [`app/pc/store/sideload.exemplo.json`][exemplo]
— copie o arquivo para `dist/pacotes/sideload.json` quando montar a pasta de
pacotes. O teste `test_exemplo_do_portmaster_e_valido` passa o exemplo pelo
**mesmo leitor** que o usuário usa: um manifesto inválido no repositório seria
descoberto só na hora da cópia, que é tarde.

### De qual repositório vem o `.zip` — a distinção que custou uma rodada

Há **dois** `PortMaster.zip` com nomes iguais e conteúdos diferentes, e o
manifesto aponta para o segundo:

| Origem | Tamanho | O que é |
| --- | --- | --- |
| release de `PortMaster-New` | 12.572.411 bytes | **bootstrap** de 29 arquivos (o `PortMaster.sh` que baixa o resto) |
| release de `PortMaster-GUI` | **24.642.993 bytes** | o pacote completo que o `pugwash` usa — `runtimes/`, `pysdl2`, `gamecontrollerdb.txt` |

O número de 24,6 MB medido na issue #2 é o do **pacote completo**. Medido em
01/12/2026 conferindo o `digest` do asset na API do GitHub e o SHA-256 do
arquivo local: os dois dão `d96a921e…`. Fixar o pacote **completo** importa
porque o destino é `/user/ports`: um bootstrap exigiria rede no aparelho para
buscar o que falta, e a loja promete entregar o pacote pronto (é a arquitetura
do §0).

[exemplo]: https://github.com/xtrempkch-droid/GIOCHI-APP/blob/main/app/pc/store/sideload.exemplo.json

## 7.2 Como se obtém o PortMaster — e o que **não** se obtém

Esta seção existe por causa de uma pergunta concreta, feita em 01/12/2026 lendo
o §5.6 do [`GIOCHI-OS/docs/guia-uso.md`][guia-uso]:

> *"como conseguir esse arquivo python3 + bubblewrap para por no /roms e onde
> fica exatamente roms"*

São **três** coisas diferentes, e confundi-las manda procurar um arquivo que
não existe:

| O que se pensou | O que é |
| --- | --- |
| "um arquivo `python3 + bubblewrap` para baixar" | **não existe arquivo**: são pacotes do Buildroot, e entram na imagem no build |
| "uma pasta `/roms` para povoar" | **não é pasta**: é symlink para `/user` |
| "o PortMaster" | **isto sim** se instala avulso — mas é o `PortMaster.zip` (24,6 MB), em `/user/ports` |

### 1. O runtime (`python3` + `bubblewrap`) é da **imagem**, não do usuário

Nada se baixa, nada se copia. Ele é opcional **no build**, porque custa espaço:

```bash
GIOCHI_WITH_PORTMASTER=1 bash scripts/build-device.sh x55
```

O fragmento é [`GIOCHI-SYSTEM/config/portmaster.fragment`][fragmento] e o custo
medido é **22,7 MiB** (`usr/lib/python3.12/` 15,4 · `libpython3.12.so.1.0` 7,1 ·
`bwrap` 88 KiB · `libcap` 56 KiB). Medido na imagem `main-6831a69`
(01/12/2026): `python3` 3.12.9 em `/usr/bin/python3.12`, `bwrap` 0.11.0 em
`/usr/bin/bwrap`, `giochi-ports` em `/usr/bin/giochi-ports`.

Sem o fragmento, o cartão do PortMaster **não tem onde rodar**: o sandbox é o
`bwrap` e o `pugwash` é Python. O `aparelho.sh portmaster` confere os dois antes
de mover um byte, e diz que o problema é de build — não manda instalar um
arquivo.

### 2. `/roms` é um **symlink para `/user`**

Criado como link dentro do rootfs por [`GIOCHI-SYSTEM/scripts/post-build.sh:325`][postbuild]
e re-conferido pelo `S20userdata:823`. No aparelho medido:

```text
/roms -> /user
```

Ou seja: `/roms/ports/PortMaster` **é** `/user/ports/PortMaster`. Não há nada a
criar no PC: uma pasta `/roms` na máquina do usuário não é a do aparelho, e o
caminho que o `giochi-ports` procura é o do console.

### 3. O que se instala é o `PortMaster.zip`

```bash
# no PC, com o console no cabo USB (10.55.0.2) ou por Wi-Fi
bash scripts/aparelho.sh portmaster

# com um zip já baixado (PC sem rede, ou cache)
bash scripts/aparelho.sh portmaster --zip ~/Downloads/PortMaster.zip
```

O comando, medido de ponta a ponta em 01/12/2026:

1. confere `python3` + `bwrap` **no aparelho** (e recusa, explicando o build);
2. baixa o `PortMaster.zip` pelo `giochi-store terceiros`, que compara
   **tamanho e sha256** com o manifesto — se não bate, não instala;
3. envia e extrai em `/user/ports/PortMaster`;
4. mostra o `giochi-ports --status`.

Saída real:

```text
  ok   runtime presente: python3 + bubblewrap (é da imagem, não se baixa)
  baixando PortMaster (23.5 MiB)
  ok       portmaster       extraido em /tmp/tmp.zopqnslyiD/ports
           sha256 conferido: d96a921ed3110f3c...
  ok   instalado em /user/ports/PortMaster
  PortMaster:  /user/ports/PortMaster (procurei em /user/ports/PortMaster, /roms/ports, /opt/tools, /PortMaster)
  python3:     /usr/bin/python3
  sandbox:     /usr/bin/bwrap
  versao:      2026.11.17-0700
  estado:      pronto (com sandbox)
```

O cartão **não** é criado pelo comando: quem faz isso é o
`portmaster::sincronizar` do launcher, na revisão de catálogo seguinte (2 s,
§6.9 do `AGENTS.md`). Criar o cartão num terceiro lugar duplicaria a regra de
layout.

### Sem cabo: o mesmo artefato pelo cartão

```bash
giochi-store listar --src dist/pacotes                     # o que há: .giochi + manifesto
giochi-store terceiros --listar --src dist/pacotes         # só o manifesto, sem baixar
giochi-store terceiros --src dist/pacotes --ponto /media/$USER/GIOCHI_USER
```

O `--ponto` é a raiz que contém `ports/`, `apps/` e `games/` — no cartão montado,
`<cartão>`. Sem `--ponto`, o store descobre cartão ou MTP como no `instalar`.

### O buraco que existia, e como ele se disfarçava

O manifesto declarava `url` e `sha256` desde 26/11/2026 e **nada baixava**. O
§5.6 do guia mandava copiar o `sideload.json` e rodar `instalar
--aceitar-sideload`, que respondia `nenhum .giochi` — o que é literalmente
verdade, porque um item de terceiro é uma URL, e o `instalar` só lê `.giochi`.
A instrução funcionava no papel e a única saída real era `curl` + `scp`.

Junto veio um segundo defeito, encontrado ao ligar os dois: `python3 -m
giochi_store.cli` **importava o módulo e não chamava `main`** — o processo saía
com `0` sem fazer nada. O `if !` do shell viu sucesso, tentou usar um arquivo
nunca baixado, e a mensagem culpou o manifesto. Hoje o `cli.py` tem guarda de
`__main__` e o `aparelho.sh` chama `-m giochi_store` (o pacote).

[guia-uso]: https://github.com/xtrempkch-droid/GIOCHI-OS/blob/main/docs/guia-uso.md
[fragmento]: https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/blob/main/config/portmaster.fragment
[postbuild]: https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/blob/main/scripts/post-build.sh

## 7.3 O cartão não abria no X55 — `/user/home` não existia

Medido em 01/12/2026, imagem `main-6831a69`, com o PortMaster recém-instalado e
o cartão criado pelo launcher:

```console
$ /user/apps/portmaster/bin/portmaster
giochi-ports: liberando o DRM: parando o PID 2602 (o launcher) — o supervisor o trará de volta ao sair
bwrap: Can't find source path /user/home: No such file or directory
```

O `bwrap` **recusa** uma fonte de bind que não existe e sai antes de executar o
`pugwash`. O launcher morria de `SIGTERM` (é o contrato do §6.11, correto), o
wrapper devolvia erro e a tela **não mudava** — a mesma assinatura de "não abriu"
que já custou uma rodada em 26/11.

### De onde veio a dependência

`giochi-ports` monta, na linha 377:

```sh
BW_BASE="--ro-bind / / --dev-bind /dev /dev --bind /user /user --bind /user/home /root ..."
```

O `--bind /user/home /root` entrou para resolver
`can't create /root/pm_dialog.txt: Read-only file system`: o sandbox congela `/`,
e o PortMaster escreve em `$HOME`. A correção estava certa e trocou um defeito
por outro — passou a depender de um diretório que **ninguém cria**. Não há
`mkdir /user/home` em script nenhum do sistema, e o `S20userdata` também não o
cria.

### A correção, dos dois lados

| Onde | O que faz | Por quê |
| --- | --- | --- |
| cartão gerado (`portmaster.rs`) | `mkdir -p /user/home` antes do `exec giochi-ports` | cobre o cartão da loja **e** o de cada port (`--rodar` usa o mesmo `BW_BASE`), em imagem que ainda não traga a correção |
| `aparelho.sh portmaster` | `mkdir -p /user/ports /user/home` | o diretório já existe no instante em que o comando termina |

A correção de fundo é do `giochi-ports` — quem monta um bind tem de garantir a
fonte —, e o pedido 9 do documento está aberto como
[`GIOCHI-SYSTEM#10`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/10).
O contorno daqui **não substitui** a issue: é a mesma escolha do
`.pugwash-reboot`, que faz o aparelho funcionar hoje sem esconder de quem precisa
corrigir.

### Verificado, do zero

O teste que importa é o que reproduz a condição do usuário:

```console
$ ssh root@10.55.0.2 'rm -rf /user/home'      # a condição do defeito
$ /user/apps/portmaster/bin/portmaster        # o cartão, não o comando
$ ls -d /user/home && grep -c "Can't find source path" /user/pm.log
/user/home
0
$ # e quem segura o DRM:
$ for p in /proc/[0-9]*; do ls -l $p/fd | grep -q card0 && echo $p; done
/usr/bin/python3 ./pugwash
```

Com o `card0` na mão do `pugwash`, a GUI está desenhando pela KMSDRM — é a
mesma régua do §3b. E `giochi-ports --status` segue dizendo
`estado: pronto (com sandbox)`.

## 7.4 "Não atualiza e não instala" — quase sempre é falta de internet

Medido no X55 em 02/12/2026 (imagem `main-b522faa3`), depois de o dono relatar
que o PortMaster não atualizava nem instalava pelo botão:

```console
$ ip route
10.55.0.0/24 dev usb0 proto kernel scope link src 10.55.0.2
$ ping -c1 1.1.1.1
ping: sendto: Network is unreachable
$ cat /etc/resolv.conf
                                    ← vazio
```

**Não há rota default nem DNS.** O `udhcpd` do aparelho não anuncia gateway — é
de propósito (§12.66 do `GIOCHI-SYSTEM`): o console não sai para a internet
sozinho. O que o PortMaster faz nesse estado:

```text
pugwash.main:main:102 - No internet connection found, running in offline mode.
harbourmaster.util.net:fetch - Failed to download '.../version.json'
pugwash.update:portmaster_check_update - Unable to download ...
```

Ele **abre** (a GUI funciona, o sandbox funciona) e não consegue nem atualizar a
lista, nem baixar um port. A mensagem dele fala de conexão; quem lê conclui que
o PortMaster está quebrado, e vai procurar defeito onde não há.

### Os dois caminhos, e qual não precisa de root

| Caminho | Como | Precisa de root? |
| --- | --- | --- |
| **Wi-Fi** | launcher › Config › Wi-Fi › escolher a rede | **não** — o rádio está no console |
| **USB compartilhado** | NAT no PC + rota default no console | **sim, no PC** (`iptables`) |

O Wi-Fi é o caminho preferido: o console tem `wlan0` e `wpa_cli`, e conectar
resolve para sempre (o `update_config=1` da imagem guarda a rede). O cabo é para
quando não há Wi-Fi à mão.

### O comando

```bash
bash scripts/aparelho.sh internet              # tem internet? se não, o que quebra
bash scripts/aparelho.sh internet --wifi SSID  # conecta no Wi-Fi (NÃO precisa de root)
bash scripts/aparelho.sh internet --ligar      # rota + DNS pelo cabo; imprime o NAT do PC
bash scripts/aparelho.sh internet --desligar   # tira rota e DNS
```

Desde a imagem `main-32767e1` estes comandos **delegam** ao `/usr/bin/giochi-net`
do próprio console, que é quem implementa a regra: ele mede, prova com
`nc -z 1.1.1.1 443` e **desfaz** a rota quando não alcança. O script do PC só
repassa — duas implementações da mesma regra envelhecem diferente, e a primeira
versão daqui deixava uma rota default preta quando o PC não fazia NAT.

`--ligar` faz o lado do **aparelho** (rota default via `usb0`, `nameserver`) e
imprime os quatro comandos do lado do **PC**, porque `iptables` exige root — o
script não finge que fez o que não pode:

```bash
sudo sysctl -w net.ipv4.ip_forward=1
sudo iptables -t nat -A POSTROUTING -o <saída-do-PC> -j MASQUERADE
sudo iptables -A FORWARD -i usb0 -o <saída-do-PC> -j ACCEPT
sudo iptables -A FORWARD -i <saída-do-PC> -o usb0 -m state --state RELATED,ESTABLISHED -j ACCEPT
```

E `aparelho.sh portmaster` passou a avisar quando não há rede, **antes** de o
usuário abrir a GUI e concluir que o pacote está quebrado.

### A interface do PC **não** se chama `usb0`

Do lado do console é `usb0`; do lado do PC o gadget aparece com nome previsível
(`enx0247494f4348` no host medido). A primeira versão de `--ligar` procurava
`usb0` no PC e respondia *"este PC não tem endereço em usb0"* com o aparelho
respondendo a `10.55.0.2` — o mesmo defeito de "o padrão embutido não é o
aparelho" (§13 do `AGENTS.md`). Hoje a interface e o endereço de origem saem do
`ip route get <console>`, que é a única fonte que sabe o caminho até **este**
aparelho.

O NAT continua sendo impresso, não executado: `iptables` exige root, e um script
que tenta e falha em silêncio deixaria o usuário achando que a internet está
ligada.

### Medido de novo em 03/12/2026: **três** camadas, não uma

O dono gravou a imagem limpa e o PortMaster seguiu sem baixar a lista. As três
camadas, medidas em ordem, e cada uma sozinha basta para o mesmo sintoma:

| # | Medida | Resultado |
| --- | --- | --- |
| 1 | `ip route show default` / `cat /etc/resolv.conf` | **vazio e vazio** — sem rota, sem DNS |
| 2 | TCP a `1.1.1.1:443` e `140.82.112.3:443` **sem DNS**, com a rota posta à mão | **timeout** — não há NAT no PC, então o cabo não dá internet |
| 3 | `date -u` | **2017-08-05** — e com rede, `urllib` devolve `certificate is not yet valid` |

A camada 2 é a que engana: `ping 10.55.0.1` responde, `ssh` funciona, e a
conclusão natural é "a rede está ok". O teste que separa é TCP para **fora** do
`/24`, sem DNS — foi ele que mostrou que o `giochi-net --usb` estava certo ao
desfazer a rota.

A camada 3 é independente: **mesmo com internet, HTTPS não passa** enquanto o
relógio estiver em 2017, porque o `notBefore` do certificado fica no futuro.

### O que faz a lista aparecer, medido

Wi-Fi conectado (`giochi-net --wifi`, grava em `/etc/wpa_supplicant.conf`),
relógio acertado, e **nada mais**: o próprio PortMaster baixou a lista.

```console
$ python3 -c 'json do 020_portmaster.source.json'
last_checked: 2026-12-03T18:05:17.138636 | version: 2 | ports: 1526
```

Antes disso, o cache estava zerado à mão (`data: {}`, `last_checked: null`) para
o teste medir a **descida** e não o nosso preenchimento pelo PC. Ou seja: a lista
desce pelo aparelho quando há rede e hora certa; o `portmaster --lista` é
atalho para quando uma das duas falta.

> O relógio tem um defeito próprio, que não é deste repositório: o `ntpd -q` do
> busybox daemoniza e devolve `0` **antes** de acertar a hora, então o
> `S50hwclock` verifica cedo demais e desiste. Medido e pedido em
> [`GIOCHI-SYSTEM#21`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/21).

## 7.5 O `autoinstall/` não instala sozinho — e por que

Relato do dono (02/12/2026): *"peguei o arquivo `cromagrally.zip` e coloquei na
pasta `user/ports/portmaster/autoinstall` e quando abro o portmaster ele não
atualiza"*.

O arquivo estava no lugar certo. O que não existe é **quem diga ao PortMaster
para instalá-lo**.

### O caminho oficial, e o elo que o `giochi-ports` pula

```text
PortMaster.sh
  └─ utils/pm_launch.txt:120-136   monta PM_AUTOINSTALL_DIRS
       └─ PortMasterDialog "autoinstall" "${PM_AUTOINSTALL_DIRS[@]}"
            └─ PortMasterDialog.txt:76-86  sobe `pugwash --quiet fifo_control $PIPE $DONE`
                 └─ pugwash/app_fifo.py:317 (fifo_autoinstall)
                      └─ pugwash/autoinstall.py  instala e mostra o resumo
```

O `giochi-ports` chama `python3 ./pugwash` **direto**, sem passar pelo
`PortMaster.sh` — então ninguém manda o comando pelo FIFO, e o zip fica parado
para sempre. É a mesma família do `PYSDL2_DLL_PATH` e do `.pugwash-reboot`
(pedido 6): o caminho oficial tem etapas que o wrapper pula.

E não dá para "só mandar o FIFO": `pugwash fifo_control` instancia a
`PortMasterGUI` (`main.py:104`), que inicializa SDL **vídeo** — precisa do DRM
livre e de uma janela para extrair um arquivo.

### O que o comando faz

```bash
bash scripts/aparelho.sh portmaster --autoinstalar
```

Ele reproduz as três categorias do `find_autoinstall_files`
(`autoinstall.py:52-69`), que classifica **pelo nome**:

| Nome | Categoria | Destino (medido) |
| --- | --- | --- |
| `PortMaster.zip` | a loja | extrai em `/user/ports` |
| `runtimes*.zip` | runtimes | extrai em `PortMaster/libs` (`harbour.py:86`) |
| `*.squashfs` | runtime avulso | **move** para `PortMaster/libs` — squashfs é montado, não extraído |
| outro `.zip` | port | extrai em `/user/ports` |

E duas regras do oficial que o comando preserva:

- **runtime da arquitetura errada é apagado** — a arquitetura vem do
  **comentário do zip** (`runtimes_zip_arch`, `autoinstall.py:78-89`), não do
  nome. É o único caso em que o PortMaster apaga um arquivo que falhou, porque
  ele nunca vai instalar;
- **o zip só sai depois de a extração dar certo** — a docstring do
  `run_autoinstall` é explícita: *"files that installed are deleted, files that
  failed stay so they can be looked at"*.

A prova de extração é o **efeito** (existe `.sh` novo na raiz de ports?), não o
código de saída do `unzip`: ele sai com `0` quando não extraiu nada.

### Medido com o pack real

`runtimes.all.aarch64.zip`, 2.067.605.635 bytes (1,9 GiB), 51 membros, comentário
do zip = `aarch64`:

```console
$ scp runtimes.all.aarch64.zip root@10.55.0.2:/user/ports/PortMaster/autoinstall/
# 98 s no cabo USB
$ bash scripts/aparelho.sh portmaster --autoinstalar
  runtimes runtimes.all.aarch64.zip
  ok       extraído em /user/ports/PortMaster/libs
  ok   1 item(ns) instalado(s)
$ ls /user/ports/PortMaster/libs/*.squashfs | wc -l
52
$ df -h /user | tail -1
/dev/mmcblk1p3   114.8G   2.2G   112.6G   2% /user
```

O zip é apagado depois, como o oficial faz. 52 runtimes: `ags`, `dotnet` 3.1 a
9.0, `frt` 2.1 a 3.6, `love`, `mono`, `python`, `sdl2`, …

### O que **ainda** falta para um port usar o runtime

`/user/ports/PortMaster/config/runtimes.json` está **`{}`**. É esse arquivo que
diz a um port qual runtime usar (`hm_runtimes.py:15-40` lê dali, e
`harbour.py:198` grava). Ele é populado pelo PortMaster **a partir da fonte
remota**, na primeira execução da GUI com internet — e o console está sem
internet (§7.4).

Consequência: os 52 squashfs estão no disco, e um port que declare
`"runtime": "love_11.5"` ainda responde *"Unknown runtime"* até a GUI rodar
online uma vez. O arquivo está no lugar; falta o catálogo que o indexa.

Por isso o `--autoinstalar` **não** é a última etapa: ele põe os arquivos, e o
PortMaster precisa de rede **uma vez** para reconhecê-los.

## 7.6 A lista de ports vinha vazia — e era a internet, provada

Relato do dono (02/12/2026): *"a lista de ports tbm nao vem, pode ser culpa da
internet ou erro mesmo"*.

**Era a internet** — e a prova é o estado do cache:

```console
$ cat /user/ports/PortMaster/config/020_portmaster.source.json
{
    "name": "PortMaster",
    "url": "https://github.com/PortsMaster/PortMaster-New/releases/latest/download/ports.json",
    "last_checked": null,
    "version": 1,
    "data": {}
}
$ for f in ports_info.json featured_ports.json porters.json runtimes.json; do
      printf "%-20s %s bytes\n" "$f" "$(wc -c < $f)"; done
ports_info.json      56 bytes     {"items": {}, "md5": {}, "ports": {}, "portsmd_fix": {}}
featured_ports.json   2 bytes     {}
porters.json          2 bytes     {}
runtimes.json         2 bytes     {}
```

`last_checked: null`, `data: {}`. **Nunca baixou** — e não há erro nenhum no
código: a lista é remota e o console não tem rede.

### O mecanismo, no código deles

`harbourmaster/source/base.py:45-49`:

```python
if not self.hm.config['no-check'] and not self.hm.config['offline']:
    self.auto_update()      # baixa
else:
    self.load()             # usa o cache
```

Offline → `load()` → lê `config['data']` → vazio → **lista vazia**. Não é falha:
é o caminho de cache, com o cache vazio.

### O comando que enche o cache

```bash
bash scripts/aparelho.sh portmaster --lista
```

Ele faz a única coisa que o console não pode fazer sozinho: **baixa no PC**, que
tem internet.

```console
$ bash scripts/aparelho.sh portmaster --lista
  baixando ports.json (o PC tem internet, o console não)
  ok   ports.json: 2555 KB
  indexando no aparelho (com as funções do próprio PortMaster)
  ok   ports: 1526 · utils: 113 · info: 1526
```

### Por que a indexação roda no aparelho, com o Python deles

A transformação de `ports.json` em `{ports, utils, data, info}` mora em
`source/portmaster.py:40-160`, e é deles. `scripts/lib/pm-lista.py` **chama as
funções deles** (`name_cleaner`, `port_info_load`, `is_safe_file_name`), que já
estão em `PortMaster/pylibs`. Repetir o laço aqui, sem a parte de rede, é o
mínimo de reimplementação — e está escrito no cabeçalho do arquivo qual versão
ele espelha (`2026.11.17-0700`).

O que fica de fora, e é honesto dizer: `_update_images` (as capas) e
`runtimes_info`. Sem rede, sem imagem.

### Medido: a lista aparece offline

Com o cache preenchido, a GUI roda sem rede e **desenha a lista**:

```console
$ cd /user/ports/PortMaster && ./pugwash &
$ # pid 4672, 6 descritores de /dev/dri
$ grep -c "Port image .*missing" /user/pm-lista.log
1520
```

O número importa: esses avisos vêm de `_load_images`, que **itera `self.ports`**
— 1520 avisos é a prova de que a lista de 1526 estava carregada. Sem cache,
`_load_images` não teria sobre o que reclamar.

### O que continua precisando de rede

| O que | Precisa de internet? |
| --- | --- |
| ver a lista de ports | **não** — com este comando |
| ver as capas | **sim** — vêm de `raw.githubusercontent.com` |
| instalar um port | **sim** — o `.zip` vem do GitHub |
| o catálogo de runtimes (`runtimes.json`) | **sim** — §7.5 |

Ou seja: o `--lista` resolve *ver*. *Instalar continua* dependendo de rede, e é
por isso que o §7.4 (a internet do console) é o pedido que fecha o conjunto.

## 7.7 "Mesmo com rede, não baixa" — o relógio estava em 2017

Relato do dono (02/12/2026): *"mesmo conectando via giochi-net nao baixa os
jogos"*. A rede estava **boa** e o download falhava mesmo assim.

### O que a rede dizia

```console
$ ping -c1 192.168.1.1     → responde
$ getaddrinfo("github.com") → 4.228.31.150
$ TCP 443                   → ok
$ python3 -c 'urllib.request.urlopen("https://github.com/...")'
URLError: [SSL: CERTIFICATE_VERIFY_FAILED] certificate verify failed:
  certificate is not yet valid (_ssl.c:1010)
```

### A causa

```console
$ date
Sat Aug  5 09:47:41 UTC 2017      ← o console
$ date                              # o PC, no mesmo instante
qua. 02 dez 2026 15:02:53 -03      ← 9 anos de diferença
```

O `notBefore` do certificado do GitHub está no **futuro** para um relógio de
2017. Tudo de rede funciona; **todo HTTPS** falha, com uma mensagem que nomeia
certificado — e o instinto é procurar CA, `ca-certificates`, `SSL_CERT_FILE`.
Nada disso está errado.

Com a data certa, o mesmo `urlopen` responde `200` e 1526 ports.

### Por que isso derruba tudo de uma vez

| O que o PortMaster faz | Como falha |
| --- | --- |
| `version.json` (auto-update) | `Unable to download` |
| `ports.json` (a lista) | `offline mode`, lista vazia |
| `ports.json` do MV | idem |
| `images.zip` (as capas) | `Requests error` |
| download de um port | `Unable to download in offline mode` |

E ele resume tudo em `No internet connection found, running in offline mode` —
que é o que fez a pergunta ser "é a internet ou erro?".

### O comando

```console
$ bash scripts/aparelho.sh relogio
  PC:      2026-12-02 18:07:39 UTC
  console: 2026-12-02 18:09:42 UTC
aviso o console esta -123 segundo(s) fora do PC (123s)

$ bash scripts/aparelho.sh relogio --acertar
  ok   console em 2026-12-02 18:12:05 UTC
aviso isto NAO sobrevive a reboot: nao ha RTC preservado nem NTP
```

Depois de acertar, `portmaster --lista` baixa e indexa normalmente.

### O que ainda falta, e é do sistema

O acerto **não sobrevive a reboot**: não há RTC preservado sendo lido, e nada
sincroniza na rede. Isso é o pedido 15 do documento
([`GIOCHI-SYSTEM#16`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/16)):
gravar a hora em `/user` no desligamento, ou `ntpd -q` no boot, ou ler o RTC do
`rk817`.

Enquanto isso, a receita é: `relogio --acertar` → `portmaster --lista` → abrir a
GUI.

### E o `giochi-net` continua mentindo

Com a rede boa, ele responde **NÃO ALCANÇA**: o `nc -z` do busybox não existe
(#15). A sonda do launcher (`docs/retroarch.md`) e a do `href` acima medem por
Python e acertam — a diferença entre as duas é justamente a que importa.

## 7.8 "O jogo instala mas não abre" — três causas, medidas

Relato do dono (02/12/2026): *"o jogo instala mas nao abre testei alguns"*. Com a
lista de 1526 ports funcionando e o relógio certo, instalei quatro e testei cada
um. São **três** defeitos diferentes, e só um é nosso.

| Port | O que ele pede | O que acontecia | Causa |
| --- | --- | --- | --- |
| **Bloboats** | ELF nativo + gl4es | **abria** — `LIBGL: Current folder is /user/ports/bloboats` | — |
| **Dust Racing 2D** | Qt6 + OpenAL + runtime | `mount: permission denied` **e** `libopenal.so.1: not found` | sandbox **+** imagem |
| **Mythos** | Godot (`frt` squashfs) | `mount: permission denied` → `frt_3.2.3: command not found` | sandbox |
| **SuperTuxKart** | idem, + `libsqlite3` | idem | sandbox **+** imagem |

**Estado em 02/12/2026, depois da correção do sistema** (`GIOCHI-SYSTEM#17`,
commit `2dd1f39`): o `mount` funciona, o **Mythos abre** e roda — medido no X55,
`frt_3.2.3 --main-pack gamedata/mythos.pc`, pid segurando `/dev/dri/card0` **e**
`renderD128`, **1min14s** de vida, **0** erros fatais, e o launcher de volta com o
DRM quando ele sai. O que continua faltando é o **segundo** item da tabela: a
imagem sem as bibliotecas (§7.9).

### 1. O sandbox não deixa `mount` (é de todos, e é do sistema)

`/usr/bin/giochi-ports:487` monta:

```sh
BW_BASE="… --unshare-all --share-net --die-with-parent --new-session"
```

`--unshare-all` inclui **`--unshare-user`**, e dentro de um user namespace não
há `CAP_SYS_ADMIN` para `mount`. Medido, lado a lado, no mesmo aparelho:

```console
$ bwrap … --unshare-all …        mount -t squashfs …/frt_3.2.3.squashfs /tmp/x
mount: permission denied (are you root?)

$ bwrap … --unshare-pid --unshare-ipc --unshare-uts … \
                                 mount -t squashfs …/frt_3.2.3.squashfs /tmp/x
frt_3.2.3
MOUNT_OK
```

Quase todo port não-trivial monta um squashfs de runtime — é como o PortMaster
entrega engine (Godot, Qt6, LÖVE). **Sem `mount`, metade do catálogo não abre.**

A decisão é de segurança e é do sistema: perder o user namespace deixa de ser
root *de um namespace descartável*, mas o rootfs continua somente-leitura. A
alternativa que mantém o isolamento é o wrapper montar antes e passar por
`--ro-bind`. Está aberto como pedido 16 →
[`GIOCHI-SYSTEM#17`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/17).

### 2. Faltam bibliotecas na imagem (é nosso, e é da imagem)

O binário do Dust Racing pede, e a imagem não tem:

```console
$ ldd dustrac-game.aarch64 | grep "not found"
libopenal.so.1      → not found
libQt6OpenGL.so.6   → not found
libQt6Sql.so.6      → not found
libQt6Xml.so.6      → not found
libQt6Gui.so.6      → not found
```

O runtime **está** no disco (`qt6-eglfs-6.6.3.squashfs`, 40 MB, baixado pelo
próprio PortMaster) — mas montá-lo é justamente o que o item 1 impede. E mesmo
com ele montado, `libopenal.so.1` não vem de runtime nenhum: é do sistema.

Bloboats abriu porque usa OpenGL pelo gl4es que **ele mesmo traz** — é a
diferença entre port autossuficiente e port que espera a CFW.

### 3. O `libs/runtimes/` do pacote não é o diretório de runtimes

O log do Bloboats mostra:

```text
/roms/ports/PortMaster/runtimes/love_11.5/love.aarch64: error while loading
  shared libraries: libopenal.so.1: cannot open shared object file
```

Havia um `love_11.5/` **extraído** em `PortMaster/runtimes/` desde a instalação
do pacote, e ele nunca funcionou. O diretório correto é `PortMaster/libs/` (é lá
que `hm_runtimes.py` monta os `.squashfs`, e que o `--autoinstalar` põe os
nossos). O `runtimes/` do pacote é resto de uma entrega antiga.

### O que dá para usar hoje

```text
funciona:      port com ELF nativo e GL próprio (Bloboats)
não funciona:  port que monta squashfs (Mythos, SuperTuxKart, Dust Racing)
               — depende do pedido 16
não funciona:  port que linka Qt6/OpenAL — depende da imagem E do pedido 16
```

Ou seja: **não é o launcher, não é o cartão, não é a instalação**. Os três
funcionam — o cartão foi criado, o `giochi-ports` liberou o DRM, e o jogo
começou a subir. O que para é o primeiro passo *dentro* do sandbox.

## 7.9 Depois do `mount`: as bibliotecas que a imagem não tem

O `GIOCHI-SYSTEM#17` liberou `mount` para o port que monta (a escalada escolhe o
namespace por port, e `--com-mount` força). Verificado no X55 em 02/12/2026, na
imagem `main-32767e1` com os três scripts corrigidos instalados à mão:

```text
bwrap … --unshare-all        mount -t squashfs …  → mount: permission denied (are you root?)
bwrap … (sem --unshare-user) mount -t squashfs …  → MOUNT_OK
```

Lado a lado, no mesmo aparelho, com o mesmo `frt_3.2.3.squashfs` (10,9 MB). E o
ponta a ponta: **Mythos abre** — pid do `frt_3.2.3` com `card0` e `renderD128`,
1min14s sem morrer, 0 erros fatais, launcher de volta com o DRM depois.

O que sobra é uma **camada separada**, e ela custa a outro port:

| Port | Biblioteca que falta | Onde ela existe |
| --- | --- | --- |
| SuperTuxKart | `libopenal.so.1` | no runtime `qt6-eglfs-6.6.3.squashfs`, em `/lib` |
| SuperTuxKart | `libsqlite3.so.0` | **em lugar nenhum** — nem na imagem, nem nos 51 runtimes |

Medido com `ldd` no binário do port:

```text
$ ldd /user/ports/SuperTuxKart/supertuxkart | grep "not found"
        libcrypto.so.1.1 => not found      ← está em SuperTuxKart/libs/ (o script põe no LD_LIBRARY_PATH)
        libjpeg.so.62    => not found      ← idem
        libopenal.so.1   => not found      ← qt6-eglfs tem
        libsqlite3.so.0  => not found      ← ninguém tem
```

Com o `qt6-eglfs` montado e no `LD_LIBRARY_PATH`, o port passa do `libopenal` e
para no `libsqlite3` — ou seja, **cada biblioteca ausente é uma rodada**, e é por
isso que a imagem precisa do conjunto, não de uma.

**O que isso NÃO é:** não é o launcher, nem o cartão, nem a instalação, e não é o
sandbox. É a imagem — `libopenal` e `libsqlite3` são bibliotecas que qualquer CFW
que roda PortMaster tem, e os ports assumem que existem (o script do SuperTuxKart
traz `libcrypto` e `libjpeg` e **não** traz essas duas: o autor contou com o
sistema).

### A armadilha do port sem dado

Os quatro ports foram instalados pelo caminho da lista, que indexa o catálogo —
e **não** baixa o `.zip` de cada um. O resultado medido: `/user/ports/Mythos`
tinha `conf/` e `log.txt`, mais nada. O Godot subia, o mount funcionava, e ele
morria com

```text
Error: Couldn't load project data at path "." — Is the .pck file missing?
```

O `.pck` de 49,8 MB estava no `.zip` de 44 MB que ninguém baixou. Depois de
extrair o `mythos.zip` (`md5 3ec5fd8d71ceb05d61fca739cfff132c`) em `/user/ports`,
o mesmo comando abriu o jogo.

**Instalar o cartão não é instalar o jogo** — é a mesma família do §13 "o que o
pacote não leva é descartado calado", agora do lado do PortMaster: o `.sh` sozinho
é meia instalação, e a tela não distingue as duas.

## 7.10 R35S × PC: o mesmo desenho, 95,6–99,8 % de pixels iguais

Medido em 02/12/2026, no R35S (640×480, `fbcon/rotate = 0`, imagem
`main-32767e1`) contra o PC, os dois com `--demo --idioma en` e o ambiente
congelado. Régua do projeto: tolerância 12, amostra 3×3.

| tela | acerto | quanto texto ela tem |
| --- | --- | --- |
| `sono` | **99,8 %** | quase nenhum |
| `busca` | 98,3 % | um campo e um teclado |
| `energia` | 97,8 % | três linhas |
| `bluetooth` | 97,4 % | lista |
| `wifi` | 97,2 % | lista |
| `home` | **95,6 %** | carrossel + capas + dicas |

**O acerto cresce quando o texto diminui**, e isso é o diagnóstico: os pixels
que diferem estão concentrados onde há glifo. A diferença **não** é:

- **deslocamento** — testadas as 8 vizinhanças de 1 e 2 px, `(0,0)` é a melhor;
- **a fonte** — o PC renderiza `--font <DejaVuSans do aparelho>` com resultado
  idêntico ao da fonte do PC (os arquivos têm md5 diferente, os glifos latinos
  não);
- **o backend de vídeo** — `software` × `opengles2` × `offscreen` dão **100,0 %**
  entre si no mesmo PC;
- **não-determinismo** — três capturas seguidas no aparelho dão o mesmo md5, e as
  39 do `verificar-telas` no PC também.

O que sobra, e **não está provado**: a rasterização de glifo entre as duas
máquinas. As versões batem (`SDL2_ttf` 2.24.0 nos dois, FreeType 2.13.2), então
"versão diferente" não explica. Fica registrado como **observação medida, não
como causa** — a diferença é grande o suficiente para valer uma investigação
(4,45 % dos pixels na Home, delta médio 158 de 765) e pequena o suficiente para
não impedir uso.

**O que isto muda na prática:** comparar quadro entre aparelho e PC tem um piso
de ~95 % na Home. Quem usar isso como teste de regressão precisa comparar
**aparelho com aparelho** (ou PC com PC), não os dois entre si — a mesma lição do
`verificar`, que compara e diz 99,5 % no X55 porque lá a régua foi calibrada.
