#!/usr/bin/env python3
"""Indexa a lista de ports do PortMaster para uso **offline**.

## Por que este arquivo existe

Medido no X55 em 02/12/2026: a aba de ports vinha vazia. Não era defeito de
caminho — `config/020_portmaster.source.json` tinha `"data": {}` e
`"last_checked": null`, ou seja, a lista **nunca foi baixada**. Ela é remota:

    "url": "https://github.com/PortsMaster/PortMaster-New/releases/latest/download/ports.json"

E o console não tem internet (§7.4 do `portmaster.md`). O `source/base.py:45-49`
decide o que fazer nesse caso:

    if not self.hm.config['no-check'] and not self.hm.config['offline']:
        self.auto_update()      # baixa
    else:
        self.load()             # usa o cache

`load()` lê `config['data']`; vazio, lista vazia. **Com o cache preenchido, a
lista aparece sem rede** — medido: 1526 ports, e a GUI desenha (6 descritores
de `/dev/drm`, 0 erros).

## Por que isto não reimplementa a regra deles

A transformação de `ports.json` em `{ports, utils, data, info}` é deles, e mora
em `harbourmaster/source/portmaster.py:40-160`. Este script chama **as funções
deles** (`name_cleaner`, `port_info_load`, `is_safe_file_name`) e repete o laço
de `update()` sem a parte de rede — porque a rede é justamente o que falta.

O que fica de fora, e é honesto dizer: `_update_images` (as capas) e a escrita
de `runtimes_info`. Sem rede, sem imagem. O `last_checked` é gravado para o
PortMaster não tentar de novo no próximo `load()`.

## Quando ele diverge

Se o PortMaster mudar o laço de `update()`, este arquivo envelhece. A defesa é
o teste `tests/pm-lista.test.mjs`, que confere o formato de saída, e a nota no
`docs/portmaster.md` §7.6 dizendo contra qual versão ele foi escrito
(`2026.11.17-0700`).
"""

from __future__ import annotations

import datetime
import json
import sys
from pathlib import Path

# `VERSION` do `SourcePortMaster` (`source/portmaster.py`), não do app: o
# `base.py:34-36` compara `config['version']` com ele para decidir se o cache
# está velho ("Cache out of date.").
VERSAO_DO_CACHE = 5


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print("uso: pm-lista.py <ports.json> <source.json>", file=sys.stderr)
        return 2
    bruto = Path(argv[1])
    destino = Path(argv[2])
    if not bruto.is_file():
        print(f"não achei {bruto}", file=sys.stderr)
        return 2

    # As funções são deles — importadas, não copiadas.
    from harbourmaster.info import is_safe_file_name, port_info_load
    from harbourmaster.util.text import name_cleaner

    dados = json.loads(bruto.read_text(encoding="utf-8"))
    ports_bruto = dados.get("ports") if isinstance(dados, dict) else None
    utils_bruto = dados.get("utils") if isinstance(dados, dict) else None
    if not isinstance(ports_bruto, dict) or not isinstance(utils_bruto, dict):
        print("ports.json sem 'ports'/'utils' — não é o arquivo deles", file=sys.stderr)
        return 2

    info: dict = {}
    data: dict = {}
    ports: list[str] = []
    utils: list[str] = []

    for chave, bruto_item in ports_bruto.items():
        if not isinstance(bruto_item, dict) or not is_safe_file_name(chave):
            continue
        ativo = port_info_load(bruto_item, source_name=f"ports.json: {chave}")
        if ativo is None:
            continue
        if "url" not in ativo.get("source", {}):
            continue
        if ativo["name"] is None:
            ativo["name"] = chave
        nome = name_cleaner(chave)
        data[nome] = {
            "name": ativo["name"],
            "size": ativo["source"].get("size", 0),
            "md5": ativo["source"].get("md5"),
            "url": ativo["source"]["url"],
        }
        info[nome] = ativo
        ports.append(nome)

    for chave, bruto_item in utils_bruto.items():
        if (
            not isinstance(bruto_item, dict)
            or not is_safe_file_name(chave)
            or not isinstance(bruto_item.get("url"), str)
            or not isinstance(bruto_item.get("name", ""), str)
        ):
            continue
        nome = name_cleaner(chave)
        data[nome] = {
            "name": bruto_item.get("name", chave),
            "size": bruto_item.get("size", 0),
            "md5": bruto_item.get("md5"),
            "url": bruto_item["url"],
        }
        # A regra deles: `images.zip` e `portmaster.zip` não viram "util"
        # listado, mas continuam em `data` (`portmaster.py:143-145`).
        if chave.lower() in ("images.zip", "portmaster.zip"):
            continue
        utils.append(nome)

    if not destino.is_file():
        print(f"não achei {destino}", file=sys.stderr)
        return 2
    config = json.loads(destino.read_text(encoding="utf-8"))
    config["data"] = {"ports": ports, "utils": utils, "data": data, "info": info}
    config["version"] = VERSAO_DO_CACHE
    config["last_checked"] = datetime.datetime.now().isoformat()
    destino.write_text(json.dumps(config, indent=4), encoding="utf-8")

    print(f"ports: {len(ports)} · utils: {len(utils)} · info: {len(info)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
