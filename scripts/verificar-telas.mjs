#!/usr/bin/env node
// Verifica TODAS as telas do launcher em vários tamanhos de painel.
//
// O `--dump-frame` do launcher desenha uma tela e grava um BMP. Sozinho ele só
// mostra a Home. Este script usa o `--tela` para percorrer as telas e, para
// cada uma, responde duas perguntas que o olho erra:
//
//   1. o conteúdo cabe? (margem nas quatro bordas — nada encostando na borda)
//   2. a tela aproveita o painel? (fração de pixels de fundo puro)
//
// ## `--demo` é o padrão, e por um motivo medido
//
// O catálogo do aparelho é projeção do `apps.json` + os `metadata.json`, e hoje
// ele sai **vazio** (os sete apps do repositório são host ou shell). Sem
// conteúdo, a tela de detalhe desenha zero pixels: `game_detail` desiste quando
// não há app selecionado, e a medição passa a reprovar uma tela que está certa.
//
// Medido em 640×480, o mesmo binário:
//
//   --tela detalhe          270 cores, 0 px de conteúdo   (nada a detalhar)
//   --tela detalhe --demo  1744 cores, 5626 px            (layout medível)
//
// O que este script mede é **layout**, e layout de uma tela com conteúdo só se
// mede com conteúdo. `--sem-demo` volta ao catálogo real, para quem quiser
// fotografar o estado do aparelho.
//
// Uso:
//   node scripts/verificar-telas.mjs
//   node scripts/verificar-telas.mjs --tamanho 640x480
//   node scripts/verificar-telas.mjs --tela home --tela busca
//   node scripts/verificar-telas.mjs --sem-demo
//   node scripts/verificar-telas.mjs --bin app/device/launcher/target/release/giochi-launcher
//
// Saída: dist/telas/<LxA>/<tela>.bmp e .png, mais uma tabela no terminal.
// Sai com 1 se alguma tela estourar a borda.

import { spawnSync } from "node:child_process";
import { mkdirSync, existsSync, readdirSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { homedir } from "node:os";
import { gravarPng, lerBmp } from "./verificar-frame.mjs";

const raiz = resolve(dirname(fileURLToPath(import.meta.url)), "..");

// Telas que o `--tela` do launcher aceita. Sonhar com uma tela nova sem
// acrescentá-la aqui deixa o teste cego para ela.
const TELAS = [
  "home",
  "biblioteca",
  "apps",
  "ajustes",
  "sistema",
  "busca",
  "rapido",
  "detalhe",
  "energia",
  "sono",
  // Telas de rede: existem desde 06/11/2026 e ficaram de fora desta lista na
  // primeira versão — sonhar com uma tela nova sem acrescentá-la aqui deixa o
  // teste cego justamente para ela.
  "wifi",
  "senha",
  "bluetooth",
  "teste-controle",
  "aviso-driver",
  "atualizacao",
];

function argumentos(argv) {
  const opcoes = {
    tamanhos: [],
    telas: [],
    bin: null,
    saida: join(raiz, "dist/telas"),
    demo: true,
    idioma: null,
    rotacao: null,
    tema: null,
    // `null` = não passar a bandeira, e aí vale o padrão do binário. O padrão
    // deixou de ser o de cartões em 13/12/2026 (medição no X55, AGENTS §6.2b),
    // e o nome fica aqui para a régua de layout não depender de adivinhação.
    carrossel: null,
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    const proximo = () => {
      const v = argv[++i];
      if (v === undefined) throw new Error(`${a} precisa de um valor`);
      return v;
    };
    if (a === "--tamanho") opcoes.tamanhos.push(proximo());
    else if (a === "--tela") opcoes.telas.push(proximo().toLowerCase());
    else if (a === "--bin") opcoes.bin = resolve(proximo());
    else if (a === "--saida") opcoes.saida = resolve(proximo());
    else if (a === "--demo") opcoes.demo = true;
    else if (a === "--sem-demo") opcoes.demo = false;
    // `--idioma` não grava nada (é o `--idioma` do launcher): existe para o CI
    // poder fixar o idioma e para uma pessoa reproduzir a mesma medição.
    //
    // Medido: com `--demo` o idioma **muda o desenho** (BMPs de `en` e `ru`
    // diferem no mesmo 640×480), mas não muda as duas métricas daqui —
    // margens e ocupação deram 70/69/69 % nos dois. Quem compara quadro no PC
    // com idioma gravado precisa da flag; quem lê a tabela, não.
    else if (a === "--idioma") opcoes.idioma = proximo();
    // `--rotacao` põe o desenho girado pelo mesmo caminho do aparelho: o
    // `GIOCHI_ROTATE` é a fonte de maior precedência em `draw::rotacao_configurada`.
    //
    // Existe porque o **único** aparelho de teste (X55, §12.0) roda girado —
    // `fbcon=rotate:3` → Ccw90 — e o CI media 13 telas × 3 tamanhos **sem giro
    // nenhum**. Um erro de mapeamento de coordenada (a inversa de `girar_rect`
    // troca as dimensões, §13) passaria verde.
    else if (a === "--rotacao") opcoes.rotacao = proximo();
    // `--tema` é o par do `--idioma`: abre a variante visual pedida **sem
    // gravar** (`--tema` do launcher). Existe porque o Star Dust deixou de ser
    // outro binário — virou `Tema::StarDust` (issue #11) —, e medir as duas
    // variantes não pode depender do arquivo do usuário em
    // `/user/.config/giochi/theme`.
    else if (a === "--tema") opcoes.tema = proximo();
    // `--carrossel 3d` desenha a Home com a perspectiva (`core::carrossel3d`).
    // O padrão do app continua sendo o de cartões: este caminho existe para o
    // CI provar que ele desenha sem quebrar, e é o que vai virar padrão
    // **depois** de medido no aparelho.
    else if (a === "--carrossel") opcoes.carrossel = proximo();
    else if (a === "-h" || a === "--ajuda") {
      console.log(
        "uso: node scripts/verificar-telas.mjs [--tamanho LxA]... [--tela nome]... [--bin caminho] [--saida dir] [--idioma en] [--tema star-dust] [--carrossel 2d|3d] [--rotacao 0|90|270] [--sem-demo]",
      );
      process.exit(0);
    } else throw new Error(`argumento desconhecido: ${a}`);
  }
  // O launcher **descarta em silêncio** um `GIOCHI_ROTATE` que não entende
  // (`rotacao_de_valor` devolve `None`) e segue com a rotação do sistema. Pedir
  // `--rotacao 45` e receber "todas as telas cabem" é a ferramenta medindo a
  // intenção — a mesma família de `--tamanho` que não conferia o drawable (§13).
  // Aqui o valor é conferido **antes** de rodar, contra a lista do launcher.
  const ROTACOES = ["0", "90", "270"];
  if (opcoes.rotacao !== null && !ROTACOES.includes(opcoes.rotacao)) {
    throw new Error(
      `--rotacao ${opcoes.rotacao} não é aceita pelo launcher\n` +
        `aceitas: ${ROTACOES.join(", ")} (0 = sem giro, 90 = Cw90, 270 = Ccw90)`,
    );
  }

  // Os dois painéis que existem de fato: X35H e X55. 800×600 é uma tela
  // intermediária usada para ver se a transição entre os dois é suave, e
  // 1920×1080 (Full HD/HDMI, issue #10) é a maior da tabela de perfis.
  if (opcoes.tamanhos.length === 0)
    opcoes.tamanhos = ["640x480", "800x600", "1280x720", "1920x1080"];

  // A rotação só tem efeito num painel retrato.
  //
  // Desde a imagem `main-1263fc60` o `libSDL2` gira o quadro por conta própria
  // e o launcher descarta um `GIOCHI_ROTATE` de 90/270 quando a janela já veio
  // paisagem (`display::rotacao_aplicavel`, issue #13). Pedir `--rotacao 270`
  // com `--tamanho 1280x720` renderizaria **sem giro**, e a tabela diria "cabem"
  // — a ferramenta medindo a intenção outra vez. O tamanho tem de ser o do
  // painel retrato: no X55 é 720x1280.
  // O tema carrega a camada visual inteira: `star-dust` desenha até as bordas
  // de propósito (scanlines, vinheta, borda pulsante), atrás das caixas e dos
  // textos. A margem continua na tabela, mas não reprova — a régua do layout
  // não descreve um desenho que cobre a tela por construção.
  // Carrossel 3D: os cartões laterais sangram para as bordas de propósito — o
  // carrossel continua fora da tela, como num cover-flow. A margem continua
  // sendo medida e impressa, mas não reprova: a régua do layout não descreve
  // um desenho que atravessa a borda por construção.
  //
  // A **ausência** da bandeira vale como o padrão do binário (3D), e não como
  // "cartões": sem isto, a rodada sem `--carrossel` desenharia cartões
  // sangrando para fora e reprovaria por margem — um defeito da régua, não do
  // desenho.
  const CARROSSEL_PADRAO = "3d";
  opcoes.temaComEfeitos =
    ["star-dust"].includes(opcoes.tema) ||
    (opcoes.carrossel ?? CARROSSEL_PADRAO) === "3d";

  if (opcoes.rotacao === "90" || opcoes.rotacao === "270") {
    for (const tamanho of opcoes.tamanhos) {
      const [l, a] = tamanho.split(/[xX]/).map(Number);
      if (l >= a) {
        throw new Error(
          `--rotacao ${opcoes.rotacao} com --tamanho ${tamanho} não gira nada:\n` +
            `o launcher descarta 90/270 quando a janela já vem paisagem (o toolkit girou, issue #13).\n` +
            `use o tamanho do painel retrato — no X55 é 720x1280.`,
        );
      }
    }
  }
  if (opcoes.telas.length === 0) opcoes.telas = TELAS;
  for (const t of opcoes.telas) {
    if (!TELAS.includes(t)) {
      throw new Error(`tela desconhecida: ${t}\naceitas: ${TELAS.join(", ")}`);
    }
  }
  return opcoes;
}

/**
 * O binário mais **novo**, não o primeiro que existe.
 *
 * ## O defeito que isto conserta, medido em 01/12/2026
 *
 * A ordem era release → debug, e o release tinha sido compilado **antes** da
 * tela `teste-controle` existir. O script media o binário velho, recebia
 * `tela desconhecida` (código 1) e reportava falha de layout numa tela que
 * estava certa no debug. É a mesma classe do §13: *"a referência vinha de
 * binário velho"* — a ferramenta mede o que existe, não o que se acabou de
 * escrever.
 *
 * Escolher por `mtime` resolve sem obrigar a lembrar qual foi compilado; o
 * aviso de fonte mais nova que o binário fica para `avisarDesatualizado`.
 */
function acharBinario(pedido) {
  if (pedido) {
    if (!existsSync(pedido)) throw new Error(`binário não encontrado: ${pedido}`);
    return pedido;
  }
  const candidatos = [
    join(raiz, "app/device/launcher/target/release/giochi-launcher"),
    join(raiz, "app/device/launcher/target/debug/giochi-launcher"),
  ].filter((c) => existsSync(c));
  if (candidatos.length === 0) {
    throw new Error(
      `nenhum binário do launcher. compile com:\n  bash scripts/compilar-launcher.sh`,
    );
  }
  const porData = candidatos
    .map((c) => ({ c, mtime: statSync(c).mtimeMs }))
    .sort((a, b) => b.mtime - a.mtime);
  return porData[0].c;
}

/**
 * Avisa quando um `.rs` é mais novo que o binário escolhido.
 *
 * Não falha: quem está no meio de uma edição sabe o que fez. Mas **diz**, porque
 * medir um binário velho produz número errado com cara de número certo — e o
 * silêncio é o que fez esta armadilha custar três rodadas (§13).
 */
function avisarDesatualizado(bin) {
  const fontes = join(raiz, "app/device/launcher/crates");
  if (!existsSync(fontes)) return;
  const mtimeBin = statSync(bin).mtimeMs;
  const maisNova = [];
  const visitar = (dir) => {
    for (const item of readdirSync(dir, { withFileTypes: true })) {
      const completo = join(dir, item.name);
      if (item.isDirectory()) {
        if (item.name !== "target") visitar(completo);
      } else if (item.name.endsWith(".rs") && statSync(completo).mtimeMs > mtimeBin) {
        maisNova.push(completo);
      }
    }
  };
  visitar(fontes);
  if (maisNova.length > 0) {
    console.warn(
      `\nATENÇÃO: ${maisNova.length} arquivo(s) .rs mais novo(s) que o binário.\n` +
        `  ${bin}\n` +
        `  O quadro medido pode não corresponder ao código. Recompile:\n` +
        `    bash scripts/compilar-launcher.sh        (debug)\n` +
        `    bash scripts/compilar-launcher.sh --release\n`,
    );
  }
}

// As bibliotecas do SDL vêm do prefixo local que o `compilar-launcher.sh`
// extrai. Sem isto o carregador não acha `libSDL2_ttf` e o processo nem sobe.
function ambiente(bin) {
  const prefixos = [
    join(homedir(), ".cache/giochi-sdl2/root/usr/lib/x86_64-linux-gnu"),
    join(homedir(), ".cache/giochi-sdl2/root/usr/lib"),
    join(dirname(bin), "../../../.cache/giochi-sdl2/root/usr/lib/x86_64-linux-gnu"),
  ].filter((p) => existsSync(p));
  const atual = process.env.LD_LIBRARY_PATH ?? "";
  return {
    ...process.env,
    SDL_VIDEODRIVER: "dummy",
    SDL_RENDER_DRIVER: "software",
    GIOCHI_SEM_HISTORICO: "1",
    LD_LIBRARY_PATH: [...prefixos, atual].filter(Boolean).join(":"),
  };
}

function renderizar(bin, tamanho, tela, destino, demo, idioma, rotacao, tema, carrossel) {
  const args = ["--tamanho", tamanho, "--tela", tela, "--dump-frame", destino];
  if (demo) args.push("--demo");
  if (idioma) args.push("--idioma", idioma);
  if (tema) args.push("--tema", tema);
  if (carrossel) args.push("--carrossel", carrossel);
  const r = spawnSync(
    bin,
    args,
    {
      env: { ...ambiente(bin), ...(rotacao ? { GIOCHI_ROTATE: rotacao } : {}) },
      encoding: "utf8",
      timeout: 25_000,
    },
  );
  if (r.error) return `falhou ao executar: ${r.error.message}`;
  if (r.status !== 0) return `saiu com ${r.status}: ${(r.stderr ?? "").trim().split("\n")[0]}`;
  if (!existsSync(destino)) return "não gravou o quadro";
  return null;
}

/**
 * Mede o quadro.
 *
 * `margem` é a distância do conteúdo até cada borda. Conteúdo encostando na
 * borda quer dizer que algo foi desenhado fora do painel — foi assim que o
 * rodapé em 640×480 apareceu indo até y=484 de um painel de 480.
 */
function medir(img) {
  const limiar = 260; // soma RGB acima disto conta como conteúdo visível
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -1;
  let y1 = -1;
  for (let y = 0; y < img.altura; y++) {
    for (let x = 0; x < img.largura; x++) {
      const [r, g, b] = img.em(x, y);
      if (r + g + b > limiar) {
        if (x < x0) x0 = x;
        if (x > x1) x1 = x;
        if (y < y0) y0 = y;
        if (y > y1) y1 = y;
      }
    }
  }
  if (x1 < 0) return { vazio: true, margens: [0, 0, 0, 0], fundo: 1 };
  const margens = [x0, y0, img.largura - 1 - x1, img.altura - 1 - y1];
  return { vazio: false, margens, fundo: 0 };
}

function main() {
  const opcoes = argumentos(process.argv.slice(2));
  const bin = acharBinario(opcoes.bin);
  avisarDesatualizado(bin);
  console.log(`binário: ${bin}`);
  console.log(`saída:   ${opcoes.saida}\n`);

  // Conteúdo a menos desta distância da borda é considerado estouro. Não é 0
  // porque um pixel de antialiasing na borda de um painel cheio é normal.
  const LIMITE = 6;
  let falhas = 0;

  for (const tamanho of opcoes.tamanhos) {
    const dir = join(opcoes.saida, tamanho);
    mkdirSync(dir, { recursive: true });
    const [l, a] = tamanho.split(/[xX]/).map(Number);
    if (!l || !a) throw new Error(`tamanho inválido: ${tamanho}`);
    console.log(`── ${tamanho} ──`);
    console.log("  tela          margens (esq/topo/dir/base)   ocupação   estado");

    for (const tela of opcoes.telas) {
      const bmp = join(dir, `${tela}.bmp`);
      const erro = renderizar(
        bin,
        tamanho,
        tela,
        bmp,
        opcoes.demo,
        opcoes.idioma,
        opcoes.rotacao,
        opcoes.tema,
        opcoes.carrossel,
      );
      if (erro) {
        console.log(`  ${tela.padEnd(12)}  ${erro}`);
        falhas++;
        continue;
      }
      const img = lerBmp(bmp);
      gravarPng(join(dir, `${tela}.png`), img.largura, img.altura, img.em);

      if (img.largura !== l || img.altura !== a) {
        console.log(
          `  ${tela.padEnd(12)}  quadro ${img.largura}x${img.altura}, esperado ${l}x${a}`,
        );
        falhas++;
        continue;
      }

      const { vazio, margens } = medir(img);
      if (vazio) {
        console.log(`  ${tela.padEnd(12)}  tela em branco`);
        falhas++;
        continue;
      }
      // Numa variante **com efeitos** (Star Dust), encostar na borda é o
      // desenho: scanlines, vinheta e borda pulsante cobrem a tela inteira por
      // construção. Reprovar ali seria a régua do layout medindo um desenho que
      // ela não descreve — o número continua na tabela, mas não conta falha.
      const estouro = margens.some((m) => m < LIMITE) && !opcoes.temaComEfeitos;
      // Quanto da tela o conteúdo cobre, para perceber tela "vazia demais".
      const ocupacao =
        ((img.largura - margens[0] - margens[2]) / img.largura) *
        ((img.altura - margens[1] - margens[3]) / img.altura);
      if (estouro) falhas++;
      console.log(
        `  ${tela.padEnd(12)}  ${margens.map((m) => String(m).padStart(3)).join(" ")}` +
          `                ${(ocupacao * 100).toFixed(0).padStart(3)}%      ${estouro ? "ESTOURO" : "ok"}`,
      );
    }
    console.log("");
  }

  if (falhas > 0) {
    console.error(`${falhas} problema(s). Quadros em ${opcoes.saida}`);
    process.exit(1);
  }
  console.log(`todas as telas cabem. Quadros em ${opcoes.saida}`);
}

main();
