//! Movimento e foco: o direcional e o que ele muda no estado.
//!
//! Separado de `reduce.rs` porque aqui mora a regra que mais erra em silêncio:
//! `carousel` e `focus.index` descrevem a mesma coisa por caminhos diferentes, e
//! toda troca de zona passa por `focus_on` para que o destacado e o desenhado
//! não possam divergir.

use super::*;

pub(super) fn nav(state: State, dir: Dir) -> State {
    // O testador ao vivo não navega: o foco fica onde estava e o B fecha.
    // Sem esta guarda, a seta moveria o foco atrás do overlay e o usuário
    // voltaria para uma linha diferente da que abriu.
    if state.top_overlay() == Some(Overlay::TesteControle) {
        return state;
    }

    // Ajustes rápidos: horizontal ajusta, não move.
    if state.focus.zone == Zone::QuickSettings && matches!(dir, Dir::Left | Dir::Right) {
        let delta: i16 = if dir == Dir::Right { 5 } else { -5 };
        return match state.focus.index {
            0 => {
                let value = state.settings.volume as i16 + delta;
                set_volume(state, value)
            }
            1 => {
                let value = state.settings.brightness as i16 + delta;
                set_brightness(state, value)
            }
            2 => {
                let step: isize = if dir == Dir::Right { 1 } else { -1 };
                State {
                    settings: Settings {
                        perf: state.settings.perf.step(step),
                        ..state.settings
                    },
                    ..state
                }
            }
            _ => state,
        };
    }

    // Configurações: ← → **só** ajustam quando a linha tem o que ajustar.
    //
    // ## O bug que isto conserta
    //
    // A versão anterior tratava toda linha do painel como ajustável e terminava
    // com `return state`, que descarta a seta esquerda antes de `navigate()` vê-la.
    // Resultado medido no aparelho: entrar em "Aparência → Tema", apertar ← e
    // nada acontecer — o painel não tinha saída, e o `← Categorias` do rodapé
    // era promessa vazia.
    //
    // A consulta agora é à mesma função que o desenho usa
    // (`settings_ajustavel`), então linha ajustável e linha navegável não podem
    // divergir. Nas demais, a seta cai no `navigate()` e `←` volta para a coluna.
    if state.focus.zone == Zone::SettingsContent
        && matches!(dir, Dir::Left | Dir::Right)
        && crate::state::settings_ajustavel(state.settings_category, state.focus.index)
    {
        let passo: isize = if dir == Dir::Right { 1 } else { -1 };
        let categoria = crate::state::SETTINGS_CATEGORIES
            .get(state.settings_category)
            .copied()
            .unwrap_or("");
        return match categoria {
            "sound" => {
                let alvo = state.settings.volume as i16 + (passo * 5) as i16;
                set_volume(state, alvo)
            }
            // Sistema: linha 1 desempenho, linha 2 driver de vídeo, linha 3
            // modo USB. Antes o ramo aplicava `perf` a qualquer linha; com as
            // linhas novas, ← → no driver ou no USB mexeria no desempenho.
            "system" => match state.focus.index {
                1 => State {
                    settings: Settings {
                        perf: state.settings.perf.step(passo),
                        ..state.settings
                    },
                    ..state
                },
                2 => {
                    let atual = state.settings.driver_video;
                    let novo = if passo > 0 {
                        atual.step(1)
                    } else {
                        atual.step(-1)
                    };
                    trocar_driver_video(state, novo)
                }
                3 => {
                    let atual = state.settings.modo_usb;
                    let novo = if passo > 0 {
                        atual.step(1)
                    } else {
                        atual.step(-1)
                    };
                    trocar_modo_usb(state, novo)
                }
                // A linha 4 (atualização) não é ajustável por ← →: o `A` abre a
                // confirmação (`confirmar.rs`, `("system", 4)`).
                _ => state,
            },
            // Aparência: linha 0 é o tema, linha 1 é o idioma. As duas já
            // existiam na tela como texto ("Giochi Dark (único)"); agora a seta
            // age nelas pelo mesmo caminho de dado que o volume, e o valor é
            // lido do estado — não de uma cópia na view.
            "appearance" => match state.focus.index {
                0 => {
                    let atual = state.settings.tema;
                    let novo = if passo > 0 {
                        atual.proximo()
                    } else {
                        atual.anterior()
                    };
                    trocar_tema(state, novo)
                }
                1 => {
                    let atual = state.settings.idioma;
                    let novo = if passo > 0 {
                        atual.proximo()
                    } else {
                        atual.anterior()
                    };
                    trocar_idioma(state, novo)
                }
                // Linha 3: fonte do carrossel da Home.
                3 => {
                    let atual = state.settings.home_carrossel;
                    let novo = if passo > 0 {
                        atual.step(1)
                    } else {
                        atual.step(-1)
                    };
                    trocar_carrossel_home(state, novo)
                }
                _ => state,
            },
            _ => state,
        };
    }

    // Filtros: horizontal troca o filtro ativo.
    if state.focus.zone == Zone::LibraryFilters && matches!(dir, Dir::Left | Dir::Right) {
        let step: isize = if dir == Dir::Right { 1 } else { -1 };
        let current = Filter::ALL
            .iter()
            .position(|f| *f == state.library_filter)
            .unwrap_or(0);
        let next = (current as isize + step).rem_euclid(Filter::ALL.len() as isize) as usize;
        // Mesma função do gatilho: aqui o foco já está na faixa, então o chip
        // acompanha — que é o comportamento que sempre existiu neste caminho.
        return trocar_filtro(state, Filter::ALL[next]);
    }

    match navigate(&state, dir) {
        Some(focus) => {
            let carousel = if focus.zone == Zone::HomeCarousel {
                focus.index
            } else {
                state.carousel
            };
            // Andar pela coluna lateral muda a categoria na hora, como as abas
            // do topo. Exigir Confirm em cada item fazia o painel da direita
            // mostrar o conteúdo da categoria anterior enquanto o destaque
            // estava em outra.
            let settings_category = if focus.zone == Zone::SettingsSidebar
                && focus.index < crate::state::SETTINGS_CATEGORIES.len()
            {
                focus.index
            } else {
                state.settings_category
            };
            State {
                focus,
                carousel,
                settings_category,
                ..state
            }
        }
        None => state,
    }
}

pub(super) fn set_filter(state: State, filter: Filter) -> State {
    let index = Filter::ALL
        .iter()
        .position(|f| *f == filter)
        .unwrap_or(0);
    State {
        library_filter: filter,
        focus: Focus::at(Zone::LibraryFilters, index),
        ..state
    }
}

/// Troca de sub-aba: filtros na Biblioteca, categorias nos Ajustes.
///
/// ## A regra que faz isto valer a pena
///
/// Quem troca de sub-aba **não sai do lugar onde está olhando**. Se o foco está
/// na grade de jogos, ele fica na grade; se está na faixa de filtros, acompanha
/// o chip novo; se está na coluna de categorias, acompanha a categoria.
///
/// Sem essa regra, `set_filter` (que existe para o `← →` **dentro** da faixa)
/// arrancaria o usuário da grade a cada toque no gatilho — o oposto de atalho,
/// porque obrigaria a voltar para baixo com o direcional toda vez.
pub(super) fn sub_tab(state: State, delta: isize) -> State {
    if state.has_overlay() || state.screen != Screen::Running {
        return state;
    }

    match state.tab {
        Tab::Library => {
            let atual = Filter::ALL
                .iter()
                .position(|f| *f == state.library_filter)
                .unwrap_or(0);
            let novo = (atual as isize + delta).rem_euclid(Filter::ALL.len() as isize) as usize;
            trocar_filtro(state, Filter::ALL[novo])
        }
        Tab::Settings => trocar_categoria(state, delta),
        // Home e Apps não têm sub-abas; o gatilho fica sem efeito em vez de
        // fazer outra coisa, senão a mesma tecla teria dois significados.
        _ => state,
    }
}

/// Aplica o filtro preservando o lugar do usuário na tela.
pub(super) fn trocar_filtro(state: State, filtro: Filter) -> State {
    let index = Filter::ALL.iter().position(|f| *f == filtro).unwrap_or(0);
    let na_faixa = state.focus.zone == Zone::LibraryFilters;
    let s = State {
        library_filter: filtro,
        ..state
    };
    if na_faixa {
        focus_on(s, Zone::LibraryFilters, index)
    } else {
        // `focus_on` re-clampa o índice à nova lista: um filtro mais curto não
        // pode deixar o foco apontando para um cartão que não existe mais.
        let (zona, indice) = (s.focus.zone, s.focus.index);
        focus_on(s, zona, indice)
    }
}

/// Cicla a categoria das configurações preservando o painel em foco.
pub(super) fn trocar_categoria(state: State, delta: isize) -> State {
    let total = crate::state::SETTINGS_CATEGORIES.len() as isize;
    let atual = state.settings_category as isize;
    let novo = (atual + delta).rem_euclid(total) as usize;

    let s = State {
        settings_category: novo,
        ..state
    };

    match s.focus.zone {
        // Na coluna: o destaque acompanha a categoria, como no `↑↓`.
        Zone::SettingsSidebar => focus_on(s, Zone::SettingsSidebar, novo),
        // No painel: fica no painel, mas re-clampado — uma categoria com menos
        // linhas não pode deixar o foco numa linha que não existe.
        Zone::SettingsContent => {
            if crate::state::settings_rows(novo) == 0 {
                // Categoria só de texto ("Sobre"): não há linha para focar,
                // então o foco volta para a coluna em vez de sumir.
                focus_on(s, Zone::SettingsSidebar, novo)
            } else {
                let indice = s.focus.index;
                focus_on(s, Zone::SettingsContent, indice)
            }
        }
        _ => s,
    }
}

// ── confirmação ──────────────────────────────────────────────

/// Move o foco para `zone`/`index`, mantendo o carrossel coerente com o foco.
///
/// `carousel` é campo derivado: `views` desenha o item central por
/// `state.carousel`, não por `focus.index`. Toda troca de zona passa por aqui
/// para que o item destacado e o item desenhado não possam divergir.
pub(super) fn focus_on(state: State, zone: Zone, index: usize) -> State {
    let len = state.zone_len(zone);
    let index = if len == 0 { 0 } else { index.min(len - 1) };
    let carousel = if zone == Zone::HomeCarousel {
        index
    } else {
        state.carousel
    };
    State {
        focus: Focus::at(zone, index),
        carousel,
        ..state
    }
}

pub(super) fn tab_step(state: State, delta: isize) -> State {
    if state.has_overlay() || state.screen != Screen::Running {
        return state;
    }

    let mut saved_focus = state.saved_focus.clone();
    saved_focus.insert(state.focus.zone, state.focus.index);

    let tab = state.tab.step(delta);
    let zone = tab.zone();
    let index = saved_focus.get(&zone).copied().unwrap_or(0);

    focus_on(
        State {
            tab,
            saved_focus,
            ..state
        },
        zone,
        index,
    )
}
