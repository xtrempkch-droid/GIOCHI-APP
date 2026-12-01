// Desenho da lista do itch.io — **puro**, para poder ser testado sem navegador.
//
// ## Por que este arquivo existe
//
// A lista de coleções tem uma regra de layout que já falhou uma vez: o nome do
// arquivo era o rótulo do botão, e um `.tar.gz` de 40 caracteres empurrava o
// cartão para fora da janela. O defeito só aparecia **depois** de uma chamada
// de rede com a chave do usuário — ou seja, nunca num teste.
//
// Aqui a decisão é uma função de dados → HTML: sem `fetch`, sem DOM, sem `$`.
// O teste roda em `node:vm` com a resposta **real** gravada da API, e confere o
// que importa: um `<li class="jogo">` por jogo, o nome como dado (não rótulo),
// e o botão curto.
(function (raiz) {
  "use strict";

  function escapar(texto) {
    return String(texto).replace(/[&<>"']/g, (c) => ({
      "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;",
    })[c]);
  }

  // `arquitetura` é pista pelo nome. Quem decide é o ELF baixado — a tela diz
  // isso onde mostra o dado, não só na documentação.
  function rotuloArquitetura(arq) {
    return arq && arq !== "desconhecida" ? arq : "arquitetura pelo ELF";
  }

  function htmlUploads(uploads) {
    if (!uploads || !uploads.length) {
      return '<li><span class="dica">sem upload Linux listado — baixe pela página do jogo</span></li>';
    }
    return uploads.map((u) => `<li>
        <code class="arquivo" title="${escapar(u.arquivo)}">${escapar(u.arquivo)}</code>
        <span class="dica">${escapar(rotuloArquitetura(u.arquitetura))}</span>
        <button class="mini" data-itch="${escapar(u.id)}"
                title="a arquitetura é conferida no ELF baixado, não no nome">importar</button>
      </li>`).join("");
  }

  function htmlJogo(j) {
    return `<li class="jogo">
      <div class="jogo-titulo"><strong>${escapar(j.titulo)}</strong></div>
      <div class="dica">${escapar((j.plataformas || []).join(", "))}</div>
      <ul class="uploads">${htmlUploads(j.uploads)}</ul>
    </li>`;
  }

  function htmlColecao(c) {
    const jogos = (c.jogos || []).map(htmlJogo).join("");
    const resto = [
      ...(c.sem_arm64 || []).map((j) => `<li class="dica">${escapar(j.titulo)} — sem build ARM64</li>`),
      ...(c.nao_varridos || []).map(
        (j) => `<li class="dica">${escapar(j.titulo)} — o itch.io não escaneou (não é "sem ARM64")</li>`,
      ),
    ].join("");
    const quantos = (c.sem_arm64 || []).length + (c.nao_varridos || []).length;
    return `<div class="veredito ok">
      <strong>${escapar(c.titulo)}</strong>
      <span class="dica">— ${(c.jogos || []).length} com ARM64 de ${escapar(c.total)}</span>
      ${jogos ? `<ul class="jogos">${jogos}</ul>` : '<div class="dica">nenhum jogo com build ARM64 de Linux</div>'}
      ${resto ? `<details class="resto"><summary class="dica">o resto da coleção (${quantos})</summary><ul class="problemas">${resto}</ul></details>` : ""}
    </div>`;
  }

  /** A resposta de `/api/itch/colecoes` inteira → o HTML da seção. */
  function htmlColecoes(r) {
    const colecoes = r.colecoes || [];
    const blocos = colecoes.map(htmlColecao).join("");
    return `<div class="veredito ok">
      <strong>${escapar(r.total_arm64 || 0)}</strong> jogo(s) com build ARM64 em ${colecoes.length} coleção(ões)
      <div class="dica">a arquitetura mostrada aqui vem do nome do arquivo. Quem
      decide é o <strong>ELF baixado</strong>: binário que não for aarch64 é
      recusado antes de virar cartão</div></div>${blocos}`;
  }

  raiz.giochiItch = { escapar, htmlColecoes, htmlJogo, htmlColecao };
})(typeof globalThis !== "undefined" ? globalThis : this);
