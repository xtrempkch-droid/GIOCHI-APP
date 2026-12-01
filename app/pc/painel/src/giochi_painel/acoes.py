"""As operações do painel, sem HTTP.

Separado do servidor de propósito: o que precisa de teste é **o que acontece**
(classificar, empacotar, listar), não o roteamento. Assim os testes rodam sem
abrir socket, e o servidor fica pequeno o bastante para ser lido de uma vez.
"""

from __future__ import annotations

import json
import os
import subprocess
import urllib.request
from dataclasses import asdict
from pathlib import Path
from typing import Any

from giochi_forge.classify import GameRequirements, classify
from giochi_forge.package import PackageError, build_package, sign_package
from giochi_forge.profile import MANUAL_PROFILES
from giochi_store.catalogo import varrer
from giochi_store import destino as destino_mod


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


def pacotes(origem: str) -> dict[str, Any]:
    """Lista os `.giochi` de uma pasta, com o veredito de cada um."""
    pasta = Path(origem).expanduser()
    if not pasta.is_dir():
        raise ErroDeAcao(f"pasta não encontrada: {origem}")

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

        if not zipfile.is_zipfile(bruto):
            raise ErroDeAcao(
                "o upload do itch.io não é um .zip — este importador só converte zip"
            )

        extraido = temp / "app"
        extraido.mkdir()
        with zipfile.ZipFile(bruto) as z:
            z.extractall(extraido)
            # `extractall` **não** aplica o bit de execução do zip: o arquivo
            # sai 0644 e a heurística não acha o binário. É o mesmo defeito que
            # o zip do PortMaster tem (modo 600 sob umask 077) e que obriga
            # normalizar o modo ao instalar. Aqui o modo vem do próprio zip —
            # `external_attr >> 16` é o `st_mode` que o empacotador gravou.
            for info in z.infolist():
                modo = (info.external_attr >> 16) & 0o777
                if not modo or info.is_dir():
                    continue
                alvo = extraido / info.filename
                if alvo.is_file():
                    alvo.chmod(modo)

        raiz_app = _raiz_do_app(extraido)
        executavel = _achar_executavel(raiz_app)
        if executavel is None:
            raise ErroDeAcao(
                "não achei o executável do jogo. A raiz extraída tem: "
                + ", ".join(sorted(p.name for p in raiz_app.iterdir())[:12])
                + " — converta à mão e use o sideload"
            )

        # O `.giochi` exige `entrypoint` começando em `bin/` — a mesma regra
        # que o detector do aparelho aplica. Mover em vez de apontar para fora.
        bin_dir = raiz_app / "bin"
        bin_dir.mkdir(exist_ok=True)
        alvo_bin = bin_dir / executavel.name
        if executavel != alvo_bin:
            shutil.move(str(executavel), alvo_bin)
        alvo_bin.chmod(0o755)
        entrypoint = f"bin/{alvo_bin.name}"

        # A arquitetura vem do **arquivo**. `None` = não é ELF (script, por
        # exemplo): aí não há o que afirmar, e o campo fica em `any`.
        arq = _arquitetura_do_elf(alvo_bin)
        if arq is not None and arq != "aarch64":
            raise ErroDeAcao(
                f"o executável de «{titulo or slug}» é {arq}, e o console é aarch64: "
                "este cartão abriria e morreria. Se o jogo tem outro build, importe o "
                "upload certo (a arquitetura não vem declarada da API — confira a "
                "página do jogo no itch.io)"
            )

        slug = _slug(titulo or raiz_app.name)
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
        _capa_do_import(metadata["title"], raiz_app / "capa.png")

        (raiz_app / "metadata.json").write_text(
            json.dumps(metadata, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )

        pacote = destino / f"{slug}.giochi"
        try:
            resultado = build_package(raiz_app, pacote)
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
            "aviso": (
                ""
                if arq == "aarch64"
                else "entrypoint é script: a arquitetura do que ele executa não foi "
                "verificada — o pacote vai como aarch64 por destino"
            ),
        }
    finally:
        shutil.rmtree(temp, ignore_errors=True)


# `e_machine` do cabeçalho ELF, para as arquiteturas que importam aqui.
ELF_MQUINAS = {
    0x03: "x86",
    0x28: "arm32",
    0x3E: "x86_64",
    0xB7: "aarch64",
}


def _arquitetura_do_elf(caminho: Path) -> str | None:
    """A arquitetura de um ELF, lida dos bytes; `None` se não for ELF.

    Não é `file` nem `readelf`: a loja de PC tem de funcionar numa máquina limpa,
    e num Windows esses comandos não existem. O campo está no mesmo deslocamento
    nas duas classes (ELF32/ELF64) porque o cabeçalho é prefixado igual, e a
    ordem de bytes está em `e_ident[5]` — ler sempre little-endian acertaria hoje
    e erraria num alvo big-endian sem avisar.
    """
    try:
        with caminho.open("rb") as fh:
            cabecalho = fh.read(20)
    except OSError:
        return None
    if len(cabecalho) < 20 or cabecalho[:4] != b"\x7fELF":
        return None
    ordem = cabecalho[5]
    maquina = int.from_bytes(cabecalho[18:20], "little" if ordem == 1 else "big")
    return ELF_MQUINAS.get(maquina)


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


def _achar_executavel(raiz: Path) -> Path | None:
    """O binário do jogo: bit de execução primeiro, `.sh` na raiz depois.

    O zip do itch.io preserva o modo do arquivo; quando não preserva, um
    `launch.sh`/`start.sh` na raiz é a convenção mais comum. Não procura por
    nome de jogo: isso produziria um chute com cara de regra.
    """
    executaveis: list[Path] = []
    scripts: list[Path] = []
    for p in sorted(raiz.rglob("*")):
        if not p.is_file() or p.name == "metadata.json":
            continue
        if p.suffix.lower() in (".so", ".txt", ".json", ".png", ".jpg", ".dll"):
            continue
        if p.stat().st_mode & 0o111:
            executaveis.append(p)
        elif p.suffix.lower() == ".sh" and p.parent == raiz:
            scripts.append(p)

    if not executaveis:
        return None
    # Preferir a raiz: um `lib/helper` executável não é o ponto de entrada.
    na_raiz = [p for p in executaveis if p.parent == raiz]
    return (na_raiz or executaveis or scripts)[0]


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
    p = Path(caminho).expanduser()
    if p.suffix != ".giochi":
        raise ErroDeAcao(f"não é um pacote .giochi: {caminho}")
    if not p.is_file():
        raise ErroDeAcao(f"pacote não encontrado: {caminho} (resolvido para {p.resolve()})")
    return p


def enviar(pacote: str, modo: str = "ssh", host: str | None = None) -> dict[str, Any]:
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
    | `cartao` | copia para `<destino>/games` (o aparelho extrai no próximo boot) | só depois que o aparelho rodar o extrator |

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
        comando = ["bash", str(raiz / "scripts" / "aparelho.sh"), "instalar-pacote", str(arquivo)]
        ambiente = dict(os.environ)
        if host:
            ambiente["GIOCHI_DEVICE"] = host
        return _executar(comando, ambiente, modo="ssh")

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
            f"copiado para {games}; o aparelho extrai no próximo boot "
            "(instalar-do-cartao). Para instalar agora, use o modo ssh."
            if instala
            else f"o store não copiou: {falhas} falha(s)"
        ),
    }


def _executar(comando: list[str], ambiente: dict[str, str], modo: str) -> dict[str, Any]:
    """Roda um comando e devolve saída e código — sem `shell=True`.

    Lista de argumentos e não string: o caminho do pacote pode ter espaço, e
    concatenar num `sh -c` reproduziria o defeito das aspas aninhadas que o
    `extrair-pacote.sh` documenta.
    """
    try:
        r = subprocess.run(
            comando,
            capture_output=True,
            text=True,
            timeout=180,
            env=ambiente,
        )
    except FileNotFoundError as exc:
        raise ErroDeAcao(f"comando não encontrado: {comando[0]}") from exc
    except subprocess.TimeoutExpired as exc:
        # `timeout` na ponta do host **não** mata o processo remoto: matar o
        # `ssh` deixa o comando rodando no aparelho. Aqui o aviso diz isso.
        raise ErroDeAcao(
            "o envio passou de 180 s. O processo remoto pode continuar rodando no aparelho"
        ) from exc

    return {
        "ok": r.returncode == 0,
        "modo": modo,
        "codigo": r.returncode,
        "comando": comando,
        "saida": (r.stdout or "").strip(),
        "erro": (r.stderr or "").strip(),
    }
