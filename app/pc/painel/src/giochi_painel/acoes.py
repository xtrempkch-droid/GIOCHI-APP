"""As operações do painel, sem HTTP.

Separado do servidor de propósito: o que precisa de teste é **o que acontece**
(classificar, empacotar, listar), não o roteamento. Assim os testes rodam sem
abrir socket, e o servidor fica pequeno o bastante para ser lido de uma vez.
"""

from __future__ import annotations

import json
import os
import subprocess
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
    morre ali. Guardar credencial de terceiro num app de PC sem cofre seria
    pior que pedir de novo — e o itch.io permite gerar quantas chaves quiser.
    """
    from giochi_store import itch as itch_mod

    try:
        return itch_mod.biblioteca(api_key, buscar_uploads=buscar_uploads)
    except itch_mod.ErroItch as exc:
        raise ErroDeAcao(str(exc)) from exc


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
