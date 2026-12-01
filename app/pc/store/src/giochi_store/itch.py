"""itch.io como **fonte**: a biblioteca do usuário, filtrada para ARM64.

## O que este módulo é, e o que ele não é

**É** um leitor da biblioteca de quem já comprou no itch.io. O dinheiro nunca
passa por nós: a conta é do usuário, a compra aconteceu lá, e a API key dele é
a credencial. O que o Giochi oferece é o que falta ao itch.io num portátil:
**um `.giochi` verificado e instalado em `/user`**.

**Não é** verificação de posse por aparelho. A API do itch.io responde "esta
*conta* possui", não "este *aparelho* possui" — quem copiar a chave leva a
biblioteca. Isso está registrado em `app/pc/loja/crates/core/src/provedor.rs`,
que já implementa a mesma consulta; este módulo é o lado Python do mesmo
contrato, para o painel.

## Por que só `aarch64`

O console não emula (ADR-13). Um jogo com build `linux` x86-64 baixaria 500 MB
e não abriria. Filtrar aqui é a diferença entre "importei e funciona" e
"importei e não abre" — e o segundo caso o usuário descobre no aparelho.

## Sem dependência de terceiro

`urllib.request` da stdlib, como o resto dos apps de PC. Um `requests` no
`PYTHONPATH` do usuário viraria um pré-requisito de instalação que a loja não
tem como garantir — e o `.pyz` não leva dependência externa.

## O que este módulo **não** faz

Não baixa nem empacota: `baixar()` devolve o endereço assinado que o itch.io
entrega em `/uploads/{id}/download`. Converter o `.zip` em `.giochi` é
`importar.py`, e a separação existe para o filtro ser testável sem baixar 500 MB.
"""

from __future__ import annotations

import json
import urllib.error
import urllib.parse
import urllib.request
from dataclasses import dataclass, field
from typing import Any

BASE_PADRAO = "https://api.itch.io"
# A API do itch.io pagina em 50; pedimos 50 e insistimos no `page`, como a
# documentação deles descreve. Um limite menor deixaria jogos de fora em
# silêncio, que é pior que uma lista longa.
POR_PAGINA = 50
# Teto de segurança: biblioteca de 400 jogos não precisa de 40 requisições para
# a tela abrir. Se chegar aqui, a lista está truncada — e o resumo diz isso.
PAGINAS_MAX = 8

# Plataformas que o console aceita. `linux` é a única do itch que vira binário
# nativo; `web`/`windows`/`osx` não abrem no aparelho.
PLATAFORMA_OK = "linux"
ARQUITETURAS_OK = ("aarch64", "arm64", "arm-v8", "arm64-v8a", "armv8")


class ErroItch(ValueError):
    """A consulta não serviu: chave, rede, resposta ou filtro."""


@dataclass
class Upload:
    """Um arquivo baixável de um jogo do itch.io."""

    id: int
    nome: str
    plataformas: list[str] = field(default_factory=list)
    tamanho: int = 0

    @property
    def arm64(self) -> bool:
        return any(a in ARQUITETURAS_OK for a in self.plataformas)

    @property
    def linux_arm64(self) -> bool:
        p = [x.lower() for x in self.plataformas]
        if PLATAFORMA_OK not in p:
            return False
        # O itch.io lista `linux` junto com `arm64` em uploads de build nativo.
        return self.arm64


@dataclass
class Jogo:
    """Um jogo da biblioteca, com só os uploads que servem ao console."""

    id: int
    titulo: str
    url: str
    uploads: list[Upload] = field(default_factory=list)

    @property
    def importavel(self) -> bool:
        return bool(self.uploads)


def _http_json(url: str, api_key: str, timeout: float = 20.0) -> dict[str, Any]:
    """GET com `Bearer`, devolvendo JSON — e dizendo o que deu errado.

    A mensagem de erro é a parte que importa: "HTTP 401" sozinho manda o usuário
    conferir a rede, quando o problema é a chave. O itch.io responde 401 para
    chave inválida e 403 para chave sem o escopo `games`.
    """
    if not api_key or not api_key.strip():
        raise ErroItch(
            "sem API key: gere em https://itch.io/user/settings/api-keys"
        )

    pedido = urllib.request.Request(
        url,
        headers={
            "Authorization": f"Bearer {api_key.strip()}",
            "Accept": "application/json",
        },
    )
    try:
        with urllib.request.urlopen(pedido, timeout=timeout) as resp:
            corpo = resp.read().decode("utf-8", errors="replace")
    except urllib.error.HTTPError as exc:
        if exc.code == 401:
            raise ErroItch(
                "o itch.io recusou a API key (401). Confira a chave em "
                "https://itch.io/user/settings/api-keys"
            ) from exc
        if exc.code == 403:
            raise ErroItch(
                "a API key não tem o escopo necessário (403). Gere uma chave "
                "de leitura da biblioteca."
            ) from exc
        if exc.code == 429:
            raise ErroItch(
                "o itch.io limitou as requisições (429); espere um minuto e tente de novo"
            ) from exc
        raise ErroItch(f"o itch.io respondeu HTTP {exc.code}: {exc.reason}") from exc
    except urllib.error.URLError as exc:
        # Sem rede, a mensagem do Python é `[Errno -3] Temporary failure in name
        # resolution`, que não diz ao usuário que o problema é a conexão.
        raise ErroItch(f"não consegui falar com o itch.io: {exc.reason}") from exc
    except TimeoutError as exc:
        raise ErroItch(f"o itch.io não respondeu em {timeout:.0f}s") from exc

    try:
        return json.loads(corpo)
    except json.JSONDecodeError as exc:
        raise ErroItch(f"a resposta do itch.io não é JSON: {exc}") from exc


def _upload_de(bruto: dict[str, Any]) -> Upload:
    # O itch.io chama a lista de `traits`; versões antigas da API usavam
    # `platforms`. Ler as duas evita depender da versão do servidor.
    plataformas = bruto.get("traits") or bruto.get("platforms") or []
    if not isinstance(plataformas, list):
        plataformas = []
    return Upload(
        id=int(bruto.get("id") or 0),
        nome=str(bruto.get("filename") or bruto.get("display_name") or ""),
        plataformas=[str(p) for p in plataformas],
        tamanho=int(bruto.get("size") or 0),
    )


def uploads(jogo_id: int, api_key: str, *, base: str = BASE_PADRAO) -> list[Upload]:
    """Os arquivos baixáveis de um jogo, com a plataforma declarada."""
    doc = _http_json(f"{base}/games/{jogo_id}/uploads", api_key)
    return [_upload_de(u) for u in (doc.get("uploads") or []) if isinstance(u, dict)]


def biblioteca(
    api_key: str,
    *,
    base: str = BASE_PADRAO,
    so_arm64: bool = True,
    buscar_uploads: bool = True,
) -> dict[str, Any]:
    """A biblioteca do usuário, com o veredito de importação por jogo.

    `buscar_uploads=False` devolve só a lista de jogos — útil para a tela
    abrir rápido quando a biblioteca é grande, porque cada jogo é uma
    requisição extra.
    """
    jogos: list[Jogo] = []
    truncada = False
    for pagina in range(1, PAGINAS_MAX + 1):
        doc = _http_json(
            f"{base}/my-games?page={pagina}", api_key
        )
        lote = doc.get("games") or []
        if not isinstance(lote, list):
            raise ErroItch("a resposta de /my-games não trouxe 'games' como lista")
        if not lote:
            break

        for bruto in lote:
            if not isinstance(bruto, dict):
                continue
            jogo = Jogo(
                id=int(bruto.get("id") or 0),
                titulo=str(bruto.get("title") or bruto.get("id") or ""),
                url=str(bruto.get("url") or ""),
            )
            jogos.append(jogo)

        if len(lote) < POR_PAGINA:
            break
    else:
        truncada = True

    if buscar_uploads:
        for jogo in jogos:
            todos = uploads(jogo.id, api_key, base=base)
            jogo.uploads = [u for u in todos if u.linux_arm64] if so_arm64 else todos

    importaveis = [j for j in jogos if j.importavel]
    sem_arm64 = [j for j in jogos if not j.importavel]

    return {
        "total": len(jogos),
        "truncada": truncada,
        "importaveis": [
            {
                "id": j.id,
                "titulo": j.titulo,
                "url": j.url,
                "uploads": [
                    {
                        "id": u.id,
                        "arquivo": u.nome,
                        "plataformas": u.plataformas,
                        "bytes": u.tamanho,
                    }
                    for u in j.uploads
                ],
            }
            for j in importaveis
        ],
        # A lista do que **não** dá para importar é o que evita a pergunta
        # "por que este jogo não aparece?". Silêncio aqui é o defeito.
        "sem_build_arm64": [{"id": j.id, "titulo": j.titulo} for j in sem_arm64],
    }


def baixar(upload_id: int, api_key: str, *, base: str = BASE_PADRAO) -> str:
    """O endereço de download do upload.

    O itch.io entrega uma URL **assinada e temporária**; baixá-la não leva a
    chave junto, e é isso que permite o `curl`/`urlopen` do download sem
    espalhar a credencial num histórico de shell.
    """
    doc = _http_json(f"{base}/uploads/{upload_id}/download", api_key)
    url = doc.get("url")
    if not isinstance(url, str) or not url.startswith("https://"):
        # `http://` ou ausente: um endereço que não é https não pode ser o
        # destino de um download que vai virar binário executável.
        raise ErroItch(f"o itch.io não devolveu uma URL https de download: {url!r}")
    return url


def normalizar(url: str) -> str:
    """URL de jogo do itch, sem query — é o que a ficha mostra."""
    partes = urllib.parse.urlsplit(url)
    if partes.scheme not in ("http", "https"):
        return url
    return urllib.parse.urlunsplit((partes.scheme, partes.netloc, partes.path, "", ""))


__all__ = [
    "ARQUITETURAS_OK",
    "BASE_PADRAO",
    "ErroItch",
    "Jogo",
    "PLATAFORMA_OK",
    "Upload",
    "baixar",
    "biblioteca",
    "normalizar",
    "uploads",
]
