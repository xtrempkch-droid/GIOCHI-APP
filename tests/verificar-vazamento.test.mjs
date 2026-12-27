// Testes da régua do `scripts/verificar-vazamento.mjs`.
//
// O verificador existe porque em 27/12/2026 o launcher morria de SIGSEGV a
// cada ~150 s no X55 com o tema `star-dust`: uma `SDL_Texture` por texto por
// quadro nunca era destruída (`unsafe_textures` tira o `Drop` da `Texture`).
// A régua tem de reprovar o crescimento linear e **não** reprovar a subida do
// aquecimento (fontes, catálogo e primeiras texturas sobem o RSS uma vez e
// ficam), senão o teste vira um flaky que ninguém olha.
import assert from "node:assert/strict";
import { test } from "node:test";
import { avaliarVazamento, quadrosDesenhados } from "../scripts/verificar-vazamento.mjs";

/** Amostras a cada 250 ms de 0 a `segundos`, com RSS dado por `rss(ms)`. */
function amostras(segundos, rss) {
  const lista = [];
  for (let ms = 0; ms <= segundos * 1000; ms += 250) lista.push({ ms, rss: rss(ms) });
  return lista;
}

test("RSS plano depois do aquecimento passa", () => {
  const r = avaliarVazamento({
    amostras: amostras(10, (ms) => (ms < 2000 ? 8000 + ms : 21000)),
    quadros: 270,
    segundos: 10,
  });
  assert.equal(r.ok, true, r.motivo);
  assert.ok(r.taxaKbPorQuadro <= 1, `taxa ${r.taxaKbPorQuadro}`);
});

test("RSS subindo ~1,75 MB/s (o vazamento medido) reprova", () => {
  const r = avaliarVazamento({
    amostras: amostras(10, (ms) => 21000 + 1.75 * ms),
    quadros: 270,
    segundos: 10,
  });
  assert.equal(r.ok, false, `aceitou crescimento linear: ${r.motivo}`);
  assert.ok(r.taxaKbPorQuadro > 50, `taxa ${r.taxaKbPorQuadro} kB/quadro não parece a medida`);
});

test("subida só no aquecimento não reprova", () => {
  const r = avaliarVazamento({
    amostras: amostras(10, (ms) => (ms <= 2000 ? 5000 + ms * 8 : 21000)),
    quadros: 270,
    segundos: 10,
  });
  assert.equal(r.ok, true, r.motivo);
});

test("poucos quadros desenhados reprova (não mediu desenho)", () => {
  const r = avaliarVazamento({
    amostras: amostras(10, () => 21000),
    quadros: 5,
    segundos: 10,
  });
  assert.equal(r.ok, false);
  assert.match(r.motivo, /poucos quadros/);
});

test("sem amostras suficientes reprova", () => {
  const r = avaliarVazamento({ amostras: [{ ms: 1000, rss: 21000 }], quadros: 270, segundos: 10 });
  assert.equal(r.ok, false);
});

test("lê os quadros desenhados da linha do --desempenho", () => {
  const linha =
    "desempenho: 106061 chamada(s) de desenho em 332 quadro(s) desenhado(s) de 718 (12.0 s) — 319 por quadro · RSS 20 MiB (pico 20 MiB)";
  assert.equal(quadrosDesenhados(linha), 332);
  assert.equal(quadrosDesenhados("sem linha"), null);
});
