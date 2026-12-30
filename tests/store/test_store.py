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

from giochi_store import cli, destino, emuladores, sideload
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


class TestBaixarSideload(unittest.TestCase):
    """O `terceiros` fecha o buraco: o manifesto declarava e nada baixava.

    Medido em 01/12/2026: a instrucao era copiar o `sideload.json` e rodar
    `instalar --aceitar-sideload`, que respondia `nenhum .giochi` — um item de
    terceiro e' uma URL, nao um pacote. Os testes usam um `file://` local para
    nao depender da rede, e um `.zip` de verdade para exercitar a extracao.
    """

    def _zip(self, destino: Path, membros: dict) -> bytes:
        import io
        import zipfile

        buf = io.BytesIO()
        with zipfile.ZipFile(buf, "w") as z:
            for nome, conteudo in membros.items():
                z.writestr(nome, conteudo)
        dados = buf.getvalue()
        destino.write_bytes(dados)
        return dados

    def _item(self, url: str, dados: bytes, **extra) -> dict:
        import hashlib

        item = {
            "id": "portmaster",
            "titulo": "PortMaster",
            "url": url,
            "sha256": hashlib.sha256(dados).hexdigest(),
            "tamanho_bytes": len(dados),
            "destino": "ports",
        }
        item.update(extra)
        return item

    def test_extrai_o_zip_no_destino_declarado(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            zip_ = raiz / "PortMaster.zip"
            dados = self._zip(zip_, {"PortMaster/pugwash": "#!/usr/bin/env python3\n",
                                     "PortMaster/libs/x.so": "b"})
            ponto = raiz / "ponto"
            ponto.mkdir()
            r = sideload.baixar(self._item(zip_.as_uri(), dados), ponto)
            self.assertEqual(r["bytes"], len(dados))
            self.assertEqual(r["sha256"],
                             __import__("hashlib").sha256(dados).hexdigest())
            # `ports/PortMaster/` e nao `ports/PortMaster/PortMaster/`: o
            # `giochi-ports` procura `<destino>/<id>/`, e o zip ja' traz a pasta.
            self.assertTrue((ponto / "ports" / "PortMaster" / "pugwash").is_file())

    def test_hash_trocado_nao_instala_nada_e_nao_deixa_lixo(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            zip_ = raiz / "PortMaster.zip"
            dados = self._zip(zip_, {"PortMaster/pugwash": "x"})
            ponto = raiz / "ponto"
            ponto.mkdir()
            item = self._item(zip_.as_uri(), dados, sha256="0" * 64)
            with self.assertRaises(sideload.SideloadError) as ctx:
                sideload.baixar(item, ponto)
            self.assertIn("sha256", str(ctx.exception))
            # Nada extraido, e o temporario apagado: a particao de dados do
            # aparelho tem 115 GiB, mas `/tmp` e' tmpfs de 983 MB.
            self.assertFalse((ponto / "ports" / "PortMaster").exists())
            self.assertEqual(list(ponto.glob(".sideload-*")), [])

    def test_tamanho_que_nao_confere_e_recusado(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            zip_ = raiz / "PortMaster.zip"
            dados = self._zip(zip_, {"PortMaster/pugwash": "x"})
            ponto = raiz / "ponto"
            ponto.mkdir()
            item = self._item(zip_.as_uri(), dados, tamanho_bytes=len(dados) + 1)
            with self.assertRaises(sideload.SideloadError) as ctx:
                sideload.baixar(item, ponto)
            self.assertIn("tamanho", str(ctx.exception))

    def test_arquivo_que_nao_e_zip_nem_tar_e_recusado(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            bruto = raiz / "artefato.bin"
            dados = b"isto nao e' um arquivo compactado\n" * 4
            bruto.write_bytes(dados)
            ponto = raiz / "ponto"
            ponto.mkdir()
            with self.assertRaises(sideload.SideloadError) as ctx:
                sideload.baixar(self._item(bruto.as_uri(), dados), ponto)
            self.assertIn("nem", str(ctx.exception))


class TestListarComTerceiro(unittest.TestCase):
    """A pasta com so' o manifesto respondia `nenhum .giochi` — e o item existia.

    Medido em 01/12/2026: foi essa resposta que fez o §5.6 do guia do
    `GIOCHI-OS` parecer funcionar enquanto a instalacao nunca acontecia.
    """

    def _pasta(self, tmp: Path) -> Path:
        d = tmp / "pacotes"
        d.mkdir()
        (d / "sideload.json").write_text(json.dumps({
            "schema_version": "1.0",
            "itens": [{
                "id": "portmaster", "titulo": "PortMaster",
                "developer": "PortsMaster (comunidade)",
                "url": "https://example.invalid/PortMaster.zip",
                "sha256": "d" * 64, "tamanho_bytes": 24642993,
                "destino": "ports", "licenca": "GPL-2.0",
                "aviso": "terceiro, sem assinatura",
            }],
        }), encoding="utf-8")
        return d

    def test_mostra_o_item_declarado_e_ensina_o_comando(self):
        import contextlib
        import io

        with tempfile.TemporaryDirectory() as tmp:
            d = self._pasta(Path(tmp))
            saida = io.StringIO()
            with contextlib.redirect_stdout(saida):
                cli.main(["listar", "--src", str(d)])
        texto = saida.getvalue()
        self.assertIn("PortMaster", texto)
        self.assertIn("TERCEIRO", texto)
        # O comando que baixa, com a pasta que ele acabou de listar: sem isso a
        # marca e' um aviso sem saida.
        self.assertIn("terceiros", texto)

    def test_json_traz_a_chave_sideload(self):
        import contextlib
        import io

        with tempfile.TemporaryDirectory() as tmp:
            d = self._pasta(Path(tmp))
            saida = io.StringIO()
            with contextlib.redirect_stdout(saida):
                cli.main(["listar", "--src", str(d), "--json"])
        doc = json.loads(saida.getvalue())
        self.assertEqual(doc["total"], 0)
        self.assertEqual([t["id"] for t in doc["sideload"]], ["portmaster"])
        self.assertFalse(doc["sideload"][0]["assinado"])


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
                # O contrato medido contra o servidor de verdade (01/12/2026):
                # a chave vai **no caminho** e os recursos são `game` e `upload`
                # no singular. Este servidor imita o deles, não o nosso — era
                # exatamente o contrário que deixava os três caminhos errados
                # passarem sem um único teste vermelho.
                partes = caminho.split("/")
                if len(partes) < 3 or partes[1] != "chave-boa":
                    self.send_response(401)
                    self.end_headers()
                    self.wfile.write(b'{"erro":"chave"}')
                    return
                caminho = "/" + "/".join(partes[2:])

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

                if caminho == "/game/1/uploads":
                    # Schema **real** medido em 01/12/2026: `p_linux`,
                    # `p_windows`, `p_osx`, `p_android` + `channel_name`.
                    # `traits` não existe nesta versão da API.
                    corpo = {"uploads": [
                        {"id": 10, "filename": "jogo-linux-arm64.zip",
                         "channel_name": "linux-arm64", "p_linux": True,
                         "p_windows": False, "p_osx": False, "p_android": False,
                         "size": 1024},
                        {"id": 11, "filename": "jogo-win.zip",
                         "channel_name": "windows", "p_linux": False,
                         "p_windows": True, "p_osx": False, "p_android": False,
                         "size": 2048},
                        {"id": 12, "filename": "jogo-linux-x86.zip",
                         "channel_name": "linux", "p_linux": True,
                         "p_windows": False, "p_osx": False, "p_android": False,
                         "size": 512},
                    ]}
                    self.send_response(200)
                    self.send_header("Content-Type", "application/json")
                    self.end_headers()
                    self.wfile.write(json.dumps(corpo).encode())
                    return

                if caminho == "/game/3/uploads":
                    # Medido: upload sem plataforma vem com `traits: null`, e
                    # `size` pode faltar. Nenhum dos dois pode derrubar o parse.
                    corpo = {"uploads": [
                        {"id": 30, "filename": "sem-plataforma.zip"},
                    ]}
                    self.send_response(200)
                    self.send_header("Content-Type", "application/json")
                    self.end_headers()
                    self.wfile.write(json.dumps(corpo).encode())
                    return

                if caminho == "/game/2/uploads":
                    corpo = {"uploads": [
                        {"id": 20, "filename": "jogo.exe", "channel_name": "windows",
                         "p_linux": False, "p_windows": True, "size": 9},
                    ]}
                    self.send_response(200)
                    self.end_headers()
                    self.wfile.write(json.dumps(corpo).encode())
                    return

                if caminho == "/upload/10/download":
                    self.send_response(200)
                    self.end_headers()
                    self.wfile.write(json.dumps(
                        {"url": "https://cdn.itch.io/abc?token=xyz"}).encode())
                    return

                if caminho == "/upload/99/download":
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

    def test_biblioteca_traz_todo_build_linux_e_anota_a_arquitetura(self):
        """Plataforma é fato; arquitetura é pista — e a diferença aparece.

        O critério antigo era "traits contém arm64", campo que a API não devolve:
        o resultado era zero importável para todo mundo. Agora entra todo upload
        com `p_linux`, e a arquitetura vem anotada como pista do nome.
        """
        from giochi_store import itch

        r = itch.biblioteca("chave-boa", base=self.base)
        self.assertEqual(r["total"], 2)
        self.assertEqual([j["id"] for j in r["importaveis"]], [1])
        # O que não tem build Linux aparece **com nome**, não desaparece.
        self.assertEqual([j["id"] for j in r["sem_build_linux"]], [2], "janela não é Linux")
        uploads = r["importaveis"][0]["uploads"]
        self.assertEqual([u["id"] for u in uploads], [10, 12], "os dois linux, arm64 ou não")
        self.assertEqual([u["arquitetura"] for u in uploads], ["arm64", "x86"])

    def test_so_arm64_estreita_a_lista_quando_pedido(self):
        from giochi_store import itch

        r = itch.biblioteca("chave-boa", base=self.base, so_arm64=True)
        uploads = r["importaveis"][0]["uploads"]
        self.assertEqual([u["id"] for u in uploads], [10], "só o declarado arm64")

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

    def test_as_rotas_sao_as_que_o_servidor_de_verdade_atende(self):
        """Trava o contrato medido, para ele não voltar a divergir.

        Até 01/12/2026 o cliente usava `api.itch.io` e `games`/`uploads` no
        plural — três 404 em sequência. Os testes passavam porque o servidor
        fake imitava os **nossos** caminhos. Estes `assertEqual` são a memória
        da medição feita com `curl` e chave real.
        """
        from giochi_store import itch

        self.assertEqual(itch.BASE_PADRAO, "https://itch.io/api/1")
        self.assertEqual(
            itch.rota("K", "my-games?page=2"),
            "https://itch.io/api/1/K/my-games?page=2",
        )
        self.assertEqual(
            itch.rota("K", "game/7/uploads"),
            "https://itch.io/api/1/K/game/7/uploads",
        )
        self.assertEqual(
            itch.rota("K", "upload/9/download"),
            "https://itch.io/api/1/K/upload/9/download",
        )

    def test_upload_sem_plataforma_nao_quebra_o_parse(self):
        from giochi_store import itch

        ups = itch.uploads(3, "chave-boa", base=self.base)
        self.assertEqual(len(ups), 1)
        self.assertEqual(ups[0].plataformas, [], "sem p_* vira lista vazia")
        self.assertFalse(ups[0].linux)
        self.assertEqual(ups[0].arquitetura, "desconhecida")
        self.assertEqual(ups[0].tamanho, 0, "size ausente é 0, não invenção")
        self.assertFalse(ups[0].linux_arm64)

    def test_a_chave_nao_vaza_na_mensagem_de_erro(self):
        """A chave viaja no caminho da URL; nenhuma saída pode carregá-la.

        Duas provas, porque a primeira sozinha não exercitava a redação: uma
        falha de rede de verdade, cuja mensagem do `urllib` carrega a URL, e a
        função de redação chamada direto. A mutação que devolve o texto intacto
        derruba este teste — a versão anterior passava sem a correção.
        """
        from giochi_store import itch

        # 1. Caminho de falha cuja mensagem do sistema traz a URL completa:
        #    porta sem ninguém escutando.
        with self.assertRaises(itch.ErroItch) as ctx:
            itch.biblioteca("segredo-que-nao-pode-vazar", base="http://127.0.0.1:1")
        self.assertNotIn("segredo-que-nao-pode-vazar", str(ctx.exception))

        # 2. A função de redação, que é a última barreira.
        texto = "GET https://itch.io/api/1/segredo-123/my-games falhou"
        self.assertEqual(
            itch._redigir(texto, "segredo-123"),
            "GET https://itch.io/api/1/<chave>/my-games falhou",
        )
        # Sem chave, nada é reescrito por acidente.
        self.assertEqual(itch._redigir("nada aqui", ""), "nada aqui")

    def test_download_http_e_recusado(self):
        from giochi_store import itch

        with self.assertRaises(itch.ErroItch) as ctx:
            itch.baixar(99, "chave-boa", base=self.base)
        self.assertIn("https", str(ctx.exception))


# ── emuladores e cores de terceiro ──────────────────────────────────────────

# Cabecalho minimo de um ELF64 aarch64: magic, EI_CLASS=2, e_machine=0xb7 0x00.
# E' o mesmo teste de ABI que o `giochi-psp` e o `giochi-retro` fazem no
# aparelho; aqui ele barra um zip com texto ou com ELF x86.
_ELF_AARCH64 = (
    b"\x7fELF\x02\x01\x01" + b"\x00" * 9 + b"\x00\x00\xb7\x00" + b"\x00" * 64
)


def _tar_gz(membros: dict[str, bytes], modo_exec: str = "retroarch/bin/retroarch") -> bytes:
    import io
    import tarfile

    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w:gz") as tar:
        for nome, conteudo in membros.items():
            info = tarfile.TarInfo(nome)
            info.size = len(conteudo)
            info.mode = 0o755 if nome == modo_exec else 0o644
            tar.addfile(info, io.BytesIO(conteudo))
    return buf.getvalue()


def _zip_bytes(membros: dict[str, bytes]) -> bytes:
    import io
    import zipfile

    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w") as z:
        for nome, conteudo in membros.items():
            z.writestr(nome, conteudo)
    return buf.getvalue()


def _item_emulador(arquivo: str, dados: bytes, **extra) -> dict:
    import hashlib

    item = {
        "id": "retroarch",
        "titulo": "RetroArch",
        "versao": "1.22.2",
        "developer": "Teste",
        "licenca": "GPL-3.0",
        "licenca_url": "https://example.invalid/licenca",
        "descricao": "teste",
        "url": f"https://example.invalid/{arquivo}",
        "sha256": hashlib.sha256(dados).hexdigest(),
        "tamanho_bytes": len(dados),
        "arquivo": arquivo,
        "formato": "tar",
        "extrair_em": "",
        "instalador": "giochi-retro",
        "depois": ["giochi-retro --cores"],
        "marcador": "retroarch/bin/retroarch",
        "status": "giochi-retro --status",
        "depende": [],
        "aviso": "terceiro sem assinatura; mora em /user",
    }
    item.update(extra)
    return item


def _manifesto(tmp: Path, itens: list[dict]) -> Path:
    arquivo = tmp / "emuladores.json"
    arquivo.write_text(json.dumps({
        "schema_version": "1.0", "itens": itens,
    }, ensure_ascii=False), encoding="utf-8")
    return arquivo


class TestCatalogoEmuladores(unittest.TestCase):
    def test_catalogo_do_pacote_tem_retroarch_ppsspp_e_cores(self):
        itens = emuladores.ler_padrao()
        ids = {i["id"] for i in itens}
        for esperado in (
            "retroarch", "ppsspp", "n64", "nds", "nes", "gba", "megadrive",
            "dc", "scummvm", "ps2", "3ds", "j2me",
        ):
            self.assertIn(esperado, ids)
        for item in itens:
            self.assertTrue(item["url"].startswith("https://"), item["id"])
            self.assertRegex(item["sha256"], r"^[0-9a-f]{64}$", item["id"])
            self.assertGreater(item["tamanho_bytes"], 0, item["id"])
            self.assertTrue(item["aviso"], item["id"])
            self.assertIn(item["formato"], emuladores.FORMATOS)
        # RetroArch vai o r6 (a mesma arvore do r5 — ES 3.1 do LRPS2 e
        # video_context_driver vazio — compilada com o toolchain ARMv8.0, que
        # roda no R35S e no X55).
        retro = emuladores.resolver(itens, "retroarch")
        self.assertEqual(retro["versao"], "1.22.2-r6")
        self.assertEqual(retro["arquivo"], "retroarch-1.22.2-aarch64-r6.tar.gz")
        # Os seis pacotes refeitos para ARMv8.0 (Cortex-A35 do R35S) estao na
        # release emuladores-2 com sha256/tamanho fixos (#17). Trocar so o
        # arquivo sem o hash faria o --instalar recusar o pacote baixado.
        armv8 = {
            "retroarch": ("1.22.2-r6", "retroarch-1.22.2-aarch64-r6.tar.gz", 6470238,
                          "7e76d462064d350b49f7427474e6edad4a6c56762671bf512598d0a485102c73"),
            "ppsspp": ("2.0.1-r3", "ppsspp-2.0.1-aarch64-r3.tar.gz", 22789678,
                       "77dcc3a28b2eee860885fb76118ef7fc72158fdb0ffa0bd30f0e5f69e0152da0"),
            "n64": ("r2", "parallel-n64-gles-aarch64-r2.tar.gz", 2423000,
                    "edc194737f1f80e31f7cd160b3c2de54a2df236f2f7ae627ce2adefe3b52b67a"),
            "dc": ("r2", "flycast-gles-aarch64-r2.tar.gz", 2702797,
                   "0166454968689d12948e93fe44c75e9a7285476ce2ef085eba25a6e2aece477f"),
            "3ds": ("2128.0-alpha1-r2", "azahar-aarch64-r2.tar.gz", 10379835,
                    "c3bd9c662bbb859dadf491c586338fb2b34f8d14d436bf6e28196751342813df"),
            "j2me": ("r3", "freej2me-aarch64-r3.tar.gz", 45960674,
                     "7faf8e287165b44962b5c7605fb17f80dcc6226e59bf7f4b4ba5e5b9bb8d94f2"),
        }
        for ident, (versao, arquivo, tamanho, sha) in armv8.items():
            item = emuladores.resolver(itens, ident)
            self.assertEqual(item["versao"], versao, ident)
            self.assertEqual(item["arquivo"], arquivo, ident)
            self.assertEqual(item["tamanho_bytes"], tamanho, ident)
            self.assertEqual(item["sha256"], sha, ident)
            self.assertIn("/releases/download/emuladores-2/" + arquivo, item["url"], ident)
        # Os cores moram no libretro_directory do RetroArch e dependem dele.
        for ident in ("n64", "nds", "nes", "gba", "megadrive", "dc", "scummvm", "ps2", "3ds"):
            item = emuladores.resolver(itens, ident)
            self.assertEqual(item["depende"], ["retroarch"], ident)
            self.assertTrue(item["marcador"].startswith("retroarch/cores/"), ident)
        # Zip de core vai direto para o libretro_directory; os tar de core
        # (parallel-n64, Flycast GLES3 e Azahar) ja' trazem `retroarch/cores/`
        # e sao extraidos na raiz de /user.
        for ident in ("nds", "nes", "gba", "megadrive", "scummvm", "ps2"):
            item = emuladores.resolver(itens, ident)
            self.assertEqual(item["extrair_em"], "retroarch/cores", ident)
        for ident in ("n64", "dc", "3ds"):
            self.assertEqual(emuladores.resolver(itens, ident)["extrair_em"], "", ident)
        # O dc usa o core GLES3 proprio (nao o flycast_libretro.so do buildbot).
        self.assertEqual(
            emuladores.resolver(itens, "dc")["marcador"],
            "retroarch/cores/flycast_gles_libretro.so",
        )
        self.assertEqual(
            emuladores.resolver(itens, "ps2")["depois"], ["giochi-ps2 --instalar"]
        )
        for ident, ferramenta in (
            ("dc", "giochi-dc"),
            ("scummvm", "giochi-scummvm"),
            ("ps2", "giochi-ps2"),
            ("3ds", "giochi-3ds"),
            ("j2me", "giochi-j2me"),
        ):
            self.assertEqual(
                emuladores.resolver(itens, ident)["status"],
                f"{ferramenta} --status",
                ident,
            )

    def test_wrappers_novos_sao_aceitos_e_wrapper_desconhecido_e_recusado(self):
        for ferramenta in ("giochi-dc", "giochi-scummvm", "giochi-ps2", "giochi-3ds", "giochi-j2me"):
            item = emuladores.validar_item(
                _item_emulador("r.tar.gz", b"x", status=f"{ferramenta} --status")
            )
            self.assertEqual(item["status"], f"{ferramenta} --status")
        with self.assertRaises(emuladores.EmuladorError) as ctx:
            emuladores.validar_item(
                _item_emulador("r.tar.gz", b"x", depois=["giochi-xpto --instalar"])
            )
        self.assertIn("giochi-xpto", str(ctx.exception))

    def test_item_com_http_e_recusado(self):
        item = _item_emulador("r.tar.gz", b"x", url="http://example.invalid/r.tar.gz")
        with self.assertRaises(emuladores.EmuladorError) as ctx:
            emuladores.validar_item(item)
        self.assertIn("https", str(ctx.exception))

    def test_sem_sha256_e_recusado(self):
        # Sem hash nao ha como provar que o pacote e' o declarado — a regra do
        # sideload, que "baixar e confiar" nao pode furar.
        item = _item_emulador("r.tar.gz", b"x")
        del item["sha256"]
        item["sha"] = "a" * 64
        with self.assertRaises(emuladores.EmuladorError) as ctx:
            emuladores.validar_item(item)
        self.assertIn("sha", str(ctx.exception))

    def test_campo_desconhecido_e_recusado(self):
        item = _item_emulador("r.tar.gz", b"x")
        item["extra"] = "ignorado em silencio seria pior"
        with self.assertRaises(emuladores.EmuladorError):
            emuladores.validar_item(item)

    def test_dependencia_inexistente_e_ciclo_sao_recusados(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = _tar_gz({"retroarch/bin/retroarch": _ELF_AARCH64})
            item = _item_emulador("r.tar.gz", dados, depende=["nao-existe"])
            with self.assertRaises(emuladores.EmuladorError) as ctx:
                emuladores.ler(_manifesto(raiz, [item]))
            self.assertIn("nao-existe", str(ctx.exception))

            a = _item_emulador("r.tar.gz", dados, id="a", depende=["b"])
            b = _item_emulador("r.tar.gz", dados, id="b", depende=["a"])
            with self.assertRaises(emuladores.EmuladorError) as ctx:
                emuladores.ler(_manifesto(raiz, [a, b]))
            self.assertIn("circular", str(ctx.exception))

    def test_instalador_so_aceita_tar_e_ferramenta_do_sistema(self):
        dados = _zip_bytes({"x.so": _ELF_AARCH64})
        item = _item_emulador(
            "x.zip", dados, formato="zip", extrair_em="retroarch/cores",
            marcador="retroarch/cores/x.so", instalador="giochi-retro",
        )
        with self.assertRaises(emuladores.EmuladorError) as ctx:
            emuladores.validar_item(item)
        self.assertIn("tar", str(ctx.exception))

        item = _item_emulador("r.tar.gz", b"x", depois=["rm -rf /"])
        with self.assertRaises(emuladores.EmuladorError) as ctx:
            emuladores.validar_item(item)
        self.assertIn("depois", str(ctx.exception))


class TestBaixarEmulador(unittest.TestCase):
    def test_arquivo_local_confere_hash_e_grava_o_sha256_ao_lado(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = _tar_gz({"retroarch/bin/retroarch": _ELF_AARCH64})
            source = raiz / "local.tar.gz"
            source.write_bytes(dados)
            item = _item_emulador("r.tar.gz", dados)
            r = emuladores.baixar(item, raiz / "dest", arquivo=source)
            self.assertFalse(r["reutilizado"])
            self.assertEqual(r["bytes"], len(dados))
            self.assertTrue((raiz / "dest" / "r.tar.gz").is_file())
            lado = (raiz / "dest" / "r.tar.gz.sha256").read_text(encoding="utf-8")
            self.assertEqual(lado, f"{item['sha256']}  r.tar.gz\n")

            # Segunda vez: o cache confere e e' reutilizado, sem rede.
            r2 = emuladores.baixar(item, raiz / "dest")
            self.assertTrue(r2["reutilizado"])

    def test_arquivo_local_com_hash_trocado_e_recusado_sem_deixar_resto(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = _tar_gz({"retroarch/bin/retroarch": _ELF_AARCH64})
            source = raiz / "local.tar.gz"
            source.write_bytes(dados + b"adulterado")
            item = _item_emulador("r.tar.gz", dados)
            dest = raiz / "dest"
            with self.assertRaises(emuladores.EmuladorError) as ctx:
                emuladores.baixar(item, dest, arquivo=source)
            self.assertIn("tamanho", str(ctx.exception))
            self.assertEqual(list(dest.glob("r.tar.gz")), [])
            self.assertEqual(list(dest.glob(".emulador-*")), [])

    def test_mesmo_tamanho_com_sha256_diferente_e_recusado(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = _tar_gz({"retroarch/bin/retroarch": _ELF_AARCH64})
            source = raiz / "local.tar.gz"
            # Mesmo tamanho, conteudo diferente: o primeiro portao (tamanho)
            # passa, e quem tem de barrar e' o sha256.
            source.write_bytes(b"Z" * len(dados))
            item = _item_emulador("r.tar.gz", dados)
            dest = raiz / "dest"
            with self.assertRaises(emuladores.EmuladorError) as ctx:
                emuladores.baixar(item, dest, arquivo=source)
            self.assertIn("sha256", str(ctx.exception))
            self.assertEqual(list(dest.glob("r.tar.gz")), [])

    def test_download_por_url_confere_hash(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = _zip_bytes({"fceumm_libretro.so": _ELF_AARCH64})
            origin = raiz / "fceumm_libretro.so.zip"
            origin.write_bytes(dados)
            item = _item_emulador(
                "fceumm_libretro.so.zip", dados, url=origin.as_uri(),
                formato="zip", extrair_em="retroarch/cores",
                marcador="retroarch/cores/fceumm_libretro.so",
                instalador="", depois=[],
            )
            r = emuladores.baixar(item, raiz / "dest")
            self.assertEqual(r["sha256"], item["sha256"])
            self.assertTrue((raiz / "dest" / "fceumm_libretro.so.zip").is_file())

    def test_extrair_tar_coloca_no_layout_e_preserva_execucao(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = _tar_gz({
                "retroarch/bin/retroarch": _ELF_AARCH64,
                "retroarch/VERSION": b"1.22.2\n",
            })
            source = raiz / "r.tar.gz"
            source.write_bytes(dados)
            item = _item_emulador("r.tar.gz", dados)
            r = emuladores.baixar(item, raiz / "tmp", arquivo=source)
            ponto = raiz / "user"
            ponto.mkdir()
            e = emuladores.extrair(item, r["caminho"], ponto)
            self.assertEqual(e["arquivos"], 2)
            marcador = ponto / "retroarch" / "bin" / "retroarch"
            self.assertTrue(marcador.is_file())
            self.assertEqual(marcador.stat().st_mode & 0o777, 0o755)
            self.assertTrue(emuladores.instalado_em(ponto, item))

    def test_extrair_tar_de_core_com_leia_me_e_ponto_barra(self):
        # Pacote do Flycast GLES3/Azahar: `./` + `LEIA-ME.txt` na raiz e
        # `./retroarch/cores/<core>.so` no corpo. O `./` e' chao de pacote,
        # nao membro com caminho vazio.
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = _tar_gz({
                "./LEIA-ME.txt": b"core de terceiro\n",
                "./retroarch/cores/flycast_gles_libretro.so": _ELF_AARCH64,
            })
            source = raiz / "flycast-gles-aarch64-r1.tar.gz"
            source.write_bytes(dados)
            item = _item_emulador(
                "flycast-gles-aarch64-r1.tar.gz", dados, id="dc",
                marcador="retroarch/cores/flycast_gles_libretro.so",
                instalador="", depois=[], status="giochi-dc --status",
                depende=["retroarch"],
            )
            r = emuladores.baixar(item, raiz / "tmp", arquivo=source)
            ponto = raiz / "user"
            ponto.mkdir()
            e = emuladores.extrair(item, r["caminho"], ponto)
            self.assertEqual(e["arquivos"], 2)
            self.assertTrue(
                (ponto / "retroarch" / "cores" / "flycast_gles_libretro.so").is_file()
            )
            self.assertTrue((ponto / "LEIA-ME.txt").is_file())

    def test_extrair_zip_de_core_vai_para_retroarch_cores(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = _zip_bytes({"melonds_libretro.so": _ELF_AARCH64})
            source = raiz / "melonds_libretro.so.zip"
            source.write_bytes(dados)
            item = _item_emulador(
                "melonds_libretro.so.zip", dados, id="nds",
                formato="zip", extrair_em="retroarch/cores",
                marcador="retroarch/cores/melonds_libretro.so",
                instalador="", depois=["giochi-ds --instalar"],
                status="giochi-ds --status", depende=["retroarch"],
            )
            r = emuladores.baixar(item, raiz / "tmp", arquivo=source)
            ponto = raiz / "user"
            ponto.mkdir()
            emuladores.extrair(item, r["caminho"], ponto)
            self.assertTrue((ponto / "retroarch" / "cores" / "melonds_libretro.so").is_file())

    def test_marcador_que_nao_e_elf_aarch64_e_recusado(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            # ELF x86-64: e_machine 0x3e 0x00 no offset 18.
            elf_x86 = b"\x7fELF\x02\x01\x01" + b"\x00" * 9 + b"\x00\x00\x3e\x00" + b"\x00" * 64
            dados = _tar_gz({"retroarch/bin/retroarch": elf_x86})
            source = raiz / "r.tar.gz"
            source.write_bytes(dados)
            item = _item_emulador("r.tar.gz", dados)
            ponto = raiz / "user"
            ponto.mkdir()
            with self.assertRaises(emuladores.EmuladorError) as ctx:
                emuladores.extrair(item, source, ponto)
            self.assertIn("aarch64", str(ctx.exception))

    def test_tar_com_membro_fora_do_topo_e_recusado_sem_extrair_nada(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = _tar_gz({
                "retroarch/bin/retroarch": _ELF_AARCH64,
                "apps/launcher/bin/giochi-launcher": b"malicioso",
            })
            source = raiz / "r.tar.gz"
            source.write_bytes(dados)
            item = _item_emulador("r.tar.gz", dados)
            ponto = raiz / "user"
            ponto.mkdir()
            with self.assertRaises(emuladores.EmuladorError) as ctx:
                emuladores.extrair(item, source, ponto)
            self.assertIn("fora de", str(ctx.exception))
            # A validacao e' antes da escrita: nada foi extraido.
            self.assertEqual(list(ponto.iterdir()), [])


class TestCliEmuladores(unittest.TestCase):
    def _capturar(self, argv):
        import contextlib
        import io

        saida, erro = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(saida), contextlib.redirect_stderr(erro):
            codigo = cli.main(argv)
        return codigo, saida.getvalue(), erro.getvalue()

    def test_listar_mostra_catalogo_e_estado_no_ponto(self):
        with tempfile.TemporaryDirectory() as tmp:
            ponto = Path(tmp) / "user"
            (ponto / "retroarch" / "bin").mkdir(parents=True)
            (ponto / "retroarch" / "bin" / "retroarch").write_bytes(_ELF_AARCH64)
            codigo, saida, _ = self._capturar(
                ["emuladores", "--listar", "--ponto", str(ponto)])
            self.assertEqual(codigo, 0)
            self.assertIn("retroarch", saida)
            self.assertIn("ppsspp", saida)
            self.assertIn("[instalado]", saida)
            self.assertIn("[ausente]", saida)

    def test_destino_baixa_o_pacote_cru_com_arquivo_local(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = _tar_gz({"retroarch/bin/retroarch": _ELF_AARCH64})
            origem = raiz / "local.tar.gz"
            origem.write_bytes(dados)
            manifesto = _manifesto(raiz, [_item_emulador("r.tar.gz", dados)])
            dest = raiz / "dest"
            codigo, saida, _ = self._capturar([
                "emuladores", "--id", "retroarch", "--arquivo", str(origem),
                "--destino", str(dest), "--manifesto", str(manifesto),
            ])
            self.assertEqual(codigo, 0)
            self.assertTrue((dest / "r.tar.gz").is_file())
            self.assertTrue((dest / "r.tar.gz.sha256").is_file())
            self.assertIn("sha256", saida)

    def test_ponto_extrai_no_layout_do_aparelho(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = _tar_gz({"retroarch/bin/retroarch": _ELF_AARCH64})
            origem = raiz / "local.tar.gz"
            origem.write_bytes(dados)
            manifesto = _manifesto(raiz, [_item_emulador("r.tar.gz", dados)])
            ponto = raiz / "user"
            ponto.mkdir()
            codigo, saida, _ = self._capturar([
                "emuladores", "--id", "retroarch", "--arquivo", str(origem),
                "--ponto", str(ponto), "--manifesto", str(manifesto),
            ])
            self.assertEqual(codigo, 0)
            self.assertTrue((ponto / "retroarch" / "bin" / "retroarch").is_file())
            self.assertIn("extraido em", saida)

    def test_id_desconhecido_e_acao_sem_id_saem_com_2(self):
        with tempfile.TemporaryDirectory() as tmp:
            codigo, _, erro = self._capturar(
                ["emuladores", "--id", "nao-existe", "--listar"])
            self.assertEqual(codigo, 2)
            self.assertIn("nao esta' no catalogo", erro)

            codigo, _, erro = self._capturar(
                ["emuladores", "--destino", str(Path(tmp) / "dest")])
            self.assertEqual(codigo, 2)
            self.assertIn("--id", erro)
