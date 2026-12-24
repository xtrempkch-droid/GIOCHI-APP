#!/usr/bin/env bash
# aparelho.sh — operação e diagnóstico do aparelho X55 por SSH.
#
# Substitui a sequência manual de comandos que era digitada a cada teste. O
# aparelho tem três peculiaridades que justificam cada subcomando existir:
#
#   1. **O IP muda a cada boot** (DHCP). `procurar` varre a /24 e identifica o
#      aparelho pelo hostname, em vez de assumir o endereço antigo.
#   2. **O `inittab` não inicia o `giochi-init`**, então a interface não sobe
#      sozinha. `subir` faz o que o init deveria fazer.
#   3. **"Processo vivo" não prova nada.** `verificar` exige os descritores do
#      DRM e dos dispositivos de entrada abertos — sem isso o app pode estar
#      rodando sem desenhar.
#
# Uso:
#   bash scripts/aparelho.sh procurar
#   bash scripts/aparelho.sh diagnostico
#   bash scripts/aparelho.sh instalar
#   bash scripts/aparelho.sh subir
#   bash scripts/aparelho.sh parar
#   bash scripts/aparelho.sh verificar
#   bash scripts/aparelho.sh log        (launcher.log, init.log e log manual)
#   bash scripts/aparelho.sh input [segundos]
#   bash scripts/aparelho.sh capacidades [filtro]
#   bash scripts/aparelho.sh opcoes
#   bash scripts/aparelho.sh boot-log   (salva ANTES de regravar o cartão)
#   bash scripts/aparelho.sh catalogo   (gera e envia o índice de apps)
#   bash scripts/aparelho.sh instalar-pacote app.giochi
#                                       (verifica, extrai e republica o índice)
#   bash scripts/aparelho.sh instalar-pacote --aceitar-sideload jogo.giochi
#                                       (pacote SEM assinatura, ex.: itch.io)
#   bash scripts/aparelho.sh instalar-do-cartao
#                                       (instala os .giochi da partição do cartão)
#   bash scripts/aparelho.sh relogio [--acertar]
#                                       (o relogio bate com o PC? no passado,
#                                        TODO https falha)
#   bash scripts/aparelho.sh internet [--ligar|--desligar|--wifi "SSID" [senha]]
#                                       (o console tem internet? e como dar —
#                                        chama o `giochi-net` do aparelho)
#   bash scripts/aparelho.sh portmaster [--zip arquivo]
#                                       (baixa o PortMaster.zip de terceiro,
#                                        confere o sha256, extrai em /user/ports)
#   bash scripts/aparelho.sh portmaster --autoinstalar
#                                       (instala os .zip largados em
#                                        /user/ports/PortMaster/autoinstall)
#   bash scripts/aparelho.sh portmaster --lista
#                                       (baixa o ports.json no PC e indexa no
#                                        aparelho — a aba de ports sem rede)
#   bash scripts/aparelho.sh emuladores
#                                       (catalogo de emuladores e o que ja esta no
#                                        console)
#   bash scripts/aparelho.sh emulador retroarch
#                                       (baixa, confere o sha256 e instala o
#                                        emulador de terceiro em /user)
#   bash scripts/aparelho.sh emulador ppsspp --arquivo ppsspp-2.0.1.tar.gz
#                                       (idem, com um pacote local no lugar da URL)
#   bash scripts/aparelho.sh emulador dc|scummvm|ps2|3ds
#                                       (cores libretro novos; o ps2 pede BIOS
#                                        do PS2 e o RetroArch r5)
#
# Variáveis:
#   GIOCHI_DEVICE      host do aparelho (padrão: descobre sozinho)
#   GIOCHI_SUBREDE     prefixo da rede (padrão: 192.168.1)
#   GIOCHI_CANDIDATOS  endereços tentados antes da varredura (padrão: 10.55.0.2, o usb0)
#   GIOCHI_SENHA       senha do aparelho; sem ela, autenticação por chave
set -uo pipefail

RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SUBREDE="${GIOCHI_SUBREDE:-192.168.1}"
DESTINO_BIN="/opt/giochi/apps/launcher/bin/giochi-launcher"
LOG="/tmp/giochi.log"

# Endereços conhecidos do aparelho, tentados ANTES de varrer a /24.
#
# São dois caminhos físicos diferentes: pela rede local (DHCP, IP imprevisível)
# e pelo `usb0` (endereço fixo `10.55.0.2`, autenticação por senha). Sondar dois
# endereços leva um segundo; varrer 254 leva minutos e às vezes nem acha, porque
# o cliente DHCP pode ter entregue um IP fora do prefixo configurado.
CANDIDATOS=(${GIOCHI_CANDIDATOS:-10.55.0.2})

# Endereços que **aceitaram conexão e recusaram autenticação** na última
# varredura. Vive no escopo global de propósito: `procurar` roda dentro de
# `$(...)`, que é um subshell, e tudo que ele atribui morre com ele. Antes esta
# variável só existia lá dentro e `cmd_procurar` a lia depois — com `set -u`,
# `${#RECUSADOS[@]}` num array inexistente derrubava o próprio `procurar` com
# `RECUSADOS: variável não associada`, escondendo o diagnóstico que ela existe
# para dar. A comunicação entre os dois é por arquivo; este é o destino.
RECUSADOS=()
RECUSADOS_ARQUIVO=""

# Opções do ssh: sem host key interativa (o IP muda, a chave seria outra) e com
# timeout curto, porque o aparelho desliga e a conexão fica pendurada.
#
# `BatchMode=yes` é o padrão porque falhar rápido é melhor que ficar esperando
# digitação em script. Mas ele também impede o ssh de **pedir** senha, e o
# `usb0` do aparelho autentica por senha — então quando há `GIOCHI_SENHA` o
# BatchMode sai, senão a rota usb0 nunca funcionaria.
SSH_OPTS=(-o StrictHostKeyChecking=no -o ConnectTimeout=8)
SCP_OPTS=(-o StrictHostKeyChecking=no)
SSH_BIN=(ssh)
SCP_BIN=(scp)

if [ -n "${GIOCHI_SENHA:-}" ]; then
  # `sshpass` evita redigitar a senha a cada comando encadeado (procurar faz
  # uma conexão por candidato). Sem ele, o ssh pede a senha no terminal — uma
  # vez por comando. Funciona, mas é desconfortável; por isso a preferência.
  if command -v sshpass >/dev/null 2>&1; then
    SSH_BIN=(sshpass -p "$GIOCHI_SENHA" ssh)
    SCP_BIN=(sshpass -p "$GIOCHI_SENHA" scp)
  fi
else
  SSH_OPTS+=(-o BatchMode=yes)
  SCP_OPTS+=(-o BatchMode=yes)
fi

VERDE=$'\033[32m'; VERMELHO=$'\033[31m'; AMARELO=$'\033[33m'; NEGRITO=$'\033[1m'; ZERA=$'\033[0m'
# Sem cor quando a saída não é um terminal. Sem isto, qualquer script que leia
# esta saída (como a descoberta de IP do cross-compile) recebe `\x1b[32m` no meio
# do endereço e o `grep` por IP deixa de casar.
if [ ! -t 1 ]; then
  VERDE=''; VERMELHO=''; AMARELO=''; NEGRITO=''; ZERA=''
fi

ok()     { printf '%s  ok%s   %s\n' "$VERDE" "$ZERA" "$*"; }
falha()  { printf '%sFALHA%s %s\n' "$VERMELHO" "$ZERA" "$*"; }
aviso()  { printf '%saviso%s %s\n' "$AMARELO" "$ZERA" "$*"; }
titulo() { printf '\n%s%s%s\n' "$NEGRITO" "$*" "$ZERA"; }

morrer() { falha "$*"; exit 1; }

# Remove o ruído de aviso de criptografia do dropbear/openssh antigo.
sem_ruido() {
  # ## Por que o aviso de host key precisa sair daqui
  #
  # `no_aparelho` junta stderr com stdout (`2>&1`), então o aviso de chave
  # diferente entra no MESMO fluxo que os dados do aparelho. Medido em
  # 09/11/2026: a imagem nova do R35S trocou a host key, e `resolucao_do_aparelho`
  # passou a devolver 12 linhas de aviso + `640x480`. O `case` do começo da
  # string deixava de casar e o sintoma era "não descobri a resolução do painel"
  # — com o painel respondendo certo. Qualquer função que faça parse sofre igual.
  #
  # O aviso em si continua útil no terminal: ele é do ssh, não deste script.
  # Quem quiser vê-lo fala com o aparelho direto (`ssh root@<ip>`), e o comando
  # certo para resolvê-lo é `ssh-keygen -R <ip>`.
  grep -vE "WARNING:|post-quantum|store now|openssh\.com/pq" \
    | grep -vE "^@{5,}$|IT IS POSSIBLE THAT SOMEONE|Someone could be eavesdropping|^The fingerprint for the|^Please contact your system administrator|^Add correct host key|remove with:|^Offending .* key in|^Host key verification failed|^Password authentication is disabled|^Keyboard-interactive authentication is disabled|^UpdateHostkeys is disabled|^It is also possible that a host key|Permanently added|^(SHA256|MD5):|ssh-keygen -f .* -R" || true
}

# ── descoberta ──────────────────────────────────────────────

# O aparelho se identifica pelo hostname. Não usamos MAC nem fabricante porque
# nenhum dos dois é estável entre builds da imagem.
eh_o_aparelho() {
  local ip="$1"
  local nome
  nome=$(timeout 6 "${SSH_BIN[@]}" "${SSH_OPTS[@]}" "root@$ip" 'uname -n' 2>/dev/null | sem_ruido)
  case "$nome" in
    *giochi*) printf '%s' "$ip"; return 0 ;;
  esac
  return 1
}

# Varre a /24 em paralelo. Serial levaria minutos com 254 endereços e timeout.
procurar() {
  # ## "Não achei" e "achei mas não entrei" são diagnósticos diferentes
  #
  # Medido em 09/11/2026: a imagem nova do R35S trocou a host key **e** não
  # trouxe a nossa chave. O aparelho respondia na porta 22 em 0,5 ms, o `ssh`
  # devolvia `Permission denied (publickey,password)` e `procurar` dizia
  # "nenhum aparelho Giochi encontrado" — que manda conferir cabo e rede, onde
  # não havia nada de errado. Um IP que aceita conexão mas recusa autenticação
  # é a assinatura de chave faltando (ou host key obsoleta), e o remédio é
  # outro: instalar a chave por senha, e `ssh-keygen -R <ip>` se o aviso for
  # de chave trocada.
  #
  # Os recusados vão para `$RECUSADOS_ARQUIVO` (um arquivo), e não para um
  # array: `procurar` é chamado em `$(...)` e o que ele atribui não volta para
  # o pai. O caminho do arquivo vem do pai e é herdado pelo subshell.
  local recusados=${RECUSADOS_ARQUIVO:-}
  if [ -z "$recusados" ]; then
    recusados=$(mktemp)
  fi
  : > "$recusados"

  # Endereços conhecidos primeiro: o `usb0` tem IP fixo (10.55.0.2) e responde
  # em um segundo. Varrer a /24 inteira quando o aparelho está no cabo USB é
  # desperdício — e pior, não acha nada, porque o usb0 não está nessa faixa.
  local ip
  for ip in "${CANDIDATOS[@]}"; do
    if timeout 3 bash -c "echo > /dev/tcp/$ip/22" 2>/dev/null; then
      if eh_o_aparelho "$ip" >/dev/null 2>&1; then
        printf '%s\n' "$ip"
        return 0
      fi
      printf '%s\n' "$ip" >> "$recusados"
    fi
  done

  local encontrados
  encontrados=$(mktemp)
  local pids=()

  for i in $(seq 1 254); do
    (
      ip="$SUBREDE.$i"
      if timeout 1 bash -c "echo > /dev/tcp/$ip/22" 2>/dev/null; then
        if eh_o_aparelho "$ip" >/dev/null 2>&1; then
          printf '%s\n' "$ip" >> "$encontrados"
        else
          # Arquivo próprio e não a variável: isto roda em subshell.
          printf '%s\n' "$ip" >> "$encontrados.recusados"
        fi
      fi
    ) &
    pids+=($!)
    # Limita concorrência: 254 processos simultâneos estouram o limite de fds.
    if [ "${#pids[@]}" -ge 40 ]; then
      wait "${pids[0]}" 2>/dev/null
      pids=("${pids[@]:1}")
    fi
  done
  wait 2>/dev/null

  local lista
  lista=$(sort -u "$encontrados")
  rm -f "$encontrados"

  if [ -z "$lista" ]; then
    if [ -s "$encontrados.recusados" ]; then
      sort -u "$encontrados.recusados" >> "$recusados"
    fi
    rm -f "$encontrados.recusados"
    return 1
  fi
  rm -f "$encontrados.recusados"
  printf '%s\n' "$lista"
}

# Resolve o host: variável de ambiente, senão descoberta.
resolver_host() {
  if [ -n "${GIOCHI_DEVICE:-}" ]; then
    # `GIOCHI_DEVICE` é digitado das duas formas ("10.55.0.2" e
    # "root@10.55.0.2"); todo o resto do script já prefixa `root@`, então o
    # prefixo é removido aqui. Sem isto vira "root@root@10.55.0.2" e o ssh
    # falha com uma mensagem que não diz nada sobre a causa.
    printf '%s' "${GIOCHI_DEVICE#root@}"
    return 0
  fi
  local achado
  achado=$(procurar)
  [ -n "$achado" ] || return 1
  printf '%s' "$(printf '%s' "$achado" | head -1)"
}

# Executa no aparelho. Aborta com mensagem clara se a rede não responder.
#
# Os argumentos são unidos com **quebra de linha**, não com espaço. O `ssh` já
# junta argumentos com espaço, e isso colava o fim de um trecho no começo do
# seguinte: `"$TRECHO"'pids_launcher'` virava `}pids_launcher` e o shell remoto
# respondia `syntax error: unexpected end of file (expecting "}")`. Um script
# remoto é uma sequência de linhas; quem chama não deveria precisar lembrar de
# pôr o `\n` na concatenação.
no_aparelho() {
  local remoto="" parte
  for parte in "$@"; do
    remoto="$remoto$parte"$'\n'
  done
  # `</dev/null` porque o `ssh` **lê o stdin** e o repassa ao shell remoto.
  # Sem isto, qualquer `while read ... ; do no_aparelho ...; done <<< "$lista"`
  # perde todas as linhas menos a primeira: o `ssh` engole o resto da entrada e
  # o laço termina. Foi assim que a conferência do catálogo no aparelho passou
  # a examinar **só o primeiro app** — e os outros três viraram cartões mortos
  # sem uma linha de aviso (13/11/2026).
  #
  # Nenhum chamador passa stdin de propósito: o que o `no_aparelho` executa é o
  # script que vem nos argumentos. Se algum dia precisar de stdin, que seja
  # explícito por outro caminho — herdar o do laço é sempre um defeito.
  "${SSH_BIN[@]}" "${SSH_OPTS[@]}" "root@$HOST" "$remoto" </dev/null 2>&1 | sem_ruido
}

# Trecho remoto que define `matar_launcher`: derruba a interface e **espera o
# descritor de DRM** liberar.
#
# `kill` sozinho não serve, e isso já custou uma rodada: o SDL transforma
# SIGTERM em `SDL_QUIT` na fila de eventos, e um launcher que não bombeia
# eventos segue vivo segurando o KMSDRM, que é exclusivo — o app seguinte morre
# com `kmsdrm not available`, mensagem que manda procurar defeito no app.
#
# A varredura é por `/proc/<pid>/exe` e não por `pidof`: o `comm` do binário é
# truncado em 15 caracteres, então nome de processo não distingue um launcher
# do outro — e o que interessa é qual binário está rodando.
#
# Quem decide se liberou é `card0`/`renderD` em `/proc/<pid>/fd`, não um
# `sleep` fixo: foi assim que o R35S revelou um launcher vivo **sem** os
# descritores, que nenhum `sleep` detectaria.
TRECHO_MATAR_LAUNCHER=$(cat <<'REMOTO'
pids_launcher() {
  for d in /proc/[0-9]*; do
    e=$(readlink -f "$d/exe" 2>/dev/null) || continue
    case "$e" in
      */giochi-launcher) printf '%s ' "${d#/proc/}" ;;
    esac
  done
}

# O supervisor é `sh /usr/bin/giochi-init`: `pidof` não acha script `sh`
# (armadilha do §13), então o `exe` é o do `sh` e o que identifica é a linha de
# comando — lida de `/proc/<pid>/cmdline`, que existe nesta imagem.
pids_init() {
  for d in /proc/[0-9]*; do
    c=$(tr "\0" " " < "$d/cmdline" 2>/dev/null) || continue
    case "$c" in
      *giochi-init*) printf '%s ' "${d#/proc/}" ;;
    esac
  done
}

matar_launcher() {
  for p in $(pids_launcher); do kill -9 "$p" 2>/dev/null; done
  i=0
  while [ "$i" -lt 20 ]; do
    n=$(for d in /proc/[0-9]*; do ls -l "$d/fd" 2>/dev/null | grep -c 'card0\|renderD'; done | awk '{s+=$1} END {print s+0}')
    [ "$n" -eq 0 ] && return 0
    i=$((i + 1)); sleep 0.5
  done
  return 1
}
REMOTO
)
# `$(...)` come as quebras de linha finais, então o trecho terminaria em `}` e
# quem concatenasse `"$TRECHO"'comando'` produziria `}comando` — que o shell
# remoto recusa com "unexpected end of file (expecting \"}")". Devolver a
# quebra de linha aqui é o que permite concatenar sem pensar nisso.
TRECHO_MATAR_LAUNCHER+=$'\n'

exigir_aparelho() {
  HOST=$(resolver_host) || verdadeiro
  if [ -z "${HOST:-}" ]; then
    morrer "aparelho não encontrado em $SUBREDE.0/24 — está ligado? (GIOCHI_DEVICE=ip para fixar)"
  fi
  if ! timeout 10 "${SSH_BIN[@]}" "${SSH_OPTS[@]}" "root@$HOST" true 2>/dev/null; then
    morrer "sem SSH em $HOST"
  fi
  ok "aparelho em $HOST"
}

verdadeiro() { return 0; }

# Mostra por qual caminho o script tentaria falar com o aparelho.
#
# Existe porque "não conecta" tem causas muito diferentes — chave errada, senha
# errada, IP mudou, `BatchMode` impedindo o prompt — e cada uma dá a mesma
# mensagem de erro do ssh. Aqui a decisão fica visível antes da tentativa.
cmd_opcoes() {
  titulo "rota de acesso"
  local host
  host=$(resolver_host 2>/dev/null) || host=""
  printf '  host:        %s\n' "${host:-(não descoberto)}"
  printf '  GIOCHI_DEVICE: %s\n' "${GIOCHI_DEVICE:-(vazio)}"
  printf '  candidatos:  %s\n' "${CANDIDATOS[*]}"

  titulo "autenticação"
  if [ -n "${GIOCHI_SENHA:-}" ]; then
    if command -v sshpass >/dev/null 2>&1; then
      ok "senha via sshpass (BatchMode desligado)"
    else
      aviso "senha sem sshpass — o ssh vai PEDIR a senha em cada comando"
      printf '  instale sshpass, ou use chave: ssh-copy-id root@%s\n' "${host:-<ip>}"
    fi
  else
    ok "chave, sem prompt (BatchMode=yes)"
  fi

  titulo "comando que seria executado"
  printf '  %s %s %s uname -n\n' "${SSH_BIN[*]}" "${SSH_OPTS[*]}" "${host:+root@$host}"
}

# ── auxiliares de captura ───────────────────────────────────

# Orientação que o sistema declara, no vocabulário do verificador.
#
# A fonte é a mesma que o app lê: `/sys/class/graphics/fbcon/rotate`, que o
# kernel preenche a partir de `fbcon=rotate:N` na cmdline. Ler daqui garante que
# o teste e o app concordem — se um dia discordarem, a comparação contra a
# referência do PC acusa 180° de diferença e o problema aparece.
# O primeiro inteiro isolado da saída — e **nada** quando não há um.
#
# O `tr -dc '0-9'` fabricava número a partir de qualquer texto. Em 03/12/2026
# (X55 recém-gravado, `known_hosts` com a chave do R35S) o banner do ssh traz
# `SHA256:<base64>`, o base64 tem dígitos, e o verificador recebeu uma rotação
# inventada — reprovando um quadro **certo** com "painel retrato precisa de cw
# ou ccw". Garimpar dígitos de texto alheio não é medir.
numero_do_aparelho() {
  no_aparelho "$1" | tr -d '\r' | grep -xE '[0-9]+' | head -1
}

rotacao_do_aparelho() {
  local n
  n=$(numero_do_aparelho 'cat /sys/class/graphics/fbcon/rotate 2>/dev/null')

  # Quando o sysfs diz 0, o `cmdline` é consultado — a **mesma** regra que o
  # launcher aplica (`display::rotacao_do_sistema_com_fonte`).
  #
  # Medido no X55 em 07/11/2026 (imagem `60e326f`): o sysfs respondia `0` e o
  # `cmdline` pedia `fbcon=rotate:3`. A ferramenta lia o sysfs, o app passou a
  # ler o cmdline, e os dois lados da comparação discordariam da orientação —
  # reprovando um desenho correto com "dimensões incompatíveis".
  if [ -z "$n" ] || [ "$n" = "0" ]; then
    local do_cmdline
    do_cmdline=$(numero_do_aparelho "grep -o 'fbcon=rotate:[0-9]' /proc/cmdline 2>/dev/null | head -1 | cut -d: -f2")
    if [ -n "$do_cmdline" ] && [ "$do_cmdline" != "0" ]; then
      printf '  aviso: fbcon/rotate diz 0 mas o cmdline pede fbcon=rotate:%s\n' "$do_cmdline" >&2
      n="$do_cmdline"
    fi
  fi

  case "${n:-0}" in
    0) echo none ;;
    1) echo cw ;;    # 90° horário
    2) echo none ;;  # 180° — o app não implementa; a comparação vai reprovar
    3) echo ccw ;;   # 270° = 90° anti-horário
    *) echo none ;;
  esac
}

# A rotação que a **comparação** precisa desfazer, decidida pelo formato do BMP.
#
# ## Por que não basta o que o sistema declara (issue #13)
#
# Desde a imagem de 06/12/2026 (`main-1263fc60`) o `libSDL2` do Giochi System
# apresenta o quadro girado: ele lê a propriedade DRM `panel orientation` e
# entrega ao app uma janela **lógica** de 1280×720, girando no swap. O app não
# gira mais nessa imagem (é a guarda de `display::rotacao_aplicavel`), mas o
# `fbcon/rotate` continua dizendo `3` porque ele descreve o **painel** — e
# `rotacao_do_aparelho` lê exatamente esse arquivo.
#
# Consequência medida em 13/12/2026: a captura do aparelho novo sai 1280×720
# (paisagem), e desfazer um `ccw` nela produz uma imagem 720×1280 que não casa
# com a referência — reprovando um desenho correto com "dimensões
# incompatíveis". O formato da captura é o fato que distingue os dois mundos:
#
#   captura retrato  -> o app girou; desfazer com o sentido declarado
#   captura paisagem -> já está no espaço de projeto; não há o que desfazer
#                       (painel paisagem nativo OU toolkit que girou)
rotacao_da_captura() {
  local bmp="$1" declarada="$2" largura altura
  # BMP: largura em 18, altura em 22 (int32 LE; negativa = linhas de cima para
  # baixo, `SDL_SaveBMP` grava positiva).
  largura=$(od -An -td4 -j18 -N4 "$bmp" 2>/dev/null | tr -d ' \n')
  altura=$(od -An -td4 -j22 -N4 "$bmp" 2>/dev/null | tr -d ' \n')
  altura=${altura#-}
  # Sem as duas dimensões não há fato medido: fica o que o sistema declarou,
  # que é o comportamento de antes desta correção.
  case "$largura" in ''|*[!0-9]*) printf '%s' "$declarada"; return 0 ;; esac
  case "$altura" in ''|*[!0-9]*) printf '%s' "$declarada"; return 0 ;; esac
  if [ "$altura" -gt "$largura" ]; then
    printf '%s' "$declarada"
  else
    printf '%s' none
  fi
}

# Desenha a mesma Home no PC, sem tela, para servir de referência.
#
# `SDL_VIDEODRIVER=dummy` é obrigatório: no driver x11 o SDL troca o buffer e a
# leitura de volta vem preta, mesmo com a UI desenhada. Já aconteceu — o quadro
# saiu 100% preto e parecia bug do app.
# Desenha a mesma Home no PC, sem tela.
#
# O tamanho é o do **painel do aparelho**, não 1280x720 fixo. O `set_logical_size`
# letterboxa igual nos dois lados, então gerar a referência no tamanho do painel
# faz a comparação ser 1:1 — antes, um painel 640x480 dava "dimensões
# incompatíveis" e o teste não dizia nada sobre o desenho.
#
#   gerar_referencia <destino.bmp> [LARGURAxALTURA]
gerar_referencia() {
  local destino="$1"
  local tamanho="${2:-}"
  local bin="$RAIZ/app/device/launcher/target/debug/giochi-launcher"
  # Mesmo prefixo que `compilar-launcher.sh` usa (`GIOCHI_SDL2_PREFIX`). Antes
  # apontava para `app/device/launcher/vendor/sdl2/lib`, que não existe — o binário
  # então não achava `libSDL2` em runtime e a referência saía vazia, sem
  # mensagem que dissesse por quê.
  local libs="${GIOCHI_SDL2_PREFIX:-$HOME/.cache/giochi-sdl2/root}/usr/lib/x86_64-linux-gnu"
  [ -x "$bin" ] || return 1
  [ -d "$libs" ] || return 1

  # O binário de referência pode estar **velho**, e um referência velha produz um
  # número que parece regressão de desenho e não é.
  #
  # Medido em 15/11/2026: o `target/debug/giochi-launcher` era de 08:19 e o
  # código de poda de tema entrou depois. A referência desenhava 6 cartões
  # (contando `launcher` e `launcher-star-dust`) enquanto o aparelho desenhava
  # 4, e a comparação deu **92,4%** sem uma linha de desenho ter mudado. É a
  # mesma família do catálogo divergente que já custou 99,4% → 97,8% no X35H.
  #
  # A correção é reconstruir em vez de confiar: o build é incremental e custa
  # ~0,02 s quando nada mudou. Um aviso aqui seria lido por ninguém e a rodada
  # inteira sairia com o número errado.
  local fonte_nova
  fonte_nova=$(find "$RAIZ/app/device/launcher/crates" -name '*.rs' -newer "$bin" -print -quit 2>/dev/null)
  if [ -n "$fonte_nova" ]; then
    printf '  referência: %s é mais novo que o binário — reconstruindo\n' "${fonte_nova#$RAIZ/}"
    ( cd "$RAIZ/app/device/launcher" \
      && RUSTFLAGS="-L $libs${RUSTFLAGS:+ $RUSTFLAGS}" cargo build --workspace >/dev/null 2>&1 ) \
      || { printf '  ERRO: não consegui reconstruir %s\n' "$bin"; return 1; }
  fi

  # A referência tem de estar no espaço de PROJETO, que é paisagem.
  #
  # `verificar-frame.mjs` des-rotaciona a captura e compara no espaço de projeto
  # (ver `comparar`). Num painel retrato (X55: 720×1280, `rotate=3`) a captura é
  # retrato, e depois de des-rotacionada fica 1280×720 — então a referência
  # precisa ser gerada em 1280×720, não no modo do painel.
  #
  # Gerar no modo do painel dava "dimensões incompatíveis: captura 1280x720 vs
  # referência 720x1280" e o launcher levava a culpa por uma conta da ferramenta.
  # O launcher desenha em paisagem nos dois casos: `projecao()` troca as medidas
  # quando há giro.
  if [ -n "$tamanho" ]; then
    local l a
    l="${tamanho%x*}"
    a="${tamanho#*x}"
    if [ "$a" -gt "$l" ] 2>/dev/null; then
      tamanho="${a}x${l}"
    fi
  fi

  rm -f "$destino"
  local args=(--dump-frame "$destino")
  [ -n "$tamanho" ] && args+=(--tamanho "$tamanho")
  # Idioma congelado dos dois lados, como o relógio, a bateria e a temperatura.
  #
  # Desde 15/11/2026 o idioma é escolha gravada em `/user/.config/giochi/language`
  # e, sem arquivo, o launcher abre na tela de boas-vindas. Um PC sem esse arquivo
  # desenharia a boas-vindas enquanto o aparelho desenha a Home — e o número
  # (uns 60 %) mandaria procurar defeito de desenho. `--idioma en` é o mesmo dos
  # dois lados e não grava nada.
  args+=(--idioma en)
  # O **tema** também é estado do desenho: a paleta é a mesma, mas o Star Dust
  # liga a camada de efeitos (milhares de pixels). A captura do aparelho usa o
  # arquivo `/user/.config/giochi/theme`; sem o mesmo `--tema` aqui a comparação
  # caía para ~84 % e mandava procurar regressão que não existia.
  local tema_aparelho=""
  if [ -n "${HOST:-}" ]; then
    tema_aparelho=$(no_aparelho 'cat /user/.config/giochi/theme 2>/dev/null' | tr -d '\r\n')
  fi
  [ -n "$tema_aparelho" ] && args+=(--tema "$tema_aparelho")
  # O catálogo entra na referência.
  #
  # Sem isto os dois lados desenham catálogos diferentes: o aparelho usa
  # `/opt/giochi/apps/index.json` e o PC usava o catálogo de demonstração do
  # binário. Medido no X35H em 04/11/2026: a comparação caiu de 99,4% para
  # 97,8% **sem nenhuma regressão de desenho** — só porque a Home do aparelho
  # tinha um jogo e a do PC tinha quatro. Comparação só vale com a mesma
  # entrada dos dois lados.
  local catalogo_pc=""
  if [ -n "${HOST:-}" ]; then
    catalogo_pc="$destino.catalogo.json"
    "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q \
      "root@$HOST:/opt/giochi/apps/index.json" "$catalogo_pc" 2>/dev/null || catalogo_pc=""
  fi
  # O `dir` do catálogo é caminho do APARELHO, e no PC ele não existe.
  #
  # O launcher poda em execução o app cujo `entrypoint` não está no disco
  # (`podar_sem_binario`, feita para cartão removido) — então a referência
  # desenhava uma grade VAZIA enquanto o aparelho desenhava o cartão. Medido no
  # R35S em 07/11/2026: 99,6% sem catálogo e **36,5%** logo depois de publicar
  # um único app. A queda era da entrada, não do desenho — exatamente o que
  # esta função existe para evitar.
  #
  # A correção é dar ao PC o **mesmo conteúdo** com caminhos que ele resolve:
  # cada `dir` vira um diretório temporário com o `entrypoint` presente. O
  # cartão só usa os campos do catálogo, então o conteúdo do arquivo é
  # irrelevante — o que importa é ele existir.
  if [ -n "$catalogo_pc" ] && [ -s "$catalogo_pc" ]; then
    local catalogo_local="$destino.catalogo-pc.json"
    if node -e '
      const fs = require("fs"), path = require("path");
      const [src, dst, base] = process.argv.slice(1);
      const j = JSON.parse(fs.readFileSync(src, "utf8"));
      for (const a of j.apps) {
        const dir = path.join(base, a.id);
        const ep = path.join(dir, a.entrypoint || "bin/app");
        fs.mkdirSync(path.dirname(ep), { recursive: true });
        fs.writeFileSync(ep, "#!/bin/sh\nexit 0\n", { mode: 0o755 });
        a.dir = dir;
      }
      fs.writeFileSync(dst, JSON.stringify(j, null, 2));
    ' "$catalogo_pc" "$catalogo_local" "$destino.jogos" 2>/dev/null; then
      catalogo_pc="$catalogo_local"
    else
      falha "não consegui preparar o catálogo para o PC — a comparação usaria caminhos do aparelho"
      return 1
    fi
  fi

  # O **disco** do aparelho entra na referência, e não só o `index.json`.
  #
  # Desde 15/11/2026 a detecção é disco-primeiro: o launcher varre
  # `/opt|/user/{games,apps}` e o índice é complemento. Enquanto a referência
  # vinha só do índice, qualquer pacote instalado **fora** dele (um app da loja,
  # ou o cartão de um port do PortMaster) existia no aparelho e não no PC — a
  # comparação caía e não havia regressão nenhuma de desenho.
  #
  # Medido no R35S em 26/11/2026, com um port materializado em `/user/apps`:
  # **98,6%** sem esta colheita, contra 100,0% antes dela.
  if [ -n "${HOST:-}" ]; then
    local instalados="$destino.instalados.json"
    if colher_instalados "$instalados" 2>/dev/null && [ -s "$instalados" ]; then
      local base_idx="$catalogo_pc"
      if node -e '
        const fs = require("fs"), path = require("path");
        const [idx, inv, dst, base] = process.argv.slice(1);
        const j = idx && fs.existsSync(idx)
          ? JSON.parse(fs.readFileSync(idx, "utf8"))
          : { schemaVersion: 1, apps: [] };
        const porId = new Map(j.apps.map((a) => [a.id, a]));
        for (const item of JSON.parse(fs.readFileSync(inv, "utf8"))) {
          // O `entrypoint` vem do `metadata.json` do pacote; sem ele o pacote
          // não é lançável e o launcher também o recusaria.
          const ep = item.metadata && item.metadata.entrypoint;
          if (!ep || !ep.startsWith("bin/")) continue;
          const dir = path.join(base, item.id);
          const alvo = path.join(dir, ep);
          fs.mkdirSync(path.dirname(alvo), { recursive: true });
          fs.writeFileSync(alvo, "#!/bin/sh\nexit 0\n", { mode: 0o755 });
          const entrada = {
            id: item.id,
            dir,
            entrypoint: ep,
            title: (item.metadata && item.metadata.title) || item.id,
          };
          if (item.metadata && item.metadata.kind) entrada.kind = item.metadata.kind;
          // O disco vence o índice, como na detecção do aparelho.
          porId.set(item.id, entrada);
        }
        j.apps = [...porId.values()];
        fs.writeFileSync(dst, JSON.stringify(j, null, 2));
      ' "$base_idx" "$instalados" "$destino.catalogo-disco.json" "$destino.jogos" 2>/dev/null; then
        catalogo_pc="$destino.catalogo-disco.json"
      fi
      # As **capas** viajam junto: o PC só desenha `capa.png` se o arquivo
      # existir no `dir` local. Sem copiá-las, a referência sairia com a arte
      # gerada enquanto o aparelho desenha a capa — e a comparação de quadro
      # acusaria divergência de milhares de pixels sem regressão nenhuma (a
      # mesma família do catálogo divergente documentada acima).
      node -e '
        const fs = require("fs");
        for (const item of JSON.parse(fs.readFileSync(process.argv[1], "utf8"))) {
          if (item.capa) console.log(`${item.id}\t${item.capa}`);
        }
      ' "$instalados" > "$destino.capas.lista" 2>/dev/null || true
      if [ -s "$destino.capas.lista" ]; then
        while IFS=$'\t' read -r capa_id capa_caminho; do
          [ -n "$capa_id" ] || continue
          mkdir -p "$destino.jogos/$capa_id"
          "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q \
            "root@$HOST:$capa_caminho" "$destino.jogos/$capa_id/capa.png" 2>/dev/null || true
        done < "$destino.capas.lista"
      fi
    fi
  fi
  # `env` explícito em vez de `VAR=... VAR=... comando`.
  #
  # A forma anterior usava `${env_catalogo[@]+"${env_catalogo[@]}"}` no meio da
  # lista de atribuições, e o bash tratou `SDL_VIDEODRIVER=dummy` como **comando
  # separado**: a referência era gerada sem o driver dummy, o SDL não abria
  # janela e o script anunciava "não consegui gerar a referência" sem que nada
  # estivesse errado com o launcher. Com `env`, cada variável é argumento e não
  # há ambiguidade.
  local ambiente=(
    env
    SDL_VIDEODRIVER=dummy
    # Relógio congelado nos DOIS lados. Sem isto, o aparelho (sem NTP) e o PC
    # divergem nos quatro dígitos da barra superior e a comparação acusa 99,9 %
    # em todas as telas — medido no X35H em 09/11/2026, com 205 px diferentes
    # exatamente em x 482..517, y 26..34. Ver `current_clock` em views.rs.
    GIOCHI_HORA_FIXA=12:00
    GIOCHI_BATERIA_FIXA=50
    GIOCHI_TEMPERATURA_FIXA=40
    GIOCHI_SEM_HISTORICO=1
    "LD_LIBRARY_PATH=${libs}${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  )
  if [ -n "$catalogo_pc" ] && [ -s "$catalogo_pc" ]; then
    ambiente+=("GIOCHI_CATALOGO=$catalogo_pc")
  fi
  # A referência tem de ter o **mesmo texto** que o aparelho desenha.
  #
  # O `--dump-frame` aceita qualquer build, inclusive um compilado com
  # `--no-default-features` (sem a feature `texto`). Esse build desenha a tela
  # inteira e nenhum glifo: a referência sai sem texto, e a comparação cai de
  # ~99% para ~96% sem nenhuma regressão de desenho. Medido em 07/11/2026 — e o
  # único sinal era um aviso em stderr que este `>/dev/null` engolia.
  #
  # Deixar o aviso virar erro aqui é o que impede a próxima sessão de caçar um
  # bug de layout que não existe.
  local saida_erro
  saida_erro=$(timeout 60 "${ambiente[@]}" "$bin" "${args[@]}" 2>&1 >/dev/null)
  case "$saida_erro" in
    *"sem a feature"*)
      falha "o binário do PC foi compilado SEM texto — a referência ficaria sem glifos"
      printf '  rebuilde com: bash scripts/compilar-launcher.sh\n' >&2
      return 1
      ;;
  esac
  # O catálogo baixado é temporário: fica ao lado do BMP, para quem for
  # investigar, e não é reutilizado na próxima rodada (o aparelho pode ter
  # mudado).
  [ -s "$destino" ]
}

# Resolução que o painel declara, como `LARGURAxALTURA`. Vazio se não der.
resolucao_do_aparelho() {
  local modo
  modo=$(no_aparelho 'cat /sys/class/drm/card0-DSI-1/modes 2>/dev/null | head -1' | tr -d '\r')
  case "$modo" in
    [0-9]*x[0-9]*) printf '%s' "$modo" ;;
    *) return 1 ;;
  esac
}

# PID do `giochi-init` neste aparelho, ou vazio se ele não está rodando.
#
# Lido de `/proc/[0-9]*/cmdline`, e não de `pidof` nem de `ps`:
#   - `pidof` não acha script `sh`, e o `giochi-init` é um;
#   - o `ps` desta imagem lista **só a própria TTY**. Medido no R35S em
#     06/11/2026: 94 diretórios em `/proc` e 2 linhas no `ps`, com o `init`, o
#     `sshd` e o launcher invisíveis. "Não aparece no ps" não é "não existe".
pid_do_giochi_init() {
  # Comparação **exata** do cmdline inteiro, e não `*" /usr/bin/giochi-init"*`:
  # o `sh -c` que executa este próprio comando carrega a string no argv e casava
  # consigo mesmo. Medido: o pid devolvido era o do `ssh`, não o do supervisor —
  # e a ferramenta então "esperava" o processo errado e concluía que o launcher
  # não voltou.
  no_aparelho 'for p in /proc/[0-9]*; do c=$(tr "\0" " " < $p/cmdline 2>/dev/null); case "$c" in "/bin/sh /usr/bin/giochi-init "|"/bin/sh /usr/bin/giochi-init"|"sh /usr/bin/giochi-init "|"sh /usr/bin/giochi-init") echo ${p#/proc/}; break;; esac; done' | tr -d '\r'
}

# Sobe o launcher e imprime pid + log. Separado de `cmd_subir` porque `verificar`
# precisa retomar o app depois de capturar o frame.
#
# ## Por que este script não sobe o launcher quando há `giochi-init`
#
# Porque os dois disputariam o **mesmo** DRM, que é exclusivo. Medido no R35S em
# 06/11/2026: `verificar` parava o launcher, capturava o frame e tentava retomar
# com `setsid nohup`; o `giochi-init` reiniciava o dele mais rápido, o nosso
# perdia a corrida e imprimia `Error: "kmsdrm not available"` — que parece falha
# do retomar, quando o retomar tinha acontecido, só que por outra mão (o
# sobrevivente tinha ppid 159 = `giochi-init`, não 1).
#
# Quando há supervisor, esperar é a única atitude honesta. Quando não há (imagens
# antigas, ou init parado), o `nohup` continua sendo o único caminho.
# Espera o launcher supervisionado aparecer e devolve `pid=… ppid=… drm=…`,
# ou `MORREU` se ele não vier.
esperar_launcher_supervisionado() {
  local tentativas="${1:-60}"
  # Devolve tres coisas diferentes, e a diferenca importa:
  #
  #   `pid=... drm=N`  o launcher existe e abriu o hardware  → interface
  #   `MORREU`         nao ha launcher nenhum                → supervisor desistiu
  #   `... + SEM_DRM`  existe e NAO abriu o hardware         → tela preta
  #
  # Os dois ultimos deixam o aparelho sem desenho. Ate esta correcao o
  # `SEM_DRM` era apenas um aviso e a funcao devolvia sucesso, entao o caminho
  # de recuperacao do RESTART_MAX nunca rodava e o script anunciava
  # "supervisor: giochi-init — nao iniciado por este script" com a tela preta.
  #
  # `processo vivo` nao e `abriu o hardware`: o descritor de DRM e a prova.
  no_aparelho "$TRECHO_MATAR_LAUNCHER""
    i=0
    while [ \$i -lt $tentativas ]; do
      pid=\$(pids_launcher)
      [ -n \"\$pid\" ] && break
      i=\$((i+1)); sleep 0.5
    done
    if [ -z \"\$pid\" ]; then
      echo MORREU
      exit 0
    fi
    # Pode haver **mais de um** launcher vivo (um travado de uma rodada
    # anterior, reparentado para o pid 1, e o novo do supervisor). Medir o
    # descritor do primeiro da lista dava `drm=0` com outro desenhando a tela —
    # e o script anunciava tela preta com a tela funcionando. Aqui se procura o
    # primeiro que **abriu** o hardware.
    escolhido=
    d=0; i=0
    while [ \$i -lt 20 ]; do
      for p in \$pid; do
        n=\$(ls -l /proc/\$p/fd 2>/dev/null | grep -c 'card0\|renderD')
        if [ \"\$n\" -gt 0 ]; then escolhido=\$p; d=\$n; break; fi
      done
      [ -n \"\$escolhido\" ] && break
      i=\$((i+1)); sleep 0.5
    done
    if [ -z \"\$escolhido\" ]; then
      escolhido=\$(echo \$pid | cut -d' ' -f1)
      echo \"pid=\$escolhido drm=0 (de \$(echo \$pid | wc -w) processo(s))\"
      echo SEM_DRM
      exit 0
    fi
    echo \"pid=\$escolhido ppid=\$(cut -d' ' -f4 /proc/\$escolhido/stat 2>/dev/null) drm=\$d\"
    exit 0
  "
}

iniciar_launcher() {
  local init_pid saida preciso_reiniciar=0
  # As **duas** flags de uma captura anterior impedem o supervisor de subir o
  # launcher para sempre: `dev-free-console` diz "não suba", e `launcher-parado`
  # é o marcador de que ele já desistiu. Limpar só a primeira deixava o aparelho
  # sem interface depois de cinco capturas.
  no_aparelho 'rm -f /run/giochi/dev-free-console /run/giochi/launcher-parado' || true
  init_pid=$(pid_do_giochi_init)
  if [ -n "$init_pid" ]; then
    saida=$(esperar_launcher_supervisionado 60)
    # `MORREU` é supervisor sem launcher; `SEM_DRM` é launcher vivo que não abriu
    # o hardware. Os dois deixam a tela preta e os dois se recuperam do mesmo
    # jeito: reiniciar o supervisor, que o inittab respawna com a cota zerada.
    case "$saida" in
      MORREU | *SEM_DRM*) preciso_reiniciar=1 ;;
    esac
    if [ "$preciso_reiniciar" = "1" ]; then
      # ## Por que o launcher às vezes não volta
      #
      # O `giochi-init` desiste: `RESTART_MAX=5` quedas dentro de
      # `RESTART_WINDOW` e ele para de reiniciar — fica vivo dormindo, para o
      # kernel não ficar sem init. Cada `verificar` derruba o launcher uma vez,
      # então **seis `verificar` seguidos deixam o aparelho sem interface** até
      # alguém reiniciar o supervisor ou o aparelho.
      #
      # Matar o `giochi-init` devolve a cota: o `::respawn:` do inittab o
      # reinicia com `restarts=0`. É por isso que essa segunda chance existe em
      # vez de uma mensagem de erro.
      case "$saida" in
        MORREU) aviso "o giochi-init (pid $init_pid) está sem launcher vivo — provável RESTART_MAX" ;;
        *)      aviso "o launcher está vivo mas sem DRM: não desenha (tela preta)" ;;
      esac
      printf '  reiniciando o supervisor (o inittab o respawna com a cota zerada)\n'
      # `matar_launcher` junto: o processo travado pode ter sido reparentado para
      # o pid 1 e continuar vivo (medido: um launcher em estado `D`, dormindo em
      # I/O, com `ppid=1`). Só matar o supervisor deixaria o zumbi no caminho.
      no_aparelho "$TRECHO_MATAR_LAUNCHER""
        kill $init_pid 2>/dev/null
        sleep 2
        matar_launcher >/dev/null 2>&1
        rm -f /run/giochi/launcher-parado
        exit 0
      "
      init_pid=$(pid_do_giochi_init)
      if [ -z "$init_pid" ]; then
        echo MORREU
        echo 'o giochi-init não voltou depois de reiniciado'
        return 0
      fi
      saida=$(esperar_launcher_supervisionado 120)
      case "$saida" in
        MORREU)
          echo MORREU
          echo "nem com o giochi-init novo (pid $init_pid) o launcher subiu em 60s"
          return 0
          ;;
        *SEM_DRM*)
          printf '%s\n' "$saida"
          printf '  FALHA o launcher voltou mas não abriu o DRM — a tela continua preta\n'
          return 0
          ;;
      esac
      printf '%s\n' "$saida"
      printf 'supervisor: giochi-init (pid %s) — reiniciado por este script\n' "$init_pid"
      return 0
    fi
    printf '%s\n' "$saida"
    printf 'supervisor: giochi-init (pid %s) — não iniciado por este script\n' "$init_pid"
    return 0
  fi

  no_aparelho "$TRECHO_MATAR_LAUNCHER""
    rm -f $LOG
    # Sem `SDL_RENDER_DRIVER` aqui: o launcher escolhe pelo arquivo
    # /user/.config/giochi/render (Config › Sistema) e pelo ambiente do sistema.
    setsid nohup env SDL_VIDEODRIVER=kmsdrm \
      $DESTINO_BIN > $LOG 2>&1 < /dev/null &
    sleep 5
    pid=\$(pids_launcher)
    if [ -z \"\$pid\" ]; then
      echo \"MORREU\"
      tail -20 $LOG
    else
      echo \"pid=\$pid\"
      cat $LOG
    fi
  "
}

# ── subcomandos ─────────────────────────────────────────────

cmd_procurar() {
  titulo "procurando o aparelho na $SUBREDE.0/24"
  printf '  candidatos fixos tentados antes da varredura: %s\n' "${CANDIDATOS[*]}"
  # O arquivo é criado **aqui**, no processo pai, e o caminho é herdado pelo
  # subshell de `procurar`. Sem isso a lista de recusados não volta.
  RECUSADOS_ARQUIVO=$(mktemp)
  : > "$RECUSADOS_ARQUIVO"
  local lista
  if ! lista=$(procurar); then
    RECUSADOS=()
    while IFS= read -r ip_recusado; do
      [ -n "$ip_recusado" ] && RECUSADOS+=("$ip_recusado")
    done < "$RECUSADOS_ARQUIVO"
    rm -f "$RECUSADOS_ARQUIVO"
    # A distinção importa: mandar conferir o cabo quando o aparelho está no
    # cabo custa uma sessão inteira de diagnóstico no lugar errado.
    if [ "${#RECUSADOS[@]}" -gt 0 ]; then
      falha "aparelho responde em ${RECUSADOS[*]}, mas o SSH recusou a autenticação"
      printf '  isso é chave faltando ou host key obsoleta, NÃO cabo nem rede\n'
      printf '  dicas:\n'
      printf '    - chave nova na imagem? entre por senha e instale a sua:\n'
      printf '        GIOCHI_DEVICE=%s GIOCHI_SENHA=<senha> bash scripts/aparelho.sh procurar\n' "${RECUSADOS[0]}"
      printf '    - aviso de "REMOTE HOST IDENTIFICATION HAS CHANGED"? é a imagem regravada:\n'
      printf '        ssh-keygen -R %s\n' "${RECUSADOS[0]}"
      exit 1
    fi
    falha "nenhum aparelho Giochi encontrado"
    printf '  dicas:\n'
    printf '    - está ligado? mesma rede Wi-Fi? GIOCHI_DEVICE=ip para fixar\n'
    printf '    - por USB (usb0), o aparelho fica em 10.55.0.2 e autentica por senha:\n'
    printf '        GIOCHI_DEVICE=10.55.0.2 GIOCHI_SENHA=<senha> bash scripts/aparelho.sh procurar\n'
    exit 1
  fi
  rm -f "$RECUSADOS_ARQUIVO"
  printf '%s\n' "$lista" | while read -r ip; do
    printf '  %s %s\n' "$(printf '%s' "$VERDE")$ip$(printf '%s' "$ZERA")" "$("${SSH_BIN[@]}" "${SSH_OPTS[@]}" "root@$ip" 'uname -n' 2>/dev/null | sem_ruido)"
  done
}

cmd_diagnostico() {
  exigir_aparelho

  titulo "sistema"
  no_aparelho '
    echo "host:      $(uname -n)"
    echo "kernel:    $(uname -r)  $(uname -m)"
    echo "uptime:    $(cut -d. -f1 /proc/uptime)s"
    echo "distro:    $(. /etc/os-release 2>/dev/null && echo "$PRETTY_NAME")"
    echo "memória:   $(awk "/MemTotal/{printf \"%d MB\", \$2/1024}" /proc/meminfo)"
    echo "rootfs:    $(df -h / | awk "NR==2{print \$4\" livres de \"\$2}")"
    # O espaço que importa para instalar é o de **/user**, não o do rootfs: com a
    # partição de dados eles são devices diferentes, e o `/` pode estar cheio
    # com a p3 vazia (issue #8). Enquanto a imagem não tiver a p3, os dois
    # mostram o mesmo número — e é por isso que a linha diz qual é qual.
    echo "dados:     $(df -h /user 2>/dev/null | awk "NR==2{print \$4\" livres de \"\$2\" em \"\$6}")"
    # Comparação por major:minor do `/proc/self/mountinfo`, que é fato do
    # kernel: `stat` **não existe** nesta imagem (medido) e `/dev/root` não é
    # caminho. Sem `awk` de propósito — este bloco já vai dentro de aspas
    # simples, e aspas dentro de aspas foi o que quebrou a linha na primeira
    # tentativa.
    echo "user/dados: $(lr=$(grep -F " / / " /proc/self/mountinfo | head -1); \
      lu=$(grep -F " /user " /proc/self/mountinfo | head -1); \
      set -- $lr; raiz=$3; set -- $lu; dados=$3; \
      if [ -z "$dados" ]; then echo "sem montagem em /user — a particao de dados NAO esta montada"; \
      elif [ "$raiz" = "$dados" ]; then echo "mesmo device do rootfs ($raiz) — a particao de dados NAO esta montada"; \
      else echo "particao propria ($dados != $raiz) — /user sobrevive a regravacao"; fi)"
    echo "pastas:    $(for d in /user/games /user/apps /user/musica /user/ports; do [ -d "$d" ] || printf "%s AUSENTE; " "$d"; done; true)"
  '

  titulo "tela"
  no_aparelho '
    echo "painel:    $(cat /sys/class/drm/card0-DSI-1/status 2>/dev/null) $(head -1 /sys/class/drm/card0-DSI-1/modes 2>/dev/null)"
    echo "dpms:      $(cat /sys/class/drm/card0-DSI-1/dpms 2>/dev/null)"
    echo "rotação:   fbcon/rotate=$(cat /sys/class/graphics/fbcon/rotate 2>/dev/null)  ($(grep -o "fbcon=rotate:[0-9]" /proc/cmdline 2>/dev/null || echo "sem fbcon=rotate"))"
    for b in /sys/class/backlight/*; do
      [ -d "$b" ] && echo "backlight: $(cat $b/brightness 2>/dev/null)/$(cat $b/max_brightness 2>/dev/null) em $(basename $b)"
    done
  '

  titulo "áudio"
  no_aparelho '
    echo "cards:     $(grep -c "^ *[0-9]" /proc/asound/cards 2>/dev/null || echo 0)"
    grep -E "^ *[0-9]" /proc/asound/cards 2>/dev/null | sed "s/^/           /"
    if [ -x /usr/sbin/alsactl ]; then
      /usr/sbin/alsactl -f /tmp/diag.state store 2>/dev/null &&
        grep -A2 "Master Playback Volume" /tmp/diag.state | grep value.0 | sed "s/^/           Master: /"
      rm -f /tmp/diag.state
    fi
  '

  titulo "entrada"
  no_aparelho '
    for e in /dev/input/event*; do
      [ -e "$e" ] || continue
      n=$(basename $e)
      nome=$(cat /sys/class/input/$n/device/name 2>/dev/null)
      printf "  %-14s %s\n" "$n" "$nome"
    done
  '

  titulo "bibliotecas"
  no_aparelho '
    for l in libSDL2-2.0.so.0 libSDL2_ttf-2.0.so.0 libasound.so.2 libfreetype.so.6; do
      if [ -e "/usr/lib/$l" ]; then printf "  %-24s presente\n" "$l"; else printf "  %-24s AUSENTE\n" "$l"; fi
    done
    echo "  fonte TTF: $(find /usr/share/fonts -name "*.ttf" 2>/dev/null | head -1 || true)"
  '

  titulo "configuração do Giochi"
  no_aparelho '
    for f in /user/.config/giochi/brightness /user/.config/giochi/volume /user/.config/giochi/rotation; do
      if [ -f "$f" ]; then printf "  %-38s = %s\n" "$(basename $f)" "$(cat $f)"; else printf "  %-38s ausente\n" "$(basename $f)"; fi
    done
    if [ -f /etc/giochi/buttons.map ]; then
      echo "  buttons.map: $(grep -cE "^[a-z]" /etc/giochi/buttons.map) entradas"
    fi
  '

  titulo "boot e init"
  no_aparelho '
    if grep -q "giochi-init" /etc/inittab 2>/dev/null; then
      echo "  inittab:    giochi-init declarado"
    else
      echo "  inittab:    giochi-init AUSENTE (a UI não sobe no boot)"
    fi
    echo "  giochi-init: $([ -x /usr/bin/giochi-init ] && echo presente || echo ausente)"
    if [ -f /proc/device-tree/i2c@fdd40000/pmic@20/compatible ]; then
      echo "  PMIC:       $(tr -d "\0" < /proc/device-tree/i2c@fdd40000/pmic@20/compatible 2>/dev/null)"
    fi
  '

  titulo "processo do launcher"
  no_aparelho "$TRECHO_MATAR_LAUNCHER"'
    p=$(pids_launcher)
    if [ -z "$p" ]; then
      # "não está rodando" não é diagnóstico: a tela está preta e o usuário não
      # sabe se é cabo, imagem ou software. Medido no X55 em 02/12/2026, imagem
      # `main-b522faa3`: o launcher caiu 5 vezes no boot com `No available video
      # device`, o `giochi-init` desistiu (`RESTART_MAX`) e passou a dormir —
      # e a tela ficou preta **sem uma palavra**. O supervisor está vivo, então
      # `pidof giochi-init` respondendo não é sinal de saúde.
      echo "  rodando:   NÃO"
      if [ -n "$(pids_init)" ]; then
        echo "  supervisor: vivo (pid $(pids_init)) — mas sem launcher: a cota"
        echo "              de reinício pode ter esgotado (RESTART_MAX), e nesse"
        echo "              caso ele dorme por 1 h sem tocar na tela"
      fi
      echo "  conserto:  bash scripts/aparelho.sh subir"
    else
      echo "  rodando:   sim (pid $p)"
      echo "  DRM:       $(ls -l /proc/$p/fd 2>/dev/null | grep -c dri) descritores"
      echo "  entrada:   $(ls -l /proc/$p/fd 2>/dev/null | grep -c "input/event") descritores"
      echo "  binário:   $(ls -l '"$DESTINO_BIN"' 2>/dev/null | awk "{print \$5\" bytes\"}")"
    fi
  '
}

cmd_instalar() {
  exigir_aparelho
  titulo "compilando e instalando"
  # O script de cross-compile já sabe compilar e instalar; aqui só delegamos para
  # não duplicar a lógica de sysroot e wrapper de link.
  GIOCHI_DEVICE="$HOST" bash "$RAIZ/scripts/compilar-launcher-arm64.sh" --instalar "root@$HOST" \
    || morrer "falha na compilação/instalação"

  titulo "conferindo integridade"
  local remoto local_h
  remoto=$(no_aparelho "sha256sum $DESTINO_BIN | cut -d' ' -f1")
  local_h=$(sha256sum "$RAIZ/app/device/launcher/bin/giochi-launcher" | cut -d' ' -f1)
  if [ "$remoto" = "$local_h" ]; then
    ok "sha256 idêntico ($(printf '%s' "$local_h" | cut -c1-16)…)"
  else
    morrer "sha256 diferente: remoto=$remoto local=$local_h"
  fi
}

cmd_subir() {
  exigir_aparelho

  # `pidof` em vez de `pkill -f`: `pkill -f giochi-launcher` casa com o próprio
  # shell que executa o comando (a linha de comando contém o nome) e mata a
  # sessão SSH antes de fazer o resto. Já aconteceu.
  #
  # Com `giochi-init` rodando, matar o launcher é só pedir um reinício a ele —
  # e é o `giochi-init` quem traz o novo, não este script. Sem supervisor, o
  # kill limpa uma instância manual anterior.
  local init_pid
  init_pid=$(pid_do_giochi_init)
  if [ -z "$init_pid" ]; then
    no_aparelho "$TRECHO_MATAR_LAUNCHER"'p=$(pids_launcher); [ -n "$p" ] && kill $p 2>/dev/null; sleep 1; true'
  fi

  # `[ -x ]` não imprime nada nem quando dá certo, então é preciso um eco
  # explícito: sem ele `... | grep -q .` falha sempre e a mensagem diz que o
  # binário não existe mesmo existindo.
  if ! no_aparelho "[ -x $DESTINO_BIN ] && echo PRESENTE" | grep -q PRESENTE; then
    morrer "$DESTINO_BIN não existe ou não é executável — rode 'instalar'"
  fi

  titulo "iniciando"
  iniciar_launcher | while IFS= read -r linha; do
    case "$linha" in
      MORREU) falha "o launcher não subiu" ;;
      pid=*)  ok "${linha}" ;;
      *)      printf '  %s\n' "$linha" ;;
    esac
  done
}

cmd_parar() {
  exigir_aparelho
  local saida init_pid
  init_pid=$(pid_do_giochi_init)
  saida=$(no_aparelho "$TRECHO_MATAR_LAUNCHER"'p=$(pids_launcher); if [ -z "$p" ]; then echo NADA; else kill $p 2>/dev/null; sleep 2; echo "PARADO $p"; fi')
  case "$saida" in
    NADA)    aviso "já não estava rodando" ;;
    PARADO*) ok "parado (${saida#PARADO })" ;;
    *)       falha "$saida" ;;
  esac

  # Com `giochi-init` rodando, "parado" é uma meia-verdade: ele reinicia o
  # launcher sozinho. Dizer isso é o que evita a próxima sessão caçar um
  # processo zumbi que na verdade é um respawn funcionando.
  if [ -n "$init_pid" ]; then
    local agora
    agora=$(no_aparelho "$TRECHO_MATAR_LAUNCHER"'pids_launcher' | tr -d '\r')
    if [ -n "$agora" ]; then
      aviso "o launcher voltou como $agora — giochi-init (pid $init_pid) o reinicia"
      printf '  para parar de verdade: mate o giochi-init, ou desligue o aparelho\n'
    fi
  fi
}

cmd_log() {
  exigir_aparelho
  # `launcher.log` é escrito pelo próprio app (inclusive quando iniciado pelo
  # giochi-init, cujo stderr ia só para a serial). `init.log` é do supervisor:
  # mostra o status de cada saída e a cota de reinício. `/tmp/giochi.log` só
  # existe quando `subir` iniciou o launcher sem giochi-init.
  titulo "log do launcher (/user/.giochi/launcher.log)"
  no_aparelho 'if [ -f /user/.giochi/launcher.log ]; then tail -80 /user/.giochi/launcher.log; else echo "(sem /user/.giochi/launcher.log — o launcher ainda não gravou log neste /user)"; fi'

  titulo "log do supervisor (/user/.giochi/init.log)"
  no_aparelho 'if [ -f /user/.giochi/init.log ]; then tail -40 /user/.giochi/init.log; else echo "(sem /user/.giochi/init.log)"; fi'

  no_aparelho 'if [ -f /run/giochi/launcher-parado ]; then echo "supervisor desistiu:"; cat /run/giochi/launcher-parado; fi'

  titulo "log manual ($LOG)"
  no_aparelho "if [ -f $LOG ]; then tail -40 $LOG; else echo '(sem log manual — só existe quando subir iniciou o launcher sem giochi-init)'; fi"
}

# Gera o catálogo do aparelho a partir dos metadados e envia.
#
# ## Por que este subcomando existe
#
# Até 04/11/2026 o `/opt/giochi/apps/index.json` era escrito **à mão**. Instalei
# dois apps e o aparelho continuou mostrando **um** cartão até eu reescrever o
# JSON — e um app instalado fora dele fica invisível, sem erro em lugar nenhum:
# nem no app, nem no log, nem na tela.
#
# Agora o catálogo é **projeção** de `app/apps.json` + os `metadata.json`. Quem
# gera é `scripts/gerar-catalogo.mjs`, que também diz o que ficou de fora e por
# quê — a parte que faltava para "instalei e não apareceu" deixar de ser mistério.
#
# Ordem: gera primeiro, envia depois. Se a geração falhar, o aparelho continua
# com o catálogo anterior em vez de ficar sem nenhum.
cmd_catalogo() {
  exigir_aparelho
  titulo "catálogo"

  local temp
  temp=$(mktemp "${TMPDIR:-/tmp}/giochi-catalogo.XXXXXX.json")
  local instalados="$temp.instalados.json"

  # O aparelho é a única fonte que não pode mentir sobre o que está instalado:
  # um pacote da loja não existe no repositório. Sem esta colheita, instalar um
  # jogo pela loja o deixaria fora do catálogo e invisível **sem erro**.
  if colher_instalados "$instalados" 2>&1 | sed 's/^/  /'; then
    :
  else
    aviso "não consegui ler os apps instalados; o catálogo terá só os do repositório"
    printf '[]\n' > "$instalados"
  fi

  # `--lista` vai para stderr do gerador; aqui interessa o que ele decide.
  if ! node "$RAIZ/scripts/gerar-catalogo.mjs" --saida "$temp" --instalados "$instalados" 2>"$temp.avisos"; then
    falha "não consegui gerar o catálogo"
    sed 's/^/  /' "$temp.avisos" >&2 2>/dev/null
    rm -f "$temp" "$temp.avisos" "$instalados"
    return 1
  fi

  local quantos
  quantos=$(node -e "const d=require('$temp');console.log(d.apps.length)" 2>/dev/null || echo '?')
  ok "gerado: $quantos app(s)"
  # Os avisos são o que responde "por que meu app não aparece".
  sed 's/^/  /' "$temp.avisos" 2>/dev/null
  rm -f "$temp.avisos" "$instalados"

  # ── conferência NO APARELHO ────────────────────────────────────────────
  #
  # O gerador checa o binário na árvore do repositório. Quem importa é o
  # aparelho: um app presente no repo e **não instalado** entraria no catálogo
  # e viraria cartão morto — o usuário aperta e nada acontece, sem mensagem.
  #
  # É a mesma regra que já vale do lado do repo ("catálogo apontando para
  # binário ausente é pior que catálogo vazio"), aplicada onde ela decide.
  local pares
  pares=$(node -e "
    const d = require('$temp');
    for (const a of d.apps) console.log([a.id, a.dir, a.entrypoint].join('|'));
  " 2>/dev/null)

  local faltando="" linha
  # Lê de um descritor **dedicado** (3), não do stdin: um comando dentro de
  # `while read` que leia stdin encerra o laço na primeira linha, e foi
  # exatamente isso que fez o catálogo examinar só o primeiro app. O
  # `no_aparelho` já fecha o stdin; esta é a segunda tranca, porque a primeira
  # protege só quem passa por ele.
  while IFS='|' read -r _id dir entry <&3; do
    [ -n "${entry:-}" ] || continue
    if ! no_aparelho "[ -x '$dir/$entry' ] && echo SIM" | grep -q SIM; then
      faltando="$faltando $_id"
    fi
  done 3<<< "$pares"

  if [ -n "$faltando" ]; then
    aviso "não instalado(s) no aparelho:$faltando"
    printf '  esses saem do catálogo — cartão que abre nada é pior que cartão ausente\n'
    printf '  instale com: bash scripts/compilar-launcher-arm64.sh --app <nome> --instalar\n'
    node -e "
      const fs = require('fs');
      const p = '$temp';
      const d = JSON.parse(fs.readFileSync(p, 'utf8'));
      const fora = new Set('$faltando'.trim().split(/\\s+/));
      d.apps = d.apps.filter((a) => !fora.has(a.id));
      fs.writeFileSync(p, JSON.stringify(d, null, 2) + '\n');
      console.error('  catálogo reduzido para ' + d.apps.length + ' app(s)');
    " || { falha "não consegui filtrar o catálogo"; rm -f "$temp"; return 1; }
  fi

  local destino="/opt/giochi/apps/index.json"
  no_aparelho "mkdir -p /opt/giochi/apps" >/dev/null 2>&1

  # Envia para um temporário e move: um `scp` interrompido no meio deixaria
  # JSON truncado no lugar do catálogo bom, e o launcher leria lixo.
  if "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q "$temp" "root@$HOST:$destino.novo" 2>/dev/null &&
     no_aparelho "chmod 644 $destino.novo && mv $destino.novo $destino && echo MOVIDO" |
       grep -q MOVIDO; then
    ok "publicado em $destino"
  else
    falha "não consegui publicar em $destino"
    rm -f "$temp"
    return 1
  fi
  rm -f "$temp"

  # Conferência pelo lado do aparelho: quantos apps o launcher vai ver.
  local visto
  visto=$(no_aparelho "grep -c '\"id\"' $destino 2>/dev/null || echo 0")
  case "$visto" in
    0) aviso "catálogo vazio no aparelho — nenhum app vai aparecer na tela" ;;
    *) ok "$visto app(s) no catálogo do aparelho" ;;
  esac

  printf '\n  o launcher lê o catálogo na abertura. Se ele já está rodando e você\n'
  printf '  quer ver a lista nova: bash scripts/aparelho.sh parar && bash scripts/aparelho.sh subir\n'
}

# Traz o log de boot do aparelho.
#
# **Regravar o cartão apaga `/root/giochi-boot.log`** — o mesmo cartão serve os
# dois lados. Um boot que deu errado só é diagnosticável se o log for lido antes
# da regravação, e confiar na memória para isso é frágil: o momento de regravar é
# justamente quando se quer "resolver logo". Ter o comando reduz a chance de
# perder a evidência por esquecimento.
#
# Guarda em `dist/`, que é ignorado pelo git, com a data no nome para que dois
# boots ruins não se sobrescrevam.
# ── pacotes da loja ────────────────────────────────────────────────────

#
# Instala um `.giochi` no aparelho.
#
# ## O que é verificado, e onde
#
# No **PC**, antes de enviar: estrutura (ordem dos membros, entrypoint
# executável), SHA-256 e assinatura Ed25519. O PC é a máquina de quem publica, e
# um pacote corrompido não deve nem atravessar o cabo.
#
# No **aparelho**, depois de extrair: o `entrypoint` existe e é executável. É a
# mesma checagem que `catalogo` faz, e é a que pega o erro que só aparece lá —
# permissão perdida na cópia, arquitetura errada, dependência ausente.
#
# ## Por que o catálogo é republicado no fim
#
# Um pacote instalado e não catalogado é **invisível sem erro**: o arquivo está
# no disco, o usuário não vê o cartão. Foi exatamente o que aconteceu quando o
# `index.json` era escrito à mão (1 jogo na tela, 3 no disco).
cmd_instalar_pacote() {
  exigir_aparelho
  # `--aceitar-sideload`: instala pacote **sem assinatura** — jogo importado do
  # itch.io sai assim de propósito (assinar com a nossa chave diria que a Giochi
  # o publicou). Sem a opção, o pacote reprova com "manifesto ausente", e é o
  # certo: quem não assinou não tem procedência verificada.
  local aceitar=""
  local arquivo=""
  local _a
  for _a in "$@"; do
    case "$_a" in
      --aceitar-sideload) aceitar="--aceitar-sideload" ;;
      -*) falha "opção desconhecida: $_a" ;;
      *) arquivo="$_a" ;;
    esac
  done
  if [ -z "$arquivo" ]; then
    falha "informe o pacote: aparelho.sh instalar-pacote [--aceitar-sideload] <arquivo.giochi>"
    return 1
  fi
  if [ ! -f "$arquivo" ]; then
    falha "pacote não existe: $arquivo"
    return 1
  fi

  titulo "verificando $(basename "$arquivo")"

  # A chave de verificação é a **do aparelho**, não uma do PC.
  #
  # Quem decide se um pacote é aceito é o aparelho, e ele verifica com
  # `/etc/giochi/loja-publica.pem` (o caminho que o `Giochi System` versiona). O
  # PC tem a sua própria chave, de outra geração, e usá-la aqui recusa todo
  # pacote assinado com a chave da loja: medido em 07/11/2026 no R35S —
  # `FALHA: assinatura Ed25519 não confere` num pacote que o próprio aparelho
  # aprovava (`OK assinatura confere`). Divergência silenciosa entre os dois
  # lados, e o sintoma aparecia como "pacote corrompido".
  #
  # Sem chave no aparelho, o script diz que não conseguiu verificar em vez de
  # usar uma chave qualquer — verificar contra a chave errada é pior que não
  # verificar, porque produz um veredito.
  local chave_aparelho
  chave_aparelho="$(mktemp -d)/loja-publica.pem"
  local chave_para_verificar=()
  if no_aparelho 'test -f /etc/giochi/loja-publica.pem && echo SIM' | grep -q SIM; then
    if "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q "root@$HOST:/etc/giochi/loja-publica.pem" "$chave_aparelho" 2>/dev/null; then
      ok "chave de verificação: a do aparelho (/etc/giochi/loja-publica.pem)"
      chave_para_verificar=(--chave-publica "$chave_aparelho")
    fi
  fi
  if [ "${#chave_para_verificar[@]}" -eq 0 ]; then
    aviso "o aparelho não tem /etc/giochi/loja-publica.pem"
    aviso "verificando com a chave do PC — o aparelho NÃO vai conferir a assinatura"
  fi

  if [ -n "$aceitar" ]; then
    aviso "--aceitar-sideload: pacote de terceiro, procedência NÃO verificada"
  fi
  if ! node "$RAIZ/scripts/verificar-pacote.mjs" "$arquivo" $aceitar "${chave_para_verificar[@]}" | sed 's/^/  /'; then
    falha "pacote recusado — não foi enviado"
    return 1
  fi

  # O slug vem do próprio pacote, não do nome do arquivo: renomear o arquivo não
  # pode mudar onde ele é instalado.
  local meta
  meta=$(node -e "
    const { readFileSync } = require('fs');
    const m = require('$RAIZ/scripts/lib/publicar.mjs');
    const p = readFileSync('$arquivo');
    const meta = [...m.lerTar(p)].find((x) => x.caminho === 'metadata.json');
    const j = JSON.parse(meta.conteudo.toString('utf8'));
    console.log(JSON.stringify(j));
  " 2>/dev/null)
  if [ -z "$meta" ]; then
    falha "não consegui ler o metadata.json do pacote"
    return 1
  fi

  local slug destino
  slug=$(printf '%s' "$meta" | node -e "
    let s=''; process.stdin.on('data',d=>s+=d).on('end',()=>{
      const j = JSON.parse(s);
      // Sem slug no metadata, o título vira slug: é o que o usuário veria.
      const base = (j.slug || j.title || '').toString();
      console.log(base.toLowerCase().normalize('NFD').replace(/[\\u0300-\\u036f]/g,'')
        .replace(/[^a-z0-9]+/g,'-').replace(/^-|-$/g,'') || 'app');
    })")
  # App da loja vai para `/user`, **não** para `/opt`.
  #
  # O contrato em `app/apps.json`/`AGENTS.md` diz: `distribution: store` é
  # instalado em `/user` pela loja e **não faz parte da imagem assinada**. Isso
  # não é organização de pastas — é o que permite vender app GPL: o pacote
  # baixado fica fora da imagem, o comprador pode substituí-lo, e a GPL-3.0 §6
  # se resolve sem entregar chave nenhuma.
  #
  # A primeira versão instalava em `/opt/giochi/apps`, que é o mesmo lugar dos
  # apps da imagem. Funcionava, e destruía exatamente o argumento que justifica
  # a loja existir neste desenho.
  destino="/user/apps/$slug"

  titulo "instalando em $destino"

  # ## O pacote vai para a partição de dados, **não** para `/tmp`
  #
  # `/tmp` no aparelho é tmpfs: 983 MB de **RAM**. Enquanto o `/user` tinha
  # 702 MiB, pacote grande nem chegava aqui (a recusa de espaço acontecia
  # antes). Com os 115 GiB da imagem de 01/12/2026, um jogo de 804 MB passou a
  # ser possível — e o `scp` para `/tmp` truncava o arquivo quando a tmpfs
  # enchia. O sintoma era `tar recusou o pacote (corrompido, ou não é tar)`,
  # que manda procurar defeito no empacotador, não no destino do `scp`.
  #
  # O caminho é fixo e não aleatório de propósito: o `extrair-pacote.sh` recebe
  # só o destino, e um nome previsível mantém o par de scripts legível.
  local remoto="/user/.giochi-incoming.giochi"
  if ! "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q "$arquivo" "root@$HOST:$remoto" 2>/dev/null; then
    falha "não consegui enviar o pacote"
    return 1
  fi

  # O extrator é um script **do aparelho**, copiado junto com o pacote.
  #
  # A primeira versão montava um `sh -c` com aspas dentro de aspas dentro de
  # `ssh`, e o shell comeu o `$(...)`: `sh: "bin/giochi-pacman": unknown
  # operand`. Copiar um arquivo custa um `scp` e elimina a classe.
  if ! "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q "$RAIZ/scripts/lib/extrair-pacote.sh" \
       "root@$HOST:/tmp/extrair-pacote.sh" 2>/dev/null; then
    falha "não consegui enviar o extrator"
    return 1
  fi

  local saida
  saida=$(no_aparelho "sh /tmp/extrair-pacote.sh '$remoto' '$destino'; rm -f /tmp/extrair-pacote.sh '$remoto'" 2>&1)

  # O veredito é uma **linha** com prefixo, e o resto da saída é diagnóstico.
  # A versão anterior casava `$saida` inteira contra `OK*`, então qualquer
  # aviso antes do veredito (o `cp` reclamando de dono, por exemplo) fazia uma
  # instalação bem-sucedida ser anunciada como FALHA — e o app ficava lá.
  local veredito
  veredito=$(printf '%s\n' "$saida" | grep -E '^(OK|ERRO) ' | tail -1)
  case "$veredito" in
    OK*)
      ok "extraído: ${veredito#OK }"
      ;;
    ERRO*)
      falha "${veredito#ERRO }"
      no_aparelho "rm -f '$remoto'" >/dev/null 2>&1
      return 1
      ;;
    *)
      falha "instalação falhou (sem veredito): $saida"
      return 1
      ;;
  esac

  # Republica o catálogo incluindo o que está instalado no aparelho.
  cmd_catalogo >/dev/null 2>&1 || { aviso "instalado, mas o catálogo não foi republicado"; return 1; }
  ok "catálogo republicado"

  printf '\n  o launcher lê o catálogo na abertura:\n'
  printf '  bash scripts/aparelho.sh parar && bash scripts/aparelho.sh subir\n'
}

#
# Instala os `.giochi` que estiverem na partição do cartão.
#
# ## O que descobriu-se medindo o X55 (06/11/2026)
#
# O aparelho **não tem eMMC**: o sistema roda do próprio cartão SD
# (`mmcblk1`, "SD128", 128 GB). A tabela de partições usa ~1,9 GiB:
#
#     mmcblk1p1  256 MiB  FAT32  GIOCHI_BOOT
#     mmcblk1p2  1,7 GiB  ext4   rootfs   ← o sistema em execução
#     (resto)   116,5 GiB NÃO ALOCADO
#
# E a `GIOCHI_BOOT` **não é montada** em lugar nenhum (nem no `fstab`). Como ela
# é FAT32, qualquer PC a lê — é o caminho natural para levar um jogo sem SSH.
# Montar aqui é medida de app porque o sistema não a monta: mesmo motivo do
# `ip link set up` no Wi-Fi, que o `S40wifi` também não faz.
#
# Montagem **somente leitura**: o app não tem o que escrever no cartão, e um
# `rw` num FAT32 com o sistema rodando do mesmo cartão é risco sem retorno.
cmd_internet() {
  # O console **não tem internet por construção**, e isso não é defeito até
  # alguém tentar atualizar o PortMaster.
  #
  # Medido no X55 em 02/12/2026: `ip route` só mostra o link do `usb0`,
  # `/etc/resolv.conf` está vazio, e `ping 1.1.1.1` responde `Network is
  # unreachable`. O `udhcpd` do aparelho não anuncia gateway (§12.66 do
  # GIOCHI-SYSTEM — o console não sai para a internet sozinho). O PortMaster
  # então abre em `offline mode`, não atualiza a lista e não instala port, e a
  # mensagem dele («No internet connection found») faz o usuário concluir que o
  # programa está quebrado.
  #
  # ## Quem implementa isto é o `giochi-net`, do sistema
  #
  # A primeira versão deste subcomando fazia tudo por conta própria — e ficou
  # pior que a do sistema: ela deixava a rota default posta mesmo quando o PC
  # não fazia NAT, o que transforma "sem internet" em "tráfego que some". O
  # `giochi-net` prova com `nc -z 1.1.1.1 443` e **desfaz** quando não alcança.
  #
  # Duas implementações da mesma regra envelhecem diferente — a lição do
  # `giochi-ports` (§1.1). Aqui o PC **chama** o que já existe no aparelho, e
  # mantém um caminho de reserva só para imagem anterior ao `giochi-net`.
  local acao="estado"
  local ssid="" senha=""
  while [ "$#" -gt 0 ]; do
    case "$1" in
      --ligar) acao="ligar" ;;
      --desligar) acao="desligar" ;;
      --wifi)
        acao="wifi"
        shift
        [ "$#" -gt 0 ] || { falha '--wifi pede o SSID: aparelho.sh internet --wifi "MinhaRede" [senha]'; return 1; }
        ssid="$1"
        if [ "$#" -gt 1 ] && [ "${2#-}" = "$2" ]; then shift; senha="$1"; fi
        ;;
      -*) falha "opção desconhecida: $1" ; return 1 ;;
      *) falha "argumento desconhecido: $1" ; return 1 ;;
    esac
    shift
  done

  exigir_aparelho
  titulo "internet do console"

  local tem_giochi_net=""
  tem_giochi_net=$(no_aparelho 'command -v giochi-net 2>/dev/null' || true)

  if [ -n "$tem_giochi_net" ]; then
    # `giochi-net` já mede no aparelho, já imprime o que quebra e já traz as
    # duas saídas (Wi-Fi e NAT do PC, com os comandos de Linux **e** Windows).
    case "$acao" in
      estado) no_aparelho 'giochi-net' ;;
      ligar) no_aparelho 'giochi-net --usb' ;;
      desligar) no_aparelho 'giochi-net --limpar' ;;
      wifi)
        # A senha vai por argumento posicional dentro de aspas simples do `sh`
        # remoto: `_aspas_sh` escapa o que quebraria a citação.
        if [ -n "$senha" ]; then
          no_aparelho "giochi-net --wifi $(_aspas_sh "$ssid") $(_aspas_sh "$senha")"
        else
          no_aparelho "giochi-net --wifi $(_aspas_sh "$ssid")"
        fi
        ;;
    esac
    return $?
  fi

  # ── imagem anterior ao `giochi-net` ──────────────────────────────────────
  aviso "esta imagem não tem o giochi-net — usando o caminho de reserva"
  local tem_internet
  tem_internet=$(no_aparelho 'timeout 6 ping -c1 -W4 1.1.1.1 >/dev/null 2>&1 && echo SIM || echo NAO')

  case "$acao" in
    estado)
      if [ "$tem_internet" = "SIM" ]; then
        ok "o console alcança a internet"
        no_aparelho 'ip route | grep default | head -1' | sed 's/^/  /'
        return 0
      fi
      aviso "o console NÃO alcança a internet"
      echo
      echo "  o que isso quebra, e não é o PortMaster estar quebrado:"
      echo "    · ele abre em modo offline («No internet connection found»)"
      echo "    · «atualizar» não baixa a lista de ports"
      echo "    · «instalar» não baixa port nenhum"
      echo
      # `grep -c` devolve **1 quando conta zero**: com `|| echo 0` a linha saía
      # "0\n0 servidor(es)". `awk` conta sem código de saída a interpretar.
      no_aparelho 'echo "  rota:  $(ip route 2>/dev/null | head -2 | tr "\n" " ")"
                  echo "  dns:   $(awk "/nameserver/{n++} END{print n+0}" /etc/resolv.conf 2>/dev/null) servidor(es) em /etc/resolv.conf"
                  echo "  wi-fi: wlan0 $(ip -o link show wlan0 2>/dev/null | sed -n "s/.*state \\([A-Z]*\\).*/\\1/p")$(command -v wpa_cli >/dev/null && echo " · wpa_cli presente")"'
      echo
      echo "  dois caminhos:"
      echo "    1. Wi-Fi (não precisa de root no PC):"
      echo "         bash scripts/aparelho.sh internet --wifi \"SSID\" 'senha'"
      echo "    2. USB compartilhado (precisa de root no PC):"
      echo "         bash scripts/aparelho.sh internet --ligar"
      ;;
    ligar)
      local ip_pc_usb dev_pc_usb saida_pc
      ip_pc_usb=$(ip route get "$HOST" 2>/dev/null | sed -n 's/.*src \([0-9.]*\).*/\1/p' | head -1)
      dev_pc_usb=$(ip route get "$HOST" 2>/dev/null | sed -n 's/.*dev \([^ ]*\).*/\1/p' | head -1)
      saida_pc=$(ip route show default 2>/dev/null | awk 'NR==1{print $5}')
      if [ -z "$ip_pc_usb" ] || [ -z "$dev_pc_usb" ]; then
        falha "não achei o caminho até $HOST — o cabo do console está ligado?"
        return 1
      fi
      no_aparelho 'ip route replace default via '"$ip_pc_usb"' dev usb0 2>&1 || true
                  printf "nameserver 1.1.1.1\nnameserver 8.8.8.8\n" > /etc/resolv.conf' >/dev/null
      ok "rota default e DNS postos no console (via $ip_pc_usb)"
      if [ -z "$saida_pc" ]; then
        falha "este PC não tem rota default — ligue-o na internet primeiro"
        return 1
      fi
      echo
      echo "  falta o NAT no PC, que exige root. Rode:"
      echo "    sudo sysctl -w net.ipv4.ip_forward=1"
      echo "    sudo iptables -t nat -A POSTROUTING -o $saida_pc -j MASQUERADE"
      echo "    sudo iptables -A FORWARD -i $dev_pc_usb -o $saida_pc -j ACCEPT"
      echo "    sudo iptables -A FORWARD -i $saida_pc -o $dev_pc_usb -m state --state RELATED,ESTABLISHED -j ACCEPT"
      echo
      echo "  (o PC sai por $saida_pc; o console entra por $dev_pc_usb, com $ip_pc_usb)"
      ;;
    desligar)
      no_aparelho 'ip route del default 2>/dev/null; : > /etc/resolv.conf' >/dev/null
      ok "rota default e DNS removidos do console"
      ;;
    wifi)
      falha "esta imagem não tem o giochi-net, que é quem conecta no Wi-Fi"
      echo "  caminho alternativo: launcher › Config › Wi-Fi"
      return 1
      ;;
  esac
}

#: O relogio que o TLS recusa quando esta para tras.
#:
#: Medido no X55 em 02/12/2026, imagem main-32767e1: `date` dizia
#: **2017-08-05**, e o `urllib` do PortMaster falhava com:
#:
#:     URLError: [SSL: CERTIFICATE_VERIFY_FAILED]
#:     certificate verify failed: certificate is not yet valid (_ssl.c:1010)
#:
#: Nao e rede: e o `notBefore` do certificado do GitHub estar no futuro para um
#: relogio de 2017. `ping`, TCP e DNS funcionam, e **todo** download HTTPS falha
#: com uma mensagem que parece problema de certificado. Com a data certa, o
#: mesmo `urlopen` responde 200 e 1526 ports.
#:
#: A causa de fundo e do sistema (nao ha RTC preservado nem NTP): pedido proprio
#: no §17. Do lado do app, este comando mede e conserta.
cmd_relogio() {
  exigir_aparelho
  titulo "relogio do console"
  local do_pc do_aparelho
  do_pc=$(date -u '+%Y-%m-%d %H:%M:%S')
  do_aparelho=$(no_aparelho 'date -u "+%Y-%m-%d %H:%M:%S"' 2>/dev/null | tr -d '\r')
  echo "  PC:      $do_pc UTC"
  echo "  console: $do_aparelho UTC"
  local dif
  dif=$(python3 - "$do_pc" "$do_aparelho" 2>/dev/null <<'PY'
import sys, datetime
def e(s):
    return datetime.datetime.strptime(s.strip(), "%Y-%m-%d %H:%M:%S").timestamp()
try:
    print(int(e(sys.argv[1]) - e(sys.argv[2])))
except Exception:
    print("?")
PY
)
  if [ "${dif:-?}" = "?" ]; then
    aviso "nao consegui comparar os relogios"
    return 1
  fi
  local abs=${dif#-}
  if [ "$abs" -lt 60 ]; then
    ok "diferenca de ${dif}s — dentro do aceitavel"
    return 0
  fi
  aviso "o console esta $dif segundo(s) fora do PC (${abs}s)"
  if [ "$dif" -gt 0 ]; then
    aviso "o console esta no PASSADO — todo HTTPS vai falhar com"
    aviso "  'certificate is not yet valid' (medido: 2017 em vez de 2026)"
  fi
  echo
  echo "  conserto: bash scripts/aparelho.sh relogio --acertar"
}

cmd_relogio_acertar() {
  exigir_aparelho
  titulo "acertando o relogio do console"
  local agora
  agora=$(date -u '+%Y-%m-%d %H:%M:%S')
  no_aparelho "date -u -s '$agora' >/dev/null 2>&1" || true
  ok "console em $(no_aparelho 'date -u "+%Y-%m-%d %H:%M:%S"' 2>/dev/null | tr -d '\r') UTC"
  # A mensagem antiga dizia "nao ha RTC preservado nem NTP". Isso deixou de ser
  # verdade em 02/12/2026: o `S50hwclock` do sistema tem três fontes (arquivo em
  # `/user/.giochi/relogio`, NTP, RTC) e grava no desligamento. O que continua
  # valendo é o RTC desta placa **não segurar** a hora entre desligamentos.
  aviso "o RTC desta placa nao segura a hora: quem persiste e o /user/.giochi/relogio"
  echo "  para gravar agora (o que o desligamento faria):"
  echo "    ssh root@\$HOST /etc/init.d/S50hwclock stop"
  echo "  para o PortMaster baixar a lista agora:"
  echo "    bash scripts/aparelho.sh portmaster --lista"
  echo "  (a lista tambem baixa sozinha no aparelho, com rede e relogio certo)"
}

cmd_lista_ports() {
  # A aba de ports do PortMaster vinha **vazia**, e não era caminho errado.
  #
  # Medido no X55 em 02/12/2026: `config/020_portmaster.source.json` tinha
  # `"data": {}` e `"last_checked": null`. A lista é **remota**
  # (`…/PortMaster-New/releases/latest/download/ports.json`), e o console não
  # tem internet (§7.4). O `source/base.py:45-49` então chama `load()`, que lê o
  # cache — vazio, lista vazia.
  #
  # Este comando baixa o `ports.json` **no PC** (que tem internet), manda para o
  # aparelho e roda lá a transformação que o PortMaster faria, chamando as
  # funções **deles** (`scripts/lib/pm-lista.py`). Com o cache preenchido a lista
  # aparece offline — medido: 1526 ports.
  exigir_aparelho
  titulo "lista de ports do PortMaster"

  local url="https://github.com/PortsMaster/PortMaster-New/releases/latest/download/ports.json"
  local cfg="/user/ports/PortMaster/config/020_portmaster.source.json"

  if ! no_aparelho "test -f '$cfg' && echo SIM" | grep -q SIM; then
    falha "o PortMaster não está instalado ($cfg ausente)"
    echo "  rode antes: bash scripts/aparelho.sh portmaster"
    return 1
  fi

  # O `trap ... RETURN` roda **depois** de a função sair, quando um `local` já
  # não existe — com `set -u` isso vira `tmp: variável não associada`, medido ao
  # rodar o comando. Variável global de nome improvável evita a colisão.
  _PM_LISTA_TMP=$(mktemp -d)
  trap 'rm -rf "${_PM_LISTA_TMP:-}"' RETURN
  local tmp="$_PM_LISTA_TMP"

  echo "  baixando ports.json (o PC tem internet, o console não)"
  if ! timeout 180 curl -sL "$url" -o "$tmp/ports.json" 2>/dev/null; then
    falha "não baixei $url"
    echo "  este comando precisa de internet **no PC**"
    return 1
  fi
  local tamanho
  tamanho=$(wc -c < "$tmp/ports.json" | tr -d ' ')
  if [ "${tamanho:-0}" -lt 1000 ]; then
    falha "o download saiu com $tamanho bytes — não é o ports.json"
    return 1
  fi
  ok "ports.json: $((tamanho / 1024)) KB"

  "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q "$tmp/ports.json" "root@$HOST:/user/.ports.json" 2>/dev/null \
    || { falha "não consegui enviar o ports.json"; return 1; }
  "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q "$RAIZ/scripts/lib/pm-lista.py" "root@$HOST:/user/.pm-lista.py" 2>/dev/null \
    || { falha "não consegui enviar o indexador"; return 1; }

  echo "  indexando no aparelho (com as funções do próprio PortMaster)"
  local saida
  saida=$(no_aparelho "PYTHONPATH=/user/ports/PortMaster/pylibs:/user/ports/PortMaster/exlibs \
    python3 /user/.pm-lista.py /user/.ports.json '$cfg' 2>&1 | grep -v '^20[0-9][0-9]-'" || true)
  no_aparelho "rm -f /user/.ports.json /user/.pm-lista.py" >/dev/null 2>&1 || true

  if printf '%s' "$saida" | grep -q "^ports: "; then
    ok "$saida"
  else
    falha "não indexou"
    printf '%s\n' "$saida" | tail -6 | sed 's/^/    /'
    return 1
  fi

  aviso "as capas das portas NÃO vêm sem rede: só a lista"
  aviso "instalar um port continua precisando de internet (§7.4)"
}

cmd_autoinstalar() {
  # Os `autoinstall/` do PortMaster — a pasta em que se larga um `.zip` e ele se
  # instala sozinho. **Medido no X55 em 02/12/2026: não se instala sozinho**,
  # e o motivo não é caminho errado.
  #
  # ## Quem dispara o autoinstall, e por que ele nunca dispara
  #
  # `PortMaster/utils/pm_launch.txt:120-136` monta a lista de pastas e chama
  #
  #     PortMasterDialog "autoinstall" "${PM_AUTOINSTALL_DIRS[@]}"
  #
  # que **fala com o pugwash por FIFO** (`PortMasterDialog.txt:76-86`: o
  # `pugwash --quiet fifo_control $PIPE $DONE`). O instalador roda dentro da
  # GUI, atendendo esse comando.
  #
  # O `giochi-ports` chama `python3 ./pugwash` **direto**, sem passar pelo
  # `PortMaster.sh` — então ninguém manda o comando, e o zip fica parado na
  # pasta para sempre. É a mesma família do `PYSDL2_DLL_PATH` e do
  # `.pugwash-reboot` (pedido 6 do §17 do AGENTS.md): o caminho oficial tem
  # etapas que o wrapper pula.
  #
  # E não dá para "só chamar o FIFO": `pugwash fifo_control` instancia a
  # `PortMasterGUI` (`main.py:104`), que inicializa SDL **vídeo** — precisa do
  # DRM livre e de uma janela para instalar um arquivo.
  #
  # ## O que este comando faz, então
  #
  # Reproduz o que o `hm.install_port` faz para um port (`hm_install.py:246-290`):
  # extrai preservando os caminhos — o `.sh` do topo vai para a raiz de ports,
  # o resto para `<ports>/<pasta>/` — e apaga o zip **só quando a extração deu
  # certo** (o oficial faz igual: "files that installed are deleted, files that
  # failed stay so they can be looked at").
  #
  # O que ele **não** faz, de propósito: rodar hooks do port, e conferir
  # arquitetura. A arquitetura o PortMaster confere em `runtimes`, não em port;
  # e hook é código de terceiro que só o PortMaster sabe chamar.
  exigir_aparelho
  titulo "autoinstall do PortMaster"

  # As duas pastas que o `pm_hook_autoinstall_dirs` do deles declara
  # (`pm_launch.txt:40-43`): a do PortMaster e a da raiz de ports.
  local base="${GIOCHI_PORTS:-/user/ports}"
  local zips
  zips=$(no_aparelho "
    for d in '$base/PortMaster/autoinstall' '$base/autoinstall'; do
      [ -d \"\$d\" ] || continue
      for f in \"\$d\"/*.zip \"\$d\"/*.squashfs; do
        [ -f \"\$f\" ] && echo \"\$f\"
      done
    done" 2>/dev/null || true)

  if [ -z "$zips" ]; then
    ok "nada para instalar"
    echo "  pastas conferidas: $base/PortMaster/autoinstall, $base/autoinstall"
    echo "  largue os .zip de port numa delas e rode de novo"
    return 0
  fi

  # ## As três categorias, e por que cada uma vai para um lugar diferente
  #
  # O `find_autoinstall_files` do deles (`autoinstall.py:52-69`) classifica
  # **pelo nome do arquivo**, não pelo conteúdo:
  #
  # | nome | categoria | destino |
  # | --- | --- | --- |
  # | `PortMaster.zip` | a loja | `install_port` (extrai em `/user/ports`) |
  # | `runtimes*.zip` | runtimes | extrai em `PortMaster/libs` |
  # | `*.squashfs` | squashfs | **move** para `PortMaster/libs` |
  # | qualquer outro `.zip` | port | extrai em `/user/ports` |
  #
  # E o `runtimes*.zip` tem uma conferência a mais: o **comentário do zip**
  # declara a arquitetura (`runtimes_zip_arch`, `autoinstall.py:78-89`), e
  # runtime da arquitetura errada é **apagado**, porque nunca vai instalar.
  # Isso é o único caso em que o oficial apaga um arquivo que falhou.
  local ports_dir="${GIOCHI_PORTS:-/user/ports}"
  local libs_dir="$ports_dir/PortMaster/libs"
  local arq_aparelho
  arq_aparelho=$(no_aparelho 'uname -m' 2>/dev/null || echo aarch64)

  local quantos=0 falhou=0
  # `while read` com o ssh de dentro lendo `</dev/null`: sem isso o `ssh` come o
  # stdin do laço e só a primeira linha é processada (§13 do AGENTS).
  while IFS= read -r z <&3; do
    [ -n "$z" ] || continue
    local nome baixo
    nome=$(basename "$z")
    baixo=$(printf '%s' "$nome" | tr '[:upper:]' '[:lower:]')
    quantos=$((quantos + 1))

    case "$baixo" in
      *.squashfs)
        # O oficial **move**: squashfs é montado, não extraído.
        echo "  runtime $nome (squashfs)"
        no_aparelho "mkdir -p '$libs_dir' && mv -f '$z' '$libs_dir/' && echo OK" 2>/dev/null | grep -q OK \
          && ok "    movido para $libs_dir" \
          || { falhou=$((falhou + 1)); aviso "    não movi $nome"; }
        ;;
      runtimes*.zip)
        echo "  runtimes $nome"
        # A arquitetura declarada no comentário do zip — a mesma regra deles.
        local arq_zip
        arq_zip=$(no_aparelho "unzip -z '$z' 2>/dev/null | sed -n '2p' | awk '{print \$1}'" 2>/dev/null || true)
        if [ -n "$arq_zip" ] && [ "$arq_zip" != "$arq_aparelho" ]; then
          # Apaga: runtime de outra arquitetura **nunca** vai instalar, e ficar
          # na pasta faria o autoinstall falhar em toda tentativa futura.
          no_aparelho "rm -f '$z'" >/dev/null 2>&1 || true
          falhou=$((falhou + 1))
          aviso "    $nome é para $arq_zip, o aparelho é $arq_aparelho — apagado"
          continue
        fi
        no_aparelho "mkdir -p '$libs_dir' && cd '$libs_dir' && unzip -oq '$z' && rm -f '$z' && echo OK" 2>/dev/null \
          | grep -q OK && ok "    extraído em $libs_dir" \
          || { falhou=$((falhou + 1)); aviso "    não extraí $nome"; }
        ;;
      *)
        # Port (e o `PortMaster.zip`, que também é `.zip`): extrai na raiz de
        # ports. O `.sh` do topo é o lançador; a pasta é o jogo.
        echo "  port $nome"
        no_aparelho "cd '$ports_dir' && unzip -oq '$z' -d '$ports_dir' && echo OK" 2>/dev/null | grep -q OK \
          || { falhou=$((falhou + 1)); aviso "    não extraí $nome"; continue; }
        # A prova é o efeito, não o código de saída do `unzip`: ele sai com 0
        # quando não extraiu nada.
        if [ "$(no_aparelho "ls '$ports_dir'/*.sh 2>/dev/null | wc -l" 2>/dev/null || echo 0)" -eq 0 ]; then
          falhou=$((falhou + 1))
          aviso "    $nome não produziu nenhum .sh em $ports_dir"
          echo "    o zip fica onde está, para você conferir"
          continue
        fi
        no_aparelho "rm -f '$z'" >/dev/null 2>&1 || true
        ok "    instalado"
        ;;
    esac
  done 3<<<"$zips"

  echo
  if [ "$falhou" -gt 0 ]; then
    aviso "$falhou de $quantos não instalaram"
  else
    ok "$quantos item(ns) instalado(s)"
  fi
  # O cartão quem cria é o launcher (`portmaster::sincronizar`), na revisão de
  # catálogo seguinte. Criá-lo aqui duplicaria a regra de layout — a mesma
  # escolha do `aparelho.sh portmaster`.
  aviso "o cartão de cada port aparece na aba Apps na próxima revisão (2 s)"
  aviso "port é conteúdo de terceiro: roda no bwrap, rootfs somente-leitura"
}

cmd_portmaster() {
  # O que **é** e o que **não é** este comando.
  #
  # A pergunta que o gerou (01/12/2026): "como consigo esse arquivo python3 +
  # bubblewrap para pôr no /roms?". A resposta é que não existe arquivo a
  # buscar: `python3` e `bubblewrap` são pacotes do Buildroot, entram na imagem
  # com `GIOCHI_WITH_PORTMASTER=1` (fragmento
  # `GIOCHI-SYSTEM/config/portmaster.fragment`, 22,7 MiB medidos), e já estão
  # na imagem atual — medido `python3` 3.12.9 e `bwrap` 0.11.0.
  #
  # E `/roms` **não** é uma pasta a preencher: é symlink para `/user`
  # (`GIOCHI-SYSTEM/scripts/post-build.sh:325`), re-conferido pelo
  # `S20userdata:823`. Tudo em `/roms` *é* `/user`; criar `/roms/alguma-coisa`
  # no PC não chega ao aparelho, porque o caminho do aparelho é outro.
  #
  # O que de fato se instala à mão é o **PortMaster.zip** deles: 24.642.993
  # bytes, sem assinatura, em `/user/ports/PortMaster`. É isso que este
  # subcomando faz — baixa no PC, confere o sha256 do manifesto, envia e
  # extrai no aparelho. O launcher cria o cartão da loja sozinho depois.
  exigir_aparelho
  # `--autoinstalar` não abre a GUI: é operação de arquivo, e o PortMaster só
  # instala pela GUI — que exige DRM e janela para extrair um zip. Ver
  # `cmd_autoinstalar`, que também explica por que o autoinstall dele não roda.
  local _a
  for _a in "$@"; do
    case "$_a" in
      --autoinstalar|--autoinstall) cmd_autoinstalar ; return $? ;;
      --lista|--listar) cmd_lista_ports ; return $? ;;
    esac
  done

  # `--zip <arquivo>`: usar um zip já baixado (cache, ou PC sem rede).
  local zip=""
  while [ "$#" -gt 0 ]; do
    case "$1" in
      --zip)
        shift
        if [ "$#" -eq 0 ]; then
          falha "--zip pede um arquivo: aparelho.sh portmaster --zip PortMaster.zip"
          return 1
        fi
        zip="$1" ;;
      -*) falha "opção desconhecida: $1" ; return 1 ;;
      *) zip="$1" ;;
    esac
    shift
  done
  if [ -n "$zip" ] && [ ! -f "$zip" ]; then
    falha "não existe: $zip"
    return 1
  fi

  titulo "PortMaster (terceiro, sem assinatura)"

  no_aparelho 'command -v python3 >/dev/null && command -v bwrap >/dev/null && echo OK' \
    | grep -q OK || {
      falha "o aparelho não tem python3 + bubblewrap"
      printf '  isso não se instala aqui: são pacotes do Buildroot.\n'
      printf '  a imagem precisa ser construída com GIOCHI_WITH_PORTMASTER=1\n'
      printf '  (fragmento: GIOCHI-SYSTEM/config/portmaster.fragment, ~22,7 MiB)\n'
      printf '  sem eles o sandbox não existe e o port rodaria como root sem bwrap\n'
      return 1
    }
  ok "runtime presente: python3 + bubblewrap (é da imagem, não se baixa)"

  # O PortMaster **abre** sem rede (modo offline), mas não atualiza e não
  # instala port. Dizer isso aqui evita a conclusão "o PortMaster está
  # quebrado" — que é o que a mensagem dele sugere.
  if no_aparelho 'timeout 6 ping -c1 -W4 1.1.1.1 >/dev/null 2>&1 && echo SIM || echo NAO' | grep -q NAO; then
    aviso "o console está SEM internet: o PortMaster abre, mas não atualiza nem instala port"
    aviso "para dar internet: bash scripts/aparelho.sh internet"
  fi

  local tmp
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' RETURN

  if [ -z "$zip" ]; then
    titulo "baixando o PortMaster.zip"
    # O download e a conferência ficam no `giochi-store terceiros`: uma segunda
    # implementação de "baixa e confere sha256" aqui envelheceria diferente da
    # primeira. `--ponto` aponta para o temporário, e o que interessa é o
    # `ports/PortMaster/` que sai lá dentro.
    # `-m giochi_store` (o pacote), não `-m giochi_store.cli`: o segundo
    # importava o módulo e não chamava `main`, e o `if !` do shell via sucesso.
    if ! PYTHONPATH="$RAIZ/app/pc/store/src" python3 -m giochi_store terceiros \
         --sideload "$RAIZ/app/pc/store/sideload.exemplo.json" \
         --ponto "$tmp" 2>&1 | sed 's/^/  /'; then
      falha "não baixei o PortMaster"
      return 1
    fi
    zip="$tmp/ports/PortMaster.zip"
    if [ ! -d "$tmp/ports/PortMaster" ]; then
      falha "o manifesto declara outro destino; use --zip com o arquivo baixado"
      return 1
    fi
  fi

  # O zip vem montado aqui, não no aparelho: o `tar` do PC é previsível, e o
  # `unzip` do aparelho pode não estar numa imagem enxuta. Um `.tar` de 41 MB
  # descompactados atravessa o `scp` do mesmo jeito e extrai com o que já existe.
  titulo "enviando para $HOST:/user/ports"
  if [ -d "$tmp/ports/PortMaster" ]; then
    tar -C "$tmp/ports" -czf "$tmp/pm.tgz" PortMaster
    zip="$tmp/pm.tgz"
  else
    falha "não tenho a árvore extraída para enviar"
    return 1
  fi
  # `/user/home` é o `$HOME` do sandbox do `giochi-ports`
  # (`--bind /user/home /root`), e o `bwrap` **recusa** fonte inexistente:
  #   bwrap: Can't find source path /user/home: No such file or directory
  # O launcher morre de `SIGTERM`, o wrapper desiste e o cartão não abre — sem
  # nada na tela. Medido no X55 em 01/12/2026. A correção de fundo é do
  # `giochi-ports` (quem monta um bind garante a fonte); aqui a criação é
  # idempotente, como no `.pugwash-reboot`.
  no_aparelho 'mkdir -p /user/ports /user/home' >/dev/null
  if ! "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q "$zip" "root@$HOST:/user/.portmaster.tgz" 2>/dev/null; then
    falha "não consegui enviar o pacote"
    return 1
  fi
  # O payload fica na **partição de dados**, ao lado do destino — `/tmp` do
  # aparelho é tmpfs de 983 MB (§13), e 41 MB de árvore mais a extração cabem,
  # mas o hábito é o que evita o próximo arquivo grande truncar.
  if ! no_aparelho 'tar -C /user/ports -xzf /user/.portmaster.tgz && rm -f /user/.portmaster.tgz && test -f /user/ports/PortMaster/pugwash && echo OK' \
       | grep -q OK; then
    falha "a extração no aparelho falhou"
    return 1
  fi
  ok "instalado em /user/ports/PortMaster"

  titulo "conferindo"
  no_aparelho 'giochi-ports --status 2>&1' | sed 's/^/  /'

  # O cartão da loja na aba Apps é criado pelo launcher (`portmaster::sincronizar`)
  # na revisão de catálogo seguinte — não é preciso reiniciar a interface, e
  # criá-lo aqui à mão duplicaria a regra de layout num terceiro lugar.
  aviso "o cartão «PortMaster» aparece na aba Apps na próxima revisão do launcher (2 s)"
  aviso "conteúdo de terceiro: roda no bwrap, rootfs somente-leitura, sem assinatura da Giochi"
}

# ── emuladores (terceiros, sem assinatura) ──────────────────
#
# O Giochi System suporta RetroArch (giochi-retro), PPSSPP (giochi-psp) e cores
# libretro (giochi-ds, giochi-dc, giochi-scummvm, giochi-ps2, giochi-3ds e o
# Core Downloader). Todos sao de terceiros, com GPL ou licenca equivalente, e
# por isso moram em /user — nada entra na imagem assinada.
#
# O PC baixa o pacote conferindo tamanho + sha256, envia para a particao de
# dados (/user, nunca /tmp, que e' tmpfs) e chama a ferramenta do sistema que
# sabe instalar — `giochi-retro --instalar` / `giochi-psp --instalar`, que
# tambem escrevem o mapa do controle — ou extrai o core no layout que o
# RetroArch procura. O PC nao duplica o mapa de controle nem o layout.

_emulador_meta() {
  # Le um campo do item do catalogo. Campo lista imprime uma linha por item.
  PYTHONPATH="$RAIZ/app/pc/store/src" python3 - "$1" "$2" <<'PY'
import sys
from giochi_store import emuladores

itens = emuladores.ler_padrao()
item = emuladores.resolver(itens, sys.argv[1])
valor = item.get(sys.argv[2])
if isinstance(valor, list):
    print("\n".join(valor))
elif valor is None:
    print("")
else:
    print(valor)
PY
}

_correr_remoto_rc() {
  # Roda um script no aparelho e devolve o codigo de saida **real** do ultimo
  # comando. `no_aparelho` termina num pipe com `sem_ruido`, entao o `$?` do
  # pipeline e' do grep, nao do comando remoto; o marcador no fim preserva o
  # veredito (a licao do `exit 0` que esconde falha em pipeline).
  local script="$1" saida rc
  saida=$(no_aparelho "$script" 'rc=$?' 'echo "@@RC=$rc"')
  rc=$(printf '%s\n' "$saida" | sed -n 's/^@@RC=\([0-9][0-9]*\)$/\1/p' | tail -1)
  printf '%s\n' "$saida" | grep -v '^@@RC=' | sed 's/^/  /'
  return "${rc:-1}"
}

cmd_emuladores() {
  if [ "$#" -gt 0 ]; then
    falha "uso: aparelho.sh emuladores (sem opções)"
    return 1
  fi
  exigir_aparelho
  titulo "emuladores de terceiro (catálogo da loja)"
  PYTHONPATH="$RAIZ/app/pc/store/src" python3 -m giochi_store emuladores --listar \
    | sed 's/^/  /'

  titulo "no console ($HOST)"
  local marcadores
  marcadores=$(PYTHONPATH="$RAIZ/app/pc/store/src" python3 - <<'PY'
from giochi_store import emuladores
for item in emuladores.ler_padrao():
    print(f"{item['id']} {item['marcador']}")
PY
)
  local script="" eid marcador
  while read -r eid marcador; do
    [ -n "$eid" ] || continue
    script="${script}if [ -f '/user/${marcador}' ]; then echo 'instalado  ${eid}'; else echo 'ausente    ${eid}'; fi"$'\n'
  done <<< "$marcadores"
  if [ -n "$script" ]; then
    no_aparelho "$script" | sed 's/^/  /'
  fi
  printf '\n  instale com: bash scripts/aparelho.sh emulador <id>\n'
}

cmd_emulador() {
  local id="" arquivo=""
  while [ "$#" -gt 0 ]; do
    case "$1" in
      --arquivo)
        shift
        [ "$#" -gt 0 ] || { falha "--arquivo pede um caminho"; return 1; }
        arquivo="$1" ;;
      -*) falha "opção desconhecida: $1"; return 1 ;;
      *)
        if [ -z "$id" ]; then id="$1"; else falha "argumento sobrando: $1"; return 1; fi ;;
    esac
    shift
  done
  if [ -z "$id" ]; then
    falha "informe o emulador: aparelho.sh emulador <id> [--arquivo <pacote>]"
    printf '  veja os ids: bash scripts/aparelho.sh emuladores\n'
    return 1
  fi

  if ! _emulador_meta "$id" id >/dev/null 2>&1; then
    falha "emulador '$id' não está no catálogo"
    printf '  veja os ids: bash scripts/aparelho.sh emuladores\n'
    return 1
  fi
  local nome_em arquivo_em tamanho_em instalador formato extrair_em marcador
  local status_em licenca_em depois_lista depende_lista
  nome_em=$(_emulador_meta "$id" titulo)
  arquivo_em=$(_emulador_meta "$id" arquivo)
  tamanho_em=$(_emulador_meta "$id" tamanho_bytes)
  instalador=$(_emulador_meta "$id" instalador)
  formato=$(_emulador_meta "$id" formato)
  extrair_em=$(_emulador_meta "$id" extrair_em)
  marcador=$(_emulador_meta "$id" marcador)
  status_em=$(_emulador_meta "$id" status)
  licenca_em=$(_emulador_meta "$id" licenca)
  depois_lista=$(_emulador_meta "$id" depois)
  depende_lista=$(_emulador_meta "$id" depende)

  exigir_aparelho
  titulo "$nome_em ($id) — terceiro, sem assinatura ($licenca_em)"

  # /user tem de ser particao montada: extrair no rootfs perde tudo ao regravar.
  if ! no_aparelho 'grep -q " /user " /proc/mounts && echo SIM || echo NAO' | grep -q SIM; then
    falha "/user NÃO é uma partição montada — a instalação iria para o rootfs"
    printf '  e some quando a imagem for regravada. Monte o cartão primeiro:\n'
    printf '    SSH: /etc/init.d/S20userdata start\n'
    return 1
  fi

  # Dependencias (os cores precisam do RetroArch).
  local dep dep_marcador
  if [ -n "$depende_lista" ]; then
    while IFS= read -r dep; do
      [ -n "$dep" ] || continue
      dep_marcador=$(_emulador_meta "$dep" marcador 2>/dev/null || true)
      if [ -z "$dep_marcador" ] || ! no_aparelho "test -f '/user/$dep_marcador' && echo SIM || echo NAO" | grep -q SIM; then
        falha "falta '$dep' — instale primeiro:"
        printf '  bash scripts/aparelho.sh emulador %s\n' "$dep"
        return 1
      fi
    done <<< "$depende_lista"
    ok "dependência(s) presente(s): $(printf '%s' "$depende_lista" | tr '\n' ' ')"
  fi

  # Ferramentas do aparelho que o item chama (instalador, depois e o --status).
  #
  # O `--status` entra aqui porque é o wrapper do sistema que consulta o core
  # (ex.: `giochi-dc`, `giochi-scummvm`, `giochi-3ds`): numa imagem anterior
  # ele não existe, e recusar antes de mover bytes é melhor que instalar e
  # falhar no fim com "command not found" escondido pelo `|| true`.
  local ferramentas="" cmd_em ferramenta
  if [ -n "$instalador" ]; then ferramentas="$instalador"; fi
  if [ -n "$depois_lista" ]; then
    while IFS= read -r cmd_em; do
      [ -n "$cmd_em" ] || continue
      ferramenta="${cmd_em%% *}"
      case " $ferramentas " in
        *" $ferramenta "*) ;;
        *) ferramentas="${ferramentas:+$ferramentas }$ferramenta" ;;
      esac
    done <<< "$depois_lista"
  fi
  if [ -n "$status_em" ]; then
    ferramenta="${status_em%% *}"
    case " $ferramentas " in
      *" $ferramenta "*) ;;
      *) ferramentas="${ferramentas:+$ferramentas }$ferramenta" ;;
    esac
  fi
  for ferramenta in $ferramentas; do
    if ! no_aparelho "command -v '$ferramenta' >/dev/null 2>&1 && echo SIM || echo NAO" | grep -q SIM; then
      falha "o aparelho não tem '$ferramenta' em /usr/bin"
      printf '  ele vem no Giochi System (imagem com o wrapper do emulador);\n'
      printf '  a imagem deste console é anterior — atualize antes de instalar.\n'
      return 1
    fi
  done
  if [ -n "$ferramentas" ]; then
    ok "ferramenta(s) no console: $ferramentas"
  fi
  if [ -z "$instalador" ]; then
    if [ "$formato" = "zip" ]; then
      if ! no_aparelho 'command -v unzip >/dev/null 2>&1 && echo SIM || echo NAO' | grep -q SIM; then
        falha "o aparelho não tem 'unzip' para extrair o core"
        return 1
      fi
    elif ! no_aparelho 'command -v tar >/dev/null 2>&1 && echo SIM || echo NAO' | grep -q SIM; then
      falha "o aparelho não tem 'tar' para extrair o pacote"
      return 1
    fi
  fi

  # Espaco antes de mover: recusar no PC e' barato; falhar no meio do envio nao.
  local livre_kb
  livre_kb=$(no_aparelho "df -kP /user 2>/dev/null | awk 'NR==2 {print \$4}'" | tr -dc '0-9')
  if [ -n "$livre_kb" ] && [ "$livre_kb" -gt 0 ] && [ "$tamanho_em" -gt $((livre_kb * 1024)) ]; then
    falha "não cabe: $arquivo_em tem $((tamanho_em / 1024)) KiB e /user tem $((livre_kb)) KiB livres"
    return 1
  fi

  local tmp
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' RETURN

  titulo "baixando e conferindo no PC"
  if [ -n "$arquivo" ]; then
    if [ ! -f "$arquivo" ]; then
      falha "não existe: $arquivo"
      return 1
    fi
    if ! PYTHONPATH="$RAIZ/app/pc/store/src" python3 -m giochi_store emuladores \
         --id "$id" --arquivo "$arquivo" --destino "$tmp" | sed 's/^/  /'; then
      falha "o pacote local não confere com o catálogo — não instalei"
      return 1
    fi
  elif ! PYTHONPATH="$RAIZ/app/pc/store/src" python3 -m giochi_store emuladores \
       --id "$id" --destino "$tmp" | sed 's/^/  /'; then
    falha "não baixei $nome_em — nada foi enviado"
    return 1
  fi
  local pacote="$tmp/$arquivo_em"
  if [ ! -f "$pacote" ]; then
    falha "o store não deixou '$arquivo_em' em $tmp"
    return 1
  fi

  titulo "enviando para $HOST:/user/.emuladores"
  no_aparelho 'mkdir -p /user/.emuladores' >/dev/null
  local remoto="/user/.emuladores/$arquivo_em"
  if ! "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q "$pacote" "root@$HOST:$remoto" 2>/dev/null; then
    falha "não consegui enviar o pacote"
    return 1
  fi
  if [ -f "$pacote.sha256" ]; then
    "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q "$pacote.sha256" "root@$HOST:$remoto.sha256" 2>/dev/null || true
  fi

  local rc=0
  if [ -n "$instalador" ]; then
    titulo "instalando com $instalador --instalar"
    if ! _correr_remoto_rc "$instalador --instalar '$remoto'"; then
      rc=1
    fi
  else
    titulo "extraindo em /user/${extrair_em:+$extrair_em}"
    local linha_extrair
    if [ "$formato" = "zip" ]; then
      linha_extrair="mkdir -p '/user/${extrair_em}' && unzip -o -q '$remoto' -d '/user/${extrair_em}'"
    else
      linha_extrair="mkdir -p '/user/${extrair_em}' && tar -C '/user/${extrair_em}' -xzf '$remoto'"
    fi
    if ! _correr_remoto_rc "$linha_extrair"; then
      rc=1
    fi
  fi
  if [ "$rc" -eq 0 ] && ! no_aparelho "test -f '/user/$marcador' && echo SIM || echo NAO" | grep -q SIM; then
    falha "o marcador /user/$marcador não apareceu — instalação incompleta"
    rc=1
  fi

  if [ "$rc" -eq 0 ] && [ -n "$depois_lista" ]; then
    local cmd_depois
    while IFS= read -r cmd_depois; do
      [ -n "$cmd_depois" ] || continue
      titulo "configurando: $cmd_depois"
      if ! _correr_remoto_rc "$cmd_depois"; then
        rc=1
        break
      fi
    done <<< "$depois_lista"
  fi

  no_aparelho "rm -f '$remoto' '$remoto.sha256'; rmdir /user/.emuladores 2>/dev/null || true" \
    >/dev/null 2>&1 || true

  if [ "$rc" -ne 0 ]; then
    falha "falha ao instalar $nome_em"
    return 1
  fi
  if [ -n "$status_em" ]; then
    titulo "conferindo com $status_em"
    _correr_remoto_rc "$status_em" || true
  fi
  ok "$nome_em instalado em /user"
  aviso "o launcher cria o cartão com ícone na aba Apps na próxima revisão (2 s)"
  aviso "conteúdo de terceiro sem assinatura da Giochi ($licenca_em)"
}

cmd_instalar_do_cartao() {
  exigir_aparelho
  titulo "instalando do cartão"

  # Descobre os cartões **sem nome de dispositivo**.
  #
  # A primeira versão usava `/dev/mmcblk1p1` fixo, que é o que o X55 tem. O dono
  # avisou que alguns aparelhos têm dois slots de SD e ainda eMMC, com o sistema
  # num cartão e os jogos no outro — e casos de jogos nos dois. Nome fixo acerta
  # num aparelho e mente no seguinte, sem avisar.
  if ! "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q \
       "$RAIZ/scripts/lib/descobrir-cartoes.sh" "root@$HOST:/tmp/descobrir-cartoes.sh" 2>/dev/null; then
    falha "não consegui enviar o descobridor de cartões"
    return 1
  fi

  # `CARTOES_PADROES` atravessa para o aparelho quando definida aqui: é a única
  # forma de exercitar o caso de **dois cartões** sem hardware com dois slots.
  # No uso normal não é definida e a descoberta usa os dispositivos reais.
  local pontos
  pontos=$(no_aparelho "${CARTOES_PADROES:+CARTOES_PADROES=\"$CARTOES_PADROES\" }sh /tmp/descobrir-cartoes.sh /mnt/cartao 2>/dev/null" | sed -n 's/^PONTO=//p')

  if [ -z "$pontos" ]; then
    falha "nenhum cartão de jogos encontrado"
    printf '  o cartão do sistema é ignorado de propósito (senão o app montaria\n'
    printf '  o próprio rootfs como se fosse mídia removível).\n'
    printf '  se você espera um cartão aqui, confira se ele está inserido e\n'
    printf '  formatado (FAT32 ou ext4).\n'
    return 1
  fi

  ok "$(printf '%s\n' "$pontos" | wc -l | tr -d ' ') cartão(ões): $(echo $pontos)"

  # Envia o instalador: roda no aparelho, sem Node e sem PC no meio.
  if ! "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q \
       "$RAIZ/scripts/lib/instalar-do-cartao.sh" "root@$HOST:/tmp/instalar-do-cartao.sh" 2>/dev/null; then
    falha "não consegui enviar o instalador"
    return 1
  fi

  # Instala de **todos** os cartões. Jogos podem estar nos dois.
  local ponto total_ok=0 total_falhou=0 houve_pacote=0
  for ponto in $pontos; do
    local conteudo
    conteudo=$(no_aparelho "ls -1 $ponto/*.giochi 2>/dev/null | wc -l" 2>/dev/null | tr -d ' \r')
    if [ "${conteudo:-0}" = "0" ]; then
      printf '  %s: nenhum .giochi\n' "$ponto"
      continue
    fi
    houve_pacote=1
    printf '  %s: %s pacote(s)\n' "$ponto" "$conteudo"

    # O código de saída vem **dentro** da saída, não de `$?`.
    #
    # A primeira versão terminava o comando remoto com `; rm -f ...`, e o `rm`
    # (que sempre dá 0) engolia o status do instalador: uma execução com pacote
    # recusado reportava "ok pronto". O texto dizia "1 recusado" e o resultado
    # dizia sucesso — a contradição que faz o usuário confiar no lugar errado.
    local saida codigo
    saida=$(no_aparelho "sh /tmp/instalar-do-cartao.sh $ponto; echo \"STATUS=\$?\"" 2>&1)
    codigo=$(printf '%s\n' "$saida" | sed -n 's/^STATUS=//p' | tail -1)
    : "${codigo:=1}"
    printf '%s\n' "$saida" | grep -v '^STATUS=' | sed 's/^/    /'

    if [ "$codigo" = "0" ]; then
      total_ok=$((total_ok + 1))
    else
      total_falhou=$((total_falhou + 1))
    fi
  done

  no_aparelho "rm -f /tmp/instalar-do-cartao.sh /tmp/descobrir-cartoes.sh" >/dev/null 2>&1
  for ponto in $pontos; do
    no_aparelho "umount $ponto 2>/dev/null; rmdir $ponto 2>/dev/null" >/dev/null 2>&1
  done

  if [ "$houve_pacote" = "0" ]; then
    aviso "nenhum .giochi em cartão nenhum"
    printf '  copie os pacotes pelo leitor de cartão, devolva o cartão e rode de novo.\n'
    return 1
  fi
  if [ "$total_falhou" -gt 0 ]; then
    aviso "$total_falhou cartão(ões) com pacote recusado ($total_ok ok)"
    return 1
  fi

  ok "tudo instalado"
  printf '\n  o launcher lê o catálogo na abertura:\n'
  printf '  bash scripts/aparelho.sh parar && bash scripts/aparelho.sh subir\n'
}

#
# Colhe do aparelho o que está instalado, para o gerador juntar ao catálogo.
#
# A varredura é no **aparelho** e não no repositório porque um pacote da loja não
# existe no repositório: ele chega pelo cartão e é extraído em
# `/opt/giochi/apps/<slug>/`. Perguntar ao disco do aparelho é a única resposta
# que não pode mentir.
colher_instalados() {
  local destino="$1"
  no_aparelho '
    # **Quatro** raízes, de propósito: jogos e apps moram em pastas diferentes
    # desde 15/11/2026 (imagem em /opt, loja em /user). A colheita tem de ver
    # todas — um pacote da loja que ficasse fora do catálogo seria invisível sem
    # erro, e é exatamente o defeito que esta função veio corrigir.
    #
    # A separação não decide o tipo aqui: quem decide é o `kind` do
    # `metadata.json` (ausente = jogo), porque a colheita não sabe ler a
    # intenção de quem copiou a pasta.
    for d in /opt/giochi/games/*/ /user/games/*/ /opt/giochi/apps/*/ /user/apps/*/; do
      m="$d/metadata.json"
      [ -f "$m" ] || continue
      id=$(basename "$d")
      # `tr -d` de quebra de linha: metadata.json é JSON válido com quebras.
      meta=$(cat "$m" | tr -d "\n\r")
      capa=""
      [ -f "$d/capa.png" ] && capa="${d%/}/capa.png"
      printf "{\"id\":\"%s\",\"dir\":\"%s\",\"capa\":\"%s\",\"metadata\":%s}\n" "$id" "${d%/}" "$capa" "$meta"
    done
  ' 2>/dev/null | node -e "
    let s=''; process.stdin.on('data',d=>s+=d).on('end',()=>{
      const lista=[];
      for (const linha of s.split('\n')) {
        if (!linha.trim()) continue;
        try { lista.push(JSON.parse(linha)); } catch { /* metadata inválido: ignora */ }
      }
      require('fs').writeFileSync('$destino', JSON.stringify(lista, null, 2) + '\n');
      console.error('  aparelho informa ' + lista.length + ' app(s) instalado(s)');
    })"
}

cmd_boot_log() {
  exigir_aparelho
  local origem="/root/giochi-boot.log"
  if ! no_aparelho "[ -f $origem ] && echo PRESENTE" | grep -q PRESENTE; then
    aviso "$origem não existe neste boot"
    printf '  o log é criado pelo init do Giochi System; se ele não aparece,\n'
    printf '  isso já é informação: ou o init não rodou, ou o caminho mudou.\n'
    return 1
  fi

  local destino
  destino="$RAIZ/dist/boot-log-$(date +%Y%m%d-%H%M%S).txt"
  mkdir -p "$RAIZ/dist"
  if "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q "root@$HOST:$origem" "$destino" 2>/dev/null; then
    ok "salvo em $destino ($(wc -l < "$destino" | tr -d ' ') linhas)"
    titulo "últimas 40 linhas"
    tail -40 "$destino"
  else
    # Plano B: sem scp (ou sem sshpass), lê pelo próprio ssh.
    titulo "não consegui copiar; lendo pelo ssh"
    no_aparelho "tail -40 $origem"
    aviso "o log NÃO foi salvo — não regrave sem antes copiá-lo"
  fi
}

# Mostra o que o kernel entrega, sem mapa e sem tradução.
#
# É o ponto de partida de qualquer bug de botão: se o evento não aparece aqui, o
# problema é do kernel ou do `buttons.map`; se aparece aqui e o app não reage, é
# do app. Sem essa separação se depura no escuro — foi assim que o `KEY_POWER` e
# as teclas de volume ficaram meses sem função.
cmd_input() {
  exigir_aparelho
  local segundos="${1:-15}"
  titulo "eventos crus de /dev/input por ${segundos}s"
  printf '  aperte os botões agora. Cada linha é um EV_KEY do kernel.\n\n'
  # Sem `timeout`: o BusyBox do aparelho não tem esse comando. O próprio
  # `--espiar-input <segundos>` termina sozinho.
  no_aparelho "env SDL_VIDEODRIVER=dummy $DESTINO_BIN --espiar-input $segundos"
  printf '\n  para saber o código de um botão sem apertá-lo, use:\n'
  printf '  bash scripts/aparelho.sh capacidades\n'
}

# O que o kernel **promete** emitir, por dispositivo.
#
# Complementa `input`, que mostra o que ele **entregou**. Quando um botão não
# reage, são duas perguntas diferentes: o evento chegou? o dispositivo declara
# esse código? Aqui responde-se a segunda, lendo `/proc/bus/input/devices` — o
# único caminho, porque `evtest --query` devolve 0 para qualquer código nesta
# imagem e não serve para descobrir nada.
cmd_capacidades() {
  exigir_aparelho
  local filtro="${1:-}"
  titulo "códigos que cada dispositivo declara"
  local entrada
  entrada=$(no_aparelho 'cat /proc/bus/input/devices')
  local tmp
  tmp="$(mktemp)"
  printf '%s\n' "$entrada" > "$tmp"
  if [ -n "$filtro" ]; then
    node "$RAIZ/scripts/capacidades-input.mjs" --arquivo "$tmp" --dispositivo "$filtro"
  else
    node "$RAIZ/scripts/capacidades-input.mjs" --arquivo "$tmp"
  fi
  rm -f "$tmp"
  printf '\n  cruzar com o app: se o código não aparece em `input` ao apertar o\n'
  printf '  botão, o problema é driver/DTS. Se aparece e o app ignora, o problema\n'
  printf '  é o buttons.map ou o codigo nao tratado no app.\n'
}

# Verificação que importa: processo vivo E hardware aberto E frame correto.
cmd_verificar() {
  exigir_aparelho

  titulo "processo"
  local pid
  pid=$(no_aparelho "$TRECHO_MATAR_LAUNCHER"'pids_launcher' | tr -d ' ')
  if [ -z "$pid" ]; then
    falha "não está rodando"
    printf '  suba com: bash scripts/aparelho.sh subir\n'
    exit 1
  fi
  ok "pid $pid"

  titulo "hardware aberto"
  local drm entrada
  drm=$(no_aparelho "ls -l /proc/$pid/fd 2>/dev/null | grep -c dri")
  entrada=$(no_aparelho "ls -l /proc/$pid/fd 2>/dev/null | grep -c 'input/event'")
  [ "${drm:-0}" -ge 2 ] && ok "DRM: ${drm} descritores" || falha "DRM: nenhum descritor (não está desenhando)"
  [ "${entrada:-0}" -ge 1 ] && ok "entrada: ${entrada} dispositivos" || aviso "entrada: nenhum dispositivo aberto"

  # ── GPU: falha de página é o que faz "piscar e cair" ─────
  #
  # Medido no X55 em 13/12/2026 (imagem `main-71fa755b`): todo quadro
  # **apresentado** pelo `opengles2` provoca `panfrost: Page fault`
  # (TRANSLATION_FAULT_1), o primeiro quadro aparece e o resto não — a tela
  # pisca e fica preta, com o processo vivo e desenhando. Um programa de 30
  # linhas de SDL puro reproduz; o caminho por `software` não falha.
  #
  # Fica aqui porque este é o comando que alguém roda quando a tela está
  # estranha, e o sintoma (tela preta) não aponta para a GPU em lugar nenhum.
  titulo "gpu"
  local backend falhas
  backend=$(no_aparelho 'cat /user/.config/giochi/render 2>/dev/null | tr -d "\r\n"')
  falhas=$(no_aparelho 'dmesg 2>/dev/null | grep -c "panfrost.*Page fault"')
  printf '  backend:  %s\n' "${backend:-(auto — o SDL escolhe, hoje opengles2)}"
  if [ "${falhas:-0}" -gt 0 ]; then
    aviso "panfrost registrou ${falhas} falha(s) de página desde o boot"
    printf '    se a tela pisca e cai, o acelerado desta imagem está quebrado.\n'
    printf '    contorno: giochi-launcher --render software  (grava em /user)\n'
    printf '    o pedido de correção está em docs/issues-para-outros-repos.md\n'
  else
    ok "nenhuma falha de página da GPU no dmesg"
  fi

  titulo "tela"
  no_aparelho '
    echo "  dpms:      $(cat /sys/class/drm/card0-DSI-1/dpms 2>/dev/null)"
    for b in /sys/class/backlight/*; do [ -d "$b" ] && echo "  backlight: $(cat $b/brightness)/$(cat $b/max_brightness)"; done
  '

  titulo "frame"
  # Captura um quadro e confere que ele tem conteúdo. Sem isso, "o processo
  # está vivo" pode significar uma tela preta.
  #
  # O KMSDRM é exclusivo: enquanto a instância em execução tem o DRM aberto,
  # um segundo processo recebe `kmsdrm not available` e não gera BMP nenhum.
  # Por isso a captura para o app, e sobe de novo no fim — e a decisão de subir
  # de novo depende de ele estar rodando ANTES da captura, não depois.
  local tmp_captura estava_rodando
  # Capturas ficam em `dist/testes/`, que é ignorado pelo git: o quadro é
  # evidência para olhar agora, não artefato para versionar.
  tmp_captura="$RAIZ/dist/testes/$(date +%Y%m%d-%H%M%S)"
  mkdir -p "$tmp_captura"
  estava_rodando=$(no_aparelho "$TRECHO_MATAR_LAUNCHER"'pids_launcher')

  if no_aparelho "$TRECHO_MATAR_LAUNCHER""
      # matar_launcher e nao kill: o SDL transforma SIGTERM em SDL_QUIT na fila
      # e o processo continua segurando o KMSDRM. Medido: com kill a captura
      # falhava dizendo que nao gerou frame, com o launcher vivo e 6 descritores
      # abertos.
      #
      # E a flag e o que impede o supervisor de ressuscitar o launcher durante a
      # captura: sem ela o DRM nunca fica livre.
      mkdir -p /run/giochi; touch /run/giochi/dev-free-console
      matar_launcher || true
      rm -f /tmp/verif.bmp
      env SDL_VIDEODRIVER=kmsdrm SDL_RENDER_DRIVER=software GIOCHI_HORA_FIXA=12:00 GIOCHI_BATERIA_FIXA=50 GIOCHI_TEMPERATURA_FIXA=40 GIOCHI_SEM_HISTORICO=1 $DESTINO_BIN --idioma en --dump-frame /tmp/verif.bmp >/dev/null 2>&1
      [ -s /tmp/verif.bmp ] && echo GERADO
    " | grep -q GERADO; then
    if "${SCP_BIN[@]}" "${SCP_OPTS[@]}" -q "root@$HOST:/tmp/verif.bmp" "$tmp_captura/frame.bmp" 2>/dev/null; then
      # A referência é o mesmo código rodando no PC, sem tela. Se o binário de
      # PC existir, comparar vale mais que as heurísticas de cor: é o que separa
      # "desenhou" de "desenhou de cabeça para baixo".
      local referencia rotacao declarada
      referencia="$RAIZ/app/device/launcher/target/debug/giochi-launcher"
      declarada=$(rotacao_do_aparelho)
      # Quem decide o que desfazer é a captura, não o `fbcon/rotate`: na imagem
      # com o toolkit girando, o app recebe janela paisagem e não gira — mas o
      # sysfs continua descrevendo o painel. Ver `rotacao_da_captura`.
      rotacao=$(rotacao_da_captura "$tmp_captura/frame.bmp" "$declarada")
      if [ "$rotacao" = none ] && [ "$declarada" != none ]; then
        printf '  rotação: o aparelho declara %s mas a captura veio paisagem — o toolkit girou (issue #13)\n' "$declarada"
      fi
      if [ -x "$referencia" ]; then
        local resolucao
        resolucao=$(resolucao_do_aparelho) || resolucao=""
        if [ -z "$resolucao" ]; then
          aviso "não li a resolução do painel — referência em 1280x720"
        fi
        if gerar_referencia "$tmp_captura/ref.bmp" "$resolucao"; then
          node "$RAIZ/scripts/verificar-frame.mjs" \
            --captura "$tmp_captura/frame.bmp" \
            --referencia "$tmp_captura/ref.bmp" \
            --rotacao "$rotacao" \
            --png "$tmp_captura/frame.png" || falha "frame suspeito"
          ok "quadro para inspeção: $tmp_captura/frame.png"
        else
          aviso "não consegui gerar a referência no PC — só as heurísticas"
          node "$RAIZ/scripts/verificar-frame.mjs" --captura "$tmp_captura/frame.bmp" || falha "frame suspeito"
        fi
      else
        aviso "sem binário de PC para comparar — rode scripts/compilar-launcher.sh"
        node "$RAIZ/scripts/verificar-frame.mjs" --captura "$tmp_captura/frame.bmp" || falha "frame suspeito"
      fi
      no_aparelho 'rm -f /tmp/verif.bmp'
    else
      aviso "não consegui baixar o frame"
    fi
  else
    falha "o app não gerou frame — provavelmente não consegue abrir o DRM"
  fi

  # ── o backend que aparece na tela ─────────────────────────
  #
  # Toda comparação de quadro deste script roda com `SDL_RENDER_DRIVER=software`,
  # porque é o que o `--dump-frame` precisa para ler o buffer. Só que o caminho
  # que o usuário vê é o acelerado — e foi assim que uma GPU que falhava em
  # **todo quadro apresentado** passou por três rodadas com 99,8 % de acerto
  # (X55, `main-71fa755b`, `GIOCHI-SYSTEM#24`).
  #
  # `GIOCHI_RENDER` em vez de `--render` de propósito: a bandeira **grava** a
  # escolha, e uma ferramenta de verificação não pode mudar a configuração de
  # quem está com o aparelho na mão.
  titulo "gpu (o caminho que aparece na tela)"
  local gpu_saida
  gpu_saida=$(no_aparelho '
      antes=$(dmesg | grep -c "panfrost.*Page fault")
      env SDL_VIDEODRIVER=kmsdrm GIOCHI_RENDER=opengles2           GIOCHI_HORA_FIXA=12:00 GIOCHI_BATERIA_FIXA=50 GIOCHI_TEMPERATURA_FIXA=40           '"$DESTINO_BIN"' --idioma en --teclas           right,right,right,right,right,right,right,right,right,right,right,right,right,right,right,right,right,right,right,right           >/dev/null 2>&1
      depois=$(dmesg | grep -c "panfrost.*Page fault")
      echo "FALHAS $((depois-antes))"
    ' | tr -d '\r')
  case "$gpu_saida" in
    *"FALHAS 0"*) ok "acelerado (opengles2): 0 falhas de GPU em 20 quadros" ;;
    *FALHAS*)
      aviso "acelerado: ${gpu_saida##*FALHAS } falha(s) de GPU em 20 quadros"
      printf '    a tela vai piscar e cair. contorno: giochi-launcher --render software\n'
      printf '    (o número de quadro acima não vê isto: ele usa software de propósito)\n' ;;
    *) aviso "não consegui medir o caminho acelerado" ;;
  esac

  if [ -n "$estava_rodando" ]; then
    titulo "retomando"
    iniciar_launcher | while IFS= read -r linha; do printf '  %s\n' "$linha"; done
  fi
}

# ── bluetooth ───────────────────────────────────────────────
#
# A pergunta que esta função responde não é "o pareamento funcionou?" — é
# "**o sistema tem pilha HCI?**". As duas se confundem o tempo todo, e o
# remédio é diferente em cada caso: rádio sem firmware é imagem, pareamento
# que falha é timing, e controle que pareia e não vira `/dev/input` é perfil
# HID do kernel.
#
# Medido no X55 em 13/11/2026: `hci0` presente, rfkill liberado, firmware
# `rtl8821cs_fw.bin` carregado (ver `dmesg`), `bluetoothd` no ar e controlador
# com MAC. Ou seja, **a pilha HCI existe** — o que falta é outra coisa.
cmd_bluetooth() {
  exigir_aparelho

  titulo "pilha HCI"
  no_aparelho '
    adaptadores=$(ls /sys/class/bluetooth/ 2>/dev/null | tr "\n" " ")
    if [ -z "$adaptadores" ]; then
      echo "  adaptador: NENHUM  -> o rádio não registrou (driver ou DTS)"
    else
      echo "  adaptador: $adaptadores"
    fi

    if command -v rfkill >/dev/null 2>&1; then
      rfkill list 2>/dev/null | grep -A2 -i bluetooth | sed "s/^/  /" ||
        echo "  rfkill:    nenhuma entrada de bluetooth"
    else
      echo "  rfkill:    não existe nesta imagem"
    fi

    # O firmware é o elo que mais falha em silêncio: sem ele o `hci0` aparece e
    # não funciona. O `dmesg` diz qual arquivo foi carregado e qual versão.
    fw=$(dmesg 2>/dev/null | grep -iE "hci0:.*(loading|fw version|RTL:)" | tail -4)
    if [ -n "$fw" ]; then
      echo "$fw" | sed "s/^\[[^]]*\] Bluetooth: /  kernel:   /"
    else
      echo "  kernel:   nenhuma linha de firmware no dmesg (o rádio subiu?)"
    fi

    # A comparação é pelo caminho **exato**: o `sh -c` que executa este mesmo
    # trecho carrega a palavra "bluetoothd" no argv e casaria consigo mesmo —
    # a armadilha que já custou duas rodadas (§23 e §33).
    daemon=""
    for p in /proc/[0-9]*; do
      c=$(tr "\0" " " < $p/cmdline 2>/dev/null)
      case "$c" in "/usr/libexec/bluetooth/bluetoothd "*) daemon="$c";; esac
    done
    if [ -n "$daemon" ]; then
      echo "  daemon:   $daemon"
    else
      echo "  daemon:   AUSENTE — nada responde ao bluetoothctl sem ele"
    fi

    echo "  bluez:    $(bluetoothctl --version 2>&1)"
    bluetoothctl list 2>/dev/null | sed "s/^/  controlador: /"
  '

  titulo "perfil HID"
  no_aparelho '
    # `hidp` é o caminho do HID **clássico** (o controle vira /dev/input pelo
    # próprio kernel). `uhid` é o do HID sobre GATT (BLE): o BlueZ precisa dele
    # para criar o dispositivo de entrada virtual.
    #
    # ## O que esta checagem dizia, e era falso
    #
    # Até 15/11/2026 ela exigia `/sys/bus/hid/drivers/hidp` e chamava de
    # "QUEBRADO" quando o diretório não existia. **No kernel 6.12 o `hidp` é
    # transport driver**, não `hid_driver`: ele aloca um `hid_device`, chama
    # `hid_parse_report`/`hid_add_device` e quem aparece no barramento é o
    # `hid-generic`. Logo esse diretório **nunca** existiria, em kernel nenhum —
    # a ferramenta relatava defeito permanente toda vez que `hidp` estava
    # carregado. É o §13: medir a intenção ("o módulo parece incompleto") em
    # vez do efeito ("o módulo carrega e inicializa?").
    #
    # E `modinfo` não existe nesta imagem (`sh: modinfo: not found`), então a
    # linha de `depends:` saía sempre vazia e o veredito mandava reconstruir com
    # `CONFIG_HID=y` — que a imagem **já tinha**.
    #
    # Hoje: o efeito medido é (a) o módulo está carregado e (b) o núcleo HID
    # está ativo, provado por `hid-generic` existir no barramento. O que **só um
    # controle pareado** pode provar é a entrega do relatório; sem ele, o texto
    # diz "não medido" em vez de inventar veredito.
    cfg() { zcat /proc/config.gz 2>/dev/null | grep -m1 "^CONFIG_$1=" ; }

    if [ -d /sys/bus/hid/drivers/hid-generic ]; then
      echo "  núcleo HID: ativo (hid-generic no barramento)"
    else
      echo "  núcleo HID: AUSENTE — nem teclado USB funcionaria"
      echo "              remédio: CONFIG_HID=y (Giochi System)"
    fi

    if [ -d /sys/module/hidp ]; then
      if [ -d /sys/bus/hid/drivers/hid-generic ]; then
        echo "  transporte: hidp carregado; entrega ao controle NÃO MEDIDA"
        echo "              (só um controle pareado cria /dev/input/event*)"
      else
        echo "  transporte: hidp carregado, mas sem núcleo HID para entregar"
      fi
    elif [ -e "/lib/modules/$(uname -r)/kernel/net/bluetooth/hidp.ko" ]; then
      echo "  transporte: módulo existe, NÃO carregado  -> modprobe hidp"
      echo "              (medido no R35S: carrega e inicializa com rc=0)"
    else
      echo "  transporte: AUSENTE do kernel  -> CONFIG_BT_HIDP na imagem"
    fi

    # A config é a fonte que não mente sobre o que foi embutido; `/dev/uhid` é o
    # efeito. Quando as duas respondem, as duas aparecem.
    if [ -c /dev/uhid ]; then
      echo "  uhid:     /dev/uhid presente  (controle BLE pode virar entrada)"
    else
      u=$(cfg UHID)
      echo "  uhid:     AUSENTE  -> controle BLE pareia e NÃO vira /dev/input"
      echo "            config: ${u:-# CONFIG_UHID is not set}"
      echo "            remédio: CONFIG_UHID=y na imagem (é do Giochi System)"
    fi
  '

  titulo "pareados"
  no_aparelho '
    achei=0
    for d in /var/lib/bluetooth/*/*/info; do
      [ -f "$d" ] || continue
      achei=1
      mac=$(basename $(dirname "$d"))
      nome=$(grep -m1 "^Name=" "$d" 2>/dev/null | cut -d= -f2-)
      printf "  %-18s %s\n" "$mac" "${nome:-(sem nome)}"
    done
    [ "$achei" = 1 ] || echo "  nenhum — nada foi pareado nesta imagem"
  '

  titulo "veredito"
  # O veredito é montado aqui, com o que foi medido — não é texto fixo.
  no_aparelho '
    if [ -z "$(ls /sys/class/bluetooth/ 2>/dev/null)" ]; then
      echo "  A PILHA HCI NÃO EXISTE neste boot: o rádio não registrou."
      echo "  Isso é imagem (driver/DTS/firmware), não app."
    elif ! dmesg 2>/dev/null | grep -q "hci0.*fw version"; then
      echo "  A PILHA HCI EXISTE mas o firmware não confirmou versão."
      echo "  Sem firmware o hci0 aparece e não funciona — é imagem."
    else
      echo "  A PILHA HCI EXISTE e o firmware está carregado."
      echo "  Se um controle não pareia, pode ser timing/alcance: o"
      echo "  controlador só responde enquanto está anunciando."
      echo "  Use: bash scripts/aparelho.sh parear <MAC>"
      if [ ! -d /sys/module/hidp ]; then
        echo
        echo "  E o módulo hidp não está carregado: sem ele o controle"
        echo "  clássico não tem por onde virar /dev/input.  -> modprobe hidp"
      else
        echo
        echo "  hidp carregado. Se o controle parear e cair, o próximo dado é o"
        echo "  motivo do BlueZ (ver 'pareados' acima) — nenhum defeito de"
        echo "  configuração está provado; a entrega não foi medida."
      fi
      if [ ! -c /dev/uhid ]; then
        echo
        echo "  Ressalva para controle BLE (não clássico): falta /dev/uhid,"
        echo "  então ele pareia e não vira entrada. Também é da imagem."
      fi
    fi
  '
}

# Pareia um controle pelo endereço, com a sequência que funciona.
#
# O `0x04` do BlueZ é *page timeout*: o controlador só responde enquanto está
# anunciando, e um scan de 5 s antes do `pair` é o que separa "pareou" de
# "ConnectionAttemptFailed". Medido no X55 em 13/11/2026.
cmd_parear() {
  local mac="${1:-}"
  if [ -z "$mac" ]; then
    erro "uso: aparelho.sh parear <MAC>   (veja os endereços com: aparelho.sh bluetooth)"
    exit 2
  fi
  exigir_aparelho

  # O corpo remoto é escrito entre **aspas simples**: `$e`, `$n` e `$mac` são do
  # aparelho, não deste shell. Sem isso o shell local expande antes de enviar e
  # o `ssh` recebe uma string vazia — foi o `e: variável não associada` com
  # `set -u` da primeira versão.
  local corpo
  corpo=$(cat <<'REMOTO'
    MAC=__MAC__
    bluetoothctl power on >/dev/null 2>&1
    bluetoothctl pairable on >/dev/null 2>&1

    # Já pareado não precisa de scan: o vínculo está em /var/lib/bluetooth e o
    # que falta é conectar. Um scan antes só atrasa — e pode tirar o controle
    # do modo de anúncio justo quando ele estava pronto.
    if bluetoothctl info $MAC 2>/dev/null | grep -q 'Paired: yes'; then
      echo '  já pareado (vínculo em /var/lib/bluetooth) — conectando...'
    else
      echo '  procurando por 8 s (ponha o controle em modo de pareamento)...'
      bluetoothctl --timeout 8 scan on 2>&1 | grep -c 'Device' | sed 's/^/  dispositivos vistos: /'
      echo '  pareando...'
      bluetoothctl --agent NoInputNoOutput --timeout 30 pair $MAC 2>&1 | tail -5 | sed 's/^/    /'
      if ! bluetoothctl info $MAC 2>/dev/null | grep -q 'Paired: yes'; then
        echo '  FALHA não pareou; o motivo está nas linhas acima'
        exit 1
      fi
      bluetoothctl trust $MAC >/dev/null 2>&1
    fi

    echo '  conectando...'
    bluetoothctl --timeout 15 connect $MAC 2>&1 | tail -5 | sed 's/^/    /'
    sleep 2
    if bluetoothctl info $MAC 2>/dev/null | grep -q 'Connected: yes'; then
      echo '  ok   conectado'
    else
      echo '  não ficou conectado — o motivo está acima (0x04 = desligado ou'
      echo '  fora de alcance; reason 2 logo depois de conectar = o transporte'
      echo '  HID do kernel derrubou: ver aparelho.sh bluetooth, perfil HID)'
    fi

    echo '  entradas de /dev/input agora:'
    for e in /dev/input/event*; do
      n=$(basename $e)
      echo "    $n  $(cat /sys/class/input/$n/device/name 2>/dev/null)"
    done
REMOTO
)
  no_aparelho "${corpo//__MAC__/$mac}"
}

# ── entrada ─────────────────────────────────────────────────

case "${1:-ajuda}" in
  procurar)    cmd_procurar ;;
  diagnostico) cmd_diagnostico ;;
  instalar)    cmd_instalar ;;
  subir)       cmd_subir ;;
  parar)       cmd_parar ;;
  verificar)   cmd_verificar ;;
  log)         cmd_log ;;
  input)       shift; cmd_input "${1:-15}" ;;
  capacidades) shift; cmd_capacidades "${1:-}" ;;
  bluetooth|bt) cmd_bluetooth ;;
  parear)      shift; cmd_parear "${1:-}" ;;
  opcoes)      cmd_opcoes ;;
  boot-log)    cmd_boot_log ;;
  catalogo)    cmd_catalogo ;;
  instalar-pacote|pacote)
    shift
    cmd_instalar_pacote "$@" ;;
  instalar-do-cartao|cartao) cmd_instalar_do_cartao ;;
  portmaster)
    shift
    cmd_portmaster "$@" ;;
  emuladores)
    shift
    cmd_emuladores "$@" ;;
  emulador)
    shift
    cmd_emulador "$@" ;;
  internet)
    shift
    cmd_internet "$@" ;;
  relogio|relógio)
    shift
    case "${1:-estado}" in
      --acertar|--set|acertar) cmd_relogio_acertar ;;
      *) cmd_relogio ;;
    esac ;;
  ajuda|--help|-h|"")
    # Só o bloco de comentário do topo: para no primeiro `set -`, não numa
    # faixa fixa de linhas que sai do lugar a cada edição.
    awk 'NR>1 && /^#/ {sub(/^# ?/, ""); print; next} NR>1 {exit}' "${BASH_SOURCE[0]}"
    ;;
  *)
    falha "subcomando desconhecido: $1"
    printf 'use: procurar | diagnostico | bluetooth | parear <MAC> | instalar | subir | parar | verificar | log | boot-log | catalogo | instalar-pacote [--aceitar-sideload] | portmaster [--zip|--autoinstalar|--lista] | emuladores | emulador <id> [--arquivo pacote] | internet [--ligar|--wifi SSID] | relogio [--acertar]\n'
    exit 1
    ;;
esac
