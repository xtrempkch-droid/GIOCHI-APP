// O `bin/` que viaja tem glifos? Nenhum binário mudo pode virar entregável.
//
// ## O defeito que isto impede, medido em 03/12/2026
//
// O dono ligou o aparelho e disse *"acredito que a fonte não está aparecendo"*.
// Estava certo: o launcher do `bin/` **não linkava `libSDL2_ttf`**. O log do
// aparelho dizia, sem rodeio:
//
//     aviso: nenhuma fonte carregada — o texto não será desenhado.
//
// As fontes estavam todas na imagem (`/usr/share/fonts/dejavu/DejaVuSans.ttf`,
// mais Noto e wqy-zenhei) e o `libSDL2_ttf` também. O problema não era o
// aparelho: era o artefato.
//
// ## Como um binário mudo apareceu num repositório que já tinha o aviso
//
// `compilar-launcher-arm64.sh` pergunta ao aparelho se ele tem
// `libSDL2_ttf` e escolhe a feature `texto` pela resposta. Sem aparelho
// alcançável a resposta era "não", e o build sem texto **sobrescrevia
// `bin/giochi-launcher`**. O script avisava; o aviso passou. O resultado foi
// commitado e a imagem passou a entregar uma interface sem uma única palavra,
// sem que nada falhasse: o binário roda, desenha as formas e não escreve nada.
//
// É a armadilha do §13 ("build `--no-default-features` grava **no mesmo
// caminho** o binário sem texto") saindo da máquina de quem estava comparando
// quadros e entrando no entregável.
//
// ## Por que a resposta vem do ELF, e não de `strings`
//
// `strings | grep libSDL2_ttf` daria positivo também para um `dlopen` — e o
// launcher tem um de verdade (`libasound.so.2`, que é opcional de propósito).
// Uma dependência opcional não pode ser confundida com a obrigatória. Então o
// teste lê a seção dinâmica e lista as `DT_NEEDED`, que é a mesma pergunta que
// o carregador do aparelho faz.

import assert from "node:assert/strict";
import { existsSync, readFileSync, unlinkSync, writeFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const raiz = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

/** Apps cujo `bin/` é aarch64 e cuja interface **é feita de texto**. */
const COM_TEXTO = [
  "app/device/launcher/bin/giochi-launcher",
  "app/device/launcher-star-dust/bin/giochi-launcher-star-dust",
  "app/device/musica/bin/giochi-musica",
];

/**
 * As `DT_NEEDED` de um ELF, lidas das seções, em qualquer arquitetura.
 *
 * Só o que este repositório precisa: cabeçalho, tabela de seções, `.dynamic` e
 * `.dynstr`. `e_shoff`/`e_shentsize` e o tipo de cada seção vêm do cabeçalho, e
 * as tags são lidas com a largura do ELF (32 ou 64 bits) — um binário aarch64 é
 * ELF64, mas o teste não afirma isso, ele lê.
 */
function needed(arquivo) {
  const b = readFileSync(arquivo);
  if (b.length < 64 || b[0] !== 0x7f || b.subarray(1, 4).toString() !== "ELF") {
    throw new Error(`${arquivo}: não é ELF`);
  }
  const classe = b[4]; // 1 = 32 bits, 2 = 64 bits
  const le = b[5] === 1; // 1 = little-endian
  const r16 = (o) => (le ? b.readUInt16LE(o) : b.readUInt16BE(o));
  const r32 = (o) => (le ? b.readUInt32LE(o) : b.readUInt32BE(o));
  const r64 = (o) => (le ? b.readBigUInt64LE(o) : b.readBigUInt64BE(o));
  const rword = (o) => (classe === 2 ? Number(r64(o)) : r32(o));

  const shoff = classe === 2 ? Number(r64(0x28)) : r32(0x20);
  const shentsize = r16(classe === 2 ? 0x3a : 0x2e);
  const shnum = r16(classe === 2 ? 0x3c : 0x30);

  const secoes = [];
  for (let i = 0; i < shnum; i++) {
    const o = shoff + i * shentsize;
    secoes.push({
      tipo: r32(o + 4),
      offset: rword(o + (classe === 2 ? 0x18 : 0x10)),
      tamanho: rword(o + (classe === 2 ? 0x20 : 0x14)),
      link: r32(o + (classe === 2 ? 0x28 : 0x18)),
    });
  }

  const SHT_DYNAMIC = 6;
  const DT_NULL = 0;
  const DT_NEEDED = 1;
  const passo = classe === 2 ? 16 : 8;

  const nomes = [];
  for (const s of secoes.filter((s) => s.tipo === SHT_DYNAMIC)) {
    const str = secoes[s.link];
    for (let o = s.offset; o + passo <= s.offset + s.tamanho; o += passo) {
      const tag = rword(o);
      if (tag === DT_NULL) break;
      if (tag !== DT_NEEDED) continue;
      const desloc = rword(o + (classe === 2 ? 8 : 4));
      const ini = str.offset + desloc;
      let fim = ini;
      while (b[fim] !== 0) fim++;
      nomes.push(b.subarray(ini, fim).toString());
    }
  }
  return nomes;
}

test("as três interfaces que desenham texto linkam libSDL2_ttf", () => {
  for (const rel of COM_TEXTO) {
    const arquivo = path.join(raiz, rel);
    assert.ok(existsSync(arquivo), `sumiu o binário ${rel}`);
    const libs = needed(arquivo);
    assert.ok(
      libs.some((l) => l.startsWith("libSDL2_ttf")),
      `${rel} não linka libSDL2_ttf — é um binário MUDO (features do build: ` +
        `sem \`texto\`). As dependências dele são: ${libs.join(", ")}`,
    );
  }
});

test("os launchers linkam libSDL2_image para desenhar as capas", () => {
  // Sem `SDL2_image`, o launcher cai na arte gerada e nenhum `capa.png`
  // aparece no carrossel nem nos ícones. A dependência é de link, como o TTF:
  // um build `--no-default-features` que sobrescrevesse o `bin/` passaria
  // sem aviso e o aparelho só mostraria os cartões coloridos de antes.
  const COM_CAPA = [
    "app/device/launcher/bin/giochi-launcher",
    "app/device/launcher-star-dust/bin/giochi-launcher-star-dust",
  ];
  for (const rel of COM_CAPA) {
    const arquivo = path.join(raiz, rel);
    assert.ok(existsSync(arquivo), `sumiu o binário ${rel}`);
    const libs = needed(arquivo);
    assert.ok(
      libs.some((l) => l.startsWith("libSDL2_image")),
      `${rel} não linka libSDL2_image — as capas não serão desenhadas ` +
        `(features do build: sem \`imagem\`). As dependências dele são: ${libs.join(", ")}`,
    );
  }
});

test("o leitor de ELF funciona — um binário sem texto é reconhecido como tal", () => {
  // A conferência que importa: o teste acima só vale se `needed` **souber**
  // dizer "não tem". Este é o binário mudo que estava no repositório até
  // 03/12/2026 (mesmo tamanho e mesmas NEEDED), montado aqui como ELF64
  // mínimo: cabeçalho + `.dynamic` com uma `DT_NEEDED` para libSDL2.
  const lib = Buffer.from("libSDL2-2.0.so.0\0", "utf8");
  const dynstrOff = 0x100;
  const dynamicOff = 0x200;
  const shoff = 0x300;
  const b = Buffer.alloc(shoff + 3 * 64);

  // cabeçalho: ELF64, little-endian, ET_DYN
  b.write("\x7fELF", 0, "latin1");
  b[4] = 2;
  b[5] = 1;
  b.writeUInt16LE(3, 0x10);
  b.writeBigUInt64LE(BigInt(shoff), 0x28); // e_shoff
  b.writeUInt16LE(64, 0x3a); // e_shentsize
  b.writeUInt16LE(3, 0x3c); // e_shnum

  lib.copy(b, dynstrOff);
  // .dynamic: DT_NEEDED(1) → 0, DT_NULL
  b.writeBigUInt64LE(1n, dynamicOff);
  b.writeBigUInt64LE(0n, dynamicOff + 8);
  b.writeBigUInt64LE(0n, dynamicOff + 16);
  b.writeBigUInt64LE(0n, dynamicOff + 24);

  const secao = (i, tipo, offset, tamanho, link) => {
    const o = shoff + i * 64;
    b.writeUInt32LE(tipo, o + 4);
    b.writeBigUInt64LE(BigInt(offset), o + 0x18);
    b.writeBigUInt64LE(BigInt(tamanho), o + 0x20);
    b.writeUInt32LE(link, o + 0x28);
  };
  secao(0, 0, 0, 0, 0);
  secao(1, 6, dynamicOff, 32, 2); // SHT_DYNAMIC → .dynstr
  secao(2, 3, dynstrOff, lib.length, 0); // SHT_STRTAB

  const tmp = path.join(raiz, "tests", ".elf-mudo-fixture");
  writeFileSync(tmp, b);
  try {
    const libs = needed(tmp);
    assert.deepEqual(libs, ["libSDL2-2.0.so.0"]);
    assert.ok(
      !libs.some((l) => l.startsWith("libSDL2_ttf")),
      "o leitor inventou uma dependência que o arquivo não declara",
    );
  } finally {
    unlinkSync(tmp);
  }
});
