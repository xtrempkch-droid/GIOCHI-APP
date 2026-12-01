# Adicionar um app

## 0. Decida onde ele roda

A primeira pergunta não é técnica: **o app roda no computador ou no console?**

| Roda em | Pasta | `target` | `distribution` |
| --- | --- | --- | --- |
| **computador** (usa mouse/teclado, envia para o aparelho) | `app/pc/<slug>/` | `pc` | `host` |
| **console** (a pessoa usa o controle) | `app/device/<slug>/` | `device` | `image` (na imagem) ou `store` (instalada em `/user`) |

O validador **recusa** a combinação incoerente: `target: pc` com
`distribution: image` reprova com `indice_target_incoerente`. A tabela completa
— com os oito apps que existem — está em [app/README.md](../app/README.md).

## 1. Copie o template

```bash
# app de console:
cp -r app/_template app/device/meu-app
# app de computador:
cp -r app/_template app/pc/meu-app
```

O nome da pasta é o `id` do app: minúsculas, números e hífen. `Meu App` e
`meu_app` são rejeitados pelo validador.

**Registre com o mesmo caminho.** O `folder` do `apps.json` é relativo a `app/` e
**inclui** a árvore; o validador reprova pasta sem registro
(`app_nao_registrado`) e registro sem pasta (`pasta_registrada_ausente`):

```json
{ "id": "meu-app", "folder": "device/meu-app", "runtime": "native",
  "status": "scaffold", "distribution": "image", "target": "device" }
```

Grupo não precisa — e não deve — ter `metadata.json` próprio: pasta com o arquivo
é app, e um grupo que se declara app vira um app quebrado.

## 2. Preencha o `metadata.json`

```json
{
  "title": "Meu App",
  "developer": "Seu Nome",
  "version": "1.0.0",
  "arch": "aarch64",
  "runtime": "native",
  "entrypoint": "bin/meu-app",
  "releaseYear": 2026,
  "category": "Ferramenta",
  "kind": "app"
}
```

Campos obrigatórios: `title`, `developer`, `version`, `arch`, `runtime`,
`entrypoint` — e **`kind`** para app de imagem que não é tema. Nenhum campo fora
do schema é aceito — ver [metadata.md](metadata.md).

**`kind` é o que põe o cartão na aba certa.** `"app"` vai para a aba Apps,
`"game"` para a Home/Jogos. Ausente vale `"game"` — compatibilidade com todo
pacote anterior a 15/11/2026 —, então esquecer o campo faz um app novo aparecer
no carrossel de jogos, sem aviso e sem erro. O validador reprova
(`kind_ausente`) exatamente por isso.

O campo também decide **em que raiz** o pacote instala:
`/opt/giochi/games` × `/opt/giochi/apps`, `/user/games` × `/user/apps`. A
detecção do launcher varre as quatro, mas a declaração vence o lugar: um pacote
na raiz errada aparece na aba certa com um aviso no log.

`releaseYear` e `category` são opcionais, mas **coloque os dois**: são o ano e o
gênero que aparecem no cartão. Sem o ano a UI mostra `—`; sem o gênero, mostra
"Aplicativo". O `developer` daqui é o mesmo fabricante que a ficha exibe.

Depois de instalar, publique o catálogo:

```bash
bash scripts/aparelho.sh catalogo
```

Desde 15/11/2026 o launcher **detecta** o que está no disco, então copiar a pasta
com o `metadata.json` já faz o app aparecer. O índice continua valendo para o que
estiver fora das quatro raízes (cartão montado noutro caminho) e é o que
`aparelho.sh catalogo` publica conferindo cada `entrypoint` no aparelho.

## 3. Coloque o executável em `bin/`

`entrypoint` precisa apontar para um arquivo que **existe** dentro de `bin/`.

```bash
mkdir -p app/device/meu-app/bin
chmod +x app/device/meu-app/bin/meu-app
```

O validador confere que o arquivo existe. Ele **não** confere se o binário roda no
aparelho — isso só se descobre no hardware.

## 4. Declare os requisitos em `forge.json`

Opcional, mas recomendado: sem ele o sistema assume os defaults (`Godot`, GLES 3,
0 MB de RAM) e pode liberar o app num aparelho que não aguenta.

```json
{
  "runtime": "native",
  "graphics_api_min": "none",
  "ram_min_mb": 32,
  "display_min_width": 640,
  "display_min_height": 480
}
```

`graphics_api_min: "none"` é para app que desenha em software (SDL2 puro). O
default continua `gles3`: omitir num app gráfico é conservador, `none` é
declaração.

Ver [forge.md](forge.md).

## 5. Adicione a capa

`capa.png` na raiz do app, **exatamente 320×320**. O validador lê o cabeçalho do
PNG e compara; imagem de tamanho errado reprova.

Corrija o tamanho antes de commitar:

```bash
# ImageMagick
magick logo-alta.png -resize 320x320! app/device/meu-app/capa.png
```

O logo em alta resolução fica em `assets/`, que **não** entra no pacote.

## 6. Escreva o `README.md` do app

Obrigatório na prática: é o que alguém lê daqui a seis meses. Diga o que o app é,
como rodar e o que ainda falta.

## 7. Valide e commite

```bash
node scripts/validate-app.mjs app/device/meu-app
node tests/run-all.mjs
```

Saída esperada: `OK: 1 app(s) válido(s).` e `23/23` nos testes.

## Erros comuns

| Código | Causa |
| --- | --- |
| `versao_invalida` | `version: "1.0"` — falta o patch, use `1.0.0` |
| `entrypoint_ausente` | `entrypoint` aponta para arquivo que você esqueceu de criar |
| `entrypoint_fora_de_bin` | caminho começando fora de `bin/` |
| `capa_dimensao` | PNG não é 320×320 |
| `campo_desconhecido` | chave inventada no `metadata.json` |
| `nome_invalido` | pasta com maiúscula, espaço ou underscore |
| `bin_ausente` | faltou a pasta `bin/` |
