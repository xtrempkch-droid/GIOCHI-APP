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

// Uma cópia só, em `itch-render.js`: duas cópias da mesma regra divergem, e a
// de lá é a que tem teste.
const escapar = giochiItch.escapar;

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

    // ## "Instalado" é diretório no console, não arquivo nesta pasta
    //
    // Medido em 01/12/2026: `supertuxkart.giochi` estava em `dist/pacotes`
    // desde o import, e a pergunta foi "o jogo não aparece no launcher". Ele
    // nunca tinha sido instalado — e a tela não tinha como mostrar a diferença
    // entre "está aqui" e "está no console".
    //
    // A conferência é uma consulta ao aparelho; se ele não responde, a coluna
    // diz "não conferido" em vez de "não instalado" — as duas coisas levam a
    // decisões diferentes.
    let noConsole = { slugs: [], total: 0, host: "", erro: "não conferido" };
    try {
      noConsole = await api("/api/instalados", { headers: cabecalhoSenha() });
    } catch (e) {
      noConsole = { slugs: [], total: 0, host: "", erro: e.message };
    }
    const instalado = (p) => noConsole.slugs.includes(p.id);
    const semConsole = !noConsole.host;
    const quantosLa = r.pacotes.filter(instalado).length;

    if (!r.pacotes.length) {
      $("lista").innerHTML = `<p class="vazio">nenhum .giochi em ${escapar(r.pasta)}</p>`;
    } else {
      const linhas = r.pacotes
        .map((p) => {
          const la = instalado(p);
          const selo = semConsole
            ? `<span class="dica" title="${escapar(noConsole.erro || "")}">não conferido</span>`
            : la
              ? `<span class="ok-min">instalado</span>`
              : `<span class="aviso-min">só arquivo</span>`;
          return `
          <tr>
            <td>${escapar(p.titulo)}</td>
            <td>${escapar(p.versao)}</td>
            <td>${escapar(p.runtime)}</td>
            <td class="${p.origem === "loja" ? "ok-min" : "aviso-min"}">${escapar(rotuloOrigem(p))}</td>
            <td class="${p.ok ? "ok-min" : "erro-min"}">${p.ok ? "ok" : escapar(p.motivo || "recusado")}</td>
            <td>${selo}</td>
            <td class="acoes">
              <button class="mini" data-ficha="${escapar(p.arquivo)}">Ficha</button>
              ${p.ok
                ? `<button class="mini" data-enviar="${escapar(p.arquivo)}"
                     data-origem="${escapar(p.origem)}">${la ? "Reenviar" : "Enviar"}</button>`
                : ""}
            </td>
          </tr>`;
        })
        .join("");

      // A frase que faltava. Sem ela, "a pasta padrão é dist/pacotes" sugere
      // que o arquivo ali já está a caminho do launcher.
      const explicacao = semConsole
        ? `<p class="aviso-min" style="margin:10px 0 0">
             o console não respondeu (${escapar(noConsole.erro || "sem resposta")}), então
             não sei quais destes já estão instalados. Um <code>.giochi</code> aqui é
             <strong>arquivo</strong>: só vira cartão no launcher depois de
             <strong>Enviar</strong>.</p>`
        : `<p class="dica" style="margin:10px 0 0">
             ${r.pacotes.length} arquivo(s) na pasta · <strong>${quantosLa}</strong> já
             instalado(s) em <code>${escapar(noConsole.host)}</code>.
             Um <code>.giochi</code> nesta pasta é <strong>arquivo</strong>: o launcher
             lê <strong>diretórios</strong> em <code>/user/apps</code>, então só vira
             cartão depois de <strong>Enviar</strong> — “só arquivo” é isso.</p>`;

      $("lista").innerHTML = `
        <div class="tabela">
          <table>
            <thead><tr><th>app</th><th>versão</th><th>runtime</th><th>origem</th><th>estado</th><th>no console</th><th></th></tr></thead>
            <tbody>${linhas}</tbody>
          </table>
        </div>
        <div id="envio" class="saida"></div>
        ${explicacao}`;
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
async function enviar(pasta, arquivo, botao, origem, forcar = false) {
  const destino = $("envio");
  const modo = $("modo").value;
  const host = $("host").value.trim();
  const caminho = `${pasta.replace(/\/+$/, "")}/${arquivo}`;

  // Pacote importado do itch.io sai **sem** `.sig` (é conteúdo de terceiro) e o
  // console recusa por padrão. A pergunta é o consentimento: a estrutura será
  // conferida, a procedência não. `origem` vem da listagem — o servidor já
  // decidiu se o pacote é da loja ou sideload, e repetir a conta aqui criaria
  // uma segunda regra para a mesma pergunta.
  let aceitar = forcar;
  if (!forcar && origem !== "loja") {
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
      body: JSON.stringify({
        pacote: caminho, modo, host, aceitar_sideload: aceitar,
        senha: ($("senha").value || "").trim(),
      }),
    });
    const classe = r.ok ? "ok" : "erro";
    const detalhe = r.modo === "ssh"
      ? `<div class="dica" style="margin:6px 0 0">código ${r.codigo}</div>
         <pre class="mono saida-comando">${escapar(r.saida || r.erro || "(sem saída)")}</pre>`
      : `<div class="dica" style="margin:6px 0 0">${escapar(r.detalhe || "")}</div>`;
    // ## "não enviado" por causa da chave não é beco sem saída
    //
    // O caso mais comum medido em 01/12/2026: pacote assinado com a chave do
    // **PC** (é o que `empacotar.mjs` gera) chegando a um console que confere
    // com `/etc/giochi/loja-publica.pem`. A lista mostra `origem: loja` porque
    // o `.sig` existe; o console recusa porque a chave é outra.
    //
    // A saída não é esconder a recusa: é mostrar o fato e oferecer a decisão,
    // nomeando o que se perde. Quem instala assume que a procedência não foi
    // verificada.
    const falhouAssinatura = !r.ok && !forcar &&
      /assinatura|manifesto/i.test(`${r.saida || ""} ${r.erro || ""}`);
    const forcarBotao = falhouAssinatura
      ? `<div style="margin-top:8px">
           <button class="mini" id="forcar-envio">enviar assim mesmo</button>
           <span class="dica" style="margin-left:8px">a estrutura já foi conferida;
           a procedência (<em>quem</em> assinou) não será</span>
         </div>`
      : "";

    destino.innerHTML = `
      <div class="veredito ${classe}">
        <strong>${r.ok ? "enviado" : "não enviado"}</strong> — ${escapar(r.modo)}
        ${detalhe}
        ${forcarBotao}
      </div>`;
    if (falhouAssinatura) {
      $("forcar-envio").addEventListener("click", (ev) => {
        ev.preventDefault();
        enviar(pasta, arquivo, botao, origem, true);
      });
    }
    status(r.ok ? "enviado" : "erro no envio", r.ok ? "" : "erro-min");
  } catch (e) {
    destino.innerHTML = `<div class="veredito erro"><strong>erro</strong>
      <div class="dica" style="margin:6px 0 0">${escapar(e.message)}</div></div>`;
    status("erro", "erro-min");
  } finally {
    botao.disabled = false;
  }
}

// ── console conectado ─────────────────────────────────────
//
// A senha é do **console**, não do painel: ela só existe em memória enquanto a
// aba está aberta, e nunca é gravada. Serve para o primeiro contato depois de
// uma regravação, quando `/root/.ssh/authorized_keys` está vazio e o ssh por
// chave responde "Permission denied".
function cabecalhoSenha() {
  const senha = ($("senha").value || "").trim();
  return senha ? { "X-Giochi-Senha": senha } : {};
}
//
// ## Dois caminhos, e a tela antiga só conhecia um
//
// `/api/destinos` responde "onde eu copio arquivos": cartão montado ou MTP. Com
// o console ligado no cabo, ele aparece como **rede** (`usb0`, 10.55.0.2) e não
// como volume — então a tela dizia "nenhum console visível" com o aparelho
// respondendo a meio segundo de distância (medido em 01/12/2026).
//
// `/api/consoles` devolve os dois, mais o estado do cabo. O botão "usar" leva o
// endereço para o campo de envio: descobrir e digitar de novo era o passo em
// que o usuário errava o IP.
async function procurarConsoles() {
  const botao = $("btn-consoles");
  botao.disabled = true;
  status("procurando o console…");
  try {
    // A senha vai no cabeçalho: ela é credencial e não pode virar URL — que
    // fica em histórico, log de proxy e `Referer`.
    const r = await api("/api/consoles", { headers: cabecalhoSenha() });

    const ssh = r.consoles.map((c) => `
      <li class="console">
        <div class="console-nome">
          <strong>${escapar(c.device_name || c.device)}</strong>
          <span class="dica">${escapar(c.device)} · ${escapar(c.arch || "?")}</span>
          ${c.auth === "senha"
            ? `<span class="aviso-min" title="a chave deste PC não está no aparelho — instale para não digitar a senha de novo">senha</span>`
            : `<span class="ok-min" title="entrou pela chave deste PC">chave</span>`}
        </div>
        <div class="dica">SSH <code>${escapar(c.usuario)}@${escapar(c.host)}</code>
          · build <code>${escapar((c.build || "?").slice(0, 12))}</code>
          · <span class="${c.launcher ? "ok-min" : "aviso-min"}">${
            c.launcher ? "launcher rodando" : "launcher parado"}</span></div>
        <div class="dica">dados: <strong>${escapar(c.livre || "—")}</strong> livres
          de ${escapar(c.total || "—")}</div>
        <button class="mini" data-usar="${escapar(c.host)}">usar este console</button>
      </li>`).join("");

    const cartoes = r.cartoes.map((d) => `
      <li class="console">
        <div class="console-nome"><strong>${escapar(d.tipo)}</strong>
          <span class="dica">montado no PC</span></div>
        <div class="mono dica">${escapar(d.caminho)}</div>
        <div class="dica">dados: <strong>${escapar(d.livre || "—")}</strong> livres</div>
      </li>`).join("");

    const cabo = r.cabo || {};
    const estadoCabo = cabo.conectado === true
      ? `<span class="ok-min">cabo conectado</span> — <code>${escapar(cabo.endereco)}</code>`
      : cabo.conectado === false
        ? `<span class="aviso-min">cabo não conectado</span> — ${escapar(cabo.detalhe)}`
        : `<span class="dica">${escapar(cabo.detalhe || "estado do cabo desconhecido")}</span>`;

    const vazio = !r.consoles.length && !r.cartoes.length;
    // `aviso` é a descoberta que **não pôde** acontecer (sem `ssh` no PATH).
    // Some com ele e a tela diria "nada encontrado" quando nem procurou.
    const aviso = r.aviso
      ? `<p class="aviso-min" style="margin-bottom:8px">${escapar(r.aviso)}</p>`
      : "";
    $("destinos").innerHTML = `
      <p class="dica" style="margin-bottom:10px">${estadoCabo}</p>
      ${aviso}
      ${vazio ? `<p class="vazio">nenhum console respondeu.
        Endereços tentados: <code>${escapar((r.tentados || []).join(", ") || "—")}</code>.
        Confira o cabo e, se o console estiver em outra rede, digite o IP em
        “Console” acima.</p>` : ""}
      ${ssh ? `<ul class="consoles">${ssh}</ul>` : ""}
      ${cartoes ? `<ul class="consoles">${cartoes}</ul>` : ""}
      ${r.consoles.some((c) => c.auth === "senha")
        ? `<p class="aviso-min" style="margin-top:10px">entrei por <strong>senha</strong>:
           a chave deste PC não está no aparelho. Use <strong>Instalar minha chave</strong>
           para não digitar a senha em cada envio — e lembre que regravar o cartão
           apaga a chave de novo.</p>`
        : ""}
      ${r.consoles.length ? `<p class="dica" style="margin-top:10px">o espaço é o da
        <strong>partição de dados</strong> (<code>/user</code>), não o do sistema:
        são devices diferentes e instalar consome a p3</p>` : ""}`;

    $("destinos").querySelectorAll("[data-usar]").forEach((b) => {
      b.addEventListener("click", () => {
        $("host").value = b.dataset.usar;
        $("modo").value = "ssh";
        status(`console ${b.dataset.usar} selecionado`);
        $("host").scrollIntoView({ block: "center" });
        $("host").focus();
      });
    });
    status(`${r.consoles.length} console(s) por SSH, ${r.cartoes.length} por cartão`);
  } catch (e) {
    $("destinos").innerHTML = `<p class="erro-min">${escapar(e.message)}</p>`;
    status("erro", "erro-min");
  } finally {
    botao.disabled = false;
  }
}

/** Instala a chave pública deste PC no console, usando a senha uma vez. */
async function prepararAcesso() {
  const senha = ($("senha").value || "").trim();
  if (!senha) {
    // Pedir a senha no campo em vez de um `prompt` é o que mantém a regra
    // visível: ela é do console, não do painel, e é descartada.
    status("informe a senha do console no campo ao lado", "erro-min");
    $("senha").focus();
    return;
  }
  const botao = $("btn-preparar");
  botao.disabled = true;
  status("instalando a chave no console…");
  try {
    const r = await api("/api/console/preparar", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ senha, host: $("host").value.trim() }),
    });
    if (!r.ok) {
      $("destinos").innerHTML = `<div class="veredito erro">
        <strong>não consegui instalar a chave</strong>
        <ul class="problemas">${(r.erros || []).map((e) => `<li>${escapar(e)}</li>`).join("")}</ul>
        <div class="dica" style="margin-top:6px">a senha padrão da imagem de
        desenvolvimento é <code>giochi-dev</code>; se ela foi trocada na build,
        use a nova</div></div>`;
      return status("não instalou", "erro-min");
    }
    $("host").value = r.host;
    $("senha").value = "";
    $("destinos").innerHTML = `<div class="veredito ok">
      <strong>chave instalada</strong> em <code>${escapar(r.host)}</code>
      <div class="dica" style="margin-top:6px">${escapar(r.detalhe)}</div></div>`;
    status("chave instalada");
    await procurarConsoles();
  } catch (e) {
    $("destinos").innerHTML = `<div class="veredito erro"><strong>erro</strong>
      <div class="dica" style="margin-top:6px">${escapar(e.message)}</div></div>`;
    status("erro", "erro-min");
  } finally {
    botao.disabled = false;
  }
}

// ── PortMaster (terceiro, sem assinatura) ─────────────────
//
// A pergunta que gerou este botão (01/12/2026): "como consigo esse arquivo
// python3 + bubblewrap para pôr no /roms?". Não existe arquivo: `python3` e
// `bubblewrap` são pacotes do Buildroot que entram na imagem no build, e `/roms`
// no console é symlink para `/user`. O que se instala é o `PortMaster.zip`.
// A tela diz as três coisas porque a confusão entre elas custou uma rodada.
async function estadoPortmaster() {
  const alvo = $("portmaster-estado");
  try {
    const r = await api("/api/console/portmaster", {
      method: "POST",
      headers: { "Content-Type": "application/json", ...cabecalhoSenha() },
      body: JSON.stringify({ apenas_estado: true }),
    });
    if (r.erro) return (alvo.textContent = "console não respondeu");
    alvo.textContent = r.instalado
      ? `instalado${r.versao ? " · " + r.versao : ""}${r.pronto ? "" : " (incompleto)"}`
      : "não instalado";
  } catch {
    alvo.textContent = "";
  }
}

async function instalarPortmaster() {
  const botao = $("btn-portmaster");
  botao.disabled = true;
  status("baixando e instalando o PortMaster…");
  $("portmaster-estado").textContent = "baixando 24,6 MB…";
  try {
    const r = await api("/api/console/portmaster", {
      method: "POST",
      headers: { "Content-Type": "application/json", ...cabecalhoSenha() },
      body: JSON.stringify({ senha: $("senha").value, host: $("host").value.trim() }),
    });
    const detalhe = [r.saida, r.erro].filter(Boolean).join("\n");
    $("portmaster-estado").innerHTML = r.ok
      ? `<span class="ok-min">instalado</span>`
      : `<span class="erro-min">falhou</span>`;
    if (!r.ok) {
      $("destinos").innerHTML = `<div class="veredito erro">
        <strong>não instalei o PortMaster</strong>
        <pre class="saida">${escapar(detalhe.slice(-2000))}</pre></div>`;
      return status("falhou", "erro-min");
    }
    $("senha").value = "";
    $("destinos").innerHTML = `<div class="veredito ok">
      <strong>PortMaster instalado</strong>
      <pre class="saida">${escapar(detalhe.slice(-2000))}</pre>
      <div class="dica" style="margin-top:6px">o cartão aparece na aba Apps do
      launcher na próxima revisão do catálogo (2 s)</div></div>`;
    status("PortMaster instalado");
    await estadoPortmaster();
  } catch (e) {
    $("destinos").innerHTML = `<div class="veredito erro"><strong>erro</strong>
      <div class="dica" style="margin-top:6px">${escapar(e.message)}</div></div>`;
    status("erro", "erro-min");
  } finally {
    botao.disabled = false;
  }
}

// ── emuladores (terceiros, sem assinatura) ────────────────
//
// O catálogo é o mesmo `emuladores.json` que o `giochi-store` usa. `instalado`
// é `true`/`false` quando o console respondeu e `null` quando não foi medido —
// a tela não pode chamar de ausente o que ninguém olhou.
function tamanhoLegivel(bytes) {
  if (!bytes) return "?";
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function desenharEmuladores(r) {
  const alvo = $("emuladores-lista");
  const itens = r.emuladores || [];
  const cabeca = r.erro
    ? `<div class="dica aviso-min">${escapar(r.erro)}</div>`
    : `<div class="dica">console: <code>${escapar(r.host)}</code></div>`;
  const cartoes = itens.map((e) => {
    const estado = e.instalado === true
      ? `<span class="ok-min">instalado</span>`
      : e.instalado === false
        ? `<span class="dica">não instalado</span>`
        : `<span class="dica">estado não medido</span>`;
    const deps = (e.depende || []).length
      ? ` · precisa de <code>${escapar(e.depende.join(", "))}</code>`
      : "";
    const alvoEstado = `emulador-${escapar(e.id)}-estado`;
    return `<div class="emulador">
      <div class="console-nome">
        <strong>${escapar(e.titulo)}</strong>
        <span class="dica">${escapar(e.versao)} · ${escapar(e.licenca)} · ${tamanhoLegivel(e.tamanho_bytes)}${deps}</span>
        ${estado}
      </div>
      <div class="dica">${escapar(e.descricao)}</div>
      <div class="dica">${escapar(e.aviso)}</div>
      <div class="emulador-acoes">
        <button class="mini" data-emulador="${escapar(e.id)}">Instalar no console</button>
        <span class="dica" id="${alvoEstado}"></span>
      </div>
    </div>`;
  }).join("");
  alvo.innerHTML = cabeca + (cartoes ? `<div class="grade-emuladores">${cartoes}</div>` : "");
  alvo.querySelectorAll("[data-emulador]").forEach((botao) => {
    botao.addEventListener("click", () => instalarEmulador(botao.dataset.emulador, botao));
  });
}

async function carregarEmuladores() {
  try {
    const r = await api("/api/console/emuladores", {
      method: "POST",
      headers: { "Content-Type": "application/json", ...cabecalhoSenha() },
      body: JSON.stringify({ apenas_estado: true, host: $("host").value.trim() }),
    });
    desenharEmuladores(r);
  } catch (e) {
    $("emuladores-lista").innerHTML =
      `<div class="veredito erro"><strong>erro</strong><div class="dica" style="margin-top:6px">${escapar(e.message)}</div></div>`;
  }
}

async function instalarEmulador(id, botao) {
  botao.disabled = true;
  const alvoEstado = $(`emulador-${id}-estado`);
  if (alvoEstado) alvoEstado.textContent = "baixando e instalando…";
  status(`instalando emulador ${id}…`);
  try {
    const r = await api("/api/console/emuladores", {
      method: "POST",
      headers: { "Content-Type": "application/json", ...cabecalhoSenha() },
      body: JSON.stringify({ id, host: $("host").value.trim(), senha: $("senha").value }),
    });
    const detalhe = [r.saida, r.erro].filter(Boolean).join("\n");
    if (!r.ok) {
      if (alvoEstado) alvoEstado.innerHTML = `<span class="erro-min">falhou</span>`;
      $("destinos").innerHTML = `<div class="veredito erro">
        <strong>não instalei o emulador ${escapar(id)}</strong>
        <pre class="saida-comando">${escapar(detalhe.slice(-2000))}</pre></div>`;
      return status("falhou", "erro-min");
    }
    $("senha").value = "";
    if (alvoEstado) alvoEstado.innerHTML = `<span class="ok-min">instalado</span>`;
    $("destinos").innerHTML = `<div class="veredito ok">
      <strong>${escapar(id)} instalado</strong>
      <pre class="saida-comando">${escapar(detalhe.slice(-2000))}</pre></div>`;
    status(`${id} instalado`);
    await carregarEmuladores();
  } catch (e) {
    if (alvoEstado) alvoEstado.innerHTML = `<span class="erro-min">erro</span>`;
    status("erro", "erro-min");
  } finally {
    botao.disabled = false;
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
      .map((j) => `<li class="jogo">
        <div class="jogo-titulo"><strong>${escapar(j.titulo)}</strong></div>
        <ul class="uploads">${j.uploads.map((u) => `<li>
            <code class="arquivo" title="${escapar(u.arquivo)}">${escapar(u.arquivo)}</code>
            <button class="mini" data-itch="${u.id}"
                    data-titulo="${escapar(j.titulo)}"
                    title="a arquitetura é conferida no ELF baixado, não no nome">importar</button>
          </li>`).join("")}</ul>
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
        <div class="dica">a arquitetura mostrada aqui vem do nome do arquivo. Quem
        decide é o <strong>ELF baixado</strong>: binário que não for aarch64 é
        recusado antes de virar cartão</div>
        ${ok ? `<ul class="jogos">${ok}</ul>` : ""}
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

    // O desenho é função pura (`itch-render.js`): o teste roda com a resposta
    // real da API, sem navegador e sem chave.
    $("itch-lista").innerHTML = giochiItch.htmlColecoes(r);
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
    // `r.aviso` não é detalhe: quando o jogo é Electron ele diz que o cartão vai
    // instalar e **não abrir** (o console não tem X11 nem Wayland). Mostrar isso
    // depois de 300 MB no cartão seria a armadilha do "medir a intenção".
    const alerta = r.aviso
      ? `<div class="veredito ${r.electron ? "erro" : "ok"}" style="margin:6px 0 0">
           <strong>${r.electron ? "não vai abrir neste console" : "atenção"}</strong>
           <div class="dica" style="margin-top:4px">${escapar(r.aviso)}</div></div>`
      : "";
    $("itch-lista").insertAdjacentHTML("beforeend", `
      <div class="veredito ok">
        <strong>${escapar(r.slug)}</strong> importado${r.electron ? " (Electron — ver aviso)" : ""}
        ${alerta}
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
$("btn-consoles").addEventListener("click", procurarConsoles);
$("btn-preparar").addEventListener("click", prepararAcesso);
$("btn-portmaster").addEventListener("click", instalarPortmaster);
$("btn-itch").addEventListener("click", lerItch);
$("btn-itch-colecoes").addEventListener("click", lerColecoes);
// Enter no campo do projeto classifica: é o uso mais frequente.
$("projeto").addEventListener("keydown", (e) => {
  if (e.key === "Enter") classificar();
});
$("origem").addEventListener("keydown", (e) => {
  if (e.key === "Enter") listarPacotes();
});

// O console é a primeira pergunta de quem abre o painel — e a resposta cabe em
// meio segundo (SSH em 10.55.0.2). Procurar sozinho evita o passo em que o
// usuário conclui "não detecta" porque não clicou.
carregarAparelhos();
procurarConsoles();
carregarEmuladores();
$("host").addEventListener("keydown", (e) => {
  if (e.key === "Enter") procurarConsoles();
});
