# Java ME (J2ME): `.jar` e `.jad` na loja e no launcher

> O suporte de execução é do **Giochi System**: `giochi-j2me` + core
> **FreeJ2ME** (GPL-3.0-or-later) instalado em `/user/retroarch`, com
> `freej2me-lr.jar` e um Temurin JRE 17 aarch64 embutido. O detalhe e as
> medições do lado do sistema estão em `GIOCHI-SYSTEM/docs/j2me.md`.
> Este documento cobre **o que o GIOCHI-APP faz** com isso.

## 1. Na loja: o emulador é um item do catálogo

`app/pc/store/src/giochi_store/emuladores.json` ganhou o item **`j2me`**:

| campo | valor |
| --- | --- |
| id | `j2me` |
| pacote | `freej2me-aarch64-r3.tar.gz` (45 960 674 B, sha256 `7faf8e28…`; ARMv8.0, JRE 17 sem symlink/hardlink) |
| URL | release [`emuladores-2`](https://github.com/xtrempkch-droid/GIOCHI-APP/releases/tag/emuladores-2) do GIOCHI-APP |
| marcador | `retroarch/cores/freej2me_libretro.so` |
| instalador | `giochi-j2me --instalar <pacote>` |
| depende | `retroarch` |

O pacote é construído pelo GIOCHI-SYSTEM (`scripts/j2me-build.sh`,
determinístico — dois builds dão o mesmo sha256) e publicado na mesma release
dos outros emuladores. O r1 saiu na `emuladores-1`; o **r3** (30/12/2026) está
na `emuladores-2`: compilado com o toolchain ARMv8.0 (R35S + X55) e com o JRE
repacotado sem symlink/hardlink (desempacota no exFAT dos dois aparelhos).
`giochi_store.emuladores` aceita `giochi-j2me` em
`INSTALADORES`/`FERRAMENTAS`; o download continua conferindo **tamanho e
sha256** fixos.

```bash
giochi-store emuladores --listar
giochi-store emuladores --id j2me --destino /tmp/j2me     # pacote cru no PC
bash scripts/aparelho.sh emulador j2me                     # no console, por SSH
bash scripts/aparelho.sh emuladores                        # estado de todos
```

No aparelho, `aparelho.sh emulador j2me` exige `retroarch` instalado (a
dependência do catálogo), envia o tarball para `/user/.emuladores`, chama
`giochi-j2me --instalar <caminho>` (que extrai core + jar + JRE em
`/user/retroarch`) e confere com `giochi-j2me --status`.

O JRE desempacota no **primeiro `--rodar`** (~136 MB em
`/user/retroarch/.config/retroarch/system/freej2me_system/jre`), não no
`--instalar`; isso é do `bundled_jre.c` do core e está descrito no documento do
sistema.

## 2. No launcher: `.jar`/`.jad` viram cartões na aba Jogos

O `giochi-j2me --jogos` lê **arquivos avulsos** em `/user/games`,
`/user/roms/j2me` e `/user/j2me` (um nível de subpasta); o launcher lista
**pastas com `metadata.json`**. Sem uma ponte, os jogos de celular existiriam
no disco e nunca apareceriam na interface.

`app/device/launcher/crates/ui-sdl/src/j2me.rs` (compartilhado com o Star Dust
por `#[path]`) fecha a ponte, no mesmo padrão de `emuladores.rs` /
`portmaster.rs`:

- varre as três raízes, um nível de subpasta, pulando pastas com
  `metadata.json` ou a própria marca;
- `.jad` só é listado quando **não** há um `.jar` de mesmo nome na pasta (o
  critério do `giochi-j2me --jogos`); um `.jad` que aponta outro `.jar`
  continua listado e é entregue ao wrapper, que lê o `MIDlet-Jar-URL`;
- cria `/user/games/<slug>/` (slug `j2me-<nome>`, sanitizado) com:
  - `metadata.json` — `kind: "game"`, `category: "J2ME"`,
    `entrypoint: "bin/<slug>"`, título = nome do arquivo sem extensão;
  - `bin/<slug>` (0755) — `exec /usr/bin/giochi-j2me --rodar '<caminho>' "$@"`;
  - `.giochi-j2me` — a marca com o caminho de origem;
- só cria/mantém cartões quando `/user/retroarch/cores/freej2me_libretro.so`
  existe (sem o core, nada de "cartão que aparece e não abre"; os cartões
  antigos são podados);
- poda o cartão quando o arquivo de origem some; diretório sem a marca nunca é
  tocado;
- `/user/games`, `/user/roms/j2me` e `/user/j2me` entraram em
  `catalogo::raizes_para_assinatura`, então pôr/remover um `.jar` com o launcher
  aberto dispara a revisão de 2 s sem reiniciar.

O cartão é `kind: game` de propósito: a raiz `/user/games` é a de jogos e o
detector classificaria um `kind: game` em `/user/apps` como lugar errado.

```bash
# sem abrir a interface (scripts/avulsos.rs)
./app/device/launcher/target/debug/giochi-launcher --sincronizar-j2me
```

## 3. O que foi verificado (PC) e o que falta (X55)

PC, 29/12/2026:

- `bash scripts/compilar-launcher.sh --testes`: **485** testes (270 ui-sdl +
  215 core), com os testes novos de `j2me.rs` (jar/jad, par sem duplicar,
  `.jad` que aponta outro `.jar`, poda, pasta sem marca preservada, core
  ausente, apóstrofo no nome escapado) e de `atualizacao.rs`;
- `cargo test --workspace` no Star Dust: **265** testes;
- `tests/store/test_store.py`: item `j2me` presente no catálogo do pacote,
  `INSTALADORES`/`FERRAMENTAS` aceitam `giochi-j2me`;
- `bash scripts/testar-apps-pc.sh`: suíte Python completa.

**Não medido no X55** (o aparelho não foi alcançado nesta rodada):

- `aparelho.sh emulador j2me` de ponta a ponta na imagem com `giochi-j2me`;
- um jogo real aparecendo na aba Jogos e abrindo pelo `giochi-j2me --rodar`
  (fps, RAM do JVM, áudio, controle, custo do desempacotamento do JRE são as
  medições do lado do sistema que também faltam — ver
  `GIOCHI-SYSTEM/docs/j2me.md` §7);
- a revisão de 2 s ao copiar/remover um `.jar` no cartão.
