"""Testes do servidor HTTP do painel.

Sobem um servidor de verdade em porta efêmera (`criar(0)`) e falam com ele por
`urllib`. Testar o roteamento com `Handler` chamado à mão provaria que os
métodos existem, não que uma requisição HTTP funciona — e o que pode quebrar
aqui é justamente o caminho: cabeçalho `Host`, `..` nos estáticos, JSON malformado.
"""

from __future__ import annotations

import json
import threading
from pathlib import Path
import unittest
import urllib.error
import urllib.request

from giochi_painel import servidor

# Caminho absoluto de propósito: o painel resolve relativo ao cwd do processo, e
# o cwd do teste é `app/pc/painel/src`. Usar relativo aqui testaria a localização
# do arquivo de teste, não o classificador.
RAIZ = Path(__file__).resolve().parents[2]
NATIVO = str(RAIZ / "tests" / "fixtures" / "app-nativo")
GODOT = str(RAIZ / "tests" / "fixtures" / "projeto-godot")


class ServidorDeTeste(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.httpd = servidor.criar(0)
        cls.porta = cls.httpd.server_address[1]
        cls.thread = threading.Thread(target=cls.httpd.serve_forever, daemon=True)
        cls.thread.start()

    @classmethod
    def tearDownClass(cls):
        cls.httpd.shutdown()
        cls.httpd.server_close()
        cls.thread.join(timeout=5)

    def url(self, caminho: str) -> str:
        return f"http://127.0.0.1:{self.porta}{caminho}"

    def get(self, caminho: str, cabecalhos: dict[str, str] | None = None):
        pedido = urllib.request.Request(self.url(caminho), headers=cabecalhos or {})
        return urllib.request.urlopen(pedido, timeout=10)

    def post(self, caminho: str, corpo: dict | bytes):
        dados = corpo if isinstance(corpo, bytes) else json.dumps(corpo).encode("utf-8")
        pedido = urllib.request.Request(
            self.url(caminho),
            data=dados,
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        return urllib.request.urlopen(pedido, timeout=30)


class TestPagina(ServidorDeTeste):
    def test_raiz_serve_a_pagina(self):
        with self.get("/") as r:
            corpo = r.read().decode("utf-8")
        self.assertEqual(r.status, 200)
        self.assertIn("Giochi", corpo)

    def test_estaticos_sao_servidos(self):
        # `itch-render.js` entra na lista porque o `app.js` usa `escapar` dele:
        # se ele não for servido, a página inteira quebra no primeiro clique.
        for nome in ("app.js", "estilo.css", "itch-render.js"):
            with self.get("/" + nome) as r:
                self.assertEqual(r.status, 200, nome)
                self.assertGreater(len(r.read()), 0, nome)

    def test_todo_id_que_o_js_usa_existe_no_html(self):
        """`$("x")` sem `<... id="x">` é `TypeError` no console do navegador.

        E o painel não tem teste de navegador: o erro aparece só para o usuário,
        como um botão que não faz nada. Aconteceu ao renomear `btn-destinos` para
        `btn-consoles` — o JS novo e o HTML velho convivem sem que nada reclame.

        A varredura é do texto, não de um DOM: aqui o contrato é o nome do id.
        """
        import re

        html = (servidor.ESTATICOS / "index.html").read_text(encoding="utf-8")
        js = (servidor.ESTATICOS / "app.js").read_text(encoding="utf-8")

        # O app.js também **cria** elementos com id (`#envio` nasce junto com a
        # tabela de pacotes), e esses ids são legítimos.
        no_html = set(re.findall(r'id="([^"]+)"', html)) | set(
            re.findall(r'id="([^"]+)"', js)
        )
        no_js = set(re.findall(r'\$\("([^"]+)"\)', js))
        faltando = sorted(no_js - no_html)
        self.assertEqual(faltando, [], f"o app.js busca ids que não existem: {faltando}")

    def test_toda_funcao_do_js_esta_ligada_a_um_elemento(self):
        """O contrário também importa: id no HTML sem `addEventListener` é botão morto."""
        import re

        html = (servidor.ESTATICOS / "index.html").read_text(encoding="utf-8")
        js = (servidor.ESTATICOS / "app.js").read_text(encoding="utf-8")

        botoes = set(re.findall(r'<button[^>]+id="([^"]+)"', html))
        ligados = set(re.findall(r'\$\("([^"]+)"\)\.addEventListener', js))
        mortos = sorted(botoes - ligados)
        self.assertEqual(mortos, [], f"botões sem handler no app.js: {mortos}")

    def test_traversal_nao_escapa_do_diretorio(self):
        # `/../../etc/passwd` é normalizado pelo cliente HTTP; o que importa é
        # o caminho codificado, que chega ao servidor como está.
        for caminho in ("/%2e%2e/%2e%2e/etc/passwd", "/..%2f..%2fetc%2fpasswd"):
            with self.assertRaises(urllib.error.HTTPError) as ctx:
                self.get(caminho)
            self.assertEqual(ctx.exception.code, 404, caminho)
            ctx.exception.close()

    def test_arquivo_desconhecido_da_404(self):
        with self.assertRaises(urllib.error.HTTPError) as ctx:
            self.get("/nao-existe.js")
        self.assertEqual(ctx.exception.code, 404)
        ctx.exception.close()


class TestHostHeader(ServidorDeTeste):
    def test_host_estrangeiro_e_recusado(self):
        # Servidor local sem esta checagem é alvo de DNS rebinding: uma página
        # qualquer resolve um domínio para 127.0.0.1 e fala com o painel.
        with self.assertRaises(urllib.error.HTTPError) as ctx:
            self.get("/", {"Host": "atacante.example"})
        self.assertEqual(ctx.exception.code, 403)
        ctx.exception.close()

    def test_localhost_e_aceito(self):
        with self.get("/", {"Host": f"localhost:{self.porta}"}) as r:
            self.assertEqual(r.status, 200)


class TestApi(ServidorDeTeste):
    def test_aparelhos(self):
        with self.get("/api/aparelhos") as r:
            dados = json.load(r)
        ids = {a["id"] for a in dados["aparelhos"]}
        self.assertIn("x55", ids)

    def test_classificar_compativel(self):
        with self.post(
            "/api/classificar",
            {"projeto": NATIVO, "aparelho": "x55"},
        ) as r:
            dados = json.load(r)
        self.assertTrue(dados["permitido"], dados.get("problemas"))

    def test_classificar_incompativel_devolve_200_nao_erro(self):
        # "Incompatível" é resposta, não falha: 200 com o veredito. Reservar
        # erro HTTP para isso faria a UI tratar veredito como pane.
        with self.post(
            "/api/classificar", {"projeto": GODOT, "aparelho": "x55"}
        ) as r:
            self.assertEqual(r.status, 200)
            dados = json.load(r)
        self.assertFalse(dados["permitido"])

    def test_projeto_inexistente_devolve_400(self):
        with self.assertRaises(urllib.error.HTTPError) as ctx:
            self.post("/api/classificar", {"projeto": "/nao/existe", "aparelho": "x55"})
        self.assertEqual(ctx.exception.code, 400)
        ctx.exception.close()

    def test_campo_faltando_devolve_400(self):
        with self.assertRaises(urllib.error.HTTPError) as ctx:
            self.post("/api/classificar", {"projeto": NATIVO})
        self.assertEqual(ctx.exception.code, 400)
        ctx.exception.close()

    def test_json_malformado_devolve_400_nao_500(self):
        with self.assertRaises(urllib.error.HTTPError) as ctx:
            self.post("/api/classificar", b"{isso nao e json")
        self.assertEqual(ctx.exception.code, 400)
        ctx.exception.close()

    def test_enviar_pacote_inexistente_devolve_400(self):
        # Erro de entrada (o arquivo não está lá) é 400: a requisição em si está
        # errada. Falha do console é outra coisa, e a rota devolve 200 com
        # `ok: false` para não perder a saída do comando.
        with self.assertRaises(urllib.error.HTTPError) as ctx:
            self.post("/api/enviar", {"pacote": "/nao/existe.giochi"})
        self.assertEqual(ctx.exception.code, 400)
        self.assertIn("não encontrado", ctx.exception.read().decode("utf-8"))
        ctx.exception.close()

    def test_enviar_modo_invalido_explica_os_dois_validos(self):
        with self.assertRaises(urllib.error.HTTPError) as ctx:
            self.post("/api/enviar", {"pacote": "/tmp/x.giochi", "modo": "usb"})
        self.assertEqual(ctx.exception.code, 400)
        corpo = ctx.exception.read().decode("utf-8")
        self.assertIn("ssh", corpo)
        self.assertIn("cartao", corpo)
        ctx.exception.close()

    def test_itch_sem_chave_devolve_400_com_o_que_fazer(self):
        # A chave vazia é erro de entrada: 400, e a mensagem diz onde gerar —
        # "HTTP 401" sozinho manda conferir a rede, onde não há problema.
        with self.assertRaises(urllib.error.HTTPError) as ctx:
            self.post("/api/itch/biblioteca", {"api_key": ""})
        self.assertEqual(ctx.exception.code, 400)
        corpo = ctx.exception.read().decode("utf-8")
        self.assertIn("API key", corpo)
        self.assertIn("itch.io/user/settings/api-keys", corpo)
        ctx.exception.close()

    def test_itch_importar_sem_upload_devolve_400(self):
        # `upload_id` inválido é recusado **antes** da rede: um teste que
        # dependesse do itch responder não rodaria no CI sem internet.
        with self.assertRaises(urllib.error.HTTPError) as ctx:
            self.post("/api/itch/importar", {"api_key": "x"})
        self.assertEqual(ctx.exception.code, 400)
        corpo = ctx.exception.read().decode("utf-8")
        self.assertIn("upload_id", corpo)
        ctx.exception.close()

    def test_rota_desconhecida_devolve_404(self):
        with self.assertRaises(urllib.error.HTTPError) as ctx:
            self.post("/api/nao-existe", {})
        self.assertEqual(ctx.exception.code, 404)
        ctx.exception.close()

    def test_emuladores_catalogo_e_id_invalido(self):
        with self.get("/api/emuladores") as r:
            self.assertEqual(r.status, 200)
            dados = json.load(r)
        ids = {e["id"] for e in dados["emuladores"]}
        self.assertIn("retroarch", ids)
        self.assertIn("ppsspp", ids)
        for novo in ("dc", "scummvm", "ps2", "3ds"):
            self.assertIn(novo, ids)
        # id fora do catálogo é erro de entrada (400), resolvido antes de
        # tocar na rede ou no ssh.
        with self.assertRaises(urllib.error.HTTPError) as ctx:
            self.post("/api/console/emuladores", {"id": "nao-existe"})
        self.assertEqual(ctx.exception.code, 400)
        self.assertIn("nao esta' no catalogo", ctx.exception.read().decode("utf-8"))
        ctx.exception.close()


if __name__ == "__main__":
    unittest.main()
