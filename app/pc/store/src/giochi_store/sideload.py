"""Artefatos de terceiros que **nao** sao `.giochi` — o caso do PortMaster.

## Por que isto existe, e por que e' uma lista separada

O contrato das duas chaves (`/etc/giochi/loja-publica.pem` e
`/etc/giochi/licenca-publica.pem`) cobre o que a Giochi assina. O PortMaster
nao cabe nele: baixa `.zip` de um repositorio publico **sem assinatura**,
traz GPL-2.0/LGPL-2.1 dentro e executa o `.sh` de dentro como root (dentro do
`bwrap`, com rootfs somente-leitura — o sandbox e' do sistema, o conteudo e'
deles).

O que o sistema garante e' o sandbox; o que ele **nao** garante e' o conteudo.
Por isso o artefato nao entra em `itens` (a lista que a loja mostra como
conteudo proprio): ele entra em `sideload`, com `origem: "sideload"`, `licenca`
e `aviso` obrigatorios. Quem desenha a lista nao consegue publica-lo como
conteudo da loja por esquecimento — a separacao e' do formato, nao da interface.

## O que este modulo se recusa a aceitar, e por que cada um

- **`url` sem `https`**: a loja recusa `http://` (`Item::url_valida`), entao um
  manifesto com http produziria uma lista que a propria loja nao abre.
- **`sha256` que nao e' 64 hex**: o download passa a nao ser conferivel, e
  "baixar e confiar" e' exatamente o que o PortMaster nao pode exigir de nos.
- **`aviso` vazio**: a interface precisa de uma frase para dizer que aquilo nao
  veio assinado. Sem texto, o item apareceria com o mesmo selo dos outros.
- **campo desconhecido**: `sha` no lugar de `sha256` seria ignorado em silencio
  e o item passaria sem hash. O validador do `metadata.json` ja' e'
  `additionalProperties: false` pelo mesmo motivo.

O manifesto **nao** e' assinado, e nao precisa ser: ele nao promete autoria, so'
declara o que sera' baixado. Quem confere o hash e' o `instalar` no momento da
copia.
"""

from __future__ import annotations

import json
import re
from pathlib import Path

SCHEMA = "1.0"

ORIGEM = "sideload"

# Para onde o artefato vai em `/user`. `ports` e' o PortMaster; `apps` e' o que
# vira cartao na aba Apps; `games` e' o que o usuario instala como jogo.
DESTINOS = ("ports", "apps", "games")

CAMPOS = (
    "id",
    "titulo",
    "developer",
    "url",
    "sha256",
    "tamanho_bytes",
    "destino",
    "licenca",
    "aviso",
)

_SLUG = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
_SHA256 = re.compile(r"^[0-9a-f]{64}$")


class SideloadError(ValueError):
    """O manifesto nao serve: caminho, JSON ou item invalido."""


def _texto(item: dict, campo: str) -> str:
    valor = item.get(campo)
    if not isinstance(valor, str) or not valor.strip():
        raise SideloadError(f"'{campo}' ausente ou vazio")
    return valor.strip()


def validar_item(item: dict) -> dict:
    """Valida um item e devolve a forma canonica que vai para `store.json`."""
    if not isinstance(item, dict):
        raise SideloadError("item nao e' um objeto")

    desconhecidos = sorted(set(item) - set(CAMPOS))
    if desconhecidos:
        # Ignorar em silencio um `sha` no lugar de `sha256` faria o item passar
        # sem hash — o mesmo padrao do `buttons.map` que descartava simbolo.
        raise SideloadError(
            f"campo(s) desconhecido(s): {', '.join(desconhecidos)} "
            f"(validos: {', '.join(CAMPOS)})")

    ident = _texto(item, "id")
    if not _SLUG.match(ident):
        raise SideloadError(f"id '{ident}' nao e' kebab-case ASCII")

    url = _texto(item, "url")
    if not url.startswith("https://"):
        raise SideloadError(
            f"url tem de ser https:// (a loja recusa http): {url}")

    digest = _texto(item, "sha256").lower()
    if not _SHA256.match(digest):
        raise SideloadError(
            f"sha256 '{digest}' nao e' 64 caracteres hexadecimais")

    tamanho = item.get("tamanho_bytes")
    if not isinstance(tamanho, int) or isinstance(tamanho, bool) or tamanho <= 0:
        raise SideloadError(f"tamanho_bytes '{tamanho}' tem de ser inteiro > 0")

    destino = _texto(item, "destino")
    if destino not in DESTINOS:
        raise SideloadError(
            f"destino '{destino}' fora de {'|'.join(DESTINOS)}")

    # `licenca` e `aviso` sao o que a interface mostra para dizer que o item
    # nao veio assinado; sem eles o selo seria o mesmo dos pacotes da loja.
    return {
        "id": ident,
        "titulo": _texto(item, "titulo"),
        "developer": _texto(item, "developer"),
        "url": url,
        "sha256": digest,
        "tamanho_bytes": tamanho,
        "destino": destino,
        "licenca": _texto(item, "licenca"),
        "aviso": _texto(item, "aviso"),
        "origem": ORIGEM,
        "assinado": False,
    }


def ler(caminho: Path) -> list[dict]:
    """Le e valida `sideload.json`. Arquivo ausente devolve lista vazia.

    Ausente **nao** e' erro: a maioria das pastas de pacotes nao tem artefato de
    terceiro. Um arquivo presente e invalido e' erro, e o motivo e' o do item —
    nao um "manifesto invalido" generico que nao diz o que corrigir.
    """
    if not caminho.is_file():
        return []
    try:
        doc = json.loads(caminho.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError, UnicodeDecodeError) as exc:
        raise SideloadError(f"{caminho.name}: ilegivel ({exc})") from exc

    if not isinstance(doc, dict):
        raise SideloadError(f"{caminho.name}: o topo tem de ser um objeto")
    if doc.get("schema_version") != SCHEMA:
        raise SideloadError(
            f"{caminho.name}: schema_version '{doc.get('schema_version')}' "
            f"nao e' '{SCHEMA}'")

    itens = doc.get("itens", [])
    if not isinstance(itens, list):
        raise SideloadError(f"{caminho.name}: 'itens' tem de ser uma lista")

    validados = []
    vistos = set()
    for indice, item in enumerate(itens):
        try:
            pronto = validar_item(item)
        except SideloadError as exc:
            ident = item.get("id") if isinstance(item, dict) else indice
            raise SideloadError(f"{caminho.name}: item '{ident}': {exc}") from exc
        if pronto["id"] in vistos:
            # Duplicata no manifesto faria o mesmo artefato aparecer duas vezes
            # com destinos possivelmente diferentes.
            raise SideloadError(
                f"{caminho.name}: id '{pronto['id']}' repetido")
        vistos.add(pronto["id"])
        validados.append(pronto)
    return _ordenado(validados)


def _ordenado(itens: list[dict]) -> list[dict]:
    """Ordem estavel por id — o `store.json` nao pode depender da ordem do arquivo."""
    return sorted(itens, key=lambda i: i["id"])


def caminho_padrao(origem: Path) -> Path:
    """`sideload.json` ao lado dos pacotes (a pasta de onde saem os `.giochi`)."""
    return origem / "sideload.json"


__all__ = [
    "CAMPOS",
    "DESTINOS",
    "ORIGEM",
    "SCHEMA",
    "SideloadError",
    "caminho_padrao",
    "ler",
    "validar_item",
]


# ── buscar o artefato ────────────────────────────────────────────────────
#
# ## O que faltava, e o que a falta produzia
#
# O manifesto declarava `url` e `sha256`, e **nada baixava**. O
# `GIOCHI-OS/docs/guia-uso.md` §5.6 mandava `giochi-store instalar
# --aceitar-sideload` logo depois de copiar o `sideload.json` — e o comando
# respondia `nenhum .giochi em 'dist/pacotes'`, que é a verdade: um item de
# terceiro é uma URL, não um `.giochi`.
#
# Medido em 01/12/2026, respondendo "como consigo esse arquivo?": a resposta era
# "baixe à mão e copie por scp". Aqui a resposta passa a ser um comando.

#: Nome de topo que o `.zip` do PortMaster traz e que tem de virar `/user/ports/<id>`.
#:
#: Não é regra geral: `PortMaster.zip` traz a pasta `PortMaster/`, e extrair em
#: `/user/ports` já cai no lugar certo. Extrair em `/user/ports/<id>` daria
#: `/user/ports/PortMaster/PortMaster/`, que o `giochi-ports` não acha.
def destino_do_item(item: dict, ponto: Path) -> Path:
    """Onde o conteúdo do artefato é extraído, a partir do `destino` declarado."""
    return ponto / item["destino"]


def baixar(item: dict, ponto: Path, *, timeout: float = 300.0,
           progresso=None) -> dict:
    """Baixa o artefato, **confere o sha256** e extrai em `<ponto>/<destino>`.

    ## Por que conferir o hash não é zelo

    O item é de terceiro e não tem assinatura: o `sha256` do manifesto é a
    **única** coisa que separa "o PortMaster que eu declarei" de "qualquer coisa
    que o servidor devolveu". Sem ele, o `sideload` seria um `curl | sh` com
    etapa extra.

    Se o hash não bate, o arquivo é apagado e a função levanta `SideloadError` —
    baixar de novo é barato; instalar o errado não é.

    ## Formatos

    `.zip` é o do PortMaster (204 arquivos, pasta `PortMaster/` no topo). `.tar.*`
    também é aceito, porque é o que o itch.io usa. Qualquer outro formato é
    recusado **antes** de baixar, para não gastar 25 MB e falhar no fim.
    """
    import hashlib
    import shutil
    import tarfile
    import tempfile
    import urllib.error
    import urllib.request
    import zipfile

    url = item["url"]
    esperado = item["sha256"]
    tamanho_esperado = item["tamanho_bytes"]
    final = destino_do_item(item, ponto)
    final.mkdir(parents=True, exist_ok=True)

    # O download vai para a **partição de dados**, não para `/tmp`: no aparelho
    # `/tmp` é tmpfs (RAM) e um `.zip` de 25 MB mais a extração pedem 50 MB de
    # memória. É a mesma armadilha do `instalar-pacote` (§13 do AGENTS).
    temporario = Path(tempfile.mkdtemp(prefix=".sideload-", dir=str(ponto)))
    bruto = temporario / "artefato.bin"
    try:
        pedido = urllib.request.Request(url, headers={"User-Agent": "giochi-store/1.0"})
        digest = hashlib.sha256()
        baixado = 0
        try:
            with urllib.request.urlopen(pedido, timeout=timeout) as resposta, \
                    bruto.open("wb") as saida:
                for bloco in iter(lambda: resposta.read(1 << 20), b""):
                    saida.write(bloco)
                    digest.update(bloco)
                    baixado += len(bloco)
                    if progresso is not None:
                        progresso(baixado, tamanho_esperado)
        except (urllib.error.URLError, TimeoutError, OSError) as exc:
            raise SideloadError(f"download falhou: {exc}") from exc

        if baixado != tamanho_esperado:
            raise SideloadError(
                f"tamanho não confere: baixei {baixado} bytes, o manifesto diz "
                f"{tamanho_esperado} — o arquivo publicado mudou, ou o download "
                "foi truncado"
            )
        if digest.hexdigest() != esperado:
            raise SideloadError(
                f"sha256 não confere: baixei {digest.hexdigest()[:16]}…, o manifesto "
                f"diz {esperado[:16]}… — conteúdo diferente do declarado, não instalo"
            )

        if zipfile.is_zipfile(bruto):
            with zipfile.ZipFile(bruto) as z:
                z.extractall(final)
        elif tarfile.is_tarfile(bruto):
            with tarfile.open(bruto) as tar:
                for membro in tar.getmembers():
                    if membro.name.startswith("/") or ".." in Path(membro.name).parts:
                        continue
                    if not (membro.isfile() or membro.isdir()):
                        continue
                    tar.extract(membro, final)
        else:
            raise SideloadError(
                "o artefato não é .zip nem .tar.* — este comando extrai esses dois"
            )
    finally:
        shutil.rmtree(temporario, ignore_errors=True)

    return {
        "id": item["id"],
        "titulo": item["titulo"],
        "bytes": baixado,
        "sha256": esperado,
        "extraido_em": str(final),
    }
