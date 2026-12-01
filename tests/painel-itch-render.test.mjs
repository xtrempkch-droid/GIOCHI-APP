#!/usr/bin/env node
// Testes do desenho da lista do itch.io (`estatico/itch-render.js`).
//
// ## Por que um teste de HTML sem navegador
//
// Porque o defeito que este arquivo existe para impedir só aparecia **depois**
// de uma chamada de rede com a chave do usuário: o nome do arquivo era o rótulo
// do botão, e um `SuperTuxKart-1.5-linux-arm64.tar.gz` empurrava o cartão para
// fora da janela (medido em 01/12/2026, 1400 px, lista cortada na borda).
//
// A função é dados → string: dá para conferir a **regra de layout** aqui, com a
// resposta real da API gravada em `tests/painel/fixtures-itch-colecoes.json`,
// sem navegador e sem chave.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import vm from "node:vm";

const RAIZ = path.resolve(import.meta.dirname, "..");
const RENDER = path.join(RAIZ, "app", "pc", "painel", "src", "giochi_painel", "estatico", "itch-render.js");
const FIXTURE = path.join(RAIZ, "tests", "painel", "fixtures-itch-colecoes.json");

/** Carrega o renderizador num contexto isolado e devolve o que ele publica. */
function carregar() {
  const contexto = vm.createContext({});
  vm.runInContext(readFileSync(RENDER, "utf8"), contexto, { filename: "itch-render.js" });
  return contexto.giochiItch;
}

const dados = () => JSON.parse(readFileSync(FIXTURE, "utf8"));

/** Conta ocorrências de uma marcação no HTML gerado. */
const contar = (html, pedaco) => html.split(pedaco).length - 1;

test("um <li class=\"jogo\"> por jogo, não por arquivo", () => {
  const html = carregar().htmlColecoes(dados());
  const jogos = dados().colecoes.reduce((n, c) => n + c.jogos.length, 0);
  assert.equal(contar(html, '<li class="jogo">'), jogos);
});

test("o nome do arquivo é dado, não rótulo de botão", () => {
  // A regra que o layout depende: se o nome voltar para dentro do <button>, o
  // botão cresce com ele e a lista estoura a largura do cartão.
  const r = carregar();
  const jogo = {
    titulo: "SuperTuxKart",
    plataformas: ["linux-arm64"],
    uploads: [{ id: 1, arquivo: "SuperTuxKart-1.5-linux-arm64.tar.gz", arquitetura: "arm64" }],
  };
  const html = r.htmlJogo(jogo);
  const rotulos = [...html.matchAll(/<button[^>]*>([^<]*)<\/button>/g)].map((m) => m[1].trim());
  assert.deepEqual(rotulos, ["importar"], `o botão voltou a carregar o nome: ${rotulos}`);
  // e o nome continua visível, como texto com `title` para o valor inteiro
  assert.match(html, /<code class="arquivo" title="SuperTuxKart-1\.5-linux-arm64\.tar\.gz">/);
});

test("cada upload vira um botão com o id do upload", () => {
  const r = carregar();
  const html = r.htmlJogo({
    titulo: "X",
    plataformas: [],
    uploads: [
      { id: 41, arquivo: "a.zip", arquitetura: "arm64" },
      { id: 42, arquivo: "b.zip", arquitetura: "x86" },
    ],
  });
  assert.equal(contar(html, 'data-itch="'), 2);
  assert.match(html, /data-itch="41"/);
  assert.match(html, /data-itch="42"/);
});

test("jogo sem upload Linux diz o que fazer, em vez de ficar vazio", () => {
  const html = carregar().htmlJogo({ titulo: "X", plataformas: ["linux-amd64"], uploads: [] });
  assert.match(html, /sem upload Linux listado/);
});

test("a coleção mostra o que ficou de fora, com o motivo", () => {
  // "por que este jogo não aparece?" é a pergunta que a lista tem de responder.
  const r = carregar();
  const html = r.htmlColecao({
    titulo: "Minha",
    total: 3,
    jogos: [{ titulo: "Bom", plataformas: ["linux-arm64"], uploads: [{ id: 1, arquivo: "a.zip" }] }],
    sem_arm64: [{ titulo: "SoWindows" }],
    nao_varridos: [{ titulo: "Novo" }],
  });
  assert.match(html, /SoWindows — sem build ARM64/);
  assert.match(html, /Novo — o itch\.io não escaneou/);
  assert.match(html, /o resto da coleção \(2\)/);
});

test("o total de ARM64 aparece com a contagem de coleções", () => {
  const d = dados();
  const html = carregar().htmlColecoes(d);
  assert.match(html, new RegExp(`<strong>${d.total_arm64}</strong> jogo\\(s\\) com build ARM64 em ${d.colecoes.length}`));
});

test("conteúdo de terceiro é escapado", () => {
  // Título de jogo vem do itch.io, e um `<script>` num título não pode virar
  // marcação no painel.
  const html = carregar().htmlJogo({
    titulo: '<img src=x onerror="alert(1)">',
    plataformas: ["<b>"],
    uploads: [{ id: 1, arquivo: '"><script>alert(1)</script>' }],
  });
  assert.ok(!html.includes("<script"), `HTML cru vazou: ${html}`);
  assert.ok(!html.includes("<img"), `HTML cru vazou: ${html}`);
  assert.match(html, /&lt;img src=x/);
});
