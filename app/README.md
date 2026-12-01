# Os apps — o que roda onde

Duas perguntas decidem tudo neste diretório, e a resposta está **antes** de
qualquer código:

| | **Roda no computador** | **Roda no aparelho** |
| --- | --- | --- |
| onde instala | no PC do usuário | cartão do console |
| como chega lá | instalador/Release | **`.giochi`** (a imagem ou a loja) |
| quem usa | a pessoa, com mouse e teclado | a pessoa, com o controle |
| `target` no `apps.json` | `pc` | `device` |
| `distribution` | `host` | `image` (vem na imagem) ou `store` (instalada em `/user`) |
| `arch` | `x86_64`, `arm64` ou `any` | `aarch64` |

> **O `distribution` sozinho engana.** `store` significa **aparelho**, não
> "programa da loja". Por isso existe `target`: ele é o eixo "onde roda", e a
> pasta, o `target` e o `distribution` não podem discordar — o validador recusa
> (`indice_target_incoerente`).

## Programas do computador (`target: pc`)

| app | o que faz | artefato |
| --- | --- | --- |
| [`painel`](painel/) | interface local: classifica, empacota e **envia** para o console | `giochi-painel.pyz` |
| [`forge`](forge/) | classifica e empacota apps em `.giochi` | `giochi-forge.pyz` |
| [`store`](store/) | baixa, confere e copia `.giochi` para o cartão/MTP | `giochi-store.pyz` |
| [`loja`](loja/) | loja nativa (Rust + SDL2) | binário por sistema |

Os três primeiros são **Python puro, sem dependência de terceiro**, e saem como
**um** `.pyz` + `.sh` + `.cmd`: o mesmo arquivo em Windows, macOS e Linux. O CI
**executa** os três em cada sistema, não só empacota.

## Programas do aparelho (`target: device`)

| app | o que faz |
| --- | --- |
| [`launcher`](launcher/) | a interface do console |
| [`launcher-star-dust`](launcher-star-dust/) | o launcher com efeitos |
| [`launcher-teste`](launcher-teste/) | o mesmo desenho sobre a GIOCHI-ENGINE (banco de prova) |
| [`musica`](musica/) | tocador de música |

Estes vão para a imagem ou para `/user` pela loja, e o usuário nunca os instala
à mão: ele liga o aparelho.

## Como distinguir sem ler nada disso

- **`.pyz` / `.exe` / binário de PC** → roda no computador.
- **`.giochi`** → vai para o console; é o único formato que o aparelho instala.
- **Pasta em `app/pc/`** → computador. **Pasta em `app/device/`** → aparelho.
  (A divisão física está aprovada e é a próxima migração; hoje as pastas são
  planas e o `target` no `apps.json` é a fonte.)

## E no celular?

Não hoje. O `.pyz` exige Python instalado, e o `loja` é binário de desktop.
O caminho barato para Android e iOS é a **mesma interface web** do `painel`,
aberta no navegador — ela já é HTML/CSS/JS e não depende de Qt nem de toolkit
nativo. O limite é honesto: sem um backend local no celular, ele **consulta**
mas não instala. Detalhe em [docs/pc.md](../docs/pc.md).
