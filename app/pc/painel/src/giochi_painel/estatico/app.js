// Front do painel. Sem framework e sem build: uma página, três requisições.
//
// A regra que segue: **nada de estado inventado**. Todo o texto vem do servidor,
// que por sua vez chama o forge e o store. Se a página mostrasse um veredito
// calculado no JS, existiria uma segunda regra de compatibilidade — e ela
// envelheceria diferente da primeira.

const $ = (id) => document.getElementById(id);

function status(texto, classe = "") {
  const el = $("status");
  el.textContent = texto;
  el.className = classe;
}

async function api(caminho, opcoes) {
  const resp = await fetch(caminho, opcoes);
  const dados = await resp.json().catch(() => ({ erro: "resposta não é JSON" }));
  if (!resp.ok) throw new Error(dados.erro || `HTTP ${resp.status}`);
  return dados;
}

function escapar(texto) {
  return String(texto).replace(/[&<>"']/g, (c) => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;",
  })[c]);
}

// ── aparelhos ─────────────────────────────────────────────
async function carregarAparelhos() {
  try {
    const { aparelhos } = await api("/api/aparelhos");
    const sel = $("aparelho");
    sel.innerHTML = aparelhos
      .map((a) => {
        const godot =
          a.godot_runtime === false ? "sem Godot" :
          a.godot_runtime === true ? "com Godot" : "Godot não medido";
        return `<option value="${escapar(a.id)}">${escapar(a.id)} — ${escapar(a.soc)}, ${a.ram_mb} MB, ${escapar(a.display)} (${escapar(godot)})</option>`;
      })
      .join("");
    status("pronto");
  } catch (e) {
    status(`erro: ${e.message}`, "erro-min");
  }
}

// ── classificar ───────────────────────────────────────────
async function classificar() {
  const projeto = $("projeto").value.trim();
  if (!projeto) return status("informe a pasta do app", "erro-min");

  $("btn-classificar").disabled = true;
  status("classificando…");
  try {
    const r = await api("/api/classificar", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ projeto, aparelho: $("aparelho").value }),
    });

    const classe = r.codigo === 0 ? "ok" : r.codigo === 1 ? "parcial" : "erro";
    const problemas = r.problemas.length
      ? `<ul class="problemas">${r.problemas
          .map((p) => `<li><code>${escapar(p.requisito)}</code> — ${escapar(p.detalhe)}</li>`)
          .join("")}</ul>`
      : "";
    const avisos = r.avisos.length
      ? `<ul class="problemas">${r.avisos.map((a) => `<li>aviso: ${escapar(a)}</li>`).join("")}</ul>`
      : "";

    $("veredito").innerHTML = `
      <div class="veredito ${classe}">
        <strong>${escapar(r.veredito)}</strong> em ${escapar(r.aparelho)}
        <div class="dica" style="margin:6px 0 0">requisitos de ${escapar(r.origem)} · ${escapar(r.projeto)}</div>
        ${problemas}${avisos}
      </div>`;
    status("classificado");
  } catch (e) {
    $("veredito").innerHTML = `<div class="veredito erro"><strong>erro</strong><div class="dica" style="margin:6px 0 0">${escapar(e.message)}</div></div>`;
    status("erro", "erro-min");
  } finally {
    $("btn-classificar").disabled = false;
  }
}

// ── empacotar ─────────────────────────────────────────────
async function empacotar() {
  const projeto = $("projeto").value.trim();
  const saida = $("saida").value.trim() || "dist/pacotes";
  if (!projeto) return status("informe a pasta do app", "erro-min");

  $("btn-empacotar").disabled = true;
  status("empacotando…");
  try {
    const r = await api("/api/empacotar", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ projeto, saida, chave: $("chave").value.trim() }),
    });
    $("pacote").innerHTML = `
      <div class="veredito ok">
        <strong>pacote gerado</strong>
        <div class="dica" style="margin:6px 0 0">
          ${escapar(r.arquivo)} · ${r.bytes} bytes · ${r.assinado ? "assinado" : "sem assinatura"}
        </div>
        <div class="mono" style="margin-top:6px;word-break:break-all;color:var(--texto2);font-family:ui-monospace,monospace;font-size:11.5px">${escapar(r.sha256)}</div>
      </div>`;
    status("empacotado");
  } catch (e) {
    $("pacote").innerHTML = `<div class="veredito erro"><strong>erro</strong><div class="dica" style="margin:6px 0 0">${escapar(e.message)}</div></div>`;
    status("erro", "erro-min");
  } finally {
    $("btn-empacotar").disabled = false;
  }
}

// ── catálogo ──────────────────────────────────────────────

// `origem` é o que separa um pacote da loja de um arquivo copiado à mão.
// Pacote sem `.sig` não tem como ser verificado no aparelho, e mostrar os dois
// com o mesmo selo é a mentira que a issue #2 pediu para fechar. Fica na
// interface e não só no `--json` porque é aqui que alguém decide instalar.
function rotuloOrigem(p) {
  if (p.origem === "loja") return "loja (assinado)";
  return "SIDELOAD (sem .sig)";
}

async function listarPacotes() {
  const origem = $("origem").value.trim();
  if (!origem) return status("informe a pasta com .giochi", "erro-min");

  $("btn-pacotes").disabled = true;
  status("lendo…");
  try {
    const r = await api(`/api/pacotes?origem=${encodeURIComponent(origem)}`);
    if (!r.pacotes.length) {
      $("lista").innerHTML = `<p class="vazio">nenhum .giochi em ${escapar(r.pasta)}</p>`;
    } else {
      const linhas = r.pacotes
        .map((p) => `
          <tr>
            <td>${escapar(p.titulo)}</td>
            <td>${escapar(p.versao)}</td>
            <td>${escapar(p.runtime)}</td>
            <td class="${p.origem === "loja" ? "ok-min" : "aviso-min"}">${escapar(rotuloOrigem(p))}</td>
            <td class="${p.ok ? "ok-min" : "erro-min"}">${p.ok ? "ok" : escapar(p.motivo || "recusado")}</td>
            <td class="mono">${escapar(p.sha256.slice(0, 12))}…</td>
            <td class="acoes">
              <button class="mini" data-ficha="${escapar(p.arquivo)}">Ficha</button>
              ${p.ok
                ? `<button class="mini" data-enviar="${escapar(p.arquivo)}"
                     data-origem="${escapar(p.origem)}">Enviar</button>`
                : ""}
            </td>
          </tr>`)
        .join("");
      $("lista").innerHTML = `
        <table>
          <thead><tr><th>app</th><th>versão</th><th>runtime</th><th>origem</th><th>estado</th><th>sha256</th><th></th></tr></thead>
          <tbody>${linhas}</tbody>
        </table>
        <div id="envio" class="saida"></div>`;
      // Os botões nascem com o HTML: delegação no container evita religar o
      // listener a cada "Listar", que era o caminho para um handler duplicado.
      $("lista").querySelectorAll("[data-enviar]").forEach((botao) => {
        botao.addEventListener("click", () =>
          enviar(r.pasta, botao.dataset.enviar, botao, botao.dataset.origem));
      });
      $("lista").querySelectorAll("[data-ficha]").forEach((botao) => {
        botao.addEventListener("click", () => mostrarFicha(r.pasta, botao.dataset.ficha, botao));
      });
    }
    status(`${r.pacotes.length} pacote(s)`);
  } catch (e) {
    $("lista").innerHTML = `<p class="erro-min">${escapar(e.message)}</p>`;
    status("erro", "erro-min");
  } finally {
    $("btn-pacotes").disabled = false;
  }
}

// ── ficha ─────────────────────────────────────────────────
//
// O que a ficha mostra e a lista não: os **membros do tar na ordem do
// contrato** e o manifesto inteiro. É a resposta para "o que exatamente vou
// instalar" sem abrir o pacote à mão — e a ordem é contrato (`docs/pacote.md`).
async function mostrarFicha(pasta, arquivo, botao) {
  const caminho = `${pasta.replace(/\/+$/, "")}/${arquivo}`;
  botao.disabled = true;
  status("lendo a ficha…");
  try {
    const f = await api(`/api/ficha?pacote=${encodeURIComponent(caminho)}`);
    const linhas = f.membros
      .map((m, i) => `<li><span class="dica">${String(i + 1).padStart(2, "0")}</span> ${escapar(m)}</li>`)
      .join("");
    $("envio").innerHTML = `
      <div class="veredito ${f.ok ? "ok" : "erro"}">
        <strong>${escapar(f.titulo)}</strong> ${escapar(f.metadata.version || "")}
        <div class="dica" style="margin:6px 0 0">
          ${escapar(f.origem)}${f.assinado ? " · assinado" : " · sem .sig"} ·
          ${escapar(f.metadata.arch || "?")} · ${escapar(f.metadata.runtime || "?")} ·
          ${escapar(f.metadata.license || "sem licença")}
        </div>
        ${f.ok ? "" : `<div class="dica erro-min" style="margin-top:6px">${escapar(f.motivo)}</div>`}
        <div class="mono" style="margin-top:8px;word-break:break-all;font-family:ui-monospace,monospace;font-size:11.5px;color:var(--texto2)">
          sha256 ${escapar(f.sha256)}
        </div>
        <details style="margin-top:10px">
          <summary>${f.membros.length} membro(s), na ordem do contrato</summary>
          <ol class="membros">${linhas}</ol>
        </details>
        <details style="margin-top:6px">
          <summary>metadata.json</summary>
          <pre class="saida-comando">${escapar(JSON.stringify(f.metadata, null, 2))}</pre>
        </details>
      </div>`;
    status("ficha carregada");
  } catch (e) {
    $("envio").innerHTML = `<div class="veredito erro"><strong>erro</strong>
      <div class="dica" style="margin:6px 0 0">${escapar(e.message)}</div></div>`;
    status("erro", "erro-min");
  } finally {
    botao.disabled = false;
  }
}

// ── enviar ────────────────────────────────────────────────
//
// `pasta` vem da própria resposta de `/api/pacotes`: o servidor validou que ela
// existe e leu os pacotes de lá. Recalcular o caminho aqui criaria uma segunda
// regra de onde os `.giochi` moram.
async function enviar(pasta, arquivo, botao, origem) {
  const destino = $("envio");
  const modo = $("modo").value;
  const host = $("host").value.trim();
  const caminho = `${pasta.replace(/\/+$/, "")}/${arquivo}`;

  // Pacote importado do itch.io sai **sem** `.sig` (é conteúdo de terceiro) e o
  // console recusa por padrão. A pergunta é o consentimento: a estrutura será
  // conferida, a procedência não. `origem` vem da listagem — o servidor já
  // decidiu se o pacote é da loja ou sideload, e repetir a conta aqui criaria
  // uma segunda regra para a mesma pergunta.
  let aceitar = false;
  if (origem !== "loja") {
    aceitar = confirm(
      `${arquivo} não tem assinatura (conteúdo de terceiro).\n\n` +
      "Instalar assim mesmo? A estrutura do pacote será conferida; a procedência não."
    );
    if (!aceitar) return status("envio cancelado", "erro-min");
  }

  botao.disabled = true;
  status(modo === "ssh" ? "enviando por SSH…" : "copiando para o cartão…");
  try {
    const r = await api("/api/enviar", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ pacote: caminho, modo, host, aceitar_sideload: aceitar }),
    });
    const classe = r.ok ? "ok" : "erro";
    const detalhe = r.modo === "ssh"
      ? `<div class="dica" style="margin:6px 0 0">código ${r.codigo}</div>
         <pre class="mono saida-comando">${escapar(r.saida || r.erro || "(sem saída)")}</pre>`
      : `<div class="dica" style="margin:6px 0 0">${escapar(r.detalhe || "")}</div>`;
    destino.innerHTML = `
      <div class="veredito ${classe}">
        <strong>${r.ok ? "enviado" : "não enviado"}</strong> — ${escapar(r.modo)}
        ${detalhe}
      </div>`;
    status(r.ok ? "enviado" : "erro no envio", r.ok ? "" : "erro-min");
  } catch (e) {
    destino.innerHTML = `<div class="veredito erro"><strong>erro</strong>
      <div class="dica" style="margin:6px 0 0">${escapar(e.message)}</div></div>`;
    status("erro", "erro-min");
  } finally {
    botao.disabled = false;
  }
}

// ── destinos ──────────────────────────────────────────────
async function procurarDestinos() {
  $("btn-destinos").disabled = true;
  status("procurando o console…");
  try {
    const r = await api("/api/destinos");
    if (!r.destinos.length) {
      $("destinos").innerHTML = `<p class="vazio">nenhum console visível.
        Coloque o cartão no leitor, ou ligue o aparelho com o cabo USB de dados.</p>`;
    } else {
      $("destinos").innerHTML = `
        <table>
          <thead><tr><th>tipo</th><th>caminho</th><th>livre</th></tr></thead>
          <tbody>${r.destinos
            .map((d) => `<tr><td>${escapar(d.tipo)}</td><td class="mono">${escapar(d.caminho)}</td>` +
                        `<td class="mono">${escapar(d.livre || "—")}</td></tr>`)
            .join("")}</tbody>
        </table>
        <p class="dica">o livre é o da <strong>partição de dados</strong> (<code>/user</code>),
        não o do sistema: são devices diferentes e instalar consome a p3</p>`;
    }
    status(`${r.destinos.length} destino(s)`);
  } catch (e) {
    $("destinos").innerHTML = `<p class="erro-min">${escapar(e.message)}</p>`;
    status("erro", "erro-min");
  } finally {
    $("btn-destinos").disabled = false;
  }
}

// ── itch.io ───────────────────────────────────────────────
//
// A lista mostra também o que **não** dá para importar, com o nome do jogo.
// Omitir esses é o caminho mais curto para a pergunta "por que este jogo não
// aparece?" — e a resposta seria uma varredura pelo código.
async function lerItch() {
  const chave = $("itch-chave").value;
  if (!chave.trim()) return status("informe a API key do itch.io", "erro-min");

  $("btn-itch").disabled = true;
  status("lendo a biblioteca do itch.io…");
  try {
    const r = await api("/api/itch/biblioteca", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ api_key: chave, buscar_uploads: true }),
    });
    const ok = r.importaveis
      .map((j) => `<li><strong>${escapar(j.titulo)}</strong>
        <span class="dica">— ${j.uploads.length} arquivo(s)</span>
        ${j.uploads.map((u) => `
          <button class="mini" data-itch="${u.id}"
                  data-titulo="${escapar(j.titulo)}"
                  data-arquivo="${escapar(u.arquivo)}"
                  title="arquitetura inferida do nome: ${escapar(u.arquitetura || "desconhecida")}">Importar ${escapar(u.arquivo)}${u.arquitetura && u.arquitetura !== "desconhecida" ? ` · ${escapar(u.arquitetura)}` : ""}</button>`).join(" ")}
      </li>`)
      .join("");
    // `(lista || []).map(...)`: sem os parênteses o `.map` gruda no `[]` e o
    // painel imprime `[object Object]`. Já aconteceu nesta linha.
    const sem = (r.sem_build_linux || r.sem_build_arm64 || [])
      .map((j) => `<li class="dica">${escapar(j.titulo)}</li>`)
      .join("");

    $("itch-lista").innerHTML = `
      <div class="veredito ok">
        <strong>${r.importaveis.length}</strong> de ${r.total} jogo(s) com build
        para Linux${r.truncada ? " (lista truncada pelo limite de páginas)" : ""}
        <div class="dica">a API do itch.io não informa arquitetura; o rótulo ao
        lado do arquivo é <em>pista</em> tirada do nome — confira antes de mandar
        para o console</div>
        ${ok ? `<ul class="problemas">${ok}</ul>` : ""}
      </div>
      ${sem ? `<details style="margin-top:8px"><summary>
        ${sem.length} sem build Linux — não abrem no console</summary>
        <ul class="problemas">${sem}</ul></details>` : ""}`;
    $("itch-lista").querySelectorAll("[data-itch]").forEach((botao) => {
      botao.addEventListener("click", () => importar(botao));
    });
    status(`${r.importaveis.length} importável(is)`);
  } catch (e) {
    $("itch-lista").innerHTML = `<div class="veredito erro"><strong>erro</strong>
      <div class="dica" style="margin:6px 0 0">${escapar(e.message)}</div></div>`;
    status("erro", "erro-min");
  } finally {
    $("btn-itch").disabled = false;
  }
}

// ── coleções do itch.io ───────────────────────────────────
//
// A descoberta passa por **coleção**, não por "biblioteca": a API do itch.io não
// enumera compras, e `/my-games` só devolve o que a conta publica. Numa coleção
// vem `scanned_platforms`, que é o itch.io dizendo o que escaneou nos binários —
// `linux-arm64` ali é fato, não pista de nome de arquivo.
async function lerColecoes() {
  const chave = $("itch-chave").value;
  if (!chave.trim()) return status("informe a API key do itch.io", "erro-min");

  const botao = $("btn-itch-colecoes");
  botao.disabled = true;
  status("lendo as coleções do itch.io…");
  try {
    const r = await api("/api/itch/colecoes", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ api_key: chave, so_arm64: true }),
    });

    if (!r.colecoes.length) {
      $("itch-lista").innerHTML = `<div class="veredito erro">
        <strong>nenhuma coleção</strong>
        <div class="dica" style="margin:6px 0 0">A conta não tem coleção pública.
        Crie uma em itch.io e adicione os jogos que quer no console — é a única
        lista que a API expõe (compra não é listável).</div></div>`;
      return status("sem coleções", "erro-min");
    }

    const blocos = r.colecoes.map((c) => {
      const jogos = c.jogos.map((j) => {
        const botoes = j.uploads.length
          ? j.uploads.map((u) => `<button class="mini" data-itch="${u.id}"
                  data-titulo="${escapar(j.titulo)}"
                  title="arquitetura pelo nome: ${escapar(u.arquitetura || "desconhecida")}; o veredito é o ELF lido no download">importar ${escapar(u.arquivo)}</button>`).join(" ")
          : `<span class="dica">sem upload Linux listado — baixe pela página do jogo</span>`;
        return `<li><strong>${escapar(j.titulo)}</strong>
          <span class="dica">— ${escapar(j.plataformas.join(", "))}</span>
          <div style="margin-top:4px">${botoes}</div></li>`;
      }).join("");
      const resto = [
        ...c.sem_arm64.map((j) => `<li class="dica">${escapar(j.titulo)} — sem build ARM64</li>`),
        ...c.nao_varridos.map((j) => `<li class="dica">${escapar(j.titulo)} — o itch.io não escaneou (não é "sem ARM64")</li>`),
      ].join("");
      return `<div class="veredito ok">
        <strong>${escapar(c.titulo)}</strong>
        <span class="dica">— ${c.jogos.length} com ARM64 de ${c.total}</span>
        ${jogos ? `<ul class="problemas">${jogos}</ul>` : '<div class="dica">nenhum jogo com build ARM64 de Linux</div>'}
        ${resto ? `<details style="margin-top:6px"><summary class="dica">o resto da coleção</summary><ul class="problemas">${resto}</ul></details>` : ""}
      </div>`;
    }).join("");

    $("itch-lista").innerHTML = `<div class="veredito ok">
      <strong>${r.total_arm64}</strong> jogo(s) com build ARM64 em ${r.colecoes.length} coleção(ões)
      <div class="dica">o rótulo do botão vem do nome do arquivo; quem decide é o
      ELF lido no download — binário que não for aarch64 é recusado antes de
      virar cartão</div></div>${blocos}`;
    $("itch-lista").querySelectorAll("[data-itch]").forEach((b) => {
      b.addEventListener("click", () => importar(b));
    });
    status(`${r.total_arm64} jogo(s) ARM64`);
  } catch (e) {
    $("itch-lista").innerHTML = `<div class="veredito erro"><strong>erro</strong>
      <div class="dica" style="margin:6px 0 0">${escapar(e.message)}</div></div>`;
    status("erro", "erro-min");
  } finally {
    botao.disabled = false;
  }
}

// ── importar do itch.io ───────────────────────────────────
//
// O pacote sai **sem `.sig`**: conteúdo de terceiro não levou a chave da
// Giochi, e exibir "assinado" aqui seria a mentira que o selo existe para
// evitar. A tela diz a procedência e deixa o `.giochi` na pasta escolhida.
async function importar(botao) {
  const uploadId = Number(botao.dataset.itch);
  const titulo = botao.dataset.titulo;
  const saida = prompt("Pasta de saída do .giochi:", "dist/pacotes");
  if (saida === null) return; // cancelou

  botao.disabled = true;
  status(`importando ${titulo}…`);
  try {
    const r = await api("/api/itch/importar", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        upload_id: uploadId,
        api_key: $("itch-chave").value,
        saida,
        titulo,
      }),
    });
    $("itch-lista").insertAdjacentHTML("beforeend", `
      <div class="veredito ok">
        <strong>${escapar(r.slug)}</strong> importado
        <div class="dica" style="margin:6px 0 0">
          ${escapar(r.arquivo)} · ${r.bytes} bytes · procedência ${escapar(r.procedencia)}
          · <strong>sem assinatura</strong> (aparece como sideload)
        </div>
        <div class="mono" style="margin-top:6px;word-break:break-all;font-family:ui-monospace,monospace;font-size:11.5px;color:var(--texto2)">
          sha256 ${escapar(r.sha256)}
        </div>
        <div class="dica" style="margin-top:6px">
          entrypoint <code>${escapar(r.entrypoint)}</code> — para instalar, use a
          lista de pacotes acima apontando para a pasta de saída.
        </div>
      </div>`);
    status("importado");
  } catch (e) {
    $("itch-lista").insertAdjacentHTML("beforeend", `
      <div class="veredito erro"><strong>não importado</strong>
        <div class="dica" style="margin:6px 0 0">${escapar(e.message)}</div></div>`);
    status("erro", "erro-min");
  } finally {
    botao.disabled = false;
  }
}

// ── ligação ───────────────────────────────────────────────
$("btn-classificar").addEventListener("click", classificar);
$("btn-empacotar").addEventListener("click", empacotar);
$("btn-pacotes").addEventListener("click", listarPacotes);
$("btn-destinos").addEventListener("click", procurarDestinos);
$("btn-itch").addEventListener("click", lerItch);
$("btn-itch-colecoes").addEventListener("click", lerColecoes);
// Enter no campo do projeto classifica: é o uso mais frequente.
$("projeto").addEventListener("keydown", (e) => {
  if (e.key === "Enter") classificar();
});
$("origem").addEventListener("keydown", (e) => {
  if (e.key === "Enter") listarPacotes();
});

carregarAparelhos();
