// A rotação que a comparação de quadro precisa desfazer — decidida pela
// **captura**, não pelo que o sistema declara.
//
// ## Por que este teste existe
//
// Em 06/12/2026 o `libSDL2` da imagem passou a girar o quadro por conta própria
// (proxy de `panel orientation` do DRM): o app recebe uma janela **lógica** de
// 1280×720 e não gira mais. O `/sys/class/graphics/fbcon/rotate` continua
// dizendo `3`, porque descreve o **painel** — e o `verificar` passava esse
// valor direto ao `verificar-frame.mjs`, que desfazia um giro que não existia.
//
// Medido em 13/12/2026 no X55 (`main-1263fc60`): a captura sai 1280×720 e a
// comparação recebia `--rotacao ccw`, produzindo uma imagem 720×1280 contra uma
// referência paisagem — "dimensões incompatíveis", com o desenho correto.
//
// O teste roda a função **de verdade**, com BMPs sintéticos: um teste textual
// aqui provaria só que as palavras continuam no arquivo.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";

const raiz = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const fonte = readFileSync(path.join(raiz, "scripts", "aparelho.sh"), "utf8");

const tmp = mkdtempSync(path.join(os.tmpdir(), "giochi-rotacao-"));
after(() => rmSync(tmp, { recursive: true, force: true }));

/** Extrai a função do script para um arquivo que o bash possa carregar. */
function carregarFuncao() {
  const inicio = fonte.indexOf("rotacao_da_captura() {");
  assert.notEqual(inicio, -1, "`rotacao_da_captura` sumiu do aparelho.sh");
  const fim = fonte.indexOf("\n}", inicio);
  assert.notEqual(fim, -1, "`rotacao_da_captura` não termina");
  const destino = path.join(tmp, "funcao.sh");
  writeFileSync(destino, `${fonte.slice(inicio, fim + 2)}\n`);
  return destino;
}

/** BMP mínimo: assinatura `BM` + dimensões nos offsets que a função lê. */
function bmpFalso(nome, largura, altura) {
  const b = Buffer.alloc(54);
  b.write("BM", 0, "ascii");
  b.writeInt32LE(largura, 18);
  b.writeInt32LE(altura, 22);
  const caminho = path.join(tmp, nome);
  writeFileSync(caminho, b);
  return caminho;
}

function decidir(bmp, declarada) {
  const funcao = carregarFuncao();
  return execFileSync(
    "bash",
    ["-c", `source "$1"; rotacao_da_captura "$2" "$3"`, "bash", funcao, bmp, declarada],
    { encoding: "utf8" },
  ).trim();
}

test("captura retrato: o app girou, então desfaz o declarado", () => {
  // Imagem anterior ao patch do toolkit: o SDL entrega o painel (720x1280), o
  // app gira e a comparação tem de desfazer o mesmo giro.
  const bmp = bmpFalso("retrato.bmp", 720, 1280);
  assert.equal(decidir(bmp, "ccw"), "ccw");
  assert.equal(decidir(bmp, "cw"), "cw");
});

test("captura paisagem: nada a desfazer, mesmo com o sistema declarando 270", () => {
  // Imagem com o toolkit girando (main-1263fc60): o app recebe 1280x720, o
  // `fbcon/rotate` continua 3 e o `aparelho.sh verificar` lia esse 3.
  const bmp = bmpFalso("paisagem.bmp", 1280, 720);
  assert.equal(decidir(bmp, "ccw"), "none");
  assert.equal(decidir(bmp, "cw"), "none");
});

test("painel paisagem nativo continua sem giro", () => {
  // R35S e X35H: 640x480 e `fbcon/rotate=0`. Nada muda nesta correção.
  const bmp = bmpFalso("vga.bmp", 640, 480);
  assert.equal(decidir(bmp, "none"), "none");
});

test("arquivo ilegível cai no declarado, e não em `none`", () => {
  // Sem o arquivo não há fato medido. Inventar "não gira" seria a ferramenta
  // decidindo por ausência de dado — o oposto do que a medição deve fazer.
  const ausente = path.join(tmp, "nao-existe.bmp");
  assert.equal(decidir(ausente, "ccw"), "ccw");
  assert.equal(decidir(ausente, "none"), "none");
});

test("altura negativa (BMP de cima para baixo) é lida pelo módulo", () => {
  // `SDL_SaveBMP` grava positiva, mas um BMP de ferramenta externa pode vir
  // negativo — e o sinal é orientação de linha, não dimensão.
  const bmp = bmpFalso("negativo.bmp", 720, -1280);
  assert.equal(decidir(bmp, "ccw"), "ccw");
});

test("o `verificar` decide pela captura, não pelo fbcon", () => {
  // A regressão que este teste protege: passar `rotacao_do_aparelho` direto ao
  // `verificar-frame.mjs`. A chamada tem de passar pelo funil da captura.
  const inicio = fonte.indexOf("cmd_verificar() {");
  assert.notEqual(inicio, -1, "`cmd_verificar` sumiu do aparelho.sh");
  const area = fonte.slice(inicio);
  assert.match(area, /rotacao_da_captura "\$tmp_captura\/frame\.bmp"/, "o verificar não usa `rotacao_da_captura`");
  assert.match(
    area,
    /node "\$RAIZ\/scripts\/verificar-frame\.mjs"[\s\S]{0,200}--rotacao "\$rotacao"/,
    "a comparação não recebe a rotação decidida pela captura",
  );
});
