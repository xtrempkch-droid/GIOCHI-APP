# Modo USB no launcher e esqueleto de atualização

> Entregue em 26/12/2026. O modo USB foi verificado no PC (testes, telas e
> scripts falsos) e o início no X55; a **troca de modo pelo cabo** não foi
> exercitada no X55 porque qualquer modo que não seja RNDIS derruba o próprio
> SSH que a carrega (detalhe em §3). A atualização pelo launcher está só como
> esqueleto comentado (§2).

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

## 2. Atualização pelo launcher — esqueleto desativado

O pedido foi deixar pré-pronto, **por comentário**, o suporte a atualização
pelo launcher. Nada baixa, executa ou reinicia hoje:

- `crates/ui-sdl/src/atualizacao.rs` (novo; também compartilhado com o Star
  Dust por `#[path]`) guarda o desenho futuro em comentário: `Atualizacao`,
  `verificar`, `aplicar`, `abrir_overlay`.
- `views/telas.rs` tem a linha de Config › Sistema no índice 4 **comentada**
  (`Chave::SetUpdate` / `SetUpdateNotImplemented`), e o número de linhas de
  `system` continua **4**.
- `reduce/navegacao.rs` tem o ramo `4 => abrir_overlay_atualizacao(state)`
  comentado; `reduce/confirmar.rs` tem o ramo `("system", 4)` comentado.
- As chaves `SetUpdate`, `SetUpdateNotImplemented` e futuros toasts de
  atualização **não existem** em `Chave`/tabela de propósito: `Chave` é
  `#[repr(usize)]` e toda chave precisa das dez traduções; criá-las agora só
  para ficarem sem uso faria a tabela crescer sem tela que as mostre.

Quando o Giochi System tiver um canal/aplicador (por exemplo `giochi-update`
com pacote assinado), a implementação segue os passos descritos no topo de
`atualizacao.rs`: acrescentar as chaves e a linha 4 (subindo `settings_rows` e
`settings_ajustavel`), abrir um overlay de confirmação com aviso de reinício
como o do driver de vídeo, e só então chamar o aplicador com caminho explícito.

## 3. Verificação

PC:

- `bash scripts/compilar-launcher.sh --testes`: **452** testes (246 ui-sdl + 206
  core);
- `cargo test --workspace` no Star Dust: **241** testes;
- `cargo clippy --all-targets -- -D warnings` nos dois: sem avisos;
- `cargo check --workspace --no-default-features` nos dois: ok;
- `node scripts/verificar-telas.mjs`: 15 telas × 3 tamanhos, incluindo
  `sistema` com a linha nova cabendo;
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
