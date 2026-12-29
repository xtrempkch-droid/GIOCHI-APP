"""Emuladores e cores de terceiro que a loja baixa para `/user`.

O Giochi System suporta RetroArch (`giochi-retro`), PPSSPP (`giochi-psp`) e
cores libretro (`giochi-ds`, `giochi-dc`, `giochi-scummvm`, `giochi-ps2`,
`giochi-3ds` e o Core Downloader). Todos sao de terceiros e carregam GPL (ou
licenca equivalente): nao entram na imagem assinada, vivem em `/user` — que
e' particao de dados e sobrevive a regravar o cartao.

## O que este modulo faz, e o que ele nao faz

- **faz** ler o `emuladores.json` (dentro do pacote, viaja no `.pyz`), validar
  cada item, baixar conferindo **tamanho e sha256**, e extrair no layout que o
  aparelho espera (`/user/retroarch`, `/user/ppsspp`, `/user/retroarch/cores`);
- **nao faz** o papel das ferramentas do sistema: no aparelho quem instala o
  runtime e' `giochi-retro --instalar` / `giochi-psp --instalar`, que tambem
  escrevem o mapa do controle; no PC o pacote cru e' so' baixado e conferido
  (`--destino`), e quem o entrega e' o `aparelho.sh emulador`.

## Por que hash fixo em todos os itens

Os cores do buildbot mudam toda noite. Para a loja poder prometer "o que eu
baixei e' o que declarei", os itens daqui sao snapshots publicados numa release
com sha256 e tamanho fixos. O Core Downloader do proprio RetroArch continua
sendo o caminho para quem quer a versao da noite; a loja entrega o pacote
conferido.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import shutil
import tarfile
import tempfile
import urllib.error
import urllib.request
import zipfile
from pathlib import Path

SCHEMA = "1.0"

FORMATOS = ("tar", "zip")
# Ferramentas do aparelho que sabem instalar um pacote com `--instalar <tar.gz>`.
# Cores nao passam por elas: sao extraidos direto em /user/retroarch/cores.
INSTALADORES = ("", "giochi-retro", "giochi-psp", "giochi-j2me")
FERRAMENTAS = (
    "giochi-retro",
    "giochi-psp",
    "giochi-ds",
    "giochi-dc",
    "giochi-scummvm",
    "giochi-ps2",
    "giochi-3ds",
    "giochi-j2me",
)

CAMPOS = (
    "id",
    "titulo",
    "versao",
    "developer",
    "licenca",
    "licenca_url",
    "descricao",
    "url",
    "sha256",
    "tamanho_bytes",
    "arquivo",
    "formato",
    "extrair_em",
    "instalador",
    "depois",
    "marcador",
    "status",
    "depende",
    "aviso",
)

_SLUG = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
_SHA256 = re.compile(r"^[0-9a-f]{64}$")
_ARQUIVO = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._+-]*$")
_COMANDO = re.compile(r"^[A-Za-z0-9_./:=+-]+(?: [A-Za-z0-9_./:=+-]+)*$")


class EmuladorError(ValueError):
    """O catalogo, o download ou a extracao nao servem — com o motivo."""


def _texto(item: dict, campo: str) -> str:
    valor = item.get(campo)
    if not isinstance(valor, str) or not valor.strip():
        raise EmuladorError(f"'{campo}' ausente ou vazio")
    return valor.strip()


def _caminho_relativo(item: dict, campo: str, *, vazio_ok: bool = False) -> str:
    valor = item.get(campo)
    if not isinstance(valor, str):
        raise EmuladorError(f"'{campo}' tem de ser texto")
    valor = valor.strip()
    if not valor:
        if vazio_ok:
            return ""
        raise EmuladorError(f"'{campo}' ausente ou vazio")
    if valor.startswith("/") or "\\" in valor:
        raise EmuladorError(f"'{campo}' tem de ser relativo (sem '/' inicial): {valor}")
    partes = valor.split("/")
    if any(p in ("", ".", "..") for p in partes):
        raise EmuladorError(f"'{campo}' nao pode ter vazio, '.' ou '..': {valor}")
    return valor


def _comando_seguro(item: dict, campo: str, valor: object, *, vazio_ok: bool) -> str:
    if not isinstance(valor, str):
        raise EmuladorError(f"'{campo}' tem de ser texto")
    valor = valor.strip()
    if not valor:
        if vazio_ok:
            return ""
        raise EmuladorError(f"'{campo}' ausente ou vazio")
    if not _COMANDO.match(valor):
        raise EmuladorError(
            f"'{campo}' tem caractere fora de [A-Za-z0-9_./:=+- ]: {valor}")
    ferramenta = valor.split(" ", 1)[0]
    if ferramenta not in FERRAMENTAS:
        raise EmuladorError(
            f"'{campo}' chama '{ferramenta}', fora de {'|'.join(FERRAMENTAS)}: {valor}")
    return valor


def validar_item(item: dict) -> dict:
    """Valida um item e devolve a forma canonica que vai para o catalogo."""
    if not isinstance(item, dict):
        raise EmuladorError("item nao e' um objeto")

    desconhecidos = sorted(set(item) - set(CAMPOS))
    if desconhecidos:
        raise EmuladorError(
            f"campo(s) desconhecido(s): {', '.join(desconhecidos)} "
            f"(validos: {', '.join(CAMPOS)})")
    faltando = [c for c in CAMPOS if c not in item]
    if faltando:
        raise EmuladorError(f"campo(s) ausente(s): {', '.join(faltando)}")

    ident = _texto(item, "id")
    if not _SLUG.match(ident):
        raise EmuladorError(f"id '{ident}' nao e' kebab-case ASCII")

    url = _texto(item, "url")
    if not url.startswith("https://"):
        raise EmuladorError(f"url tem de ser https://: {url}")

    licenca_url = _texto(item, "licenca_url")
    if not licenca_url.startswith("https://"):
        raise EmuladorError(f"licenca_url tem de ser https://: {licenca_url}")

    digest = _texto(item, "sha256").lower()
    if not _SHA256.match(digest):
        raise EmuladorError(f"sha256 '{digest}' nao e' 64 caracteres hexadecimais")

    tamanho = item.get("tamanho_bytes")
    if not isinstance(tamanho, int) or isinstance(tamanho, bool) or tamanho <= 0:
        raise EmuladorError(f"tamanho_bytes '{tamanho}' tem de ser inteiro > 0")

    arquivo = _texto(item, "arquivo")
    if not _ARQUIVO.match(arquivo):
        raise EmuladorError(f"arquivo '{arquivo}' tem de ser so' o nome, sem caminho")

    formato = _texto(item, "formato")
    if formato not in FORMATOS:
        raise EmuladorError(f"formato '{formato}' fora de {'|'.join(FORMATOS)}")
    if formato == "tar" and not re.search(r"\.(tar\.gz|tgz|tar)$", arquivo):
        raise EmuladorError(f"formato tar com arquivo que nao e' .tar/.tar.gz: {arquivo}")
    if formato == "zip" and not arquivo.endswith(".zip"):
        raise EmuladorError(f"formato zip com arquivo que nao e' .zip: {arquivo}")

    extrair_em = _caminho_relativo(item, "extrair_em", vazio_ok=True)

    instalador = _texto(item, "instalador") if item.get("instalador") else ""
    if instalador not in INSTALADORES:
        raise EmuladorError(
            f"instalador '{instalador}' fora de {'|'.join(INSTALADORES)}")
    if instalador and formato != "tar":
        raise EmuladorError(
            f"instalador '{instalador}' espera formato tar (o --instalar recebe tar.gz)")

    depois = item.get("depois")
    if not isinstance(depois, list):
        raise EmuladorError("'depois' tem de ser uma lista")
    depois_ok = [
        _comando_seguro(item, "depois", cmd, vazio_ok=False) for cmd in depois
    ]

    marcador = _caminho_relativo(item, "marcador")
    status = _comando_seguro(item, "status", item.get("status"), vazio_ok=True)

    depende = item.get("depende")
    if not isinstance(depende, list):
        raise EmuladorError("'depende' tem de ser uma lista")
    depende_ok = []
    for d in depende:
        if not isinstance(d, str) or not _SLUG.match(d):
            raise EmuladorError(f"depende de '{d}', que nao e' id kebab-case")
        if d in depende_ok:
            raise EmuladorError(f"depende de '{d}' repetido")
        depende_ok.append(d)

    return {
        "id": ident,
        "titulo": _texto(item, "titulo"),
        "versao": _texto(item, "versao"),
        "developer": _texto(item, "developer"),
        "licenca": _texto(item, "licenca"),
        "licenca_url": licenca_url,
        "descricao": _texto(item, "descricao"),
        "url": url,
        "sha256": digest,
        "tamanho_bytes": tamanho,
        "arquivo": arquivo,
        "formato": formato,
        "extrair_em": extrair_em,
        "instalador": instalador,
        "depois": depois_ok,
        "marcador": marcador,
        "status": status,
        "depende": depende_ok,
        "aviso": _texto(item, "aviso"),
    }


def _validar_dependencias(itens: list[dict]) -> None:
    por_id = {i["id"]: i for i in itens}
    for item in itens:
        for dep in item["depende"]:
            if dep == item["id"]:
                raise EmuladorError(f"'{item['id']}' depende de si mesmo")
            if dep not in por_id:
                raise EmuladorError(
                    f"'{item['id']}' depende de '{dep}', que nao esta' no catalogo")

    # Ciclo: um DFS com estado (0 = novo, 1 = visitando, 2 = fechado). Ciclo
    # no catalogo nao quebra o download de um item folha, mas quebra a ordem de
    # instalacao e o dia em que alguem pedir "instale tudo".
    estado: dict[str, int] = {}

    def visitar(ident: str) -> None:
        atual = estado.get(ident, 0)
        if atual == 1:
            raise EmuladorError(f"dependencia circular em '{ident}'")
        if atual == 2:
            return
        estado[ident] = 1
        for dep in por_id[ident]["depende"]:
            visitar(dep)
        estado[ident] = 2

    for item in itens:
        visitar(item["id"])


def _ler_texto(texto: str, nome: str) -> list[dict]:
    try:
        doc = json.loads(texto)
    except json.JSONDecodeError as exc:
        raise EmuladorError(f"{nome}: ilegivel ({exc})") from exc

    if not isinstance(doc, dict):
        raise EmuladorError(f"{nome}: o topo tem de ser um objeto")
    if doc.get("schema_version") != SCHEMA:
        raise EmuladorError(
            f"{nome}: schema_version '{doc.get('schema_version')}' "
            f"nao e' '{SCHEMA}'")
    itens = doc.get("itens")
    if not isinstance(itens, list) or not itens:
        raise EmuladorError(f"{nome}: 'itens' tem de ser uma lista nao vazia")

    validados = []
    vistos = set()
    for indice, item in enumerate(itens):
        try:
            pronto = validar_item(item)
        except EmuladorError as exc:
            ident = item.get("id") if isinstance(item, dict) else indice
            raise EmuladorError(f"{nome}: item '{ident}': {exc}") from exc
        if pronto["id"] in vistos:
            raise EmuladorError(f"{nome}: id '{pronto['id']}' repetido")
        vistos.add(pronto["id"])
        validados.append(pronto)

    _validar_dependencias(validados)
    # Ordem estavel por id — o catalogo nao pode depender da ordem do arquivo.
    return sorted(validados, key=lambda i: i["id"])


def ler(caminho: Path) -> list[dict]:
    """Le e valida um `emuladores.json` explicito."""
    caminho = Path(caminho)
    try:
        texto = caminho.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as exc:
        raise EmuladorError(f"{caminho.name}: ilegivel ({exc})") from exc
    return _ler_texto(texto, caminho.name)


def ler_padrao() -> list[dict]:
    """O catalogo que viaja dentro do pacote (`giochi_store/emuladores.json`)."""
    try:
        from importlib import resources

        # Nome literal, nao `__package__`: no `.pyz` do Python 3.9 o
        # `zipimport` legado nao preenche `__package__` (o mesmo defeito que o
        # painel teve ao servir os estaticos).
        texto = resources.files("giochi_store").joinpath("emuladores.json").read_text(
            encoding="utf-8")
        return _ler_texto(texto, "emuladores.json")
    except EmuladorError:
        raise
    except Exception:
        return ler(Path(__file__).with_name("emuladores.json"))


def resolver(itens: list[dict], ident: str) -> dict:
    for item in itens:
        if item["id"] == ident:
            return item
    validos = ", ".join(i["id"] for i in itens)
    raise EmuladorError(f"'{ident}' nao esta' no catalogo (validos: {validos})")


def dependencias_faltando(itens: list[dict], item: dict,
                          instalados: set[str]) -> list[str]:
    """Ids dos quais `item` depende e que ainda nao estao instalados."""
    conhecidos = {i["id"] for i in itens}
    return [d for d in item["depende"] if d in conhecidos and d not in instalados]


def instalado_em(ponto: Path, item: dict) -> bool:
    """O marcador do item existe sob `ponto` (a raiz de `/user`)."""
    return (Path(ponto) / item["marcador"]).is_file()


def _sha256_de(caminho: Path) -> str:
    digest = hashlib.sha256()
    with caminho.open("rb") as arq:
        for bloco in iter(lambda: arq.read(1 << 20), b""):
            digest.update(bloco)
    return digest.hexdigest()


def _conferir(item: dict, caminho: Path) -> tuple[int, str]:
    tamanho = caminho.stat().st_size
    if tamanho != item["tamanho_bytes"]:
        raise EmuladorError(
            f"tamanho nao confere para {item['arquivo']}: tem {tamanho} bytes, "
            f"o catalogo diz {item['tamanho_bytes']} — o arquivo publicado mudou "
            "ou o download foi truncado")
    digest = _sha256_de(caminho)
    if digest != item["sha256"]:
        raise EmuladorError(
            f"sha256 nao confere para {item['arquivo']}: tem {digest[:16]}…, "
            f"o catalogo diz {item['sha256'][:16]}… — nao instalo")
    return tamanho, digest


def _escrever_sha256(final: Path, item: dict) -> None:
    # O formato do `sha256sum`: dois espacos, nome do arquivo, quebra final.
    # E' o que `giochi-retro --instalar` e `giochi-psp --instalar` leem.
    (final.parent / f"{final.name}.sha256").write_text(
        f"{item['sha256']}  {final.name}\n", encoding="utf-8")


def baixar(item: dict, diretorio: Path, *, arquivo: Path | str | None = None,
           timeout: float = 300.0, progresso=None) -> dict:
    """Deixa `item['arquivo']` em `diretorio`, conferindo tamanho e sha256.

    `arquivo` (opcional) e' um arquivo local no lugar da URL: serve ao `--arquivo`
    e ao caso de o repositorio irmao ter o tarball recem-construido. Ele passa
    pela **mesma** conferencia — um arquivo local diferente do declarado nao
    entra pela porta de trás.

    O download vai para um temporario **dentro** de `diretorio` (mesmo sistema
    de arquivos) e e' substituido no fim: arquivo pela metade com o nome certo
    e' pior que arquivo ausente.
    """
    diretorio = Path(diretorio)
    diretorio.mkdir(parents=True, exist_ok=True)
    final = diretorio / item["arquivo"]

    if final.is_file():
        try:
            tamanho, digest = _conferir(item, final)
        except EmuladorError:
            pass  # cache velho/errado: baixa de novo por cima
        else:
            _escrever_sha256(final, item)
            return {
                "id": item["id"],
                "titulo": item["titulo"],
                "arquivo": item["arquivo"],
                "caminho": str(final),
                "bytes": tamanho,
                "sha256": digest,
                "reutilizado": True,
            }

    temporario = Path(tempfile.mkdtemp(prefix=".emulador-", dir=str(diretorio)))
    bruto = temporario / "artefato.bin"
    try:
        if arquivo is not None:
            origem = Path(arquivo)
            if not origem.is_file():
                raise EmuladorError(f"arquivo local nao existe: {origem}")
            try:
                shutil.copyfile(origem, bruto)
            except OSError as exc:
                raise EmuladorError(f"nao consegui copiar '{origem}': {exc}") from exc
        else:
            pedido = urllib.request.Request(
                item["url"], headers={"User-Agent": "giochi-store/1.0"})
            try:
                with urllib.request.urlopen(pedido, timeout=timeout) as resposta, \
                        bruto.open("wb") as saida:
                    total = 0
                    for bloco in iter(lambda: resposta.read(1 << 20), b""):
                        saida.write(bloco)
                        total += len(bloco)
                        if progresso is not None:
                            progresso(total, item["tamanho_bytes"])
            except (urllib.error.URLError, TimeoutError, OSError) as exc:
                raise EmuladorError(f"download falhou ({item['url']}): {exc}") from exc

        tamanho, digest = _conferir(item, bruto)
        bruto.replace(final)
    finally:
        shutil.rmtree(temporario, ignore_errors=True)

    _escrever_sha256(final, item)
    return {
        "id": item["id"],
        "titulo": item["titulo"],
        "arquivo": item["arquivo"],
        "caminho": str(final),
        "bytes": tamanho,
        "sha256": digest,
        "reutilizado": False,
    }


def _eh_elf_aarch64(caminho: Path) -> bool:
    try:
        with caminho.open("rb") as arq:
            cabecalho = arq.read(20)
    except OSError:
        return False
    # e_ident: 7f 45 4c 46; EI_CLASS no byte 4 (02 = 64 bits); e_machine em
    # 18..20 (b7 00 = AARCH64 little-endian). O mesmo teste do giochi-psp.
    return (
        len(cabecalho) >= 20
        and cabecalho[:4] == b"\x7fELF"
        and cabecalho[4] == 2
        and cabecalho[18:20] == b"\xb7\x00"
    )


def _membros_do_tar(item: dict, tar: tarfile.TarFile) -> list[tuple[tarfile.TarInfo, str]]:
    """Valida **todos** os membros antes de escrever qualquer byte em `/user`.

    O pacote vai para a raiz de `/user` (que tem `apps/`, `games/`, `ports/`):
    um membro com `..` ou com topo fora do diretorio do proprio item poderia
    sobrescrever outra coisa. O topo permitido sai do `marcador`
    (`retroarch/...` ou `ppsspp/...`); `LEIA-ME.txt` na raiz e' o unico extra
    que os pacotes trazem.

    A validacao e' em duas passadas de proposito: recusar no meio da extracao
    deixaria metade do emulador em /user.
    """
    topo_esperado = item["marcador"].split("/", 1)[0]
    membros = []
    for membro in tar.getmembers():
        nome = membro.name
        if nome.startswith("./"):
            nome = nome[2:]
        if not nome or nome == ".":
            continue
        if nome.startswith("/") or "\\" in nome:
            raise EmuladorError(f"{item['arquivo']}: membro com caminho absoluto: {nome}")
        partes = nome.split("/")
        if any(p in ("", ".", "..") for p in partes):
            raise EmuladorError(f"{item['arquivo']}: membro com caminho suspeito: {nome}")
        if partes[0] not in (topo_esperado, "LEIA-ME.txt"):
            raise EmuladorError(
                f"{item['arquivo']}: membro fora de '{topo_esperado}/': {nome}")
        if membro.isdir() or membro.isfile():
            membros.append((membro, nome))
        else:
            # Link, dispositivo, FIFO: nenhum pacote de emulador precisa disso,
            # e extrair link relativo e' o caminho classico de escapar do
            # destino.
            raise EmuladorError(
                f"{item['arquivo']}: membro que nao e' arquivo nem pasta: {nome}")
    return membros


def _extrair_tar(item: dict, origem: Path, destino: Path) -> int:
    arquivos = 0
    with tarfile.open(origem, "r:*") as tar:
        for membro, nome in _membros_do_tar(item, tar):
            alvo = destino / nome
            if membro.isdir():
                alvo.mkdir(parents=True, exist_ok=True)
                continue
            alvo.parent.mkdir(parents=True, exist_ok=True)
            extraido = tar.extractfile(membro)
            if extraido is None:
                raise EmuladorError(f"{item['arquivo']}: nao consegui ler {nome}")
            with extraido, alvo.open("wb") as saida:
                shutil.copyfileobj(extraido, saida)
            # Preserva o bit de execucao (o binario do RetroArch/PPSSPP e' 755)
            # sem herdar setuid/setgid do pacote.
            os.chmod(alvo, membro.mode & 0o777)
            arquivos += 1
    return arquivos


def _membros_do_zip(item: dict, z: zipfile.ZipFile) -> list[tuple[zipfile.ZipInfo, str]]:
    membros = []
    for info in z.infolist():
        if info.is_dir():
            continue
        nome = info.filename
        if nome.startswith("/") or "\\" in nome:
            raise EmuladorError(f"{item['arquivo']}: membro com caminho absoluto: {nome}")
        partes = nome.split("/")
        if any(p in ("", ".", "..") for p in partes):
            raise EmuladorError(f"{item['arquivo']}: membro com caminho suspeito: {nome}")
        membros.append((info, nome))
    return membros


def _extrair_zip(item: dict, origem: Path, destino: Path) -> int:
    arquivos = 0
    with zipfile.ZipFile(origem) as z:
        for info, nome in _membros_do_zip(item, z):
            alvo = destino / nome
            alvo.parent.mkdir(parents=True, exist_ok=True)
            with z.open(info) as entrada, alvo.open("wb") as saida:
                shutil.copyfileobj(entrada, saida)
            os.chmod(alvo, 0o644)
            arquivos += 1
    return arquivos


def extrair(item: dict, arquivo: Path | str, ponto: Path | str) -> dict:
    """Extrai o pacote sob `ponto` (a raiz de `/user`) e confere o marcador.

    - `tar` de runtime/core: extrai em `ponto` (o pacote traz `retroarch/` ou
      `ppsspp/` no topo);
    - `zip` de core: extrai em `ponto / extrair_em` (`retroarch/cores`), que e'
      o `libretro_directory` do cfg do RetroArch.
    """
    arquivo = Path(arquivo)
    ponto = Path(ponto)
    if not ponto.is_dir():
        raise EmuladorError(f"'{ponto}' nao e' um diretorio")
    destino = ponto / item["extrair_em"] if item["extrair_em"] else ponto
    destino.mkdir(parents=True, exist_ok=True)

    try:
        if item["formato"] == "tar":
            arquivos = _extrair_tar(item, arquivo, destino)
        else:
            arquivos = _extrair_zip(item, arquivo, destino)
    except (tarfile.TarError, zipfile.BadZipFile, OSError) as exc:
        raise EmuladorError(f"{item['arquivo']}: extracao falhou ({exc})") from exc

    marcador = ponto / item["marcador"]
    if not marcador.is_file():
        raise EmuladorError(
            f"{item['arquivo']}: extraiu {arquivos} arquivo(s), mas o marcador "
            f"'{item['marcador']}' nao apareceu — o pacote nao e' o que o "
            "catalogo declara")
    if not _eh_elf_aarch64(marcador):
        raise EmuladorError(
            f"{marcador}: o marcador nao e' ELF64 aarch64 — o pacote e' de outra "
            "arquitetura ou nao e' binario")
    return {
        "id": item["id"],
        "arquivos": arquivos,
        "extraido_em": str(destino),
        "marcador": str(marcador),
    }


__all__ = [
    "CAMPOS",
    "FERRAMENTAS",
    "FORMATOS",
    "INSTALADORES",
    "SCHEMA",
    "EmuladorError",
    "baixar",
    "dependencias_faltando",
    "extrair",
    "instalado_em",
    "ler",
    "ler_padrao",
    "resolver",
    "validar_item",
]
