#!/usr/bin/env bash
# verificar-star-dust.sh — prova que o Star Dust desenha os efeitos, é
# determinístico, cabe no orçamento de chamadas e que **desligado ele é
# idêntico ao launcher de produção**.
#
#   bash scripts/verificar-star-dust.sh
#   bash scripts/verificar-star-dust.sh --tamanho 1280x720
#   bash scripts/verificar-star-dust.sh --tamanho 720x1280 --rotacao ccw
#
# ## Por que esta ferramenta existe
#
# "Efeito visual" é o tipo de código que parece funcionar: um quadro colorido é
# sempre um quadro colorido. As seis perguntas diferentes que precisam de
# resposta, e nenhuma se responde olhando a tela:
#
#   1. **Desenhou?**             compara com o quadro sem efeito e exige diferença.
#   2. **Determinístico?**       duas execuções dão o mesmo BMP byte a byte — sem
#                                isso `--dump-frame` não serve de referência.
#   3. **Desligado é produção?** o quadro sem efeitos tem de ser **idêntico** ao
#                                do launcher de produção. É a prova de que o
#                                clone não regrediu nada ao receber a camada.
#   4. **Cabe?**                 conta as chamadas ao backend; se crescer com o
#                                número de partículas, a batelada foi perdida.
#   5. **Cada efeito desenha?**  um de cada vez, com `GIOCHI_EFEITOS_SO`.
#   6. **Fica atrás da UI?**     a banda da varredura no centro do quadro não
#                                pode mudar um pixel do miolo do cartão.
#
# A 3 é a mais forte, e só existe porque a camada é desligável. Sem ela, "o clone
# está igual" seria afirmação.
#
# ## Relógio, bateria e temperatura congelados
#
# As três vêm do **sistema** e mudam entre duas execuções: o relógio vira o
# minuto, a temperatura oscila 1 °C. Sem congelar, a comparação byte a byte
# falharia por motivo que não é desenho — foi o que derrubou a comparação do
# X35H para 99,5 % antes de existirem estas variáveis.
set -uo pipefail

RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP="$RAIZ/app/device/launcher-star-dust"
BIN="$APP/target/release/giochi-launcher-star-dust"
PRODUCAO="$RAIZ/app/device/launcher/target/release/giochi-launcher"
TAMANHO="640x480"
ROTACAO=""

while [ $# -gt 0 ]; do
  case "$1" in
    --tamanho) TAMANHO="$2"; shift 2 ;;
    --rotacao) ROTACAO="$2"; shift 2 ;;
    -h|--ajuda) sed -n '2,3p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "argumento desconhecido: $1" >&2; exit 2 ;;
  esac
done

VERDE=$'\033[32m'; VERMELHO=$'\033[31m'; AMARELO=$'\033[33m'; NEGRITO=$'\033[1m'; ZERA=$'\033[0m'
FALHAS=0
ok()     { printf '%s  ok%s   %s\n'   "$VERDE" "$ZERA" "$*"; }
falha()  { FALHAS=$((FALHAS + 1)); printf '%sFALHA%s %s\n' "$VERMELHO" "$ZERA" "$*"; }
aviso()  { printf '%saviso%s %s\n'    "$AMARELO" "$ZERA" "$*"; }
titulo() { printf '\n%s%s%s\n'         "$NEGRITO" "$*" "$ZERA"; }

# Escolhe o binário mais recente entre `release` e `debug`.
#
# Antes daqui o caminho era `target/release` fixo, e o script comparava **um
# binário de 15/11** em 02/12/2026: o Star Dust não compilava desde a divisão do
# `views.rs` e este script dizia "camada de efeitos verificada". Um binário velho
# que passa é pior que um teste que falha — ele atesta o que ninguém construiu.
mais_recente() {
  local melhor="" m="" atual
  for atual in "$@"; do
    [ -x "$atual" ] || continue
    if [ -z "$melhor" ] || [ "$atual" -nt "$melhor" ]; then melhor="$atual"; fi
  done
  printf '%s' "$melhor"
}
BIN="$(mais_recente "$APP/target/release/giochi-launcher-star-dust" "$APP/target/debug/giochi-launcher-star-dust")"
PRODUCAO="$(mais_recente "$RAIZ/app/device/launcher/target/release/giochi-launcher" "$RAIZ/app/device/launcher/target/debug/giochi-launcher")"

[ -n "$BIN" ] || { falha "sem binário do Star Dust — rode (cd app/device/launcher-star-dust && cargo build)"; exit 1; }
[ -n "$PRODUCAO" ] || { falha "sem o launcher de produção — rode (cd app/device/launcher && cargo build)"; exit 1; }

# Fonte mais nova que o binário é medição inválida, e **falha** aqui: o sintoma
# que esta checagem existe para impedir é um OK falso, não um número torto.
desatualizado() { # <bin> <dir-de-fontes...>
  local bin="$1"; shift
  local dir novo
  for dir in "$@"; do
    novo="$(find "$dir" -name '*.rs' -not -path '*/target/*' -newer "$bin" -print -quit 2>/dev/null)"
    [ -n "$novo" ] && { printf '%s' "$novo"; return 0; }
  done
  return 1
}
if novo="$(desatualizado "$BIN" "$APP/crates" "$RAIZ/app/device/launcher/crates")"; then
  falha "fontes mais novas que o binário, e ele não foi reconstruído: ${novo#$RAIZ/}"
  echo "      o Star Dust inclui o código do launcher por \`#[path]\`, então mudar" >&2
  echo "      um dos dois exige reconstruir: (cd app/device/launcher-star-dust && cargo build)" >&2
  exit 1
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

# Sistema congelado dos dois lados: só o desenho pode diferir.
export GIOCHI_HORA_FIXA="12:00"
export GIOCHI_BATERIA_FIXA="77"
export GIOCHI_TEMPERATURA_FIXA="40"
export GIOCHI_SEM_HISTORICO="1"

desenhar() { # <destino> [flags extras...]
  local destino="$1"; shift
  SDL_VIDEODRIVER=dummy "$BIN" --tamanho "$TAMANHO" ${ROTACAO:+--rotacao "$ROTACAO"} \
    --demo --idioma en "$@" --dump-frame "$destino" >"$TMP/log" 2>&1 || {
      printf '%sFALHA%s o binário saiu com erro:\n' "$VERMELHO" "$ZERA"
      sed 's/^/  /' "$TMP/log"
      exit 1
    }
}

# Conta pixels diferentes — **lendo o cabeçalho**, não supondo o formato.
#
# A versão anterior andava de 3 em 3 bytes a partir do offset 54, o que só vale
# para BMP de 24 bpp. O `--dump-frame` grava **32 bpp** (medido: cabeçalho diz
# `1 32`), então o passo caía no meio dos pixels e a contagem virava ficção: dois
# arquivos **idênticos** (`cmp` igual) davam 372.146 "pixels diferentes", e o
# teste reprovava um desenho correto. §13 já tinha a armadilha do BMP de 32 bpp;
# esta era a segunda cópia da mesma conta, e errada.
diferentes() { # <a> <b> [limiar]
  # O limiar padrão 12 ignora ruído de antialiasing em comparações gerais. Os
  # efeitos agora ficam ATRÁS da interface: vinheta e scanlines escurecem só o
  # fundo azul, e a diferença por pixel cai para ~7 (abaixo de 12). Para
  # detectá-los a comparação é exata (limiar 0) — duas execuções com o sistema
  # congelado são determinísticas, então qualquer diferença é do efeito.
  node -e '
    const fs = require("fs");
    const [fa, fb, lim] = process.argv.slice(1);
    const limiar = lim === undefined || lim === "" ? 12 : Number(lim);
    const [a, b] = [fa, fb].map(f => fs.readFileSync(f));
    if (a.length !== b.length) { console.log(-1); process.exit(0); }
    const bpp  = a.readUInt16LE(28);
    const w    = a.readInt32LE(18);
    const h    = Math.abs(a.readInt32LE(22));
    const off  = a.readUInt32LE(10);
    const passo = bpp / 8;
    const linha = Math.floor((bpp * w + 31) / 32) * 4;
    let n = 0;
    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        const i = off + y * linha + x * passo;
        if (Math.abs(a[i]-b[i]) + Math.abs(a[i+1]-b[i+1]) + Math.abs(a[i+2]-b[i+2]) > limiar) n++;
      }
    }
    console.log(n);
  ' "$1" "$2" "${3-}"
}

# O log do launcher ganhou prefixo `[segundos]` em 24/12/2026; tirar antes de
# casar a linha mantém a régua funcionando nos dois formatos.
chamadas() { sed 's/^\[[^]]*\] //' "$TMP/log" | sed -n 's/^efeitos: \([0-9]*\) chamada.*/\1/p' | tail -1; }

titulo "star dust — camada de efeitos ($TAMANHO${ROTACAO:+, rotação $ROTACAO})"

# ── 1. determinismo ─────────────────────────────────────────
desenhar "$TMP/a.bmp"
desenhar "$TMP/b.bmp"
if cmp -s "$TMP/a.bmp" "$TMP/b.bmp"; then
  ok "duas execuções dão o mesmo BMP (a animação é por contagem de quadro)"
else
  falha "não é determinístico: o mesmo comando deu BMPs diferentes"
fi

# ── 2. desenhou ─────────────────────────────────────────────
desenhar "$TMP/sem.bmp" --sem-efeitos
n=$(diferentes "$TMP/sem.bmp" "$TMP/a.bmp")
if [ "$n" -lt 0 ]; then
  falha "tamanhos diferentes entre com e sem efeitos"
elif [ "$n" -lt 2000 ]; then
  falha "só $n pixels mudaram — a camada não está desenhando"
else
  ok "a camada muda $n pixels do quadro (desenha de verdade)"
fi

# ── 3. desligado == launcher de produção ────────────────────
# A prova de que o clone não regrediu. Não é "parecido": é byte a byte, com
# relógio, bateria e temperatura congelados nos dois lados.
SDL_VIDEODRIVER=dummy "$PRODUCAO" --tamanho "$TAMANHO" ${ROTACAO:+--rotacao "$ROTACAO"} \
  --demo --idioma en --dump-frame "$TMP/producao.bmp" >"$TMP/log-prod" 2>&1 \
  || { falha "o launcher de produção não gerou quadro"; sed 's/^/  /' "$TMP/log-prod"; }
if cmp -s "$TMP/producao.bmp" "$TMP/sem.bmp"; then
  ok "com --sem-efeitos o quadro é IDÊNTICO ao do launcher de produção"
else
  n=$(diferentes "$TMP/producao.bmp" "$TMP/sem.bmp")
  falha "o quadro sem efeitos difere do launcher de produção em $n pixels"
fi

# ── 4. batelada ─────────────────────────────────────────────
desenhar "$TMP/x.bmp"
d=$(chamadas)
if [ -z "${d:-}" ]; then
  falha "não consegui ler a contagem de chamadas do log"
elif [ "$d" -gt 40 ]; then
  falha "$d chamadas de desenho — acima de 40, alguma batelada foi perdida"
else
  ok "$d chamada(s) de desenho para a camada inteira (batelada preservada)"
fi

# ── 5. cada efeito isolado desenha ──────────────────────────
titulo "efeito por efeito"
for efeito in vinheta scanlines varredura brasas brilho halo rastro borda; do
  GIOCHI_EFEITOS_SO="$efeito" SDL_VIDEODRIVER=dummy "$BIN" --tamanho "$TAMANHO" \
    ${ROTACAO:+--rotacao "$ROTACAO"} --demo --idioma en --dump-frame "$TMP/e.bmp" >/dev/null 2>&1
  n=$(diferentes "$TMP/sem.bmp" "$TMP/e.bmp" 0)
  # `rastro` só aparece depois de um comando: isolado e sem `--teclas` ele
  # legitimamente não muda nada, e exigir pixels dele num quadro parado seria
  # exigir o contrário do desenho.
  if [ "$efeito" = "rastro" ]; then
    printf '  %-11s (só reage a comando; medido no laço, não no quadro parado)\n' "$efeito"
    continue
  fi
  # A camada agora fica atrás das caixas e dos textos: parte das partículas é
  # coberta de propósito (medido em 1280x720: `brilho` deixa 91 px visíveis no
  # fundo, contra 114 em 640x480). O limiar de 100 px era de quando o efeito
  # ficava por cima; aqui o que importa é que ele ainda desenha.
  if [ "$n" -lt 20 ]; then
    falha "$efeito: $n pixels — não desenhou"
  else
    printf '  %-11s %s px\n' "$efeito" "$n"
  fi
done

# ── 6. a varredura fica atrás das caixas e dos textos ───────
# A banda horizontal (varredura) desce a cada 10 s (300 quadros a 30 Hz) e
# atravessa a tela inteira. O dono pediu a ordem fundo azul → efeitos →
# varredura → caixas e textos. Em `--efeitos-quadros 162` o quadro 163 põe a
# banda exatamente no centro vertical (y0 = 6/11 da travessia), dentro do
# cartão em destaque no modo 2D. Se a banda estivesse por cima, o miolo do
# quadro mudaria; atrás, o miolo é IDÊNTICO ao de `--sem-efeitos` e a banda
# continua visível nos vãos do fundo.
GIOCHI_EFEITOS_SO=varredura SDL_VIDEODRIVER=dummy "$BIN" --tamanho "$TAMANHO" \
  ${ROTACAO:+--rotacao "$ROTACAO"} --carrossel 2d --demo --idioma en \
  --efeitos-quadros 162 --dump-frame "$TMP/banda.bmp" >/dev/null 2>&1
SDL_VIDEODRIVER=dummy "$BIN" --tamanho "$TAMANHO" \
  ${ROTACAO:+--rotacao "$ROTACAO"} --carrossel 2d --demo --idioma en \
  --sem-efeitos --dump-frame "$TMP/banda-sem.bmp" >/dev/null 2>&1
m=$(node -e '
  const fs = require("fs");
  const [fa, fb] = process.argv.slice(1);
  const [a, b] = [fa, fb].map(f => fs.readFileSync(f));
  if (a.length !== b.length) { console.log("-1 -1 -1"); process.exit(0); }
  const bpp = a.readUInt16LE(28), w = a.readInt32LE(18), h = Math.abs(a.readInt32LE(22));
  const off = a.readUInt32LE(10), passo = bpp / 8;
  const linha = Math.floor((bpp * w + 31) / 32) * 4;
  // BMP positivo é bottom-up; o centro e a janela são simétricos, mas o
  // cálculo de "perto do centro" é em y de leitura — a distância ao centro
  // não muda com a orientação das linhas.
  const cx = Math.floor(w / 2), cy = Math.floor(h / 2);
  const mw = Math.floor(w * 0.1), mh = Math.floor(h * 0.1);
  let total = 0, miolo = 0, centro = 0;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = off + y * linha + x * passo;
      const d = Math.abs(a[i]-b[i]) + Math.abs(a[i+1]-b[i+1]) + Math.abs(a[i+2]-b[i+2]);
      if (d === 0) continue;
      total++;
      if (Math.abs(x - cx) <= mw / 2 && Math.abs(y - cy) <= mh / 2) miolo++;
      if (Math.abs(y - cy) <= h * 0.12) centro++;
    }
  }
  console.log(`${total} ${miolo} ${centro}`);
' "$TMP/banda.bmp" "$TMP/banda-sem.bmp")
read -r total miolo centro <<<"$m"
if [ "$total" -lt 500 ]; then
  falha "varredura: só $total px diferentes — a banda não desenhou"
elif [ "$centro" -lt 100 ]; then
  falha "varredura: nenhuma diferença perto do centro ($centro px) — a banda não passou pelo centro no quadro 163"
elif [ "$miolo" -ne 0 ]; then
  falha "varredura: $miolo px mudaram no miolo do cartão — o efeito está POR CIMA da interface"
else
  ok "varredura atrás da interface: $total px no fundo, 0 px no miolo do cartão"
fi

# ── 7. o rastro aparece quando há comando ───────────────────
GIOCHI_EFEITOS_SO=rastro SDL_VIDEODRIVER=dummy "$BIN" --tamanho "$TAMANHO" \
  ${ROTACAO:+--rotacao "$ROTACAO"} --demo --idioma en --teclas right,right \
  --dump-frame "$TMP/rastro.bmp" >/dev/null 2>&1
n=$(diferentes "$TMP/sem.bmp" "$TMP/rastro.bmp")
if [ "$n" -lt 50 ]; then
  falha "rastro: $n pixels mesmo com dois comandos — a rajada não desenhou"
else
  ok "rastro: $n pixels depois de dois comandos"
fi

# ── 8. telemetria não dispara rajada ────────────────────────
# Bateria, temperatura e "controle conectado" também mudam o estado. Se a
# rajada reagisse a eles, o rastro apareceria sozinho e o efeito perderia o
# significado — medido antes desta guarda: 20 chamadas num quadro sem tecla.
GIOCHI_EFEITOS_SO=rastro SDL_VIDEODRIVER=dummy "$BIN" --tamanho "$TAMANHO" \
  ${ROTACAO:+--rotacao "$ROTACAO"} --demo --idioma en --dump-frame "$TMP/parado.bmp" >/dev/null 2>&1
n=$(diferentes "$TMP/sem.bmp" "$TMP/parado.bmp")
if [ "$n" -gt 50 ]; then
  falha "rastro desenhou $n pixels sem nenhum comando — a rajada está reagindo a telemetria"
else
  ok "sem comando o rastro não aparece ($n px) — telemetria não dispara rajada"
fi

titulo "resumo"
mkdir -p "$RAIZ/dist"
cp "$TMP/a.bmp" "$RAIZ/dist/star-dust-$TAMANHO.bmp" 2>/dev/null \
  && printf '  cópia em           : dist/star-dust-%s.bmp\n' "$TAMANHO"
echo
if [ "$FALHAS" -gt 0 ]; then
  falha "$FALHAS verificação(ões) falharam"
  exit 1
fi
ok "camada de efeitos verificada"
