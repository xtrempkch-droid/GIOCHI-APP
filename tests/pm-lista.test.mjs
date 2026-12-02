// O `scripts/lib/pm-lista.py` — o cache da lista de ports para uso offline.
//
// Medido no X55 em 02/12/2026: a aba de ports vinha **vazia** porque
// `config/020_portmaster.source.json` tinha `data: {}` e `last_checked: null`.
// A lista é remota (`…/PortMaster-New/releases/latest/download/ports.json`) e o
// console não tem internet; o `source/base.py:45-49` então chama `load()`, que
// lê o cache — vazio, lista vazia.
//
// O que se protege aqui é o **formato** que o `load()` espera:
//
//     data = {"ports": [...], "utils": [...], "data": {nome: {...}}, "info": {...}}
//
// Se este arquivo divergir do `update()` deles, a lista some de novo — e o
// sintoma é o mesmo "não vem", que já custou uma rodada.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const raiz = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const script = path.join(raiz, "scripts", "lib", "pm-lista.py");
const fonte = readFileSync(script, "utf8");

test("usa as funções do PortMaster, não cópias", () => {
  // Reimplementar `name_cleaner`/`port_info_load` seria a armadilha do §1.1 do
  // AGENTS: a normalização é deles, e envelhece com eles.
  for (const nome of ["name_cleaner", "port_info_load", "is_safe_file_name"]) {
    assert.match(fonte, new RegExp(`from harbourmaster[^\\n]*${nome}|import[^\\n]*${nome}`),
      `\`${nome}\` tem de vir do harbourmaster, não ser reescrito`);
  }
});

test("grava as quatro chaves que o load() lê", () => {
  for (const chave of ["ports", "utils", "data", "info"]) {
    assert.match(fonte, new RegExp(`"${chave}"`), `falta a chave \`${chave}\``);
  }
});

test("images.zip e portmaster.zip não entram em utils, mas ficam em data", () => {
  // Regra do `portmaster.py:143-145`: os dois existem no ports.json como util,
  // e listá-los faria aparecer "runtime" que não é runtime.
  assert.match(fonte, /images\.zip.*portmaster\.zip|portmaster\.zip.*images\.zip/s,
    "os dois nomes têm de ser filtrados juntos");
  assert.match(fonte, /continue/, "filtrar tem de ser `continue`, não `return`");
});

test("grava last_checked, senão o PortMaster tenta baixar de novo", () => {
  assert.match(fonte, /last_checked/, "sem `last_checked` o cache parece nunca checado");
});

test("recusa ports.json que não tem ports/utils", () => {
  // Um HTML de erro do GitHub tem 200 e não é o arquivo deles.
  assert.match(fonte, /não é o arquivo deles|sem 'ports'\/'utils'/,
    "o script tem de acusar arquivo errado, não gravar cache vazio");
});

test("o indexador roda e produz o formato, com um ports.json sintético", () => {
  const dir = mkdtempSync(path.join(tmpdir(), "pm-lista-"));
  try {
    const bruto = path.join(dir, "ports.json");
    const cfg = path.join(dir, "source.json");
    writeFileSync(bruto, JSON.stringify({
      ports: {
        "2048.zip": {
          name: "2048.zip",
          title: "2048",
          source: { url: "https://example.invalid/2048.zip", size: 123, md5: "abc" },
        },
      },
      utils: {
        "Images.zip": { name: "Images", url: "https://example.invalid/images.zip" },
        "love_11.5.squashfs": {
          name: "LÖVE 11.5", url: "https://example.invalid/love.squashfs", size: 10,
        },
      },
    }));
    writeFileSync(cfg, JSON.stringify({ prefix: "pm", url: "x", data: {}, last_checked: null }));

    // O script importa `harbourmaster`: sem ele no PYTHONPATH, a saída é o erro
    // de import — e o teste diria "falhou" pelo motivo errado. Por isso a
    // verificação é do **contrato**: ou roda (e grava), ou diz que falta a
    // árvore. O CI não tem o PortMaster, e inventar um stub seria medir o stub.
    let saida = "";
    try {
      saida = execFileSync("python3", [script, bruto, cfg], { encoding: "utf8", stdio: "pipe" });
    } catch (e) {
      saida = String(e.stderr || e.message);
      assert.match(saida, /harbourmaster|ModuleNotFoundError/,
        `falhou por outro motivo: ${saida.slice(0, 300)}`);
      return; // sem a árvore do PortMaster, o contrato de import é o que dá para provar
    }
    assert.match(saida, /ports: 1/);
    const gravado = JSON.parse(readFileSync(cfg, "utf8"));
    assert.deepEqual(gravado.data.ports, ["2048.zip"]);
    assert.ok(gravado.data.info["2048.zip"], "entrou em info");
    assert.ok(gravado.data.data["2048.zip"].url.includes("2048.zip"), "entrou em data");
    // `Images.zip` fica em `data` e **não** em `utils`.
    assert.ok(!gravado.data.utils.includes("Images.zip"));
    assert.ok(gravado.data.data["images.zip"], "a entrada continua em data");
    assert.ok(gravado.data.utils.includes("love_11.5.squashfs"), "runtime entra em utils");
    assert.ok(gravado.last_checked, "last_checked gravado");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
