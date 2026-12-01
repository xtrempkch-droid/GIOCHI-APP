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

## Dependência do perfil do aparelho

A store compara o `forge.json` de cada app com o `device_profile.json` publicado
pelo Giochi System. Enquanto esse perfil não existir, a verificação de
compatibilidade não tem com o que comparar.
