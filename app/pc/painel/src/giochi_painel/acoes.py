"""As operações do painel, sem HTTP.

Separado do servidor de propósito: o que precisa de teste é **o que acontece**
(classificar, empacotar, listar), não o roteamento. Assim os testes rodam sem
abrir socket, e o servidor fica pequeno o bastante para ser lido de uma vez.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import urllib.request
from dataclasses import asdict
from pathlib import Path
from typing import Any

from giochi_forge.classify import GameRequirements, classify
from giochi_forge.package import COMPAT_BIN, PackageError, build_package, sign_package
from giochi_forge.profile import MANUAL_PROFILES
from giochi_store.catalogo import varrer
from giochi_store import destino as destino_mod
from giochi_store import emuladores as emuladores_mod


class ErroDeAcao(ValueError):
    """Entrada inválida: o painel devolve 400, não 500."""


def aparelhos() -> list[dict[str, Any]]:
    """Perfis conhecidos, com o que os distingue.

    `godot_runtime` sai como texto de três estados — `null` no JSON — porque a
    diferença entre "não tem" e "não medido" é o que evita reprovar o que
    ninguém testou.
    """
    saida = []
    for chave, p in sorted(MANUAL_PROFILES.items()):
        saida.append({
            "id": chave,
            "device_id": p.device_id,
            "soc": p.soc,
            "ram_mb": p.ram_mb,
            "display": f"{p.display_width}x{p.display_height}",
            "utilizavel": "%dx%d" % p.usable_display(),
            "gles": p.gles_max,
            "godot_runtime": p.godot_runtime,
        })
    return saida


def _projeto(caminho: str) -> Path:
    p = Path(caminho).expanduser()
    if not p.is_dir():
        # Dizer **o caminho resolvido** e não só o digitado: caminho relativo é
        # relativo ao diretório de onde o painel foi aberto, e quem digitou
        # "app/pc/loja" no navegador não tem como adivinhar qual foi.
        raise ErroDeAcao(f"pasta não encontrada: {caminho} (resolvido para {p.resolve()})")
    if not (p / "metadata.json").is_file():
        raise ErroDeAcao(f"{caminho} não tem metadata.json (não é pasta de app)")
    return p


def classificar(projeto: str, aparelho: str) -> dict[str, Any]:
    """Roda o classificador e devolve o veredito em forma de dados."""
    p = _projeto(projeto)
    perfil = MANUAL_PROFILES.get(aparelho)
    if perfil is None:
        raise ErroDeAcao(f"aparelho desconhecido: {aparelho}")

    forge_json = p / "forge.json"
    if forge_json.is_file():
        req = GameRequirements.from_forge_json(forge_json)
        origem = "forge.json"
    else:
        # Sem forge.json o classificador não sabe o que o app exige; assumir
        # zero reprovaria nada e o painel diria "compatível" para tudo.
        raise ErroDeAcao(f"{projeto} não tem forge.json: sem requisitos não há o que classificar")

    resultado = classify(req, perfil)
    return {
        "projeto": str(p),
        "aparelho": aparelho,
        "origem": origem,
        "veredito": resultado.verdict.label_pt,
        "codigo": int(resultado.verdict),
        "permitido": resultado.allowed,
        "problemas": [
            {"requisito": i.requirement, "detalhe": i.detail, "veredito": i.verdict.label_pt}
            for i in resultado.issues
        ],
        "avisos": resultado.warnings,
    }


def empacotar(projeto: str, saida: str, chave: str | None = None) -> dict[str, Any]:
    """Empacota um app em `.giochi` e, se houver chave, assina."""
    p = _projeto(projeto)
    destino = Path(saida).expanduser()
    destino.mkdir(parents=True, exist_ok=True)

    meta = json.loads((p / "metadata.json").read_text(encoding="utf-8"))
    slug = meta.get("slug") or p.name.replace("_", "-")
    alvo = destino / f"{slug}.giochi"

    try:
        resultado = build_package(p, alvo)
    except PackageError as exc:
        raise ErroDeAcao(str(exc)) from exc

    assinado = False
    if chave:
        caminho_chave = Path(chave).expanduser()
        if not caminho_chave.is_file():
            raise ErroDeAcao(f"chave não encontrada: {chave}")
        # `version` e obrigatoria e keyword-only: sem ela o manifesto sai sem a
        # versao e a loja nao compara com a instalada. O erro so apareceu quando
        # o painel chamou de verdade — o `forge build` ja a passava.
        sign_package(alvo, caminho_chave, version=str(meta.get("version", "0.0.0")))
        assinado = True

    return {
        "arquivo": str(resultado.package),
        "sha256": resultado.sha256,
        "bytes": resultado.size_bytes,
        "assinado": assinado,
    }


def _resolver(caminho: str) -> Path:
    """Caminho relativo é do **repositório**, não do diretório de onde o painel subiu.

    ## O defeito que isto conserta, medido em 01/12/2026

    O painel é aberto pelo `app/pc/painel/bin/giochi-painel`, e quem clica
    "Listar" digitando `dist/pacotes` espera o `dist/` do repositório. Mas
    `Path("dist/pacotes")` resolve contra o **cwd do processo**: iniciado de
    `~/Downloads`, o mesmo texto procurava `~/Downloads/dist/pacotes` e a tela
    dizia "pasta não encontrada" — com a pasta existindo, ao lado do código.

    A regra: absoluto fica como está; relativo passa a valer a partir da raiz do
    repositório quando ela existe. Sem repositório (`.pyz`), só resta o cwd, e
    aí ele é a resposta honesta.
    """
    p = Path(caminho).expanduser()
    if p.is_absolute():
        return p
    raiz = raiz_do_repo()
    return (raiz / p) if raiz is not None else p


def pacotes(origem: str) -> dict[str, Any]:
    """Lista os `.giochi` de uma pasta, com o veredito de cada um."""
    pasta = _resolver(origem)
    if not pasta.is_dir():
        # O caminho **resolvido** aparece: "não encontrada: dist/pacotes" não
        # distingue "errei o nome" de "o painel está procurando em outro lugar".
        raise ErroDeAcao(f"pasta não encontrada: {origem} (procurei em {pasta})")

    itens = []
    for pacote in varrer(pasta):
        itens.append({
            "arquivo": pacote.caminho.name,
            "id": pacote.id,
            "titulo": pacote.titulo,
            "bytes": pacote.tamanho,
            "sha256": pacote.sha256,
            "ok": pacote.ok,
            "motivo": pacote.motivo,
            "versao": str(pacote.meta.get("version", "")),
            "runtime": str(pacote.meta.get("runtime", "")),
            # `origem` e' o que impede um `.giochi` sem `.sig` de aparecer na
            # interface com o mesmo selo dos pacotes da loja (issue #2/#7).
            "origem": pacote.origem,
            "assinado": pacote.assinado,
        })
    return {"pasta": str(pasta), "pacotes": itens}


def destinos() -> dict[str, Any]:
    """Onde o console está visível, e **quanto cabe** em cada destino.

    O espaço vem do próprio destino (`/user`), não de `/`: desde 26/11/2026 são
    partições diferentes, e o número do rootfs responderia outra pergunta —
    pode estar cheio com a p3 vazia, e vice-versa (issue #8, pedido 3).
    """
    encontrados = []
    for d in destino_mod.todos():
        livre, total = destino_mod.espaco_livre(d.caminho)
        encontrados.append({
            "caminho": str(d.caminho),
            "tipo": d.tipo,
            "livre": destino_mod.bytes_legivel(livre),
            "livre_bytes": livre,
            "total_bytes": total,
        })
    return {
        "destinos": encontrados,
        "resumo": destino_mod.resumo(),
    }


__all__ = [
    "ErroDeAcao",
    "aparelhos",
    "classificar",
    "destinos",
    "empacotar",
    "enviar",
    "ficha",
    "itch_biblioteca",
    "itch_importar",
    "pacotes",
    "raiz_do_repo",
]


def ficha(caminho: str) -> dict[str, Any]:
    """A ficha de um `.giochi`: o que ele declara, e o que foi medido nele.

    ## Por que a ficha lê o pacote de novo

    A lista (`pacotes`) já traz os campos do cartão — título, versão, origem.
    A ficha mostra o **manifesto**: todos os campos do `metadata.json`, os
    membros do tar na ordem do contrato e o SHA-256 inteiro. É o que responde
    "o que exatamente vou instalar" sem abrir o pacote à mão.

    O `metadata.json` é lido com `tarfile` em modo streaming para não extrair
    nada: um `.giochi` de 20 MB não cabe na memória por causa de uma ficha.
    """
    import tarfile

    arquivo = _pacote_giochi(caminho)

    from giochi_store.catalogo import validar

    pacote = validar(arquivo)
    membros: list[str] = []
    manifesto: dict[str, Any] = {}
    try:
        with tarfile.open(arquivo, "r:*") as tar:
            for info in tar:
                # Só o nome: a ficha não carrega conteúdo, e `getmembers`
                # materializaria o índice inteiro em memória.
                membros.append(info.name)
                if info.name == "metadata.json" and info.isfile():
                    extraido = tar.extractfile(info)
                    if extraido is not None:
                        manifesto = json.loads(extraido.read().decode("utf-8"))
    except (tarfile.TarError, UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise ErroDeAcao(f"{arquivo.name}: ilegível como pacote ({exc})") from exc

    return {
        "arquivo": arquivo.name,
        "caminho": str(arquivo),
        "id": pacote.id,
        "titulo": pacote.titulo,
        "bytes": pacote.tamanho,
        "sha256": pacote.sha256,
        "ok": pacote.ok,
        "motivo": pacote.motivo,
        "origem": pacote.origem,
        "assinado": pacote.assinado,
        "membros": membros,
        "metadata": manifesto,
    }


def itch_biblioteca(api_key: str, buscar_uploads: bool = True) -> dict[str, Any]:
    """A biblioteca do itch.io do usuário, filtrada para o que o console roda.

    A API key é **do usuário** e não é guardada: ela viaja na requisição e
    morre ali. Guardar credencial de terceiro num programa de PC sem cofre seria
    pior que pedir de novo — e o itch.io permite gerar quantas chaves quiser.
    """
    from giochi_store import itch as itch_mod

    try:
        return itch_mod.biblioteca(api_key, buscar_uploads=buscar_uploads)
    except itch_mod.ErroItch as exc:
        raise ErroDeAcao(str(exc)) from exc


def itch_colecoes(api_key: str, *, so_arm64: bool = True) -> dict[str, Any]:
    """As coleções do itch.io, com os jogos que o itch.io **mediu** como ARM64.

    ## Por que coleções, e não a "biblioteca"

    `/my-games` devolve os jogos que a conta **publica** — para uma conta de
    jogador, sempre vazio (medido em 01/12/2026: `{"games":{}}` com 4 jogos nas
    coleções da mesma conta). A API do itch.io **não enumera compras**; o que ela
    enumera é coleção. Então "minha biblioteca" não existe como conceito
    consultável, e a tela que só oferecia isso ficava eternamente em zero.

    A API nova (`api.itch.io`, `Bearer`) devolve `scanned_platforms` por jogo —
    `linux-arm64`, `linux-arm64-handheld` — que é **fato**, não pista: é o
    itch.io dizendo que escaneou o binário. Isso só existe lá; a v1 não tem
    campo de arquitetura nenhum, e foi por olhar só a v1 que se concluiu, errado,
    que a arquitetura não vinha em lugar nenhum.

    ## `scanned_platforms` vazio não é "sem ARM64"

    É "o itch.io não escaneou este jogo". Jogos publicados há pouco aparecem
    assim. Por isso eles saem numa lista própria — chamá-los de incompatíveis
    esconderia jogo bom, e é o tipo de silêncio que já custou rodada.

    Os uploads vêm da v1 (`/game/<id>/uploads`), que é a única que os expõe.
    """
    from giochi_store import itch as itch_mod

    colecoes = itch_mod.colecoes(api_key)
    saida: list[dict[str, Any]] = []
    for colecao in colecoes:
        jogos = itch_mod.jogos_da_colecao(api_key, colecao.id)
        compativeis: list[dict[str, Any]] = []
        outros: list[dict[str, str]] = []
        nao_varridos: list[dict[str, str]] = []
        for jogo in jogos:
            if not jogo.plataformas:
                nao_varridos.append({"id": str(jogo.id), "titulo": jogo.titulo})
                continue
            if not jogo.arm64:
                outros.append({"id": str(jogo.id), "titulo": jogo.titulo})
                continue
            if so_arm64 is False and not jogo.linux:
                continue
            try:
                todos = itch_mod.uploads(jogo.id, api_key)
            except itch_mod.ErroItch:
                # Um jogo com upload indisponível não derruba a lista inteira:
                # a tela ainda serve para os outros.
                todos = []
            compativeis.append(
                {
                    "id": str(jogo.id),
                    "titulo": jogo.titulo,
                    "url": jogo.url,
                    "capa": jogo.capa,
                    "plataformas": jogo.plataformas,
                    "uploads": [
                        {
                            "id": u.id,
                            "arquivo": u.nome,
                            "bytes": u.tamanho,
                            # Pista pelo nome; o veredito é o ELF, lido no
                            # download. A tela diz qual dos dois é qual.
                            "arquitetura": u.arquitetura,
                        }
                        for u in todos
                        if u.linux
                    ],
                }
            )
        saida.append(
            {
                "id": str(colecao.id),
                "titulo": colecao.titulo,
                "total": colecao.total,
                "publica": colecao.publica,
                "jogos": compativeis,
                "sem_arm64": outros,
                "nao_varridos": nao_varridos,
            }
        )
    total_arm64 = sum(len(c["jogos"]) for c in saida)
    return {"colecoes": saida, "total_arm64": total_arm64}


def itch_importar(
    upload_id: int,
    api_key: str,
    saida: str,
    *,
    titulo: str = "",
    versao: str = "1.0.0",
) -> dict[str, Any]:
    """Baixa um upload do itch.io e monta um `.giochi` **sem assinatura**.

    ## Por que sem `.sig`, e por que isso não é um detalhe

    O `.sig` de 64 bytes significa "veio da Giochi" — é o que o aparelho
    confere com `/etc/giochi/loja-publica.pem`. Um jogo do itch.io empacotado
    aqui **não veio da Giochi**, e assinar com a nossa chave seria a mentira que
    a regra R8 existe para impedir. O pacote sai sem assinatura, e a procedência
    viaja no `metadata.json` como campo próprio.

    ## O que a heurística faz, e o que ela não faz

    Acha o executável pelo bit de execução e, se não houver, por um `.sh` na
    raiz. Não conhece o layout de cada jogo: quando não acha, **falha com a
    lista do que havia** em vez de chutar um arquivo — chutar produz um cartão
    que abre e não roda, que é pior que não importar.

    ## A arquitetura é lida do arquivo, não presumida

    Até 01/12/2026 este campo era `"arch": "aarch64"` fixo, com o comentário
    "o filtro já garantiu arm64 antes de chegar aqui". **Não garantia**: medido
    no mesmo dia, a API do itch.io não informa arquitetura, e o primeiro import
    de verdade produziu um `.giochi` com `arch: aarch64` embrulhando um ELF
    **x86-64**. No console isso é um cartão que abre e morre.

    Agora o `e_machine` do ELF é lido dos bytes, e binário que não é aarch64
    **recusa** a importação.

    A checagem é redundante com a do `build_package` (que também recusa, por
    ADR-13) e existe porque ele é tarde e genérico: acontece depois do download
    e da capa, e a mensagem não sabe o nome do jogo nem por que o upload veio
    errado. Aqui a recusa nomeia o jogo, a arquitetura encontrada e o conserto.
    """
    import io
    import shutil
    import tarfile
    import tempfile
    import zipfile

    from giochi_forge.package import PackageError, build_package
    from giochi_store import itch as itch_mod

    # Validação antes da rede: `upload_id` ausente é erro de quem chamou, e
    # sair para o itch com id 0 gasta uma requisição para receber 404 — ou, pior,
    # faz o teste depender de internet.
    if not isinstance(upload_id, int) or upload_id <= 0:
        raise ErroDeAcao(f"upload_id inválido: {upload_id!r} (use o id do upload listado)")

    try:
        url = itch_mod.baixar(upload_id, api_key)
    except itch_mod.ErroItch as exc:
        raise ErroDeAcao(str(exc)) from exc

    destino = Path(saida).expanduser()
    destino.mkdir(parents=True, exist_ok=True)

    temp = Path(tempfile.mkdtemp(prefix="giochi-itch-"))
    try:
        bruto = temp / "upload.bin"
        try:
            with urllib.request.urlopen(url, timeout=300) as resp, bruto.open("wb") as fh:
                shutil.copyfileobj(resp, fh)
        except Exception as exc:  # noqa: BLE001 — rede é imprevisível
            raise ErroDeAcao(f"não consegui baixar do itch.io: {exc}") from exc

        extraido = temp / "app"
        extraido.mkdir()
        if zipfile.is_zipfile(bruto):
            with zipfile.ZipFile(bruto) as z:
                z.extractall(extraido)
                # `extractall` **não** aplica o bit de execução do zip: o arquivo
                # sai 0644 e a heurística não acha o binário. É o mesmo defeito
                # que o zip do PortMaster tem (modo 600 sob umask 077) e que
                # obriga normalizar o modo ao instalar. Aqui o modo vem do
                # próprio zip — `external_attr >> 16` é o `st_mode` gravado.
                for info in z.infolist():
                    modo = (info.external_attr >> 16) & 0o777
                    if not modo or info.is_dir():
                        continue
                    alvo = extraido / info.filename
                    if alvo.is_file():
                        alvo.chmod(modo)
        elif tarfile.is_tarfile(bruto):
            # Muito jogo ARM64 do itch.io sai em `.tar.gz`, não em zip — o
            # SuperTuxKart, medido em 01/12/2026, é `linux-arm64.tar.gz`. Recusar
            # tar deixaria de fora justamente o formato que os jogos de Linux
            # usam.
            _extrair_tar_seguro(bruto, extraido)
        else:
            raise ErroDeAcao(
                "o upload do itch.io não é .zip nem .tar.* — este importador "
                "converte esses dois formatos; outro precisa de conversão à mão"
            )

        # O zip do itch.io entrega **tudo** em 0644 (medido em 01/12/2026), e o
        # `.giochi` carrega o modo do disco. Sem devolver o `+x` aos binários, o
        # invólucro executa um arquivo não-executável e o console diz
        # "Permission denied" — exatamente o que o Terra fez na primeira
        # instalação de verdade.
        _tornar_executaveis_os_elfs(extraido)

        raiz_jogo = _raiz_do_app(extraido)
        executavel = _achar_executavel(raiz_jogo)
        slug = _slug(titulo or raiz_jogo.name)
        if executavel is None:
            raise ErroDeAcao(
                "não achei o executável do jogo. A raiz extraída tem: "
                + ", ".join(sorted(p.name for p in raiz_jogo.iterdir())[:12])
                + " — converta à mão e use o sideload"
            )

        # A arquitetura vem do **arquivo**, não do nome e não do upload. `None`
        # = não é ELF (script): aí não há o que afirmar.
        # ## Entrypoint que é **script**: mede-se o binário que ele vai rodar
        #
        # O SuperTuxKart tem `run_game.sh` na raiz, e é ele o ponto de entrada
        # certo (carrega o `LD_LIBRARY_PATH` do `lib/` do próprio jogo). Um
        # script não tem `e_machine` — mas os ELF que ele executa têm, e é eles
        # que o console vai rodar. Ler de lá é medir, não afirmar por destino.
        arq = _arquitetura_do_elf(executavel)
        aviso_arq = ""
        if arq is None and executavel.suffix.lower() == ".sh":
            cands = _elfos_da_arvore(raiz_jogo)
            if cands:
                arqs = sorted({_arquitetura_do_elf(c) or "?" for c in cands})
                if "aarch64" not in arqs:
                    raise ErroDeAcao(
                        f"os binários de «{titulo or slug}» são {', '.join(arqs)}, e o "
                        "console é aarch64: este cartão abriria e morreria. Procure um "
                        "build ARM64 do jogo"
                    )
                # Um aarch64 entre vários basta: o script escolhe o certo em
                # tempo de execução (é o que o SuperTuxKart faz com o `lib/`).
                arq = "aarch64"
                aviso_arq = (
                    f"o entrypoint é o script `{executavel.name}`; a arquitetura foi "
                    f"lida dos binários da árvore ({', '.join(arqs)})"
                )

        if arq is not None and arq != "aarch64":
            raise ErroDeAcao(
                f"o executável de «{titulo or slug}» é {arq}, e o console é aarch64: "
                "este cartão abriria e morreria. Se o jogo tem outro build, importe o "
                "upload certo — a API nova do itch.io informa `scanned_platforms` "
                "(procure `linux-arm64`) em /collections/<id>/collection-games"
            )

        # ## O `.giochi` só leva `bin/` — o resto é descartado em silêncio
        #
        # Medido em 01/12/2026, no primeiro import de verdade: `build_package`
        # inclui `metadata.json`, `capa.png`, `thumb.png` e `bin/**`, e **não
        # reclama** do que fica fora. O pacote do Terra saiu com 10 KB — o
        # invólucro e a capa, sem o jogo — e teria instalado e morrido no
        # console sem uma linha de erro em lugar nenhum.
        #
        # Por isso a árvore inteira do jogo vai para `bin/jogo/`: `bin/` é,
        # literalmente, o que viaja para o aparelho.
        raiz = temp / "pacote"
        (raiz / "bin").mkdir(parents=True)
        # A assinatura do Electron é lida **antes** de mover a árvore: depois, o
        # caminho passa a ser `bin/jogo/...` e a checagem teria de saber disso.
        electron = _eh_electron(raiz_jogo)
        python = _runtime_python(raiz_jogo)
        rel_jogo = executavel.relative_to(raiz_jogo).as_posix()
        shutil.move(str(raiz_jogo), str(raiz / "bin" / "jogo"))
        entrypoint = _entrypoint_wrapper(raiz, rel_jogo, slug)
        metadata = {
            "title": titulo or slug,
            "slug": slug,
            "developer": "itch.io",
            "version": versao,
            # Lido do ELF acima. Quando o entrypoint é **script**, não há
            # arquitetura para ler: o campo diz `aarch64` porque é o destino
            # (a forja exige, ADR-13), e a resposta leva um `aviso` dizendo que
            # o que o script executa não foi verificado. É a diferença entre
            # "destinado ao console" e "medido como do console".
            "arch": arq or "aarch64",
            "runtime": "native",
            "kind": "app",
            "entrypoint": entrypoint,
            "license": "ver o itch.io",
        }
        # A capa é exigida pelo `build_package` (320x320) e o upload não traz a
        # nossa: gerar do nome mantém a regra do `musica` — capa é função do
        # identificador, não arte que envelhece separada.
        _capa_do_import(metadata["title"], raiz / "capa.png")

        (raiz / "metadata.json").write_text(
            json.dumps(metadata, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )

        pacote = destino / f"{slug}.giochi"
        try:
            resultado = build_package(raiz, pacote)
        except PackageError as exc:
            raise ErroDeAcao(str(exc)) from exc

        return {
            "arquivo": str(resultado.package),
            "slug": slug,
            "sha256": resultado.sha256,
            "bytes": resultado.size_bytes,
            "entrypoint": entrypoint,
            # Explícito na resposta: a interface não pode exibir "assinado"
            # para um pacote de terceiro.
            "assinado": False,
            "procedencia": "itch.io",
            # `arquitetura` é o que **mediu**: `aarch64` quando o ELF foi lido,
            # `None` quando o entrypoint é script e não há o que medir. A
            # interface mostra a diferença; o `metadata.json` carrega o destino.
            "arquitetura": arq,
            "electron": electron is not None,
            "python": python,
            "aviso": _aviso_do_import(aviso_arq, arq, electron, python),
        }
    finally:
        shutil.rmtree(temp, ignore_errors=True)


#: O que a assinatura de um jogo **Electron/Chromium** tem, e o que a imagem não tem.
#:
#: Medido no X55 em 01/12/2026 com o PolyTrack 0.6.3 (`linux-arm64` do itch.io,
#: 124.959.180 bytes): `ldd` no binário acusou **20** bibliotecas ausentes —
#: `libX11`, `libXcomposite`, `libXdamage`, `libXext`, `libXfixes`, `libXrandr`,
#: `libxcb`, `libxkbcommon`, `libudev`, `libatspi`, `libpango`, `libnspr4`…
#:
#: Não é configuração: o Chromium **não tem** backend KMS/DRM. Ele desenha por
#: X11 ou Wayland, e a imagem do console tem nenhum dos dois de propósito (foi o
#: que permitiu 10 MiB de RSS no launcher). Trazer o toolkit inteiro para um jogo
#: de navegador custaria mais que o próprio launcher.
_ASSINATURA_ELECTRON = (
    "chrome-sandbox",
    "icudtl.dat",
    "resources/app.asar",
    "chrome_100_percent.pak",
)


def _eh_electron(raiz: Path) -> str | None:
    """O nome do binário quando a árvore é Electron/Chromium; `None` quando não é.

    A pergunta que isto responde é feita **antes** do `.giochi`: o PolyTrack são
    303 MB de pacote que instalam, aparecem no launcher, e só então o jogador
    descobre `error while loading shared libraries`. Detectar depois é a mesma
    armadilha do "medir a intenção" (§13 do AGENTS): o dado estava no disco desde
    a primeira listagem.

    A marca é a do pacote do Electron, não o nome do jogo: `chrome-sandbox` +
    `icudtl.dat` + `resources/app.asar` aparecem juntos em qualquer app Electron,
    e em praticamente nada mais.
    """
    presentes = sum(1 for marca in _ASSINATURA_ELECTRON if (raiz / marca).exists())
    if presentes < 2:
        return None
    for candidato in raiz.iterdir():
        if candidato.is_file() and _elf_maquina(candidato) is not None:
            return candidato.name
    return "?"


#: Backends de janela que o pyglet tem, e o que a imagem tem — medido em 01/12/2026.
#:
#: O pyglet 2.1.19 traz `xlib`, `cocoa`, `win32` e `headless`. **Não há KMSDRM
#: nem Wayland**, e o `headless` é EGL *offscreen* (renderiza para FBO, não põe
#: pixel na tela). No aparelho:
#:
#:     $ python3 -c 'import pyglet; pyglet.window.Window(640,480)'
#:     ImportError: Library "GL" not found.
#:
#: E não é só a janela: no Linux o pyglet liga as funções GL por **GLX**, sempre
#: (`pyglet/gl/lib.py` escolhe `lib_glx` por `compat_platform`, sem ramo EGL), e
#: `pyglet/gl/lib_egl.py` **não existe** — o único `lib_egl.py` da árvore é o das
#: bindings EGL. Ou seja: um backend KMSDRM sozinho não basta; falta também um
#: caminho de link para `libGLESv2`/`libEGL`.
_BACKENDS_SEM_JANELA = ("pyglet", "arcade", "pygame")


def _runtime_python(raiz: Path) -> dict[str, Any] | None:
    """Se a árvore é um jogo Python, qual biblioteca ele usa e se tem janela.

    ## Por que detectar isto aqui, e não no console

    É a mesma lição do Electron, um dia depois: o jogo instala, cria cartão, e o
    jogador descobre com a tela preta. Aqui o dado está no disco do PC.

    E há duas falhas **diferentes** que o mesmo jogo Python pode ter, com
    consertos diferentes:

    | Falha | Sintoma | Tem saída? |
    | --- | --- | --- |
    | falta `python3` | `python3: not found` | **sim** — a imagem o tem com `GIOCHI_WITH_PORTMASTER=1` |
    | falta backend de janela | `Library "GL" not found` | **não** hoje — o pyglet não tem KMSDRM |

    Dizer só "é Python" juntaria as duas e mandaria procurar o problema errado.
    """
    py = [c for c in raiz.rglob("*.py") if c.is_file()]
    if not py:
        return None
    # Qual biblioteca: o `import` aparece no código, e é o que decide se há
    # janela. Ler o texto é barato e não depende de rodar o jogo.
    usados: set[str] = set()
    for arquivo in py:
        try:
            texto = arquivo.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
        for lib in _BACKENDS_SEM_JANELA:
            if f"import {lib}" in texto:
                usados.add(lib)
    return {
        "arquivos": len(py),
        # `pygame` é SDL2 — **este** tem backend que a imagem suporta; a ressalva
        # é o SDL2 vir junto do jogo ou do sistema, não a janela em si.
        "bibliotecas": sorted(usados),
        "precisa_janela": bool(usados & {"pyglet", "arcade"}),
    }


def _aviso_do_import(aviso_arq: str, arq: str | None, electron: str | None,
                    python: dict[str, Any] | None = None) -> str:
    """A ressalva do pacote importado, em uma frase — e a mais grave primeiro.

    ## Por que Electron vem antes de arquitetura

    As duas são "instalou e não abre", mas custam diferente: arquitetura errada é
    um download de 100 MB que nunca ia servir; Electron é um jogo que **rodaria**
    noutro aparelho e aqui não tem como desenhar. Quem lê o aviso precisa saber
    da segunda antes de gastar 300 MB no cartão.
    """
    if electron is not None:
        return (
            "jogo Electron/Chromium: ele desenha por X11 ou Wayland, e este console "
            "tem só KMS/DRM — vai instalar e falhar com bibliotecas ausentes "
            f"(medido: 20, inclusive libX11 e libnspr4). O binário é `{electron}`"
        )
    if python is not None and python.get("precisa_janela"):
        libs = " e ".join(f"`{x}`" for x in python["bibliotecas"] if x in ("pyglet", "arcade"))
        return (
            f"jogo Python com {libs}: essa biblioteca não tem backend de janela em "
            "KMS/DRM (só X11, Wayland ou offscreen), e o console não tem servidor "
            "gráfico — medido no aparelho: `ImportError: Library \"GL\" not found`. "
            "Vai instalar e não abrir"
        )
    if aviso_arq:
        return aviso_arq
    if arq == "aarch64":
        return ""
    return (
        "entrypoint é script sem ELF na árvore: a arquitetura do que ele executa não "
        "foi verificada — o pacote vai como aarch64 por destino"
    )


# `e_machine` do cabeçalho ELF, para as arquiteturas que importam aqui.
ELF_MQUINAS = {
    0x03: "x86",
    0x28: "arm32",
    0x3E: "x86_64",
    0xB7: "aarch64",
}


def _elf_maquina(caminho: Path) -> int | None:
    """O `e_machine` de um ELF, ou `None` quando o arquivo não é ELF.

    Não é `file` nem `readelf`: o programa de PC tem de funcionar numa máquina
    limpa, e num Windows esses comandos não existem. O campo está no mesmo
    deslocamento nas duas classes (ELF32/ELF64) porque o cabeçalho é prefixado
    igual, e a ordem de bytes está em `e_ident[5]` — ler sempre little-endian
    acertaria hoje e erraria num alvo big-endian sem avisar.
    """
    try:
        with caminho.open("rb") as fh:
            cabecalho = fh.read(20)
    except OSError:
        return None
    if len(cabecalho) < 20 or cabecalho[:4] != b"\x7fELF":
        return None
    return int.from_bytes(cabecalho[18:20], "little" if cabecalho[5] == 1 else "big")


def _arquitetura_do_elf(caminho: Path) -> str | None:
    """A arquitetura de um ELF, lida dos bytes; `None` se não for ELF.

    Máquina que o mapa não conhece devolve `"desconhecida (0xNN)"` em vez de
    `None`: `None` aqui significa "não é ELF", e usá-lo para "é ELF de outra
    coisa" faria o arquivo cair no ramo de script e ser empacotado como se
    fosse código do console.
    """
    maquina = _elf_maquina(caminho)
    if maquina is None:
        return None
    return ELF_MQUINAS.get(maquina, f"desconhecida (e_machine 0x{maquina:x})")


def _entrypoint_wrapper(raiz: Path, rel_jogo: str, slug: str) -> str:
    """Cria `bin/<slug>`, que entra na pasta do jogo e executa o alvo.

    ## Por que um invólucro, e não mover o binário

    A primeira versão **movia** o executável para `bin/`, porque o `entrypoint`
    do `.giochi` tem de começar ali. Isso quebra jogo que resolve os dados ao
    lado do próprio binário: o `argv[0]` deixa de estar onde o autor o pôs.
    Medido em 01/12/2026 com o Terra do itch.io — o binário arm64 mora ao lado
    de `data.pod`, numa pasta que traz **três** binários (arm32, arm32-dyn e
    arm64).

    O invólucro atende aos dois lados: o `entrypoint` fica em `bin/`, como a
    regra manda, e a árvore do jogo fica intacta em `bin/jogo/`. O `cd` repete
    a garantia do launcher (`current_dir(app.dir)`), para quem rodar o
    invólucro de fora também acertar.

    ## Por que passa pelo `giochi-compat` (`GIOCHI-APP#15`)

    A árvore importada costuma ser um Godot 3 ou build de itch.io que pede
    X11/GLX, e o console só tem KMSDRM: o jogo morre com `cannot open display`.
    O `/usr/bin/giochi-compat` está em toda imagem e decide pelo `DT_NEEDED` do
    ELF — X11/Wayland → `cage` + Xwayland; SDL2, nativo ou script → direto no
    KMSDRM. O `cd` muda só o diretório de trabalho; o caminho do alvo vai
    absoluto para o `giochi-compat`, porque o cage roda o filho depois de
    outro `chdir`.
    """
    wrapper = raiz / "bin" / slug
    wrapper.write_text(
        "#!/bin/sh\n"
        "# Gerado pelo importador do itch.io — a árvore do jogo está em bin/jogo/.\n"
        'D="$(dirname "$0")"\n'
        'cd "$D/jogo" || exit 1\n'
        f'exec {COMPAT_BIN} -- "$D/jogo/{rel_jogo}" "$@"\n',
        encoding="utf-8",
    )
    wrapper.chmod(0o755)
    return f"bin/{slug}"


def _capa_do_import(nome: str, destino: Path, lado: int = 320) -> None:
    """Gera a capa 320x320 que o `.giochi` exige — do **nome**, sem arte.

    O `build_package` recusa pacote sem `capa.png` 320x320, e um jogo do itch.io
    não traz a nossa capa. Desenhar uma imagem de verdade exigiria arte que não
    existe; gerar do nome é o que o `musica` já faz (mesmo FNV-1a em JS), e
    mantém a regra: a capa é função do identificador, não um arquivo que
    envelhece separado.

    PNG escrito à mão (zlib + struct, stdlib): o programa de PC não tem dependência de
    terceiro, e `Pillow` não está no `.pyz`.
    """
    import struct
    import zlib

    # FNV-1a 64, o mesmo do `scripts/gerar-capa-musica.mjs`: o nome do jogo
    # decide o matiz nos dois lados.
    h = 0xCBF29CE484222325
    for b in nome.encode("utf-8"):
        h ^= b
        h = (h * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    matiz = h % 360

    # HSL→RGB com a mesma saturação/luminosidade do gerador do música.
    s_, l_ = 0.58, 0.42
    q = l_ * (1 + s_) if l_ < 0.5 else l_ + s_ - l_ * s_
    p_ = 2 * l_ - q

    def canal(t: float) -> int:
        x = t + 1 if t < 0 else (t - 1 if t > 1 else t)
        if x < 1 / 6:
            v = p_ + (q - p_) * 6 * x
        elif x < 0.5:
            v = q
        elif x < 2 / 3:
            v = p_ + (q - p_) * (2 / 3 - x) * 6
        else:
            v = p_
        return max(0, min(255, round(v * 255)))

    hh = (matiz % 360) / 360
    cor = (canal(hh + 1 / 3), canal(hh), canal(hh - 1 / 3))

    # Gradiente diagonal simples: dois tons do matiz, sem texto (fonte não
    # existe no pacote).
    linhas = bytearray()
    for y in range(lado):
        linhas.append(0)  # filtro 0 (None) por linha
        for x in range(lado):
            k = (x + y) / (2 * lado)
            linhas.extend(
                (
                    int(cor[0] * (1 - k) + 0x12 * k),
                    int(cor[1] * (1 - k) + 0x1B * k),
                    int(cor[2] * (1 - k) + 0x2B * k),
                )
            )

    def chunk(tipo: bytes, dados: bytes) -> bytes:
        return (
            struct.pack(">I", len(dados))
            + tipo
            + dados
            + struct.pack(">I", zlib.crc32(tipo + dados) & 0xFFFFFFFF)
        )

    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", lado, lado, 8, 2, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(bytes(linhas), 9))
    png += chunk(b"IEND", b"")
    destino.write_bytes(png)


def _raiz_do_app(extraido: Path) -> Path:
    """A pasta que contém o jogo, não o envelope do zip.

    Zip do itch.io costuma vir com **uma** pasta no topo (`Jogo/…`). Se houver
    mais de uma coisa na raiz, a raiz é o próprio diretório — senão o
    `metadata.json` ficaria ao lado da pasta e não dentro.
    """
    itens = [p for p in extraido.iterdir() if p.name not in ("__MACOSX",)]
    if len(itens) == 1 and itens[0].is_dir():
        return itens[0]
    return extraido


#: Extensões que nunca são o ponto de entrada. Cortar por extensão antes de
#: abrir o arquivo evita ler 20 bytes de cada textura de um jogo grande.
_NAO_EXECUTAVEIS = frozenset(
    {
        ".so", ".dll", ".dylib", ".txt", ".md", ".json", ".xml", ".html",
        ".png", ".jpg", ".jpeg", ".gif", ".bmp", ".svg", ".ttf", ".otf",
        ".zip", ".gz", ".xz", ".pak", ".pck", ".pod", ".dat", ".wad", ".love",
        ".ogg", ".wav", ".mp3", ".flac", ".mod", ".xm", ".it",
    }
)


#: Nome de script que é **lançador** do jogo, na raiz do pacote.
#:
#: Estes vêm antes de qualquer binário porque carregam o ambiente que o jogo
#: precisa — tipicamente `LD_LIBRARY_PATH` para o `lib/` que ele mesmo traz.
#: Medido em 01/12/2026 com o SuperTuxKart: o `run_game.sh` da raiz é o ponto de
#: entrada que o autor declara, e chamar o ELF direto falha em
#: `libopenal.so.1: cannot open shared object file`.
_LAUNCHERS = ("run_game.sh", "run.sh", "start.sh", "launch.sh", "play.sh", "game.sh", "main.sh")

#: Diretórios de biblioteca: nada dentro deles é ponto de entrada.
_DIRS_DE_BIBLIOTECA = frozenset({"lib", "lib64", "lib32", "libs", "libexec"})


def _eh_biblioteca(raiz: Path, caminho: Path) -> bool:
    """Biblioteca compartilhada: `*.so`, `*.so.N`, ou qualquer coisa em `lib*/`.

    ## O defeito que isto conserta, medido em 01/12/2026

    O SuperTuxKart traz os próprios `.so` em `lib/`. O primeiro deles em ordem
    alfabética, `libz.so.1`, passou por "binário do jogo" — e o invólucro gerado
    executava **uma biblioteca**:

    ```text
    exec "./lib/libz.so.1" "$@"
    ```

    A extensão `.so` estava na lista de exclusão, mas `libz.so.1` termina em
    `.1`: o filtro por **sufixo** não pega a versão do SONAME. E o diretório
    `lib/` é a marca mais forte de todas — biblioteca não é ponto de entrada.
    """
    import re

    if re.search(r"\.so(\.\d+)*$", caminho.name):
        return True
    return any(
        parte.lower() in _DIRS_DE_BIBLIOTECA
        for parte in caminho.relative_to(raiz).parts[:-1]
    )


def _achar_executavel(raiz: Path) -> Path | None:
    """O ponto de entrada do jogo — quem decide é o **conteúdo** e a convenção.

    ## A ordem, e o que cada degrau já custou

    1. **o lançador declarado na raiz** (`run_game.sh`, `start.sh`, …): é o que o
       autor escreveu para carregar o `LD_LIBRARY_PATH` do jogo. Chamar o ELF
       direto falha em SuperTuxKart com `libopenal.so.1` não encontrado.
    2. **ELF aarch64 fora de `lib*/`**: o bit de execução não existe no zip do
       itch.io (tudo 0644, medido), então o candidato é reconhecido pela
       assinatura `\\x7fELF`. Entre vários, aarch64 vence — o Terra traz arm32,
       arm32-dyn e arm64 na mesma pasta.
    3. **ELF de outra arquitetura**: só para a recusa nomear o que existe.
    4. **script ou executável**, para zip sem ELF nenhum.

    `libz.so.1` foi escolhido como "o binário" na primeira versão: a extensão
    `.so` estava excluída, mas a versão do SONAME não. Ver `_eh_biblioteca`.
    """
    for nome in _LAUNCHERS:
        alvo = raiz / nome
        if alvo.is_file():
            return alvo

    elfos: list[Path] = []
    executaveis: list[Path] = []
    scripts: list[Path] = []
    for p in sorted(raiz.rglob("*")):
        if not p.is_file() or p.is_symlink() or p.name == "metadata.json":
            continue
        if p.suffix.lower() in _NAO_EXECUTAVEIS:
            continue
        if _eh_biblioteca(raiz, p):
            continue
        if _elf_maquina(p) is not None:
            elfos.append(p)
        elif p.stat().st_mode & 0o111:
            executaveis.append(p)
        elif p.suffix.lower() == ".sh":
            scripts.append(p)

    if elfos:
        arm64 = [p for p in elfos if _arquitetura_do_elf(p) == "aarch64"]
        return _o_mais_provavel(arm64 or elfos, raiz)

    na_raiz = [p for p in scripts if p.parent == raiz]
    return _o_mais_provavel(na_raiz or executaveis or scripts, raiz)


def _elfos_da_arvore(raiz: Path) -> list[Path]:
    """Todo ELF de verdade na árvore, fora das bibliotecas do jogo.

    Serve para o caso em que o **entrypoint é script**: não há arquitetura para
    ler no script, mas há nos binários que ele vai executar. Ler de lá é medir o
    que o console vai rodar, em vez de afirmar por destino.
    """
    return [
        p
        for p in sorted(raiz.rglob("*"))
        if p.is_file()
        and not p.is_symlink()
        and p.suffix.lower() not in _NAO_EXECUTAVEIS
        and not _eh_biblioteca(raiz, p)
        and _elf_maquina(p) is not None
    ]


def _extrair_tar_seguro(origem: Path, destino: Path) -> None:
    """Extrai um tar recusando caminho que escapa do destino.

    `tarfile.extractall(filter="data")` só existe a partir do 3.12; o programa
    de PC roda no Python que o usuário tiver, e o do aparelho é 3.9. Então a
    checagem é feita aqui, arquivo a arquivo — caminho absoluto e `..` ficam de
    fora, e link simbólico cujo alvo sai da árvore também.

    Não é paranoia: o conteúdo vem de upload de terceiro, e extrair fora do
    destino escreveria em qualquer lugar do PC de quem importa.
    """
    import posixpath
    import tarfile

    with tarfile.open(origem) as tar:
        for membro in tar.getmembers():
            nome = membro.name
            if nome.startswith("/") or ".." in Path(nome).parts:
                continue
            if membro.issym() or membro.islnk():
                alvo = posixpath.normpath(
                    posixpath.join(posixpath.dirname(nome), membro.linkname)
                )
                if membro.linkname.startswith("/") or alvo.startswith(".."):
                    continue
            if not (membro.isfile() or membro.isdir() or membro.issym() or membro.islnk()):
                continue
            try:
                tar.extract(membro, destino)
            except (OSError, tarfile.TarError):
                continue


def _tornar_executaveis_os_elfs(raiz: Path) -> int:
    """Devolve o `+x` a todo arquivo que seja ELF; devolve quantos mudaram.

    Zip do itch.io não carrega bit de execução: os três binários do Terra vieram
    em 0644. O `.giochi` copia o modo do disco, então sem esta passada o pacote
    viaja sem `+x` e o console recusa na hora de executar.

    Não usa a lista de extensões de `_achar_executavel` para decidir: aqui a
    pergunta é "quais arquivos são programas?", e a resposta é o cabeçalho.
    """
    mudados = 0
    for p in raiz.rglob("*"):
        if not p.is_file() or p.is_symlink():
            continue
        if p.stat().st_mode & 0o111:
            continue
        if _elf_maquina(p) is None:
            continue
        p.chmod(0o755)
        mudados += 1
    return mudados


def _o_mais_provavel(candidatos: list[Path], raiz: Path) -> Path | None:
    """Desempate determinístico: raiz antes de subpasta, nome mais curto, A-Z.

    "Nome mais curto" é o que separa `jogo` de `jogo_tools`/`jogo_server` num
    pacote que traz utilitários junto; não é regra de jogo, é desempate — e por
    ser determinístico não muda entre duas importações do mesmo zip.
    """
    if not candidatos:
        return None
    return sorted(candidatos, key=lambda p: (p.parent != raiz, len(p.name), p.name))[0]


def _slug(texto: str) -> str:
    """`Meu Jogo: Deluxe!` → `meu-jogo-deluxe`."""
    import re
    import unicodedata

    normalizado = unicodedata.normalize("NFKD", texto)
    ascii_ = normalizado.encode("ascii", "ignore").decode("ascii").lower()
    limpo = re.sub(r"[^a-z0-9]+", "-", ascii_).strip("-")
    return limpo or "importado"


def raiz_do_repo() -> Path | None:
    """A raiz do repositório, quando existe.

    Devolve `None` dentro de um `.pyz`: ali `__file__` aponta para dentro do
    zip e não há `scripts/` ao lado. É a diferença entre "rodando do clone" e
    "rodando o pacote", e o painel diz qual dos dois — em vez de falhar com
    `FileNotFoundError` num caminho interno do zip.
    """
    candidato = Path(__file__).resolve()
    for pai in candidato.parents:
        if (pai / "scripts" / "aparelho.sh").is_file():
            return pai
    return None


def _pacote_giochi(caminho: str) -> Path:
    p = _resolver(caminho)
    if p.suffix != ".giochi":
        raise ErroDeAcao(f"não é um pacote .giochi: {caminho}")
    if not p.is_file():
        raise ErroDeAcao(f"pacote não encontrado: {caminho} (resolvido para {p})")
    return p


#: Marcador entre as seções da sonda. Texto de controle próprio porque a saída
#: é lida e não interpretada: `\x00` some em alguns transportes e `---` aparece
#: em mensagem de erro do shell.
_MARCA_SONDA = "@@GIOCHI@@"

#: O que se pergunta ao console. Uma linha, `sh` puro, sem `jq`/`python` no
#: aparelho: o que existe lá é BusyBox.
_SONDA = (
    "cat /etc/giochi/build-info.txt 2>/dev/null; echo '" + _MARCA_SONDA + "'; "
    "uname -m 2>/dev/null; echo '" + _MARCA_SONDA + "'; "
    "df -Pk /user 2>/dev/null | tail -1; echo '" + _MARCA_SONDA + "'; "
    "pidof giochi-launcher 2>/dev/null || echo 0"
)


def _interpretar_sonda(saida: str) -> dict[str, Any] | None:
    """Lê a resposta do console; `None` quando a resposta não é de um Giochi.

    Puro de propósito: tudo o que dá errado na descoberta é **formato** —
    `df` que muda de coluna, build-info de imagem velha, `pidof` ausente — e
    isso se testa sem aparelho na mesa.

    A identidade vem do `build-info.txt`, não do `hostname`: o nome do aparelho
    muda com a imagem (já foi `giochi-system-x55` e `giochi-r35s`), e o arquivo
    é o contrato escrito em `AGENTS.md` §12.
    """
    partes = saida.split(_MARCA_SONDA)
    if len(partes) < 4:
        return None

    info: dict[str, str] = {}
    for linha in partes[0].splitlines():
        if "=" in linha:
            chave, _, valor = linha.partition("=")
            info[chave.strip()] = valor.strip()
    # `device=` é o que distingue o aparelho de um SSH que respondeu outra
    # coisa (roteador, PC, container): sem esta chave não há console.
    if not info.get("device"):
        return None

    arquitetura = partes[1].strip() or info.get("arch", "")
    livre = total = None
    campos = partes[2].split()
    # `df -Pk`: sistema, blocos de 1K, usados, disponíveis, %, ponto.
    if len(campos) >= 4 and campos[3].isdigit():
        livre = int(campos[3]) * 1024
        if campos[1].isdigit():
            total = int(campos[1]) * 1024

    launcher = partes[3].strip()
    return {
        "device": info.get("device", ""),
        "device_name": info.get("device_name") or info.get("device", ""),
        "build": info.get("version", ""),
        "commit": info.get("commit", ""),
        "arch": arquitetura,
        "livre_bytes": livre,
        "total_bytes": total,
        "launcher": launcher not in ("", "0"),
    }


def _candidatos_de_host(host: str | None) -> list[str]:
    """Os endereços a sondar, na ordem — o mesmo contrato do `aparelho.sh`.

    `GIOCHI_DEVICE` primeiro porque é o que o usuário escolheu; depois
    `GIOCHI_CANDIDATOS` (o que os scripts usam) e por fim o IP fixo do `usb0`,
    que responde em menos de um segundo quando o cabo está plugado.

    A varredura da /24 **não** está aqui: ela leva o tempo de uma rede inteira e
    este pedido sai de um clique. Quem precisa varrer usa
    `bash scripts/aparelho.sh procurar`, que já faz isso com paralelismo.
    """
    lista: list[str] = []
    for bruto in (
        host or "",
        os.environ.get("GIOCHI_DEVICE", ""),
        os.environ.get("GIOCHI_CANDIDATOS", ""),
        "10.55.0.2",
    ):
        for item in bruto.replace(",", " ").split():
            if item and item not in lista:
                lista.append(item)
    return lista


#: Senha que a imagem de desenvolvimento traz de fábrica.
#:
#: Está escrita no `GIOCHI-SYSTEM` (`scripts/build-device.sh`, `SENHA_PADRAO`) e
#: é trocada quando a imagem é publicada com senha própria. Serve como **dica** na
#: tela, não como credencial embutida: o campo vem vazio e o usuário decide.
SENHA_DE_DESENVOLVIMENTO = "giochi-dev"

#: Chaves públicas do PC que podem ser oferecidas ao console.
_CHAVES_PUBLICAS = ("id_ed25519.pub", "id_ecdsa.pub", "id_rsa.pub")


def _ssh_base(host: str, tempo: float = 3.0) -> list[str]:
    """O prefixo comum de todo comando ssh do painel.

    `StrictHostKeyChecking=no` porque a host key muda **a cada regravação** do
    cartão, e o aviso de MITM num aparelho na própria mesa manda procurar o
    problema errado. `ConnectTimeout=3` porque o `usb0` responde em 0,5 s ou não
    responde.
    """
    return [
        "ssh",
        "-o", "StrictHostKeyChecking=no",
        "-o", f"ConnectTimeout={max(int(tempo), 1)}",
        "-o", "PubkeyAuthentication=yes",
        f"root@{host}",
    ]


def _comando_com_senha(
    host: str, senha: str, comando_remoto: str, tempo: float = 3.0
) -> tuple[list[str], dict[str, str], str | None]:
    """Monta o comando ssh autenticando por **senha**, sem `sshpass` obrigatório.

    ## Por que isto existe, e o defeito que ele conserta

    O painel usava `BatchMode=yes` sempre — postura certa para script, e ela
    **proíbe** o ssh de pedir senha. Consequência medida em 01/12/2026: numa
    imagem recém-gravada, `authorized_keys` está vazio (o reflash apaga), o
    painel dizia "nenhum console respondeu" com o aparelho respondendo em 0,5 s
    por SSH. A tela mandava conferir o cabo, que estava plugado.

    O `aparelho.sh` já resolvia isso com `GIOCHI_SENHA`; o painel não tinha como
    receber a senha do usuário, que é quem está na frente do aparelho.

    ## Os dois caminhos, e por que os dois

    `sshpass` é o mais direto, e nem sempre existe (não está neste host de
    desenvolvimento). Sem ele, `SSH_ASKPASS` com `SSH_ASKPASS_REQUIRE=force`
    funciona desde o OpenSSH 8.4 e não precisa de terminal — mas precisa de um
    **arquivo executável** que imprima a senha, e esse arquivo é temporário e
    apagado antes de o processo terminar.

    Devolve `(argv, ambiente, arquivo_temporário)`. Quem chama **tem** de apagar
    o temporário no `finally`: senha em disco, mesmo em `/tmp` com 0700, é
    credencial que sobra.
    """
    import tempfile

    argv = _ssh_base(host, tempo)
    ambiente = dict(os.environ)

    if shutil.which("sshpass"):
        return (["sshpass", "-p", senha] + argv + [comando_remoto], ambiente, None)

    fd, caminho = tempfile.mkstemp(prefix="giochi-askpass-", suffix=".sh")
    with os.fdopen(fd, "w", encoding="utf-8") as fh:
        fh.write("#!/bin/sh\nprintf '%s\\n' " + _aspas_sh(senha) + "\n")
    os.chmod(caminho, 0o700)
    ambiente["SSH_ASKPASS"] = caminho
    ambiente["SSH_ASKPASS_REQUIRE"] = "force"
    # `DISPLAY` vazio já basta no OpenSSH 8.4+; definir evita que uma variável
    # herdada aponte para um X que não existe e o askpass falhe por engano.
    ambiente.setdefault("DISPLAY", ":0")
    return (argv + [comando_remoto], ambiente, caminho)


def _aspas_sh(texto: str) -> str:
    """Aspas simples para `sh`, com a aspa simples escapada como `'\\''`."""
    return "'" + texto.replace("'", "'\\''") + "'"


def _ssh_correr(
    host: str,
    comando_remoto: str,
    *,
    senha: str = "",
    tempo: float = 3.0,
) -> subprocess.CompletedProcess[str] | None:
    """Roda um comando no console; `None` quando não deu para falar com ele.

    Sem senha usa **chave** (`BatchMode=yes`, falha rápido). Com senha usa o
    caminho de `_comando_com_senha`. FileNotFoundError sobe como `ErroDeAcao`
    porque "não há ssh nesta máquina" é diagnóstico diferente de "o console não
    respondeu".
    """
    temporario: str | None = None
    try:
        if senha:
            argv, ambiente, temporario = _comando_com_senha(host, senha, comando_remoto, tempo)
        else:
            argv = _ssh_base(host, tempo) + ["-o", "BatchMode=yes", comando_remoto]
            ambiente = dict(os.environ)
        return subprocess.run(
            argv, capture_output=True, text=True, timeout=tempo + 15, env=ambiente
        )
    except FileNotFoundError:
        raise ErroDeAcao(
            "não achei o `ssh` no PATH — sem ele o painel não alcança o console "
            "pelo cabo. Instale o cliente OpenSSH (no Windows, Recurso Opcional)."
        ) from None
    except subprocess.TimeoutExpired:
        return None
    finally:
        if temporario:
            try:
                os.unlink(temporario)
            except OSError:
                pass


def _procurar_console(
    host: str, senha: str = "", tempo: float = 3.0
) -> dict[str, Any] | None:
    """Uma tentativa de SSH, e o resultado diz **como** autenticou."""
    r = _ssh_correr(host, _SONDA, senha=senha, tempo=tempo)
    if r is None or r.returncode != 0:
        return None
    dados = _interpretar_sonda(r.stdout or "")
    if dados is None:
        return None
    return {"host": host, "usuario": "root", "auth": "senha" if senha else "chave", **dados}


def chaves_publicas_do_pc() -> list[str]:
    """As chaves públicas que este PC tem para oferecer ao console."""
    achadas = []
    for nome in _CHAVES_PUBLICAS:
        caminho = Path.home() / ".ssh" / nome
        try:
            if caminho.is_file():
                achadas.append(caminho.read_text(encoding="utf-8").strip())
        except OSError:
            continue
    return [c for c in achadas if c]


#: Instalação da chave no aparelho, em três pedaços para o `sh` ler sem susto.
#:
#: A linha é montada assim porque a alternativa — uma string só com `print '...'`
#: dentro — já custou um `SyntaxError` neste arquivo: aspas simples dentro de
#: aspas simples. Pedaço colado é chato de ler e impossível de errar.
_SCRIPT_INSTALAR_CHAVE = (
    "mkdir -p /root/.ssh && chmod 700 /root/.ssh && "
    "for k in " 
)
_SCRIPT_INSTALAR_CHAVE_FIM = (
    "; do grep -qxF \"$k\" /root/.ssh/authorized_keys 2>/dev/null || "
    "printf '%s\\n' \"$k\" >> /root/.ssh/authorized_keys; done; "
    "chmod 600 /root/.ssh/authorized_keys; "
    "wc -l < /root/.ssh/authorized_keys"
)


def preparar_acesso(host: str | None = None, senha: str = "") -> dict[str, Any]:
    """Instala a chave pública deste PC no `authorized_keys` do console.

    ## Por que isto é uma ação da interface

    Regravar o cartão apaga `/root/.ssh/authorized_keys` — o reflash troca a
    imagem inteira. Sem a chave, **todo** envio pelo painel vira "não achei o
    console", e o remédio (entrar por senha e instalar a chave) morava só no
    `aparelho.sh`, no terminal.

    O que esta função faz, na ordem: acha o console (por senha), cria
    `/root/.ssh` com 0700, acrescenta a chave se ela ainda não estiver lá, e
    **devolve o endereço já autenticado** para a tela preencher o campo de envio.
    """
    if not senha:
        raise ErroDeAcao(
            "informe a senha do console para instalar a chave — é ela que autoriza "
            "a gravação no aparelho"
        )
    chaves = chaves_publicas_do_pc()
    if not chaves:
        raise ErroDeAcao(
            "este PC não tem chave pública SSH. Gere uma com "
            "`ssh-keygen -t ed25519` e tente de novo"
        )

    erros = []
    for candidato in _candidatos_de_host(host):
        console = _procurar_console(candidato, senha=senha)
        if console is None:
            erros.append(f"{candidato}: não respondeu com essa senha")
            continue

        # `grep -qxF || >>` é o que torna a operação idempotente: repetir não
        # duplica a linha, e a chave que já estava lá (de outra máquina) fica.
        #
        # As chaves são **itens** do `for`, cada uma entre aspas: a primeira
        # versão pôs `printf` no lugar dos itens e o `sh` respondeu
        # `syntax error: unexpected ";" (expecting "do")`.
        remoto = (
            _SCRIPT_INSTALAR_CHAVE
            + " ".join(_aspas_sh(c) for c in chaves)
            + _SCRIPT_INSTALAR_CHAVE_FIM
        )
        r = _ssh_correr(candidato, remoto, senha=senha)
        if r is None or r.returncode != 0:
            erros.append(f"{candidato}: a senha funcionou, mas gravar a chave falhou")
            continue

        # Confere pelo caminho que importa: a **chave**, não a senha. Gravar e
        # supor que funcionou é o "ferramenta que mede a intenção".
        confirma = _procurar_console(candidato)
        if confirma is None:
            erros.append(
                f"{candidato}: a chave foi gravada mas a autenticação por chave "
                "ainda falha — confira /root/.ssh/authorized_keys e as permissões"
            )
            continue

        return {
            "ok": True,
            "host": candidato,
            "chaves": len(chaves),
            "console": confirma,
            "detalhe": (
                f"chave instalada em {candidato} — o painel agora entra sem senha, "
                "e isso vale até regravar o cartão"
            ),
            "erros": erros,
        }

    return {"ok": False, "host": "", "chaves": len(chaves), "erros": erros}


def consoles(host: str | None = None, senha: str = "") -> dict[str, Any]:
    """Onde o console está: pelo **cabo/rede (SSH)** e pelo **cartão/MTP**.

    ## Por que SSH, e por que a seção anterior mentia

    `destinos()` responde "onde eu posso copiar arquivos": cartão montado ou MTP
    pelo gvfs. Com o X55 ligado no cabo USB, ele **não** aparece como volume —
    o cabo do console dá uma interface de rede (`usb0`, 10.55.0.2) e o MTP só
    sobe se o aparelho exportar o volume. Medido em 01/12/2026: aparelho
    acessível por `ssh` em 0,5 s e a tela dizendo "nenhum destino encontrado".

    Aqui os dois caminhos são reportados **separados**, com o fato medido em
    cada um. "Não achei" deixa de ser uma frase só.

    `cabo` diz se existe uma interface do PC na faixa 10.55.0.0/24 — é o que
    separa "o cabo não está conectado" de "está conectado e o console não
    respondeu". Sem esse dado, o usuário confere o cabo duas vezes à toa.

    ## `senha` existe porque imagem recém-gravada não tem a nossa chave

    Regravar o cartão apaga `/root/.ssh/authorized_keys`. Com `BatchMode=yes`
    (postura certa para script) o ssh **não pede** senha, então o painel dizia
    "nenhum console respondeu" com o aparelho a 0,5 s de distância — medido em
    01/12/2026, numa instalação limpa. A tela agora aceita a senha e diz **como**
    autenticou (`auth`: `chave` ou `senha`), porque "conectou" esconde a
    pergunta seguinte: vai continuar funcionando no próximo boot?
    """
    achados: list[dict[str, Any]] = []
    tentados: list[str] = []
    aviso = ""
    for candidato in _candidatos_de_host(host):
        tentados.append(candidato)
        if any(c["host"] == candidato for c in achados):
            continue
        try:
            console = _procurar_console(candidato, senha=senha)
        except ErroDeAcao as exc:
            # Sem `ssh` no PATH (Windows sem o Recurso Opcional, imagem mínima),
            # a descoberta por cabo não existe — mas o cartão e o MTP continuam
            # válidos. Derrubar o pedido inteiro esconderia os dois.
            aviso = str(exc)
            break
        if console is not None:
            achados.append(console)

    cartoes = []
    for d in destino_mod.todos():
        livre, total = destino_mod.espaco_livre(d.caminho)
        cartoes.append({
            "caminho": str(d.caminho),
            "tipo": d.tipo,
            "livre": destino_mod.bytes_legivel(livre),
            "livre_bytes": livre,
            "total_bytes": total,
        })

    return {
        "consoles": [
            {
                **c,
                "livre": destino_mod.bytes_legivel(c["livre_bytes"])
                if c["livre_bytes"] is not None
                else "",
                "total": destino_mod.bytes_legivel(c["total_bytes"])
                if c["total_bytes"] is not None
                else "",
            }
            for c in achados
        ],
        "cartoes": cartoes,
        "cabo": _estado_do_cabo(),
        "tentados": tentados,
        "aviso": aviso,
    }


#: Lista o que está **instalado** no console — diretórios com `metadata.json`.
#:
#: É a mesma regra do launcher (`varrer`): o cartão é um diretório com metadata,
#: não um `.giochi`. Perguntar por arquivo `.giochi` aqui responderia "instalado"
#: para um pacote que o launcher nunca vai enxergar — a confusão que esta função
#: existe para desfazer.
_LISTA_INSTALADOS = (
    "for d in /user/apps/* /user/games/*; do "
    '[ -f "$d/metadata.json" ] && echo "${d##*/}"; '
    "done 2>/dev/null; true"
)


def espaco_no_console(host: str | None = None, senha: str = "") -> dict[str, Any] | None:
    """Quanto cabe na partição de dados (`/user`) do console, por SSH.

    `None` = não consegui medir (sem console, ou sem `df`). **`None` não é zero**:
    a checagem de espaço trata "não sei" como "não recuse", porque recusar um
    envio por falta de uma medida bloqueia o usuário com uma informação que não
    temos.
    """
    for candidato in _candidatos_de_host(host):
        r = _ssh_correr(
            candidato, "df -Pk /user 2>/dev/null | tail -1", senha=senha, tempo=6
        )
        if r is None or r.returncode != 0:
            continue
        campos = (r.stdout or "").split()
        if len(campos) >= 4 and campos[3].isdigit() and campos[1].isdigit():
            return {
                "host": candidato,
                "livre_bytes": int(campos[3]) * 1024,
                "total_bytes": int(campos[1]) * 1024,
                "ponto": campos[5] if len(campos) > 5 else "/user",
            }
        return None
    return None


def instalados_no_console(host: str | None = None, senha: str = "") -> dict[str, Any]:
    """Os slugs instalados no console, por SSH.

    ## Por que o painel precisa saber isto

    A pasta padrão de saída é `dist/pacotes`, e ela guarda **arquivos** `.giochi`.
    O launcher não lê arquivo: ele varre `/user/{apps,games}` procurando
    **diretório com `metadata.json`**. Quem tem um pacote em `dist/pacotes` e não
    mandou não vê cartão nenhum — e, sem esta coluna, a tela não tem como dizer
    a diferença entre "não instalei" e "instalei e não aparece".

    Medido em 01/12/2026: `supertuxkart.giochi` estava em `dist/pacotes` desde o
    import, e a pergunta foi "o jogo não aparece no launcher". Ele nunca tinha
    sido instalado — o dado estava certo no disco e a tela não dizia.
    """
    for candidato in _candidatos_de_host(host):
        r = _ssh_correr(candidato, _LISTA_INSTALADOS, senha=senha, tempo=6)
        if r is None or r.returncode != 0:
            continue
        slugs = sorted({linha.strip() for linha in (r.stdout or "").splitlines() if linha.strip()})
        return {"host": candidato, "slugs": slugs, "total": len(slugs)}
    return {
        "host": "",
        "slugs": [],
        "total": 0,
        "erro": "nenhum console respondeu — o status 'instalado' não pôde ser conferido",
    }


def portmaster_no_console(
    host: str | None = None, senha: str = ""
) -> dict[str, Any]:
    """Baixa o PortMaster.zip e o instala no console — o artefato de terceiro.

    ## Por que o painel tem isto

    O PortMaster não é conteúdo da loja: o `.zip` dele vem de um repositório
    público, **sem assinatura**, com GPL-2.0/LGPL-2.1 dentro. Ele entra em
    `sideload`, não em `itens` (§7.1 do `docs/portmaster.md`).

    E o runtime que ele precisa — `python3` + `bubblewrap` — **não se baixa**:
    é pacote do Buildroot, presente só quando a imagem é construída com
    `GIOCHI_WITH_PORTMASTER=1` (22,7 MiB, medido). Quem procura um arquivo
    "python3 + bubblewrap" para copiar não vai achar, e a tela precisa dizer
    isso em vez de falhar com "command not found" no meio da extração.

    Medido em 01/12/2026, respondendo exatamente essa pergunta: o `/roms` do
    aparelho é **symlink** para `/user`, então não há pasta a povoar no PC.

    A implementação fica no `aparelho.sh portmaster` (uma só, como no `enviar`):
    o `.pyz` não leva o script e o modo cai na mensagem que ensina o caminho.
    """
    raiz = raiz_do_repo()
    if raiz is None:
        raise ErroDeAcao(
            "instalar o PortMaster precisa do repositório (scripts/aparelho.sh e "
            "app/pc/store não acompanham o .pyz); rode a partir do clone"
        )

    # O runtime é conferido **antes** do download: sem ele não há sandbox, e
    # baixar 24 MB para reprovar na extração é o tipo de espera que parece
    # travamento. `None` de `_ssh_correr` é "não respondeu", não "não tem".
    for candidato in _candidatos_de_host(host):
        r = _ssh_correr(
            candidato,
            "command -v python3 >/dev/null && command -v bwrap >/dev/null "
            "&& echo RUNTIME_OK || echo RUNTIME_FALTA",
            senha=senha,
            tempo=6,
        )
        if r is None or r.returncode != 0:
            continue
        if "RUNTIME_FALTA" in (r.stdout or ""):
            raise ErroDeAcao(
                "este console não tem python3 + bubblewrap, e eles **não se "
                "instalam por aqui**: são pacotes do Buildroot. A imagem precisa "
                "ser construída com GIOCHI_WITH_PORTMASTER=1 "
                "(fragmento GIOCHI-SYSTEM/config/portmaster.fragment, ~22,7 MiB). "
                "Sem os dois não existe sandbox para conteúdo de terceiro."
            )
        break

    comando = ["bash", str(raiz / "scripts" / "aparelho.sh"), "portmaster"]
    ambiente = dict(os.environ)
    if host:
        ambiente["GIOCHI_DEVICE"] = host
    if senha:
        ambiente["GIOCHI_SENHA"] = senha
    return _executar(comando, ambiente, modo="portmaster", tamanho_bytes=24642993)


def estado_portmaster(host: str | None = None, senha: str = "") -> dict[str, Any]:
    """O `giochi-ports --status` do console, para a tela mostrar o estado real."""
    for candidato in _candidatos_de_host(host):
        r = _ssh_correr(candidato, "giochi-ports --status 2>&1", senha=senha, tempo=8)
        if r is None or r.returncode != 0:
            continue
        texto = r.stdout or ""
        return {
            "host": candidato,
            "instalado": "PortMaster:" in texto,
            "pronto": "pronto" in texto,
            "versao": next(
                (linha.split(":", 1)[1].strip() for linha in texto.splitlines()
                 if linha.strip().startswith("versao:")), ""),
            "saida": texto.strip(),
        }
    return {"host": "", "instalado": False, "pronto": False, "versao": "",
            "saida": "", "erro": "nenhum console respondeu"}


def emuladores() -> list[dict[str, Any]]:
    """O catalogo de emuladores/cores de terceiro que a loja baixa para `/user`.

    Vem do `giochi_store/emuladores.json` (o mesmo que viaja no `.pyz`): a lista
    nao e' escrita de novo aqui, senao as duas envelheceriam diferente.
    """
    try:
        return emuladores_mod.ler_padrao()
    except emuladores_mod.EmuladorError as exc:
        raise ErroDeAcao(f"catalogo de emuladores invalido: {exc}") from exc


def emuladores_no_console(
    host: str | None = None, senha: str = ""
) -> dict[str, Any]:
    """Catalogo + o que ja' esta' em `/user` no console (marcador de cada item).

    Sem console respondendo, `instalado` fica `None` — "nao medido" nao e'
    "ausente", e a tela nao pode pintar de vermelho o que ninguem olhou.
    """
    itens = []
    for item in emuladores():
        itens.append({**item, "instalado": None})

    # Um comando por item, todos numa ida só ao console.
    linhas = []
    for item in itens:
        marcador = _aspas_sh(f"/user/{item['marcador']}")
        ident = _aspas_sh(item["id"])
        linhas.append(
            f"if [ -f {marcador} ]; then echo {ident}=sim; else echo {ident}=nao; fi"
        )
    script = "; ".join(linhas)

    for candidato in _candidatos_de_host(host):
        r = _ssh_correr(candidato, script, senha=senha, tempo=8)
        if r is None or r.returncode != 0:
            continue
        vistos: dict[str, bool] = {}
        for linha in (r.stdout or "").splitlines():
            if "=" not in linha:
                continue
            ident, valor = linha.strip().split("=", 1)
            if valor in ("sim", "nao"):
                vistos[ident] = valor == "sim"
        if not vistos:
            continue
        for item in itens:
            if item["id"] in vistos:
                item["instalado"] = vistos[item["id"]]
        return {"host": candidato, "emuladores": itens, "erro": ""}

    return {
        "host": "",
        "emuladores": itens,
        "erro": "nenhum console respondeu — o estado dos emuladores não foi medido",
    }


def emulador_no_console(
    ident: str,
    host: str | None = None,
    senha: str = "",
    arquivo: str | None = None,
) -> dict[str, Any]:
    """Instala um emulador/cores de terceiro no console pelo `aparelho.sh`.

    A implementacao fica **uma só** no `aparelho.sh emulador`: o `.pyz` nao leva
    o script, e duplicar aqui a sequencia (baixa -> confere -> scp -> ferramenta
    do sistema) envelheceria diferente da CLI. E' a mesma escolha do PortMaster.
    """
    try:
        item = emuladores_mod.resolver(emuladores(), ident)
    except emuladores_mod.EmuladorError as exc:
        raise ErroDeAcao(str(exc)) from exc

    raiz = raiz_do_repo()
    if raiz is None:
        raise ErroDeAcao(
            "instalar emulador precisa do repositório (scripts/aparelho.sh e o "
            "catálogo não acompanham o .pyz); rode a partir do clone"
        )

    comando = ["bash", str(raiz / "scripts" / "aparelho.sh"), "emulador", item["id"]]
    if arquivo:
        comando += ["--arquivo", arquivo]
    ambiente = dict(os.environ)
    if host:
        ambiente["GIOCHI_DEVICE"] = host
    if senha:
        ambiente["GIOCHI_SENHA"] = senha
    return _executar(
        comando, ambiente, modo="emulador", tamanho_bytes=item["tamanho_bytes"]
    )


def _estado_do_cabo() -> dict[str, Any]:
    """Se o PC tem endereço na faixa do `usb0` — o cabo do console.

    Lido do `ip` quando ele existe. Sem `ip` (Windows, macOS), o campo fica
    `None` e a tela **não afirma** nada: `None` não é "cabo fora".
    """
    try:
        r = subprocess.run(
            ["ip", "-4", "-o", "addr", "show"], capture_output=True, text=True, timeout=5
        )
    except (FileNotFoundError, subprocess.TimeoutExpired):
        return {"conectado": None, "endereco": "", "detalhe": "sem o comando `ip` para conferir"}
    if r.returncode != 0:
        return {"conectado": None, "endereco": "", "detalhe": "o `ip` não respondeu"}
    for linha in (r.stdout or "").splitlines():
        # "3: enx0247494f4348    inet 10.55.0.1/24 brd ... scope global"
        campos = linha.split()
        if len(campos) >= 4 and campos[2] == "inet" and campos[3].startswith("10.55.0."):
            return {
                "conectado": True,
                "endereco": f"{campos[1]} {campos[3]}",
                "detalhe": "interface do cabo do console no PC",
            }
    return {
        "conectado": False,
        "endereco": "",
        "detalhe": "nenhuma interface do PC na faixa 10.55.0.0/24 (cabo usb não conectado)",
    }


def enviar(
    pacote: str,
    modo: str = "ssh",
    host: str | None = None,
    *,
    aceitar_sideload: bool = False,
    senha: str = "",
) -> dict[str, Any]:
    """Leva um `.giochi` ao console, e diz **o que** aconteceu.

    ## Por que dois modos, e por que só um instala

    Copiar o `.giochi` para `<cartão>/games` **não instala**: o launcher varre
    `/user/games` procurando *diretórios* de app, e quem transforma o pacote em
    diretório é o `extrair-pacote.sh`, que roda **no aparelho**. Medido ao
    investigar o botão "Enviar" (01/12/2026) — a interface prometeria
    instalação e entregaria um arquivo parado.

    | modo | o que faz | instala? |
    | --- | --- | --- |
    | `ssh` | `aparelho.sh instalar-pacote`: verifica → envia → extrai → republica o catálogo | **sim** |
    | `cartao` | copia o `.giochi` para `<destino>/games` | **não** — nada no aparelho extrai sozinho |

    ## O modo `cartao` **não** se completa no boot (medido em 01/12/2026)

    Até aqui esta docstring (e a mensagem da tela) dizia "o aparelho extrai no
    próximo boot". **Não extrai.** O `Giochi System` não tem nenhum serviço de
    init que leia `.giochi`: o `instalar-do-cartao` é um comando do **PC**
    (`scripts/aparelho.sh`), não do aparelho. O arquivo fica em `games/` para
    sempre, e o launcher — que lista diretórios com `metadata.json` — não o vê.

    O modo continua existindo porque copiar por cartão é útil quando o cabo não
    está disponível; o que ele promete agora é o que ele faz.

    O modo `ssh` precisa do repositório (o `.pyz` não leva `aparelho.sh`); o
    `cartao` funciona também empacotado, porque o store vai dentro.
    """
    # O modo é validado **antes** do arquivo: um valor inválido é erro de quem
    # chamou, e a resposta tem de ensinar os dois válidos em vez de reclamar do
    # caminho — que pode nem ser o problema.
    if modo not in ("ssh", "cartao"):
        raise ErroDeAcao(f"modo desconhecido: {modo} (use ssh ou cartao)")

    arquivo = _pacote_giochi(pacote)

    if modo == "ssh":
        raiz = raiz_do_repo()
        if raiz is None:
            raise ErroDeAcao(
                "o modo ssh precisa do repositório (scripts/aparelho.sh não acompanha o .pyz);"
                " use --modo cartao ou rode a partir do clone"
            )
        # Pacote sem `.manifest.json` é conteúdo de terceiro (jogo do itch.io
        # empacotado aqui). O aparelho recusa por padrão, e é o certo — então
        # quem instala tem de **dizer** que aceita. Silenciar aqui faria a tela
        # instalar sem procedência verificada sem nunca avisar.
        sem_assinatura = not Path(str(arquivo) + ".manifest.json").is_file()
        if sem_assinatura and not aceitar_sideload:
            raise ErroDeAcao(
                f"{arquivo.name} não tem assinatura (é conteúdo de terceiro). "
                "Confirme a instalação assim mesmo: a estrutura será conferida, a "
                "procedência não (--aceitar-sideload)."
            )
        # ## Espaço: recusar antes de mover 800 MB pelo cabo
        #
        # Medido em 01/12/2026: um `.giochi` de 803 MiB num `/user` de 696 MiB
        # livres. O `scp` levaria o arquivo inteiro para o aparelho para falhar
        # no `tar` com "no space left on device" — dezenas de minutos de cabo
        # USB para uma resposta que o painel tinha em uma linha.
        #
        # O que **não** se faz aqui: recusar quando a medida falhou. `None` é
        # "não sei", e bloquear por falta de dado é pior que tentar.
        espaco = espaco_no_console(host, senha=senha)
        if espaco is not None:
            tamanho = arquivo.stat().st_size
            if tamanho > espaco["livre_bytes"]:
                ocuparia = 100 * tamanho / max(espaco["total_bytes"], 1)
                raise ErroDeAcao(
                    f"não cabe: {arquivo.name} tem "
                    f"{destino_mod.bytes_legivel(tamanho)} e o console tem "
                    f"{destino_mod.bytes_legivel(espaco['livre_bytes'])} livres em "
                    f"{espaco['ponto']} (de {destino_mod.bytes_legivel(espaco['total_bytes'])}). "
                    f"O pacote ocuparia {ocuparia:.0f}% da partição de dados inteira. "
                    "Libere espaço no console, ou instale por cartão SD."
                )

        comando = ["bash", str(raiz / "scripts" / "aparelho.sh"), "instalar-pacote"]
        if aceitar_sideload:
            comando.append("--aceitar-sideload")
        comando.append(str(arquivo))
        ambiente = dict(os.environ)
        if host:
            ambiente["GIOCHI_DEVICE"] = host
        if senha:
            # `aparelho.sh` já sabe autenticar por senha (`GIOCHI_SENHA`) —
            # reaproveitar é melhor que uma segunda implementação de SSH aqui,
            # que envelheceria diferente da primeira. Sem senha, ele usa a chave.
            ambiente["GIOCHI_SENHA"] = senha
        return _executar(
            comando, ambiente, modo="ssh", tamanho_bytes=arquivo.stat().st_size
        )

    alvo = destino_mod.descobrir()
    if alvo is None:
        raise ErroDeAcao(
            "nenhum destino encontrado — coloque o cartão no leitor ou ligue o console no USB.\n"
            + destino_mod.resumo()
        )
    games = destino_mod.games_de(alvo)

    # `from giochi_store import catalogo` traria a **função** (`__init__` a
    # reexporta com o mesmo nome do módulo), e `catalogo.varrer` estouraria com
    # `'function' object has no attribute 'varrer'`. O módulo vem do caminho
    # completo — medido ao rodar o teste, não deduzido.
    from giochi_store.catalogo import varrer as varrer_pacotes
    from giochi_store.cli import instalar as copiar_pacotes

    pacotes_lidos = [p for p in varrer_pacotes(arquivo.parent) if p.caminho == arquivo]
    if not pacotes_lidos:
        raise ErroDeAcao(f"o store não reconheceu o pacote: {arquivo}")

    copiados, falhas = copiar_pacotes(
        pacotes_lidos, games, dry_run=False, aceitar_sideload=True
    )
    instala = copiados == 1 and falhas == 0
    return {
        "ok": instala,
        "modo": "cartao",
        "destino": str(games),
        "copiados": copiados,
        "falhas": falhas,
        "detalhe": (
            f"copiado para {games} — **não instalado**: o launcher lê diretórios, "
            "e nada no aparelho extrai .giochi sozinho. Para instalar, rode "
            "`aparelho.sh instalar-do-cartao` (com o cartão num leitor) ou use o modo ssh."
            if instala
            else f"o store não copiou: {falhas} falha(s)"
        ),
    }


def _espera_para(tamanho_bytes: int | None) -> float:
    """Quanto esperar por um envio, a partir do tamanho do pacote.

    ## Por que o teto fixo de 180 s deixou de servir

    Enquanto o `/user` do console tinha 702 MiB (pedido 7 do §17, hoje
    corrigido), nenhum pacote grande chegava a ser enviado — a recusa de espaço
    acontecia antes. Com 115 GiB, um jogo de 800 MiB passa: são ~30 s de `scp`
    em USB 2.0 **mais** a extração no cartão SD, que é a parte lenta.

    A conta é deliberadamente folgada: 5 MiB/s cobre `scp` e `tar` somados num
    cartão modesto, e o piso de 180 s mantém o comportamento antigo para pacote
    pequeno. Estourar este prazo **não** cancela a instalação no aparelho (ver a
    mensagem em `_executar`), então errar para cima custa espera; errar para
    baixo faz o usuário achar que falhou quando ainda estava rodando.
    """
    if not tamanho_bytes or tamanho_bytes <= 0:
        return 180.0
    return max(180.0, 60.0 + tamanho_bytes / (5 * 1024 * 1024))


def _executar(
    comando: list[str],
    ambiente: dict[str, str],
    modo: str,
    *,
    tamanho_bytes: int | None = None,
) -> dict[str, Any]:
    """Roda um comando e devolve saída e código — sem `shell=True`.

    Lista de argumentos e não string: o caminho do pacote pode ter espaço, e
    concatenar num `sh -c` reproduziria o defeito das aspas aninhadas que o
    `extrair-pacote.sh` documenta.

    `tamanho_bytes` dimensiona a espera — ver `_espera_para`.
    """
    espera = _espera_para(tamanho_bytes)
    try:
        r = subprocess.run(
            comando,
            capture_output=True,
            text=True,
            timeout=espera,
            env=ambiente,
        )
    except FileNotFoundError as exc:
        raise ErroDeAcao(f"comando não encontrado: {comando[0]}") from exc
    except subprocess.TimeoutExpired as exc:
        # `timeout` na ponta do host **não** mata o processo remoto: matar o
        # `ssh` deixa o comando rodando no aparelho. Aqui o aviso diz isso.
        raise ErroDeAcao(
            f"o envio passou de {espera:.0f} s. O processo remoto pode continuar "
            "rodando no aparelho — espere um pouco e confira em "
            "`bash scripts/aparelho.sh` antes de repetir"
        ) from exc

    return {
        "ok": r.returncode == 0,
        "modo": modo,
        "codigo": r.returncode,
        "comando": comando,
        "saida": (r.stdout or "").strip(),
        "erro": (r.stderr or "").strip(),
    }
