// O `bin/` versionado corresponde ao fonte que está no repositório?
//
// ## O defeito que isto impede
//
// O `bin/` é entregável (AGENTS §15): é exatamente o que vai para o aparelho.
// Ele não se atualiza sozinho, e em 02/12/2026 aconteceu duas vezes na mesma
// rodada:
//
//   launcher      binário de 02/12 14:17 — 16 arquivos `.rs` mais novos
//   star dust     binário de **26/11**     — 35 arquivos `.rs` mais novos
//   musica        binário de **15/11**     — recompilado, mudou 34 KB
//
// O sintoma que o dono viu foi *"as mudanças do teclado ABNT não apareceram na
// imagem"* — o repositório tinha o código e o aparelho tinha o binário velho.
// O `verificar-star-dust.sh` **passou** com o binário de 15/11 porque ele
// existia e desenhava; o que faltava era perguntar se era o mesmo código.
//
// ## Como a resposta é calculada, e por que não por data
//
// mtime não sobrevive ao `git clone` (todos os arquivos chegam com a hora do
// checkout) e `git log` não existe num clone raso, que é o do CI
// (`fetch-depth: 1`). Então o build **grava** o hash do fonte que produziu o
// binário — `scripts/lib/fonte-do-bin.sh` — e aqui ele é recalculado.
//
// A conta tem de ser a mesma dos dois lados; se divergir, este teste reprova por
// conta errada e não por binário velho. Por isso ele confere também que os três
// scripts de build chamam a função compartilhada.

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const raiz = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

/**
 * Os apps que entregam binário aarch64, e **o que cada um compila de fato**.
 *
 * `extras` não é decoração: o Star Dust inclui 17 arquivos do launcher por
 * `#[path]` e depende de `giochi-launcher-core` por caminho. Hashear só a pasta
 * dele daria "atualizado" com o núcleo mudado — e foi o que o teste pegou na
 * primeira versão deste arquivo.
 */
const APPS = [
  { dir: "app/device/launcher", extras: [] },
  { dir: "app/device/launcher-star-dust", extras: ["app/device/launcher/crates"] },
  { dir: "app/device/musica", extras: [] },
];

function lerRegistro(appDir) {
  const caminho = path.join(raiz, appDir, "fonte.sha256");
  if (!existsSync(caminho)) return null;
  const campos = {};
  for (const linha of readFileSync(caminho, "utf8").split("\n")) {
    const m = /^([a-z]+)=(.+)$/.exec(linha);
    if (m) campos[m[1]] = m[2];
  }
  return { caminho, ...campos };
}

/**
 * `crates/` e `src/` de cada raiz, `*.rs`, sem `target/`, caminho relativo ao repo.
 *
 * **A ordem é a do script**, e não uma ordenação global: o shell ordena dentro de
 * cada raiz e concatena as raízes na ordem em que aparecem. Ordenar tudo junto dá
 * o mesmo conjunto em ordem diferente, e o hash não perdoa — foi a terceira
 * divergência entre os dois lados deste arquivo.
 *
 * O `sort` do shell é `LC_ALL=C`, que ordena por byte. O `sort()` do JS ordena
 * por code unit UTF-16; para nomes ASCII os dois coincidem, e todos os arquivos
 * de `.rs` deste repositório são ASCII. Um arquivo com acento no nome quebraria
 * esta igualdade — por isso a comparação é de caminho **completo** e o teste
 * falharia alto, não em silêncio.
 */
function listarFonte(dirApp, extras) {
  const saida = [];
  const c = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
  const visitar = (d, destino) => {
    for (const item of readdirSync(d).sort(c)) {
      const p = path.join(d, item);
      if (statSync(p).isDirectory()) {
        if (item !== "target") visitar(p, destino);
      } else if (item.endsWith(".rs")) {
        destino.push(path.relative(raiz, p).split(path.sep).join("/"));
      }
    }
  };

  // O app: só `crates/` e `src/`. As extras: a pasta **inteira**, porque elas
  // apontam para o `crates/` do launcher, que não tem `crates/` nem `src/`
  // dentro. Foi a quarta divergência entre os dois lados — cada uma custou uma
  // rodada, e é por isso que a conta mora num lugar só.
  const proprio = [];
  for (const sub of ["crates", "src"]) {
    const completo = path.join(raiz, dirApp, sub);
    if (existsSync(completo)) visitar(completo, proprio);
  }
  saida.push(...proprio.sort(c));

  for (const extra of extras) {
    const completo = path.join(raiz, extra);
    if (!existsSync(completo)) continue;
    const e = [];
    visitar(completo, e);
    saida.push(...e.sort(c));
  }
  return saida;
}

/** O hash: `<sha256>  <caminho>` por arquivo, e depois o hash das linhas. */
function calcularFonte(appDir, extras) {
  const arquivos = [
    ...listarFonte(appDir, extras),
    `${appDir}/Cargo.toml`,
    `${appDir}/Cargo.lock`,
  ];
  const linhas = [];
  for (const rel of arquivos) {
    const completo = path.join(raiz, rel);
    if (!existsSync(completo)) continue;
    const hash = createHash("sha256").update(readFileSync(completo)).digest("hex");
    linhas.push(`${hash}  ${rel}`);
  }
  // Sem newline no fim: o `$(…)` do shell **descarta** todos os newlines
  // finais, então o texto que o `sha256sum` recebe é `h1\nh2…hN` sem o último.
  // Foi a primeira divergência entre os dois lados — e uma conta que não bate é
  // pior que nenhuma, porque reprova binário certo.
  return createHash("sha256").update(linhas.join("\n")).digest("hex");
}

for (const { dir: app, extras } of APPS) {
  test(`${app}: o bin/ corresponde ao fonte`, () => {
    const registro = lerRegistro(app);
    assert.ok(
      registro,
      `${app}/fonte.sha256 não existe. Rode o script de build do app ` +
        `(compilar-launcher-arm64.sh --app … ou compilar-musica-arm64.sh).`,
    );
    assert.ok(registro.bin, "o registro precisa nomear o binário (`bin=`)");

    const bin = path.join(raiz, app, "bin", registro.bin);
    assert.ok(existsSync(bin), `${app}/bin/${registro.bin} não existe`);

    const esperado = calcularFonte(app, extras);
    assert.equal(
      registro.fonte,
      esperado,
      `${app}: o fonte mudou depois do último build do \`bin/${registro.bin}\`.\n` +
        `  registrado: ${registro.fonte}\n` +
        `  agora:      ${esperado}\n` +
        `  Recompile e commite o binário junto com o fonte:\n` +
        `    bash scripts/compilar-launcher-arm64.sh${app.includes("star-dust") ? " --app launcher-star-dust" : ""}\n` +
        `    (o app de música usa compilar-musica-arm64.sh)`,
    );
  });
}

test("os scripts de build usam a MESMA conta, não uma cópia", () => {
  // Três cópias da mesma regra envelhecem diferente (§13, "duas implementações
  // da mesma regra"). Se um script parar de chamar a função compartilhada, o
  // registro dele passa a ser calculado por outra conta — e o teste acima
  // reprovaria um binário que está certo.
  const shared = path.join(raiz, "scripts/lib/fonte-do-bin.sh");
  assert.ok(existsSync(shared), "scripts/lib/fonte-do-bin.sh não existe");

  for (const script of [
    "scripts/compilar-launcher-arm64.sh",
    "scripts/compilar-musica-arm64.sh",
  ]) {
    const texto = readFileSync(path.join(raiz, script), "utf8");
    assert.match(
      texto,
      /\.\s+"\$RAIZ\/scripts\/lib\/fonte-do-bin\.sh"/,
      `${script} precisa carregar scripts/lib/fonte-do-bin.sh`,
    );
    assert.match(
      texto,
      /registrar_fonte\s+"\$/,
      `${script} precisa chamar registrar_fonte`,
    );
    // A conta em si não pode estar duplicada no script.
    assert.doesNotMatch(
      texto,
      /sha256sum\s*\|\s*cut\s+-d' '\s*-f1/,
      `${script} está calculando o hash por conta própria em vez de chamar a lib`,
    );
  }
});

test("o registro não vai para a imagem", () => {
  // `ARQUIVOS_DA_RAIZ` do GIOCHI-OS só conhece `metadata.json` e `capa.png`.
  // Qualquer outro arquivo na raiz do app é tratado como desenvolvimento: não é
  // exigido no `sparse-checkout` e não é copiado para a imagem. O registro
  // precisa estar nessa posição — dentro de `bin/` ele viajaria junto com o
  // pacote, que é o que o `check-checkout` do OS confere.
  for (const { dir: app } of APPS) {
    const r = lerRegistro(app);
    if (!r) continue;
    assert.ok(
      !existsSync(path.join(raiz, app, "bin", "fonte.sha256")),
      `${app}/bin/fonte.sha256 viajaria para a imagem; o registro fica na raiz do app`,
    );
  }
});
