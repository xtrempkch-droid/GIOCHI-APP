"""Testes do store do PC: sideload honesto e espaco em `/user`.

## O que estes testes protegem

1. **sideload tem de se declarar.** Pacote sem `.sig` de 64 bytes nao pode
   aparecer com o mesmo selo de um pacote da loja — e' o pedido 3 da issue #2,
   e o caso concreto e' o PortMaster (GPL dentro, `.zip` sem assinatura).
2. **sideload nao se instala sozinho.** Sem `--aceitar-sideload`, o pacote e'
   pulado com o motivo; copiar em silencio e' o defeito, nao o comportamento.
3. **espaco e' lido no destino, nao em `/`.** Desde 26/11/2026 `/user` e' a p3
   (`GIOCHI_USER`), outro device; a pergunta certa e' a da particao do caminho
   (issue #8, pedido 3).
4. **manifesto de terceiro invalido e' recusado com motivo**, nunca ignorado.

Os pacotes sao montados aqui com `tarfile` (stdlib), sem o forge: assim o teste
do store roda sozinho e mede o **leitor**, que e' o que ele usa.
"""

from __future__ import annotations

import io
import json
import tarfile
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

from giochi_store import cli, destino, sideload
from giochi_store.catalogo import (
    ORIGEM_LOJA,
    ORIGEM_SIDELOAD,
    catalogo,
    tem_assinatura,
    validar,
    varrer,
)


def _metadata(titulo: str = "App de Teste", **extra) -> dict:
    meta = {
        "title": titulo,
        "developer": "Teste",
        "version": "1.0.0",
        "arch": "aarch64",
        "runtime": "native",
        "entrypoint": "bin/app",
    }
    meta.update(extra)
    return meta


def _pacote(pasta: Path, nome: str = "app-teste",
            assinatura: bytes | None = None, **extra) -> Path:
    """Um `.giochi` minimo, com `metadata.json` como PRIMEIRO membro (ADR-11)."""
    alvo = pasta / f"{nome}.giochi"
    dados = json.dumps(_metadata(**extra)).encode("utf-8")
    with tarfile.open(alvo, "w") as tar:
        info = tarfile.TarInfo("metadata.json")
        info.size = len(dados)
        tar.addfile(info, io.BytesIO(dados))
        binario = b"#!/bin/sh\necho oi\n"
        info = tarfile.TarInfo("bin/app")
        info.size = len(binario)
        tar.addfile(info, io.BytesIO(binario))
    if assinatura is not None:
        Path(f"{alvo}.sig").write_bytes(assinatura)
    return alvo


class TestAssinatura(unittest.TestCase):
    def test_sem_sig_e_sideload(self):
        with tempfile.TemporaryDirectory() as tmp:
            caminho = _pacote(Path(tmp))
            self.assertFalse(tem_assinatura(caminho))
            self.assertEqual(validar(caminho).origem, ORIGEM_SIDELOAD)

    def test_sig_de_64_bytes_e_loja(self):
        with tempfile.TemporaryDirectory() as tmp:
            caminho = _pacote(Path(tmp), assinatura=b"\x00" * 64)
            self.assertTrue(tem_assinatura(caminho))
            self.assertEqual(validar(caminho).origem, ORIGEM_LOJA)

    def test_sig_em_base64_nao_conta_como_assinado(self):
        # O formato que ja' divergiu: base64 de 64 bytes da' 89 caracteres.
        # Aceitar por extensao faria um `.sig` de texto passar por assinatura.
        with tempfile.TemporaryDirectory() as tmp:
            caminho = _pacote(Path(tmp), assinatura=b"A" * 89)
            self.assertFalse(tem_assinatura(caminho))

    def test_catalogo_marca_origem_por_item(self):
        with tempfile.TemporaryDirectory() as tmp:
            pasta = Path(tmp)
            _pacote(pasta, "com-sig", assinatura=b"\x00" * 64, title="Da Loja")
            _pacote(pasta, "sem-sig", title="De Fora")
            doc = catalogo(varrer(pasta))
            origens = {i["id"]: i["origem"] for i in doc["itens"]}
            self.assertEqual(origens, {"com-sig": "loja", "sem-sig": "sideload"})
            self.assertTrue(all(i["assinado"] == (i["origem"] == "loja")
                                for i in doc["itens"]))


class TestManifestoSideload(unittest.TestCase):
    def _item(self, **extra) -> dict:
        item = {
            "id": "portmaster",
            "titulo": "PortMaster",
            "developer": "PortsMaster (comunidade)",
            "url": "https://github.com/PortsMaster/PortMaster-New/releases/x.zip",
            "sha256": "a" * 64,
            "tamanho_bytes": 25800000,
            "destino": "ports",
            "licenca": "GPL-2.0 / LGPL-2.1 dentro",
            "aviso": "codigo de terceiro sem assinatura; roda em sandbox",
        }
        item.update(extra)
        return item

    def test_ausente_nao_e_erro(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(sideload.ler(Path(tmp) / "sideload.json"), [])

    def test_item_valido_sai_marcado(self):
        with tempfile.TemporaryDirectory() as tmp:
            arquivo = Path(tmp) / "sideload.json"
            arquivo.write_text(json.dumps({
                "schema_version": "1.0",
                "itens": [self._item(), self._item(id="aaa", titulo="A")],
            }), encoding="utf-8")
            itens = sideload.ler(arquivo)
            self.assertEqual([i["id"] for i in itens], ["aaa", "portmaster"])
            self.assertTrue(all(i["origem"] == "sideload" for i in itens))
            self.assertTrue(all(i["assinado"] is False for i in itens))

    def test_http_e_recusado(self):
        with tempfile.TemporaryDirectory() as tmp:
            arquivo = Path(tmp) / "sideload.json"
            arquivo.write_text(json.dumps({
                "schema_version": "1.0",
                "itens": [self._item(url="http://exemplo/x.zip")],
            }), encoding="utf-8")
            with self.assertRaises(sideload.SideloadError) as ctx:
                sideload.ler(arquivo)
            self.assertIn("https", str(ctx.exception))

    def test_sem_hash_e_recusado(self):
        with tempfile.TemporaryDirectory() as tmp:
            arquivo = Path(tmp) / "sideload.json"
            arquivo.write_text(json.dumps({
                "schema_version": "1.0",
                "itens": [self._item(sha256="a" * 40)],
            }), encoding="utf-8")
            with self.assertRaises(sideload.SideloadError):
                sideload.ler(arquivo)

    def test_campo_desconhecido_e_recusado(self):
        # `sha` no lugar de `sha256` seria ignorado em silencio: o item passaria
        # sem hash, que e' o que o manifesto existe para impedir.
        with tempfile.TemporaryDirectory() as tmp:
            arquivo = Path(tmp) / "sideload.json"
            item = self._item()
            del item["sha256"]
            item["sha"] = "a" * 64
            arquivo.write_text(json.dumps({
                "schema_version": "1.0", "itens": [item],
            }), encoding="utf-8")
            with self.assertRaises(sideload.SideloadError) as ctx:
                sideload.ler(arquivo)
            self.assertIn("sha", str(ctx.exception))

    def test_aviso_vazio_e_recusado(self):
        # Sem `aviso` a interface nao teria o que dizer; o item apareceria com o
        # mesmo selo dos assinados.
        with tempfile.TemporaryDirectory() as tmp:
            arquivo = Path(tmp) / "sideload.json"
            arquivo.write_text(json.dumps({
                "schema_version": "1.0",
                "itens": [self._item(aviso="   ")],
            }), encoding="utf-8")
            with self.assertRaises(sideload.SideloadError):
                sideload.ler(arquivo)

    def test_id_repetido_e_recusado(self):
        with tempfile.TemporaryDirectory() as tmp:
            arquivo = Path(tmp) / "sideload.json"
            arquivo.write_text(json.dumps({
                "schema_version": "1.0",
                "itens": [self._item(), self._item()],
            }), encoding="utf-8")
            with self.assertRaises(sideload.SideloadError):
                sideload.ler(arquivo)

    def test_exemplo_do_portmaster_e_valido(self):
        # O que esta' no repositorio tem de passar pelo mesmo leitor que o
        # usuario usa: um exemplo invalido so' seria descoberto na copia.
        raiz = Path(__file__).resolve().parents[2]
        itens = sideload.ler(raiz / "app" / "pc" / "store" / "sideload.exemplo.json")
        self.assertEqual([i["id"] for i in itens], ["portmaster"])
        self.assertEqual(itens[0]["destino"], "ports")
        self.assertEqual(itens[0]["origem"], sideload.ORIGEM)
        self.assertFalse(itens[0]["assinado"])


class TestEspaco(unittest.TestCase):
    def test_le_a_particao_do_caminho(self):
        with tempfile.TemporaryDirectory() as tmp:
            livre, total = destino.espaco_livre(Path(tmp))
            self.assertGreater(total, 0)
            self.assertGreaterEqual(livre, 0)
            self.assertLessEqual(livre, total)

    def test_caminho_que_ainda_nao_existe_responde_pelo_ancestral(self):
        # `--dry-run` nao cria a pasta de destino, e `disk_usage` exige que o
        # caminho exista. O ancestral responde pela mesma particao.
        with tempfile.TemporaryDirectory() as tmp:
            livre, total = destino.espaco_livre(Path(tmp) / "nao" / "existe")
            self.assertGreater(total, 0)
            self.assertLessEqual(livre, total)

    def test_bytes_legivel(self):
        self.assertEqual(destino.bytes_legivel(512), "512 B")
        self.assertEqual(destino.bytes_legivel(1536), "1.5 KiB")
        self.assertEqual(destino.bytes_legivel(40 * 1024 * 1024), "40.0 MiB")


class TestSemEscrita(unittest.TestCase):
    def test_aviso_nao_manda_chown_em_exfat(self):
        # exFAT nao guarda dono: mandar `sudo chown` seria um no-op que o
        # usuario tentaria e veria falhar de novo, sem entender.
        with tempfile.TemporaryDirectory() as tmp:
            with mock.patch.object(
                Path, "write_bytes", side_effect=PermissionError(13, "negado")
            ):
                with self.assertRaises(cli.SemEscrita) as ctx:
                    cli._verificar_escrita(Path(tmp))
            self.assertIn("exFAT", str(ctx.exception))
            self.assertIn("chown NAO resolve", str(ctx.exception))


class TestInstalar(unittest.TestCase):
    def _saida(self, funcao, *args, **kwargs):
        buffer = io.StringIO()
        with redirect_stdout(buffer):
            resultado = funcao(*args, **kwargs)
        return resultado, buffer.getvalue()

    def test_sem_aceitar_sideload_o_pacote_e_pulado(self):
        with tempfile.TemporaryDirectory() as tmp:
            origem, jogos = Path(tmp) / "src", Path(tmp) / "user" / "games"
            origem.mkdir()
            _pacote(origem)
            pacotes = varrer(origem)
            (copiados, falhas), saida = self._saida(
                cli.instalar, pacotes, jogos, False)
            self.assertEqual((copiados, falhas), (0, 1))
            self.assertEqual(list(jogos.glob("*.giochi")), [])
            self.assertIn("SIDELOAD", saida)
            self.assertIn("--aceitar-sideload", saida)

    def test_com_aceitar_sideload_copia_e_confere_o_hash(self):
        with tempfile.TemporaryDirectory() as tmp:
            origem, jogos = Path(tmp) / "src", Path(tmp) / "user" / "games"
            origem.mkdir()
            _pacote(origem)
            pacotes = varrer(origem)
            (copiados, falhas), saida = self._saida(
                cli.instalar, pacotes, jogos, False, aceitar_sideload=True)
            self.assertEqual((copiados, falhas), (1, 0))
            self.assertEqual(len(list(jogos.glob("*.giochi"))), 1)
            self.assertIn("particao de dados", saida)

    def test_espaco_insuficiente_e_recusado_antes_de_copiar(self):
        with tempfile.TemporaryDirectory() as tmp:
            origem, jogos = Path(tmp) / "src", Path(tmp) / "user" / "games"
            origem.mkdir()
            # assinado: o pacote entraria no destino, e o que barra e' o espaco
            _pacote(origem, assinatura=b"\x00" * 64)
            pacotes = varrer(origem)
            with mock.patch.object(cli, "espaco_livre", return_value=(1, 100)):
                with self.assertRaises(cli.SemEspaco) as ctx:
                    cli.instalar(pacotes, jogos, True)
            self.assertIn("nao cabe", str(ctx.exception))
            self.assertEqual(list(jogos.glob("*.giochi")), [])


if __name__ == "__main__":
    unittest.main()


class TestItch(unittest.TestCase):
    """O cliente do itch.io — contra um servidor local, não a internet.

    A regra que estes testes seguem é a do `provedor.rs`: HTTP de verdade contra
    um socket de verdade, para o que se mede ser o **protocolo** (cabeçalho,
    paginação, código de erro) e não um mock que concorda com o cliente.
    """

    @classmethod
    def setUpClass(cls):
        import threading
        from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *a):  # silencia o log do servidor de teste
                pass

            def do_GET(self):
                caminho = self.path.split("?")[0]
                auth = self.headers.get("Authorization", "")
                if auth != "Bearer chave-boa":
                    self.send_response(401)
                    self.end_headers()
                    self.wfile.write(b'{"erro":"chave"}')
                    return

                if caminho == "/my-games":
                    pagina = 1
                    if "page=2" in self.path:
                        pagina = 2
                    jogos = [
                        {"id": 1, "title": "Com ARM64", "url": "https://x/1"},
                        {"id": 2, "title": "So Windows", "url": "https://x/2"},
                    ] if pagina == 1 else []
                    self.send_response(200)
                    self.send_header("Content-Type", "application/json")
                    self.end_headers()
                    self.wfile.write(json.dumps({"games": jogos}).encode())
                    return

                if caminho == "/games/1/uploads":
                    corpo = {"uploads": [
                        {"id": 10, "filename": "jogo-linux-arm64.zip",
                         "traits": ["linux", "arm64"], "size": 1024},
                        {"id": 11, "filename": "jogo-win.zip",
                         "traits": ["windows"], "size": 2048},
                        {"id": 12, "filename": "jogo-linux-x86.zip",
                         "traits": ["linux", "x86_64"], "size": 512},
                    ]}
                    self.send_response(200)
                    self.send_header("Content-Type", "application/json")
                    self.end_headers()
                    self.wfile.write(json.dumps(corpo).encode())
                    return

                if caminho == "/games/2/uploads":
                    corpo = {"uploads": [
                        {"id": 20, "filename": "jogo.exe", "traits": ["windows"], "size": 9},
                    ]}
                    self.send_response(200)
                    self.end_headers()
                    self.wfile.write(json.dumps(corpo).encode())
                    return

                if caminho == "/uploads/10/download":
                    self.send_response(200)
                    self.end_headers()
                    self.wfile.write(json.dumps(
                        {"url": "https://cdn.itch.io/abc?token=xyz"}).encode())
                    return

                if caminho == "/uploads/99/download":
                    self.send_response(200)
                    self.end_headers()
                    # Sem https: não pode virar destino de binário executável.
                    self.wfile.write(json.dumps({"url": "http://cdn/x"}).encode())
                    return

                self.send_response(404)
                self.end_headers()

        cls.servidor = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        cls.base = f"http://127.0.0.1:{cls.servidor.server_address[1]}"
        cls.thread = threading.Thread(target=cls.servidor.serve_forever, daemon=True)
        cls.thread.start()

    @classmethod
    def tearDownClass(cls):
        cls.servidor.shutdown()
        cls.servidor.server_close()

    def test_biblioteca_filtra_para_linux_arm64(self):
        from giochi_store import itch

        r = itch.biblioteca("chave-boa", base=self.base)
        self.assertEqual(r["total"], 2)
        self.assertEqual([j["id"] for j in r["importaveis"]], [1])
        # O que não dá para importar aparece **com nome**, não desaparece.
        self.assertEqual([j["id"] for j in r["sem_build_arm64"]], [2])
        uploads = r["importaveis"][0]["uploads"]
        self.assertEqual([u["id"] for u in uploads], [10], "só o linux+arm64")

    def test_chave_invalida_diz_onde_gerar_outra(self):
        from giochi_store import itch

        with self.assertRaises(itch.ErroItch) as ctx:
            itch.biblioteca("chave-ruim", base=self.base)
        texto = str(ctx.exception)
        self.assertIn("401", texto)
        self.assertIn("itch.io/user/settings/api-keys", texto)

    def test_chave_vazia_falha_antes_de_sair_para_a_rede(self):
        from giochi_store import itch

        with self.assertRaises(itch.ErroItch) as ctx:
            itch.biblioteca("  ", base=self.base)
        self.assertIn("API key", str(ctx.exception))

    def test_download_devolve_a_url_assinada(self):
        from giochi_store import itch

        url = itch.baixar(10, "chave-boa", base=self.base)
        self.assertEqual(url, "https://cdn.itch.io/abc?token=xyz")

    def test_download_http_e_recusado(self):
        from giochi_store import itch

        with self.assertRaises(itch.ErroItch) as ctx:
            itch.baixar(99, "chave-boa", base=self.base)
        self.assertIn("https", str(ctx.exception))
