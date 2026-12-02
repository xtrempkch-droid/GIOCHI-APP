#!/usr/bin/env bash
# Registra o hash do fonte que produziu um binário de app.
#
# ## Por que existe
#
# O `bin/` é entregável (AGENTS §15): é o que vai para o aparelho. Ele **não** se
# atualiza sozinho, e em 02/12/2026 aconteceu três vezes na mesma rodada — o do
# Star Dust estava desde **26/11**, o da música desde **15/11**. O sintoma é "o
# repo tem o código e o aparelho tem o binário velho", e descobrir isso à mão
# custa uma rodada por vez.
#
# Aqui o build grava o hash; `tests/bin-atualizado.test.mjs` recalcula e **falha**
# quando diverge. Roda no CI: não precisa de aparelho nem de toolchain aarch64.
#
# ## O hash cobre o fonte que o binário **realmente** usa
#
# O Star Dust não compila só os próprios 4 arquivos: ele inclui 17 arquivos do
# launcher por `#[path]` e depende de `giochi-launcher-core` por caminho. Hashear
# só a pasta dele daria "atualizado" com o núcleo mudado — que é o defeito que
# este registro existe para pegar. Por isso a função aceita raízes extras.
#
# ## Por que o arquivo fica na raiz do app
#
# `ARQUIVOS_DA_RAIZ` do `check-checkout.mjs` do GIOCHI-OS só conhece
# `metadata.json` e `capa.png`. Qualquer outro arquivo solto na raiz do app é
# tratado como desenvolvimento: não é exigido no `sparse-checkout` e não viaja
# para a imagem. É exatamente o que se quer de um registro de build.
#
# A conta é a mesma nos três scripts, e é de propósito: três cópias envelhecem
# diferente (§13, "duas implementações da mesma regra").

# <app-dir> <nome-binario> [raízes extras, separadas por espaço]
#
# As raízes são **caminhos absolutos ou relativos ao repo**; o que entra no hash
# é o caminho relativo ao repo, para dois arquivos de mesmo nome não colidirem.
registrar_fonte() {
  local app="$1" nome="$2" extras="${3:-}"
  local rel_app="${app#"$RAIZ"/}"
  local dir raiz f

  # Array e não string: concatenar com `$( )` come o newline final de cada
  # pedaço, e o último arquivo de um diretório se funde com o primeiro do
  # seguinte. Medido na música: 10 + 6 arquivos viravam 15, sem aviso.
  local -a lista=()

  for dir in crates src; do
    [ -d "$app/$dir" ] || continue
    while IFS= read -r f; do
      lista+=("$rel_app/$f")
    done < <( cd "$app" && find "$dir" -name '*.rs' -not -path '*/target/*' | LC_ALL=C sort )
  done

  for raiz in $extras; do
    [ -d "$raiz" ] || continue
    local rel_raiz="${raiz#"$RAIZ"/}"
    while IFS= read -r f; do
      lista+=("$rel_raiz/${f#./}")
    done < <( cd "$raiz" && find . -name '*.rs' -not -path '*/target/*' | LC_ALL=C sort )
  done

  [ "${#lista[@]}" -gt 0 ] || { echo "registrar_fonte: nenhum .rs em $app" >&2; return 1; }

  # Caminho **e** hash na mesma linha: o caminho entra na conta, senão mover um
  # arquivo de módulo não mudaria o número.
  local soma final
  soma="$(
    cd "$RAIZ" || exit 1
    printf '%s\n' "${lista[@]}" "$rel_app/Cargo.toml" "$rel_app/Cargo.lock" \
      | while IFS= read -r f; do
          [ -f "$f" ] && printf '%s  %s\n' "$(sha256sum "$f" | cut -d' ' -f1)" "$f"
        done
  )"
  final="$(printf '%s' "$soma" | sha256sum | cut -d' ' -f1)"

  {
    echo "# Gerado por $(basename "${BASH_SOURCE[1]:-build}") — NÃO EDITE."
    echo "# Hash do fonte (*.rs, Cargo.toml, Cargo.lock) que produziu bin/$nome."
    echo "# O teste tests/bin-atualizado.test.mjs recalcula e reprova se divergir."
    echo "bin=$nome"
    echo "arquivos=${#lista[@]}"
    echo "fonte=$final"
  } > "$app/fonte.sha256"

  if declare -F log >/dev/null; then
    log "  fonte: $rel_app/fonte.sha256 (${final:0:12}…, ${#lista[@]} arquivo(s))"
  else
    echo "  fonte: $rel_app/fonte.sha256 (${final:0:12}…)"
  fi
}
