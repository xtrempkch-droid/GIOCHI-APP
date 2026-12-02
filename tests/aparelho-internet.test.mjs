// O `aparelho.sh internet` — e o diagnóstico que explica a tela preta.
//
// ## Por que este teste existe
//
// Em 02/12/2026, imagem `main-b522faa3` no X55, o dono relatou: *"portmaster nao
// atualiza e nao instala com o autoinstall. os jogos nao abrem."*
//
// Medido: o console **não tem rota default nem DNS** (`ip route` só mostra o
// link do `usb0`; `ping 1.1.1.1` → `Network is unreachable`; `/etc/resolv.conf`
// vazio). O `udhcpd` do aparelho não anuncia gateway por desenho, e o PortMaster
// responde `No internet connection found, running in offline mode` — a mensagem
// fala de conexão, e a conclusão natural é "o PortMaster está quebrado".
//
// E o launcher tinha caído 5× no boot com `No available video device`: o
// `giochi-init` desistiu (`RESTART_MAX`) e a tela ficou preta **sem uma
// palavra**. `diagnostico` respondia `rodando: NÃO` e parava aí — verdade e
// inútil.
//
// Este teste é textual, como o do Bluetooth: o script roda no aparelho e o que
// se protege aqui é **o que ele afirma**, não o que ele mede.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const raiz = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const fonte = readFileSync(path.join(raiz, "scripts", "aparelho.sh"), "utf8");

function bloco(assinatura, ate) {
  const inicio = fonte.indexOf(assinatura);
  assert.notEqual(inicio, -1, `\`${assinatura}\` sumiu do aparelho.sh`);
  const fim = fonte.indexOf(ate, inicio);
  assert.notEqual(fim, -1, `\`${assinatura}\` não termina antes de \`${ate}\``);
  return fonte.slice(inicio, fim);
}

const internet = bloco("cmd_internet() {", "cmd_portmaster() {");

test("o comando existe e está no despacho", () => {
  assert.match(fonte, /^\s*internet\)\s*$/m, "o subcomando `internet` não está no `case`");
  assert.match(fonte, /cmd_internet "\$@"/, "o `case` não chama `cmd_internet`");
});

test("delega ao giochi-net do aparelho em vez de reimplementar a regra", () => {
  // A primeira versão fazia tudo por conta própria e ficou pior: deixava a rota
  // default posta mesmo sem NAT, transformando "sem internet" em "tráfego que
  // some". O `giochi-net` prova com `nc` e desfaz. Duas implementações da mesma
  // regra envelhecem diferente (§1.1 do AGENTS).
  assert.match(internet, /command -v giochi-net/, "não procura o giochi-net no aparelho");
  assert.match(internet, /no_aparelho 'giochi-net'/, "o estado não chama o giochi-net");
  assert.match(internet, /giochi-net --usb/, "--ligar não delega ao `giochi-net --usb`");
  assert.match(internet, /giochi-net --limpar/, "--desligar não delega ao `giochi-net --limpar`");
  assert.match(internet, /giochi-net --wifi/, "--wifi não delega ao `giochi-net --wifi`");
});

test("mantém caminho de reserva para imagem anterior ao giochi-net", () => {
  // A imagem medida em 02/12/2026 tem; uma mais velha não. Sem reserva, o
  // comando responderia "não achei" num aparelho que só precisa de rota.
  assert.match(internet, /imagem anterior ao `giochi-net`/,
    "não avisa que está no caminho de reserva");
  assert.match(internet, /ip route replace default via/,
    "o reserva tem de pôr a rota default");
});

test("quando não há internet, diz o que quebra — não manda reinstalar o PortMaster", () => {
  assert.match(internet, /abre em modo offline/,
    "sem esta frase o usuário conclui que o PortMaster está quebrado");
  assert.match(internet, /não atualiza|não baixa a lista/,
    "o efeito sobre o botão «atualizar» tem de estar dito");
  assert.match(internet, /não baixa port nenhum|não instala/,
    "o efeito sobre o botão «instalar» tem de estar dito");
});

test("oferece os dois caminhos, e diz qual não precisa de root", () => {
  assert.match(internet, /Wi-Fi/,
    "o Wi-Fi é o caminho que não exige root no PC");
  assert.match(internet, /não precisa de root|não exige root/,
    "qual dos dois caminhos não precisa de root é a informação que decide");
  assert.match(internet, /MASQUERADE/,
    "o NAT é o que falta no lado do PC, e ele não se faz sem root");
});

test("o NAT exige root e o comando diz isso, não tenta em silêncio", () => {
  assert.match(internet, /exige root|sudo iptables/,
    "o NAT precisa de root e o comando tem de dizer isso");
});

test("a senha do Wi-Fi vai entre aspas, não crua na linha remota", () => {
  // A senha é argumento posicional dentro de um `sh -c` remoto: sem aspas, um
  // apóstrofo numa senha quebra o comando — e o erro aparece como "não
  // conectou", não como erro de citação (§13).
  assert.match(internet, /_aspas_sh "\$senha"/,
    "a senha tem de passar por `_aspas_sh`");
});

test("o estado do wifi é lido do link, não presumido", () => {
  assert.match(internet, /ip -o link show wlan0/,
    "dizer «tem Wi-Fi» sem olhar o link seria opinião");
});

test("o diagnóstico do launcher morto nomeia a causa e o conserto", () => {
  const diag = bloco('titulo "processo do launcher"', "\n}\n");
  assert.match(diag, /RESTART_MAX/,
    "a cota de reinício esgotada é a causa da tela preta, e tem de ser dita");
  assert.match(diag, /aparelho\.sh subir/,
    "sem o comando do conserto a mensagem é só um lamento");
  // `pidof giochi-init` não acha script `sh` — armadilha do §13 do AGENTS.
  // A asserção é sobre o **código**, sem os comentários: o comentário que
  // explica a armadilha cita o comando proibido, e acusá-lo seria o teste
  // medindo a prosa em vez do que roda.
  const codigo = diag
    .split("\n")
    .filter((l) => !l.trim().startsWith("#"))
    .join("\n");
  assert.doesNotMatch(codigo, /pidof giochi-init/,
    "`pidof` não acha script `sh` nesta imagem: usar `/proc/<pid>/cmdline`");
});

// ── autoinstall ────────────────────────────────────────────
//
// Medido no X55 em 02/12/2026: o dono pôs `cromagrally.zip` em
// `/user/ports/PortMaster/autoinstall` e **nada aconteceu**. Não era caminho
// errado: o autoinstall do PortMaster é disparado por **comando de FIFO** que o
// `PortMaster.sh` manda (`utils/pm_launch.txt:120-136` → `PortMasterDialog` →
// `pugwash fifo_control`), e o `giochi-ports` chama o `pugwash` direto.

const autoinstalar = bloco("cmd_autoinstalar() {", "cmd_portmaster() {");

test("as duas pastas de autoinstall são as que o PortMaster declara", () => {
  // `pm_launch.txt:40-43` — a do controlfolder e a da raiz de ports.
  assert.match(autoinstalar, /PortMaster\/autoinstall/, "falta a pasta do PortMaster");
  assert.match(autoinstalar, /\$base\/autoinstall|ports\/autoinstall/, "falta a pasta da raiz de ports");
});

test("classifica por nome, como o find_autoinstall_files deles", () => {
  // `autoinstall.py:52-69`: a categoria vem do **nome**, não do conteúdo.
  assert.match(autoinstalar, /runtimes\*?\.zip|runtimes\*\)/, "não reconhece `runtimes*.zip`");
  assert.match(autoinstalar, /\.squashfs/, "não reconhece `.squashfs`");
});

test("runtime vai para libs, e squashfs é movido, não extraído", () => {
  // `autoinstall.py:146-148`: squashfs é **mount**, não unzip.
  assert.match(autoinstalar, /libs_dir="\$ports_dir\/PortMaster\/libs"/,
    "o destino dos runtimes é `PortMaster/libs` (harbour.py:86)");
  assert.match(autoinstalar, /mv -f '\$z' '\$libs_dir\/'/, "squashfs tem de ser movido");
});

test("runtime de outra arquitetura é apagado, e é o único caso", () => {
  // `autoinstall.py:114-122`: arquitetura errada **nunca** instala, então fica
  // sendo lixo que falha em toda tentativa futura.
  assert.match(autoinstalar, /unzip -z '\$z'/, "a arquitetura vem do comentário do zip");
  assert.match(autoinstalar, /rm -f '\$z'/, "runtime da arquitetura errada tem de sair");
});

test("o zip só é apagado depois de a extração dar certo", () => {
  // A regra é do oficial (`run_autoinstall` docstring): "files that installed
  // are deleted, files that failed stay so they can be looked at".
  assert.match(autoinstalar, /o zip fica onde está/,
    "falha tem de preservar o zip para conferência");
  // E a prova é o **efeito** (existe `.sh` novo?), não o código do `unzip`,
  // que sai com 0 quando não extraiu nada.
  assert.match(autoinstalar, /\.sh 2>\/dev\/null \| wc -l/,
    "conferir pelo código do unzip mede a intenção, não a extração");
});

test("diz por que o autoinstall do PortMaster não roda sozinho", () => {
  assert.match(autoinstalar, /FIFO|fifo_control/,
    "sem esta frase o próximo leitor vai procurar caminho errado");
  assert.match(autoinstalar, /PortMaster\.sh/,
    "o elo que falta é o `PortMaster.sh`, que o `giochi-ports` não usa");
});
