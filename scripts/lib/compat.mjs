// Wrapper `giochi-compat` para pacotes `.giochi` aarch64 cujo entrypoint é um
// ELF.
//
// ## O problema
//
// Um jogo arm64 feito para desktop (Godot 3, build de itch.io, Xorg) pede
// X11/Wayland no `DT_NEEDED`, e o aparelho só tem KMSDRM: no console ele morre
// com `cannot open display` ou `libGL.so.1: cannot open shared object file`.
// O Giochi System entrega `/usr/bin/giochi-compat` em toda imagem; é ele que
// lê o `DT_NEEDED` e decide (X11/Wayland → `cage` + Xwayland; `libSDL2`,
// nativo ou script → executa direto no KMSDRM).
//
// O empacotador insere `bin/iniciar.sh` no pacote e aponta o `entrypoint` do
// `metadata.json` **do pacote** para ele. O `metadata.json` do repositório
// continua apontando o binário real — é ele que o validador e o `--lancar` do
// PC leem, e o script só existe dentro do `.giochi`.
//
// ## Por que a decisão fica no aparelho
//
// Quem sabe se o ELF pede X11 é o `giochi-elf-needs` do console, e ele é a
// única implementação dessa regra. Ler o `DT_NEEDED` aqui criaria a segunda,
// que envelhece diferente (§13 do AGENTS). O empacotador só decide *se há um
// ELF a embrulhar*; que caminho o wrapper toma é do aparelho.
//
// ## O que o launcher faz com isso
//
// Nada muda: ele executa `dir/entrypoint` com `current_dir(dir)` e o
// `Command::new` honra o `#!` do script — é o mesmo caminho de qualquer app
// com entrypoint de shell. `entrypoint` continua casando `^bin/`, então
// `metadata.schema.json` não muda.

/** Wrapper do sistema que escolhe KMSDRM ou cage/Xwayland pelo `DT_NEEDED`. */
export const COMPAT_BIN = "/usr/bin/giochi-compat";

/**
 * Nome do script inserido no pacote.
 *
 * Fixo de propósito: `bin/iniciar.sh` é o que a documentação e o pedido
 * (`GIOCHI-APP#15`) citam. Se o app já trouxer um arquivo com esse nome o
 * empacotador **recusa** em vez de sobrescrever — e diz o que renomear.
 */
export const NOME_WRAPPER = "bin/iniciar.sh";

/** O conteúdo começa com o cabeçalho ELF? (só os 4 primeiros bytes importam) */
export function ehElf(conteudo) {
  return (
    conteudo != null &&
    conteudo.length >= 4 &&
    conteudo[0] === 0x7f &&
    conteudo[1] === 0x45 &&
    conteudo[2] === 0x4c &&
    conteudo[3] === 0x46
  );
}

/**
 * Escapa um literal para dentro de aspas duplas do `sh`.
 *
 * O nome do binário vem do `metadata.json`, e um `$` ou `` ` `` dentro de
 * aspas duplas seria expandido pelo shell. Nome comum não passa por aqui
 * mudando nada; o caminho estranho deixa de virar comando.
 */
function escaparDuplo(texto) {
  return texto.replace(/(["$`\\])/g, "\\$1");
}

/** O conteúdo de `bin/iniciar.sh` para um entrypoint `bin/<algo>`. */
export function scriptCompat(entrypoint) {
  const alvo = entrypoint.startsWith("bin/") ? entrypoint.slice("bin/".length) : entrypoint;
  return `#!/bin/sh\nexec ${COMPAT_BIN} -- "$(dirname "$0")/${escaparDuplo(alvo)}" "$@"\n`;
}

/**
 * Decide se o pacote leva o wrapper e devolve `metadata`, `metadataJson` e
 * `arquivos` prontos para `validarPacote`/`ordenarMembros`.
 *
 * Aplica quando `arch === "aarch64"` e o entrypoint é um ELF — o pedido
 * (`GIOCHI-APP#15`) vale para jogos e apps de qualquer runtime cujo entrypoint
 * seja binário; script de shell já é executável e não precisa de wrapper.
 *
 * Quando não se aplica, devolve os mesmos objetos e o `metadataJson`
 * **original byte a byte**: o `tar` do pacote não pode mudar por causa de um
 * caminho que não foi usado (reprodutibilidade, §10 do AGENTS).
 */
export function aplicarCompat({ metadata, metadataJson, arquivos }) {
  const entrypoint = metadata?.entrypoint;
  if (metadata?.arch !== "aarch64" || typeof entrypoint !== "string") {
    return { metadata, metadataJson, arquivos, wrapper: null };
  }

  const alvo = arquivos.find((a) => a.caminho === entrypoint);
  if (!alvo || !ehElf(alvo.conteudo)) {
    return { metadata, metadataJson, arquivos, wrapper: null };
  }

  const colide = arquivos.some(
    (a) => a.caminho === NOME_WRAPPER || a.caminho.startsWith(`${NOME_WRAPPER}/`),
  );
  if (colide) {
    throw new Error(
      `${NOME_WRAPPER} já existe em bin/ — renomeie-o para o empacotador ` +
        "poder inserir o wrapper giochi-compat",
    );
  }

  const conteudo = Buffer.from(scriptCompat(entrypoint), "utf8");
  const novoMetadata = { ...metadata, entrypoint: NOME_WRAPPER };
  return {
    metadata: novoMetadata,
    metadataJson: `${JSON.stringify(novoMetadata, null, 2)}\n`,
    arquivos: [...arquivos, { caminho: NOME_WRAPPER, conteudo, modo: 0o755 }],
    wrapper: NOME_WRAPPER,
  };
}
