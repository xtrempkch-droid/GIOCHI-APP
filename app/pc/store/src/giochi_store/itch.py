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

`urllib.request` da stdlib, como o resto dos programas de PC. Um `requests` no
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

# --- O contrato da API, medido contra o servidor de verdade (01/12/2026) ---
#
# Estes três caminhos estavam **errados** até 01/12/2026, e o erro passou por
# todos os testes porque o servidor de teste imitava os nossos caminhos em vez
# de imitar os deles. Medido com `curl` e uma chave real:
#
#   biblioteca  GET /api/1/<chave>/my-games                     -> 200
#   uploads     GET /api/1/<chave>/game/<id>/uploads            -> 200
#   download    GET /api/1/<chave>/upload/<id>/download         -> 200
#
# O que o código usava, e o que o servidor respondeu:
#
#   https://api.itch.io/my-games                                -> 404
#                                                        "invalid api version: expected 1"
#   /api/1/<chave>/games/<id>/uploads                           -> 404  (plural!)
#   /api/1/<chave>/uploads/<id>/download                        -> 404  (plural!)
#   https://api.itch.io/1/my-games                              -> 404
#
# Duas lições que valem para o próximo cliente de API:
#   1. **A chave vai no caminho**, não em `Authorization`. Medido: com o
#      caminho certo o `Bearer` é dispensável, e sem ele a resposta é a mesma.
#   2. O singular/plural é parte do contrato (`game`, `upload`), e é o tipo de
#      detalhe que um servidor de teste escrito por nós nunca pega.
#
# Como a chave viaja na URL, **nenhuma mensagem de erro pode conter a URL**:
# `_redigir()` existe para isso, e a suíte confere que a chave não vaza.
BASE_PADRAO = "https://itch.io/api/1"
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


# Pistas de arquitetura no **nome do arquivo ou do canal**.
#
# Isso é pista, não fato: medido em 01/12/2026, a API v1 devolve
# `p_windows/p_linux/p_osx/p_android` e **nenhum campo de arquitetura** — nem
# `traits`, nem `arch`, nem `platforms`. A lista de chaves de um upload real é:
#
#   build, build_id, channel_name, created_at, demo, display_name, filename,
#   game_id, id, p_android, p_linux, p_osx, p_windows, position, preorder,
#   size, storage, type, updated_at
#
# Então o desenho anterior ("filtrar por traits contendo arm64") **nunca
# poderia funcionar**: nenhum upload casa, e todo jogo vira "sem build ARM64".
# O que dá para fazer com dado real é separar por *plataforma* (fato) e anotar a
# arquitetura como **pista**, dizendo na tela que é pista.
PISTAS_ARM64 = ("arm64", "aarch64", "arm-v8", "armv8", "arm64-v8a")
PISTAS_ARM32 = ("armhf", "armv7", "arm-linux-gnueabihf", "arm32")
PISTAS_X86 = ("x86_64", "x86-64", "x86", "amd64", "win64", "x64")


def _pista_de_arquitetura(*textos: str) -> str:
    """`arm64`, `arm32`, `x86` ou `desconhecida` — pelo nome, com franqueza.

    `x86` cobre 32 e 64 bits de propósito: o nome "x86_64" aparece nos arquivos
    reais, mas "x86" sozinho não diz qual, e chamar de `x86_64` o que pode ser
    32 bits seria o tipo de invenção que este módulo evita. Para o console as
    duas são igualmente inutilizáveis — o que importa é **não** dizer arm64.
    """
    alvo = " ".join(t.lower() for t in textos if t)
    if any(p in alvo for p in PISTAS_ARM64):
        return "arm64"
    if any(p in alvo for p in PISTAS_ARM32):
        return "arm32"
    if any(p in alvo for p in PISTAS_X86):
        return "x86"
    return "desconhecida"


@dataclass
class Upload:
    """Um arquivo baixável de um jogo do itch.io."""

    id: int
    nome: str
    plataformas: list[str] = field(default_factory=list)
    tamanho: int = 0
    # Nome do canal de build (`channel_name`). É onde o itch.io costuma pôr a
    # arquitetura quando põe em algum lugar.
    canal: str = ""

    @property
    def linux(self) -> bool:
        """Há build para Linux? **Fato** — vem de `p_linux`."""
        return "linux" in [p.lower() for p in self.plataformas]

    @property
    def arquitetura(self) -> str:
        """Arquitetura **inferida do nome**. `desconhecida` quando não dá."""
        return _pista_de_arquitetura(self.nome, self.canal)

    @property
    def arm64(self) -> bool:
        return self.arquitetura == "arm64"

    @property
    def linux_arm64(self) -> bool:
        """Linux **e** arm64 declarados no nome — o caso ideal, e o mais raro."""
        return self.linux and self.arm64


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


def _redigir(texto: str, api_key: str) -> str:
    """Tira a chave de qualquer texto antes de ele virar mensagem.

    A chave viaja no **caminho** da URL nesta API, então um `HTTPError` cuja
    mensagem traga a URL espalharia a credencial num log, num JSON de erro da
    tela ou num relatório de bug. Redigir aqui, e não no chamador, é o que
    garante que nenhuma saída escape sem passar por isto.
    """
    chave = (api_key or "").strip()
    if not chave:
        return texto
    return texto.replace(chave, "<chave>")


def rota(api_key: str, caminho: str, *, base: str = BASE_PADRAO) -> str:
    """Monta a URL de uma rota da API v1, com a chave no caminho.

    Uma função só porque as três rotas precisam da mesma regra, e a última vez
    que elas foram montadas à mão cada uma errou de um jeito diferente.
    """
    chave = (api_key or "").strip()
    if not chave:
        raise ErroItch(
            "sem API key: gere em https://itch.io/user/settings/api-keys"
        )
    return f"{base.rstrip('/')}/{chave}/{caminho.lstrip('/')}"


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

    # Sem `Authorization`: medido que esta API autentica pela chave no caminho.
    # Mandar o cabeçalho também funcionaria, mas seria uma segunda cópia da
    # credencial circulando sem necessidade.
    pedido = urllib.request.Request(url, headers={"Accept": "application/json"})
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
        raise ErroItch(_redigir(f"o itch.io respondeu HTTP {exc.code}: {exc.reason}", api_key)) from exc
    except urllib.error.URLError as exc:
        # Sem rede, a mensagem do Python é `[Errno -3] Temporary failure in name
        # resolution`, que não diz ao usuário que o problema é a conexão.
        raise ErroItch(_redigir(f"não consegui falar com o itch.io: {exc.reason}", api_key)) from exc
    except TimeoutError as exc:
        raise ErroItch(f"o itch.io não respondeu em {timeout:.0f}s") from exc

    try:
        return json.loads(corpo)
    except json.JSONDecodeError as exc:
        raise ErroItch(f"a resposta do itch.io não é JSON: {exc}") from exc


def _plataformas_de(bruto: dict[str, Any]) -> list[str]:
    """As plataformas de um upload, do campo que existe de verdade.

    Medido: a API v1 devolve `p_linux`, `p_windows`, `p_osx` e `p_android` como
    booleanos. `traits`/`platforms` são lidos como reserva porque aparecem em
    outras versões da API — mas não neste servidor, e por isso não são a fonte.
    """
    nomes = [
        ("linux", "p_linux"),
        ("windows", "p_windows"),
        ("osx", "p_osx"),
        ("android", "p_android"),
        ("web", "p_web"),
    ]
    das_flags = [nome for nome, campo in nomes if bruto.get(campo) is True]
    if das_flags:
        return das_flags
    herdadas = bruto.get("traits") or bruto.get("platforms") or []
    return [str(p) for p in herdadas] if isinstance(herdadas, list) else []


def _upload_de(bruto: dict[str, Any]) -> Upload:
    # O itch.io chama a lista de `traits`; versões antigas da API usavam
    # `platforms`. Ler as duas evita depender da versão do servidor.
    #
    # Medido em 01/12/2026: um upload **sem** plataforma declarada vem com
    # `traits: null`, e `size` pode faltar. `None or []` cobre o primeiro; o
    # segundo tem de virar `0` (e a tela mostra "—"), nunca um número inventado
    # a partir do tamanho do nome do arquivo.
    tamanho = bruto.get("size")
    try:
        tamanho = int(tamanho) if tamanho is not None else 0
    except (TypeError, ValueError):
        tamanho = 0
    return Upload(
        id=int(bruto.get("id") or 0),
        nome=str(bruto.get("filename") or bruto.get("display_name") or ""),
        plataformas=_plataformas_de(bruto),
        tamanho=tamanho,
        canal=str(bruto.get("channel_name") or ""),
    )


def uploads(jogo_id: int, api_key: str, *, base: str = BASE_PADRAO) -> list[Upload]:
    """Os arquivos baixáveis de um jogo, com a plataforma declarada."""
    doc = _http_json(rota(api_key, f"game/{jogo_id}/uploads", base=base), api_key)
    return [_upload_de(u) for u in (doc.get("uploads") or []) if isinstance(u, dict)]


def biblioteca(
    api_key: str,
    *,
    base: str = BASE_PADRAO,
    so_arm64: bool = False,
    buscar_uploads: bool = True,
) -> dict[str, Any]:
    """A biblioteca do usuário, com o veredito de importação por jogo.

    `buscar_uploads=False` devolve só a lista de jogos — útil para a tela
    abrir rápido quando a biblioteca é grande, porque cada jogo é uma
    requisição extra.

    ## `so_arm64` mudou de padrão, e o motivo é medido

    Era `True`, e isso **escondia tudo**: a API v1 não informa arquitetura
    (medido em 01/12/2026 — ver `PISTAS_ARM64`), então nenhum upload casava com
    "arm64" e todo jogo caía em "sem build ARM64", inclusive os que têm.

    O padrão agora é `False`: entra todo jogo com build **Linux** (isso é fato,
    vem de `p_linux`), e cada upload leva `arquitetura` — `arm64`, `arm32`,
    `x86` ou `desconhecida` — inferida do nome. Quem quiser só o declarado
    passa `so_arm64=True` e recebe a lista curta, sabendo que ela é curta.
    """
    jogos: list[Jogo] = []
    truncada = False
    for pagina in range(1, PAGINAS_MAX + 1):
        doc = _http_json(rota(api_key, f"my-games?page={pagina}", base=base), api_key)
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
            # Filtro por **plataforma** (fato). A arquitetura não filtra: ela é
            # anotada, e quem decide é o usuário — ver a docstring.
            jogo.uploads = [u for u in todos if u.linux]
            if so_arm64:
                jogo.uploads = [u for u in jogo.uploads if u.arm64]

    importaveis = [j for j in jogos if j.importavel]
    sem_linux = [j for j in jogos if not j.importavel]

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
                        "canal": u.canal,
                        # `arm64` é **pista** pelo nome, não declaração da API.
                        # A tela diz isso; o campo leva o nome `arquitetura`
                        # para não virar fato por descuido.
                        "arquitetura": u.arquitetura,
                        "bytes": u.tamanho,
                    }
                    for u in j.uploads
                ],
            }
            for j in importaveis
        ],
        # A lista do que **não** dá para importar é o que evita a pergunta
        # "por que este jogo não aparece?". Silêncio aqui é o defeito.
        #
        # A chave mudou junto com o critério: antes era "sem build ARM64", e o
        # critério agora é plataforma, não arquitetura. Manter o nome antigo
        # faria a tela dizer uma coisa e o dado outra.
        "sem_build_linux": [{"id": j.id, "titulo": j.titulo} for j in sem_linux],
    }


def baixar(upload_id: int, api_key: str, *, base: str = BASE_PADRAO) -> str:
    """O endereço de download do upload.

    O itch.io entrega uma URL **assinada e temporária**; baixá-la não leva a
    chave junto, e é isso que permite o `curl`/`urlopen` do download sem
    espalhar a credencial num histórico de shell.
    """
    doc = _http_json(rota(api_key, f"upload/{upload_id}/download", base=base), api_key)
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


# --- A API **nova**, e a única que sabe arquitetura -------------------------
#
# Medido em 01/12/2026, com uma chave real de conta de jogador:
#
#   GET https://api.itch.io/profile/collections          -> 200, as coleções
#   GET https://api.itch.io/collections/<id>/collection-games -> 200, os jogos
#
# e cada jogo traz `scanned_platforms`, uma lista como
#
#   ["linux-amd64", "linux-arm", "linux-arm64", "linux-arm64-handheld", ...]
#
# **Isso é fato, não pista** — é o itch.io dizendo que escaneou o binário e
# reconheceu a arquitetura. A conclusão anterior ("a API não informa
# arquitetura"), escrita contra a API **v1**, continua verdadeira lá: v1 só tem
# `p_linux`/`p_windows`/`p_osx`. São duas APIs com o mesmo nome e contratos
# diferentes, e confundi-las custou uma rodada.
#
# ## Por que coleções, e não a biblioteca
#
# `/my-games` devolve os jogos que a conta **publica** — para uma conta de
# jogador, sempre vazio. Medido: `{"games":{}}` com 4 jogos nas coleções da
# mesma conta. A API do itch.io **não enumera compras**; o que ela enumera é
# coleção. Então a descoberta de jogo ARM64 passa por uma coleção do usuário, e
# é isso que estas funções leem.
BASE_V2 = "https://api.itch.io"

# Plataformas que rodam no console: Linux **e** ARM de 64 bits. `osx-arm64` é
# arm64 e não serve — o console não é Mac.
PLATAFORMAS_ARM64 = ("linux-arm64", "linux-arm64-handheld")


@dataclass
class Colecao:
    """Uma coleção do itch.io — a lista onde o usuário junta o que quer jogar."""

    id: int
    titulo: str
    total: int
    publica: bool


@dataclass
class JogoScaneado:
    """Um jogo de coleção, com o que o itch.io **mediu** nos binários."""

    id: int
    titulo: str
    url: str
    capa: str = ""
    plataformas: list[str] = field(default_factory=list)

    @property
    def arm64(self) -> bool:
        return any(p in PLATAFORMAS_ARM64 for p in self.plataformas)

    @property
    def linux(self) -> bool:
        return any(p.startswith("linux-") for p in self.plataformas)


def _http_json_v2(
    caminho: str, api_key: str, *, base: str = BASE_V2, timeout: float = 20.0
) -> dict[str, Any]:
    """GET na API nova, com `Bearer`.

    Aqui a chave vai no **cabeçalho**, não no caminho — o oposto da v1. Mandar
    `Bearer` para a v1 não atrapalha, mas mandar a chave no caminho para a v2
    também não funciona: são dois contratos, e `_redigir()` protege os dois.
    """
    chave = (api_key or "").strip()
    if not chave:
        raise ErroItch("sem API key: gere em https://itch.io/user/settings/api-keys")

    url = f"{base.rstrip('/')}/{caminho.lstrip('/')}"
    pedido = urllib.request.Request(
        url, headers={"Accept": "application/json", "Authorization": f"Bearer {chave}"}
    )
    try:
        with urllib.request.urlopen(pedido, timeout=timeout) as resp:
            corpo = resp.read().decode("utf-8", errors="replace")
    except urllib.error.HTTPError as exc:
        if exc.code in (401, 403):
            raise ErroItch(
                f"o itch.io recusou a API key ({exc.code}) em {caminho}. A API nova "
                "exige chave com escopo de leitura de perfil/coleções."
            ) from exc
        if exc.code == 429:
            raise ErroItch(
                "o itch.io limitou as requisições (429); espere um minuto e tente de novo"
            ) from exc
        raise ErroItch(
            _redigir(f"o itch.io respondeu HTTP {exc.code} em {caminho}: {exc.reason}", api_key)
        ) from exc
    except urllib.error.URLError as exc:
        raise ErroItch(_redigir(f"não consegui falar com o itch.io: {exc.reason}", api_key)) from exc
    except TimeoutError as exc:
        raise ErroItch(f"o itch.io não respondeu em {timeout:.0f}s") from exc

    try:
        return json.loads(corpo)
    except json.JSONDecodeError as exc:
        raise ErroItch(f"a resposta do itch.io não é JSON: {exc}") from exc


def colecoes(api_key: str, *, base: str = BASE_V2) -> list[Colecao]:
    """As coleções da conta, na ordem em que o itch.io devolve."""
    doc = _http_json_v2("profile/collections", api_key, base=base)
    lista = doc.get("collections")
    if not isinstance(lista, list):
        raise ErroItch("a resposta de /profile/collections não trouxe 'collections' como lista")
    saida: list[Colecao] = []
    for bruto in lista:
        if not isinstance(bruto, dict):
            continue
        saida.append(
            Colecao(
                id=int(bruto.get("id") or 0),
                titulo=str(bruto.get("title") or bruto.get("id") or ""),
                total=int(bruto.get("games_count") or 0),
                publica=not bool(bruto.get("private")),
            )
        )
    return saida


def jogos_da_colecao(api_key: str, colecao_id: int, *, base: str = BASE_V2) -> list[JogoScaneado]:
    """Os jogos de uma coleção, com `scanned_platforms` — a arquitetura real.

    `scanned_platforms` vazio significa "o itch.io não escaneou os binários
    deste jogo", e **não** "não tem ARM64". A tela precisa dizer isso: tratar
    ausência de varredura como ausência de build esconde jogo bom.
    """
    if not isinstance(colecao_id, int) or colecao_id <= 0:
        raise ErroItch(f"coleção inválida: {colecao_id!r}")
    doc = _http_json_v2(f"collections/{colecao_id}/collection-games", api_key, base=base)
    lista = doc.get("collection_games")
    if not isinstance(lista, list):
        raise ErroItch(
            "a resposta de /collection-games não trouxe 'collection_games' como lista"
        )
    saida: list[JogoScaneado] = []
    for bruto in lista:
        if not isinstance(bruto, dict):
            continue
        jogo = bruto.get("game")
        if not isinstance(jogo, dict):
            continue
        plataformas = jogo.get("scanned_platforms")
        saida.append(
            JogoScaneado(
                id=int(jogo.get("id") or bruto.get("game_id") or 0),
                titulo=str(jogo.get("title") or ""),
                url=str(jogo.get("url") or ""),
                capa=str(jogo.get("cover_url") or ""),
                plataformas=[str(p) for p in plataformas] if isinstance(plataformas, list) else [],
            )
        )
    return saida


__all__ = [
    "ARQUITETURAS_OK",
    "BASE_PADRAO",
    "BASE_V2",
    "Colecao",
    "ErroItch",
    "Jogo",
    "JogoScaneado",
    "PLATAFORMA_OK",
    "PLATAFORMAS_ARM64",
    "Upload",
    "baixar",
    "rota",
    "biblioteca",
    "colecoes",
    "jogos_da_colecao",
    "normalizar",
    "uploads",
]
