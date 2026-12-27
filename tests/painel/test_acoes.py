"""Testes das operações do painel, sem abrir socket.

O que se testa aqui é **o que acontece**, não o roteamento: classificar,
empacotar, listar. O `servidor.py` tem os seus próprios testes, e a separação
existe para que uma falha diga de que lado está o defeito.
"""

from __future__ import annotations

import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from giochi_forge.package import generate_keypair
from giochi_painel import acoes
from giochi_store import destino as giochi_store_destino

RAIZ = Path(__file__).resolve().parents[2]

# Fixtures, não apps publicados.
#
# Estes testes usavam dois apps do repositório. Isso acoplava o teste do painel
# ao catálogo: apagar um app jogava 12 testes para o vermelho sem nenhum defeito
# no painel. A fixture nativa
# (`forge.json` + metadata + capa + binário) e a fixture Godot (`project.godot`)
# exercitam os mesmos caminhos de código sem depender do que está publicado.
NATIVO = RAIZ / "tests" / "fixtures" / "app-nativo"
GODOT = RAIZ / "tests" / "fixtures" / "projeto-godot"


class TestAparelhos(unittest.TestCase):
    def test_lista_os_perfis_reais(self):
        perfis = acoes.aparelhos()
        ids = {p["id"] for p in perfis}
        # Os aparelhos medidos em hardware precisam estar na lista: são eles que
        # dão sentido ao painel. Um perfil inventado aqui reprovaria app bom.
        self.assertIn("x55", ids)
        self.assertIn("x35h", ids)

    def test_mostra_o_display_utilizavel_e_nao_so_o_painel(self):
        # O X55 tem painel 720x1280 e roda paisagem 1280x720. Comparar um jogo
        # 1280x720 com o painel cru o reprovaria — foi um bug real do forge.
        por_id = {p["id"]: p for p in acoes.aparelhos()}
        x55 = por_id["x55"]
        self.assertEqual(x55["display"], "720x1280")
        self.assertEqual(x55["utilizavel"], "1280x720")

    def test_godot_runtime_distingue_ausente_de_nao_medido(self):
        # `False` = medido e não tem; `None` = não medido. Colapsar os dois em
        # "falso" reprovaria app num aparelho que ninguém testou.
        valores = {p["godot_runtime"] for p in acoes.aparelhos()}
        self.assertIn(False, valores)


class TestClassificar(unittest.TestCase):
    def test_volley_e_compativel_com_o_x55(self):
        r = acoes.classificar(str(NATIVO), "x55")
        self.assertTrue(r["permitido"], r["problemas"])
        self.assertEqual(r["aparelho"], "x55")
        self.assertEqual(r["origem"], "forge.json")

    def test_spacewar_e_recusado_onde_nao_ha_runtime_godot(self):
        # O jogo é Godot e o X55 não tem Godot: dizer "compatível" seria a
        # mentira mais cara do projeto, porque o usuário descobriria no aparelho.
        r = acoes.classificar(str(GODOT), "x55")
        self.assertFalse(r["permitido"])
        self.assertTrue(r["problemas"])

    def test_aparelho_desconhecido_e_erro_de_entrada(self):
        with self.assertRaises(acoes.ErroDeAcao):
            acoes.classificar(str(NATIVO), "nao-existe")

    def test_pasta_sem_metadata_nao_e_app(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(acoes.ErroDeAcao):
                acoes.classificar(tmp, "x55")

    def test_pasta_inexistente_e_erro_claro(self):
        with self.assertRaises(acoes.ErroDeAcao) as ctx:
            acoes.classificar("/nao/existe/em/lugar/nenhum", "x55")
        self.assertIn("não encontrada", str(ctx.exception))

    def test_sem_forge_json_nao_classifica_em_silencio(self):
        # Sem requisitos declarados o classificador não tem o que comparar.
        # Devolver "compatível" seria absurdo; o painel precisa dizer isso.
        with tempfile.TemporaryDirectory() as tmp:
            pasta = Path(tmp) / "app"
            pasta.mkdir()
            (pasta / "metadata.json").write_text(
                json.dumps({"title": "X", "version": "1.0.0"}), encoding="utf-8"
            )
            with self.assertRaises(acoes.ErroDeAcao) as ctx:
                acoes.classificar(str(pasta), "x55")
            self.assertIn("forge.json", str(ctx.exception))


class TestEmpacotar(unittest.TestCase):
    def test_empacota_sem_chave(self):
        with tempfile.TemporaryDirectory() as tmp:
            r = acoes.empacotar(str(NATIVO), tmp)
            self.assertTrue(Path(r["arquivo"]).is_file())
            self.assertEqual(r["bytes"], Path(r["arquivo"]).stat().st_size)
            self.assertFalse(r["assinado"])

    def test_empacota_e_assina(self):
        with tempfile.TemporaryDirectory() as tmp:
            saida = Path(tmp) / "out"
            priv, _ = generate_keypair(Path(tmp) / "chaves")
            r = acoes.empacotar(str(NATIVO), str(saida), str(priv))
            self.assertTrue(r["assinado"])
            pacote = Path(r["arquivo"])
            self.assertTrue(Path(r["arquivo"] + ".sig").is_file())
            self.assertTrue(Path(r["arquivo"] + ".manifest.json").is_file())
            self.assertTrue(pacote.is_file())

    def test_manifesto_leva_a_versao_e_aponta_o_arquivo_sig(self):
        # Regressão de 06/11/2026: o painel chamava `sign_package` sem `version`
        # e recebia TypeError — o pacote saía sem manifesto. E o manifesto tem
        # de apontar o `.sig`, no formato herdado do antecessor; assinatura em
        # base64 dentro do manifesto era um segundo formato, incompatível.
        with tempfile.TemporaryDirectory() as tmp:
            saida = Path(tmp) / "out"
            priv, _ = generate_keypair(Path(tmp) / "chaves")
            r = acoes.empacotar(str(NATIVO), str(saida), str(priv))
            manifesto = json.loads(
                Path(r["arquivo"] + ".manifest.json").read_text(encoding="utf-8")
            )
            self.assertEqual(manifesto["version"], "1.0.0")
            self.assertEqual(manifesto["signature"], "app-nativo.giochi.sig")
            self.assertEqual(manifesto["sha256"], r["sha256"])

    def test_a_assinatura_tem_64_bytes_crus(self):
        # 64 é o tamanho do Ed25519. Gravar base64 em texto dá 89 bytes e o
        # `openssl pkeyutl -verify -rawin -sigfile` recusa.
        #
        # Não se testa "não contém \n": uma assinatura **binária** contém o byte
        # 0x0A por acaso em ~22% das vezes (1 - (255/256)**64), e o teste
        # falharia sem haver defeito. Teste probabilístico é bug de teste — o
        # tamanho é a prova, e é determinístico.
        with tempfile.TemporaryDirectory() as tmp:
            saida = Path(tmp) / "out"
            priv, _ = generate_keypair(Path(tmp) / "chaves")
            r = acoes.empacotar(str(NATIVO), str(saida), str(priv))
            sig = Path(r["arquivo"] + ".sig").read_bytes()
            self.assertEqual(len(sig), 64, "base64 em texto daria 89 bytes")

    def test_chave_inexistente_e_erro_de_entrada_nao_de_servidor(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(acoes.ErroDeAcao) as ctx:
                acoes.empacotar(str(NATIVO), tmp, "/nao/existe.pem")
            self.assertIn("chave", str(ctx.exception).lower())

    def test_pacote_e_reproduzivel(self):
        # Mesmo conteúdo, mesmo sha256 — é o que permite a assinatura
        # identificar o conteúdo em vez de identificar o momento do build.
        with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
            r1 = acoes.empacotar(str(NATIVO), a)
            r2 = acoes.empacotar(str(NATIVO), b)
            self.assertEqual(r1["sha256"], r2["sha256"])


class TestPacotes(unittest.TestCase):
    def test_lista_o_que_esta_na_pasta(self):
        with tempfile.TemporaryDirectory() as tmp:
            acoes.empacotar(str(NATIVO), tmp)
            r = acoes.pacotes(tmp)
            self.assertEqual(len(r["pacotes"]), 1)
            item = r["pacotes"][0]
            self.assertEqual(item["id"], "app-nativo")
            self.assertEqual(item["versao"], "1.0.0")

    def test_pasta_inexistente_e_erro_de_entrada(self):
        with self.assertRaises(acoes.ErroDeAcao):
            acoes.pacotes("/nao/existe")

    def test_pacote_assinado_aparece_como_ok(self):
        with tempfile.TemporaryDirectory() as tmp:
            priv, _ = generate_keypair(Path(tmp) / "chaves")
            saida = Path(tmp) / "out"
            acoes.empacotar(str(NATIVO), str(saida), str(priv))
            r = acoes.pacotes(str(saida))
            self.assertTrue(r["pacotes"][0]["ok"], r["pacotes"][0]["motivo"])
            self.assertEqual(r["pacotes"][0]["origem"], "loja")
            self.assertTrue(r["pacotes"][0]["assinado"])

    def test_pacote_sem_sig_aparece_como_sideload(self):
        # O painel listava qualquer `.giochi` sem dizer de onde veio; um pacote
        # copiado de fora aparecia com o mesmo selo dos assinados.
        with tempfile.TemporaryDirectory() as tmp:
            acoes.empacotar(str(NATIVO), tmp)
            r = acoes.pacotes(tmp)
            self.assertEqual(r["pacotes"][0]["origem"], "sideload")
            self.assertFalse(r["pacotes"][0]["assinado"])


class TestDestinos(unittest.TestCase):
    def test_devolve_lista_e_resumo(self):
        r = acoes.destinos()
        self.assertIsInstance(r["destinos"], list)
        self.assertIn("resumo", r)

    def test_destino_traz_o_espaco_da_propria_particao(self):
        # O espaço é perguntado ao destino (`/user`), não a `/` (issue #8).
        r = acoes.destinos()
        for d in r["destinos"]:
            self.assertIn("livre_bytes", d)
            self.assertGreater(d["total_bytes"], 0)
            self.assertLessEqual(d["livre_bytes"], d["total_bytes"])


class TestFicha(unittest.TestCase):
    """A ficha lê o pacote de novo — e não inventa campo.

    A lista mostra o cartão; a ficha mostra o **manifesto** e os membros na
    ordem do contrato. Se ela lesse de outra fonte, existiria uma segunda
    verdade sobre o que o pacote contém.
    """

    def test_ficha_de_pacote_real_traz_manifesto_e_membros(self):
        import shutil
        with tempfile.TemporaryDirectory() as tmp:
            destino = Path(tmp) / "teste.giochi"
            # O pacote do `musica` é gerado pelo `empacotar.mjs` no CI; aqui basta
            # um tar mínimo com `metadata.json` na frente (a ordem é contrato).
            import io
            import tarfile
            dados = json.dumps({"title": "T", "version": "1.0.0", "entrypoint": "bin/x"}).encode()
            with tarfile.open(destino, "w") as tar:
                info = tarfile.TarInfo("metadata.json")
                info.size = len(dados)
                tar.addfile(info, io.BytesIO(dados))
                membro = tarfile.TarInfo("bin/x")
                membro.size = 3
                tar.addfile(membro, io.BytesIO(b"#!/\n"))

            f = acoes.ficha(str(destino))
            self.assertEqual(f["membros"][0], "metadata.json", "o manifesto vem primeiro")
            self.assertEqual(f["metadata"]["version"], "1.0.0")
            self.assertEqual(f["origem"], "sideload", "sem .sig não é pacote da loja")
            self.assertEqual(len(f["sha256"]), 64)

    def test_ficha_de_arquivo_corrompido_e_erro_de_entrada(self):
        with tempfile.TemporaryDirectory() as tmp:
            ruim = Path(tmp) / "ruim.giochi"
            ruim.write_bytes(b"isto nao e um tar")
            with self.assertRaises(acoes.ErroDeAcao) as ctx:
                acoes.ficha(str(ruim))
            self.assertIn("ilegível", str(ctx.exception))


class TestCaminhosRelativos(unittest.TestCase):
    """Caminho relativo é do **repositório**, não do cwd de quem abriu o painel.

    Medido em 01/12/2026: painel iniciado de `~/Downloads`, "Listar" com
    `dist/pacotes` respondia "pasta não encontrada" com a pasta existindo ao
    lado do código. O cwd do processo não é informação que o usuário vê.
    """

    def test_relativo_resolve_pela_raiz_do_repositorio(self):
        raiz = acoes.raiz_do_repo()
        self.assertIsNotNone(raiz, "o teste roda do repositório")
        with mock.patch.object(acoes, "raiz_do_repo", return_value=Path("/repo")):
            self.assertEqual(acoes._resolver("dist/pacotes"), Path("/repo/dist/pacotes"))

    def test_absoluto_nao_muda(self):
        with mock.patch.object(acoes, "raiz_do_repo", return_value=Path("/repo")):
            self.assertEqual(acoes._resolver("/tmp/x.giochi"), Path("/tmp/x.giochi"))

    def test_sem_repositorio_o_cwd_e_a_resposta_honesta(self):
        with mock.patch.object(acoes, "raiz_do_repo", return_value=None):
            self.assertEqual(acoes._resolver("dist/pacotes"), Path("dist/pacotes"))

    def test_erro_de_pasta_diz_onde_procurou(self):
        """Sem o caminho resolvido, "não encontrada" não distingue os dois casos."""
        with mock.patch.object(acoes, "raiz_do_repo", return_value=Path("/repo-x")):
            with self.assertRaises(acoes.ErroDeAcao) as ctx:
                acoes.pacotes("dist/nao-existe")
        self.assertIn("/repo-x", str(ctx.exception))


class TestSondaDoConsole(unittest.TestCase):
    """A leitura da sonda de SSH — sem aparelho na mesa.

    Tudo o que dá errado na descoberta é **formato**: `df` com colunas
    diferentes, imagem velha sem `build-info.txt`, `pidof` que não responde.
    """

    #: Resposta real do X55, medida em 01/12/2026 (só encurtada no commit).
    RESPOSTA = (
        "name=Giochi System\n"
        "device=powkiddy-x55\n"
        "device_name=Powkiddy X55\n"
        "arch=arm64\n"
        "version=main-2459559\n"
        "commit=2459559\n"
        "@@GIOCHI@@\n"
        "aarch64\n"
        "@@GIOCHI@@\n"
        "/dev/mmcblk1p3          718848      5824    713024   1% /user\n"
        "@@GIOCHI@@\n"
        "458\n"
    )

    def test_resposta_do_x55(self):
        d = acoes._interpretar_sonda(self.RESPOSTA)
        self.assertIsNotNone(d)
        self.assertEqual(d["device"], "powkiddy-x55")
        self.assertEqual(d["device_name"], "Powkiddy X55")
        self.assertEqual(d["arch"], "aarch64")
        self.assertEqual(d["build"], "main-2459559")
        self.assertEqual(d["livre_bytes"], 713024 * 1024)
        self.assertEqual(d["total_bytes"], 718848 * 1024)
        self.assertTrue(d["launcher"])

    def test_launcher_parado_nao_vira_verdadeiro(self):
        d = acoes._interpretar_sonda(self.RESPOSTA.replace("\n458\n", "\n0\n"))
        self.assertFalse(d["launcher"])

    def test_sem_device_nao_e_console(self):
        """Um SSH que responde outra coisa não pode virar 'console encontrado'."""
        self.assertIsNone(acoes._interpretar_sonda("Linux router 5.4\n@@GIOCHI@@\nx86_64\n@@GIOCHI@@\n@@GIOCHI@@\n1\n"))
        self.assertIsNone(acoes._interpretar_sonda(""))
        self.assertIsNone(acoes._interpretar_sonda("Permission denied (publickey)"))

    def test_df_ilegivel_nao_quebra_e_nao_inventa_espaco(self):
        d = acoes._interpretar_sonda(
            "device=x55\n@@GIOCHI@@\naarch64\n@@GIOCHI@@\n\n@@GIOCHI@@\n0\n"
        )
        self.assertIsNone(d["livre_bytes"])
        self.assertIsNone(d["total_bytes"])

    def test_sem_ssh_nao_derruba_a_descoberta_do_cartao(self):
        """Sem `ssh` (Windows sem o Recurso Opcional), cartão e MTP continuam valendo.

        Derrubar o pedido inteiro esconderia os dois caminhos que **funcionam**
        por causa de um que não existe naquela máquina.
        """
        with mock.patch.dict(os.environ, {"GIOCHI_DEVICE": ""}):
            with mock.patch.object(
                acoes, "_procurar_console",
                side_effect=acoes.ErroDeAcao("não achei o `ssh` no PATH"),
            ):
                r = acoes.consoles()
        self.assertEqual(r["consoles"], [])
        self.assertIn("ssh", r["aviso"])
        self.assertIn("cartoes", r, "o cartão tem de continuar sendo procurado")

    def test_candidatos_respeitam_a_ordem_e_o_ambiente(self):
        with mock.patch.dict(
            os.environ, {"GIOCHI_DEVICE": "10.0.0.9", "GIOCHI_CANDIDATOS": "10.0.0.9 10.0.0.8"}
        ):
            lista = acoes._candidatos_de_host("10.0.0.7")
        self.assertEqual(lista[0], "10.0.0.7", "o host do usuário vem primeiro")
        self.assertEqual(lista.count("10.0.0.9"), 1, "repetido não volta duas vezes")
        self.assertIn("10.0.0.8", lista)
        self.assertIn("10.55.0.2", lista, "o IP fixo do usb0 é sempre tentado")


class TestInstaladoNoConsole(unittest.TestCase):
    """Arquivo em `dist/pacotes` × diretório em `/user/apps`.

    Medido em 01/12/2026: o `supertuxkart.giochi` estava na pasta padrão desde o
    import e a pergunta foi "o jogo não aparece no launcher". Ele nunca tinha
    sido instalado — e a tela não tinha como mostrar a diferença.
    """

    def test_lista_os_slugs_e_nao_os_arquivos(self):
        saida = "arcade-volleyball\nterra-a-terraria-demake\n"
        with mock.patch.object(
            acoes.subprocess, "run",
            return_value=mock.Mock(returncode=0, stdout=saida, stderr=""),
        ):
            r = acoes.instalados_no_console("10.55.0.2")
        self.assertEqual(r["slugs"], ["arcade-volleyball", "terra-a-terraria-demake"])
        self.assertEqual(r["total"], 2)
        self.assertEqual(r["host"], "10.55.0.2")

    def test_ordem_do_comando_procura_diretorio_com_metadata(self):
        # A regra é a **mesma do launcher**: diretório com `metadata.json`.
        # Perguntar por `.giochi` responderia "instalado" para um arquivo que o
        # launcher nunca enxerga.
        with mock.patch.object(
            acoes.subprocess, "run",
            return_value=mock.Mock(returncode=0, stdout="", stderr=""),
        ) as run:
            acoes.instalados_no_console("10.55.0.2")
        comando = run.call_args[0][0]
        remoto = comando[-1]
        self.assertIn("metadata.json", remoto)
        self.assertNotIn(".giochi", remoto, "perguntou por arquivo, não por diretório")

    def test_sem_console_diz_que_nao_conferiu(self):
        """Console mudo **não** é "não instalado": leva a decisões diferentes."""
        with mock.patch.object(
            acoes.subprocess, "run",
            return_value=mock.Mock(returncode=255, stdout="", stderr="denied"),
        ):
            r = acoes.instalados_no_console("10.55.0.2")
        self.assertEqual(r["slugs"], [])
        self.assertEqual(r["host"], "")
        self.assertIn("erro", r)


class TestEspacoAntesDeEnviar(unittest.TestCase):
    """Recusar com números em vez de mover 800 MB para falhar no fim."""

    def _pacote_grande(self, dir_: Path, mib: int) -> Path:
        alvo = dir_ / "grande.giochi"
        # `truncate` evita escrever 800 MB de verdade: o tamanho é o que importa.
        with alvo.open("wb") as fh:
            fh.truncate(mib * 1024 * 1024)
        return alvo

    def test_pacote_maior_que_o_livre_e_recusado_com_os_numeros(self):
        with tempfile.TemporaryDirectory() as tmp:
            pacote = self._pacote_grande(Path(tmp), 800)
            with mock.patch.object(
                acoes, "espaco_no_console",
                return_value={"host": "10.55.0.2", "livre_bytes": 700 * 1024 * 1024,
                              "total_bytes": 702 * 1024 * 1024, "ponto": "/user"},
            ):
                with mock.patch.object(acoes, "raiz_do_repo", return_value=Path("/repo")):
                    with mock.patch.object(acoes, "_executar") as executar:
                        with self.assertRaises(acoes.ErroDeAcao) as ctx:
                            acoes.enviar(str(pacote), modo="ssh", host="10.55.0.2",
                                         aceitar_sideload=True)
            texto = str(ctx.exception)
            self.assertIn("não cabe", texto)
            self.assertIn("800.0 MiB", texto, "não disse o tamanho do pacote")
            self.assertIn("700.0 MiB", texto, "não disse o espaço livre")
            executar.assert_not_called()

    def test_espaco_desconhecido_nao_bloqueia(self):
        """`None` é "não sei", e recusar por falta de dado é pior que tentar."""
        with tempfile.TemporaryDirectory() as tmp:
            pacote = self._pacote_grande(Path(tmp), 1)
            with mock.patch.object(acoes, "espaco_no_console", return_value=None):
                with mock.patch.object(acoes, "raiz_do_repo", return_value=Path("/repo")):
                    with mock.patch.object(
                        acoes, "_executar", return_value={"ok": True, "modo": "ssh"}
                    ) as executar:
                        acoes.enviar(str(pacote), modo="ssh", host="10.55.0.2",
                                     aceitar_sideload=True)
            executar.assert_called_once()

    def test_modo_cartao_nao_confere_espaco_do_console(self):
        # Cartão é outro dispositivo: o espaço do /user do console não diz nada
        # sobre ele. Conferir ali seria medir o alvo errado.
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            pacote = self._pacote_grande(raiz, 1)
            (raiz / "cartao" / "games").mkdir(parents=True)
            alvo = giochi_store_destino.Destino(raiz / "cartao", "manual")
            with mock.patch.object(acoes, "espaco_no_console") as espaco:
                with mock.patch.object(acoes.destino_mod, "descobrir", return_value=alvo):
                    acoes.enviar(str(pacote), modo="cartao")
            espaco.assert_not_called()


class TestEsperaDoEnvio(unittest.TestCase):
    """O teto de 180 s deixou de servir quando o `/user` passou a ter 115 GiB.

    Enquanto o console tinha 702 MiB, pacote grande era recusado **antes** de
    sair (checagem de espaço), então o teto fixo nunca era exercitado. Com
    espaço, um jogo de 800 MiB passa: ~30 s de `scp` em USB 2.0 mais a extração
    no cartão SD.
    """

    def test_pacote_pequeno_mantem_o_piso(self):
        self.assertEqual(acoes._espera_para(80 * 1024 * 1024), 180.0)

    def test_pacote_grande_ganha_mais_tempo(self):
        espera = acoes._espera_para(803 * 1024 * 1024)
        self.assertGreater(espera, 180.0, "803 MiB com o mesmo teto do pacote de 80")
        self.assertLess(espera, 900.0, "espera absurda: erro para cima vira 'travou'")

    def test_cresce_com_o_tamanho(self):
        a = acoes._espera_para(500 * 1024 * 1024)
        b = acoes._espera_para(1500 * 1024 * 1024)
        self.assertGreater(b, a)

    def test_tamanho_desconhecido_nao_encurta_a_espera(self):
        self.assertEqual(acoes._espera_para(None), 180.0)
        self.assertEqual(acoes._espera_para(0), 180.0)
        self.assertEqual(acoes._espera_para(-1), 180.0)

    def test_o_envio_usa_o_tamanho_do_arquivo(self):
        """A espera é do **pacote**, não uma constante: ligar no chamador é o que
        faz o pacote grande ter tempo e o pequeno não esperar à toa."""
        with tempfile.TemporaryDirectory() as tmp:
            pacote = Path(tmp) / "x.giochi"
            pacote.write_bytes(b"x" * 1024)
            with mock.patch.object(acoes, "espaco_no_console", return_value=None):
                with mock.patch.object(acoes, "raiz_do_repo", return_value=Path("/repo")):
                    with mock.patch.object(
                        acoes, "_executar", return_value={"ok": True, "modo": "ssh"}
                    ) as executar:
                        acoes.enviar(str(pacote), modo="ssh", aceitar_sideload=True)
        self.assertEqual(executar.call_args.kwargs.get("tamanho_bytes"), 1024)


class TestPortMaster(unittest.TestCase):
    """O runtime **nao** se baixa, e a tela tem de dizer isso.

    A pergunta que gerou o botao (01/12/2026): "como consigo esse arquivo
    python3 + bubblewrap para por no /roms?". Nao existe arquivo — sao pacotes
    do Buildroot, e `/roms` no console e' symlink para `/user`. Se o painel
    tentasse baixar 24 MB para reprovar na extracao, a espera pareceria
    travamento e a causa continuaria invisivel.
    """

    def test_sem_runtime_recusa_antes_de_baixar_e_explica_o_build(self):
        with mock.patch.object(acoes, "raiz_do_repo", return_value=Path("/repo")):
            with mock.patch.object(
                acoes.subprocess, "run",
                return_value=mock.Mock(returncode=0, stdout="RUNTIME_FALTA\n", stderr=""),
            ) as run:
                with self.assertRaises(acoes.ErroDeAcao) as ctx:
                    acoes.portmaster_no_console("10.55.0.2")
        texto = str(ctx.exception)
        self.assertIn("GIOCHI_WITH_PORTMASTER", texto)
        self.assertIn("Buildroot", texto)
        # Nada foi baixado: o `subprocess.run` só rodou a sonda.
        self.assertEqual(run.call_count, 1)
        self.assertNotIn("aparelho.sh", " ".join(map(str, run.call_args[0][0])))

    def test_com_runtime_chama_o_aparelho_com_a_senha(self):
        def falso(comando, **kw):
            if "RUNTIME_OK" in " ".join(map(str, comando)):
                return mock.Mock(returncode=0, stdout="RUNTIME_OK\n", stderr="")
            return mock.Mock(returncode=0, stdout="instalado\n", stderr="")

        with mock.patch.object(acoes, "raiz_do_repo", return_value=Path("/repo")):
            with mock.patch.object(acoes.subprocess, "run", side_effect=falso) as run:
                r = acoes.portmaster_no_console("10.55.0.2", senha="segredo")
        self.assertTrue(r["ok"])
        comando = run.call_args[0][0]
        self.assertIn("aparelho.sh", " ".join(map(str, comando)))
        self.assertIn("portmaster", comando)
        # A senha vai por ambiente, nunca como argumento: `ps` é público no PC.
        self.assertNotIn("segredo", comando)

    def test_sem_repositorio_diz_por_que_nao_da(self):
        with mock.patch.object(acoes, "raiz_do_repo", return_value=None):
            with self.assertRaises(acoes.ErroDeAcao) as ctx:
                acoes.portmaster_no_console("10.55.0.2")
        self.assertIn(".pyz", str(ctx.exception))

    def test_estado_le_o_status_e_nao_inventa(self):
        saida = ("  PortMaster:  /user/ports/PortMaster\n"
                 "  sandbox:     /usr/bin/bwrap\n"
                 "  versao:      2026.11.17-0700\n"
                 "  estado:      pronto (com sandbox)\n")
        with mock.patch.object(
            acoes.subprocess, "run",
            return_value=mock.Mock(returncode=0, stdout=saida, stderr=""),
        ):
            r = acoes.estado_portmaster("10.55.0.2")
        self.assertTrue(r["instalado"])
        self.assertTrue(r["pronto"])
        self.assertEqual(r["versao"], "2026.11.17-0700")

    def test_console_mudo_nao_vira_instalado(self):
        with mock.patch.object(
            acoes.subprocess, "run",
            return_value=mock.Mock(returncode=255, stdout="", stderr="denied"),
        ):
            r = acoes.estado_portmaster("10.55.0.2")
        self.assertFalse(r["instalado"])
        self.assertIn("erro", r)


class TestAcessoPorSenha(unittest.TestCase):
    """Imagem recém-gravada não tem a chave — e `BatchMode=yes` proíbe pedir senha.

    Medido em 01/12/2026: depois de regravar o cartão, o painel dizia "nenhum
    console respondeu" com o aparelho a 0,5 s de distância. A tela mandava
    conferir o cabo, que estava plugado. O `aparelho.sh` já resolvia isso com
    `GIOCHI_SENHA`; o painel não tinha como receber a senha do usuário.
    """

    def test_sem_senha_usa_batch_mode(self):
        with mock.patch.object(acoes.subprocess, "run") as run:
            run.return_value = mock.Mock(returncode=255, stdout="", stderr="denied")
            acoes._ssh_correr("10.55.0.2", "echo oi")
        argv = run.call_args[0][0]
        self.assertIn("BatchMode=yes", argv, "sem senha o ssh ficaria esperando digitação")

    def test_com_senha_nao_usa_batch_mode(self):
        with mock.patch.object(acoes.subprocess, "run") as run:
            run.return_value = mock.Mock(returncode=0, stdout="", stderr="")
            acoes._ssh_correr("10.55.0.2", "echo oi", senha="giochi-dev")
        argv = run.call_args[0][0]
        self.assertNotIn("BatchMode=yes", argv, "BatchMode impede a autenticação por senha")

    def test_askpass_e_apagado_depois_do_uso(self):
        """Senha em disco é credencial que sobra — o temporário não pode ficar."""
        with mock.patch.object(acoes.shutil, "which", return_value=None):
            with mock.patch.object(acoes.subprocess, "run") as run:
                run.return_value = mock.Mock(returncode=0, stdout="", stderr="")
                acoes._ssh_correr("10.55.0.2", "echo oi", senha="segredo")
                ambiente = run.call_args.kwargs["env"]
                caminho = ambiente["SSH_ASKPASS"]
                self.assertEqual(ambiente["SSH_ASKPASS_REQUIRE"], "force")
                self.assertFalse(Path(caminho).exists(), "o arquivo com a senha ficou no disco")

    def test_consoles_diz_como_autenticou(self):
        saida = (
            "device=powkiddy-x55\n@@GIOCHI@@\naarch64\n@@GIOCHI@@\n"
            "/dev/mmcblk1p3 1000 10 990 1% /user\n@@GIOCHI@@\n0\n"
        )
        with mock.patch.object(acoes.subprocess, "run",
                               return_value=mock.Mock(returncode=0, stdout=saida, stderr="")):
            r = acoes.consoles(senha="giochi-dev")
        self.assertEqual(r["consoles"][0]["auth"], "senha",
                         "não disse que entrou por senha — o usuário não descobre que a chave falta")

    def test_senha_nao_vai_para_a_url(self):
        """Credencial em URL fica em histórico, log de proxy e `Referer`."""
        import inspect
        fonte = inspect.getsource(acoes.consoles)
        self.assertNotIn("subprocess.run(", fonte, "consoles deveria usar _ssh_correr")
        # e o servidor põe a senha no cabeçalho, não na query
        import giochi_painel.servidor as srv
        fonte_srv = inspect.getsource(srv.Handler.do_GET)
        self.assertIn("X-Giochi-Senha", fonte_srv)
        self.assertNotIn('query.get("senha")', fonte_srv)

    def test_preparar_sem_senha_ensina_o_que_falta(self):
        with self.assertRaises(acoes.ErroDeAcao) as ctx:
            acoes.preparar_acesso(senha="")
        self.assertIn("senha", str(ctx.exception))

    def test_preparar_sem_chave_publica_avisa_antes_da_rede(self):
        with mock.patch.object(acoes, "chaves_publicas_do_pc", return_value=[]):
            with mock.patch.object(acoes, "_ssh_correr") as ssh:
                with self.assertRaises(acoes.ErroDeAcao) as ctx:
                    acoes.preparar_acesso(senha="x")
        self.assertIn("ssh-keygen", str(ctx.exception))
        ssh.assert_not_called()

    def test_preparar_confere_pela_chave_e_nao_pela_senha(self):
        """Gravar e supor que funcionou é a ferramenta medindo a intenção.

        A primeira chamada (achar o console, com senha) responde; a segunda
        (conferir, **sem** senha) não. É o retrato de uma gravação que não pegou.
        """
        respostas = [{"host": "10.55.0.2", "device": "x55", "auth": "senha"}, None]
        with mock.patch.object(acoes, "chaves_publicas_do_pc", return_value=["ssh-ed25519 AAA x"]):
            with mock.patch.object(acoes, "_ssh_correr",
                                   return_value=mock.Mock(returncode=0, stdout="1\n", stderr="")):
                with mock.patch.object(
                    acoes, "_procurar_console", side_effect=respostas
                ) as conf:
                    r = acoes.preparar_acesso(senha="x", host="10.55.0.2")
        self.assertFalse(r["ok"], "disse que instalou sem conseguir entrar pela chave")
        self.assertTrue(any("ainda falha" in e for e in r["erros"]), r["erros"])
        # a conferência foi a segunda chamada, e sem senha
        self.assertEqual(conf.call_args_list[1].kwargs.get("senha", ""), "",
                         "conferiu com a senha em vez da chave")


class TestEnviar(unittest.TestCase):
    """O botão "Enviar" — e a diferença entre copiar e instalar.

    Copiar o `.giochi` para `<cartão>/games` **não instala**: o launcher procura
    diretórios em `/user/games`, e quem extrai é o aparelho. O painel oferece os
    dois modos e diz qual instala; estes testes prendem a distinção.
    """

    def _pacote(self, pasta: Path) -> Path:
        alvo = pasta / "app-teste.giochi"
        dados = json.dumps({
            "title": "App de Teste",
            "developer": "Teste",
            "version": "1.0.0",
            "arch": "aarch64",
            "runtime": "native",
            "entrypoint": "bin/app",
        }).encode("utf-8")
        import io
        import tarfile
        with tarfile.open(alvo, "w") as tar:
            info = tarfile.TarInfo("metadata.json")
            info.size = len(dados)
            tar.addfile(info, io.BytesIO(dados))
        return alvo

    def test_arquivo_que_nao_e_giochi_e_erro_de_entrada(self):
        with tempfile.TemporaryDirectory() as tmp:
            outro = Path(tmp) / "qualquer.zip"
            outro.write_bytes(b"x")
            with self.assertRaises(acoes.ErroDeAcao) as ctx:
                acoes.enviar(str(outro))
            self.assertIn(".giochi", str(ctx.exception))

    def test_pacote_inexistente_diz_o_caminho_resolvido(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(acoes.ErroDeAcao) as ctx:
                acoes.enviar(str(Path(tmp) / "nao-existe.giochi"))
            self.assertIn("não encontrado", str(ctx.exception))

    def test_modo_desconhecido_e_recusado_com_os_validos(self):
        with tempfile.TemporaryDirectory() as tmp:
            pacote = self._pacote(Path(tmp))
            with self.assertRaises(acoes.ErroDeAcao) as ctx:
                acoes.enviar(str(pacote), modo="ftp")
            # A mensagem tem de dizer o que serve, senão o usuário adivinha.
            self.assertIn("ssh", str(ctx.exception))
            self.assertIn("cartao", str(ctx.exception))

    def test_modo_ssh_recusa_pacote_sem_assinatura_sem_consentimento(self):
        """Importado do itch.io não tem `.sig` — e o aparelho recusa por padrão.

        O painel não pode instalar conteúdo de terceiro só porque o usuário
        clicou "Enviar": quem instala sem procedência verificada tem de dizer
        que aceita. Sem o consentimento, o erro **ensina** a opção.
        """
        with tempfile.TemporaryDirectory() as tmp:
            pacote = self._pacote(Path(tmp))
            with mock.patch.object(acoes, "raiz_do_repo", return_value=Path("/repo")):
                with mock.patch.object(acoes, "_executar") as executar:
                    with self.assertRaises(acoes.ErroDeAcao) as ctx:
                        acoes.enviar(str(pacote), modo="ssh")
            self.assertIn("não tem assinatura", str(ctx.exception))
            self.assertIn("--aceitar-sideload", str(ctx.exception))
            executar.assert_not_called()

    def test_modo_ssh_com_consentimento_passa_a_opcao_ao_aparelho(self):
        with tempfile.TemporaryDirectory() as tmp:
            pacote = self._pacote(Path(tmp))
            with mock.patch.object(acoes, "raiz_do_repo", return_value=Path("/repo")):
                with mock.patch.object(
                    acoes, "_executar", return_value={"ok": True, "modo": "ssh"}
                ) as executar:
                    acoes.enviar(str(pacote), modo="ssh", aceitar_sideload=True)
            comando = executar.call_args[0][0]
            self.assertIn("--aceitar-sideload", comando)
            self.assertEqual(comando[-1], str(pacote), "o pacote é o último argumento")

    def test_modo_cartao_copia_e_diz_que_ainda_falta_extrair(self):
        # Sem cartão de verdade: `descobrir` devolve o destino do teste. O que
        # se prova aqui é a frase — copiar não é instalar, e a interface não
        # pode deixar o usuário achar que está pronto.
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            pacote = self._pacote(raiz)
            destino_fake = raiz / "cartao"
            (destino_fake / "games").mkdir(parents=True)
            alvo = giochi_store_destino.Destino(destino_fake, "manual")

            with mock.patch.object(acoes.destino_mod, "descobrir", return_value=alvo):
                r = acoes.enviar(str(pacote), modo="cartao")

            self.assertTrue(r["ok"], r)
            self.assertEqual(r["modo"], "cartao")
            self.assertTrue((destino_fake / "games" / "app-teste.giochi").is_file())
            self.assertIn("extrai", r["detalhe"])
            self.assertIn("ssh", r["detalhe"])

    def test_raiz_do_repo_e_encontrada_no_clone(self):
        raiz = acoes.raiz_do_repo()
        self.assertIsNotNone(raiz, "rodando do clone, scripts/aparelho.sh existe")
        self.assertTrue((raiz / "scripts" / "aparelho.sh").is_file())

    def test_sem_repositorio_o_modo_ssh_explica_em_vez_de_estourar(self):
        # No `.pyz` não existe `scripts/aparelho.sh` ao lado: `raiz_do_repo`
        # devolve None. O modo ssh tem de dizer isso — e apontar a saída —, não
        # falhar com FileNotFoundError num caminho interno do zip.
        with tempfile.TemporaryDirectory() as tmp:
            pacote = self._pacote(Path(tmp))
            with mock.patch.object(acoes, "raiz_do_repo", return_value=None):
                with self.assertRaises(acoes.ErroDeAcao) as ctx:
                    acoes.enviar(str(pacote), modo="ssh")
            texto = str(ctx.exception)
            self.assertIn("cartao", texto)
            self.assertIn("repositório", texto)

    def test_modo_ssh_carrega_o_host_no_ambiente(self):
        # `GIOCHI_DEVICE` é a variável que o `aparelho.sh` consulta; o painel não
        # pode inventar uma segunda forma de escolher o alvo.
        with tempfile.TemporaryDirectory() as tmp:
            pacote = self._pacote(Path(tmp))
            capturado = {}

            def falso(comando, ambiente, modo, **extra):
                capturado["comando"] = comando
                capturado["ambiente"] = ambiente
                return {"ok": True, "modo": modo, "codigo": 0, "saida": "", "erro": ""}

            with mock.patch.object(acoes, "_executar", side_effect=falso):
                acoes.enviar(
                    str(pacote), modo="ssh", host="10.55.0.2", aceitar_sideload=True
                )

            self.assertEqual(capturado["ambiente"].get("GIOCHI_DEVICE"), "10.55.0.2")
            self.assertIn("instalar-pacote", " ".join(capturado["comando"]))
            # Lista de argumentos, nunca string com `shell=True`: caminho com
            # espaço quebraria o comando.
            self.assertIsInstance(capturado["comando"], list)


if __name__ == "__main__":
    unittest.main()


class TestDetectorDeElectron(unittest.TestCase):
    """O PolyTrack instala, aparece no launcher, e só então falha no loader.

    Medido no X55 em 01/12/2026: 303 MB de pacote, `error while loading shared
    libraries: libnspr4.so`, e outras 19 ausentes. O dado estava no disco desde
    a primeira listagem dos arquivos — detectar depois é medir a intenção.
    """

    def _arvore(self, tmp: Path, marcas=("chrome-sandbox", "icudtl.dat",
                                        "resources/app.asar")) -> Path:
        raiz = tmp / "jogo"
        (raiz / "resources").mkdir(parents=True)
        for m in marcas:
            alvo = raiz / m
            alvo.parent.mkdir(parents=True, exist_ok=True)
            alvo.write_bytes(b"x")
        # ELF mínimo: só o `e_ident` e o `e_machine` importam aqui.
        elf = bytearray(20)
        elf[0:4] = b"\x7fELF"
        elf[5] = 1          # 64 bits
        elf[18:20] = (0xB7).to_bytes(2, "little")   # aarch64
        (raiz / "PolyTrack").write_bytes(bytes(elf))
        return raiz

    def test_arvore_electron_e_reconhecida(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = self._arvore(Path(tmp))
            self.assertEqual(acoes._eh_electron(raiz), "PolyTrack")

    def test_jogo_nativo_nao_e_electron(self):
        """Duas marcas bastam; uma sozinha não — senão todo jogo com `icudtl.dat`
        (qualquer um que embuta o ICU) seria acusado."""
        with tempfile.TemporaryDirectory() as tmp:
            raiz = self._arvore(Path(tmp), marcas=("icudtl.dat",))
            self.assertIsNone(acoes._eh_electron(raiz))

    def test_o_aviso_diz_que_nao_abre_e_por_que(self):
        aviso = acoes._aviso_do_import("", "aarch64", "PolyTrack")
        self.assertIn("X11", aviso)
        self.assertIn("PolyTrack", aviso)
        # Electron e arquitetura errada são problemas diferentes; o grave vem
        # primeiro, porque é o que custa 300 MB no cartão.
        aviso2 = acoes._aviso_do_import("script sem ELF", "aarch64", "PolyTrack")
        self.assertIn("X11", aviso2)
        self.assertNotIn("script sem ELF", aviso2)

    def test_sem_electron_o_aviso_de_arquitetura_continua(self):
        aviso = acoes._aviso_do_import("", None, None)
        self.assertIn("não foi verificada", aviso)
        self.assertEqual(acoes._aviso_do_import("", "aarch64", None), "")


class TestDetectorDePython(unittest.TestCase):
    """Duas falhas diferentes, dois consertos diferentes — e uma não tem conserto.

    Medido no X55 em 01/12/2026: `pyglet 2.1.19` importa (é Python puro), mas
    criar janela dá `ImportError: Library "GL" not found` — e não é só a janela:
    no Linux o pyglet liga as funções GL por GLX, sempre.
    """

    def _arvore(self, tmp: Path, imports: tuple[str, ...]) -> Path:
        raiz = tmp / "jogo"
        raiz.mkdir()
        (raiz / "main.py").write_text(
            "\n".join(f"import {i}" for i in imports) + "\n", encoding="utf-8"
        )
        (raiz / "run_game.sh").write_text("#!/bin/sh\nexec python3 main.py\n")
        return raiz

    def test_pyglet_exige_janela_e_e_acusado(self):
        with tempfile.TemporaryDirectory() as tmp:
            r = acoes._runtime_python(self._arvore(Path(tmp), ("pyglet",)))
        self.assertEqual(r["bibliotecas"], ["pyglet"])
        self.assertTrue(r["precisa_janela"])

    def test_arcade_tambem(self):
        with tempfile.TemporaryDirectory() as tmp:
            r = acoes._runtime_python(self._arvore(Path(tmp), ("arcade",)))
        self.assertTrue(r["precisa_janela"])

    def test_pygame_nao_e_acusado_de_janela(self):
        """`pygame` é SDL2 — a imagem tem KMSDRM. O problema dele, se houver, é
        outro (SDL2 vir junto do jogo), e dizer "não abre" seria mentira."""
        with tempfile.TemporaryDirectory() as tmp:
            r = acoes._runtime_python(self._arvore(Path(tmp), ("pygame",)))
        self.assertEqual(r["bibliotecas"], ["pygame"])
        self.assertFalse(r["precisa_janela"])

    def test_arvore_sem_python_nao_e_python(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp) / "jogo"
            raiz.mkdir()
            (raiz / "x.txt").write_text("oi")
            self.assertIsNone(acoes._runtime_python(raiz))

    def test_o_aviso_nomeia_a_biblioteca_e_o_erro_medido(self):
        aviso = acoes._aviso_do_import(
            "", "aarch64", None, {"precisa_janela": True, "bibliotecas": ["pyglet"]})
        self.assertIn("pyglet", aviso)
        self.assertIn("Library", aviso)
        self.assertIn("KMS/DRM", aviso)

    def test_python_sem_janela_nao_gera_aviso(self):
        aviso = acoes._aviso_do_import(
            "", "aarch64", None, {"precisa_janela": False, "bibliotecas": ["pygame"]})
        self.assertEqual(aviso, "")


class TestItchImportar(unittest.TestCase):
    """Baixar do itch.io e montar `.giochi` — sem a internet.

    O zip vem de um servidor local, e o download aponta para ele: o que se mede
    é a conversão (achar o executável, mover para `bin/`, montar o metadata),
    não o protocolo do itch — esse está em `tests/store`.
    """

    def _zip(self, pasta: Path, estrutura: str = "pasta") -> Path:
        import zipfile
        alvo = pasta / "jogo.zip"
        with zipfile.ZipFile(alvo, "w") as z:
            prefixo = "Jogo/" if estrutura == "pasta" else ""
            # `ZipInfo` com `external_attr` é o único jeito de guardar o bit de
            # execução num zip — `write()` do Python preserva, `writestr` não.
            info = zipfile.ZipInfo(f"{prefixo}jogo")
            info.external_attr = 0o755 << 16
            z.writestr(info, b"#!/bin/sh\necho oi\n")
            z.writestr(f"{prefixo}README.txt", b"leiame")
        return alvo

    def test_importa_zip_com_pasta_no_topo(self):
        import threading
        from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            zipado = self._zip(raiz)
            dados = zipado.read_bytes()

            class H(BaseHTTPRequestHandler):
                def log_message(self, *a):
                    pass

                def do_GET(self):
                    self.send_response(200)
                    self.send_header("Content-Length", str(len(dados)))
                    self.end_headers()
                    self.wfile.write(dados)

            srv = ThreadingHTTPServer(("127.0.0.1", 0), H)
            threading.Thread(target=srv.serve_forever, daemon=True).start()
            url = f"http://127.0.0.1:{srv.server_address[1]}/jogo.zip"

            try:
                with mock.patch.object(acoes, "raiz_do_repo", return_value=None):
                    with mock.patch(
                        "giochi_store.itch.baixar", return_value=url
                    ):
                        r = acoes.itch_importar(
                            10, "chave", str(raiz / "saida"),
                            titulo="Meu Jogo: Deluxe!", versao="2.0.0",
                        )
            finally:
                srv.shutdown()
                srv.server_close()

            self.assertEqual(r["slug"], "meu-jogo-deluxe")
            # O entrypoint é um **invólucro** em `bin/`, não o binário movido:
            # mover quebra jogo que resolve os dados ao lado do executável
            # (medido com o Terra do itch.io, 01/12/2026).
            self.assertEqual(r["entrypoint"], "bin/meu-jogo-deluxe")
            self.assertFalse(r["assinado"], "conteúdo de terceiro não leva o .sig da Giochi")
            self.assertEqual(r["procedencia"], "itch.io")
            self.assertTrue(Path(r["arquivo"]).is_file())

            ficha = acoes.ficha(r["arquivo"])
            self.assertEqual(ficha["metadata"]["version"], "2.0.0")
            self.assertEqual(ficha["metadata"]["kind"], "app")
            self.assertEqual(ficha["metadata"]["arch"], "aarch64")
            self.assertEqual(ficha["membros"][0], "metadata.json")
            # `bin/` é o único lugar cujo conteúdo o `.giochi` leva: a árvore do
            # jogo tem de estar ali, senão o pacote sai com 10 KB e sem o jogo.
            self.assertIn("bin/jogo/jogo", ficha["membros"])
            self.assertIn("bin/jogo/README.txt", ficha["membros"])
            self.assertEqual(ficha["origem"], "sideload", "sem .sig: não é pacote da loja")

    def _servir(self, dados: bytes):
        """Sobe um servidor local que devolve `dados` e o desliga no fim."""
        import threading
        from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

        class H(BaseHTTPRequestHandler):
            def log_message(self, *a):
                pass

            def do_GET(self):
                self.send_response(200)
                self.send_header("Content-Length", str(len(dados)))
                self.end_headers()
                self.wfile.write(dados)

        srv = ThreadingHTTPServer(("127.0.0.1", 0), H)
        threading.Thread(target=srv.serve_forever, daemon=True).start()
        return srv, f"http://127.0.0.1:{srv.server_address[1]}/jogo.zip"

    def _zip_com_elf(self, pasta: Path, maquina: bytes) -> bytes:
        """Zip com um ELF mínimo — só o cabeçalho, que é o que se lê."""
        import zipfile

        alvo = pasta / f"jogo-{maquina.hex()}.zip"
        cabecalho = (
            b"\x7fELF\x02\x01\x01\x00" + b"\x00" * 10 + maquina + b"\x00" * 30
        )
        with zipfile.ZipFile(alvo, "w") as z:
            info = zipfile.ZipInfo("Jogo/jogo.bin")
            info.external_attr = 0o755 << 16
            z.writestr(info, cabecalho)
        return alvo.read_bytes()

    @staticmethod
    def _elf(maquina: bytes) -> bytes:
        return b"\x7fELF\x02\x01\x01\x00" + b"\x00" * 10 + maquina + b"\x00" * 30

    def _zip_de_arquivos(self, nome: str, arquivos: dict[str, tuple[bytes, int]]) -> bytes:
        """Zip com `{caminho: (conteúdo, modo)}`, sem depender do umask."""
        import zipfile

        with tempfile.TemporaryDirectory() as tmp:
            alvo = Path(tmp) / nome
            with zipfile.ZipFile(alvo, "w") as z:
                for arcabouco, (conteudo, modo) in arquivos.items():
                    info = zipfile.ZipInfo(arcabouco)
                    info.external_attr = modo << 16
                    z.writestr(info, conteudo)
            return alvo.read_bytes()

    def _importar(self, raiz: Path, dados: bytes, titulo: str):
        srv, url = self._servir(dados)
        try:
            with mock.patch("giochi_store.itch.baixar", return_value=url):
                return acoes.itch_importar(10, "chave", str(raiz / "saida"), titulo=titulo)
        finally:
            srv.shutdown()
            srv.server_close()

    def test_zip_do_itch_sem_bit_de_execucao_ainda_importa(self):
        """O zip do itch.io entrega **tudo** em 0644, binário inclusive.

        Medido em 01/12/2026, no primeiro download de verdade: a heurística de
        "primeiro arquivo executável" não achava nada e a importação morria com
        o jogo na frente. Hoje o binário é reconhecido pelo cabeçalho ELF, e o
        `+x` é devolvido antes de empacotar — o `.giochi` leva o modo do disco,
        então sem isso o console responderia "Permission denied".
        """
        import tarfile

        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = self._zip_de_arquivos(
                "sem-exec.zip",
                {
                    "Jogo/jogo.elf": (self._elf(b"\xb7\x00"), 0o644),
                    "Jogo/dados.pod": (b"conteudo", 0o644),
                },
            )
            r = self._importar(raiz, dados, "Sem Exec")
            self.assertEqual(r["arquitetura"], "aarch64")
            with tarfile.open(r["arquivo"]) as tar:
                self.assertEqual(tar.getmember("bin/jogo/jogo.elf").mode & 0o777, 0o755,
                                 "o +x não voltou antes de empacotar")
                self.assertEqual(tar.getmember("bin/jogo/dados.pod").mode & 0o777, 0o644,
                                 "deu +x num arquivo de dados")

    def test_entre_varios_binarios_escolhe_o_aarch64(self):
        """O Terra traz arm32, arm32-dyn e arm64 na mesma pasta (medido).

        Escolher o primeiro em ordem alfabética pegaria um arm32 e recusaria um
        jogo que **tem** build do console.
        """
        import tarfile

        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = self._zip_de_arquivos(
                "tres.zip",
                {
                    "Terra/terra": (self._elf(b"\x28\x00"), 0o644),
                    "Terra/terra_dyn": (self._elf(b"\x28\x00"), 0o644),
                    "Terra/terra_64": (self._elf(b"\xb7\x00"), 0o644),
                },
            )
            r = self._importar(raiz, dados, "Tres Binarios")
            self.assertEqual(r["arquitetura"], "aarch64")
            with tarfile.open(r["arquivo"]) as tar:
                invólucro = tar.extractfile(r["entrypoint"]).read().decode()
            self.assertIn('jogo/terra_64"', invólucro,
                          "o invólucro não aponta para o binário aarch64")
            self.assertIn("/usr/bin/giochi-compat", invólucro,
                          "o invólucro não passa pelo wrapper do sistema")

    def _tar_gz(self, arquivos: dict[str, tuple[bytes, int]], extra: list[tuple[str, bytes]] = ()) -> bytes:
        """Um `.tar.gz` em memória, com modo por arquivo."""
        import io
        import tarfile

        with tempfile.TemporaryDirectory() as tmp:
            alvo = Path(tmp) / "upload.tar.gz"
            with tarfile.open(alvo, "w:gz") as tar:
                for nome, (conteudo, modo) in arquivos.items():
                    info = tarfile.TarInfo(nome)
                    info.size = len(conteudo)
                    info.mode = modo
                    tar.addfile(info, io.BytesIO(conteudo))
                for nome, conteudo in extra:
                    info = tarfile.TarInfo(nome)
                    info.size = len(conteudo)
                    tar.addfile(info, io.BytesIO(conteudo))
            return alvo.read_bytes()

    def test_biblioteca_nao_e_ponto_de_entrada(self):
        """`libz.so.1` foi escolhido como "o binário" e o invólucro o executava.

        Medido em 01/12/2026 com o SuperTuxKart: ele traz os próprios `.so` em
        `lib/`, e a extensão `.so` estava na lista de exclusão — mas o filtro era
        por **sufixo**, e `libz.so.1` termina em `.1`. O console recebia um
        cartão que abre e não roda.
        """
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = self._zip_de_arquivos(
                "stk.zip",
                {
                    "STK/lib/libz.so.1": (self._elf(b"\xb7\x00"), 0o644),
                    "STK/lib/libopenal.so.1": (self._elf(b"\xb7\x00"), 0o644),
                    "STK/bin/supertuxkart": (self._elf(b"\xb7\x00"), 0o644),
                },
            )
            r = self._importar(raiz, dados, "Tem Lib")
            self.assertEqual(r["entrypoint"], "bin/tem-lib")
            import tarfile
            with tarfile.open(r["arquivo"]) as tar:
                invólucro = tar.extractfile(r["entrypoint"]).read().decode()
            self.assertIn('jogo/bin/supertuxkart"', invólucro, "apontou para uma biblioteca")
            self.assertNotIn(".so", invólucro)

    def test_usa_o_lancador_declarado_quando_existe(self):
        """`run_game.sh` na raiz vence o ELF: é ele que carrega o `LD_LIBRARY_PATH`.

        Medido em 01/12/2026: chamar o binário do SuperTuxKart direto falha em
        `libopenal.so.1: cannot open shared object file` — a biblioteca está no
        `lib/` do próprio jogo, e é o script que monta o caminho.
        """
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = self._zip_de_arquivos(
                "lancador.zip",
                {
                    "Jogo/run_game.sh": (b'#!/bin/sh\nexec ./bin/jogo "$@"\n', 0o644),
                    "Jogo/bin/jogo": (self._elf(b"\xb7\x00"), 0o644),
                },
            )
            r = self._importar(raiz, dados, "Com Lancador")
            import tarfile
            with tarfile.open(r["arquivo"]) as tar:
                invólucro = tar.extractfile(r["entrypoint"]).read().decode()
            self.assertIn('jogo/run_game.sh"', invólucro)
            self.assertEqual(r["arquitetura"], "aarch64", "não mediu o ELF da árvore")
            self.assertIn("run_game.sh", r["aviso"], "não disse que leu do script")

    def test_script_com_so_binarios_de_outra_arquitetura_e_recusado(self):
        """Entrypoint script não pode virar passe livre: os ELF da árvore decidem."""
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = self._zip_de_arquivos(
                "x86.zip",
                {
                    "Jogo/start.sh": (b'#!/bin/sh\nexec ./bin/jogo "$@"\n', 0o644),
                    "Jogo/bin/jogo": (self._elf(b"\x3e\x00"), 0o644),
                },
            )
            srv, url = self._servir(dados)
            try:
                with mock.patch("giochi_store.itch.baixar", return_value=url):
                    with self.assertRaises(acoes.ErroDeAcao) as ctx:
                        acoes.itch_importar(10, "chave", str(raiz / "saida"), titulo="X86")
            finally:
                srv.shutdown()
                srv.server_close()
            self.assertIn("x86_64", str(ctx.exception))

    def test_importa_tar_gz_como_o_do_supertuxkart(self):
        """Muito jogo ARM64 do itch.io sai em `.tar.gz`, não em zip.

        Medido em 01/12/2026: o SuperTuxKart publica `linux-arm64.tar.gz`. Antes
        disto o importador recusava com "não é um .zip" — ou seja, o formato que
        os jogos de Linux usam era justamente o que não entrava.
        """
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = self._tar_gz(
                {
                    "STK/jogo.elf": (self._elf(b"\xb7\x00"), 0o755),
                    "STK/dados.zip": (b"assets", 0o644),
                }
            )
            r = self._importar(raiz, dados, "Tar Jogo")
            self.assertEqual(r["arquitetura"], "aarch64")
            self.assertTrue(Path(r["arquivo"]).is_file())

    def test_tar_que_escapa_do_destino_nao_e_extraido(self):
        """Conteúdo de terceiro: caminho com `..` não pode escrever fora."""
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = self._tar_gz(
                {"Jogo/jogo.elf": (self._elf(b"\xb7\x00"), 0o755)},
                extra=[("../../escapou.txt", b"x")],
            )
            self._importar(raiz, dados, "Tar Escapou")
            self.assertFalse((raiz.parent / "escapou.txt").exists(),
                             "o tar escreveu fora da pasta temporária")

    def test_binario_x86_64_e_recusado_antes_de_virar_cartao(self):
        """O defeito: o pacote dizia `aarch64` embrulhando um ELF x86-64.

        Medido em 01/12/2026 num upload real do itch: o import gerou o
        `.giochi` com `arch: aarch64` e o binário era x86-64 — no console,
        cartão que abre e morre. Agora a recusa acontece aqui, com o nome do
        jogo, antes de a capa ser gerada.
        """
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = self._zip_com_elf(raiz, b"\x3e\x00")
            srv, url = self._servir(dados)
            try:
                with mock.patch("giochi_store.itch.baixar", return_value=url):
                    with self.assertRaises(acoes.ErroDeAcao) as ctx:
                        acoes.itch_importar(10, "chave", str(raiz / "saida"),
                                            titulo="Jogo de PC")
            finally:
                srv.shutdown()
                srv.server_close()
            texto = str(ctx.exception)
            self.assertIn("x86_64", texto)
            self.assertIn("Jogo de PC", texto)
            self.assertFalse((raiz / "saida" / "jogo-de-pc.giochi").exists(),
                             "gerou pacote mesmo recusando")

    def test_binario_aarch64_e_aceito(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = self._zip_com_elf(raiz, b"\xb7\x00")
            srv, url = self._servir(dados)
            try:
                with mock.patch("giochi_store.itch.baixar", return_value=url):
                    r = acoes.itch_importar(10, "chave", str(raiz / "saida"),
                                            titulo="Jogo Arm")
            finally:
                srv.shutdown()
                srv.server_close()
            self.assertEqual(r["arquitetura"], "aarch64", "leu o ELF, não presumiu")
            self.assertEqual(r["aviso"], "")
            ficha = acoes.ficha(r["arquivo"])
            self.assertEqual(ficha["metadata"]["arch"], "aarch64")

    def test_entrypoint_script_avisa_que_a_arquitetura_nao_foi_medida(self):
        """Script não tem ELF para ler — e a resposta diz isso em vez de calar."""
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = self._zip(raiz).read_bytes()
            srv, url = self._servir(dados)
            try:
                with mock.patch("giochi_store.itch.baixar", return_value=url):
                    r = acoes.itch_importar(10, "chave", str(raiz / "saida"),
                                            titulo="Script")
            finally:
                srv.shutdown()
                srv.server_close()
            self.assertIsNone(r["arquitetura"], "mediu arquitetura de um script?")
            self.assertIn("script", r["aviso"])

    def test_sem_executavel_falha_listando_o_que_havia(self):
        import threading
        import zipfile
        from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            zipado = raiz / "semexec.zip"
            with zipfile.ZipFile(zipado, "w") as z:
                z.writestr("Jogo/dados.txt", b"nada executavel")
            dados = zipado.read_bytes()

            class H(BaseHTTPRequestHandler):
                def log_message(self, *a):
                    pass

                def do_GET(self):
                    self.send_response(200)
                    self.send_header("Content-Length", str(len(dados)))
                    self.end_headers()
                    self.wfile.write(dados)

            srv = ThreadingHTTPServer(("127.0.0.1", 0), H)
            threading.Thread(target=srv.serve_forever, daemon=True).start()
            url = f"http://127.0.0.1:{srv.server_address[1]}/jogo.zip"

            try:
                with mock.patch("giochi_store.itch.baixar", return_value=url):
                    with self.assertRaises(acoes.ErroDeAcao) as ctx:
                        acoes.itch_importar(10, "chave", str(raiz / "saida"),
                                            titulo="Sem Exec")
            finally:
                srv.shutdown()
                srv.server_close()

            # A mensagem lista o conteúdo: "não achei" sozinho não ajuda.
            self.assertIn("não achei o executável", str(ctx.exception))
            self.assertIn("dados.txt", str(ctx.exception))

    def test_upload_que_nao_e_zip_e_recusado(self):
        import threading
        from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            dados = b"isto nao e zip"

            class H(BaseHTTPRequestHandler):
                def log_message(self, *a):
                    pass

                def do_GET(self):
                    self.send_response(200)
                    self.send_header("Content-Length", str(len(dados)))
                    self.end_headers()
                    self.wfile.write(dados)

            srv = ThreadingHTTPServer(("127.0.0.1", 0), H)
            threading.Thread(target=srv.serve_forever, daemon=True).start()
            url = f"http://127.0.0.1:{srv.server_address[1]}/x"

            try:
                with mock.patch("giochi_store.itch.baixar", return_value=url):
                    with self.assertRaises(acoes.ErroDeAcao) as ctx:
                        acoes.itch_importar(10, "chave", str(raiz / "saida"))
            finally:
                srv.shutdown()
                srv.server_close()
            self.assertIn("não é .zip nem .tar", str(ctx.exception))

    def test_slug_tira_acento_e_pontuacao(self):
        self.assertEqual(acoes._slug("Meu Jogo: Deluxe!"), "meu-jogo-deluxe")
        self.assertEqual(acoes._slug("Ação & Aventura"), "acao-aventura")
        self.assertEqual(acoes._slug("!!!"), "importado")


class TestEmuladores(unittest.TestCase):
    """Emuladores de terceiro: catalogo no painel e instalacao pelo aparelho.sh."""

    def test_catalogo_tem_retroarch_ppsspp_e_cores(self):
        ids = {e["id"] for e in acoes.emuladores()}
        for esperado in (
            "retroarch", "ppsspp", "nds", "n64", "nes", "gba", "megadrive",
            "dc", "scummvm", "ps2", "3ds",
        ):
            self.assertIn(esperado, ids)

    def test_estado_le_os_marcadores_do_console(self):
        saida = (
            "retroarch=sim\nppsspp=nao\nn64=nao\nnds=sim\n"
            "nes=nao\ngba=nao\nmegadrive=nao\ndc=sim\n"
            "scummvm=nao\nps2=nao\n3ds=nao\n"
        )
        with mock.patch.object(
            acoes, "_candidatos_de_host", return_value=["10.55.0.2"]
        ), mock.patch.object(
            acoes.subprocess, "run",
            return_value=mock.Mock(returncode=0, stdout=saida, stderr=""),
        ):
            r = acoes.emuladores_no_console("10.55.0.2")
        self.assertEqual(r["host"], "10.55.0.2")
        self.assertEqual(r["erro"], "")
        por_id = {e["id"]: e["instalado"] for e in r["emuladores"]}
        self.assertTrue(por_id["retroarch"])
        self.assertFalse(por_id["ppsspp"])
        self.assertTrue(por_id["nds"])
        self.assertTrue(por_id["dc"])
        self.assertFalse(por_id["3ds"])
        self.assertEqual(len(r["emuladores"]), len(acoes.emuladores()))

    def test_sem_console_estado_e_none_e_nao_ausente(self):
        # "não medido" não é "ausente": a tela não pode pintar de vermelho o que
        # ninguém olhou.
        with mock.patch.object(
            acoes, "_candidatos_de_host", return_value=["10.55.0.2"]
        ), mock.patch.object(
            acoes.subprocess, "run",
            return_value=mock.Mock(returncode=255, stdout="", stderr="denied"),
        ):
            r = acoes.emuladores_no_console("10.55.0.2")
        self.assertEqual(r["host"], "")
        self.assertIn("não foi medido", r["erro"])
        self.assertTrue(all(e["instalado"] is None for e in r["emuladores"]))

    def test_instalar_chama_o_aparelho_com_a_senha_no_ambiente(self):
        with mock.patch.object(acoes, "raiz_do_repo", return_value=Path("/repo")), \
                mock.patch.object(
                    acoes.subprocess, "run",
                    return_value=mock.Mock(returncode=0, stdout="ok", stderr=""),
                ) as run:
            r = acoes.emulador_no_console("retroarch", "10.55.0.2", senha="segredo")
        self.assertTrue(r["ok"])
        comando = run.call_args[0][0]
        self.assertIn("aparelho.sh", " ".join(map(str, comando)))
        self.assertIn("emulador", comando)
        self.assertIn("retroarch", comando)
        # Senha por ambiente, nunca como argumento: `ps` é público no PC.
        self.assertNotIn("segredo", comando)
        self.assertEqual(run.call_args.kwargs["env"]["GIOCHI_SENHA"], "segredo")
        self.assertEqual(r["modo"], "emulador")

    def test_id_desconhecido_diz_quais_valem(self):
        with self.assertRaises(acoes.ErroDeAcao) as ctx:
            acoes.emulador_no_console("nao-existe", "10.55.0.2")
        self.assertIn("retroarch", str(ctx.exception))

    def test_sem_repositorio_diz_por_que_nao_da(self):
        with mock.patch.object(acoes, "raiz_do_repo", return_value=None):
            with self.assertRaises(acoes.ErroDeAcao) as ctx:
                acoes.emulador_no_console("retroarch", "10.55.0.2")
        self.assertIn(".pyz", str(ctx.exception))
