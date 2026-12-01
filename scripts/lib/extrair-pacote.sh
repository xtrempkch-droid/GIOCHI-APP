#!/bin/sh
# Extrai um pacote .giochi no aparelho. Roda **no aparelho**, não no PC.
#
# ## Por que um script separado
#
# A primeira versão disto era um `sh -c` gigante montado com aspas dentro de
# aspas dentro de `ssh`. Ela produziu
#
#     FALHA instalação falhou: sh: "bin/giochi-pacman": unknown operand
#
# que é o shell comendo o `$(...)` aninhado. Aninhar três níveis de aspas para
# falar com outra máquina não é difícil de escrever — é difícil de **ler quando
# falha**, e o erro não aponta para a aspa errada.
#
# Copiar um arquivo e rodá-lo custa um `scp` e elimina a classe inteira.
#
# ## Uso
#
#     extrair-pacote.sh <pacote.giochi> <destino>
#
# Sai com 0 só se o app ficou instalado e o entrypoint é executável.
# Deixa o motivo em uma linha, no stdout, quando falha — quem chama mostra.

set -u

PACOTE="${1:-}"
DESTINO="${2:-}"

falhar() {
  echo "ERRO $1"
  exit 1
}

[ -n "$PACOTE" ] || falhar "uso: extrair-pacote.sh <pacote.giochi> <destino>"
[ -n "$DESTINO" ] || falhar "uso: extrair-pacote.sh <pacote.giochi> <destino>"
[ -f "$PACOTE" ] || falhar "pacote não existe: $PACOTE"

# Extrai num temporário primeiro. Extrair direto no destino deixaria um app pela
# metade se o `tar` falhasse no meio — e app pela metade no catálogo é pior que
# app ausente: o cartão aparece e não abre.
#
# ## O temporário fica na **mesma partição do destino**, não em `/tmp`
#
# Medido em 01/12/2026: `/tmp` no aparelho é **tmpfs** — 983 MB de RAM. O
# `instalar-pacote` copiava o `.giochi` para lá e extraía para lá, então um jogo
# de 804 MB precisava de ~1,7 GB de RAM num aparelho de 1,9 GB. O sintoma era
# mentiroso: o `scp` "dava certo" e o `tar` recusava o arquivo como
# **corrompido** — ele tinha sido truncado quando a tmpfs encheu.
#
# Em `/user` (a partição de dados, com 115 GiB desde a imagem de 01/12/2026) o
# mesmo pacote instala sem tocar na RAM, e a cópia final é um `mv` dentro do
# mesmo filesystem.
_DEST_DIR=$(dirname "$DESTINO")
mkdir -p "$_DEST_DIR" 2>/dev/null
TEMP="$_DEST_DIR/.giochi-extrai.$$"
rm -rf "$TEMP"
mkdir -p "$TEMP" || falhar "não consegui criar $TEMP"

if ! tar -xf "$PACOTE" -C "$TEMP" 2>/dev/null; then
  rm -rf "$TEMP"
  falhar "tar recusou o pacote (corrompido, ou não é tar)"
fi

[ -f "$TEMP/metadata.json" ] || {
  rm -rf "$TEMP"
  falhar "pacote sem metadata.json"
}

# O entrypoint vem do metadata, não de um nome fixo. Lido com `sed` porque o
# aparelho não tem `node` nem `jq` — e instalar um deles no rootfs para ler um
# campo seria troca ruim.
ENTRY=$(sed -n 's/.*"entrypoint"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$TEMP/metadata.json" | head -1)
[ -n "$ENTRY" ] || {
  rm -rf "$TEMP"
  falhar "metadata.json sem entrypoint"
}

case "$ENTRY" in
  bin/*) : ;;
  *) rm -rf "$TEMP"; falhar "entrypoint fora de bin/: $ENTRY" ;;
esac

case "$ENTRY" in
  *..*) rm -rf "$TEMP"; falhar "entrypoint com ..: $ENTRY" ;;
esac

[ -f "$TEMP/$ENTRY" ] || {
  rm -rf "$TEMP"
  falhar "entrypoint não está no pacote: $ENTRY"
}

# O bit de execução vem do pacote, mas o `tar` de algumas imagens BusyBox não o
# aplica em todos os casos. Reforçar aqui é barato; depender dele não é.
chmod +x "$TEMP/$ENTRY" 2>/dev/null
[ -x "$TEMP/$ENTRY" ] || {
  rm -rf "$TEMP"
  falhar "entrypoint não ficou executável: $ENTRY"
}

# Troca só agora: o destino antigo é removido depois de o novo estar pronto.
rm -rf "$DESTINO"
mkdir -p "$DESTINO" || {
  rm -rf "$TEMP"
  falhar "não consegui criar $DESTINO"
}

# `cp -a` tenta preservar **dono**, e o cartão não permite (uid do PC ≠ uid do
# aparelho): medido em 01/12/2026, cada arquivo saía com
# `cp: can't preserve ownership of ...: Operation not permitted`. O `cp` copiava
# mesmo assim, mas a saída deixava de ser uma linha de veredito e quem chamava
# lia a instalação inteira como FALHA. `-R` copia conteúdo e modo, que é o que
# interessa; dono no aparelho é sempre root.
cp -R "$TEMP"/. "$DESTINO"/ 2>&1 || {
  rm -rf "$TEMP" "$DESTINO"
  falhar "falhou ao copiar para $DESTINO"
}
rm -rf "$TEMP"

echo "OK $ENTRY"
