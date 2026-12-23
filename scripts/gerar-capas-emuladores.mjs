#!/usr/bin/env node
// Gera os ícones (`capa.png`) dos cartões de emuladores que o launcher cria.
//
// ## Por que estes ícones existem, e por que são desenhados aqui
//
// Quando RetroArch, PPSSPP ou um core é instalado em `/user`, o launcher
// materializa um cartão em `/user/apps/<id>/` para ele aparecer na aba Apps.
// O cartão leva um `capa.png` 320×320 ao lado do `metadata.json`; o launcher
// embute estes mesmos PNGs (`include_bytes!`) e os grava ao sincronizar o
// cartão — assim o ícone não depende de o PC estar por perto nem de o arquivo
// ter sido copiado à mão.
//
// São **desenhos originais** (formas geométricas + fonte de 5×7), não logos
// de terceiros: o emulador é de outra equipe e o crédito vai no `metadata.json`
// e no script do cartão. Um logo oficial teria licença própria para discutir.
//
// Uso:
//   node scripts/gerar-capas-emuladores.mjs
//   node scripts/gerar-capas-emuladores.mjs --saida /tmp/capas
import { deflateSync } from "node:zlib";
import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const AQUI = path.dirname(fileURLToPath(import.meta.url));
const RAIZ = path.resolve(AQUI, "..");
const DESTINO_PADRAO = path.join(
  RAIZ,
  "app",
  "device",
  "launcher",
  "crates",
  "ui-sdl",
  "assets",
  "emuladores",
);

const LADO = 320;

// ── tela RGBA ───────────────────────────────────────────────
function tela() {
  const px = Buffer.alloc(LADO * LADO * 4, 0);
  const por = (x, y, [r, g, b], alfa = 255) => {
    const xi = Math.round(x);
    const yi = Math.round(y);
    if (xi < 0 || yi < 0 || xi >= LADO || yi >= LADO) return;
    const i = (yi * LADO + xi) * 4;
    const a = alfa / 255;
    px[i] = Math.round(r * a + px[i] * (1 - a));
    px[i + 1] = Math.round(g * a + px[i + 1] * (1 - a));
    px[i + 2] = Math.round(b * a + px[i + 2] * (1 - a));
    px[i + 3] = 255;
  };
  return { px, por };
}

function mistura(a, b, t) {
  return [0, 1, 2].map((i) => Math.round(a[i] * (1 - t) + b[i] * t));
}

function gradienteFundo(por, cor1, cor2, brilho) {
  for (let y = 0; y < LADO; y += 1) {
    const t = y / (LADO - 1);
    const cor = mistura(cor1, cor2, t);
    for (let x = 0; x < LADO; x += 1) por(x, y, cor);
  }
  // Brilho radial no centro-superior, onde fica o emblema.
  const cx = LADO / 2;
  const cy = LADO * 0.44;
  for (let y = 0; y < LADO; y += 1) {
    for (let x = 0; x < LADO; x += 1) {
      const d = Math.hypot(x - cx, y - cy) / (LADO * 0.52);
      if (d < 1) {
        const a = Math.round((1 - d) ** 2 * 120);
        por(x, y, brilho, a);
      }
    }
  }
}

function retanguloArredondado(por, x, y, w, h, r, cor, alfa = 255) {
  const raio = Math.min(r, w / 2, h / 2);
  for (let py = Math.floor(y); py < Math.ceil(y + h); py += 1) {
    for (let pxl = Math.floor(x); pxl < Math.ceil(x + w); pxl += 1) {
      const dx = Math.max(x + raio - pxl, 0, pxl - (x + w - raio - 1));
      const dy = Math.max(y + raio - py, 0, py - (y + h - raio - 1));
      if (Math.hypot(dx, dy) <= raio) por(pxl, py, cor, alfa);
    }
  }
}

function circulo(por, cx, cy, r, cor, alfa = 255) {
  for (let y = Math.floor(cy - r); y <= Math.ceil(cy + r); y += 1) {
    for (let x = Math.floor(cx - r); x <= Math.ceil(cx + r); x += 1) {
      if (Math.hypot(x - cx, y - cy) <= r) por(x, y, cor, alfa);
    }
  }
}

function anel(por, cx, cy, r, espessura, cor, alfa = 255) {
  for (let y = Math.floor(cy - r); y <= Math.ceil(cy + r); y += 1) {
    for (let x = Math.floor(cx - r); x <= Math.ceil(cx + r); x += 1) {
      const d = Math.hypot(x - cx, y - cy);
      if (Math.abs(d - r) <= espessura / 2) por(x, y, cor, alfa);
    }
  }
}

// ── fonte 5×7 (só os glifos que os ícones usam) ─────────────
const GLIFOS = {
  A: [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
  B: ["####.", "#...#", "#...#", "####.", "#...#", "#...#", "####."],
  C: [".####", "#....", "#....", "#....", "#....", "#....", ".####"],
  D: ["####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####."],
  E: ["#####", "#....", "#....", "####.", "#....", "#....", "#####"],
  G: [".####", "#....", "#....", "#.###", "#...#", "#...#", ".###."],
  I: ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "#####"],
  M: ["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#"],
  N: ["#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#", "#...#"],
  P: ["####.", "#...#", "#...#", "####.", "#....", "#....", "#...."],
  R: ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"],
  S: [".####", "#....", "#....", ".###.", "....#", "....#", "####."],
  T: ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."],
  U: ["#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
  V: ["#...#", "#...#", "#...#", "#...#", "#...#", ".#.#.", "..#.."],
  "1": ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."],
  "2": [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"],
  "3": ["####.", "....#", "....#", ".###.", "....#", "....#", "####."],
  "4": ["#..#.", "#..#.", "#..#.", "#####", "...#.", "...#.", "...#."],
  "6": [".###.", "#....", "#....", "####.", "#...#", "#...#", ".###."],
};

function larguraTexto(texto, escala) {
  return (texto.length * 5 + (texto.length - 1)) * escala;
}

function desenharTexto(por, texto, cx, topo, escala, cor, sombra = null) {
  const largura = larguraTexto(texto, escala);
  let x0 = Math.round(cx - largura / 2);
  const y0 = Math.round(topo);
  for (const ch of texto) {
    const glifo = GLIFOS[ch];
    if (!glifo) throw new Error(`glifo ausente na fonte: ${ch}`);
    if (sombra) {
      for (let ly = 0; ly < 7; ly += 1) {
        for (let lx = 0; lx < 5; lx += 1) {
          if (glifo[ly][lx] !== "#") continue;
          for (let dy = 0; dy < escala; dy += 1) {
            for (let dx = 0; dx < escala; dx += 1) {
              por(x0 + lx * escala + dx + Math.max(2, escala * 0.18),
                y0 + ly * escala + dy + Math.max(2, escala * 0.18), sombra, 180);
            }
          }
        }
      }
    }
    for (let ly = 0; ly < 7; ly += 1) {
      for (let lx = 0; lx < 5; lx += 1) {
        if (glifo[ly][lx] !== "#") continue;
        for (let dy = 0; dy < escala; dy += 1) {
          for (let dx = 0; dx < escala; dx += 1) {
            por(x0 + lx * escala + dx, y0 + ly * escala + dy, cor);
          }
        }
      }
    }
    x0 += 6 * escala;
  }
}

const FUNDO = [[0x0b, 0x11, 0x1d], [0x12, 0x1b, 0x2b]];
const BRANCO = [0xf1, 0xf5, 0xf9];
const PRETO = [0x04, 0x07, 0x0c];
const CINZA = [0xb8, 0xc4, 0xd4];

// ── os onze ícones ──────────────────────────────────────────
function capaRetroarch() {
  const { px, por } = tela();
  const laranja = [0xf2, 0x6b, 0x3e];
  const vermelho = [0xe2, 0x3d, 0x4b];
  gradienteFundo(por, FUNDO[0], FUNDO[1], laranja);
  anel(por, 160, 138, 108, 10, laranja, 210);
  anel(por, 160, 138, 86, 4, vermelho, 150);
  // Raios discretos no fundo, como um portal de fliperama.
  for (let k = 0; k < 12; k += 1) {
    const ang = (k / 12) * Math.PI * 2;
    const x1 = 160 + Math.cos(ang) * 118;
    const y1 = 138 + Math.sin(ang) * 118;
    const x2 = 160 + Math.cos(ang) * 132;
    const y2 = 138 + Math.sin(ang) * 132;
    for (let t = 0; t <= 1; t += 0.04) {
      circulo(por, x1 + (x2 - x1) * t, y1 + (y2 - y1) * t, 2.5, laranja, 130);
    }
  }
  desenharTexto(por, "R", 160, 70, 18, BRANCO, PRETO);
  desenharTexto(por, "RA", 160, 248, 5, CINZA, PRETO);
  return px;
}

function capaPpsspp() {
  const { px, por } = tela();
  const ciano = [0x38, 0xbd, 0xf8];
  const azul = [0x25, 0x63, 0xeb];
  gradienteFundo(por, FUNDO[0], FUNDO[1], ciano);
  // Corpo do portátil, na horizontal.
  retanguloArredondado(por, 42, 96, 236, 148, 58, [0x1e, 0x29, 0x3b], 255);
  retanguloArredondado(por, 42, 96, 236, 148, 58, ciano, 90);
  retanguloArredondado(por, 50, 104, 220, 132, 50, [0x14, 0x1c, 0x2a], 255);
  // Tela.
  retanguloArredondado(por, 76, 120, 148, 100, 10, azul, 255);
  retanguloArredondado(por, 82, 126, 136, 88, 7, [0x0b, 0x14, 0x24], 255);
  desenharTexto(por, "PSP", 150, 143, 7, ciano, PRETO);
  // Botões à direita.
  circulo(por, 250, 146, 9, ciano);
  circulo(por, 266, 166, 9, ciano);
  circulo(por, 234, 166, 9, ciano);
  circulo(por, 250, 186, 9, ciano);
  // Direcional à esquerda.
  retanguloArredondado(por, 53, 151, 28, 10, 2, CINZA);
  retanguloArredondado(por, 62, 142, 10, 28, 2, CINZA);
  return px;
}

function capaN64() {
  const { px, por } = tela();
  const verde = [0x34, 0xd3, 0x99];
  const amarelo = [0xfb, 0xbf, 0x24];
  const vermelho = [0xef, 0x44, 0x44];
  const azul = [0x3b, 0x82, 0xf6];
  gradienteFundo(por, FUNDO[0], FUNDO[1], verde);
  // Faixas coloridas do "N" estilizado, ao fundo.
  const faixas = [verde, azul, amarelo, vermelho];
  faixas.forEach((cor, i) => {
    retanguloArredondado(por, 48 + i * 58, 52, 42, 232, 16, cor, i === 0 ? 210 : 170);
  });
  retanguloArredondado(por, 36, 80, 248, 178, 28, [0x0b, 0x12, 0x1f], 210);
  desenharTexto(por, "N64", 160, 108, 12, BRANCO, PRETO);
  desenharTexto(por, "3D", 160, 214, 5, amarelo, PRETO);
  return px;
}

function capaNds() {
  const { px, por } = tela();
  const turquesa = [0x2d, 0xd4, 0xbf];
  const azul = [0x60, 0xa5, 0xfa];
  gradienteFundo(por, FUNDO[0], FUNDO[1], turquesa);
  // Duas telas empilhadas, o encaixe natural no painel retrato do X55.
  retanguloArredondado(por, 66, 42, 188, 104, 14, turquesa, 200);
  retanguloArredondado(por, 76, 52, 168, 84, 9, [0x0b, 0x14, 0x22], 255);
  desenharTexto(por, "DS", 160, 65, 8, turquesa, PRETO);
  retanguloArredondado(por, 66, 170, 188, 104, 14, azul, 200);
  retanguloArredondado(por, 76, 180, 168, 84, 9, [0x0b, 0x14, 0x22], 255);
  desenharTexto(por, "DS", 160, 193, 8, azul, PRETO);
  return px;
}

function capaNes() {
  const { px, por } = tela();
  const vermelho = [0xef, 0x44, 0x44];
  const cinza = [0xd1, 0xd5, 0xdb];
  gradienteFundo(por, FUNDO[0], FUNDO[1], vermelho);
  desenharTexto(por, "NES", 160, 42, 10, BRANCO, PRETO);
  // Controle retrô: corpo cinza, direcional e dois botões.
  retanguloArredondado(por, 42, 148, 236, 118, 16, [0x9c, 0xa3, 0xaf], 255);
  retanguloArredondado(por, 46, 152, 228, 110, 13, cinza, 255);
  retanguloArredondado(por, 48, 154, 224, 106, 12, [0x1f, 0x29, 0x37], 255);
  retanguloArredondado(por, 74, 194, 58, 18, 3, [0x33, 0x41, 0x55], 255);
  retanguloArredondado(por, 94, 174, 18, 58, 3, [0x33, 0x41, 0x55], 255);
  retanguloArredondado(por, 82, 202, 42, 6, 3, cinza, 255);
  retanguloArredondado(por, 102, 182, 6, 42, 3, cinza, 255);
  circulo(por, 210, 200, 17, vermelho);
  circulo(por, 246, 200, 17, vermelho);
  circulo(por, 206, 196, 5, BRANCO, 150);
  circulo(por, 242, 196, 5, BRANCO, 150);
  // Seletor Select/Start no centro.
  retanguloArredondado(por, 140, 230, 18, 6, 3, [0x6b, 0x72, 0x80], 255);
  retanguloArredondado(por, 164, 230, 18, 6, 3, [0x6b, 0x72, 0x80], 255);
  return px;
}

function capaGba() {
  const { px, por } = tela();
  const roxo = [0xa7, 0x8b, 0xfa];
  const magenta = [0xd9, 0x46, 0xef];
  gradienteFundo(por, FUNDO[0], FUNDO[1], roxo);
  // Portátil horizontal, com as laterais arredondadas.
  retanguloArredondado(por, 24, 108, 272, 124, 62, [0x2a, 0x22, 0x4a], 255);
  retanguloArredondado(por, 28, 112, 264, 116, 58, roxo, 170);
  retanguloArredondado(por, 36, 120, 248, 100, 50, [0x16, 0x12, 0x2a], 255);
  // Tela à esquerda.
  retanguloArredondado(por, 78, 134, 122, 72, 8, magenta, 255);
  retanguloArredondado(por, 84, 140, 110, 60, 6, [0x0d, 0x0a, 0x1c], 255);
  desenharTexto(por, "GBA", 139, 157, 5, roxo, PRETO);
  // Botões à direita.
  circulo(por, 240, 152, 8, roxo);
  circulo(por, 256, 168, 8, roxo);
  circulo(por, 226, 170, 8, roxo);
  circulo(por, 242, 186, 8, roxo);
  retanguloArredondado(por, 44, 154, 22, 8, 2, CINZA);
  retanguloArredondado(por, 51, 147, 8, 22, 2, CINZA);
  return px;
}

function capaMegadrive() {
  const { px, por } = tela();
  const azul = [0x3b, 0x82, 0xf6];
  const amarelo = [0xfa, 0xcc, 0x15];
  const vermelho = [0xef, 0x44, 0x44];
  gradienteFundo(por, FUNDO[0], FUNDO[1], azul);
  retanguloArredondado(por, 38, 58, 244, 204, 24, [0x0b, 0x14, 0x26], 235);
  retanguloArredondado(por, 38, 58, 244, 204, 24, azul, 120);
  for (let y = 226; y < 252; y += 7) {
    for (let x = 58; x < 262; x += 1) {
      por(x, y, (Math.floor((x - 58) / 14) % 2) === 0 ? amarelo : vermelho, 210);
    }
  }
  desenharTexto(por, "16", 160, 88, 16, BRANCO, PRETO);
  desenharTexto(por, "BIT", 160, 196, 5, amarelo, PRETO);
  return px;
}

function capaDc() {
  const { px, por } = tela();
  const laranja = [0xff, 0x7a, 0x1a];
  const claro = [0xff, 0xb3, 0x4d];
  gradienteFundo(por, FUNDO[0], FUNDO[1], laranja);
  // Espiral original (não é o logo da Sega): anéis deslocados no fundo.
  for (let k = 0; k < 40; k += 1) {
    const t = k / 39;
    const ang = t * Math.PI * 2 * 1.7;
    const raio = 18 + t * 82;
    const x = 160 + Math.cos(ang) * raio;
    const y = 126 + Math.sin(ang) * raio * 0.72;
    circulo(por, x, y, 7 - t * 3, k % 2 ? laranja : claro, 235);
  }
  anel(por, 160, 126, 102, 5, laranja, 120);
  desenharTexto(por, "DC", 160, 226, 12, BRANCO, PRETO);
  return px;
}

function capaScummvm() {
  const { px, por } = tela();
  const verde = [0x3d, 0xd5, 0x8f];
  const azul = [0x2b, 0x7c, 0xd9];
  gradienteFundo(por, FUNDO[0], FUNDO[1], verde);
  // Janela de aventura: moldura, horizonte, cursor e um barco geométrico.
  retanguloArredondado(por, 38, 30, 244, 168, 18, [0x0a, 0x16, 0x26], 235);
  retanguloArredondado(por, 38, 30, 244, 168, 18, verde, 90);
  retanguloArredondado(por, 50, 42, 220, 144, 12, [0x0d, 0x2a, 0x35], 255);
  for (let y = 132; y < 186; y += 1) {
    const t = (y - 132) / 54;
    for (let x = 54; x < 266; x += 1) por(x, y, mistura(verde, azul, t), 170);
  }
  retanguloArredondado(por, 176, 148, 54, 22, 4, [0x0b, 0x14, 0x22], 220);
  retanguloArredondado(por, 190, 128, 4, 22, 1, CINZA, 220);
  retanguloArredondado(por, 194, 130, 20, 14, 2, BRANCO, 200);
  for (let i = 0; i < 16; i += 1) {
    for (let j = 0; j <= i; j += 1) por(90 + j, 92 + i, BRANCO, 235);
  }
  desenharTexto(por, "SCUMMVM", 160, 222, 4, BRANCO, PRETO);
  return px;
}

function capaPs2() {
  const { px, por } = tela();
  const azul = [0x3b, 0x82, 0xf6];
  const ciano = [0x60, 0xd5, 0xfa];
  gradienteFundo(por, FUNDO[0], FUNDO[1], azul);
  // Faixas verticais e um console estilizado: motivo geométrico próprio.
  for (let i = 0; i < 4; i += 1) {
    retanguloArredondado(por, 64 + i * 52, 34, 26, 120, 8, i % 2 ? azul : ciano, 190);
  }
  retanguloArredondado(por, 42, 220, 236, 52, 16, [0x0b, 0x14, 0x26], 235);
  retanguloArredondado(por, 42, 220, 236, 52, 16, azul, 110);
  circulo(por, 244, 246, 10, ciano);
  retanguloArredondado(por, 64, 242, 44, 8, 4, CINZA, 220);
  desenharTexto(por, "PS2", 160, 112, 12, BRANCO, PRETO);
  return px;
}

function capa3ds() {
  const { px, por } = tela();
  const vermelho = [0xef, 0x44, 0x44];
  const azul = [0x38, 0xbd, 0xf8];
  gradienteFundo(por, FUNDO[0], FUNDO[1], azul);
  // Duas telas com dobradiça, como no portátil.
  retanguloArredondado(por, 34, 44, 252, 128, 16, [0x0b, 0x14, 0x26], 235);
  retanguloArredondado(por, 34, 44, 252, 128, 16, azul, 120);
  retanguloArredondado(por, 44, 54, 232, 108, 10, [0x08, 0x10, 0x1e], 255);
  desenharTexto(por, "3DS", 160, 82, 9, BRANCO, PRETO);
  retanguloArredondado(por, 70, 186, 180, 92, 14, [0x0b, 0x14, 0x26], 235);
  retanguloArredondado(por, 70, 186, 180, 92, 14, vermelho, 120);
  retanguloArredondado(por, 80, 196, 160, 72, 9, [0x10, 0x08, 0x14], 255);
  desenharTexto(por, "3D", 160, 214, 7, vermelho, PRETO);
  return px;
}

export const CAPAS = {
  retroarch: capaRetroarch,
  ppsspp: capaPpsspp,
  n64: capaN64,
  nds: capaNds,
  nes: capaNes,
  gba: capaGba,
  megadrive: capaMegadrive,
  dc: capaDc,
  scummvm: capaScummvm,
  ps2: capaPs2,
  "3ds": capa3ds,
};

// ── PNG (sem dependência) ───────────────────────────────────
const TABELA = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n += 1) {
    let c = n;
    for (let k = 0; k < 8; k += 1) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();

function crc32(buf) {
  let c = 0xffffffff;
  for (const b of buf) c = TABELA[(c ^ b) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(tipo, dados) {
  const corpo = Buffer.concat([Buffer.from(tipo, "ascii"), dados]);
  const tamanho = Buffer.alloc(4);
  tamanho.writeUInt32BE(dados.length, 0);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(corpo), 0);
  return Buffer.concat([tamanho, corpo, crc]);
}

export function paraPng(px, largura = LADO, altura = LADO) {
  const linhas = [];
  for (let y = 0; y < altura; y += 1) {
    linhas.push(Buffer.from([0]));
    linhas.push(px.subarray(y * largura * 4, (y + 1) * largura * 4));
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(largura, 0);
  ihdr.writeUInt32BE(altura, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", ihdr),
    chunk("IDAT", deflateSync(Buffer.concat(linhas), { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

function principal() {
  const argv = process.argv.slice(2);
  const i = argv.indexOf("--saida");
  const destino = i >= 0 && argv[i + 1] ? path.resolve(argv[i + 1]) : DESTINO_PADRAO;
  mkdirSync(destino, { recursive: true });
  for (const [id, desenhar] of Object.entries(CAPAS)) {
    const png = paraPng(desenhar());
    const arquivo = path.join(destino, `${id}.png`);
    writeFileSync(arquivo, png);
    console.log(`${id}.png  ${png.length} bytes`);
  }
  console.log(`ícones 320x320 gravados em ${destino}`);
}

if (process.argv[1] && import.meta.url === `file://${path.resolve(process.argv[1])}`) {
  principal();
}
