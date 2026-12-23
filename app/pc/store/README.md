# Giochi Store

Loja de apps: instala, atualiza e remove pacotes `.giochi`, checando
compatibilidade com o aparelho antes de instalar.

- **Runtime:** `native` (Python)
- **Origem:** `apps/store/` no antecessor `GIOCHI-KONSOL-OS`
- **Entrypoint:** `bin/giochi-store`

## Estado

Implementado em `src/giochi_store/` e coberto por `tests/store/`: catálogo,
espaço em `/user`, `sideload` e a cópia para o console/cartão. O `.pyz` é
gerado por `scripts/empacotar-pc.mjs`.

## Sideload

Artefato de terceiro não é assinado pela Giochi e não pode aparecer como
conteúdo da loja. Ele é declarado em um `sideload.json` ao lado dos pacotes
(`dist/pacotes/` por padrão) e sai em uma chave separada do `store.json`.
`instalar` recusa pacote sem `.sig` de 64 bytes a menos que se passe
`--aceitar-sideload`.

O PortMaster é o caso concreto e está declarado, com URL e SHA-256 medidos, em
[`sideload.exemplo.json`](sideload.exemplo.json) — copie para
`dist/pacotes/sideload.json` quando montar a pasta de pacotes. O formato e as
recusas estão em [docs/portmaster.md](../../../docs/portmaster.md) §7.1.

## Emuladores de terceiro

O Giochi System suporta RetroArch (`giochi-retro`), PPSSPP (`giochi-psp`) e
cores libretro (`giochi-ds`, `giochi-dc`, `giochi-scummvm`, `giochi-ps2`,
`giochi-3ds` e o Core Downloader). São GPL/MPL e moram em `/user`, fora da imagem
assinada. O catálogo viaja no `.pyz` em
[`src/giochi_store/emuladores.json`](src/giochi_store/emuladores.json) e cada
item tem URL https, tamanho, sha256, marcador ELF64 aarch64 e a ferramenta do
console que instala:

```bash
giochi-store emuladores --listar
giochi-store emuladores --id retroarch --destino /tmp/emu   # pacote cru + .sha256
giochi-store emuladores --id retroarch --ponto /media/$USER/GIOCHI_USER  # extrai no layout de /user
bash scripts/aparelho.sh emulador retroarch                 # instala no console por SSH
bash scripts/aparelho.sh emuladores                         # catálogo + estado em /user
```

O download confere tamanho e sha256 antes de instalar; `--arquivo <local>`
troca a URL por um pacote local e passa pela **mesma** conferência. Para o
cartão (`--ponto`), a árvore é extraída em `/user`, mas o mapa do controle e as
opções (como o `.opt` do melonDS) são escritos pelas ferramentas do aparelho
(`giochi-retro --controle`, `giochi-psp --controle`, `giochi-ds --instalar`) —
use o `aparelho.sh emulador` quando o console estiver acessível. Os pacotes
`dc` e `3ds` já trazem `retroarch/cores/` no tar e são extraídos na raiz de
`/user`; `scummvm`/`ps2` são zips de core extraídos em `retroarch/cores`.

## itch.io como fonte

`giochi_store.itch` lê a **biblioteca do usuário** no itch.io (`/my-games` e
`/games/:id/uploads`), filtra o que o console roda (`linux` + `arm64`) e devolve
a URL assinada do upload. A compra acontece no itch; o nosso valor é padronizar
o `.giochi` e instalar em `/user`.

Duas escolhas que são contrato:

- **a chave é do usuário**, usada na requisição e não guardada — não somos
  revendedores, e credencial de terceiro em disco sem cofre é pior que pedir de
  novo;
- **o filtro é por plataforma e arquitetura**: o console não emula (ADR-13), e
  importar um build x86-64 daria "instalou e não abre". O que fica de fora
  aparece na interface **com o nome**, não desaparece.

O que ainda falta é converter o `.zip` em `.giochi` e decidir o selo: conteúdo
de terceiro empacotado por nós não leva o `.sig` da Giochi.

## Dependência do perfil do aparelho

A store compara o `forge.json` de cada app com o `device_profile.json` publicado
pelo Giochi System. Enquanto esse perfil não existir, a verificação de
compatibilidade não tem com o que comparar.
