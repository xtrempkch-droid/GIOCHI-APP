// `--rotacao` e `--tamanho` têm de ser coerentes — senão a ferramenta mede a
// intenção.
//
// ## Por que este teste existe
//
// Desde a imagem `main-1263fc60` (06/12/2026) o `libSDL2` gira o quadro por
// conta própria e o launcher descarta um `GIOCHI_ROTATE` de 90/270 quando a
// janela já veio paisagem (`display::rotacao_aplicavel`, issue #13).
//
// `verificar-telas.mjs --rotacao 270 --tamanho 1280x720` renderizava **sem
// giro** e a tabela dizia "as telas cabem em 1280x720" — verde medindo um
// caminho que não rodou. É a família da armadilha do §13 ("ferramenta que mede
// a intenção"): o pedido é aceito, o efeito não acontece, e ninguém vê.
//
// O teste é de comportamento: roda o script e confere que ele **recusa** antes
// de renderizar (não precisa de binário nem de SDL para a recusa).

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const raiz = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const script = path.join(raiz, "scripts", "verificar-telas.mjs");

function rodar(...args) {
  return spawnSync(process.execPath, [script, ...args], {
    cwd: raiz,
    encoding: "utf8",
    timeout: 30_000,
  });
}

test("90/270 num tamanho paisagem é recusado com o motivo", () => {
  const r = rodar("--rotacao", "270", "--tamanho", "1280x720");
  assert.notEqual(r.status, 0, "aceitou uma combinação que não gira nada");
  assert.match(`${r.stderr}${r.stdout}`, /toolkit girou|issue #13/);
  assert.match(`${r.stderr}${r.stdout}`, /720x1280/, "não aponta o painel retrato do X55");
});

test("90/270 num tamanho retrato é aceito", () => {
  // Chega até a escolha do binário — que é o próximo passo depois da validação
  // de argumentos. Aqui só interessa que a combinação **não** é recusada.
  const r = rodar("--rotacao", "270", "--tamanho", "720x1280", "--bin", "/nao/existe");
  assert.doesNotMatch(`${r.stderr}${r.stdout}`, /não gira nada/);
});

test("sem rotação, qualquer tamanho é aceito", () => {
  const r = rodar("--rotacao", "0", "--tamanho", "1280x720", "--bin", "/nao/existe");
  assert.doesNotMatch(`${r.stderr}${r.stdout}`, /não gira nada/);
});
