#!/usr/bin/env node
// Verifica que o launcher **não vaza memória por quadro desenhado**.
//
// ## Por que existe
//
// Até 20/12/2026 o launcher só desenhava quando algo mudava: sem efeitos, a
// Home parada não redesenha, e um vazamento por quadro levaria horas para
// aparecer. Com o tema `star-dust` (a camada de efeitos, 30 fps contínuos) o
// laço de desenho passa a rodar para sempre — e em 27/12/2026 isso expôs um
// vazamento no X55: o launcher morria de SIGSEGV a cada ~150 s, com
// `mmap failed: Cannot allocate memory` do Mesa e `max_map_count` (65530)
// estourado.
//
// A causa era `Painter::text`: com a feature `unsafe_textures` do `sdl2` a
// `Texture` **não tem `Drop`** (só morre com o canvas), e cada texto de cada
// quadro criava uma `SDL_Texture` temporária que nunca era destruída. No
// backend `opengles2` cada uma virava um `mmap` do panfrost (~2,7 por quadro);
// no `software` o mesmo vazamento só cresce o RSS.
//
// ## A pergunta
//
// Rodando o binário real com o tema de efeitos por alguns segundos, o RSS
// fica estável? Medido no PC (`SDL_VIDEODRIVER=dummy`, `software`, 640x480,
// 10 s): **sem** o `destroy` o RSS sobe ~1,75 MB/s (~55 kB por quadro); **com**
// ele fica em ~21,1 MB, variação de dezenas de kB.
//
// Uso:
//   node scripts/verificar-vazamento.mjs [--bin caminho] [--segundos 10]
//
// Sai com 1 se o processo falhar, desenhar pouco ou o RSS crescer acima do
// limite por quadro.

import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { homedir, tmpdir } from "node:os";

const raiz = resolve(dirname(fileURLToPath(import.meta.url)), "..");

function argumentos(argv) {
  const opcoes = { bin: null, segundos: 10, limite: 8 };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    const proximo = () => {
      const v = argv[++i];
      if (v === undefined) throw new Error(`${a} precisa de um valor`);
      return v;
    };
    if (a === "--bin") opcoes.bin = resolve(proximo());
    else if (a === "--segundos") opcoes.segundos = Number(proximo());
    else if (a === "--limite") opcoes.limite = Number(proximo());
    else if (a === "-h" || a === "--ajuda") {
      console.log("uso: node scripts/verificar-vazamento.mjs [--bin caminho] [--segundos N] [--limite kB/quadro]");
      process.exit(0);
    } else throw new Error(`argumento desconhecido: ${a}`);
  }
  if (!(opcoes.segundos > 0)) throw new Error("--segundos precisa ser maior que zero");
  if (!(opcoes.limite > 0)) throw new Error("--limite precisa ser maior que zero");
  return opcoes;
}

function acharBinario(pedido) {
  if (pedido) {
    if (!existsSync(pedido)) throw new Error(`binário não encontrado: ${pedido}`);
    return pedido;
  }
  for (const c of [
    join(raiz, "app/device/launcher/target/debug/giochi-launcher"),
    join(raiz, "app/device/launcher/target/release/giochi-launcher"),
  ]) {
    if (existsSync(c)) return c;
  }
  throw new Error("nenhum binário do launcher. rode: bash scripts/compilar-launcher.sh");
}

function ambiente(log) {
  const prefixos = [
    join(homedir(), ".cache/giochi-sdl2/root/usr/lib/x86_64-linux-gnu"),
    join(homedir(), ".cache/giochi-sdl2/root/usr/lib"),
  ].filter((p) => existsSync(p));
  const atual = process.env.LD_LIBRARY_PATH ?? "";
  return {
    ...process.env,
    SDL_VIDEODRIVER: "dummy",
    SDL_RENDER_DRIVER: "software",
    GIOCHI_HORA_FIXA: "12:00",
    GIOCHI_BATERIA_FIXA: "50",
    GIOCHI_TEMPERATURA_FIXA: "40",
    GIOCHI_SEM_HISTORICO: "1",
    GIOCHI_LOG: log,
    LD_LIBRARY_PATH: [...prefixos, atual].filter(Boolean).join(":"),
  };
}

/** `VmRSS` em kB do processo, ou `null` se ele já saiu. */
function rssKb(pid) {
  try {
    const status = readFileSync(`/proc/${pid}/status`, "utf8");
    const m = /^VmRSS:\s+(\d+)\s+kB/m.exec(status);
    return m ? Number(m[1]) : null;
  } catch {
    return null;
  }
}

/** Quantos quadros o `--desempenho` desenhou, lido da própria saída. */
export function quadrosDesenhados(saida) {
  const m = /(\d+)\s+quadro\(s\) desenhado\(s\)/.exec(saida);
  return m ? Number(m[1]) : null;
}

/**
 * Decide se o RSS medido é de vazamento.
 *
 * Puro, para o teste cobrir a régua sem precisar de SDL nem de processo:
 * mede o crescimento **depois do aquecimento** (fontes, catálogo, primeiras
 * texturas alocam uma vez e ficam) em kB por quadro desenhado — não por
 * segundo, porque a cadência muda entre máquinas e o vazamento é por quadro.
 */
export function avaliarVazamento({
  amostras,
  quadros,
  segundos,
  aquecimentoMs = 2000,
  limiteKbPorQuadro = 8,
}) {
  const validas = amostras.filter((a) => Number.isFinite(a.rss) && Number.isFinite(a.ms));
  if (validas.length < 2) {
    return { ok: false, motivo: `amostras de RSS insuficientes (${validas.length})` };
  }
  if (!Number.isFinite(quadros) || quadros < 20) {
    return { ok: false, motivo: `poucos quadros desenhados para medir (${quadros ?? "?"})` };
  }
  const aquecida = validas.find((a) => a.ms >= aquecimentoMs) ?? validas[validas.length - 1];
  const final = validas[validas.length - 1];
  const crescimentoKb = final.rss - aquecida.rss;
  const depoisS = Math.max(0, (segundos * 1000 - aquecida.ms) / 1000);
  const quadrosDepois = Math.round(quadros * (depoisS / segundos));
  const taxaKbPorQuadro = quadrosDepois > 0 ? crescimentoKb / quadrosDepois : Infinity;
  const ok = taxaKbPorQuadro <= limiteKbPorQuadro;
  return {
    ok,
    motivo: ok
      ? `RSS estável (${taxaKbPorQuadro.toFixed(1)} kB/quadro, limite ${limiteKbPorQuadro})`
      : `RSS cresce ${taxaKbPorQuadro.toFixed(1)} kB por quadro desenhado ` +
        `(limite ${limiteKbPorQuadro}): ${aquecida.rss} -> ${final.rss} kB em ${quadrosDepois} quadro(s)`,
    aquecidoKb: aquecida.rss,
    finalKb: final.rss,
    crescimentoKb,
    quadrosDepois,
    taxaKbPorQuadro,
  };
}

async function main() {
  const opcoes = argumentos(process.argv.slice(2));
  const bin = acharBinario(opcoes.bin);
  if (!existsSync("/proc/self/status")) {
    console.error("este verificador lê /proc/<pid>/status (Linux)");
    process.exit(1);
  }

  const dir = mkdtempSync(join(tmpdir(), "giochi-vazamento-"));
  const log = join(dir, "launcher.log");
  const filho = spawn(
    bin,
    [
      "--demo",
      "--idioma",
      "en",
      "--tamanho",
      "640x480",
      "--tema",
      "star-dust",
      "--desempenho",
      String(opcoes.segundos),
    ],
    { env: ambiente(log), stdio: ["ignore", "pipe", "pipe"] },
  );

  let saida = "";
  filho.stdout.on("data", (d) => (saida += d));
  filho.stderr.on("data", (d) => (saida += d));

  const amostras = [];
  const inicio = Date.now();
  const timer = setInterval(() => {
    const rss = rssKb(filho.pid);
    if (rss !== null) amostras.push({ ms: Date.now() - inicio, rss });
  }, 250);

  const codigo = await new Promise((resolve) => filho.on("close", resolve));
  clearInterval(timer);
  rmSync(dir, { recursive: true, force: true });

  if (codigo !== 0) {
    console.error(`FALHA o launcher saiu com código ${codigo}`);
    console.error(saida.trim().split("\n").slice(-10).join("\n"));
    process.exit(1);
  }

  const quadros = quadrosDesenhados(saida);
  const r = avaliarVazamento({
    amostras,
    quadros,
    segundos: opcoes.segundos,
    limiteKbPorQuadro: opcoes.limite,
  });
  const linha = `vazamento: ${r.aquecidoKb ?? "?"} -> ${r.finalKb ?? "?"} kB (${quadros ?? "?"} quadros em ${opcoes.segundos}s) — ${r.motivo}`;
  if (r.ok) {
    console.log(linha);
  } else {
    console.error(`FALHA ${linha}`);
    process.exit(1);
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    await main();
  } catch (e) {
    console.error(`erro: ${e.message}`);
    process.exit(1);
  }
}
