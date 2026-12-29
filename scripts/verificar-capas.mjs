#!/usr/bin/env node
// Verifica que o launcher desenha o `capa.png` do pacote no carrossel (2D e 3D)
// e nos ícones das abas (Jogos e Apps).
//
// A pergunta é "a imagem do pacote chegou à tela?", e ela não se responde
// olhando código: monta-se um catálogo temporário com pacotes reais (um com
// capa, um sem) e comparam-se os quadros do mesmo binário com e sem o
// `capa.png`. Se a tela não mudar, a capa não foi desenhada — o sintoma que
// acontece quando a feature `imagem` suma do build ou o caminho do arquivo não
// chega ao pintor.
//
// Uso:
//   node scripts/verificar-capas.mjs [--bin caminho] [--tamanho 1280x720]
//
// Sai com 1 se alguma tela não mostrar a capa.

import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { homedir, tmpdir } from "node:os";
import { gravarPng, lerBmp } from "./verificar-frame.mjs";

const raiz = resolve(dirname(fileURLToPath(import.meta.url)), "..");

function argumentos(argv) {
  const opcoes = { bin: null, tamanho: "1280x720", saida: join(raiz, "dist/capas") };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    const proximo = () => {
      const v = argv[++i];
      if (v === undefined) throw new Error(`${a} precisa de um valor`);
      return v;
    };
    if (a === "--bin") opcoes.bin = resolve(proximo());
    else if (a === "--tamanho") opcoes.tamanho = proximo();
    else if (a === "--saida") opcoes.saida = resolve(proximo());
    else if (a === "-h" || a === "--ajuda") {
      console.log("uso: node scripts/verificar-capas.mjs [--bin caminho] [--tamanho LxA] [--saida dir]");
      process.exit(0);
    } else throw new Error(`argumento desconhecido: ${a}`);
  }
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

function ambiente() {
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
    LD_LIBRARY_PATH: [...prefixos, atual].filter(Boolean).join(":"),
  };
}

function pacote(dir, { slug, title, category, kind, capa }) {
  mkdirSync(join(dir, "bin"), { recursive: true });
  writeFileSync(
    join(dir, "metadata.json"),
    JSON.stringify(
      {
        title,
        slug,
        developer: "Giochi",
        version: "1.0.0",
        arch: "aarch64",
        runtime: "native",
        entrypoint: `bin/${slug}`,
        category,
        releaseYear: 2026,
        license: "Proprietary",
        ...(kind === "app" ? { kind: "app" } : { kind: "game" }),
      },
      null,
      2,
    ),
  );
  writeFileSync(join(dir, "bin", slug), "#!/bin/sh\nexit 0\n", { mode: 0o755 });
  if (capa) cpSync(capa, join(dir, "capa.png"));
}

function montarCatalogo(dir, comCapa) {
  const raizCatalogo = join(dir, comCapa ? "com" : "sem");
  const gameCapa = join(raiz, "app/device/launcher/capa.png");
  const appCapa = join(raiz, "app/device/musica/capa.png");
  for (const p of [gameCapa, appCapa]) {
    if (!existsSync(p)) throw new Error(`capa de referência ausente: ${p}`);
  }
  pacote(join(raizCatalogo, "aaa-capa"), {
    slug: "aaa-capa",
    title: "AAA Capa",
    category: "Arcade",
    kind: "game",
    capa: comCapa ? gameCapa : null,
  });
  pacote(join(raizCatalogo, "bbb-sem-capa"), {
    slug: "bbb-sem-capa",
    title: "BBB Sem Capa",
    category: "Estratégia",
    kind: "game",
    capa: null,
  });
  pacote(join(raizCatalogo, "aaa-app"), {
    slug: "aaa-app",
    title: "AAA App",
    category: "Música",
    kind: "app",
    capa: comCapa ? appCapa : null,
  });
  return raizCatalogo;
}

function desenhar(bin, env, catalogo, vazio, tamanho, tela, carrossel, destino) {
  const args = ["--idioma", "en", "--tamanho", tamanho, "--tela", tela, "--dump-frame", destino];
  if (carrossel) args.push("--carrossel", carrossel);
  const r = spawnSync(bin, args, {
    env: { ...env, GIOCHI_RAIZES: catalogo, GIOCHI_CATALOGO: vazio },
    encoding: "utf8",
    timeout: 25_000,
  });
  if (r.error) return `falhou ao executar: ${r.error.message}`;
  if (r.status !== 0) return `saiu com ${r.status}: ${(r.stderr ?? "").trim().split("\n")[0]}`;
  if (!existsSync(destino)) return "não gravou o quadro";
  if ((r.stderr ?? "").includes("capa não carregada")) {
    return `aviso de capa não carregada: ${(r.stderr ?? "").trim().split("\n").find((l) => l.includes("capa não carregada"))}`;
  }
  return null;
}

/** Monta raízes falsas de RetroArch/PPSSPP para o launcher materializar os cartões. */
function montarEmuladores(dir, com) {
  const ra = join(dir, "retroarch");
  const psp = join(dir, "ppsspp");
  const apps = join(dir, "apps");
  mkdirSync(apps, { recursive: true });
  mkdirSync(join(ra, "bin"), { recursive: true });
  mkdirSync(join(ra, "cores"), { recursive: true });
  mkdirSync(join(psp, "bin"), { recursive: true });
  if (!com) return { ra, psp, apps };
  writeFileSync(join(ra, "bin/retroarch"), "#!/bin/sh\n", { mode: 0o755 });
  writeFileSync(join(ra, "bin/retroarch.cfg"), 'video_driver = "glcore"\n');
  writeFileSync(join(psp, "bin/PPSSPPSDL"), "#!/bin/sh\n", { mode: 0o755 });
  for (const core of [
    "parallel_n64_gles_libretro.so",
    "melonds_libretro.so",
    "fceumm_libretro.so",
    "mgba_libretro.so",
    "genesis_plus_gx_libretro.so",
    "flycast_gles_libretro.so",
    "scummvm_libretro.so",
    "pcsx2_libretro.so",
    "azahar_libretro.so",
  ]) {
    writeFileSync(join(ra, "cores", core), "ELF");
  }
  return { ra, psp, apps };
}

// Só os frontends viram cartão na aba Apps; os cores libretro são componentes
// internos (as ROMs viram cartões na aba Jogos).
const ICONES_EMULADORES = ["retroarch", "ppsspp"];
const CORES_NAO_SAO_APPS = [
  "n64",
  "nds",
  "nes",
  "gba",
  "megadrive",
  "dc",
  "scummvm",
  "ps2",
  "3ds",
];

// ROMs de cada sistema viram cartões kind: game com a capa do console.
const ROMS = [
  { slug: "rom-nes-a", sistema: "nes", arquivo: "roms/nes/a.nes", asset: "nes.png", categoria: "NES" },
  { slug: "rom-gba-a", sistema: "gba", arquivo: "roms/gba/a.gba", asset: "gba.png", categoria: "Game Boy Advance" },
  { slug: "rom-megadrive-a", sistema: "megadrive", arquivo: "roms/megadrive/a.md", asset: "megadrive.png", categoria: "Mega Drive" },
  { slug: "rom-n64-a", sistema: "n64", arquivo: "roms/n64/a.z64", asset: "n64.png", categoria: "Nintendo 64" },
  { slug: "rom-nds-a", sistema: "nds", arquivo: "roms/ds/a.nds", asset: "nds.png", categoria: "Nintendo DS" },
  { slug: "rom-dc-a", sistema: "dc", arquivo: "roms/dreamcast/a.gdi", asset: "dc.png", categoria: "Dreamcast" },
  { slug: "rom-scummvm-a", sistema: "scummvm", arquivo: "roms/scummvm/a/sky.dsk", asset: "scummvm.png", categoria: "ScummVM" },
  { slug: "rom-ps2-a", sistema: "ps2", arquivo: "roms/ps2/a.iso", asset: "ps2.png", categoria: "PlayStation 2" },
  { slug: "rom-3ds-a", sistema: "3ds", arquivo: "roms/3ds/a.3dsx", asset: "3ds.png", categoria: "Nintendo 3DS" },
  { slug: "rom-psp-a", sistema: "psp", arquivo: "ppsspp/jogos/a.iso", asset: "ppsspp.png", categoria: "PSP" },
];

function montarRoms(dir, com) {
  const raiz = dir;
  const ra = join(raiz, "retroarch");
  const psp = join(raiz, "ppsspp");
  const bin = join(raiz, "bin");
  const apps = join(raiz, "apps");
  const games = join(raiz, "games");
  mkdirSync(join(ra, "bin"), { recursive: true });
  mkdirSync(join(ra, "cores"), { recursive: true });
  mkdirSync(join(psp, "bin"), { recursive: true });
  mkdirSync(join(psp, "assets"), { recursive: true });
  mkdirSync(join(bin), { recursive: true });
  mkdirSync(apps, { recursive: true });
  mkdirSync(games, { recursive: true });
  writeFileSync(join(ra, "bin/retroarch"), "#!/bin/sh\n", { mode: 0o755 });
  writeFileSync(join(ra, "bin/retroarch.cfg"), 'video_driver = "glcore"\n');
  writeFileSync(join(psp, "bin/PPSSPPSDL"), "#!/bin/sh\n", { mode: 0o755 });
  writeFileSync(join(psp, "assets/Roboto-Regular.ttf"), "f");
  for (const w of ["giochi-retro", "giochi-psp", "giochi-ds", "giochi-dc", "giochi-scummvm", "giochi-ps2", "giochi-3ds"]) {
    writeFileSync(join(bin, w), "#!/bin/sh\n", { mode: 0o755 });
  }
  for (const core of [
    "parallel_n64_gles_libretro.so",
    "melonds_libretro.so",
    "fceumm_libretro.so",
    "mgba_libretro.so",
    "genesis_plus_gx_libretro.so",
    "flycast_gles_libretro.so",
    "scummvm_libretro.so",
    "pcsx2_libretro.so",
    "azahar_libretro.so",
  ]) {
    writeFileSync(join(ra, "cores", core), "ELF");
  }
  const bios = join(ra, ".config/retroarch/system/pcsx2/bios");
  mkdirSync(bios, { recursive: true });
  writeFileSync(join(bios, "SCPH-70004.bin"), "bios");
  if (com) {
    for (const r of ROMS) {
      const destino = join(raiz, r.arquivo);
      mkdirSync(dirname(destino), { recursive: true });
      writeFileSync(destino, "rom");
    }
  }
  return { raiz, ra, psp, bin, apps, games };
}

function desenharRoms(bin, env, tmp, vazio, com, destino) {
  const r = montarRoms(join(tmp, com ? "roms-com" : "roms-sem"), com);
  const run = spawnSync(
    bin,
    ["--idioma", "en", "--tamanho", "1280x720", "--tela", "biblioteca", "--dump-frame", destino],
    {
      env: {
        ...env,
        GIOCHI_RETROARCH_DIR: r.ra,
        GIOCHI_PSP_DIR: r.psp,
        GIOCHI_APPS: r.apps,
        GIOCHI_ROMS_RAIZ: r.raiz,
        GIOCHI_ROMS_BIN_DIR: r.bin,
        GIOCHI_J2ME_DIRS: join(r.raiz, "sem-j2me"),
        GIOCHI_RAIZES: r.games,
        GIOCHI_CATALOGO: vazio,
      },
      encoding: "utf8",
      timeout: 25_000,
    },
  );
  if (run.error) return { erro: `falhou ao executar: ${run.error.message}` };
  if (run.status !== 0) {
    return { erro: `saiu com ${run.status}: ${(run.stderr ?? "").trim().split("\n")[0]}` };
  }
  if (!existsSync(destino)) return { erro: "não gravou o quadro" };
  return { ok: true, stderr: run.stderr ?? "", raizes: r };
}

function desenharEmuladores(bin, env, tmp, vazio, com, destino) {
  const raizes = montarEmuladores(join(tmp, com ? "emu-com" : "emu-sem"), com);
  const r = spawnSync(
    bin,
    ["--idioma", "en", "--tamanho", "1280x720", "--tela", "apps", "--dump-frame", destino],
    {
      env: {
        ...env,
        GIOCHI_RETROARCH_DIR: raizes.ra,
        GIOCHI_PSP_DIR: raizes.psp,
        GIOCHI_APPS: raizes.apps,
        GIOCHI_ROMS_RAIZ: dirname(raizes.apps),
        GIOCHI_ROMS_BIN_DIR: join(dirname(raizes.apps), "sem-bin"),
        GIOCHI_J2ME_DIRS: join(dirname(raizes.apps), "sem-j2me"),
        GIOCHI_RAIZES: raizes.apps,
        GIOCHI_CATALOGO: vazio,
      },
      encoding: "utf8",
      timeout: 25_000,
    },
  );
  if (r.error) return { erro: `falhou ao executar: ${r.error.message}` };
  if (r.status !== 0) {
    return {
      erro: `saiu com ${r.status}: ${(r.stderr ?? "").trim().split("\n")[0]}`,
    };
  }
  if (!existsSync(destino)) return { erro: "não gravou o quadro" };
  return { ok: true, stderr: r.stderr ?? "", raizes };
}

function diferenca(a, b) {
  const A = lerBmp(a);
  const B = lerBmp(b);
  if (A.largura !== B.largura || A.altura !== B.altura) return -1;
  let n = 0;
  for (let y = 0; y < A.altura; y++) {
    for (let x = 0; x < A.largura; x++) {
      const [r1, g1, b1] = A.em(x, y);
      const [r2, g2, b2] = B.em(x, y);
      if (Math.abs(r1 - r2) + Math.abs(g1 - g2) + Math.abs(b1 - b2) > 12) n++;
    }
  }
  return n;
}

function main() {
  const opcoes = argumentos(process.argv.slice(2));
  const bin = acharBinario(opcoes.bin);
  const env = ambiente();
  const tmp = mkdtempSync(join(tmpdir(), "giochi-capas-"));
  const vazio = join(tmp, "vazio.json");
  writeFileSync(vazio, '{"schemaVersion":1,"apps":[]}\n');
  const com = montarCatalogo(tmp, true);
  const sem = montarCatalogo(tmp, false);
  mkdirSync(opcoes.saida, { recursive: true });

  const casos = [
    { nome: "home-2d", tela: "home", carrossel: "2d", minimo: 20000 },
    { nome: "home-3d", tela: "home", carrossel: "3d", minimo: 10000 },
    { nome: "biblioteca", tela: "biblioteca", carrossel: null, minimo: 15000 },
    { nome: "apps", tela: "apps", carrossel: null, minimo: 3000 },
  ];

  let falhas = 0;
  console.log(`binário: ${bin}`);
  console.log(`saída:   ${opcoes.saida}\n`);
  for (const caso of casos) {
    const comBmp = join(opcoes.saida, `${caso.nome}-com.bmp`);
    const semBmp = join(opcoes.saida, `${caso.nome}-sem.bmp`);
    const erroCom = desenhar(bin, env, com, vazio, opcoes.tamanho, caso.tela, caso.carrossel, comBmp);
    const erroSem = desenhar(bin, env, sem, vazio, opcoes.tamanho, caso.tela, caso.carrossel, semBmp);
    if (erroCom || erroSem) {
      console.error(`FALHA ${caso.nome}: ${erroCom || erroSem}`);
      falhas++;
      continue;
    }
    const n = diferenca(comBmp, semBmp);
    const img = lerBmp(comBmp);
    gravarPng(join(opcoes.saida, `${caso.nome}-com.png`), img.largura, img.altura, img.em);
    if (n < caso.minimo) {
      console.error(
        `FALHA ${caso.nome}: ${n} px mudaram (esperado >= ${caso.minimo}) — a capa não apareceu`,
      );
      falhas++;
    } else {
      console.log(`  ok   ${caso.nome.padEnd(11)} ${n} px vieram da capa`);
    }
  }

  // Emuladores instalados em /user viram cartões com capa na aba Apps. Aqui a
  // pergunta é a mesma: o launcher descobre RetroArch/PPSSPP/cores sem um
  // script no PC, grava capa.png no cartão (a mesma do asset embutido) e
  // desenha o ícone no lugar da tela vazia?
  const emuCom = join(opcoes.saida, "emuladores-apps-com.bmp");
  const emuSem = join(opcoes.saida, "emuladores-apps-sem.bmp");
  const comEmu = desenharEmuladores(bin, env, tmp, vazio, true, emuCom);
  const semEmu = desenharEmuladores(bin, env, tmp, vazio, false, emuSem);
  if (comEmu.erro || semEmu.erro) {
    console.error(`FALHA emuladores: ${comEmu.erro || semEmu.erro}`);
    falhas++;
  } else {
    const erros = [];
    if (!comEmu.stderr.includes(`emuladores: ${ICONES_EMULADORES.length} instalado(s)`)) {
      erros.push(
        `log sem 'emuladores: ${ICONES_EMULADORES.length} instalado(s)': ${comEmu.stderr.trim()}`,
      );
    }
    for (const id of ICONES_EMULADORES) {
      const dir = join(comEmu.raizes.apps, id);
      for (const arquivo of ["metadata.json", `bin/${id}`, "capa.png", ".giochi-emulador"]) {
        if (!existsSync(join(dir, arquivo))) erros.push(`${id}: falta ${arquivo}`);
      }
      const fonte = join(
        raiz,
        "app/device/launcher/crates/ui-sdl/assets/emuladores",
        `${id}.png`,
      );
      if (existsSync(join(dir, "capa.png")) && existsSync(fonte)) {
        if (!readFileSync(join(dir, "capa.png")).equals(readFileSync(fonte))) {
          erros.push(`${id}: capa.png != asset ${id}.png`);
        }
      }
    }
    for (const id of CORES_NAO_SAO_APPS) {
      if (existsSync(join(comEmu.raizes.apps, id))) {
        erros.push(`${id}: core libretro não pode virar cartão na aba Apps`);
      }
    }
    if (existsSync(emuCom)) {
      gravarPng(
        join(opcoes.saida, "emuladores-apps-com.png"),
        lerBmp(emuCom).largura,
        lerBmp(emuCom).altura,
        lerBmp(emuCom).em,
      );
    }
    const n = diferenca(emuCom, emuSem);
    const minimo = 20000;
    if (n < minimo) {
      erros.push(`${n} px mudaram (esperado >= ${minimo}) — os ícones dos emuladores não apareceram`);
    }
    if (erros.length > 0) {
      for (const erro of erros) console.error(`  FALHA emuladores: ${erro}`);
      falhas++;
    } else {
      console.log(`  ok   emuladores  ${n} px e ${ICONES_EMULADORES.length} cartões com capa na aba Apps`);
    }
  }

  // ROMs em /user/roms, /user/ppsspp/jogos e /user/games viram cartões kind:
  // game na aba Jogos, com a capa do console e o script do wrapper certo.
  const romsCom = join(opcoes.saida, "roms-biblioteca-com.bmp");
  const romsSem = join(opcoes.saida, "roms-biblioteca-sem.bmp");
  const comRoms = desenharRoms(bin, env, tmp, vazio, true, romsCom);
  const semRoms = desenharRoms(bin, env, tmp, vazio, false, romsSem);
  if (comRoms.erro || semRoms.erro) {
    console.error(`FALHA roms: ${comRoms.erro || semRoms.erro}`);
    falhas++;
  } else {
    const erros = [];
    if (!comRoms.stderr.includes(`roms: ${ROMS.length} jogo(s) — ${ROMS.length} cartão(ões)`)) {
      erros.push(`log sem 'roms: ${ROMS.length} jogo(s) — ${ROMS.length} cartão(ões)': ${comRoms.stderr.trim()}`);
    }
    for (const r of ROMS) {
      const dir = join(comRoms.raizes.games, r.slug);
      for (const arquivo of ["metadata.json", `bin/${r.slug}`, "capa.png", ".giochi-rom"]) {
        if (!existsSync(join(dir, arquivo))) erros.push(`${r.slug}: falta ${arquivo}`);
      }
      if (existsSync(join(dir, "metadata.json"))) {
        const meta = JSON.parse(readFileSync(join(dir, "metadata.json"), "utf8"));
        if (meta.kind !== "game") erros.push(`${r.slug}: kind ${meta.kind}, esperado game`);
        if (meta.category !== r.categoria) erros.push(`${r.slug}: categoria ${meta.category}, esperado ${r.categoria}`);
      }
      const fonte = join(raiz, "app/device/launcher/crates/ui-sdl/assets/emuladores", r.asset);
      if (existsSync(join(dir, "capa.png")) && existsSync(fonte)) {
        if (!readFileSync(join(dir, "capa.png")).equals(readFileSync(fonte))) {
          erros.push(`${r.slug}: capa.png != asset ${r.asset}`);
        }
      }
    }
    if (existsSync(romsCom)) {
      gravarPng(
        join(opcoes.saida, "roms-biblioteca-com.png"),
        lerBmp(romsCom).largura,
        lerBmp(romsCom).altura,
        lerBmp(romsCom).em,
      );
    }
    const n = diferenca(romsCom, romsSem);
    const minimo = 20000;
    if (n < minimo) {
      erros.push(`${n} px mudaram (esperado >= ${minimo}) — os cartões de ROM não apareceram`);
    }
    if (erros.length > 0) {
      for (const erro of erros) console.error(`  FALHA roms: ${erro}`);
      falhas++;
    } else {
      console.log(`  ok   roms        ${n} px e ${ROMS.length} cartões de ROM na aba Jogos`);
    }
  }

  rmSync(tmp, { recursive: true, force: true });
  if (falhas > 0) {
    console.error(`\n${falhas} verificação(ões) falharam`);
    process.exit(1);
  }
  console.log("\ncapas desenhadas no carrossel, nos ícones e nos cartões de emulador e ROM");
}

main();
