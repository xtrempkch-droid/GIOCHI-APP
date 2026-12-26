# Home: carrossel, driver de vídeo e log do launcher

> Entregue em 24/12/2026. Verificado no PC com `--dump-frame`,
> `verificar-telas.mjs`, `verificar-capas.mjs` e testes Rust; **não medido no
> X55** (o aparelho não estava acessível nesta rodada).

## 1. O carrossel duplicado

O sintoma era o mesmo jogo aparecer duas vezes na Home (uma cópia com capa e
outra sem, ou duas cópias espelhadas quando o catálogo tinha menos de cinco
jogos).

A causa estava em `core/src/carrossel3d.rs::cena` e em
`views/telas.rs::home_cartoes`: para catálogo pequeno, a janela circular
(`selecionado ± 2`) repetia o índice com `rem_euclid` e o desenho colocava a
posição pelo **índice cru** (`(indice - camera.x) * ESPACO`), não pelo
deslocamento no anel. Com 3 ou 4 jogos o mesmo cartão era projetado duas vezes,
em posições ligeiramente diferentes; o 2D desenhava os dois vizinhos mesmo
quando `n == 2` (o mesmo jogo dos dois lados).

Correção:

- a cena 3D percorre os deslocamentos por proximidade (`0, +1, -1, +2, -2`),
  descarta índice já visto e posiciona cada cartão pela **cópia mais próxima no
  anel** em relação à câmera (`delta`), com empate exato (`total/2`) mantido no
  lado pedido pelo deslocamento;
- no 2D, com dois jogos só há um vizinho desenhado (com um jogo, nenhum).

Testes novos em `core/src/carrossel3d.rs`: lista de 1..5 sem repetição e o
último item aparecendo à esquerda do primeiro (volta do anel), em vez de sumir.

## 2. Carrossel: últimos abertos × mais jogados

`State::home_games()` deriva a lista da Home a partir do catálogo:

- **Recentes** (`CarrosselHome::Recentes`, padrão): até cinco jogos com
  `last_played_at > 0`, ordenados do mais recente para o mais antigo;
- **Mais jogados** (`CarrosselHome::MaisJogados`): até cinco jogos com
  `play_count > 0` (ou `hours > 0`), ordenados por aberturas, depois horas,
  depois última abertura;
- sem nenhum jogo com histórico, cai nos primeiros cinco do catálogo para a
  Home não nascer vazia num aparelho que já tem jogos.

A escolha fica em **Config › Aparência › Carrossel**, com `← →`, e persiste em
`/user/.config/giochi/home_carousel` (`recentes`/`mais-jogados`) via
`App::sync_home_carrossel`. Trocar a fonte reancora `carousel`/`focus.index`.

O histórico fica em `/user/.config/giochi/played`, texto por linha (um arquivo
JSON truncado por queda de energia invalidaria todos os jogos; uma linha
corrompida aqui é ignorada):

```text
slug<TAB>ultima_abertura_unix<TAB>aberturas<TAB>segundos
```

`historico.rs` grava a abertura antes de lançar e soma a duração quando o filho
termina (`main.rs`, nos dois launchers). O detalhe do jogo passa a mostrar
horas e a data UTC (`YYYY-MM-DD`). O filtro **Recentes** da Biblioteca também
ordena por `last_played_at` quando há histórico, mantendo a ordem do catálogo
quando todos são zero.

Para a verificação de quadro, `GIOCHI_SEM_HISTORICO=1` faz `Historico::carregar`
devolver vazio nos dois lados (aparelho e referência do PC); sem isso o
histórico real do console mudaria a Home e reprovaria um desenho correto. Os
scripts `aparelho.sh verificar`, `verificar-capas.mjs`, `verificar-telas.mjs` e
`verificar-star-dust.sh` passam a variável.

## 3. Driver de GPU em Config › Sistema

A linha nova (`Config › Sistema › Driver de vídeo`) alterna, com `← →`, entre
os drivers de GPU do aparelho:

| valor | id gravado | quando existe |
| --- | --- | --- |
| Panfrost | `panfrost` | imagem padrão (Mesa/panfrost embutido no kernel) |
| libmali (experimental) | `libmali` | imagem compilada com `GIOCHI_WITH_LIBMALI=1` (blob da ARM, GLES 3.2, `mali_kbase`) |

O driver é escolhido **no build do sistema**: em 27/12/2026 o GIOCHI-SYSTEM
implementou o modo experimental `GIOCHI_WITH_LIBMALI=1` (`config/libmali.json`,
`S16mali`, `mali_kbase.ko`, `libmali.so.1` + links de EGL/GLES/GBM e o marcador
`/etc/giochi/gpu-libmali`; `config/libmali-kernel.fragment` desliga
`CONFIG_DRM_PANFROST` porque os dois disputam o mesmo nó `gpu@…`). Os dois
stacks **não convivem no mesmo kernel** — não há como trocar o driver em tempo
de execução.

Por isso o `ui-sdl/src/gpu.rs` (compartilhado com o Star Dust por `#[path]`):

- **detecta a imagem**: marcador `/etc/giochi/gpu-libmali` presente → libmali;
  senão driver do nó de render/`/sys/bus/platform/drivers/panfrost` → Panfrost;
  nem um nem outro (PC de desenvolvimento, `amdgpu`) → `None`, e a preferência
  fica livre para diagnóstico e fotos;
- **no boot** (`gpu::preparar_inicial`, antes da janela), no modo libmali,
  garante o `mali_kbase` chamando `/etc/init.d/S16mali start` quando
  `/dev/mali0` ainda não existe (o script do sistema é idempotente) e registra
  no log a versão/GL lidas do marcador; na imagem padrão só registra
  `driver de vídeo: panfrost (panfrost atual)`. Se a preferência salva apontava
  para o driver que a imagem não tem, o arquivo é alinhado com o driver
  efetivo (o próximo boot não repete o aviso);
- **valida a escolha** (`gpu::pode_selecionar` em `App::sync_driver_video`, nos
  dois launchers): escolher o driver que a imagem não tem é recusado — o estado
  volta ao driver real, o popup de reinício sai (o reducer o empilhou junto com
  a troca) e um toast traduzido (`ToastDriverIndisponivel`) explica que o build
  do sistema escolhe o driver. Gravar a preferência aí faria o próximo boot
  ignorá-la em silêncio.

`DriverVideo` vive no núcleo (`core/src/state.rs`); o `ui-sdl` persiste em
`/user/.config/giochi/video_driver` (`carregar_driver_salvo`/`salvar_driver`) e
aplica em `gpu.rs`. `panfrost-experimental`/`experimental` (id antigo da reserva)
continuam aceitos na leitura e viram `libmali`.

`/user/.config/giochi/render` (`auto`/`software`/`opengles2`) continua sendo o
**outro** seletor — o backend do SDL, usado como botão de pânico por
`--render`/`GIOCHI_RENDER`/`GIOCHI_GLES` (§6.12 do `AGENTS.md`). A linha de
Config não mexe nele.

Quando a escolha é permitida (o driver da imagem, ou no PC sem GPU
panfrost/libmali), o reducer empilha `Overlay::AvisoReinicio`, um modal com:

- título e corpo traduzidos nos dez idiomas (`RestartTitle`, `RestartBody` com o
  nome do driver escolhido);
- botão `AvisoOk` tocável e fechamento por `A` ou `B`.

Fechar devolve o foco para a própria linha do driver
(`desempilhar` em `reduce/telas.rs`). Se a gravação falhar (por exemplo, `/user`
não montado), o log avisa e a escolha vale até o próximo boot, como já acontece
com idioma e tema. A tela de diagnóstico `aviso-driver` força o `libmali` para
fotografar o popup.

## 4. Log persistente do launcher

O `giochi-init` inicia o launcher direto; o `stderr` dele ia para a serial, que
ninguém vê com o aparelho na mão. "O launcher reinicia sozinho" podia ser:

- retorno normal de um jogo/app (o `main` reabre a janela);
- revisão do catálogo a cada 2 s (não reinicia o processo);
- queda do processo, com o `giochi-init` subindo outro;
- `SIGTERM` do `giochi-ports` para devolver a interface.

Agora `ui-sdl/src/log.rs` (compartilhado com o Star Dust por `#[path]`) grava:

- `/user/.giochi/launcher.log` (ou `GIOCHI_LOG=<caminho>`), com rotação em
  64 KiB para `.1`, igual ao `init.log` do sistema;
- todas as linhas que antes iam para `eprintln!` passam por
  `log::registrar!` (o `stderr` continua recebendo a mesma linha, com
  `[segundos desde o início]`);
- banner de início com pid, args e caminho do log; hook de pânico grava
  `PANICO: ...`; linha de encerramento no fim do laço;
- eventos explícitos: driver efetivo (`driver de vídeo: panfrost (panfrost
  atual)` ou `driver de vídeo: libmali (experimental) — versão, GL, hardware
  (imagem GIOCHI_WITH_LIBMALI=1)`), `libmali: /dev/mali0 ausente — chamando
  ... S16mali start`, `aviso: driver de vídeo <id> não está nesta imagem —
  mantendo <id>`, `driver de vídeo: antigo -> novo`, fonte do carrossel,
  `catálogo: assinatura mudou — revisando (sem reiniciar o launcher)`,
  `lançamento: ...`, `sessão: <slug> terminou (status ...)`,
  `sessão: <slug> durou Ns — voltando à interface`.

`bash scripts/aparelho.sh log` mostra, em seções:

1. `/user/.giochi/launcher.log` (últimas 80 linhas);
2. `/user/.giochi/init.log` do supervisor (status de cada saída e cota);
3. `/run/giochi/launcher-parado`, se o supervisor desistiu;
4. `/tmp/giochi.log`, só quando `subir` iniciou manualmente sem `giochi-init`.

Assim a pergunta "reiniciou ou estava procurando programas?" vira leitura
direta: revisão de catálogo registra "sem reiniciar o launcher"; retorno de jogo
registra a sessão e a reabertura; processo novo aparece como outro banner com
pid diferente, e o motivo da queda está no `init.log`/`PANICO`.

## 5. Verificação (PC e X55)

PC:

- `bash scripts/compilar-launcher.sh --testes`: 460 testes (254 ui-sdl + 206
  core);
- `cargo test --workspace` no Star Dust: 249 testes;
- `cargo clippy --all-targets -- -D warnings` nos dois apps: sem avisos;
- `node scripts/verificar-telas.mjs`: 15 telas (inclui `sistema` e
  `aviso-driver`) × 3 tamanhos, todas cabendo;
- `node scripts/verificar-capas.mjs`: Home 2D/3D, Biblioteca, Apps e 11
  emuladores;
- log com `GIOCHI_LOG=/tmp/...`: banner, backend, catálogo, driver, histórico,
  lançamento de jogo falso e retorno registrados; rotação para `.1` conferida;
- `gpu.rs`: detecção do driver da imagem pelos três caminhos (marcador libmali,
  `panfrost` em `/sys/bus/platform/drivers/panfrost` ou pelo symlink do nó de
  render, PC sem GPU), leitura do marcador, boot em imagem libmali chamando
  `S16mali start` uma vez e não repetindo com `/dev/mali0` presente, boot em
  imagem panfrost sem chamar script, `S16mali` que falha sem impedir o boot, e
  `pode_selecionar` aceitando só o driver da imagem (livre no PC).

**X55 (`main-d78628bf`, 24/12/2026):** binários arm64 do launcher e do Star Dust
instalados por `aparelho.sh instalar` / `compilar-launcher-arm64.sh --instalar`
com sha256 conferido; `aparelho.sh verificar` no launcher em execução deu
**99,9 %** contra a referência do PC (4 jogos na Home, sem cartão repetido),
0 falha de página da GPU e `opengles2` em 20 quadros.

- **driver de vídeo** (24/12, antes do libmali — o id `panfrost-experimental`
  virou `libmali`): `--tela sistema --foco conteudo:2 --teclas right` no
  X55 escreveu `/user/.config/giochi/video_driver` = `panfrost-experimental`,
  logou `driver de vídeo: panfrost -> panfrost-experimental (... reinício
  necessário ...)` e levou o foco a `AvisoAcao`; a execução seguinte leu
  `panfrost-experimental` do cartão, e o toque inverso gravou `panfrost`. O
  popup (`--tela aviso-driver`) foi fotografado no aparelho e fecha em `A`/`B`.
- **histórico**: jogo temporário em `/user/games` foi detectado com o launcher
  aberto (`catálogo: assinatura mudou — revisando (sem reiniciar o launcher)` /
  `entrou o jogo`), o lançamento gravou `/user/.config/giochi/played` e logou
  `sessão: teste-historico terminou (status 0)` e `durou 0s — voltando à
  interface`; a remoção logou `saiu o jogo`. Os arquivos de teste foram
  apagados depois.
- **log**: `/user/.giochi/launcher.log` é escrito pelo launcher em execução, com
  banner, driver, ports, emuladores, catálogo, revisão e sessão; a revisão
  duplicava `ports: ports:` / `emuladores: emuladores:` (o resumo já traz o
  prefixo) e foi corrigida.

**Não medido:** toque físico no popup (usado `--teclas` e `--tela`) e um ciclo
de reboot real (driver e histórico foram escritos e relidos do cartão, não
depois de desligar).

**libmali experimental (26/12/2026):** o `panfrost-experimental` reservado virou
`libmali` — o driver experimental de verdade do GIOCHI-SYSTEM, escolhido no
build com `GIOCHI_WITH_LIBMALI=1`. Em 26/12/2026 foi medido no PC com `--tela
sistema --foco conteudo:2 --teclas right`: sem GPU panfrost/libmali (o PC tem
`amdgpu`), a escolha continua livre e o popup abre em `AvisoAcao`; no X55
(imagem `main-d78628bf`, panfrost), o boot registrou `driver de vídeo: panfrost
(panfrost atual)` e a seleção de `libmali (experimental)` foi **recusada** com
o toast `O driver libmali (experimental) não está nesta imagem — o build do
sistema escolhe o driver de GPU` e o foco voltou à linha, sem gravar
`/user/.config/giochi/video_driver`. **Não medido em hardware:** uma imagem
compilada com `GIOCHI_WITH_LIBMALI=1` (build completo + boot + `/dev/mali0`) —
o próprio GIOCHI-SYSTEM ainda não mediu esse modo em hardware; o launcher está
pronto para ele pelos testes de `gpu.rs` (marcador, `S16mali start`, log).
