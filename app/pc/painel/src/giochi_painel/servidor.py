"""Servidor HTTP local do painel.

## Por que `http.server` e não Flask/FastAPI

A mesma razão pela qual os programas de PC não têm dependência externa: a ferramenta
tem de rodar numa máquina limpa, e `pip install` atrás de proxy é o primeiro
suporte que ninguém quer dar. Aqui são ~200 linhas de stdlib.

## Segurança, porque isto serve uma ferramenta que assina pacotes

Três decisões, e nenhuma é decoração:

1. **Escuta só em 127.0.0.1.** Não há opção de `0.0.0.0`. Um servidor que aceita
   "empacote este caminho" só pode existir onde só o dono da máquina alcança.
2. **`Host` é verificado.** É a defesa contra DNS rebinding: sem isso, uma página
   maliciosa aberta no mesmo navegador pode apontar um domínio dela para
   127.0.0.1 e falar com o painel. Aceitar `Host` que não seja `127.0.0.1` ou
   `localhost` fecha esse caminho.
3. **Escrita só onde o usuário pediu.** O painel não varre o disco: ele trabalha
   nos caminhos que o formulário manda, e `_projeto` recusa pasta sem
   `metadata.json`.
"""

from __future__ import annotations

import json
import mimetypes
import threading
import webbrowser
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from importlib import resources
from pathlib import PurePosixPath
from typing import Any
from urllib.parse import parse_qs, urlparse

from . import acoes

# Os estáticos vêm por `importlib.resources`, não por `Path(__file__)`.
# Dentro de um `.pyz` (o pacote de PC) não existe diretório ao lado do módulo:
# `__file__` aponta para dentro do zip e `Path.exists()` devolve False. O
# `resources` lê dos dois lugares, e sem isso o painel empacotado serviria 404
# na própria página — erro que só apareceria depois de distribuir.
#
# O nome é **literal**, e não `__package__`. Em Python 3.9 o `zipimport` ainda
# carrega por `load_module()` legado, que não preenche `__package__`; ele fica
# `None` e `files(None)` estoura com `AttributeError: 'NoneType' object has no
# attribute 'startswith'` — só no `.pyz`, só no 3.9. Aconteceu no CI, na perna
# do piso: no 3.12 `__package__` é preenchido e o erro não existe.
ESTATICOS = resources.files("giochi_painel").joinpath("estatico")

HOSTS_ACEITOS = ("127.0.0.1", "localhost", "[::1]")


class Handler(BaseHTTPRequestHandler):
    server_version = "GiochiPainel"
    # Sem log por requisição: o painel é usado por uma pessoa, e o ruído de
    # `GET /api/...` a cada clique cobre a mensagem que importa.
    def log_message(self, fmt: str, *args: Any) -> None:  # noqa: A003
        pass

    # ── utilidades ─────────────────────────────────────────
    def _host_ok(self) -> bool:
        host = (self.headers.get("Host") or "").split(":")[0].strip().lower()
        return host in HOSTS_ACEITOS

    def _json(self, codigo: int, corpo: dict[str, Any]) -> None:
        dados = json.dumps(corpo, ensure_ascii=False).encode("utf-8")
        self.send_response(codigo)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(dados)))
        # O painel nunca deve ser cacheado: o estado é o do disco agora.
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(dados)

    def _arquivo(self, relativo: str) -> None:
        # `..` não pode escapar do diretório estático — é o mesmo cuidado que o
        # validador de `entrypoint` toma com caminhos de app. Aqui a checagem é
        # sobre a string, porque `Traversable.resolve()` não existe no zip.
        partes = [p for p in PurePosixPath(relativo).parts if p not in ("", ".")]
        if not partes or any(p == ".." for p in partes):
            self._json(404, {"erro": "arquivo não encontrado"})
            return
        alvo = ESTATICOS.joinpath(*partes)
        if not alvo.is_file():
            self._json(404, {"erro": "arquivo não encontrado"})
            return
        corpo = alvo.read_bytes()
        tipo = mimetypes.guess_type(partes[-1])[0] or "application/octet-stream"
        if tipo.startswith("text/") or tipo in ("application/javascript", "application/json"):
            tipo += "; charset=utf-8"
        self.send_response(200)
        self.send_header("Content-Type", tipo)
        self.send_header("Content-Length", str(len(corpo)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(corpo)

    def _corpo_json(self) -> dict[str, Any]:
        tamanho = int(self.headers.get("Content-Length") or 0)
        if tamanho <= 0:
            return {}
        if tamanho > 64 * 1024:
            raise acoes.ErroDeAcao("corpo grande demais")
        try:
            return json.loads(self.rfile.read(tamanho).decode("utf-8"))
        except (UnicodeDecodeError, json.JSONDecodeError) as exc:
            raise acoes.ErroDeAcao(f"JSON inválido: {exc}") from exc

    # ── rotas ──────────────────────────────────────────────
    def do_GET(self) -> None:  # noqa: N802
        if not self._host_ok():
            self._json(403, {"erro": "Host não aceito"})
            return

        url = urlparse(self.path)
        query = parse_qs(url.query)
        try:
            # Três estáticos, e a lista é explícita de propósito: servir um
            # diretório inteiro a partir de `/` transformaria o painel num
            # servidor de arquivos do repositório. Um arquivo novo **precisa**
            # entrar aqui — e o custo de esquecer é uma página sem estilo ou sem
            # desenho, que o teste `estaticos_sao_servidos` pega.
            if url.path in ("/", "/index.html", "/app.js", "/estilo.css", "/itch-render.js"):
                self._arquivo(url.path.lstrip("/") or "index.html")
            elif url.path == "/api/aparelhos":
                self._json(200, {"aparelhos": acoes.aparelhos()})
            elif url.path == "/api/destinos":
                self._json(200, acoes.destinos())
            elif url.path == "/api/consoles":
                # Um clique, dois caminhos: SSH (cabo/rede) e cartão/MTP.
                # Devolver os dois juntos evita a tela dizer "nada encontrado"
                # com o console respondendo a 0,5 s de distância.
                #
                # A senha vai por **cabeçalho**, não por query: URL fica em
                # histórico de proxy e em log, e isto é credencial.
                self._json(200, acoes.consoles(
                    (query.get("host") or [None])[0],
                    senha=self.headers.get("X-Giochi-Senha") or "",
                ))
            elif url.path == "/api/instalados":
                # "instalado" é diretório com metadata.json em /user/{apps,games}
                # — a mesma regra do launcher. Um `.giochi` em `dist/pacotes`
                # não é instalação, e a tela precisa poder dizer isso.
                self._json(200, acoes.instalados_no_console((query.get("host") or [None])[0]))
            elif url.path == "/api/pacotes":
                origem = (query.get("origem") or [""])[0]
                self._json(200, acoes.pacotes(origem))
            elif url.path == "/api/emuladores":
                self._json(200, {"emuladores": acoes.emuladores()})
            elif url.path == "/api/ficha":
                pacote = (query.get("pacote") or [""])[0]
                self._json(200, acoes.ficha(pacote))
            else:
                self._json(404, {"erro": f"rota desconhecida: {url.path}"})
        except acoes.ErroDeAcao as exc:
            self._json(400, {"erro": str(exc)})
        except Exception as exc:  # noqa: BLE001 — o painel não pode derrubar
            self._json(500, {"erro": f"{type(exc).__name__}: {exc}"})

    def do_POST(self) -> None:  # noqa: N802
        if not self._host_ok():
            self._json(403, {"erro": "Host não aceito"})
            return

        url = urlparse(self.path)
        try:
            dados = self._corpo_json()
            if url.path == "/api/classificar":
                self._json(200, acoes.classificar(
                    projeto=str(dados.get("projeto", "")),
                    aparelho=str(dados.get("aparelho", "")),
                ))
            elif url.path == "/api/empacotar":
                self._json(200, acoes.empacotar(
                    projeto=str(dados.get("projeto", "")),
                    saida=str(dados.get("saida", "")),
                    chave=(dados.get("chave") or None),
                ))
            elif url.path == "/api/itch/biblioteca":
                # POST e não GET: a API key é credencial, e URL fica em
                # histórico, log de proxy e `Referer`. Corpo não fica.
                self._json(200, acoes.itch_biblioteca(
                    api_key=str(dados.get("api_key", "")),
                    buscar_uploads=bool(dados.get("buscar_uploads", True)),
                ))
            elif url.path == "/api/console/preparar":
                # Instala a chave pública deste PC no console. O corpo leva a
                # senha; ela é usada e descartada — mesma regra da API key do
                # itch.io, que também nunca é guardada.
                self._json(200, acoes.preparar_acesso(
                    host=(dados.get("host") or None),
                    senha=str(dados.get("senha", "")),
                ))
            elif url.path == "/api/console/portmaster":
                # O artefato de terceiro. `estado_portmaster` só lê; a ação
                # baixa, confere o sha256 e instala. Separados porque a tela
                # mostra o estado ao abrir a página e só age no clique.
                if dados.get("apenas_estado"):
                    self._json(200, acoes.estado_portmaster(
                        host=(dados.get("host") or None),
                        senha=str(dados.get("senha", "")),
                    ))
                else:
                    self._json(200, acoes.portmaster_no_console(
                        host=(dados.get("host") or None),
                        senha=str(dados.get("senha", "")),
                    ))
            elif url.path == "/api/console/emuladores":
                # Mesmo desenho do PortMaster: `apenas_estado` devolve o
                # catálogo com o que já está em /user; sem ele, instala o `id`
                # pedido (baixa, confere sha256, envia e chama a ferramenta do
                # sistema no console).
                if dados.get("apenas_estado"):
                    self._json(200, acoes.emuladores_no_console(
                        host=(dados.get("host") or None),
                        senha=str(dados.get("senha", "")),
                    ))
                else:
                    self._json(200, acoes.emulador_no_console(
                        str(dados.get("id", "")),
                        host=(dados.get("host") or None),
                        senha=str(dados.get("senha", "")),
                    ))
            elif url.path == "/api/itch/colecoes":
                # A descoberta de jogo ARM64 passa por coleção: a API só
                # enumera coleções, não compras (medido em 01/12/2026).
                self._json(200, acoes.itch_colecoes(
                    api_key=str(dados.get("api_key", "")),
                    so_arm64=bool(dados.get("so_arm64", True)),
                ))
            elif url.path == "/api/itch/importar":
                self._json(200, acoes.itch_importar(
                    upload_id=int(dados.get("upload_id") or 0),
                    api_key=str(dados.get("api_key", "")),
                    saida=str(dados.get("saida", "dist/pacotes")),
                    titulo=str(dados.get("titulo", "")),
                    versao=str(dados.get("versao", "1.0.0")),
                ))
            elif url.path == "/api/enviar":
                # Falha de envio é **200 com `ok: false`**, não 500: o pedido
                # estava certo e o console não respondeu — a interface precisa
                # da saída do comando para dizer o motivo, e derrubar com 500
                # perderia justamente isso.
                self._json(200, acoes.enviar(
                    pacote=str(dados.get("pacote", "")),
                    modo=str(dados.get("modo", "ssh")),
                    host=(dados.get("host") or None),
                    aceitar_sideload=bool(dados.get("aceitar_sideload", False)),
                    senha=str(dados.get("senha", "")),
                ))
            else:
                self._json(404, {"erro": f"rota desconhecida: {url.path}"})
        except acoes.ErroDeAcao as exc:
            self._json(400, {"erro": str(exc)})
        except Exception as exc:  # noqa: BLE001
            self._json(500, {"erro": f"{type(exc).__name__}: {exc}"})


def criar(porta: int = 0, host: str = "127.0.0.1") -> ThreadingHTTPServer:
    """Cria o servidor sem servi-lo — o teste precisa da porta escolhida."""
    if host not in HOSTS_ACEITOS:
        raise acoes.ErroDeAcao(
            f"host não permitido: {host} (só {', '.join(HOSTS_ACEITOS)})"
        )
    return ThreadingHTTPServer((host, porta), Handler)


def servir(porta: int = 8710, abrir: bool = True) -> int:
    """Sobe o painel e bloqueia. Devolve 0 quando encerrado."""
    servidor = criar(porta)
    endereco, real = servidor.server_address[:2]
    url = f"http://{endereco}:{real}/"
    print(f"Giochi Painel em {url}")
    print("Ctrl+C para encerrar. Só esta máquina alcança (127.0.0.1).")

    if abrir:
        # Em thread: `webbrowser.open` pode bloquear esperando o navegador, e o
        # servidor precisa estar atendendo antes de a página pedir dados.
        threading.Thread(
            target=lambda: webbrowser.open(url), daemon=True
        ).start()

    try:
        servidor.serve_forever()
    except KeyboardInterrupt:
        print("\nencerrando")
    finally:
        servidor.server_close()
    return 0
