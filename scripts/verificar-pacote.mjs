#!/usr/bin/env node
// Verifica um `.giochi`: estrutura, SHA-256 e assinatura Ed25519.
//
//   node scripts/verificar-pacote.mjs dist/pacotes/pacman.giochi
//   node scripts/verificar-pacote.mjs <pacote> --chave-publica <pub.pem>
//
// Sai com 0 só quando **tudo** confere. Um verificador que aceita o que não deve
// é pior que nenhum: dá a sensação de segurança sem a segurança.
//
// ## O teste que importa
//
// O antecessor provava o verificador **adulterando** o pacote e exigindo recusa.
// Aqui isso virou `tests/pacote.test.mjs` (`pacote_adulterado_e_recusado`), e
// roda em cada `node tests/run-all.mjs`. Um verificador que nunca recusou nada
// não provou nada.

import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { conferirEstrutura, lerTar, verificar } from "./lib/publicar.mjs";
import { candidatosDeChavePublica } from "./lib/chave.mjs";

const raiz = resolve(dirname(fileURLToPath(import.meta.url)), "..");

/**
 * Chave pública padrão.
 *
 * A que decide é a do aparelho (`/etc/giochi/loja-publica.pem`, e
 * `aparelho.sh instalar-pacote` busca aquela). Aqui a ordem segue a mesma
 * resolução da privada em `scripts/lib/chave.mjs`, para que assinar e verificar
 * no PC usem o mesmo par — antes, o `empacotar.mjs` criava uma chave e este
 * script verificava com outra, e os dois "concordavam" só porque verificavam a
 * si mesmos.
 */
function chavePublicaPadrao() {
  const candidatos = [...candidatosDeChavePublica(), join(raiz, "chaves", "loja-publica.pem")];
  return candidatos.find((c) => existsSync(c)) ?? null;
}

function argumentos(argv) {
  const opcoes = { pacote: null, chavePublica: null, json: false, aceitarSideload: false };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    const proximo = () => {
      const v = argv[++i];
      if (v === undefined) throw new Error(`${a} precisa de um valor`);
      return v;
    };
    if (a === "--chave-publica") opcoes.chavePublica = resolve(proximo());
    else if (a === "--json") opcoes.json = true;
    else if (a === "--aceitar-sideload") opcoes.aceitarSideload = true;
    else if (a === "-h" || a === "--ajuda") {
      console.log(
        [
          "verificar-pacote.mjs — estrutura + sha256 + assinatura",
          "",
          "  <pacote.giochi>          pacote a verificar",
          "  --chave-publica <pem>    chave pública Ed25519",
          "  --json                   saída para script",
          "  --aceitar-sideload       aceita pacote SEM assinatura (só estrutura)",
          "",
          "Sem --chave-publica, usa ~/.giochi/chave-privada-publica.pem.",
          "Sem --aceitar-sideload, pacote sem .sig/.manifest.json reprova.",
          "Sai com 1 quando algo não confere.",
        ].join("\n"),
      );
      process.exit(0);
    } else if (!a.startsWith("--")) {
      if (opcoes.pacote) throw new Error(`pacote especificado duas vezes: ${a}`);
      opcoes.pacote = resolve(a);
    } else {
      throw new Error(`argumento desconhecido: ${a}`);
    }
  }
  if (!opcoes.pacote) throw new Error("informe o pacote .giochi");
  return opcoes;
}

function principal() {
  const opcoes = argumentos(process.argv.slice(2));

  if (!existsSync(opcoes.pacote)) throw new Error(`pacote não existe: ${opcoes.pacote}`);
  const pacote = readFileSync(opcoes.pacote);

  const caminhoManifesto = `${opcoes.pacote}.manifest.json`;
  const manifesto = existsSync(caminhoManifesto)
    ? JSON.parse(readFileSync(caminhoManifesto, "utf8"))
    : null;

  const caminhoChave = opcoes.chavePublica ?? chavePublicaPadrao();
  const chave = caminhoChave && existsSync(caminhoChave) ? readFileSync(caminhoChave, "utf8") : null;

  const estrutura = conferirEstrutura(pacote);
  const erros = [...estrutura.erros];

  // `irrestrito` = sem manifesto ou sem chave. Nesse caso a verificação é só
  // estrutural, e o relatório **precisa dizer isso**: chamar de "ok" um pacote
  // não assinado seria a mentira mais fácil de todas.
  // `sideload` = o usuário pediu para instalar um pacote que **não veio da
  // Giochi**. Jogo importado do itch.io sai sem `.sig` por decisão: assinar com
  // a nossa chave diria "esta é a Giochi falando", que é falso. Sem esta opção o
  // pacote reprova; com ela, a verificação continua estrutural e o relatório diz
  // em letras que a procedência **não** foi verificada.
  let assinatura = null;
  const avisos = [];
  if (!manifesto) {
    if (opcoes.aceitarSideload) {
      avisos.push(
        "SEM ASSINATURA: o pacote não tem .manifest.json — a estrutura foi " +
          "conferida, a procedência NÃO (aceito por --aceitar-sideload)",
      );
    } else {
      erros.push(
        `manifesto ausente: ${caminhoManifesto} (pacote de terceiro? use --aceitar-sideload)`,
      );
    }
  } else if (!chave) {
    erros.push(
      "chave pública ausente: não há como verificar a assinatura " +
        "(use --chave-publica, ou gere um par com scripts/empacotar.mjs)",
    );
  } else {
    // Os bytes vem do arquivo que o manifesto aponta. Ler o `.sig` aqui, e nao
    // dentro de `verificar`, mantem a verificacao pura e testavel com buffers.
    // O manifesto **nomeia** o `.sig` (`"signature": "x.giochi.sig"`). O
    // formato antigo gravava a assinatura em base64 ali dentro — 89 caracteres
    // no campo que deveria ser um nome de arquivo. Isso existe em `dist/` de
    // rodadas antigas, e o sintoma era `assinatura ausente: DWFc0Wv74y...`,
    // que não diz a ninguém o que fazer.
    const assinaturaEmbutida = typeof manifesto?.signature === "string" &&
      !manifesto.signature.endsWith(".sig");
    const caminhoSig = manifesto?.signature && !assinaturaEmbutida
      ? join(dirname(opcoes.pacote), manifesto.signature)
      : `${opcoes.pacote}.sig`;
    let bytesSig = null;
    if (existsSync(caminhoSig)) bytesSig = readFileSync(caminhoSig);
    assinatura = verificar(pacote, manifesto, chave, bytesSig);
    if (assinaturaEmbutida) {
      erros.push(
        "o manifesto guarda a assinatura em base64, no formato antigo — o campo " +
          "`signature` deve ser o **nome** do arquivo .sig. Reempacote com " +
          "`node scripts/empacotar.mjs`",
      );
    }
    erros.push(...assinatura.erros);
  }

  let metadata = null;
  try {
    const m = [...lerTar(pacote)].find((x) => x.caminho === "metadata.json");
    if (m) metadata = JSON.parse(m.conteudo.toString("utf8"));
  } catch {
    /* já reportado por conferirEstrutura */
  }

  if (opcoes.json) {
    console.log(
      JSON.stringify(
        {
          pacote: opcoes.pacote,
          ok: erros.length === 0,
          assinado: Boolean(manifesto && assinatura && assinatura.erros.length === 0),
          avisos,
          erros,
          membros: estrutura.membros,
          entrypoint: estrutura.entrypoint,
          sha256: assinatura?.sha256 ?? null,
          metadata,
        },
        null,
        2,
      ),
    );
    process.exit(erros.length === 0 ? 0 : 1);
  }

  console.log(`pacote: ${opcoes.pacote}`);
  console.log(`  tamanho: ${pacote.length} bytes`);
  console.log(`  membros: ${estrutura.membros.join(" → ")}`);
  console.log(`  entrypoint: ${estrutura.entrypoint ?? "—"}`);
  if (metadata) {
    console.log(`  app: ${metadata.title ?? "?"} ${metadata.version ?? "?"} (${metadata.runtime ?? "?"})`);
  }
  // ## Com `--aceitar-sideload`, o que falha na **assinatura** é aviso
  //
  // O usuário já disse que aceita conteúdo sem procedência verificada. Manter a
  // recusa aqui deixava a opção inútil para o caso mais comum: pacote assinado
  // com a **chave do PC** (é o que `empacotar.mjs` gera) chegando a um console
  // que confere com `/etc/giochi/loja-publica.pem`.
  //
  // O que **não** vira aviso: sha256 e tamanho. Assinatura errada é procedência;
  // bytes errados são corrupção, e instalar isso é entregar um app quebrado com
  // o selo de "aceito".
  if (opcoes.aceitarSideload && assinatura && !assinatura.assinaturaOk) {
    const deAssinatura = (e) => /assinatura|manifesto nao declara|não consegui verificar/i.test(e);
    const movidos = erros.filter(deAssinatura);
    for (const m of movidos) {
      erros.splice(erros.indexOf(m), 1);
      avisos.push(
        `ASSINATURA NÃO CONFERE (aceito por --aceitar-sideload): ${m}. ` +
          "A estrutura foi conferida; a procedência NÃO",
      );
    }
  }

  console.log(`  sha256: ${assinatura?.sha256 ?? "—"}`);
  console.log(`  chave pública: ${caminhoChave ?? "AUSENTE"}`);
  for (const a of avisos) console.log(`  AVISO: ${a}`);

  if (erros.length === 0) {
    console.log("  resultado: ok");
    process.exit(0);
  }

  console.log("");
  for (const e of erros) console.log(`  FALHA: ${e}`);
  process.exit(1);
}

try {
  principal();
} catch (e) {
  console.error(`erro: ${e.message}`);
  process.exit(2);
}
