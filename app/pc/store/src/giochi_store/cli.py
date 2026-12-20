"""Linha de comando da Loja (lado PC)."""

from __future__ import annotations

import argparse
import json
import os
import shutil
import sys
import tempfile
from pathlib import Path

from . import emuladores as emuladores_mod
from . import fonte
from . import sideload as sideload_mod
from .catalogo import catalogo, novidades, sha256_de, varrer
from .destino import bytes_legivel, descobrir, espaco_livre, games_de, resumo, todos


class SemEspaco(Exception):
    """A particao de destino nao tem espaco para o que se quer copiar."""


def escrever(destino: Path, nome: str, doc: dict) -> Path:
    destino.mkdir(parents=True, exist_ok=True)
    alvo = destino / nome
    alvo.write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n",
                    encoding="utf-8")
    return alvo


class SemEscrita(Exception):
    """O destino existe mas não aceita escrita deste usuário."""


def _verificar_escrita(games: Path) -> None:
    """Testa a escrita de verdade ANTES de copiar 40 MB.

    A partição `/user` do cartão pode ser exFAT (o padrão), vfat ou ext4; o
    udisks monta como ROOT, e a do MTP é do gvfs e pode vir somente-leitura. Nos
    dois casos a primeira tentativa estourava `PermissionError` com traceback —
    que não diz o que fazer. Escrever um arquivo vazio responde a mesma pergunta
    em um syscall.
    """
    try:
        games.mkdir(parents=True, exist_ok=True)
    except OSError as exc:
        raise SemEscrita(f"nao consegui criar '{games}': {exc.strerror}") from exc

    teste = games / ".giochi-store-teste"
    try:
        teste.write_bytes(b"")
    except OSError as exc:
        raise SemEscrita(
            f"'{games}' nao aceita escrita ({exc.strerror})."
            "\n  cartao ext4 montado pelo udisks e' do root:"
            f"\n      sudo chown -R $USER '{games.parent}'"
            "\n  em exFAT/vfat o chown NAO resolve (nao guardam dono): monte com"
            "\n  uid=<voce> ou use o MTP (o gvfs monta com o seu usuario)") from exc
    finally:
        try:
            teste.unlink(missing_ok=True)
        except OSError:
            pass


def instalar(pacotes, games: Path, dry_run: bool,
             aceitar_sideload: bool = False) -> tuple[int, int]:
    """Copia os pacotes validos para `games`, conferindo o sha256 no DESTINO.

    Conferir na origem nao serve: copiar e confiar no `shutil.copy` nao pega
    cartao que grava lixo — o mesmo motivo do tools/verify-card.py (§3.42).

    ## Sideload tem de ser uma decisao visivel

    Pacote sem `.sig` de 64 bytes e' **sideload**: nao ha' o que verificar no
    aparelho, e o conteudo pode ser qualquer coisa. Antes disto ele era copiado
    como se fosse da loja — o mesmo selo, sem a mesma garantia. Agora ele e'
    pulado com o motivo, e so' entra com `--aceitar-sideload`, que e' a
    confirmacao explicita de quem copia. O PortMaster e' o caso concreto
    (issue #2, pedido 3).

    ## O espaco e' conferido antes, na particao do destino

    Copiar 40 MB para uma p3 cheia enche o cartao no meio do arquivo e deixa um
    `.giochi` truncado com o mesmo nome — pior que nao copiar. Perguntar antes
    custa um `statfs`.
    """
    if not dry_run:
        _verificar_escrita(games)

    # O que realmente vai ser copiado: valido e, se for sideload, aceito.
    a_copiar = [
        p for p in pacotes
        if p.ok and (p.assinado or aceitar_sideload)
    ]
    necessario = sum(p.tamanho for p in a_copiar)

    livre, total = espaco_livre(games)
    print(f"espaco em {games}: {bytes_legivel(livre)} livres "
          f"de {bytes_legivel(total)} (particao de dados, nao o rootfs)")
    if necessario > livre:
        raise SemEspaco(
            f"nao cabe: {bytes_legivel(necessario)} a copiar, "
            f"{bytes_legivel(livre)} livres em {games}")

    copiados = falhas = 0

    if not dry_run:
        games.mkdir(parents=True, exist_ok=True)

    for p in pacotes:
        if not p.ok:
            falhas += 1
            print(f"  pulado   {p.caminho.name:32s} {p.motivo}")
            continue
        if not p.assinado and not aceitar_sideload:
            falhas += 1
            print(f"  SIDELOAD {p.caminho.name:32s} sem .sig — "
                  "nao instala sem --aceitar-sideload")
            continue
        if dry_run:
            print(f"  copiaria {p.caminho.name:32s} {p.tamanho // 1024} KB")
            copiados += 1
            continue

        alvo = games / p.caminho.name
        # copyfile, NAO copy2: o copy2 tenta replicar metadados (utime) e o
        # MTP responde `OSError: [Errno 95] Operation not supported` — o
        # conteudo ja' foi escrito e o comando estoura no fim, deixando o
        # pacote no cartao E um traceback na cara do usuario. Medido em
        # 2026-11-01 com o console ligado pelo cabo.
        # O sha256 conferido logo abaixo e' o que realmente importa: se o
        # conteudo chegou inteiro, os atributos sao irrelevantes.
        try:
            shutil.copyfile(p.caminho, alvo)
        except OSError as exc:
            falhas += 1
            print(f"  ERRO     {p.caminho.name:32s} {exc.strerror or exc}")
            continue
        if sha256_de(alvo) != p.sha256:
            alvo.unlink(missing_ok=True)
            falhas += 1
            print(f"  ERRO     {p.caminho.name:32s} copia nao bate o sha256")
            continue
        copiados += 1
        print(f"  copiado  {p.caminho.name:32s} {p.tamanho // 1024} KB")

    return copiados, falhas


def cmd_terceiros(args) -> int:
    """Baixa e extrai os artefatos de terceiro declarados no `sideload.json`.

    ## O buraco que este comando tapa

    O manifesto declarava `url`, `sha256` e `tamanho_bytes`, e **nada baixava**.
    A instrução era "copie o `sideload.json` e rode `instalar --aceitar-sideload`",
    que responde `nenhum .giochi` — porque um item de terceiro é uma URL, não um
    pacote `.giochi`. Medido em 01/12/2026, respondendo "como consigo esse
    arquivo?": baixar à mão e copiar por `scp`.

    `--listar` mostra o manifesto sem tocar na rede: é o que responde "o que ele
    declara, e quanto vai baixar?" antes de gastar 25 MB.
    """
    # `--sideload` sozinho basta: o arquivo **é** onde o manifesto está. Exigir
    # `--src` junto obrigava a repetir o diretório que o caminho já dizia.
    if not args.src and not args.sideload:
        print("giochi-store: informe --src (ou --sideload <arquivo.json>)",
              file=sys.stderr)
        return 2
    if args.sideload:
        manifesto = Path(args.sideload).expanduser()
    else:
        manifesto = sideload_mod.caminho_padrao(Path(args.src).expanduser())
    try:
        itens = sideload_mod.ler(manifesto)
    except sideload_mod.SideloadError as exc:
        print(f"giochi-store: {exc}", file=sys.stderr)
        return 2

    if not itens:
        print(f"giochi-store: nenhum artefato de terceiro em '{manifesto}'",
              file=sys.stderr)
        print("  o manifesto e' opcional e so' existe quando ha' item de "
              "terceiro a declarar (ex.: PortMaster)", file=sys.stderr)
        return 2

    if args.id:
        itens = [i for i in itens if i["id"] == args.id]
        if not itens:
            print(f"giochi-store: '{args.id}' nao esta' em '{manifesto}'",
                  file=sys.stderr)
            return 2

    if args.listar:
        for i in itens:
            print(f"  {i['id']:<16} {bytes_legivel(i['tamanho_bytes']):>10}  "
                  f"{i['destino']:<6} {i['titulo']}")
            print(f"  {'':16} {i['url']}")
            print(f"  {'':16} licenca: {i['licenca']}")
        return 0

    ponto = Path(args.ponto).expanduser() if args.ponto else None
    if ponto is None:
        alvo = destino_mod.descobrir()
        if alvo is None:
            print("giochi-store: nenhum console/cartao encontrado — use --ponto "
                  "para dizer onde extrair", file=sys.stderr)
            return 2
        ponto = alvo.caminho
        print(f"destino: {alvo}")
    if not ponto.is_dir():
        print(f"giochi-store: '{ponto}' nao e' um diretorio", file=sys.stderr)
        return 2

    codigo = 0
    for item in itens:
        print(f"  baixando {item['titulo']} ({bytes_legivel(item['tamanho_bytes'])})")
        try:
            r = sideload_mod.baixar(item, ponto)
        except sideload_mod.SideloadError as exc:
            print(f"  ERRO     {item['id']:<16} {exc}", file=sys.stderr)
            codigo = 1
            continue
        print(f"  ok       {r['id']:<16} extraido em {r['extraido_em']}")
        print(f"           sha256 conferido: {r['sha256'][:16]}...")
    if codigo == 0:
        print("\n  nada disso tem assinatura da Giochi: e' conteudo de "
              "terceiro, e roda no sandbox do sistema (bwrap, rootfs ro)")
    return codigo


def _emuladores_listar(itens: list[dict], ponto: Path | None) -> None:
    for i in itens:
        estado = ""
        if ponto is not None:
            estado = "  [instalado]" if emuladores_mod.instalado_em(ponto, i) else "  [ausente]"
        print(f"  {i['id']:<12} {i['titulo']:<40} {bytes_legivel(i['tamanho_bytes']):>9}  "
              f"{i['licenca']}{estado}")
        print(f"  {'':12} {i['descricao']}")
        if i["depende"]:
            print(f"  {'':12} precisa: {', '.join(i['depende'])}")
        print(f"  {'':12} aviso: {i['aviso']}")


def cmd_emuladores(args) -> int:
    """Lista, baixa e/ou extrai os emuladores de terceiro do catalogo.

    ## Dois destinos, de proposito

    - `--destino <dir>`: deixa o **pacote cru** (`.tar.gz`/`.zip`) e o `.sha256`
      ao lado. E' o que o `aparelho.sh emulador` envia ao console para a
      ferramenta do sistema (`giochi-retro --instalar`, `giochi-psp --instalar`)
      instalar e mapear o controle;
    - `--ponto <dir>`: extrai **no layout do aparelho** sob `<dir>` (a raiz de
      `/user`), para quem leva por cartao SD em vez de SSH.

    `--arquivo <caminho>` troca a URL por um pacote local e passa pela **mesma**
    conferencia de tamanho e sha256 — serve para o build do repositorio irmao
    sem precisar publicar antes.
    """
    try:
        itens = (emuladores_mod.ler(Path(args.manifesto).expanduser())
                 if args.manifesto else emuladores_mod.ler_padrao())
        selecionados = ([emuladores_mod.resolver(itens, args.id)]
                        if args.id else itens)
    except emuladores_mod.EmuladorError as exc:
        print(f"giochi-store: {exc}", file=sys.stderr)
        return 2

    if args.ponto and args.destino:
        print("giochi-store: use --ponto (extrair no cartao) OU --destino "
              "(baixar o pacote cru), nao os dois", file=sys.stderr)
        return 2
    ponto = Path(args.ponto).expanduser() if args.ponto else None
    destino = Path(args.destino).expanduser() if args.destino else None

    # Sem acao (ou com --listar): so' mostra o catalogo, sem tocar na rede.
    if args.listar or (ponto is None and destino is None):
        if args.json:
            doc = {
                "schema_version": emuladores_mod.SCHEMA,
                "itens": [
                    {
                        **i,
                        **({"instalado": emuladores_mod.instalado_em(ponto, i)}
                           if ponto is not None else {}),
                    }
                    for i in selecionados
                ],
            }
            print(json.dumps(doc, indent=2, ensure_ascii=False))
            return 0
        _emuladores_listar(selecionados, ponto)
        return 0

    if not args.id:
        print("giochi-store: informe --id <id> (veja: giochi-store emuladores --listar)",
              file=sys.stderr)
        return 2
    item = selecionados[0]

    if destino is not None:
        if not args.json:
            acao = "conferindo" if args.arquivo else "baixando"
            print(f"  {acao} {item['titulo']} ({bytes_legivel(item['tamanho_bytes'])})")
        try:
            r = emuladores_mod.baixar(item, destino, arquivo=args.arquivo)
        except emuladores_mod.EmuladorError as exc:
            print(f"  ERRO     {item['id']:<12} {exc}", file=sys.stderr)
            return 1
        if args.json:
            print(json.dumps(r, indent=2, ensure_ascii=False))
            return 0
        marca = "reutilizado" if r["reutilizado"] else "ok"
        print(f"  {marca:<11} {item['id']:<12} {r['caminho']}")
        print(f"              {r['bytes']} bytes · sha256 {r['sha256'][:16]}...")
        return 0

    assert ponto is not None
    if not ponto.is_dir():
        print(f"giochi-store: '{ponto}' nao e' um diretorio", file=sys.stderr)
        return 2
    try:
        temporario = Path(tempfile.mkdtemp(prefix=".emuladores-", dir=str(ponto)))
    except OSError as exc:
        print(f"giochi-store: '{ponto}' nao aceita escrita ({exc})", file=sys.stderr)
        return 1
    try:
        if not args.json:
            acao = "conferindo" if args.arquivo else "baixando"
            print(f"  {acao} {item['titulo']} ({bytes_legivel(item['tamanho_bytes'])})")
        try:
            r = emuladores_mod.baixar(item, temporario, arquivo=args.arquivo)
            e = emuladores_mod.extrair(item, r["caminho"], ponto)
        except emuladores_mod.EmuladorError as exc:
            print(f"  ERRO     {item['id']:<12} {exc}", file=sys.stderr)
            return 1
    finally:
        shutil.rmtree(temporario, ignore_errors=True)
    if args.json:
        print(json.dumps({**r, **e}, indent=2, ensure_ascii=False))
        return 0
    print(f"  ok         {item['id']:<12} extraido em {e['extraido_em']} "
          f"({e['arquivos']} arquivo(s))")
    print(f"             sha256 conferido: {r['sha256'][:16]}...")
    print(f"             marcador: {e['marcador']}")
    if item["instalador"]:
        print(f"             no console, quem instala e' {item['instalador']} "
              f"--instalar (o aparelho mapeia o controle)")
    return 0


def cmd_catalogo(args) -> int:
    origem = Path(args.src).expanduser()
    if not origem.is_dir():
        print(f"giochi-store: '{origem}' nao e' um diretorio", file=sys.stderr)
        return 2

    pacotes = varrer(origem)
    manifesto = (Path(args.sideload).expanduser() if args.sideload
                 else sideload_mod.caminho_padrao(origem))
    try:
        terceiros = sideload_mod.ler(manifesto)
    except sideload_mod.SideloadError as exc:
        print(f"giochi-store: {exc}", file=sys.stderr)
        return 2

    cat = catalogo(pacotes, terceiros)
    novo = novidades(pacotes)

    sem_sig = [p for p in pacotes if p.ok and not p.assinado]
    if args.dry_run:
        print(f"(dry-run) {len(pacotes)} pacote(s) em {origem}")
        for p in pacotes:
            marca = "ok    " if p.ok and p.assinado else (
                "sidel." if p.ok else "recusa")
            print(f"  {marca} {p.caminho.name:30s} {p.motivo or p.titulo}")
        for s in terceiros:
            print(f"  terc.  {s['id']:30s} {s['titulo']}")
        return 0

    destino = Path(args.out).expanduser()
    c = escrever(destino, "store.json", cat)
    n = escrever(destino, "news.json", novo)
    print(f"{len(cat['itens'])} de {len(pacotes)} pacote(s) no catalogo")
    if sem_sig:
        # O numero tem de aparecer: um `.giochi` sem `.sig` no catalogo e' o
        # caminho pelo qual a interface mostraria sideload como conteudo.
        print(f"  atencao: {len(sem_sig)} pacote(s) sem .sig — "
              "nao passam pelo `instalar` sem --aceitar-sideload")
    if terceiros:
        print(f"  {len(terceiros)} artefato(s) de terceiro em 'sideload' "
              "(marcados como nao assinados)")
    print(f"  {c}")
    print(f"  {n}")

    for p in pacotes:
        if not p.ok:
            print(f"  recusado {p.caminho.name:30s} {p.motivo}")
    return 0


def cmd_instalar(args) -> int:
    pacotes = varrer(Path(args.src).expanduser())
    if not pacotes:
        print(f"giochi-store: nenhum .giochi em '{args.src}'", file=sys.stderr)
        return 2

    # Sem --games, descobre o destino: MTP (console no cabo) ou cartao no
    # leitor. Pedir o caminho na mao significava copiar para o lugar errado
    # sem erro nenhum quando o usuario errava o /media/<user>/<label>.
    if args.games:
        games = Path(args.games).expanduser()
        print(f"destino: {games}")
    else:
        destinos = todos()
        if not destinos:
            print(f"giochi-store: {resumo()}", file=sys.stderr)
            return 2
        alvo = descobrir(preferir=args.preferir)
        if alvo is None:
            print(f"giochi-store: nenhum destino do tipo '{args.preferir}'."
                  f"\n{resumo()}", file=sys.stderr)
            return 2
        if len(destinos) > 1:
            print("destinos encontrados:")
            for d in destinos:
                marca = "->" if d.caminho == alvo.caminho else "  "
                print(f" {marca} {d}")
            print(f"   usando o primeiro; use --preferir cartao|mtp para escolher")
        games = games_de(alvo)
        print(f"destino: {games}")

    try:
        copiados, falhas = instalar(pacotes, games, args.dry_run,
                                    aceitar_sideload=args.aceitar_sideload)
    except SemEscrita as exc:
        print(f"giochi-store: {exc}", file=sys.stderr)
        return 3
    except SemEspaco as exc:
        print(f"giochi-store: {exc}", file=sys.stderr)
        return 3

    if args.dry_run:
        print(f"{copiados} seria(m) copiado(s), {falhas} recusado(s)")
    else:
        print(f"{copiados} instalado(s), {falhas} recusado(s)")
    return 0 if falhas == 0 else 1


def cmd_espaco(args) -> int:
    """Quanto cabe em `/user` — a pergunta que `df /` responde errado.

    Desde 26/11/2026 `/user` e' a p3 (`GIOCHI_USER`), um device diferente do
    rootfs. Este comando segue o **destino** (cartao, MTP ou `--games`) e
    imprime o numero da particao certa. E' o pedido 3 da issue #8, do lado do
    PC, onde quem instala precisa saber se o app cabe antes de copiar.
    """
    if args.games:
        games = Path(args.games).expanduser()
    else:
        alvo = descobrir(preferir=args.preferir)
        if alvo is None:
            print(f"giochi-store: {resumo()}", file=sys.stderr)
            return 2
        games = games_de(alvo)
        print(f"destino: {alvo}")

    livre, total = espaco_livre(games)
    usado = total - livre
    pct = (usado * 100 / total) if total else 0
    print(f"{games}")
    print(f"  livre: {bytes_legivel(livre)}")
    print(f"  usado: {bytes_legivel(usado)} de {bytes_legivel(total)} ({pct:.0f}%)")
    print("  (particao de dados em /user, nao o rootfs)")
    return 0


def cmd_destinos(args) -> int:
    """Mostra onde o console esta' visivel e qual seria usado."""
    achados = todos()
    if not achados:
        print(resumo(), file=sys.stderr)
        return 1
    alvo = descobrir(preferir=args.preferir)
    for d in achados:
        marca = "*" if alvo and d.caminho == alvo.caminho else " "
        print(f" {marca} {d}  (games: {games_de(d)})")
    return 0


def cmd_obter(args) -> int:
    """Le a lista (apps.json do GithubLauncher) e resolve o build aarch64.

    Isto e' o que faltava entre "baixei um projeto do GitHub" e "tenho um
    .giochi": o GitHub Releases diz o nome de cada arquivo, entao o build de
    aarch64 pode ser escolhido -- e conferido no ELF depois do download.
    """
    try:
        entradas = fonte.ler_apps_json(Path(args.apps_json).expanduser())
    except fonte.FonteError as exc:
        print(f"giochi-store: {exc}", file=sys.stderr)
        return 2
    if not entradas:
        print("giochi-store: lista sem apps", file=sys.stderr)
        return 2

    token = args.token or os.environ.get("GITHUB_TOKEN")
    resultados = fonte.resolver(entradas, token=token)
    print(f"lista: {args.apps_json}  ({len(entradas)} app(s))")
    print(fonte.relatorio(resultados))

    falhas = 0
    if args.baixar:
        destino = Path(args.out or ".").expanduser()
        baixados = 0
        for r in resultados:
            if not r.ok:
                continue
            try:
                caminho, elf_ok, detalhe = fonte.baixar(r, destino, token=token)
            except fonte.FonteError as exc:
                print(f"  erro    {r.entrada.nome:26s} {exc}", file=sys.stderr)
                falhas += 1
                continue
            estado = "ELF ok " if elf_ok else "conferir"
            print(f"  {estado} {caminho.name:26s} {detalhe}")
            baixados += 1
        print(f"  {baixados} arquivo(s) em {destino}")

    return 0 if all(r.ok for r in resultados) and not falhas else 1


def cmd_listar(args) -> int:
    """Lista o que ha' na pasta — `.giochi` **e** o que o `sideload.json` declara.

    ## Por que o manifesto entra nesta lista

    `dist/pacotes` com so' o `sideload.json` respondia `nenhum .giochi em …`, e
    isso e' literalmente verdade e praticamente enganoso: o PortMaster estava
    *declarado ali* e a ferramenta que lista a pasta nao o mostrava. Medido em
    01/12/2026 — foi essa resposta que fez o §5.6 do guia do `GIOCHI-OS` parecer
    funcionar enquanto a instalacao real nunca acontecia.

    `.giochi` e' arquivo; item de terceiro e' **URL**. Listar os dois juntos,
    com a marca `TERCEIRO (sem .sig)` e o comando que baixa, e' o que separa
    "nao existe" de "existe, e' de terceiro, e nao foi baixado". A marca diz o
    que se sabe (nao tem assinatura); o que nao se sabe e' se o download ja' foi
    feito — isso depende do **destino**, nao da pasta de origem.
    """
    origem = Path(args.src).expanduser()
    pacotes = varrer(origem)
    terceiros = sideload_mod.ler(sideload_mod.caminho_padrao(origem))
    if args.json:
        doc = catalogo(pacotes)
        if terceiros:
            doc["sideload"] = terceiros
        print(json.dumps(doc, indent=2, ensure_ascii=False))
        return 0
    if not pacotes and not terceiros:
        print(f"nenhum .giochi em '{args.src}'", file=sys.stderr)
        return 0
    for p in pacotes:
        if p.ok:
            # `origem` e' o que impede um pacote sem `.sig` de aparecer com o
            # mesmo selo de um pacote da loja (issue #2, pedido 3).
            print(f"  {p.titulo:28s} {str(p.meta.get('version', '')):8s} "
                  f"{str(p.meta.get('runtime', '')):10s} "
                  f"{p.tamanho // 1024:6d} KB  "
                  f"{'loja' if p.assinado else 'SIDELOAD (sem .sig)'}")
        else:
            print(f"  {p.caminho.name:28s} RECUSADO: {p.motivo}")
    for t in terceiros:
        print(f"  {t['titulo']:28s} {'':8s} {'':10s} "
              f"{t['tamanho_bytes'] // 1024:6d} KB  "
              f"TERCEIRO (sem .sig) -> {t['destino']}")
    if terceiros:
        print("\n  baixe com: giochi-store terceiros --src "
              f"{args.src}" + ("" if len(terceiros) == 1
                                else " --id " + terceiros[0]["id"]))
    return 0


def _saida_utf8() -> None:
    """Forca UTF-8 em stdout/stderr.

    ## Por que isto e necessario, e nao "detalhe de Windows"

    No Windows, quando a saida e um **pipe** (redirecionamento, `| tee`, o CI),
    o Python usa o encoding do locale — `cp1252` num Windows pt-BR/en-US — e nao
    UTF-8. O resultado medido:

        $ PYTHONIOENCODING=cp1252 giochi-forge check --device x55 --project ...
        Compat?vel          <- o "i" acentuado virou um byte cp1252

    Isso quebrou o job de Windows do `pc-apps.yml`: o passo comparava a saida com
    "Compatível" em UTF-8 e nao achava. Mas o defeito e do produto antes de ser
    do CI — o usuario no Windows leria `Compat?vel`.

    `reconfigure` existe desde o Python 3.7; o piso declarado e 3.9.
    `errors="replace"` em vez de deixar estourar: um caracter estranho num nome
    de jogo nao pode derrubar a ferramenta.
    """
    for fluxo in (sys.stdout, sys.stderr):
        if hasattr(fluxo, "reconfigure"):
            try:
                fluxo.reconfigure(encoding="utf-8", errors="replace")
            except (ValueError, OSError):  # stdout fechado, por exemplo
                pass


def main(argv: list[str] | None = None) -> int:
    _saida_utf8()
    ap = argparse.ArgumentParser(
        prog="giochi-store",
        description="Catalogo e instalacao da Loja (lado PC). "
                    "O console nao empacota nem assina nada.")
    sub = ap.add_subparsers(dest="cmd", required=True)

    c = sub.add_parser("catalogo", help="gera store.json + news.json")
    c.add_argument("--src", required=True, help="pasta com os .giochi")
    c.add_argument("--out", required=True,
                   help="destino (ex.: /media/eu/GIOCHI_USER/.cache)")
    c.add_argument("--sideload", default=None,
                   help="manifesto de artefatos de terceiro "
                        "(padrao: sideload.json ao lado dos pacotes)")
    c.add_argument("--dry-run", action="store_true")
    c.set_defaults(func=cmd_catalogo)

    i = sub.add_parser("instalar", help="copia para GIOCHI_USER/games")
    i.add_argument("--src", required=True)
    i.add_argument("--games", default=None,
                   help="caminho explicito; sem ele, descobre cartao ou MTP")
    i.add_argument("--preferir", choices=("cartao", "mtp"), default=None,
                   help="com dois destinos, qual usar")
    i.add_argument("--aceitar-sideload", action="store_true",
                   help="copia tambem pacote sem .sig (sideload explicito)")
    i.add_argument("--dry-run", action="store_true")
    i.set_defaults(func=cmd_instalar)

    e = sub.add_parser("espaco",
                       help="espaco livre em /user (a particao de dados)")
    e.add_argument("--games", default=None,
                   help="caminho explicito; sem ele, descobre cartao ou MTP")
    e.add_argument("--preferir", choices=("cartao", "mtp"), default=None)
    e.set_defaults(func=cmd_espaco)

    d = sub.add_parser("destinos", help="onde o console esta' visivel")
    d.add_argument("--preferir", choices=("cartao", "mtp"), default=None)
    d.set_defaults(func=cmd_destinos)

    o = sub.add_parser(
        "obter", help="resolve o build aarch64 de uma lista de repositorios")
    o.add_argument("--apps-json", required=True,
                   help="lista no formato do GithubLauncher, ou lista de owner/repo")
    o.add_argument("--out", help="onde gravar os arquivos baixados (com --baixar)")
    o.add_argument("--baixar", action="store_true",
                   help="baixa de verdade (sem isto, so' mostra o que escolheria)")
    o.add_argument("--token", help="token do GitHub (ou GITHUB_TOKEN)")
    o.set_defaults(func=cmd_obter)

    t = sub.add_parser(
        "terceiros",
        help="baixa e extrai um artefato do sideload.json (o PortMaster, por ex.)")
    t.add_argument("--src", default=None,
                   help="pasta com o sideload.json (ou use --sideload)")
    t.add_argument("--sideload", default=None,
                   help="manifesto explicito; padrao: sideload.json em --src")
    t.add_argument("--id", default=None,
                   help="so' este item (padrao: todos os do manifesto)")
    t.add_argument("--ponto", default=None,
                   help="raiz de destino (padrao: descobre cartao/MTP)")
    t.add_argument("--listar", action="store_true",
                   help="mostra o que o manifesto declara, sem baixar nada")
    t.set_defaults(func=cmd_terceiros)

    m = sub.add_parser(
        "emuladores",
        help="lista/baixa/extrai emuladores de terceiro (RetroArch, PPSSPP, cores)")
    m.add_argument("--listar", action="store_true",
                   help="mostra o catalogo sem baixar nada")
    m.add_argument("--id", default=None,
                   help="um item do catalogo (ex.: retroarch, ppsspp, nds)")
    m.add_argument("--ponto", default=None,
                   help="raiz de /user (cartao montado): extrai no layout do aparelho")
    m.add_argument("--destino", default=None,
                   help="pasta local: baixa o pacote cru (+ .sha256) para enviar ao console")
    m.add_argument("--arquivo", default=None,
                   help="usa um pacote local no lugar da URL (mesma conferencia de sha256)")
    m.add_argument("--manifesto", default=None,
                   help="catalogo alternativo (padrao: o que viaja no pacote)")
    m.add_argument("--json", action="store_true")
    m.set_defaults(func=cmd_emuladores)

    l = sub.add_parser("listar", help="mostra o catalogo em texto")
    l.add_argument("--src", required=True)
    l.add_argument("--json", action="store_true")
    l.set_defaults(func=cmd_listar)

    args = ap.parse_args(argv)
    return args.func(args)


# `python3 -m giochi_store.cli` importava o módulo e **não chamava nada**: o
# processo saía com 0 sem fazer o que foi pedido. Medido em 01/12/2026, dentro do
# `aparelho.sh portmaster` — o `if !` do shell viu sucesso, tentou usar um arquivo
# que nunca foi baixado e a mensagem culpou o manifesto. Um comando que aceita
# argumentos e não age é a pior forma de errar: o código de saída diz "ok".
if __name__ == "__main__":
    sys.exit(main())
