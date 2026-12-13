# Issues para os outros repositórios

Este repositório **não escreve** nos repos vizinhos — regra do dono do projeto em
15/11/2026, registrada em [AGENTS.md](../AGENTS.md) §1.1. Quando o diagnóstico
conclui que a correção mora em repo alheio, ela vira **issue**, com o medido, o
arquivo e a linha, a consequência e o que a correção provavelmente é.

**Estado em 15/11/2026, medido por `list_issues`:** **uma** das cinco existe —
o pedido **5** (fontes), no `GIOCHI-SYSTEM`, como
[issue #5](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/5). As outras
quatro continuam só aqui.

E o repositório vizinho tem **quatro** issues que este documento não numerou:

| Issue | É o pedido | Situação |
| --- | --- | --- |
| `GIOCHI-SYSTEM#1`, `#2`, `#3` | **1** (Bluetooth), em três cópias | corpo **antigo e errado**: pede `CONFIG_HID`/`CONFIG_BT_HIDP`, que já estão na imagem (§6.6 do `AGENTS.md`) |
| `GIOCHI-SYSTEM#4` | **5** (fontes) | **duplicata byte a byte** da #5 |
| `GIOCHI-SYSTEM#5` | **5** (fontes) | canônica |

**`#N` neste documento é sempre do GitHub; o pedido do arquivo é "pedido N".** A
numeração dos dois lados colide de propósito nenhum e já produziu confusão: a #4
do GitHub é a duplicata do pedido 5, e a #4 daqui é o pedido do `GIOCHI-OS`.

A duplicata foi **erro do agente**, e a causa é reutilizável: o `list_issues` de
conferência rodou antes de o segundo clique chegar (a #4 nasceu `22:48:11`, a #5
`22:48:33`), então "a issue não existe" foi dito com as duas já criadas. **O
resultado de um formulário assíncrono não se confere antes do clique** — a leitura
devolve o passado.

O caminho de escrita pelo MCP autentica (`POST` em issue inexistente responde
404, não 401) mas **não cria sozinho**: o `issue_write` renderiza um formulário de
confirmação no VS Code e espera um clique que o agente não dá. Pior: o formulário
**não é garantia de que aparece** — o dono do projeto relatou *"dessa vez não
apareceu o pedido para eu clicar"* sobre uma submissão que, afinal, tinha passado.

Por isso o caminho agora é outro, e não depende de extensão nenhuma:

```bash
node scripts/abrir-issue.mjs --lista        # os cinco pedidos
node scripts/abrir-issue.mjs 5 --abrir      # URL do issues/new, já preenchida
node scripts/abrir-issue.mjs 5 --corpo      # só o corpo, para colar à mão
```

O GitHub aceita `?title=` e `?body=` no `issues/new`, então o texto que está
abaixo vira um link: quem clica é a pessoa, mas clica no formulário **do GitHub**,
que ela já conhece. O corpo sai verbatim daqui (uma segunda cópia envelheceria
diferente da primeira) e os links relativos são reescritos para absolutos — um
`idiomas.md` solto numa issue aponta para 404, porque o corpo deixa este
diretório.

Sem atalho por linha de comando: `gh` não está instalado e não há `GITHUB_TOKEN`
no ambiente.

| # | Repositório | Assunto | Gravidade |
| --- | --- | --- | --- |
| 1 | `GIOCHI-SYSTEM` | `CONFIG_UHID` para BLE + `hidp` no boot | **já corrigido do lado deles** (ver abaixo) |
| 2 | `GIOCHI-SYSTEM` | Wi-Fi não sobrevive ao reboot | **defeito visível ao usuário** |
| 3 | `GIOCHI-SYSTEM` | Raízes `/opt|/user/games` e o `giochi-selftest` | aviso falso no aparelho |
| 4 | `GIOCHI-OS` | `runAppsPhase` grava todo app em `/opt/giochi/apps` | **latente** |
| 5 | `GIOCHI-SYSTEM` | fontes das escritas do launcher (chinês, hindi, bengali) | **o launcher multi-idioma só desenha 7 dos 10** |
| 6 | `GIOCHI-SYSTEM` | `giochi-ports` sem `PYSDL2_DLL_PATH` e sem limpar o `.pugwash-reboot` | **atendido** — medido em 27/11/2026 no `/usr/bin/giochi-ports` da imagem `main-37e08b19` |

### Estado conferido no remoto em 26/11/2026 (antes de reenviar)

Conferir antes de abrir não é zelo: reenviar um pedido já atendido custa uma
duplicata na caixa da outra equipe. O que foi medido, por leitura do repositório
remoto (`search_code` / `get_file_contents`), não da cópia local:

| Pedido | Medição | Veredito |
| --- | --- | --- |
| **1** (Bluetooth) | `device/powkiddy x55/linux.fragment` traz **`CONFIG_UHID=y`** (linha 265) e **`CONFIG_BT_HIDP=m`** (linha 274), com o comentário que cita `/proc/config.gz`; as issues `GIOCHI-SYSTEM#1`, `#2` e `#3` estão **fechadas** (`#3` como `completed`) | **não reenviar** — o corpo antigo era errado, mas o efeito já foi corrigido |
| **2** (Wi-Fi) | `search_code: repo:GIOCHI-SYSTEM update_config` → **0 ocorrências** em 26/11/2026 | **vale** — é o mais grave e o único que ninguém tocou |
| **3** (raízes) | `giochi-selftest` linhas **1128-1131**: `grep -c '"id"'` numa raiz só e o aviso "a grade ficaria vazia" **inalterados** | **vale** |
| **4** (`kind`) | `pipeline.mjs` escreve todo `embedded` em `opt/giochi/apps` e o `index.push` **não tem `kind`**; `apps.mjs` não lê `kind` do `metadata.json` | **vale** |
| **5** (fontes) | já é a issue **`GIOCHI-SYSTEM#5`**, aberta | **não reenviar** |
| **6** (`giochi-ports`) | medido no aparelho em 27/11/2026: `/usr/bin/giochi-ports:235` tem `PYSDL2_DLL_PATH=/usr/lib` e a linha 254 tem `rm -f "$PUGWASH_REBOOT"`, com o `main.py:129` do `pugwash` citado no comentário | **atendido — não reenviar** |

O pedido **1** fica aqui como registro do corpo correto (o que as três issues
fechadas não tinham), para o dia em que alguém precisar reabrir o assunto — e é
a prova de que a autocorreção de 15/11/2026 estava certa: o que faltava era
`CONFIG_UHID` e o `hidp`, não `CONFIG_HID`.

**Como os três foram entregues em 26/11/2026:** `node scripts/abrir-issue.mjs
{2,3,4} --abrir` abriu o formulário do `issues/new` já preenchido no navegador
da máquina. O número só entra na tabela do `AGENTS.md` §17 quando a issue
existir — anunciar "issue criada" sem ter criado é o §10 aplicado à conversa
entre equipes.

**O pedido 6 não precisou de issue.** Foi escrito em 26/11/2026, e em 27/11/2026
a leitura do `/usr/bin/giochi-ports` no aparelho mostrou as duas correções já
aplicadas — a equipe de sistema leu o documento e agiu antes do formulário. É o
desfecho que o §1.1 quer: a correção foi para o wrapper, onde vale para todo
app, e não ficou só no contorno do cartão.


A ordem é por gravidade: a **#2** é a mais grave (a documentação atual deixa o
aparelho pior do que estava), a #1 cobre só BLE depois da correção, e a #4 hoje
acerta por acidente (só há um app `image`) e passa a errar quando houver o
segundo.

### Os quatro pedidos de PortMaster **neste** repositório (26/11/2026)

Antes da tabela acima, este repositório recebeu **quatro** issues iguais sobre o
PortMaster — `GIOCHI-APP#2`, `#3`, `#4` e `#5`, todas com o título *"PortMaster:
listar os ports no launcher e oferecer como app de loja (sideload)"*. Nasceram do
mesmo defeito de mecanismo descrito acima (a conferência antes do clique devolveu
o passado), e a **#2 é a canônica**.

Elas são de **outro assunto**: não são pedidos para repo alheio, são pedidos para
**este** repositório, e foram respondidas em
[`docs/portmaster.md`](portmaster.md):

| Pedido da #2 | Estado |
| --- | --- |
| ports na aba Apps, sem mudar o launcher | **feito** — cartão em `/user/apps/portmaster-<nome>` (26/11/2026) |
| formato do alvo sem `args` | **feito** — o port viaja dentro do script gerado |
| aba "Ports" própria, `args` no `Alvo` | **não feito** — é UX; registrado em §16 do `AGENTS.md` |
| PortMaster como item da loja, declarado sideload | **não feito** — o pacote não é assinado (GPL/LGPL dentro) |

O layout que a #2 sugeria (`entrypoint` na raiz do app) **não funciona**: o
detector exige `bin/` e recusa o resto com `entrypoint inválido`. Medido no R35S.

**As #3, #4 e #5 devem ser fechadas como duplicatas da #2.** O fechamento depende
do mesmo clique de formulário — foi pedido, e o registro de qual foi fechada fica
aqui quando o clique acontecer.


A **#5** é a mais visível para o usuário final: três dos dez idiomas que o
launcher oferece não têm fonte na imagem, e o sintoma é uma tela de quadradinhos.
Ela também é a **mais barata** de corrigir: metade do pedido é ligar um pacote
(`BR2_PACKAGE_WQY_ZENHEI`) que **já está na árvore** e só está desligado.

**Duas destas issues corrigem pedidos anteriores deste repositório**, e isso está
dito dentro de cada uma: a #1 pedia `CONFIG_HID=y` (que já existia, com três
provas falsas), e a #2 pedia `update_config=1` "na imagem" quando o defeito está
na receita de provisionamento. Pedido errado custa a mesma rodada que defeito não
relatado — e a lição está em [AGENTS.md](../AGENTS.md) §13.

---

## 1. `GIOCHI-SYSTEM` — Bluetooth: só falta `CONFIG_UHID`

**Título:** Bluetooth: kernel está completo para HID clássico; falta `CONFIG_UHID` (BLE/HOGP) e `hidp` não sobe no boot

> **Esta issue já foi escrita errada e está corrigida.** A primeira versão pedia
> "o transporte HID do kernel (`CONFIG_HID`/`BT_HIDP`)" e trazia três provas —
> **as três eram falsas**. As provas e o motivo estão no fim, porque a armadilha
> vale mais que o pedido: elas foram para o canal e viraam pedido de mudança de
> imagem para um kernel que já estava certo.
>
> **Ela está aberta três vezes, com o corpo velho:** `GIOCHI-SYSTEM#1`, `#2` e
> `#3`. Este texto é o que deve ser colado **como comentário nas três** — reescrever
> a issue não é possível por aqui (§1.1), e fechá-las sem a correção deixaria o
> pedido errado como última palavra do fio.

### Medido no R35S em 15/11/2026 — `/proc/config.gz`, a fonte que não mente

```console
$ zcat /proc/config.gz | grep -E '^CONFIG_(HID|HID_GENERIC|BT|BT_HIDP|UHID)='
CONFIG_HID=y
CONFIG_HID_GENERIC=y
CONFIG_BT=m
CONFIG_BT_HIDP=m
$ zcat /proc/config.gz | grep UHID
# CONFIG_UHID is not set          <- o único que falta
```

E o transporte funciona:

```console
$ modprobe hidp ; echo rc=$?
rc=0
$ dmesg | grep -i hidp
Bluetooth: HIDP (Human Interface Emulation) ver 1.2
Bluetooth: HIDP socket layer initialized
$ grep -E '^(hidp|bluetooth) ' /proc/modules
hidp 28672 0 - Live ...
bluetooth 507904 1 hidp, Live ...
```

A segunda linha do `dmesg` só é impressa **depois** de a inicialização dar certo.

### O pedido, então

1. **`CONFIG_UHID=y`** — é o único símbolo que falta. Sem `/dev/uhid` o BlueZ não
   consegue criar o dispositivo de entrada de um controle **BLE/HOGP**, e o
   controle pareia e nunca vira `/dev/input/event*`. Medido: `/dev/uhid` não
   existe, e a config diz `# CONFIG_UHID is not set`.
2. **`hidp` carregado no boot** — medido no R35S em 15/11/2026:

   ```console
   $ ls /etc/modules /etc/modules-load.d/ 2>/dev/null
   $ grep -rl hidp /etc/modules /etc/modules-load.d/ /etc/modprobe.d/ 2>/dev/null
   $                                  # <- nenhuma referencia a hidp no autoload
   ```

   Nem `/etc/modules` nem um `modules-load.d/*.conf` citam `hidp`, então o módulo
   `=m` não sobe sozinho: fica fora até alguém rodar `modprobe`. (O estado atual
   do R35S mostra `hidp` carregado porque foi carregado à mão durante este
   diagnóstico — não é o estado de um boot limpo.)

   Baixa gravidade, porque dá para carregar sob demanda — mas o efeito é que o
   primeiro controle pareado depois do boot pode falhar sem motivo aparente, e o
   sintoma ("pareou mas não funciona") não aponta para o módulo.

Para **HID clássico não há nada a mudar no kernel** — `CONFIG_HID=y`,
`CONFIG_HID_GENERIC=y` e `CONFIG_BT_HIDP=m` cobrem o caminho.

### O que continua NÃO medido, e precisa de um aparelho com rádio

O R35S **não tem rádio** (`/sys/class/bluetooth/` vazio, sem `hci0`) e o X55 não
estava na rede em 15/11/2026 (`aparelho.sh procurar` achou só o R35S). Então:

- **não há prova** de que um controle clássico entrega relatório nesta imagem;
- o `disconnected with reason 2` observado no X55 em sessão anterior **não foi
  reproduzido** com o kernel aqui analisado.

O teste decisivo, com um aparelho que tenha rádio e um controle pareado:

```console
$ modprobe hidp
$ bash scripts/aparelho.sh bluetooth
$ bash scripts/aparelho.sh parear <MAC>
$ bash scripts/aparelho.sh input      # lê /dev/input cru, sem mapa
```

Se aparecer um `event*` novo, o transporte funciona e a issue 1 pode ser fechada
só com o item do `UHID`. Se o controle conectar e cair **sem** `event*`, aí sim há
defeito de transporte — e o motivo do BlueZ (em `pareados`) é o próximo dado.

### As três provas falsas, e por que cada uma engana

| Prova usada antes | Por que era falsa |
| --- | --- |
| `modinfo hidp` mostra `depends: bluetooth` sem `hid` | **`modinfo` não existe nesta imagem**: `sh: modinfo: not found`. A linha nunca foi medida — era memória. O equivalente real é `grep hidp /lib/modules/*/modules.dep`, e ele não lista `hid.ko` porque `CONFIG_HID=y` está **embutido no vmlinux**: não há `.ko` para depender |
| `strings hidp.ko \| grep hid_register_driver` devolve vazio | o símbolo no 6.12 é `__hid_register_driver` (gerado pela macro `hid_register_driver`), e `strings` não o mostra. Pior: **não há driver a registrar** — no 6.12 o `hidp` é transport, e o `.ko` referencia `hid_allocate_device`, `hid_parse_report`, `hid_add_device`, `hid_input_report`, `hid_destroy_device`. Esse é exatamente o conjunto de um **transport** |
| `/sys/bus/hid/drivers/hidp` não existe | **é o comportamento correto.** Só um `hid_driver` cria diretório ali; o transport cria `hid_device` e quem aparece no barramento é o `hid-generic`. Esse diretório nunca existiria, em kernel nenhum |

Duas das três mediam a **intenção** ("o módulo parece incompleto") em vez do
efeito ("o módulo carrega e inicializa?"), e a terceira usou uma ferramenta que
não está instalada. A ferramenta do repo do app (`scripts/aparelho.sh bluetooth`)
repetia o mesmo erro e foi corrigida em 15/11/2026: agora ela reporta
`hidp carregado; entrega ao controle NÃO MEDIDA` em vez de "QUEBRADO".

## 2. `GIOCHI-SYSTEM` — Wi-Fi não sobrevive ao reboot

**Título:** Wi-Fi: `update_config` fica fora do caminho de provisionamento — `save_config` responde FAIL e a rede não volta no reboot

### O que foi medido no X55 em 15/11/2026

Conexão real, ponta a ponta, com a rede do dono:

```text
wpa_state=COMPLETED   inet 192.168.1.7/24   ping 192.168.1.1: 0% perda
DNS resolve (github.com)   HTTP ok
```

Mas o `save_config` respondia **`FAIL`**, em silêncio, e a rede sumia no reboot.
A causa foi medida, não deduzida — ela depende da ordem:

| Passo | `save_config` |
| --- | --- |
| como está hoje | **`FAIL`** |
| criando o arquivo com `update_config=1` e reiniciando o `wpa_supplicant` | **`OK`**, e o `ssid=` aparece no arquivo |
| matando e subindo o supplicant de novo | reconecta **sozinho** (`wpa_state=COMPLETED`) |
| **reboot do aparelho** | subiu, associou e pediu DHCP **sem ninguém tocar em nada** |

A `update_config` só é lida na **partida** do supplicant — daí a linha do meio da
tabela falhar e a seguinte funcionar.

### O arquivo existe, e é o template do Buildroot — medido no R35S em 15/11/2026

```console
$ ls -l /etc/wpa_supplicant.conf
-rw-r--r--    1 root     root            78 Nov 15  2026 /etc/wpa_supplicant.conf
$ cat /etc/wpa_supplicant.conf
ctrl_interface=/var/run/wpa_supplicant
ap_scan=1

network={
  key_mgmt=NONE
}
```

Não tem `update_config`, e é por isso que `save_config` responde `FAIL`: essa
opção só é lida na **partida** do supplicant.

**Correção de uma afirmação minha anterior:** o pedido de 15/11/2026 dizia
"pôr `update_config=1` em `/etc/wpa_supplicant.conf`", supondo que o arquivo
nascesse com a imagem. Ele nasce — mas **com o que não deve** e sem o que falta,
e a receita de provisionamento abaixo é o que estraga a diferença.

### Três defeitos, e o segundo é pior que o original

**(a) `S40wifi` diz o contrário do que é.** Linhas 5-7:

```sh
# O arquivo /etc/wpa_supplicant.conf NAO vem na imagem: ele carrega a senha da
# rede do usuario, e senha nao se versiona.
```

O arquivo **vem** — é o template do Buildroot listado acima, e ele não tem senha
nenhuma (é `key_mgmt=NONE`, justamente sem credencial). O comentário está errado
e, pior, a conclusão que ele induz ("não há arquivo, não há `ctrl_interface`") é a
que faz alguém tratar o `>` como inofensivo.

A guarda de verdade deste repositório é outra e está certa:
`scripts/build-device.sh:1236-1249` **falha o build** se o `target/` tiver
`ssid=`/`psk=` em `/etc/wpa_supplicant.conf`. Essa não deve sair.

**(b) A receita de provisionamento destrói o arquivo.**
`docs/x55-bringup.md:618-628` publica:

```sh
wpa_passphrase 'MINHA-REDE' 'MINHA-SENHA' > /etc/wpa_supplicant.conf
chmod 600 /etc/wpa_supplicant.conf
```

O `>` **trunca**. `wpa_passphrase` emite só o bloco `network={ ssid= ... psk= ... }`,
então depois deste comando o arquivo **perde `ctrl_interface` e `ap_scan`**:

- sem `ctrl_interface`, **`wpa_cli` não consegue falar com o supplicant** — a tela
  de Wi-Fi do launcher inteira para de funcionar, e o sintoma ("não lista redes,
  não conecta") não aponta para a receita que foi seguida antes do reboot;
- sem `update_config`, `save_config` continua `FAIL`.

Ou seja: seguir a documentação deixa o aparelho **pior** que não seguir. É o
defeito mais grave das quatro issues deste documento, e é de documentação.

**(c) O placeholder vazio faz a tela procurar para sempre.**
`network={ key_mgmt=NONE }` sem `ssid` faz o supplicant subir e entrar em
`SCANNING` atrás de uma rede aberta sem nome. A tela fica em "procurando…" e
nunca acha nada. Não é "sem Wi-Fi" — é um bloco que parece uma rede.

### O que a correção provavelmente é

Preservar o template e **acrescentar** a linha, em vez de sobrescrever:

```sh
CONF=/etc/wpa_supplicant.conf
{ printf 'ctrl_interface=/var/run/wpa_supplicant\nap_scan=1\nupdate_config=1\ncountry=BR\n';
  wpa_passphrase 'MINHA-REDE' 'MINHA-SENHA'; } > "$CONF"
chmod 600 "$CONF"
/etc/init.d/S40wifi restart
```

E, no `S40wifi`:

1. **corrigir o comentário das linhas 5-7** — o arquivo vem na imagem como
   template sem credencial; o que não vem é a `network={}` do usuário;
2. **garantir `ctrl_interface` e `update_config` no `start`** quando o arquivo
   existir e não os tiver. São configuração, não credencial: não esbarram na
   guarda do `build-device.sh`;
3. **remover o `network={ key_mgmt=NONE }` vazio** antes de subir o supplicant,
   ou não subir quando não houver `network={}` com `ssid=` — um placeholder que
   parece rede custa uma sessão de diagnóstico em campo.

### Como conferir

```console
$ grep -c 'ctrl_interface' /etc/wpa_supplicant.conf # 1   <- wpa_cli volta a funcionar
$ grep -c 'update_config=1' /etc/wpa_supplicant.conf # 1
$ wpa_cli save_config                                # OK
$ grep -c 'ssid=' /etc/wpa_supplicant.conf           # >= 1, e o ssid certo
$ reboot
$ # sem tocar em nada:
$ wpa_cli status | grep wpa_state                    # COMPLETED
$ ip -4 addr show wlan0 | grep inet                  # tem IP
```

A primeira linha é a que pega a regressão que a receita antiga causava: sem
`ctrl_interface` o `wpa_cli` não responde, e aí **nenhum** dos comandos seguintes
tem como passar.

### Consequência do lado do app, enquanto não for corrigido

O launcher detecta a falha e **diz na tela**:

> Conectado a X — a rede não foi salva: vai pedir a senha de novo

Antes isso ia só para o `stderr`, que ninguém lê no aparelho: o usuário
reiniciava e encontrava o console desconectado sem nenhuma pista.

---

## 3. `GIOCHI-SYSTEM` — Raízes de jogos e apps no aparelho

**Título:** Raízes separadas `/opt|/user/games` e `/opt|/user/apps`: o selftest e o layout não acompanharam

### O que mudou no app (decisão do dono, 15/11/2026)

> "os apps deverão ficar em locais diferentes dos jogos para que a detecção não
> se confunda"

O launcher passou a **detectar** apps e jogos do disco, em quatro raízes:

```text
jogos:  /opt/giochi/games    /user/games
apps:   /opt/giochi/apps     /user/apps
```

O `kind` do `metadata.json` (`"game"` | `"app"`) decide a aba; ausente vale
`game`, por compatibilidade. Detalhes em
[`docs/integracao.md`](integracao.md) §2.1 e AGENTS.md §6.9.

### O que precisa acompanhar deste lado

**(a) `giochi-selftest` conta uma raiz só.** Hoje:

```sh
# device/common/rootfs-overlay/usr/bin/giochi-selftest:998-1003
if [ -r /opt/giochi/apps/index.json ]; then
    pass "catálogo de apps: $(grep -c '"id"' /opt/giochi/apps/index.json) app(s)"
else
    warn "sem /opt/giochi/apps/index.json — a grade ficaria vazia"
fi
```

Dois problemas concretos:

- conta linhas com `"id"` no índice e não confere se as pastas existem — o número
  pode ser 4 com zero binários no disco, que é o falso verde que este projeto
  combate;
- a mensagem "a grade ficaria vazia" **deixou de ser verdade**: desde 15/11/2026 o
  launcher varre o disco e um índice vazio não esvazia nada. O aviso manda
  procurar problema no lugar errado.

**(b) As raízes de jogos não são criadas por ninguém.** `grep` em todo o repo não
acha `mkdir` de `/opt/giochi/games` nem `/user/games`, e nenhuma entrada em
`device/common/rootfs-overlay`. Medido no R35S em 15/11/2026:

```console
$ for d in /opt/giochi/games /user/games /opt/giochi/apps /user/apps; do
>   printf '%-22s ' "$d"; [ -d "$d" ] && echo existe || echo "NAO EXISTE"; done
/opt/giochi/games      NAO EXISTE
/user/games            existe
/opt/giochi/apps       existe
/user/apps             existe
```

A raiz de **jogos da imagem** é a única que falta — ela nunca foi criada porque
até 15/11/2026 todo jogo morava em `/opt/giochi/apps`. Pasta que não existe é inofensiva para a
detecção (ela só não varre), mas:

- `device/common/rootfs-overlay/etc/giochi/pontos-de-montagem:19-23` descreve
  `/user` como "dados do usuario, incluindo jogos instalados pela loja" e diz que
  a partição de dados **ainda não foi implementada**. Está correto e serve; só
  falta contar que agora há **duas** subpastas com papéis distintos;
- quem instala um `.giochi` no aparelho (`instalar-do-cartao.sh`, no repo do app)
  já cria a pasta de destino. Então isto é arrumação, não bloqueio — por isso a
  gravidade desta issue é a menor das três do System.

### Como conferir

```console
$ ls -d /opt/giochi/games /user/games /opt/giochi/apps /user/apps
$ giochi-selftest | grep -i catálogo
```

O esperado: as quatro raízes listadas (existentes ou criadas vazias) e uma
contagem que confira o binário de cada entrada, não só o número de linhas do
índice.

---

## 4. `GIOCHI-OS` — `runAppsPhase` grava todo app em `/opt/giochi/apps`

**Título:** Fase apps: o overlay e o índice ignoram o `kind` — app `image` e jogo `image` caem na mesma raiz

### Onde

`scripts/lib/pipeline.mjs:38-80`, na fase `apps`:

```js
const appsDir = path.join(overlayDir, "opt", "giochi", "apps");   // linha 39
...
for (const app of apps.embedded) {
  const target = path.join(appsDir, app.id);                      // linha 51
  ...
  index.push({
    id: app.id,
    version: app.version,
    entrypoint: app.entrypoint,
    dir: `/opt/giochi/apps/${app.id}`,                            // linha 72
  });                                                             // linhas 68-73
}
```

### Consequência

Desde 15/11/2026 o launcher separa jogos e apps em raízes distintas:

```text
jogos:  /opt/giochi/games    /user/games
apps:   /opt/giochi/apps     /user/apps
```

e classifica por `kind` no `metadata.json`. Um **jogo** `image` publicado por esta
fase vai para `/opt/giochi/apps/<id>` e o índice o anuncia lá — o launcher o
desenha na aba correta (a declaração vence o lugar) e escreve uma linha de aviso a
cada abertura:

```text
catálogo: cobrinha (/opt/giochi/apps/cobrinha) está em /opt/giochi/apps, que é raiz
  de outro tipo; o lugar de um jogo é /opt/giochi/games
```

**Hoje isso não acontece porque só existe um app `image`** — `musica`, que é
`kind: "app"`. A fase acerta por acidente. No dia em que um jogo voltar para
`app/apps.json` com `distribution: "image"`, a imagem sai com o jogo na raiz de
app e um aviso por abertura.

### Por que vale corrigir antes de acontecer

A regra do projeto é não aceitar falso verde. Aqui o estado atual é "verde por
falta de caso", que é a mesma família do `--teclas` que aplicava teclas antes de a
tela existir e imprimia um estado plausível e inalterado.

### O que a correção provavelmente é

`scripts/lib/apps.mjs:310` já monta a entrada de `embedded`; basta incluir o
`kind` lá (lido do `metadata.json`, com o default `"game"`) e então:

- `pipeline.mjs`: escolher `opt/giochi/games` ou `opt/giochi/apps` por `app.kind`,
  mantendo o `rmSync`/`mkdirSync` para **as duas** raízes (a recriação é o que
  apaga app removido do catálogo — a lição de 14/11/2026 já está no comentário
  das linhas 44-49);
- `index.push`: `dir: \`/opt/giochi/${app.kind === "app" ? "apps" : "games"}/${app.id}\``;
- `index.push`: acrescentar `kind` à entrada — o launcher já o lê e o default
  ausente é `game`, então isto é compatível com índice antigo.

O contrato do índice está em
[`docs/integracao.md`](https://github.com/xtrempkch-droid/GIOCHI-APP/blob/main/docs/integracao.md)
§2.1 (repo do app).

### Como conferir

O caso de teste que falta em `tests/pipeline.test.mjs`: um app `kind: "app"` e um
`kind: "game"`, ambos `distribution: "image"`, e a asserção de que o overlay tem
`opt/giochi/apps/<app>` **e** `opt/giochi/games/<jogo>`, com o `index.json`
declarando o `dir` e o `kind` de cada um.

### Medido no X55 em 01/12/2026, build `main-2459559` — ainda acontece

Continua tal e qual: os **quatro** jogos da imagem estão em `/opt/giochi/apps`,
e o índice do sistema os anuncia lá.

```console
$ for d in /opt/giochi/apps/*/; do
    printf '%s ' "$(basename $d)"; grep -o '"kind"[^,]*' $d/metadata.json; done
cobrinha         (sem kind → default "game")
giochi-defender  (sem kind → default "game")
giochi-tower     (sem kind → default "game")
neon-drift       "kind": "game"
launcher         (tema)
launcher-star-dust (tema)
musica           "kind": "app"

$ cat /opt/giochi/apps/index.json | grep -c '"/opt/giochi/apps/'
5     # os quatro jogos + o musica, todos na mesma raiz
```

O efeito visível hoje não é cartão morto — é o **catálogo de nós** reclamando em
todo `aparelho.sh catalogo`, com quatro linhas por execução:

```text
aviso: cobrinha — está na raiz do outro tipo (kind declarado não bate com a
       pasta): /opt/giochi/apps/cobrinha — o lugar de um jogo é /user/games
```

Isso é o gerador do app honrando a regra de 15/11/2026; a raiz é que está errada
na origem. Enquanto os dois lados discordarem, o aviso é o preço — e é melhor
que o silêncio que existia antes.

**Observação para o pedido, não para a correção:** `cobrinha`, `giochi-defender`
e `giochi-tower` não declaram `kind` no `metadata.json` (vêm do repositório de
jogos, que não é deste). O default `"game"` acerta hoje; declarar é o que impede
o erro no dia em que um deles virar app. Não é bloqueio deste pedido.

---

## 5. `GIOCHI-SYSTEM` — fontes para chinês, hindi e bengali (o launcher fala 10 idiomas)

> **Criada:** [GIOCHI-SYSTEM#5](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/5).
> A `#4` do mesmo repositório é uma **duplicata byte a byte** desta, aberta 22 s
> antes, e foi fechada como duplicata. Responder na **#5**.
>
> Esta nota fica **antes** do título de propósito: o `abrir-issue.mjs` monta o
> corpo a partir da linha `**Título:**`, então o que está acima dela é
> procedência — não vai para a issue. Um "Criada: #5" dentro do corpo de uma
> issue nova seria informação sobre o passado do arquivo, não sobre o pedido.

**Título:** launcher multi-idioma: faltam fontes de CJK, devanágari e bengali — `zh`/`hi`/`bn` saem em quadradinhos

### O que mudou deste lado

O launcher passou a ter os **dez idiomas do site** em 15/11/2026
([idiomas.md](idiomas.md)). A escolha funciona, a interface traduz e o desenho
escolhe a fonte **por string**: a principal (DejaVu) desenha o latim, e a fonte da
escrita entra só no texto que ela não cobre. Nada disso precisa de mudança no
sistema — **desde que as fontes existam na imagem**. Três não existem.

### Medido no R35S, imagem `built_at_utc=2026-11-15T21:00:56Z`

```console
$ find /usr/share/fonts -type f | wc -l
21
$ find / -name 'Noto*' -maxdepth 6 2>/dev/null | head -5
$ find / -name '*wqy*' -o -name '*Droid*' 2>/dev/null | head -5
```

Vinte e uma fontes, **todas DejaVu**. Nenhuma Noto, nenhuma WenQuanYi.

E o veredito, medido com o `TTF_GlyphIsProvided` do próprio aparelho (comando
novo `giochi-launcher --fontes`, que roda por SSH sem tela):

```console
$ giochi-launcher --fontes --idioma pt
veredito: 15/15 caractere(s) cobertos por /usr/share/fonts/dejavu/DejaVuSans.ttf
$ giochi-launcher --fontes --idioma zh
veredito: 5/8 caractere(s) cobertos por /usr/share/fonts/dejavu/DejaVuSans.ttf
$ giochi-launcher --fontes --idioma hi
veredito: 1/11 caractere(s) cobertos por /usr/share/fonts/dejavu/DejaVuSans.ttf
$ giochi-launcher --fontes --idioma bn
veredito: 1/10 caractere(s) cobertos por /usr/share/fonts/dejavu/DejaVuSans.ttf
```

| Idioma | Cobertura medida | Efeito na tela |
| --- | --- | --- |
| `en`, `es`, `fr`, `pt` | **15/15** | legível |
| `ru` | **10/10** | legível |
| `ar`, `ur` | **10/10** | legível — e com shaping correto (abaixo) |
| `zh` | **5/8** | quadradinho nos caracteres que faltam |
| `hi` | **1/11** | praticamente tudo quadradinho |
| `bn` | **1/10** | idem |

O log avisa uma vez por execução:

```text
aviso: nenhuma das 1 fonte(s) cobre "中文" — o texto sai com glifo faltando
       (instale a fonte do idioma; ver docs/idiomas.md)
```

### A consequência

O usuário escolhe हिन्दी na tela de boas-vindas e recebe uma interface de
quadradinhos. **Não é falha do launcher** — ele traduziu e pede a fonte certa; a
imagem é que não tem a fonte. Hoje o app **degrada e avisa**, o que é melhor que
não abrir e pior que funcionar. A lista de idiomas continua utilizável porque cada
linha mostra o nome nativo **e** o nome em inglês à direita.

### O pedido — e ele é barato, porque metade já está na árvore

**O `BR2_PACKAGE_WQY_ZENHEI` já existe no Buildroot de vocês e está desligado.**
Medido nos três `buildroot.config` gerados:

```console
$ grep -n WQY out/_local-r35s-*/buildroot.config out/powkiddy-x55/buildroot.config out/powkiddy-x35h/buildroot.config
995:# BR2_PACKAGE_WQY_ZENHEI is not set      ← r35s
1000:# BR2_PACKAGE_WQY_ZENHEI is not set     ← x55
956:# BR2_PACKAGE_WQY_ZENHEI is not set      ← x35h
```

Ou seja: para o **chinês**, a correção é **uma linha por defconfig**, sem baixar
nada novo.

| Escrita | Como obter | Custo |
| --- | --- | --- |
| CJK (chinês) | `BR2_PACKAGE_WQY_ZENHEI=y` — **já na árvore** | poucos MB, sem fonte nova no repositório |
| devanágari (hindi) | `BR2_PACKAGE_NOTO` + família devanágari, **ou** copiar `NotoSansDevanagari-Regular.ttf` para `/usr/share/fonts/truetype/noto/` | **224 KB** (medido) |
| bengali | idem, `NotoSansBengali-Regular.ttf` | **200 KB** (medido) |
| árabe (opcional) | `NotoNaskhArabic-Regular.ttf` | 172 KB — **não é necessário**: o DejaVu cobre o alfabeto árabe (10/10 medido) |

Tamanhos conferidos no PC com `du -h`, para não pedir "um pacote de fontes" sem
número: `NotoSansCJK-Regular.ttc` = **19 MB** (por isso o `wqy-zenhei`, que é bem
menor, é a escolha certa para uma imagem de console).

### Um detalhe que precisa acompanhar, senão o pacote não resolve

O Buildroot instala cada fonte na **sua própria** pasta
(`wqy-zenhei` → `/usr/share/fonts/wqy-zenhei/`), e não numa comum. O app passou a
procurar também em `/usr/share/fonts/wqy-zenhei`,
`/usr/share/fonts/wqy-microhei` e `/usr/share/fonts/truetype/wqy` **neste mesmo
commit** — então ligar o pacote já funciona, sem segunda rodada.

Se preferirem um caminho único, `/usr/share/fonts/truetype/noto/` também está na
lista e é o que o Debian usa.

### Como conferir (sem precisar de tela)

```bash
giochi-launcher --fontes --idioma zh     # tem de dar 8/8
giochi-launcher --fontes --idioma hi     # tem de dar 11/11
giochi-launcher --fontes --idioma bn     # tem de dar 10/10
```

O comando sai com o veredito medido, então a conferência é uma linha por idioma.

### O que **não** é pedido para o System (e este arquivo já errou nisso)

A versão anterior desta issue dizia "`SDL2_ttf` sem HarfBuzz, as letras árabes
saem isoladas". **Estava errado, e era suposição.** Medido no R35S:

```console
$ readelf -d /usr/lib/libSDL2_ttf-2.0.so.0 | grep -i needed
 (NEEDED)  Shared library: [libharfbuzz.so.0]
```

O `defconfig` de vocês liga `BR2_PACKAGE_HARFBUZZ=y` — e ele chega ao `SDL2_ttf`
de fato. A contraprova visual: o mesmo texto árabe no aparelho (KMSDRM) e no PC
dá **99,8%** de identidade; se um dos dois não fizesse shaping, as formas isoladas
contra as conectadas derrubariam esse número.

O que **continua** faltando em `ar`/`ur` é **bidi de parágrafo misto** (árabe +
número + latino na mesma linha) e layout espelhado — e isso é do `SDL2_ttf` (que
faz shaping por *run*, não reordena parágrafo) e do layout do app, **não da
imagem**. Fonte não conserta, e por isso não entra neste pedido.

## 6. `GIOCHI-SYSTEM` — `giochi-ports` roda o `pugwash` sem duas coisas do caminho oficial, e a GUI não abre

**Título:** giochi-ports: a GUI do PortMaster não abre — faltam `PYSDL2_DLL_PATH` e a limpeza do `.pugwash-reboot`

> **ATENDIDO** — medido no R35S em 27/11/2026, imagem `main-37e08b19`. As duas
> correções estão no `/usr/bin/giochi-ports`, uma ao lado da outra, com o
> `main.py:129` do `pugwash` citado no comentário:
>
> ```text
> 235:PYSDL2_DLL_PATH=/usr/lib
> 236:export PYSDL2_DLL_PATH
> 254:PUGWASH_REBOOT="$pm/.pugwash-reboot"
> ```
>
> **Não reenviar.** O que resta abaixo é o registro do defeito como foi medido,
> e continua valendo como prova de por que o caminho oficial não pode ser
> encurtado sem repor o que ele faz. O cartão da loja (§3c de
> [`portmaster.md`](portmaster.md)) mantém a cópia das duas — é defesa para
> imagem antiga, não contorno de defeito vivo, e as duas são idempotentes
> (`VAR=valor` e `rm -f`).

### O que foi medido no R35S em 26/11/2026 (imagem `e0d74e6`, PortMaster `2026.11.17-0700`)

O `giochi-ports --liberar-drm` libera o DRM corretamente (o launcher sai por
`SIGTERM`, medido), sobe o `bwrap` e chama `python3 ./pugwash`. A GUI **não
aparece** — e são dois defeitos independentes, cada um com um sintoma diferente.

#### (a) Sem `PYSDL2_DLL_PATH`, o pysdl2 carrega o SDL2 do pacote

```text
  File "/user/ports/PortMaster/exlibs/sdl2/ext/common.py", line 99, in init
    raise_sdl_err("initializing the {0} subsystem".format(s))
sdl2.ext.err.SDLError: 'Error encountered initializing the video subsystem: No available video device'
```

A GUI é `pysdl2`. Sem a variável, o `pysdl2` resolve o SDL2 por
`exlibs/sdl2` — a cópia que o próprio pacote do PortMaster traz, **sem KMSDRM**.
O erro aponta para o `pysdl2` e não para o driver, então a pista engana quem
procura no lugar errado.

O caminho oficial deles já resolve isso em
`/user/ports/PortMaster/utils/pm_launch.txt:35-38`:

```sh
## Which SDL2 the GUI loads (pysdl2), after pm_hook_env.
pm_hook_gui_env() {
  export PYSDL2_DLL_PATH="/usr/lib"
}
```

Com `PYSDL2_DLL_PATH=/usr/lib` o mesmo comando passa a dar
`kmsdrm not available` **só quando o `card0` está ocupado** — e abre quando está
livre. Ou seja: é a variável que troca o SDL2 do pacote pelo da imagem.

#### (b) O `.pugwash-reboot` que sobra faz o `pugwash` pular a GUI e sair

Com a variável corrigida, a GUI abria e **fechava em menos de um segundo**, sem
mensagem nenhuma. A causa está em `pylibs/pugwash/main.py:129-131`:

```python
reboot_file = (harbourmaster.HM_TOOLS_DIR / "PortMaster" / ".pugwash-reboot")
if not reboot_file.is_file():
    with pm.enable_cancellable(True):
        pm.run()
```

O arquivo é o pedido de "reinicie-me" que o `pugwash` deixa quando se
auto-atualiza (`pylibs/pugwash/update.py:112`). O laço oficial apaga antes de
cada execução (`pm_launch.txt:154`, `$ESUDO rm -f "${controlfolder}/.pugwash-reboot"`)
e reexecuta quando ele reaparece. O `giochi-ports` chama o `pugwash` **direto**,
sem passar por esse laço, então:

- um arquivo deixado por **qualquer** execução anterior faz a GUI nunca abrir —
  medido: o do R35S era de **20/11** (`-rw-r--r-- 0 Nov 20 06:53`) e nada abria
  desde então;
- e quando o `pugwash` pede reinício de verdade (auto-update, troca de tema), o
  pedido é ignorado.

É a mesma família do marcador de DRM que já foi corrigido do lado de vocês:
estado que sobra de uma execução e mente sobre a próxima.

### A prova de que as duas bastam

Removido o arquivo e exportada a variável, o mesmo
`giochi-ports --liberar-drm` mantém o `pugwash` no ar **de t=15 s a t=99 s** (a
janela inteira do teste, com relógio de verdade), marcador de DRM presente,
launcher morto, **zero** erro de vídeo. Quando a GUI termina, o marcador some e o
supervisor devolve o launcher com o `card0` aberto.

### O que a correção provavelmente é

No `/usr/bin/giochi-ports`, antes de chamar o `pugwash`:

```sh
# A GUI é pysdl2: sem isto ele carrega o SDL2 de exlibs/, que não tem KMSDRM.
PYSDL2_DLL_PATH=/usr/lib
export PYSDL2_DLL_PATH

# Pedido de reinício de uma execução anterior: sem apagar, o pugwash pula a GUI.
rm -f "$pm/.pugwash-reboot"
```

E, para o reinício **de verdade** (auto-update/tema) não se perder, o
equivalente do laço deles:

```sh
while :; do
    "$BWRAP" ... "$py" ./pugwash "$@"
    [ -f "$pm/.pugwash-reboot" ] || break
    rm -f "$pm/.pugwash-reboot"
done
```

O laço tem uma consequência que vale decidir: cada volta do `pugwash` reabre o
display, e o marcador de DRM do `giochi-ports` (`/run/giochi/dev-free-console`)
continua válido durante todas elas — o supervisor só devolve a interface quando
o wrapper inteiro sai. É o comportamento desejado, mas é bom que esteja escrito.

### Estado do lado do app (workaround, não correção)

O cartão que este repositório gera em `/user/apps/portmaster/` executa
`giochi-ports --liberar-drm` e **faz as duas coisas antes**, com o comentário do
porquê em cada uma. Foi o que fez a loja abrir no R35S hoje:

```sh
PYSDL2_DLL_PATH=/usr/lib
export PYSDL2_DLL_PATH
for d in $GIOCHI_PORTS/PortMaster /roms/ports/PortMaster ...; do
    [ -f $d/.pugwash-reboot ] && rm -f $d/.pugwash-reboot
done
exec giochi-ports --liberar-drm
```

O workaround funciona, mas vive no lugar errado: **todo** frontend que chamar o
`giochi-ports` (o launcher, a loja do PC, um `giochi-ports --rodar` de um port
que abra a GUI) repete a mesma dança, e o primeiro que esquecer volta a ter "a
loja não abre". Corrigir no `giochi-ports` resolve para todos de uma vez — e o
laço de reinício só existe lá.

### Como conferir

```console
# o SDL2 que o pysdl2 carrega
$ PYSDL2_DLL_PATH=/usr/lib python3 -c "import sdl2; print(sdl2.__file__)"
$ ls /user/ports/PortMaster/.pugwash-reboot    # não pode existir antes de abrir

# a GUI tem de ficar no ar, não sair em 1 s
$ SDL_VIDEODRIVER=kmsdrm giochi-ports --liberar-drm
$ for i in 1 2 3; do sleep 15; pgrep -fa './pugwash'; done   # vivo nas três

# e o reinício de verdade continua sendo atendido (o laço)
$ touch /user/ports/PortMaster/.pugwash-reboot
$ # depois de fechar a GUI, ela tem de reabrir uma vez
```

Detalhe do lado do app, com as medições e a tabela de sintomas:
[`docs/portmaster.md`](https://github.com/xtrempkch-droid/GIOCHI-APP/blob/main/docs/portmaster.md) §3c.

---

## 7. `GIOCHI-SYSTEM` — a p3 tem 115 GiB na tabela e **702 MiB** de filesystem: jogo grande não cabe

> **ATENDIDA** — verificada na imagem `main-64b7d0d6`, construída em
> 01/12/2026. A p3 e o filesystem dentro dela têm **120761344 KiB os dois**
> (`cat /proc/partitions` e `df -k /user` concordam pela primeira vez), e o
> `/run/giochi/userdata` registra `particao_kib`/`filesystem_kib` — o item 3
> saiu melhor que o pedido, porque o número passou a ser de quem montou e o app
> não precisa mais do `df`. O `grow` agora compara **filesystem × partição**
> (`tamanho_fs_setores` + `_precisa_fs`), reformata exFAT **só se estiver
> vazio**, roda `e2fsck` antes do `resize2fs` quando o ext4 está com
> `needs_recovery`, e adia para o próximo boot quando o kernel não releu a
> tabela. **Não reenviar.** O texto abaixo é o registro do defeito como foi
> medido.
>
> **Criada:** [GIOCHI-SYSTEM#8](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/8)
> em 01/12/2026, fechada como concluída no mesmo dia. Conferido antes de abrir: nenhuma issue nos dois repositórios
> vizinhos tratava de partição, filesystem ou espaço — a busca foi feita por
> `p3`, `userdata`, `exfat`, `partição`, `filesystem`, `grow`, `resize`, `GiB` e
> `MiB`.
>
> Esta nota fica **antes** do título de propósito: o `abrir-issue.mjs` monta o
> corpo a partir da linha `**Título:**`, então o que está acima dela é
> procedência — não vai para a issue.

**Título:** S20userdata: a partição de dados tem 115 GiB e o exFAT dentro dela tem 702 MiB — o `grow` não percebe

### O que foi medido no X55 em 01/12/2026 (imagem `main-2459559`)

```console
$ cat /proc/partitions | grep mmcblk1
 179        0  122138624 mmcblk1        # 116,5 GiB
 179        1     262144 mmcblk1p1      #   256 MiB  /boot   vfat
 179        2    1048576 mmcblk1p2      #  1,0 GiB  rootfs
 179        3  120761344 mmcblk1p3      # 115,2 GiB  ← a partição está certa

$ df -k /user | tail -1
/dev/mmcblk1p3   718848   6048   712800   1% /user     # ← 702 MiB de filesystem
```

A partição tem **115,2 GiB** e o filesystem que a preenche tem **702 MiB**. Todo
o resto da partição é espaço que nenhum arquivo alcança: o `df` reporta 702 MiB
porque é o tamanho do exFAT, não o da partição.

O `/proc/mounts` confirma o tipo, que também diverge do que o app supõe:

```console
$ grep mmcblk1p3 /proc/mounts
/dev/mmcblk1p3 /user exfat rw,relatime,fmask=0000,dmask=0000,...
```

### Por que o `grow` do `S20userdata` não conserta

O bloco `giochi-system:grow` compara **partição × disco**:

```sh
_novo_tam=$(( _disco_setores - _lba_ini - 2048 ))
[ "$_novo_tam" -gt "$_lba_tam" ] || return 0    # ← sai aqui, sempre
```

Neste aparelho a p3 **já está** no tamanho máximo, então `_novo_tam` ≈ `_lba_tam`
e a função retorna sem tocar em nada. A comparação que falta é a que importa:
**filesystem × partição**. O caso "partição certa, filesystem pequeno" não é
coberto por nenhum dos dois ramos (`resize2fs` para ext4, reformatar para exFAT).

Não há como crescer exFAT no lugar — a correção é reformatar quando o
filesystem não preenche a partição, com a mesma guarda de "só se estiver vazia"
que o ramo exFAT já usa. Na prática, para quem já tem a imagem gravada, o
caminho é copiar o conteúdo, `mkfs.exfat` na p3 e devolver.

### A consequência, medida no app

Um jogo empacotado de 803 MiB (`supertuxkart.giochi`, build ARM64 do itch.io)
**não cabe** nos 696 MiB livres. O painel do PC agora recusa antes de enviar:

```text
não cabe: supertuxkart.giochi tem 803.2 MiB e o console tem 696.1 MiB livres
em /user (de 702.0 MiB). O pacote ocuparia 114% da partição de dados inteira.
```

Note o `114%`: o pacote é maior que a **partição de dados inteira** como ela
está hoje. Jogos de 1–2 GB — comuns no itch.io — não têm onde caber num cartão
de 128 GB que só oferece 702 MiB.

### O que se pede

1. No `S20userdata`, depois do `grow` da tabela, conferir **também** o tamanho do
   filesystem contra o da partição, e reportar no log quando ele não preenche.
2. Na construção da imagem, criar a p3 com o filesystem do tamanho da partição
   (ou deixá-la sem filesystem, para o primeiro boot formatar com o tamanho
   final, como o ramo exFAT já sabe fazer).
3. Registrar no `/etc/giochi/build-info.txt` ou num arquivo de estado o tamanho
   da p3, para o app poder dizer "seu `/user` tem 702 MiB" sem precisar do `df`.

### Como conferir

```console
$ cat /proc/partitions | grep mmcblk1p3     # KiB da partição
$ df -k /user | tail -1                     # KiB do filesystem
# os dois têm de bater (a menos do arredondamento de 1 MiB)
```

Do lado do app, a mesma conta aparece em `bash scripts/aparelho.sh diagnostico`
(linha `user/dados:`) e na resposta de `GET /api/consoles`, que já mostra
`livre` e `total` da partição de dados.

## 8. `GIOCHI-SYSTEM` — `panfrost`: job da GPU estoura o timeout e o reset dá Oops

> Medido no X55 em 01/12/2026, imagem `main-64b7d0d6`, kernel 6.12.0. Aberta
> como [`GIOCHI-SYSTEM#9`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/9)
> em 01/12/2026. O launcher (`opengles2`) desenha na mesma GPU antes e depois do
> travamento: quem cai é app que traz o próprio SDL2 (o do SuperTuxKart não tem
> KMSDRM).

**Título:** panfrost: job da GPU estoura o timeout e o caminho de reset dá Oops — o app fica preso no fence para sempre

**Onde**: driver `panfrost` do kernel 6.12 do `GIOCHI-SYSTEM`
(`panfrost_gpu_soft_reset`, `panfrost_reset`).

### O que foi medido no X55 em 01/12/2026 (imagem `main-64b7d0d6`, kernel 6.12.0)

Um jogo ARM64 de terceiro (SuperTuxKart 1.5, build `linux-arm64` do itch.io)
trava a GPU. Ele inicializa o EGL/GLES, imprime a lista de extensões do driver,
chega a `SharedGPUObjects: Hardware Skinning enabled` — e **para**, com 0 jiffies
de CPU em 10 s e só `renderD128` aberto (nunca pega o `card0`).

O processo fica bloqueado em `dma_fence_default_wait`, e o `dmesg` mostra por quê:

```text
[1012.555977] panfrost fde60000.gpu: gpu sched timeout, js=0, config=0x7300,
              status=0x8, head=0x19834980, tail=0x19834980
[1013.294566] panfrost fde60000.gpu: Panfrost Dump: BO has no sgt, cannot dump
[1013.295617] Internal error: synchronous external abort: 0000000096000010 [#1] PREEMPT SMP
[1013.297861] CPU: 0 UID: 0 PID: 48 Comm: kworker/u16:2 Not tainted 6.12.0 #1
[1013.298475] Hardware name: Powkiddy x55 (DT)
[1013.298853] Workqueue: panfrost-reset drm_sched_job_timedout
[1013.299979] pc : panfrost_gpu_soft_reset+0x70/0x1e0
[1013.300417] lr : panfrost_gpu_soft_reset+0x94/0x1e0
[1013.307447] Call trace:
[1013.307665]  panfrost_gpu_soft_reset+0x70/0x1e0
[1013.308073]  panfrost_device_reset+0x18/0x44
[1013.308453]  panfrost_reset+0x19c/0x354
[1013.308795]  panfrost_job_timedout+0x140/0x194
[1013.309190]  drm_sched_job_timedout+0x74/0x118
```

Duas coisas, e a segunda é a que dói:

1. **um job da GPU estoura o timeout** — `head == tail` no momento do dump, ou
   seja, o firmware da GPU não avançou o anel;
2. **o caminho de reset do próprio driver dá Oops** — `Panfrost Dump: BO has no
   sgt, cannot dump` e em seguida `synchronous external abort` dentro de
   `panfrost_gpu_soft_reset`. O `kworker` do `panfrost-reset` morre, e com ele a
   única chance de sinalizar o fence que o app espera.

Resultado: o app fica preso em `dma_fence_default_wait` **para sempre** — não é
lentidão, é espera sem quem a resolva.

### O que **não** é a causa

- **não é o launcher**: reproduz rodando o jogo direto, sem launcher nenhum, com
  o `giochi-init` suspenso;
- **não é o empacotamento**: o mesmo jogo roda os primeiros estágios do GL e o
  `stdout.log` dele mostra o driver inicializado;
- **não é o driver estar quebrado para tudo**: o launcher do Giochi usa
  `opengles2` na mesma GPU e desenha normalmente — antes e **depois** do Oops
  (medido: `verificar` com 6 descritores de DRM e frame desenhado depois do
  crash).

O que o jogo faz e o launcher não: cria contexto EGL pelo **SDL2 que ele mesmo
traz** em `lib/libSDL2-2.0.so.0`. Medido: esse SDL2 **não tem KMSDRM**
(`grep -c kmsdrm` = 0 no binário), então ele não pode pegar a tela pelo caminho
que usamos; o contexto sai por outro caminho e o primeiro trabalho pesado
(compilar/enviar shaders para o skinning por hardware) estoura o timeout.

### O que se pede

1. **O Oops é o defeito principal**, independente do jogo: um app de terceiro
   não pode derrubar o `kworker` do `panfrost-reset`. Vale ver se há correção
   posterior na árvore do kernel (o `panfrost_gpu_soft_reset` em 6.12 tem
   histórico de acesso a registrador sem `pm_runtime_get`).
2. Depois disso, o fence tem de ser sinalizado mesmo com reset falhando — senão
   todo app que estourar timeout fica pendurado em vez de morrer com erro.
3. Se houver escolha de driver para o Mali-G52 nesta imagem, registrar qual é o
   esperado: o launcher usa `opengles2` e funciona; apps que trazem o próprio
   SDL2 caem no panfrost.

### Como conferir

```console
# 1. o jogo trava com 0 % de CPU (não é lentidão)
$ cd /user/apps/supertuxkart/bin/jogo && ./run_game.sh &
$ pidof supertuxkart && awk '{print $14+$15}' /proc/$(pidof supertuxkart)/stat
# 2. o dmesg diz por quê
$ dmesg | grep -A 20 "gpu sched timeout"
# 3. e o processo está em D/S esperando fence
$ cat /proc/$(pidof supertuxkart)/task/*/wchan
dma_fence_default_wait
```

O pacote usado está em `dist/pacotes/supertuxkart.giochi` (803 MiB, build
`linux-arm64` do itch.io, 5612 membros), e ele instala e é detectado
normalmente — o que falha é só a execução.

### Como conferir

```console
$ # com o jogo aberto no console:
$ ssh root@10.55.0.2 'dmesg | tail -20'
# gpu sched timeout, js=0 ... → Panfrost Dump: BO has no sgt → Oops em panfrost_gpu_soft_reset
$ ssh root@10.55.0.2 'cat /proc/<pid>/wchan'
dma_fence_default_wait
```

Do lado do app, `bash scripts/aparelho.sh verificar` continua dando 100% — o
launcher não é afetado, o que já descarta "a GPU do aparelho quebrou".

## 9. `GIOCHI-SYSTEM` — `giochi-ports` monta `/user/home` e nunca o cria

> Medido no X55 em 01/12/2026, imagem `main-6831a69`. O cartão do PortMaster
> existe, é detectado pelo launcher, é lançado — e a tela não muda, porque o
> `bwrap` recusa a fonte do bind antes de executar o `pugwash`.

**Título:** giochi-ports: o bind `/user/home` não tem fonte — a GUI do PortMaster não abre e o erro não nomeia o wrapper

**Onde**: `giochi-ports`, linha 377 da cópia do aparelho.

```sh
BW_BASE="--ro-bind / / --dev-bind /dev /dev --bind /user /user --bind /user/home /root ..."
```

**O que acontece, medido no X55 em 01/12/2026**, com o PortMaster instalado em
`/user/ports/PortMaster` e o cartão gerado pelo launcher:

```console
$ /user/apps/portmaster/bin/portmaster
giochi-ports: liberando o DRM: parando o PID 2602 (o launcher) — o supervisor o trará de volta ao sair
bwrap: Can't find source path /user/home: No such file or directory
```

O `bwrap` **recusa** uma fonte de bind que não existe e sai antes de executar
qualquer coisa. Consequência: o launcher morre de `SIGTERM` (é o contrato do
§6.11), o `giochi-ports` devolve erro sem mensagem na tela, e o cartão do
PortMaster simplesmente **não abre**. O mesmo vale para todo port instalado,
porque o `--rodar` usa o mesmo `BW_BASE`.

**A origem do defeito é a correção anterior.** `--bind /user/home /root` entrou
para resolver `can't create /root/pm_dialog.txt: Read-only file system`
(registrado em `GIOCHI-SYSTEM/docs/evaluacao-portmaster.md:346`): o sandbox
congela `/`, e o PortMaster escreve em `$HOME`. A correção trocou um defeito por
outro — passou a depender de um diretório que **ninguém cria**. Não há
`mkdir /user/home` em nenhum script do sistema; o diretório não está no rootfs
nem é criado pelo `S20userdata`.

**Medido que a correção funciona**: com `/user/home` criado à mão,
`giochi-ports --liberar-drm` abre a GUI normalmente — o `pugwash` sobe, imprime
o *Device Information* (`DISPLAY 1280x720 @ 60Hz`, `ORIENTATION 270 deg`) e
segura `/dev/dri/card0`.

### O que se pede

1. `giochi-ports` garante as próprias fontes de bind antes de chamar o `bwrap`
   (`mkdir -p /user/home`, e o mesmo para qualquer fonte futura). Quem monta um
   bind tem de garantir que a fonte existe — hoje a falha aparece como um erro
   do `bwrap` que não nomeia nem o PortMaster nem o wrapper.
2. Melhor ainda: `S20userdata` criar `/user/home` junto com as outras pastas de
   `/user` (é a partição de dados, e o `$HOME` do sandbox mora nela).
3. O `giochi-ports --status` poderia reportar o estado dessa pasta, como já faz
   com `python3` e `sandbox` — é a mesma classe de pré-requisito.

### Como conferir

```console
$ ls -d /user/home || echo AUSENTE
$ /user/apps/portmaster/bin/portmaster
# antes: bwrap: Can't find source path /user/home
# depois: a GUI do PortMaster abre na tela do console
```

### Contorno do lado do app (não substitui este pedido)

O cartão gerado pelo launcher passou a fazer `mkdir -p /user/home` antes do
`exec giochi-ports` — idempotente, e cobre imagem que ainda não traga a
correção. É a mesma escolha do `.pugwash-reboot` (pedido 6): o app funciona hoje
e o defeito continua registrado aqui para ser corrigido onde vale para todos os
frontends.

## 10. `GIOCHI-SYSTEM` — RetroArch: a família libretro de ports não tem com o que rodar

> Medido no X55 em 01/12/2026, imagem `main-6831a69`. Detalhe completo, com a
> tabela de bibliotecas, em [`docs/retroarch.md`](retroarch.md).

**Título:** RetroArch: o build oficial aarch64 não carrega nesta imagem (16 libs ausentes) e os ports libretro ficam sem runtime

### O que foi medido

1. **Não está na imagem**: `command -v retroarch` → nada; sem `/usr/lib/libretro`;
   sem `/user/.config/retroarch`.
2. **O PortMaster não o traz**: `runtimes/` tem só `love_11.5`.
3. **O nightly oficial não carrega**: 27 `DT_NEEDED`, **16 ausentes** nesta
   imagem (`libX11` e família, `libxcb`, `libxkbcommon`, Wayland ×3, `libGL`,
   `libpulse`, `libfontconfig`, `libudev`, `libv4l2`). Rodando:

   ```console
   $ /user/retroarch-teste --version
   /user/retroarch-teste: error while loading shared libraries: libpulse.so.0:
     cannot open shared object file: No such file or directory
   ```

   É um build **de desktop** (2026-11-28, 6.102.013 bytes, sha256
   `f871a7a5…`), linkado contra X11 e Pulse — que a imagem não tem de propósito.
4. **Os ports libretro dependem dele**: `ports/2048/2048.sh` chama
   `retroarch -L 2048_libretro.so.<arch>`. O `control.txt` do PortMaster resolve
   `raloc` por CFW; no Giochi cai no último ramo e vira `/usr/bin`, que é
   somente-leitura **dentro do `bwrap`** e não tem RetroArch.
5. **`giochi-ports` não põe nada no `PATH`** (nenhuma linha de `PATH` no
   wrapper), então nem um RetroArch em `/user` seria achado por um script que
   chama `retroarch` sem caminho.

### O que se pede

1. Um pacote Buildroot de RetroArch **para esta imagem**:
   `--disable-x11 --disable-wayland --disable-pulse --enable-kmsdrm
   --disable-ffmpeg --disable-qt --disable-sdl2` (o SDL2 do sistema serve).
   Desligar as dependências de desktop é menor que trazê-las: as 16 ausentes
   somam dezenas de MiB, e um servidor Pulse que ninguém usa.
2. Enquanto ele não pode ir na imagem assinada (GPL-3.0, §15), publicá-lo como
   artefato de terceiro com URL estável e sha256 — `destino: runtimes` — para o
   `giochi-store terceiros` instalar em `/user`.
3. `giochi-ports` pôr esse caminho no `PATH` do sandbox (ou exportar `raloc`
   para o `control.txt` do PortMaster), do mesmo jeito que já faz com
   `PYSDL2_DLL_PATH`.

### Como conferir

```console
$ ssh root@10.55.0.2 'retroarch --version'
RetroArch 1.x.x
$ ssh root@10.55.0.2 'giochi-ports --rodar 2048'    # um port libretro conhecido
```

Do lado do app, `docs/retroarch.md` §6 tem os três comandos que hoje respondem
"não existe".

## 11. `GIOCHI-SYSTEM` — o launcher cai no boot sem dizer nada, e a tela fica preta

> Medido no X55 em 02/12/2026, imagem `main-b522faa38500316f893007ca3b68830cc89eb253`
> (`built_at_utc=2026-12-02T02:27:07Z`), **duas arrancadas da mesma imagem, com
> resultados diferentes**.

**Título:** giochi-init: o launcher cai com "No available video device" e a tela fica preta sem uma palavra — a causa vai só para a serial

### O que foi medido

**Arrancada 1 — sem interface:**

```console
$ bash scripts/aparelho.sh diagnostico
processo do launcher
  rodando:   NÃO
$ # rodando o launcher à mão:
$ /opt/giochi/apps/launcher/bin/giochi-launcher
Error: "No available video device"
```

- `dmesg` mostra o `fbcon` **adiando** o console no boot e assumindo só 180 s depois:

  ```text
  [    0.558862] fbcon: Deferring console take-over
  [  180.973982] fbcon: Taking over console
  [  180.991158] Console: switching to colour frame buffer device 160x45
  ```

- `/run/giochi/launcher-parado` **não existia** — ou seja, o marcador de
  desistência não foi escrito, e a tela ficou preta sem que o aparelho
  registrasse nada em lugar legível;
- `/var/log/messages` só tem o busybox init: `starting pid 442 … '/usr/bin/giochi-init'` e mais nada. O `log()` do `giochi-init` escreve em `stdout`, que é `/dev/console` = **`ttyS2` (serial)**;
- num handheld sem cabo serial, **não há como saber o que aconteceu**. O usuário
  vê tela preta e conclui "não ligou" — foi exatamente o relato recebido:
  *"os jogos nao abrem"*.

**Arrancada 2 — tudo certo, mesma imagem, mesmo aparelho:**

```console
uptime=38s launcher=452 drm=6
uptime=46s launcher=452 drm=6
uptime=54s launcher=452 drm=6
uptime=71s launcher=452 drm=6
```

O launcher sobe e segura 6 descritores de DRM desde cedo, e fica. **É
intermitente** — por isso o defeito não é "a GPU quebrou" (o `verificar` deu
99,5 % depois).

### Por que dói mais que a falha em si

`giochi-init` (`device/common/rootfs-overlay/usr/bin/giochi-init`):

| Linha | O que faz | O problema |
| --- | --- | --- |
| `191` | `log()` escreve em stdout → `/dev/console` = serial | a causa nunca chega a um arquivo que o `aparelho.sh` possa ler |
| `565-586` | depois de `RESTART_MAX` quedas, `log` + `PARADA_FILE` + `sleep 3600` | o aviso vai para a serial; o `PARADA_FILE` está em `/run` (**tmpfs**) e morre no reboot |
| `339-368` | `stop_splash` espera o processo `psplash` **sumir** | sumir não é o mesmo que soltar o DRM master — nada confere `/proc/*/fd → card0` antes de lançar |
| `82` | `VIDEO_PADRAO=kmsdrm` só se `/dev/dri/card0` existir **naquele instante** | é uma corrida: se o device aparecer depois, o SDL escolhe sozinho e a falha muda de mensagem |

O próprio repositório já tem a régua certa para essa pergunta — `aparelho.sh`
espera `/proc/<pid>/fd → card0` sumir antes de capturar. O `giochi-init` não usa
a mesma régua antes de lançar.

### O que se pede

1. **Escrever a causa na tela** quando desistir: `assumir_console` já existe e já
   funciona (é o que produziu o `Taking over console` de 180 s). Uma linha —
   *"a interface não subiu (3 tentativas); veja /user/.giochi/init.log"* — muda o
   sintoma de "não ligou" para "não subiu".
2. **`log()` também em arquivo**, em `/user/.giochi/init.log` (partição de dados,
   sobrevive a regravar) com rotação simples. É o que permite
   `bash scripts/aparelho.sh log` explicar a próxima ocorrência sem cabo serial.
3. **`PARADA_FILE` fora do tmpfs** e com timestamp: `/run/giochi/launcher-parado`
   não é lido por ninguém antes do próximo boot apagá-lo.
4. **Confirmar o DRM livre antes de lançar** (`/proc/*/fd → card0`, a mesma régua
   do `aparelho.sh`), em vez de confiar que o `stop_splash` bastou.
5. Investigar a corrida do `No available video device`: se o `psplash` ou o
   `fbcon` deferred ainda têm o device quando o launcher chama `SDL_Init`.

### Como conferir

```console
$ # numa arrancada em que a tela fica preta:
$ ssh root@10.55.0.2 'cat /user/.giochi/init.log | tail -30'
$ ssh root@10.55.0.2 'ls -d /dev/dri/card0; for p in /proc/[0-9]*; do
    ls -l $p/fd 2>/dev/null | grep -q card0 && echo "$p segura o DRM"; done'
$ ssh root@10.55.0.2 'cat /sys/class/vtconsole/vtcon*/name'
```

Do lado do app, `bash scripts/aparelho.sh diagnostico` passou a dizer **por que**
o launcher não está rodando (cota esgotada + comando do conserto) em vez de só
`rodando: NÃO`.

## 12. `GIOCHI-SYSTEM` — sem rota default, o PortMaster não atualiza nem instala

> Medido no X55 em 02/12/2026, imagem `main-b522faa3`, com o PortMaster
> instalado e o cartão funcionando.

**Título:** console sem rota default nem DNS: o PortMaster abre em modo offline e não instala port — e nada diz ao usuário que é rede

### O que foi medido

```console
$ ip route
10.55.0.0/24 dev usb0 proto kernel scope link src 10.55.0.2
$ ping -c1 1.1.1.1
ping: sendto: Network is unreachable
$ cat /etc/resolv.conf
                                    ← vazio
```

O PortMaster, então, faz o que sabe fazer sem rede:

```text
pugwash.main:main:102 - No internet connection found, running in offline mode.
harbourmaster.util.net:fetch - Failed to download '.../version.json' (Name or service not known)
pugwash.update:portmaster_check_update - Unable to download ...
```

Consequência: a GUI **abre** (o sandbox do #10 funciona), o botão «atualizar»
não baixa a lista, e «instalar» não baixa port nenhum. A mensagem fala de
conexão; quem lê conclui que **o PortMaster está quebrado** — foi o relato
recebido: *"portmaster nao atualiza e nao instala com o autoinstall"*.

Não há gateway porque o `udhcpd` do aparelho não o anuncia (decisão registrada no
§12.66): o console não sai para a internet sozinho. A decisão está certa; o que
falta é **o caminho de saída** e **o aviso**.

### O que se pede

1. **Wi-Fi no primeiro boot.** O aparelho tem rádio (`wlan0`, `wpa_cli`), e
   conectar resolve para sempre (o `update_config=1` guarda a rede). Hoje isso
   exige o usuário descobrir sozinho que precisa ir em Config › Wi-Fi — e o
   launcher não diz que há algo esperando por ele.
2. **Uma porta de saída pelo cabo, declarada.** Se o PC oferece NAT na interface
   do `usb0`, o `udhcpd` poderia anunciar gateway (`option router`) e o console
   passa a ter internet sem ninguém configurar nada. Se a decisão for "nunca
   anunciar", que fique escrito em [`docs/guia-uso.md`](https://github.com/xtrempkch-droid/GIOCHI-OS/blob/main/docs/guia-uso.md)
   — hoje a frase sobre o PortMaster não menciona rede, e o defeito aparece como
   "não instala".
3. **O estado offline visível.** Um item de Config que diga *"sem internet: os
   ports não atualizam"* custa uma linha e evita a conclusão errada.

### Do lado do app (feito, não substitui este pedido)

`bash scripts/aparelho.sh internet` mede no aparelho, explica o que quebra e
oferece os dois caminhos, nomeando qual **não** precisa de root:

```console
$ bash scripts/aparelho.sh internet
aviso o console NÃO alcança a internet
  o que isso quebra, e não é o PortMaster estar quebrado:
    · ele abre em modo offline («No internet connection found»)
    · «atualizar» não baixa a lista de ports
    · «instalar» não baixa port nenhum
$ bash scripts/aparelho.sh internet --ligar   # rota+DNS no console; imprime o NAT do PC
```

E `aparelho.sh portmaster` passou a avisar da falta de rede **antes** de abrir a
GUI. O contorno funciona e continua dependendo de root no PC para o `iptables` —
por isso o pedido 2 acima.

### Como conferir

```console
$ ssh root@10.55.0.2 'ip route | head -2; cat /etc/resolv.conf'
$ ssh root@10.55.0.2 'timeout 8 ping -c1 -W4 1.1.1.1 && echo ALCANCA'
$ # com rede, o PortMaster atualiza sozinho ao abrir
```

## 13. `GIOCHI-SYSTEM` — o runtime do RetroArch funciona, mas o `input_driver` padrão não inicializa

> Medido no X55 em 02/12/2026, imagem `main-b522faa3`, com o runtime da release
> [`runtime-retroarch-1.22.2`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/releases/tag/runtime-retroarch-1.22.2)
> instalado em `/user/retroarch`.

**Título:** RetroArch: o vídeo KMS inicializa e o binário sai por `Cannot initialize input driver` — o padrão `linuxraw` não serve aqui

### O que foi medido

Instalado pelo caminho documentado (o dispatcher `/usr/bin/retroarch` do #11):

```console
$ tar xzf retroarch-1.22.2-aarch64.tar.gz -C /user
$ sha256sum  → 0ca43c8e1bfda03da011f300280fcc9a3ba1887c7457019747202bac35bbcf96  (confere com a release)
$ retroarch --version
RetroArch - Frontend for libretro
Version: 1.22.2
Compiler: GCC (13.3.0) 64-bit
```

O **vídeo funciona** — a parte difícil do #11 está resolvida:

```text
[INFO] [EGL] Found EGL_EXT_platform_base, trying eglGetPlatformDisplayEXT.
[INFO] [EGL] EGL version: 1.4.
[INFO] [EGL] Current context: 0xaaaac3f60b50.
[WARN] [KMS] Falling back to mode 0 (default).
[INFO] [GLCore] Found GL context: "kms".
```

E o binário **sai**:

```text
[INFO] [Input] Found input driver: "linuxraw".
[INFO] [Video] Graphics driver did not initialize an input driver. Attempting to pick a suitable driver.
[ERROR] [Video] Cannot initialize input driver. Exiting...
[ERROR] Fatal error received in: "video_driver_init_internal()"
```

Não é o tty da sessão SSH: com `ssh -tt` (terminal alocado) a falha é idêntica.

**Trocando uma linha, funciona** — forçando o input por SDL2:

```console
$ printf 'input_driver = "sdl2"\n' > /user/ra-sdl2.cfg
$ retroarch --menu --appendconfig /user/ra-sdl2.cfg
[INFO] [Input] Found input driver: "sdl2".
[INFO] [GLCore] Found GL context: "kms".
$ # com o launcher parado: pid 953 com 6 descritores de /dev/dri, 0 erros no log
```

O SDL2 já está na imagem e já tem KMSDRM — é a mesma pilha do launcher.

### Duas coisas, e as duas são de configuração

1. **O `input_driver` padrão é `linuxraw`**, que aqui não inicializa (o
   `giochi-ports` roda com `bwrap --new-session`, que tira o terminal
   controlador, e o build foi feito com `--disable-udev`). O `sdl2` funciona e
   está compilado.
2. **O nome do driver de vídeo é `kms`, não `kmsdrm`**: pedir
   `video_driver = "kmsdrm"` responde `Couldn't find any video driver named
   "kmsdrm"` e cai no primeiro da lista. Quem escrever um `retroarch.cfg` para
   os ports precisa saber disso, senão declara um driver que não existe.

### O que se pede

1. No empacotamento do runtime, entregar um `retroarch.cfg` padrão com
   `input_driver = "sdl2"` e `video_driver = "kms"` — ou compilar com
   `--enable-sdl2` **e** tornar o `sdl2` o padrão do build.
2. Documentar em `docs/retroarch.md` (do GIOCHI-SYSTEM) os dois nomes corretos,
   para que quem escrever config de port não caia nisso.
3. Se `linuxraw` for mantido, ele precisa de `/dev/tty0` explícito **e** de o
   `bwrap` não usar `--new-session` nos ports libretro — o que é o caminho mais
   caro dos três.

### Como conferir

```console
$ ssh root@10.55.0.2 'retroarch --menu --verbose 2>&1 | grep -E "Input|Fatal"'
$ # esperado: Found input driver: "sdl2"   (hoje: linuxraw → Fatal)
$ ssh root@10.55.0.2 'p=$(pidof retroarch); ls -l /proc/$p/fd | grep -c dri'
$ # com o launcher parado, tem de ser > 0
```

## 14. `GIOCHI-SYSTEM` — `giochi-net` diz "NÃO ALCANÇA" com internet de pé: o `nc -z` do busybox não existe

> Medido no X55 em 02/12/2026, imagem `main-32767e1`.

**Título:** giochi-net: o teste de internet usa `nc -z` (que o busybox não tem) e cai no `ping` (bloqueado em rede pública) — falso negativo

### O que foi medido

```console
$ nc -z 1.1.1.1 443
nc: invalid option -- 'z'
BusyBox v1.37.0 (2026-12-02 12:31:48 UTC) multi-call binary.
$ giochi-net
internet:    NAO ALCANCA
```

E, no mesmo instante, o `getaddrinfo` do aparelho resolvia nome normalmente:

```console
$ python3 -c 'import socket; print(socket.getaddrinfo("github.com", 443)[0][4])'
('140.82.112.4', 443, 0, 0)
```

O código (`/usr/bin/giochi-net:70-74`):

```sh
if command -v nc >/dev/null 2>&1; then
    nc -z -w 3 1.1.1.1 443 >/dev/null 2>&1 && return 0
    nc -z -w 3 1.1.1.1 53  >/dev/null 2>&1 && return 0
fi
ping -c 1 -W 3 1.1.1.1 >/dev/null 2>&1
```

Três problemas, e basta um para o veredito ficar errado:

1. **`command -v nc` acha o `nc` do busybox, e ele não tem `-z`** — o teste "existe" e responde `invalid option`, que o `&&` trata como falha;
2. o **`ping` de reserva** é ICMP e sai bloqueado em rede de hotel/café/escola, que é onde o usuário de handheld mais tenta;
3. o veredito é um `echo` de duas linhas (`ALCANCA`/`NAO ALCANCA`), então um falso negativo **esconde** a internet que existe.

Consequência: quem lê `giochi-net` e vê "NÃO ALCANÇA" vai mexer em rota e DNS que já estão certos — e o PortMaster, que funciona, continua parecendo quebrado por outro motivo.

### O que se pede

1. Trocar a sonda por algo que exista na imagem e teste **consequência**: um `TcpStream` equivalente não dá em `sh`, mas `python3` está lá (é dependência do PortMaster) —
   `python3 -c 'import socket;socket.create_connection(("1.1.1.1",443),3)'` já distingue "sem rota" de "rota ok".
2. **Somar DNS** ao veredito: o PortMaster baixa de `github.com`, então rota sem DNS é o mesmo "offline" para ele. Hoje o `ping` de nome (`example.com`) só roda no caminho de baixo.
3. Imprimir **qual** das duas camadas falhou (rota × DNS × HTTP), como o `aparelho.sh internet` passou a fazer do lado do app.

### Do lado do app (feito)

O launcher mede por conta própria (`TcpStream::connect_timeout` + `getaddrinfo`), sem
shell, e loga qual camada falhou:

```text
internet: NÃO alcança (sem rota default — veja `giochi-net`)
internet: NÃO alcança (rota ok, DNS falhou — /etc/resolv.conf vazio?)
internet: alcança (rota e DNS ok)
```

A tela de Wi-Fi mostra *"sem internet — os ports não atualizam"* quando está
conectado e sem internet. Isto **não** substitui o pedido: os dois medem a mesma
coisa, e discordar é pior que um só.

## 15. `GIOCHI-SYSTEM` — o relógio nasce em 2017 e **todo HTTPS** falha com "certificate is not yet valid"

> Medido no X55 em 02/12/2026, imagem `main-32767e1`, com o Wi-Fi conectado e a
> rede funcionando (DNS resolve, TCP 443 abre).

**Título:** o console nasce com o relógio em 2017 e todo download HTTPS falha — a mensagem fala de certificado, não de data

### O que foi medido

```console
$ date
Sat Aug  5 09:47:41 UTC 2017          ← o aparelho
$ date                                  # no PC, ao mesmo tempo
qua. 02 dez 2026 15:02:53 -03          ← 9 anos de diferença

$ ping -c1 192.168.1.1              → responde
$ nc -z 1.1.1.1 443   (via python)  → TCP ok
$ getaddrinfo("github.com")         → 4.228.31.150
$ python3 -c 'urllib.request.urlopen("https://github.com/...")'
URLError: [SSL: CERTIFICATE_VERIFY_FAILED] certificate verify failed:
  certificate is not yet valid (_ssl.c:1010)
```

**Com a data certa, o mesmo download funciona:**

```console
$ date -u -s "2026-12-02 18:05:00"
$ python3 -c 'urllib.request.urlopen("https://github.com/...")'
ports.json OK: 1526 ports
```

### Por que isso engana

A mensagem nomeia **certificado**, e o instinto é procurar CA, `ca-certificates`
ou `SSL_CERT_FILE`. Nada disso está errado: o relógio é que põe o `notBefore`
do certificado no futuro. E o sintoma chega longe da causa:

- o PortMaster diz `No internet connection found, running in offline mode` e
  **não baixa nada** — nem a lista, nem port, nem runtime;
- `giochi-net` diz `NÃO ALCANÇA` (e o `nc -z` dele também não existe — #15);
- quem lê conclui "a rede não funciona", com ping e DNS respondendo.

### O que se pede

1. **Sincronizar o relógio no boot**, de uma destas formas (em ordem de custo):
   - gravar a hora em `/user` no desligamento e restaurá-la no `S20userdata`
     (a partição sobrevive a regravar, é o mesmo lugar do resto do estado);
   - NTP com servidor fixo quando houver rede (`busybox ntpd -q -p pool.ntp.org`,
     uma linha no init);
   - `hwclock` se o RK3566 tiver RTC com bateria — o PMIC `rk817` tem, e
     `date` mostrando 2017 sugere que não está sendo lida.
2. **Registrar no `/etc/giochi/build-info.txt`** que a hora não é confiável, para
   o app poder dizer "o relógio pode estar errado" em vez de "o certificado
   falhou".

### Do lado do app (feito, não substitui este pedido)

```console
$ bash scripts/aparelho.sh relogio
  PC:      2026-12-02 18:07:39 UTC
  console: 2026-12-02 18:09:42 UTC
$ bash scripts/aparelho.sh relogio --acertar
```

O `diagnostico` passa a comparar, e o `portmaster --lista` já baixa no PC — que é
o contorno para a lista. Mas **instalar port** e baixar runtime acontecem no
console, e para isso o relógio tem de estar certo.

## 16. `GIOCHI-SYSTEM` — `--unshare-all` deixa os ports sem `mount`, e metade deles não abre

> Medido no X55 em 02/12/2026, imagem `main-32767e1`, com quatro ports
> instalados pela GUI (lista de 1526 baixada depois do relógio acertado).

**Título:** giochi-ports: `--unshare-all` cria user namespace e `mount` vira "permission denied" — ports com squashfs não abrem

### O que foi medido

Quatro ports instalados; dois abrem, dois não:

| Port | O que faz | Resultado |
| --- | --- | --- |
| Bloboats | ELF nativo, GL pelo gl4es | **abre** — `LIBGL: Current folder is /user/ports/bloboats` |
| Dust Racing 2D | idem | instalado, card criado |
| **Mythos** | monta `frt_3.2.3.squashfs` | **`mount: permission denied (are you root?)`** |
| **SuperTuxKart** | idem | idem |

O log do Mythos, sem rodeios:

```text
umbount: can't unmount /roms/ports/PortMaster/libs/frt_3.2.3.squashfs: Invalid argument
mount: permission denied (are you root?)
/user/ports/Mythos.sh: line 62: frt_3.2.3: command not found
```

Linha 62 do script deles:

```sh
$ESUDO mount "$controlfolder/libs/${godot_version}.squashfs" /root/godot
```

### A causa, isolada

`/usr/bin/giochi-ports:487`:

```sh
BW_BASE="--ro-bind / / --dev-bind /dev /dev --bind /user /user $HOME_BIND --tmpfs /tmp
         --proc /proc --unshare-all --share-net --die-with-parent --new-session"
```

`--unshare-all` inclui **`--unshare-user`**, e dentro de um user namespace o
processo não tem `CAP_SYS_ADMIN` no namespace pai — `mount` responde
`permission denied`.

Medido, lado a lado, no mesmo aparelho:

```console
$ # com --unshare-all (o atual)
$ bwrap … --unshare-all … sh -c 'mount -t squashfs …/frt_3.2.3.squashfs /tmp/x'
mount: permission denied (are you root?)

$ # sem --unshare-all, mantendo mount/pid/ipc/uts namespaces
$ bwrap … --unshare-pid --unshare-ipc --unshare-uts … sh -c 'mount -t squashfs … /tmp/x'
frt_3.2.3
MOUNT_OK
```

Ou seja: **o sandbox está correto no propósito e errado no detalhe**. Ele existe
para rodar conteúdo de terceiro sem entregar o aparelho — e continua fazendo
isso sem o user namespace:

| O que o sandbox precisa garantir | `--unshare-user` necessário? |
| --- | --- |
| rootfs somente-leitura | não — `--ro-bind / /` |
| `/user` gravável, `/` não | não — o bind |
| não ver outros processos | não — `--unshare-pid` |
| não matar o launcher | não — `--die-with-parent` e o `SIGTERM` do dono |
| não montar unidade de terceiro arbitrária | **é justamente o que o port precisa fazer** |

O que **se perde**: o processo deixa de ser root *dentro* do seu próprio user
namespace (uid mapeado). Hoje, dentro do `bwrap`, o port é root de um namespace
descartável; sem ele, é root real do aparelho — mas com o rootfs em
somente-leitura. É uma troca que **precisa de decisão de vocês**, não minha: é o
nível de isolamento do projeto.

### O que se pede

1. **Decidir a troca**, e está medido o que ela destrava: os ports que montam
   squashfs (a maioria com engine Godot — Mythos, SuperTuxKart, e todo port com
   `runtimes/*.squashfs`) só funcionam sem `--unshare-user`.
2. Se a decisão for **manter** o user namespace, o caminho é o oposto: o
   `giochi-ports` **monta os squashfs antes** de entrar no sandbox e passa por
   `--ro-bind`. Isso mantém o isolamento e ainda dá ao port o que ele quer —
   mais trabalho, e mais correto.
3. Em qualquer dos dois, `pm_finish`/`systemctl` também não existem aqui
   (`line 66: systemctl: command not found`); o `funcs.txt` deles já trata
   ausência, mas o log fica sujo.

### Do lado do app

Nada a fazer até a decisão: o cartão do port chama `giochi-ports --rodar`, que é
quem monta o `bwrap`. Qualquer contorno aqui seria uma segunda implementação do
sandbox — a lição do §1.1 do `AGENTS.md`.

---

## 17. `GIOCHI-SYSTEM` — a imagem sem `libsqlite3` e `libopenal`

> Medido no X55 em 02/12/2026, imagem `main-32767e1`, com o pedido 16 já
> resolvido e instalado à mão. É o degrau **seguinte** do mesmo "instala mas não
> abre".

**Título:** imagem sem libsqlite3 e libopenal: port que não traz a biblioteca no pacote não abre

**Issue aberta**: [`GIOCHI-SYSTEM#18`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/18)

Com o `mount` funcionando, o SuperTuxKart passa do sandbox e para na biblioteca:

```text
$ ldd /user/ports/SuperTuxKart/supertuxkart | grep "not found"
        libcrypto.so.1.1 => not found      ← está em SuperTuxKart/libs/ (o script resolve)
        libjpeg.so.62    => not found      ← idem
        libopenal.so.1   => not found      ← existe no runtime qt6-eglfs-6.6.3.squashfs
        libsqlite3.so.0  => not found      ← NÃO existe em lugar nenhum
```

Os 51 runtimes `.squashfs` de `/user/ports/PortMaster/libs` foram montados um a
um; só o `qt6-eglfs` tem `libopenal`, e **nenhum** tem `libsqlite3`.

**Por que é do sistema**: o pacote do port traz `libcrypto` e `libjpeg` e não traz
essas duas — o autor contou com o CFW, como em qualquer aparelho que roda
PortMaster. Não há como o port resolver sozinho.

**O que se pede**: `BR2_PACKAGE_SQLITE=y` e `BR2_PACKAGE_OPENAL=y`, e o conjunto
que um CFW de PortMaster costuma ter (`libogg`, `libvorbis`, `libflac`,
`libmodplug`, `libfreetype`, `libpng`, `libjpeg-turbo`) — um pedido com a lista,
porque cada ausente é uma rodada de descobrir e testar.

**Como conferir**: `ldd /user/ports/SuperTuxKart/supertuxkart | grep "not found"`
sai vazio.

---

## 18. `GIOCHI-SYSTEM` — o `/user` fica com 702 MiB num cartão de 116 GiB

> Medido no **R35S** em 02/12/2026, imagem `main-32767e1`. É o mesmo defeito do
> pedido 7, por outra porta: lá a partição estava certa e o filesystem não; aqui o
> `grow` **desiste** antes de tentar.

**Título:** /user fica com 702 MiB num cartão de 116 GiB: o grow do exFAT confunde as pastas do sistema com dado do usuário

**Issue aberta**: [`GIOCHI-SYSTEM#19`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/19)

> **ATENDIDA** — fechada em 03/12/2026, commit `18394db`. Os três pontos pedidos
> foram feitos, e a outra equipe achou **um quarto defeito que este documento não
> aponta** — e é o que explica o silêncio que eu descrevi:
>
> ```sh
> if [ "$_precisa_tabela" = 0 ] && [ "$_precisa_fs" = 0 ]; then return 0; fi
> ```
>
> `_precisa_fs` compara filesystem × partição, e os **dois** são medidos na visão
> do kernel: "704 de 704" fecha a conta, o script sai com `0` sem uma linha de
> log, e a tabela certa na MBR não é relida. Agora o `_kernel_velho` compara a
> partição vista pelo kernel com o `lba_tam` da MBR, e o retorno exige as três
> condições.
>
> **Correção de uma afirmação minha, neste documento.** Eu escrevi "falta
> `blockdev`/`partx` na imagem" — medido **no R35S**, e generalizado. O X55 e o
> X35H já tinham as duas (`UTIL_LINUX` + `BINARIES` + `PARTX` no defconfig); o
> R35S só tinha `BR2_TARGET_UBOOT_NEEDS_UTIL_LINUX`, que é ferramenta de **host**.
> Não é a imagem que estava incompleta: é um aparelho. A correção deles foi de
> **classe**, no `common.fragment` (`BR2_PACKAGE_UTIL_LINUX_PARTX=y`), porque a
> regra vale para todo aparelho que roda o `S20userdata`.
>
> **O que falta:** a **imagem**. O último artefato publicado é `v0.1.5.7`, de
> 02/12/2026 13:40, anterior ao commit. A prova no cartão continua sendo a que
> foi feita à mão neste repositório: com os três nomes na whitelist, `df /user`
> foi de **702.0M** para **115.2G** no mesmo aparelho.

### Os três números que não batem

```text
cartão      116,5 GiB     (/sys/block/mmcblk1/size = 244277248 setores)
MBR p3      117 931 MiB   (lba_tam = 241522688 setores)
kernel p3       704 MiB   (/proc/partitions = 720896 KiB)
exFAT           704 MiB   (df -h /user = 702.0M)
```

A MBR está **certa**. O kernel tinha a visão velha, e sem `blockdev`/`partx` na
imagem (`sh: blockdev: not found`) só o reboot relê — e depois dele o filesystem
continua em 720 896 KiB, porque o `grow` já desistiu.

### A desistência, e a razão errada

O caminho do exFAT é "não tem resize, então reformatar — mas só se estiver
vazio", e "vazio" é `ls -A | grep -vxE 'games|apps|musica|ports|giochi-user|LEIA-ME.txt'`.
Rodando o filtro exato no aparelho:

```text
$ ls -A /user | grep -vxE 'games|apps|musica|ports|giochi-user|LEIA-ME.txt'
.config
.giochi
home
```

Os três são criados **pelo sistema**: `.config/giochi` e `.giochi` pelo
`giochi-init`, `home` pelo `garantir_home` do `giochi-ports` (a correção do
`GIOCHI-SYSTEM#10`). O `grow` lê as três como dado do usuário e não toca em nada.

**É uma corrida**: se o `grow` rodar antes de o init criar as três, reformata e o
cartão inteiro aparece — foi o que aconteceu no X55, com `particao_kib` e
`filesystem_kib` iguais em 120 761 344. Se o kernel precisar de reboot para reler a
tabela, o `grow` cai na segunda arrancada e desiste. Mesma imagem, dois
resultados.

### Prova da correção, no aparelho

Com `.config|.giochi|home` na whitelist:

```text
S20userdata:   filesystem × partição: 704 MiB de 117931 MiB
S20userdata:   crescido para 117931 MiB (reformatado — estava vazio)
S20userdata: pronto: 115.2G total, 115.2G livre
```

`df /user`: **702.0M → 115.2G**, com o conteúdo esperado migrado do rootfs. O
script do aparelho foi restaurado ao original depois do teste.

### O que se pede

1. os três nomes na whitelist;
2. dizer quando MBR e kernel discordarem — hoje o caminho devolve `0` **em
   silêncio**, e "nada a fazer" é a mensagem errada para "reinicie para reler";
3. `blockdev`/`partx` no Buildroot (ou `BLKRRPART` por ioctl), para não depender
   de reboot.

### Como conferir

`awk '$4=="mmcblk1p3"' /proc/partitions` e `df -k /user` têm de bater. Se
`particao_kib` ≫ `filesystem_kib` e o log diz *"já tem conteúdo"*, é este defeito.

## 19. `GIOCHI-SYSTEM` — o `S50hwclock` pergunta a hora antes de o `ntpd` acertá-la

> Medido no **X55** em 03/12/2026, imagem `main-6f77ed5` (a de hoje), recém-gravada.

**Título:** S50hwclock: o `ntpd -q` do busybox daemoniza e devolve 0 antes de acertar — a checagem roda na janela e desiste

**Issue aberta**: [`GIOCHI-SYSTEM#21`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/21)

### O que se mediu

O aparelho nasceu em 2017 (RTC sem bateria, `/user/.giochi/relogio` inexistente
porque a imagem acabou de ser gravada). Depois de o Wi-Fi subir e haver rota
default, rodei o `start` do script:

```console
# /etc/init.d/S50hwclock start
S50hwclock: RTC: rk808-rtc rk808-rtc.3.auto
S50hwclock: relógio no boot: 2017-08-05T09:07:13Z
S50hwclock: ntpd disse ok e o ano continua implausível
# date -u
Sat Aug  5 09:07:13 UTC 2017        ← ainda 2017
```

O `ntpd` **funciona** nesta rede. UDP 123 responde dos dois servidores, sem passar
por DNS:

```console
$ python3 -c 'socket UDP 123 para 162.159.200.1 e 200.160.7.186'
162.159.200.1 RESPONDEU 48 bytes
200.160.7.186 RESPONDEU 48 bytes
```

E 15 segundos depois daquele `start`, o relógio **estava certo**:

```console
Thu Dec  3 18:03:34 UTC 2026
```

### A causa, isolada

O `ntpd` do busybox **sem `-n` daemoniza**: devolve `0` na hora e acerta a hora
num filho. Medido com o relógio posto em 2017 de propósito:

```console
# date -u -s "2017-08-05 09:09:00"
# ntpd -q -p pool.ntp.org; echo "saiu com $?"; date -u
saiu com 0
Sat Aug  5 09:09:00 UTC 2017        ← imediatamente depois: ainda 2017
# sleep 15; date -u
Thu Dec  3 18:03:34 UTC 2026        ← o filho acertou, escondido
```

O `S50hwclock:141-142` faz exatamente isso:

```sh
if timeout "$NTP_TENTATIVAS" ntpd -q -p "$NTP_SERVIDOR" >/dev/null 2>&1; then
    relogio_plausivel || { log "ntpd disse ok e o ano continua implausível"; return 1; }
```

O `ntpd` devolve `0` **antes** de escrever a hora, a checagem roda nessa janela,
vê 2017 e conclui "implausível". O estado fica `confiavel=nao` e `fonte=rtc`
enquanto o filho acerta o relógio em segundo plano.

**O `-g` não existe no busybox.** A `usage` desta imagem é
`ntpd [-dnqNw] [-S PROG] [-p PEER]...` — não há `-g`, e passar `-g` não muda
nada (medido: relógio ficou em 2017). O que resolve é **`-n`**: roda em
primeiro plano, e então o `-q` ("quit after clock is set") sai **depois** de
acertar.

### Por que isso importa para o PortMaster

Todo HTTPS do aparelho falha com `certificate is not yet valid` enquanto o
relógio estiver em 2017 — a mensagem nomeia certificado, não data. Com o relógio
certo, o **próprio** PortMaster baixou a lista: `last_checked` preenchido,
`version: 2`, **1526 ports**, sem nenhuma ajuda do PC.

### O que se pede

1. `ntpd -q -n -p "$NTP_SERVIDOR"` (ou `-d`, que também fica em primeiro plano),
   para o `-q` valer;
2. opcional, e é outro defeito: numa imagem **limpa** não há arquivo em
   `/user/.giochi/relogio` e, se o `S40wifi` ainda não associou quando o `S50hwclock`
   roda, o `sincronizar_ntp` sai por "sem rota default" e nada tenta de novo
   quando a rede aparece. Uma repetição oportunista (ou um `sh` em background
   com algumas tentativas) cobriria o primeiro boot.

### Como conferir

```console
# date -u -s "2017-08-05 09:10:00"
# ntpd -q -p pool.ntp.org; date -u
Sat Aug  5 09:10:00 UTC 2017        ← devolveu 0 e NÃO acertou

# date -u -s "2017-08-05 09:10:00"
# ntpd -q -n -p pool.ntp.org; date -u
ntpd: setting time to 2026-12-03 18:05:51.693879 (offset +294396949.497002s)
Thu Dec  3 18:05:51 UTC 2026        ← com `-n` acerta antes de sair
```

O desvio de `294396949 s` (~9,3 anos) é o que o ntpd vai corrigir. É o teste que
distingue os dois comportamentos, e ele não depende de relógio nenhum além do
próprio aparelho.

## 20. `GIOCHI-SYSTEM` — `fb0/rotate` diz `0` com a tela girada, e o painel é retrato

> Medido no **X55** em 03/12/2026, imagem `main-6f77ed5`.

**Título:** fb0/rotate diz 0 com o console girado em 3, e nenhum cliente KMS sabe a rotação sem ler fbcon/rotate

**Issue aberta**: [`GIOCHI-SYSTEM#22`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/22)

### O que se mediu

```console
$ cat /sys/class/graphics/fb0/rotate        -> 0
$ cat /sys/class/graphics/fbcon/rotate      -> 3
$ cat /sys/class/graphics/fb0/virtual_size  -> 720,1280
$ cat /sys/class/drm/card0-DSI-1/modes      -> 720x1280
$ cat /proc/cmdline                         -> ... fbcon=rotate:3
```

Os dois atributos **discordam**, e o console está de fato girado: lendo o
framebuffer cru (`dd if=/dev/fb0`) enquanto a primeira linha lógica mostrava
texto, o conteúdo aparece como **tira vertical na borda esquerda**:

```text
texto do console no framebuffer: x 2..11 · y 1145..1279
                                  (10 px de largura, 135 de altura)
```

Uma linha horizontal de 17 caracteres (8 px cada) virou 135 px de altura: o
`fbcon` girou. O `fb0/rotate` em `0` não descreve esse estado.

### Por que isso importa

Um app de tela cheia por KMS (SDL/KMSDRM, jogo, PortMaster) recebe o **modo
nativo 720×1280** e precisa girar sozinho para o usuário, que segura o aparelho
em paisagem, ver a interface em 1280×720. A única fonte que diz *como* girar é o
`fbcon/rotate` — e o nome do arquivo convida ao engano: `fb0/rotate` é o do
framebuffer, parece mais "do aparelho", e está errado.

Quem escolher o arquivo errado desenha em retrato num painel usado em paisagem,
e o sintoma é o pior tipo: o desenho existe, está nítido, e está deitado.

### O que se pede

1. `fb0/rotate` refletir a rotação em uso (ou deixar de existir, se o driver não
   a conhece — um `0` que mente é pior que um arquivo ausente);
2. se houver rotação de hardware disponível para o painel, dizer onde — hoje a
   única saída é cada cliente girar por conta própria;
3. documentar no `AGENTS` de vocês qual arquivo é o contrato, para o próximo
   frontend não repetir a escolha.

### Como conferir

```sh
# console com texto na primeira linha, e o framebuffer cru:
dd if=/dev/fb0 of=/tmp/fb.raw bs=2880 count=1280
# se o texto aparecer como tira vertical à esquerda, o console está girado
# e `fb0/rotate` deveria dizer isso — hoje diz 0
```

### Do lado do app (feito)

O launcher lê `fbcon/rotate` primeiro e o `cmdline` quando ele diz `0`, e o log
diz a fonte (`rotação: Ccw90 (fonte: sistema (fbcon/rotate))`). O sentido está
travado por teste contra a medição do console
(`fbcon_3_põe_a_origem_no_canto_inferior_esquerdo`, em `draw.rs`), porque
inverter o giro deixa a interface de cabeça para baixo — e a olho nu "girado" e
"de cabeça para baixo" se confundem.

## 21. `giochi-engine` — a engine detecta a rotação e não a aplica

> Medido no **X55** em 03/12/2026, imagem `main-6f77ed5`, com o aparelho na mão.

**Título:** A engine detecta a rotação do painel e não a aplica — 4 jogos e o PortMaster saem verticais no X55

**Issue aberta**: [`GIOCHI-ENGINE#11`](https://github.com/xtrempkch-droid/GIOCHI-ENGINE/issues/11)

### O que se vê

| app | orientação na tela |
| --- | --- |
| launcher | **horizontal — certo** |
| cobrinha · giochi-defender · giochi-tower · neon-drift | vertical |
| PortMaster (pysdl2) | vertical |

Um acerto em seis. O único que gira é o launcher, e gira porque lê o sistema por
conta própria.

### O que a engine faz

`src/platform/rotation.rs` tem a leitura pronta (`PanelRotation`,
`fbcon_rotate_value`), e `src/platform/sdl.rs:229-238` usa — para **avisar**:

```rust
log::warn!(
    "the panel reports rotation {rotation} (fbcon={:?}); the engine draws upright, \
     so the picture will be turned. See docs/KMSDRM.md §9.",
```

O aviso está certo; o que ele anuncia é que a imagem sai virada.

**Dois defeitos menores no mesmo trecho:** `docs/KMSDRM.md §9` **não existe** (o
arquivo tem seis seções, e `grep -i rotat` volta vazio), e os jogos vendorizam a
engine **sem** a pasta `docs/`, então a referência não aponta nem para um
diretório existente.

### Por que a correção pode ser de graça

O DRM desta GPU **tem** a propriedade de rotação por plano, hoje em zero:

```console
$ grep rotation /sys/kernel/debug/dri/0/state
	rotation=1          # DRM_MODE_ROTATE_0
```

Se o VOP2 aceitar 90/270, o giro sai no scanout e nenhum cliente muda — nem o
PortMaster. É o pedido do `GIOCHI-SYSTEM#22`; até lá, girar na engine resolve os
quatro jogos.

---

## 22. `GIOCHI-ENGINE-3D` — um seam para o app que já é dono da janela SDL

**Título:** GlContext a partir de uma `sdl2::video::Window` existente (ou contexto offscreen): hoje o app que já tem a janela não consegue usar o RenderContext3D

### O que se mediu

O launcher do Giochi é dono do `sdl2::video::Window` e o entrega ao
`WindowCanvas` do SDL_Renderer (o pintor próprio, ~2 mil linhas, com texto,
rotação, recorte e gradiente). Ao integrar o carrossel 3D da issue #10, o
caminho documentado não existe para ele:

```rust
// giochi-engine-3d 0.5.6, src/context/gl_context.rs
pub fn create(window: &Window) -> Result3D<GlContext>   // Window = giochi_engine::Window
```

`giochi_engine::Window` **possui** a janela SDL (`into_parts` é `pub(crate)`), e
não há construtor a partir de um `sdl2::video::Window` existente. Ou seja: um
app que já criou a janela por conta própria — e é o caso de qualquer app que
tenha um pintor 2D próprio — **não consegue** criar o contexto 3D.

O `Window::new_opengl` do `giochi-engine` diz, no próprio doc-comment:

> "The 2D renderer must not use this: a window carrying `SDL_WINDOW_OPENGL` and
> a 2D renderer selected at the same time makes SDL pick the software path on
> some drivers. The 3D crate is the only caller (ADR-037)."

Então a coexistência que a issue #10 pede (3D no carrossel + HUD no pintor
atual) não tem caminho hoje — nem para nós, nem para qualquer app que use o
pintor do SDL.

### O que se pede

Uma das duas, e a primeira é a menor:

1. **`pub fn create_from_sdl(window: &sdl2::video::Window) -> Result3D<GlContext>`**
   — o mesmo corpo de `create`, sem `giochi_engine::Window` no meio. É o que um
   app que já tem a janela precisa, e não muda nada do que existe.
2. Ou `GlContext::create_offscreen(width, height)` (EGL pbuffer/surfaceless),
   para renderizar num FBO e ler de volta com `read_pixels`, que já existe.

Com (1), o desenho fica: carrossel 3D num FBO → `read_pixels` → textura do
`SDL_Renderer` → HUD por cima. Com (2), a mesma coisa sem depender da janela.

### Por que isso não é "contornar do lado do app"

Contornar significaria reimplementar o carregamento de GL do `GlContext`
(criar contexto EGL, carregar ~40 símbolos, detectar instanciamento) — outra
cópia da mesma regra, que envelhece diferente. O §1.1 do nosso `AGENTS.md`
proíbe exatamente isso.

### Do lado do app (feito, enquanto o seam não chega)

O carrossel 3D foi entregue **sem** o `RenderContext3D`, com a mesma matemática
(`core::carrossel3d`, 16 testes) e o desenho por `SDL_RenderGeometry`. Quando o
seam existir, troca-se **um arquivo** (`views/carrossel3d.rs`), não a geometria.
Ver `AGENTS.md` §6.2 e o comentário da issue #10.

## 23. `GIOCHI-SYSTEM` — a rotação por FBO do `libSDL2` falha a GPU em todo quadro apresentado

> **ATENDIDO** — medido no X55 em 13/12/2026, mesma noite. A `libSDL2` foi
> substituída: o caminho do FBO de rotação **saiu do caminho quente**, e o log
> de arranque deixou de imprimir `FBO de 1280x720 criado para o app` /
> `FBO de rotacao ativo (1280x720)`. Agora sai direto:
>
> ```console
> INFO: KMSDRM: painel 'Left Side Up' -> apresentar girado 270 graus
> INFO: KMSDRM: apresentando em 1280x720 (o painel e' 720x1280)
> renderer: opengles2
> probe ok (40 quadros)          # 40 quadros, 0 falhas
> ```
>
> A biblioteca nova tem até a mensagem de reserva — `NAO foi possivel criar o
> FBO de rotacao; o app vai desenhar em %dx%d sem giro` —, que não aparece
> neste painel.
>
> Medido depois da troca, no mesmo aparelho e com os mesmos comandos:
>
> | | antes | depois |
> | --- | --- | --- |
> | 30 linhas de SDL puro, `opengles2`, 40 quadros | **+20** falhas | **0** |
> | launcher `opengles2`, 40 teclas (2D) | **+10** | **0** |
> | launcher `opengles2`, 40 teclas (3D) | **+10** | **0** |
> | Star Dust com efeitos, 8 s (4 variantes) | falhava sempre | **0** |
> | `dmesg \| grep -c 'panfrost.*Page fault'` desde o boot | 130–527 | **0** |
>
> **Não reenviar.** O contorno do lado do app (`/user/.config/giochi/render`)
> fica como botão de pânico para uma imagem futura com o mesmo defeito, e não
> como configuração necessária: o X55 está em `auto` e desenha acelerado.
>
> Issue: [`GIOCHI-SYSTEM#24`](https://github.com/xtrempkch-droid/GIOCHI-SYSTEM/issues/24).
> O texto abaixo é o registro do defeito como foi medido.

**Título:** libSDL2 com rotação por FBO (KMSDRM) provoca `panfrost: Unhandled Page fault` em todo quadro apresentado — a tela pisca e fica preta no X55

### O que se mediu

No X55, imagem `main-71fa755b` (build `2026-12-11T15:04:57Z`), kernel 6.12.0, todo
cliente que desenha com o backend **acelerado** sobre KMSDRM provoca falha de
página na GPU, uma a cada dois quadros apresentados:

```console
$ dmesg | grep panfrost
panfrost fde60000.gpu: Unhandled Page fault in AS0 at VA 0x00000000F57C77B0
        decoded fault status: SLAVE FAULT
        exception type 0xC1: TRANSLATION_FAULT_1
        access type 0x2: READ
panfrost fde60000.gpu: js fault, js=1, status=JOB_BUS_FAULT
```

Na tela o sintoma é "pisca e cai": o primeiro quadro aparece e os seguintes não.
O processo **continua vivo** e desenhando (6 descritores de `/dev/dri`, laço de
60 Hz, `hrtimer_nanosleep`), então o `giochi-init` não tem o que reiniciar — e
não há uma linha de erro no console do app.

### A causa está isolada no patch de rotação, não no app

Um programa de **30 linhas** de SDL puro (janela + `fill_rect` + `copy` +
`present`, 40 quadros, sem nada do Giochi) reproduz. O que decide é a variável
do patch:

| `SDL_VIDEO_KMSDRM_ROTATE` | renderer | falhas em 40 quadros |
| --- | --- | --- |
| `0` (sem FBO de rotação) | `opengles2` | **0** |
| `270` / padrão (FBO de rotação) | `opengles2` | **+20** |
| `270` / padrão | `software` | **0** |

O log do caminho que falha é o do patch novo:

```console
INFO: KMSDRM: painel 'Left Side Up' -> apresentar girado 270 graus
INFO: KMSDRM: apresentando em 1280x720 (o painel e' 720x1280)
INFO: KMSDRM: FBO de 1280x720 criado para o app
INFO: KMSDRM: FBO de rotacao ativo (1280x720)
```

Também se mediu que **não é o crate `sdl2`**: as versões 0.37 e 0.38 dão
exatamente as mesmas 20 falhas, e as duas dão zero em `software`.

### Por que isso importa

- **Nenhum app acelera nesta imagem.** Launcher, Star Dust, `musica`, jogos e
  PortMaster usam KMSDRM; todos herdam a rotação por FBO. O launcher é o que
  aparece no boot, então o aparelho liga numa tela preta.
- O `software` funciona e faz **~50 quadros/s** a 1280×720 no X55, mas é um
  quarto do custo de CPU e não é o que o aparelho foi feito para usar.
- A falha **não** se recupera sozinha: matar o processo não resolve, e depois de
  um `gpu sched timeout` (observado às `uptime=559`, durante um teste de
  estresse de desenho) a GPU fica falhando em todo quadro até o reboot.

### O que se pede

1. **Corrigir a rotação por FBO no patch do `libSDL2`** para o caminho
   `opengles2` (ou desabilitá-la quando o backend acelerado estiver ativo), ou
2. dizer qual é o caminho suportado nesta imagem — se a rotação por plano
   (`GIOCHI-SYSTEM#22`) for habilitada, o FBO deixa de ser necessário e o
   problema desaparece por construção.

### Como conferir

O teste não precisa de nada deste repositório. No aparelho:

```sh
# 1. uma falha por dois quadros apresentados
dmesg -c >/dev/null; <qualquer app GLES> ; dmesg | grep -c "panfrost.*Page fault"

# 2. o mesmo binário, sem o FBO: zero
SDL_VIDEO_KMSDRM_ROTATE=0 <o mesmo app> ; dmesg | grep -c "panfrost.*Page fault"
```

### Do lado do app (feito)

`/user/.config/giochi/render` (valores `auto`, `software`, `opengles2`) e a
bandeira `--render <id>` — a bandeira **grava**, porque conserto que some no
reboot é o defeito de novo. No X55 de hoje o arquivo tem `software`, e
`aparelho.sh verificar` passou a imprimir a contagem de falhas da GPU para que o
próximo não caçe isto de novo. Isto é contorno, não correção: o pedido acima
continua sendo o que resolve.
