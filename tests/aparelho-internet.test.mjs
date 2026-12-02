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
