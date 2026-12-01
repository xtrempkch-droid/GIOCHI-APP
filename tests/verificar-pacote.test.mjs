#!/usr/bin/env node
// Testes do `scripts/verificar-pacote.mjs` — o que fica entre um `.giochi` e o
// console.
//
// ## Por que o CLI e não a biblioteca
//
// A assinatura já é testada em `pacote.test.mjs` (inclusive a adulteração). O
// que se prova aqui é a **decisão que o CLI toma**: recusar por padrão e deixar
// passar com consentimento explícito, dizendo em letras o que não foi conferido.
//
// Medido em 01/12/2026: um pacote assinado com a chave do PC chegava a um
// console que confere com `/etc/giochi/loja-publica.pem`, e a tela só dizia
// "não enviado" com a saída crua. Sem uma saída explícita, o usuário conclui
// que o envio não funciona — e foi o que aconteceu.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";

import {
  assinar,
  gerarChaves,
  ordenarMembros,
  escreverTar,
} from "../scripts/lib/publicar.mjs";

const RAIZ = path.resolve(import.meta.dirname, "..");
const SCRIPT = path.join(RAIZ, "scripts", "verificar-pacote.mjs");

/** Um `.giochi` de verdade em disco, assinado com uma chave qualquer. */
function pacoteAssinado(dir, chave, { manifestoBase64 = false } = {}) {
  const membros = ordenarMembros({
    metadataJson: JSON.stringify({
      title: "Teste", developer: "Teste", version: "1.0.0", arch: "aarch64",
      runtime: "native", entrypoint: "bin/app",
    }),
    capa: Buffer.alloc(64, 1),
    arquivos: [
      { caminho: "bin/app", conteudo: Buffer.from("#!/bin/sh\necho oi\n"), modo: 0o755 },
    ],
  });
  const pacote = escreverTar(membros);
  const caminho = path.join(dir, "teste.giochi");
  writeFileSync(caminho, pacote);

  const { manifesto, assinatura } = assinar(pacote, chave.privada, {
    slug: "teste", version: "1.0.0", nomePacote: "teste.giochi",
  });
  // O formato antigo: a assinatura em base64 no campo que deveria ser o nome
  // do arquivo. É o que existe em `dist/` de rodadas antes de 07/11.
  const salvo = manifestoBase64
    ? { ...manifesto, signature: assinatura.toString("base64") }
    : manifesto;
  writeFileSync(`${caminho}.manifest.json`, JSON.stringify(salvo, null, 2));
  if (!manifestoBase64) writeFileSync(`${caminho}.sig`, assinatura);
  return caminho;
}

function rodar(pacote, ...extra) {
  const r = spawnSync(process.execPath, [SCRIPT, pacote, ...extra], { encoding: "utf8" });
  return { codigo: r.status, saida: `${r.stdout}${r.stderr}` };
}

test("pacote assinado com a chave de outro confere com a chave certa", () => {
  const dir = mkdtempSync(path.join(tmpdir(), "giochi-verif-"));
  const chaves = gerarChaves();
  const publica = path.join(dir, "publica.pem");
  writeFileSync(publica, chaves.publica);
  const pacote = pacoteAssinado(dir, chaves);

  const r = rodar(pacote, "--chave-publica", publica);
  assert.equal(r.codigo, 0, r.saida);
  assert.match(r.saida, /resultado: ok/);
});

test("chave diferente reprova por padrão, e o texto diz por quê", () => {
  const dir = mkdtempSync(path.join(tmpdir(), "giochi-verif-"));
  const doPc = gerarChaves();
  const doAparelho = gerarChaves();
  const publica = path.join(dir, "publica.pem");
  writeFileSync(publica, doAparelho.publica);
  const pacote = pacoteAssinado(dir, doPc);

  const r = rodar(pacote, "--chave-publica", publica);
  assert.equal(r.codigo, 1, "assinatura de outra chave foi ACEITA");
  assert.match(r.saida, /outra chave/, "a mensagem não sugere a causa mais comum");
});

test("com --aceitar-sideload a mesma falha vira AVISO e passa", () => {
  const dir = mkdtempSync(path.join(tmpdir(), "giochi-verif-"));
  const doPc = gerarChaves();
  const doAparelho = gerarChaves();
  const publica = path.join(dir, "publica.pem");
  writeFileSync(publica, doAparelho.publica);
  const pacote = pacoteAssinado(dir, doPc);

  const r = rodar(pacote, "--chave-publica", publica, "--aceitar-sideload");
  assert.equal(r.codigo, 0, r.saida);
  assert.match(r.saida, /ASSINATURA NÃO CONFERE/, "aceitou sem dizer o que não conferiu");
  assert.match(r.saida, /procedência NÃO/);
});

test("--aceitar-sideload não aceita pacote corrompido", () => {
  // Assinatura errada é procedência; bytes errados são corrupção. Instalar isso
  // é entregar um app quebrado com o selo de "aceito".
  const dir = mkdtempSync(path.join(tmpdir(), "giochi-verif-"));
  const chaves = gerarChaves();
  const publica = path.join(dir, "publica.pem");
  writeFileSync(publica, chaves.publica);
  const pacote = pacoteAssinado(dir, chaves);

  const bytes = readFileSync(pacote);
  bytes[bytes.length - 1] ^= 0xff;
  writeFileSync(pacote, bytes);

  const r = rodar(pacote, "--chave-publica", publica, "--aceitar-sideload");
  assert.equal(r.codigo, 1, "pacote adulterado foi ACEITO como sideload");
  assert.match(r.saida, /sha256|tamanho/);
});

test("manifesto no formato antigo (base64) é nomeado como tal", () => {
  const dir = mkdtempSync(path.join(tmpdir(), "giochi-verif-"));
  const chaves = gerarChaves();
  const publica = path.join(dir, "publica.pem");
  writeFileSync(publica, chaves.publica);
  const pacote = pacoteAssinado(dir, chaves, { manifestoBase64: true });

  const r = rodar(pacote, "--chave-publica", publica);
  assert.equal(r.codigo, 1);
  assert.match(r.saida, /base64/, "não disse que o manifesto está no formato antigo");
});
