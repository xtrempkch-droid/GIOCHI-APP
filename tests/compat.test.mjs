// O wrapper `giochi-compat` que o empacotador insere no `.giochi` aarch64.
//
// ## Por que existe
//
// Jogo arm64 de desktop (Godot 3, itch.io, Xorg) pede X11/Wayland e o aparelho
// só tem KMSDRM — morre com `cannot open display`. O Giochi System põe em toda
// imagem o `/usr/bin/giochi-compat`, que lê o `DT_NEEDED` do ELF e decide entre
// `cage` + Xwayland e execução direta no KMSDRM. O empacotador insere
// `bin/iniciar.sh` no pacote e aponta o `entrypoint` do metadata do pacote
// para ele. Pedido: `GIOCHI-APP#15`; detalhe: `docs/pacote.md`.
//
// O que estes testes prendem é o **contrato do pacote**: o modo 0755, o
// `entrypoint` novo, o binário original intacto, e — no outro sentido — que
// pacote fora de aarch64 ou com entrypoint de shell sai **byte a byte** como
// antes.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";

import {
  COMPAT_BIN,
  NOME_WRAPPER,
  aplicarCompat,
  ehElf,
  scriptCompat,
} from "../scripts/lib/compat.mjs";
import { conferirEstrutura, gerarChaves, lerTar } from "../scripts/lib/publicar.mjs";

const RAIZ = path.resolve(import.meta.dirname, "..");
const EMPACOTADOR = path.join(RAIZ, "scripts", "empacotar.mjs");

// ELF falso: o empacotador só olha o cabeçalho; quem lê `DT_NEEDED` é o
// `giochi-elf-needs` do aparelho, não este lado.
const ELF = Buffer.concat([Buffer.from("\x7fELF", "latin1"), Buffer.alloc(60, 0)]);

const META = {
  title: "Satryn",
  slug: "satryn",
  developer: "ginja",
  version: "1.0.0",
  arch: "aarch64",
  runtime: "native",
  entrypoint: "bin/satryn.arm64",
};

function arquivosDeTeste(extras = []) {
  return [
    { caminho: "bin/satryn.arm64", conteudo: ELF, modo: 0o755 },
    ...extras,
  ];
}

test("o script é o combinado com o Giochi System, com o binário ao lado", () => {
  assert.equal(
    scriptCompat("bin/satryn.arm64"),
    `#!/bin/sh\nexec ${COMPAT_BIN} -- "$(dirname "$0")/satryn.arm64" "$@"\n`,
  );
  assert.equal(COMPAT_BIN, "/usr/bin/giochi-compat");
  assert.equal(NOME_WRAPPER, "bin/iniciar.sh");
});

test("nome com caractere de shell não vira comando no wrapper", () => {
  // O nome vem do metadata.json: dentro de aspas duplas, `$` e `` ` `` são
  // expandidos. Escapá-los é o que impede o binário de virar instrução.
  assert.match(scriptCompat("bin/jogo$HOME"), /jogo\\\$HOME/);
  assert.match(scriptCompat("bin/a`b`"), /a\\`b\\`/);
});

test("ehElf lê o cabeçalho, e não o nome do arquivo", () => {
  assert.equal(ehElf(ELF), true);
  assert.equal(ehElf(Buffer.from("#!/bin/sh\nexec x\n")), false, "script não é ELF");
  assert.equal(ehElf(Buffer.from([0x7f])), false, "menos de 4 bytes");
  assert.equal(ehElf(Buffer.alloc(0)), false);
});

test("aarch64 com entrypoint ELF ganha o wrapper e o entrypoint novo", () => {
  const metadataJson = JSON.stringify(META, null, 2) + "\n";
  const r = aplicarCompat({ metadata: META, metadataJson, arquivos: arquivosDeTeste() });

  assert.equal(r.wrapper, "bin/iniciar.sh");
  assert.equal(r.metadata.entrypoint, "bin/iniciar.sh");
  assert.equal(JSON.parse(r.metadataJson).entrypoint, "bin/iniciar.sh");

  const wrapper = r.arquivos.find((a) => a.caminho === "bin/iniciar.sh");
  assert.ok(wrapper, "bin/iniciar.sh não entrou");
  assert.equal(wrapper.modo, 0o755, "o script precisa do bit de execução");
  assert.equal(wrapper.conteudo.toString("utf8"), scriptCompat("bin/satryn.arm64"));

  const original = r.arquivos.find((a) => a.caminho === "bin/satryn.arm64");
  assert.ok(original, "o binário original tem de continuar em bin/");
  assert.deepEqual(original.conteudo, ELF);
  assert.equal(original.modo, 0o755, "o modo do binário original não muda");
});

test("entrypoint que já é script sai sem wrapper e sem reescrever o metadata", () => {
  const metadata = { ...META, entrypoint: "bin/iniciar.sh" };
  const metadataJson = JSON.stringify({ ...metadata, slug: "x" }, null, 2) + "\n";
  const arquivos = [
    { caminho: "bin/iniciar.sh", conteudo: Buffer.from("#!/bin/sh\nexec ./x\n"), modo: 0o755 },
  ];
  const r = aplicarCompat({ metadata, metadataJson, arquivos });

  assert.equal(r.wrapper, null);
  assert.equal(r.metadataJson, metadataJson, "metadataJson tem de sair byte a byte");
  assert.equal(r.arquivos, arquivos);
});

test("pacote fora de aarch64 não recebe o wrapper", () => {
  const metadata = { ...META, arch: "x86_64" };
  const r = aplicarCompat({
    metadata,
    metadataJson: JSON.stringify(metadata),
    arquivos: arquivosDeTeste(),
  });
  assert.equal(r.wrapper, null, "o wrapper é do aparelho, e o aparelho é aarch64");
  assert.equal(r.metadata.entrypoint, "bin/satryn.arm64");
});

test("bin/iniciar.sh já existente é recusa, não sobrescrita", () => {
  // Sobrescrever apagaria um arquivo do autor do jogo; o erro diz o que fazer.
  assert.throws(
    () =>
      aplicarCompat({
        metadata: META,
        metadataJson: JSON.stringify(META),
        arquivos: arquivosDeTeste([
          { caminho: "bin/iniciar.sh", conteudo: Buffer.from("#!/bin/sh\n"), modo: 0o755 },
        ]),
      }),
    /bin\/iniciar\.sh já existe/,
  );
  assert.throws(
    () =>
      aplicarCompat({
        metadata: META,
        metadataJson: JSON.stringify(META),
        arquivos: arquivosDeTeste([
          { caminho: "bin/iniciar.sh/leia.txt", conteudo: Buffer.from("x"), modo: 0o644 },
        ]),
      }),
    /bin\/iniciar\.sh/,
    "diretório com o mesmo nome também colide",
  );
});

test("aplicar duas vezes não embrulha de novo", () => {
  const metadataJson = JSON.stringify(META, null, 2) + "\n";
  const uma = aplicarCompat({ metadata: META, metadataJson, arquivos: arquivosDeTeste() });
  const duas = aplicarCompat({
    metadata: uma.metadata,
    metadataJson: uma.metadataJson,
    arquivos: uma.arquivos,
  });
  assert.equal(duas.wrapper, null, "o wrapper não é ELF — a segunda passada não o embrulha");
  assert.equal(duas.arquivos.length, uma.arquivos.length);
});

// ── de ponta a ponta: o pacote que o `empacotar.mjs` grava ─────

function empacotarApp(elffalso) {
  const dir = mkdtempSync(path.join(os.tmpdir(), "giochi-compat-"));
  const app = path.join(dir, "app");
  mkdirSync(path.join(app, "bin"), { recursive: true });
  writeFileSync(path.join(app, "metadata.json"), JSON.stringify(META, null, 2) + "\n");
  writeFileSync(path.join(app, "capa.png"), readFileSync(path.join(RAIZ, "tests/fixtures/app-teste/capa.png")));
  const binario = path.join(app, "bin", "satryn.arm64");
  writeFileSync(binario, elffalso ? ELF : Buffer.from("#!/bin/sh\necho jogo\n"));
  // O `writeFileSync` cria 0644 e o empacotador lê o bit de execução do disco.
  chmodSync(binario, 0o755);
  writeFileSync(path.join(dir, "chave.pem"), gerarChaves().privada);
  try {
    const saida = execFileSync(
      process.execPath,
      [EMPACOTADOR, app, "--saida", path.join(dir, "out"), "--chave", path.join(dir, "chave.pem"), "--json"],
      { cwd: RAIZ, encoding: "utf8", stdio: "pipe" },
    );
    const resultado = JSON.parse(saida);
    const pacote = readFileSync(resultado.pacote);
    return { ...resultado, pacote, membros: [...lerTar(pacote)] };
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test("o pacote do empacotador tem o wrapper 0755 e o entrypoint apontando para ele", () => {
  const r = empacotarApp(true);

  assert.equal(r.compat, "bin/iniciar.sh");
  const mapa = new Map(r.membros.map((m) => [m.caminho, m]));
  const wrapper = mapa.get("bin/iniciar.sh");
  assert.ok(wrapper, "o tar não tem bin/iniciar.sh");
  assert.equal(wrapper.modo, 0o755, "modo do wrapper no tar");
  assert.equal(wrapper.conteudo.toString("utf8"), scriptCompat("bin/satryn.arm64"));

  const meta = JSON.parse(mapa.get("metadata.json").conteudo.toString("utf8"));
  assert.equal(meta.entrypoint, "bin/iniciar.sh");

  // O binário original continua lá, byte a byte, com o bit de execução.
  const original = mapa.get("bin/satryn.arm64");
  assert.deepEqual(original.conteudo, ELF);
  assert.equal(original.modo, 0o755);

  // A estrutura do pacote montado confere (entrypoint existe e é executável).
  const estrutura = conferirEstrutura(r.pacote);
  assert.deepEqual(estrutura.erros, []);
  assert.equal(estrutura.entrypoint, "bin/iniciar.sh");
});

test("pacote com entrypoint de shell continua sem wrapper", () => {
  // A fixture `tests/fixtures/app-teste` e os apps `musica`/`launcher` do repo
  // têm o padrão de sempre: o entrypoint já é executável e não precisa de
  // wrapper — e o metadata não pode ser reescrito à toa.
  const r = empacotarApp(false);
  assert.equal(r.compat, null, "script de shell não é ELF");
  const mapa = new Map(r.membros.map((m) => [m.caminho, m]));
  assert.equal(mapa.has("bin/iniciar.sh"), false, "não pode inventar wrapper");
  const meta = JSON.parse(mapa.get("metadata.json").conteudo.toString("utf8"));
  assert.equal(meta.entrypoint, "bin/satryn.arm64");
});
