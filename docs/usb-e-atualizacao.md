# Modo USB no launcher e atualização OTA

> Entregue em 26/12/2026. O modo USB foi verificado no PC (testes, telas e
> scripts falsos) e o início no X55; a **troca de modo pelo cabo** não foi
> exercitada no X55 porque qualquer modo que não seja RNDIS derruba o próprio
> SSH que a carrega (detalhe em §3). A **atualização pelo launcher (OTA)** foi
> implementada em 29/12/2026 chamando o `/usr/bin/giochi-update` do Giochi
> System (§2); verificada no PC com script falso e **medida no X55 em
> 30/12/2026**, incluindo uma instalação real pelo overlay (§2.1).

## 1. Modo USB em Config › Sistema

O launcher ganhou a linha **Config › Sistema › Modo USB** (`settings_rows("system")`
passou de 3 para 4). Ela usa `← →` como as outras linhas ajustáveis e cicla:

| valor | id | comando do sistema | persiste? |
| --- | --- | --- | --- |
| Device (RNDIS) | `rndis` | `giochi-usbnet --rndis` | sim (padrão) |
| Device (ECM) | `ecm` | `giochi-usbnet --ecm` | sim |
| Host (OTG) | `host` | `giochi-usb --host` (só com `usb-role-switch`) | sim |
| Armazenamento em massa | `mass-storage` | `giochi-usbnet --ms <partição de /user>` | **não** |
| Desligado (só carga) | `off` | `giochi-usbnet --stop` | sim |

Os comandos são os scripts do **Giochi System** (`/usr/bin/giochi-usb` e
`/usr/bin/giochi-usbnet`), não uma reimplementação de escrita no sysfs. O
launcher só chama o script certo e confere o estado real pelo sysfs
(`/sys/class/usb_role/*/role`, `/sys/kernel/config/usb_gadget/giochi/configs/c.1/*`,
`/sys/class/udc`); quem define a ordem, o bind do UDC e as guardas é o sistema.

Para ir para Host ou voltar dele, `usb.rs` chama `giochi-usb --device` antes de
subir o gadget de rede — o `dwc2` precisa estar em `device` para o gadget
funcionar. O X55 **não tem** `usb-role-switch` (o papel é fixo no DT): escolher
Host ali devolve erro *"este aparelho não alterna o papel USB (sem
usb-role-switch) — Host não se aplica"*, o estado volta ao modo real e a tela
mostra o toast de erro. A opção continua na lista para os aparelhos que têm o
`role-switch` (R35S).

### Falha e rollback

`App::sync_modo_usb` (nos dois launchers: o `launcher` e o `launcher-star-dust`,
que compartilha `usb.rs` por `#[path]`) aplica a mudança no mesmo comando em que
o reducer troca o valor. Se `usb::aplicar` falhar:

1. o log grava `aviso: modo USB <id> falhou: <erro do script>`;
2. o estado **relê o modo real** pelo sysfs (ou volta ao anterior no PC sem
   gadget);
3. um toast traduzido (`Chave::ToastUsbError`) mostra o erro na tela.

No sucesso, grava `/user/.config/giochi/usb_mode` (exceto para
`Armazenamento`), loga `usb: modo <antigo> -> <novo> (<rótulo>)` e mostra o
toast `Chave::ToastUsbMode` com o rótulo traduzido nos dez idiomas.

`preferencias::carregar_modo_usb` lê o arquivo no boot; `usb::preparar_inicial`
detecta o estado real e só reaplica quando os dois diferem. `Armazenamento`
nunca é reaplicado no boot (desmontaria `/user` antes de o catálogo ser lido) e
não é gravado; os outros modos são. `giochi-usbnet --ms-stop` já devolve o
gadget em RNDIS; `usb.rs` confere o sysfs depois de `--ms-stop` e só chama
`--rndis` de novo se o sistema não tiver voltado sozinho (evita uma segunda
desconexão USB no PC).

### Armazenamento em massa e `/user`

`--ms <partição>` desmonta a partição antes de expô-la ao PC. O único processo
que segurava um arquivo em `/user` no X55 era o próprio launcher
(`/user/.giochi/launcher.log`), então um descritor aberto faria o `umount`
responder `target is busy`. O fluxo implementado é:

1. `log::pausar_arquivo()` fecha o arquivo do log antes de chamar o script
   (o `stderr` continua recebendo as linhas);
2. a partição vem de `/run/giochi/userdata` (`device=...`) ou, na falta dele, de
   `/proc/mounts` para `/user` — nunca é o rootfs;
3. enquanto o modo está ativo, `App::revisar_catalogo` não roda: `/user` está
   com o PC e uma revisão publicaria catálogo vazio;
4. ao sair para outro modo, `giochi-usbnet --ms-stop` devolve a partição,
   `usb.rs` roda `/etc/init.d/S20userdata` (sem argumentos; é idempotente e
   monta `/user` de volta), confere `/proc/mounts` e então
   `log::retomar_arquivo()` reabre o log.

### Arquivos desta mudança

- `crates/core/src/state.rs`: enum `ModoUsb` (`TODOS`, `id`, `de_id`, `step`,
  `desmonta_usuario`, `label`), `Settings.modo_usb`, `settings_rows` 4,
  `settings_ajustavel("system", 3)`.
- `crates/core/src/idioma.rs` + `idioma/tabela.rs`: chaves `SetUsbMode`,
  `UsbRndis`, `UsbEcm`, `UsbHost`, `UsbMassStorage`, `UsbOff`, `ToastUsbMode`,
  `ToastUsbError`, com as dez traduções.
- `crates/core/src/reduce/{navegacao.rs,ajustes.rs,confirmar.rs}` e
  `reduce.rs`: índice 3 de `system` cicla o modo USB; `A` na linha avisa para
  usar as setas.
- `crates/ui-sdl/src/usb.rs` (novo): detecção pelo sysfs (`modo_atual`),
  aplicação (`aplicar`), aplicação do modo salvo no boot (`preparar_inicial`),
  pausa/retomada do log e testes com scripts falsos
  (`GIOCHI_USB_BIN_DIR` sobrepõe o diretório dos scripts).
- `crates/ui-sdl/src/log.rs`: `pausar_arquivo` e `retomar_arquivo`.
- `crates/ui-sdl/src/preferencias.rs`: `ARQUIVO_USB_MODE`,
  `carregar_modo_usb`, `salvar_modo_usb`.
- `crates/ui-sdl/src/views/telas.rs` + `views.rs`: linha "Modo USB" e teste do
  valor padrão.
- `crates/ui-sdl/src/app.rs` e `launcher-star-dust/crates/ui-sdl/src/app.rs`:
  `sync_modo_usb` no `dispatch` e guarda da revisão de catálogo.
- `crates/ui-sdl/src/main.rs` e o `main.rs` do Star Dust: `mod usb`, chamada de
  `usb::preparar_inicial` e log `usb: modo ativo <id>`.

## 2. Atualização pelo launcher (OTA) — 29/12/2026

O Giochi System tem o aplicador `/usr/bin/giochi-update` desde 27/12/2026
(`GIOCHI-SYSTEM/docs/atualizacao.md`): o sistema **verifica e baixa sozinho**
(`--auto` no boot e no gancho do `giochi-net`), mas **só instala com
confirmação**. A confirmação é o que o launcher passou a oferecer:

- Config › Sistema ganhou a linha **Atualização do sistema** (índice 4;
  `settings_rows("system")` passou de 4 para 5). O valor é o que o
  `giochi-update` respondeu: *Verificar atualização*, *Em dia*, *Atualizar para
  0.1.8*, *Indisponível nesta imagem*, ou a fase em andamento (*Verificando…*,
  *Baixando…*, *Instalando atualização…*);
- na abertura do launcher, `ui-sdl/src/atualizacao.rs` roda
  `giochi-update --status --json` numa thread (`--status` não usa rede) e
  preenche a linha;
- `A` na linha 4:
  - se a atualização já está baixada (`disponivel && baixado`), abre direto o
    overlay de confirmação `Overlay::Atualizacao`;
  - senão pede `--check --json`; se houver versão nova e não baixada, roda
    `--baixar` (a linha mostra *Baixando…*) e só então abre a confirmação; sem
    atualização, mostra *O sistema está em dia*; sem internet/relógio errado,
    mostra o toast com a causa (`erro` do JSON: `sem-internet`, `relogio`);
- no overlay de confirmação: `A` chama `/usr/bin/giochi-update --instalar`
  (caminho absoluto, thread própria), mostra *Instalando atualização…* e grava
  `atualizacao: giochi-update --instalar gravou a imagem — reiniciando` em
  `/user/.giochi/launcher.log`; `B` cancela — mas é ignorado enquanto
  `Aplicando`, para não fingir cancelar uma gravação já em curso. Em erro do
  `--instalar`, o overlay fecha, o foco volta à linha 4 e o toast mostra a
  mensagem do `stderr`;
- imagem sem `/usr/bin/giochi-update` (PC, imagem antiga): a linha diz
  *Indisponível nesta imagem* e `A` só avisa; o launcher não tenta baixar nem
  instalar nada por conta própria.

O launcher **não** implementa download nem gravação: quem confere o sha256,
valida o MBR, preserva `/user`, grava a imagem e reinicia é o `giochi-update`
do sistema. O launcher só pergunta, mostra e chama o aplicador por caminho
absoluto — um segundo caminho divergiria em silêncio.

### Arquivos desta mudança

- `crates/core/src/state.rs`: `Overlay::Atualizacao`, `Atualizacao`
  (`lida`, `consultada`, `ausente`, `disponivel`, `baixado`, `versao`,
  `instalada`, `tamanho_bytes`, `fase`, `erro`), `FaseAtualizacao`,
  `AcaoAtualizacao`, `State.atualizacao`, `State.pedido_atualizacao`,
  `settings_rows("system") = 5`.
- `crates/core/src/cmd.rs`: `Cmd::AtualizacaoEstado { estado, abrir }`,
  `Cmd::AtualizacaoFase`, `Cmd::AtualizacaoInstalada(Result<String, String>)`.
- `crates/core/src/reduce/{ajustes,confirmar,telas,navegacao}.rs` e
  `reduce.rs`: linha 4 chama `iniciar_atualizacao`; o overlay confirma com `A`
  (`confirmar_atualizacao`) e `B` volta ao painel (exceto em `Aplicando`).
- `crates/core/src/idioma.rs` + `idioma/tabela.rs`: 16 chaves novas
  (`SetUpdate`, `UpdateCheck`, `UpdateChecking`, `UpdateDownloading`,
  `UpdateApplying`, `UpdateUpToDate`, `UpdateAvailable`, `UpdateUnavailable`,
  `UpdateTitle`, `UpdateBody`, `UpdateConfirm`, `UpdateNoNetwork`,
  `UpdateNoClock`, `ToastUpdateNone`, `ToastUpdateError`,
  `ToastUpdateRestarting`) nas dez colunas.
- `crates/ui-sdl/src/atualizacao.rs`: worker `Atualizador` (`Pedido::Status` /
  `Verificar` / `Instalar`), `estado_de_json`, `ler_estado`, `baixar`,
  `instalar`, `GIOCHI_UPDATE_BIN` para script falso nos testes.
- `crates/ui-sdl/src/views/{telas,overlays,chrome}.rs` + `cenarios.rs`:
  linha na tela, overlay de confirmação, rodapé e `--tela atualizacao`.
- `crates/ui-sdl/src/app.rs` e `launcher-star-dust/.../app.rs`: campo
  `atualizador`, `tick_atualizacao` (drena os `Cmd` da thread) e envio do
  pedido em `dispatch`.

### Verificação (PC, 29/12/2026)

- `bash scripts/compilar-launcher.sh --testes`: **485** testes (270 ui-sdl +
  215 core); Star Dust: **265** testes;
- `atualizacao.rs` cobre: JSON de `--status`, `--check` com versão baixada,
  `sem-internet`, `relogio`, binário ausente, script falso de status/instalar
  (ok e erro), `--check` seguido de `--baixar` e o worker real emitindo
  `AtualizacaoFase(Baixando)` antes de `AtualizacaoEstado { abrir: true }`;
- `reduce.rs` cobre: 5 linhas em `system`, `A` com atualização baixada abrindo
  o overlay, `A` sem atualização pedindo verificação, `--status` sem abrir
  overlay, erro de verificação/instalação virando toast, imagem sem
  `giochi-update`, `B` ignorado em `Aplicando` e o resumo da linha em pt/en.

### Medido no X55 em 30/12/2026 — imagem 0.1.7.1 (`main-9a78acd`)

O X55 rodava a imagem 0.1.7.1 (com `/usr/bin/giochi-update`) e os binários do
launcher do commit `8c98ad9` (os do `bin/` do repositório, md5 idêntico).
Primeiro, com o Wi-Fi conectado por `giochi-net --wifi`, o próprio aparelho
consultou o GitHub:

```console
$ giochi-update --status --json
{"ok":true,"canal":"giochi-os","instalada":"0.1.7.1","disponivel":false,"versao":"0.1.7.1","baixado":false,"arquivo":"","ultima_verificacao":"2026-12-30T06:59:28Z"}
$ giochi-update --check --json
{"ok":true,"canal":"giochi-os","instalada":"0.1.7.1","disponivel":false,"versao":"0.1.7.1","commit":"","tamanho_bytes":72314132,"baixado":false,"arquivo":""}
```

E o launcher, ao subir, chamou o `--status --json` do aplicador (log:
`atualizacao: canal=giochi-update disponivel=false baixado=false versao=-
instalada=0.1.7.1`).

Como não havia release mais nova que a 0.1.7.1, o "tem atualização" foi
produzido apontando `/etc/giochi/os-version` para **0.1.6** (backup em `/user`,
restaurado/sobrescrito pela imagem no fim). O `--check --json` passou a devolver
`instalada: "0.1.6"`, `disponivel: true`, `versao: "0.1.7.1"`,
`tamanho_bytes: 72314132`, `baixado: false`. O launcher foi aberto em
Config › Sistema com o foco na linha 4 (`--tela sistema --foco conteudo:4`) e
os botões foram injetados no `Giochi Gamepad` (`/dev/input/event5`):

| passo | medido |
| --- | --- |
| `A` na linha 4 | log `atualizacao: verificando o canal (giochi-update --check --json)`; o worker chamou `--check --json` e, como `disponivel && !baixado`, chamou `--baixar` |
| download | `giochi-powkiddy-x55-0.1.7.1.img.xz` baixado de verdade do GitHub para `/user/.giochi/update/`: **72 314 132 B**, sha256 `93b21a75…` igual ao `system.imageSha256` do `release.json` da v0.1.7.1; o estado gravou `baixado=1` |
| retorno ao launcher | log `atualizacao: canal=giochi-update disponivel=true baixado=true versao=0.1.7.1 instalada=0.1.6`; o overlay `Overlay::Atualizacao` abriu (captura 720×1280 do overlay) |
| `A` no overlay | log `atualizacao: confirmado — chamando giochi-update --instalar`; o aplicador conferiu o sha256 de novo, remontou `/` em somente leitura, gravou p1+p2, preservou `/user` e reiniciou (`launcher encerrando`; o aparelho sumiu do SSH e voltou com `uptime` novo) |
| depois do boot | `/etc/giochi/os-version` = **0.1.7.1**; `estado` com `instalado_em=2026-12-30T07:04:30Z`, `versao_instalada=0.1.7.1`, `disponivel=0`, `baixado=0`, imagem removida; log do launcher `atualizacao: canal=giochi-update disponivel=false baixado=false versao=0.1.7.1 instalada=0.1.7.1`; `/user` preservado (emuladores ARMv8.0, cartões de ROM, configuração) |

**O que não foi medido:** a transição para uma imagem **mais nova** que a
0.1.7.1 — não existia release nova na data; a instalação acima gravou a própria
0.1.7.1 oficial por cima de si mesma (o caminho de hash, MBR, p1+p2 e reboot é
o mesmo). O `--check`/`--baixar`/`--instalar` do aplicador, porém, foram os do
sistema, sem script falso, pela rede do próprio aparelho.

## 3. Verificação

PC:

- `bash scripts/compilar-launcher.sh --testes`: **485** testes (270 ui-sdl + 215
  core);
- `cargo test --workspace` no Star Dust: **265** testes;
- `cargo clippy --all-targets -- -D warnings` nos dois: sem avisos;
- `cargo check --workspace --no-default-features` nos dois: ok;
- `node scripts/verificar-telas.mjs`: 16 telas × 3 tamanhos, incluindo
  `sistema` com a linha nova cabendo e `atualizacao` (o overlay);
- `node scripts/verificar-capas.mjs` e `bash scripts/verificar-star-dust.sh`:
  ok;
- troca de modo no PC com `GIOCHI_USB_BIN_DIR` apontando scripts falsos: `→` na
  linha 3 executou `giochi-usbnet --ecm`, logou `usb: modo rndis -> ecm
  (Device (ECM))`; com o script falso saindo 1, logou `aviso: modo USB ecm
  falhou: ... FALHA SIMULADA` e voltou a `rndis`;
- `usb.rs` cobre ainda detecção pelos quatro estados do sysfs, comando de cada
  modo, `--device` antes de voltar do Host para RNDIS, recusa de Host sem
  `usb-role-switch`, saída do armazenamento em massa com `--ms-stop` +
  `S20userdata` (e o atalho que não reconstrói o RNDIS já subido), recusa sem
  partição de dados, falha de script com a saída do sistema, e
  `preparar_inicial` aplicando o salvo só quando difere, sem reaplicar
  `mass-storage`/`host`.

**X55 (`main-d78628bf`, 26/12/2026):** binários arm64 do launcher e do Star Dust
instalados por `compilar-launcher-arm64.sh --instalar` com sha256 conferido;
`aparelho.sh verificar` deu **99,9 %** contra a referência do PC, 0 falha de
GPU e o launcher reiniciado pelo supervisor já loga `usb: modo ativo rndis`
(`/user/.config/giochi/usb_mode` ainda não existe no cartão).

**Não medido no X55:** a troca real de modo pelo cabo. Sair de RNDIS para ECM,
Desligado ou Armazenamento desmonta/reconfigura o `usb0` que carrega o próprio
SSH, e o Host é recusado no X55 antes de chamar o script (não há
`usb-role-switch`); o caminho real de cada script é o do Giochi System, já
medido lá. O desmonte/remonte de `/user` no armazenamento em massa e a pausa do
log também não foram exercitados no cartão — estão cobertos pelos testes de
`usb.rs` com scripts falsos; o primeiro teste em X55 deve ser feito com o
console na mão (não por SSH), trocando para Armazenamento, copiando um arquivo
pelo PC e voltando para RNDIS.
