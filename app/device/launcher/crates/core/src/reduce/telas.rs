//! Pilha de telas: entrar, voltar e o que a tela travada ainda aceita.
//!
//! `push` guarda onde o foco estava; `go_back` e `desempilhar` devolvem. Os dois
//! últimos parecem iguais e não são: `B` desistindo do teclado de senha apaga
//! **tudo**, conectar apaga só o texto e mantém o alvo (é o que
//! `ResultadoWifi` lê para dizer qual rede conectou).

use super::*;

/// Tela bloqueada (sono ou desligado) → o que a entrada pode fazer.
///
/// A regra é uma só: **qualquer** entrada de pessoa tira a tela do estado
/// travado, e nada além disso acontece naquele toque.
pub(super) fn from_locked_screen(state: State, cmd: Cmd) -> State {
    match state.screen {
        Screen::Sleeping => {
            // A tela de sono promete "pressione qualquer botão para acordar";
            // é isto que cumpre a promessa. `Wake` também passa por aqui.
            if cmd.is_user_input() || cmd == Cmd::Wake {
                State {
                    screen: Screen::Running,
                    ..state
                }
            } else {
                state
            }
        }
        // Qualquer botão reinicia, como diz o texto da tela de desligado.
        Screen::Shutdown => {
            if cmd.is_user_input() || cmd == Cmd::Reboot {
                to_reboot(state)
            } else {
                state
            }
        }
        // Em `Reboot` o pedido já foi feito: se o sistema reiniciasse de fato,
        // este processo não existiria mais. Chegar aqui com um botão significa
        // que o `reboot` falhou, então a única saída honesta é voltar para a
        // interface — insistir prenderia o usuário em "Reiniciando..." para
        // sempre.
        Screen::Reboot => {
            if cmd.is_user_input() || cmd == Cmd::Reboot {
                State {
                    screen: Screen::Running,
                    overlays: Vec::new(),
                    toast: Toast::default(),
                    ..state
                }
            } else {
                state
            }
        }
        // Inalcançável: só se entra aqui nas telas travadas.
        Screen::Boot | Screen::Running => state,
    }
}

/// Empilha um overlay e move o foco para ele, guardando onde estava.
pub(super) fn push(state: State, overlay: Overlay) -> State {
    if state.overlays.contains(&overlay) {
        return state;
    }

    let mut saved_focus = state.saved_focus.clone();
    saved_focus.insert(state.focus.zone, state.focus.index);

    let mut overlays = state.overlays.clone();
    overlays.push(overlay);

    State {
        overlays,
        saved_focus,
        focus: Focus::at(overlay.zone(), 0),
        // A camada de Shift é do teclado em uso: sobreviver à tela faria a
        // próxima senha abrir em maiúsculas sem o usuário ter pedido.
        shift: false,
        ..state
    }
}

/// Desempilha e devolve o foco para onde estava.
pub(super) fn go_back(state: State) -> State {
    // A atualização está gravando a imagem no cartão: `B` não cancela um
    // `--instalar` em andamento (o aplicador já está no meio da gravação).
    if state.top_overlay() == Some(Overlay::Atualizacao)
        && state.atualizacao.fase == Some(crate::state::FaseAtualizacao::Aplicando)
    {
        return state;
    }
    if state.overlays.is_empty() {
        // Sem overlay, "voltar" sobe um nível dentro da própria aba.
        //
        // Antes isto devolvia o estado intacto: dentro do painel de
        // configurações `B` não fazia nada, e como `←` também estava engolido
        // pela linha ajustável, a tela não tinha **nenhuma** saída. Quem entra
        // numa categoria fica preso se as duas rotas de volta falham juntas.
        //
        // Vale só para o painel: nas abas de conteúdo único (Home, Biblioteca)
        // não há nível acima, e voltar continua sem efeito.
        if state.focus.zone == Zone::SettingsContent {
            return focus_on(
                State {
                    focus: Focus::at(Zone::SettingsSidebar, state.settings_category),
                    ..state
                },
                Zone::SettingsSidebar,
                state.settings_category,
            );
        }
        return state;
    }

    // Sair do teclado de senha apaga o que foi digitado.
    //
    // Sem isto a senha continua na memória depois de `B`: o usuário desiste,
    // volta à lista e ela segue guardada. `CancelarSenha` já fazia isso; `B`
    // não fazia, e o `B` é justamente o que o rodapé anuncia.
    let era_teclado_de_senha = state.top_overlay() == Some(Overlay::WifiPassword);
    let estavam = state.overlays.len();
    let s = desempilhar(state);
    if era_teclado_de_senha && s.overlays.len() < estavam {
        let mut s = s;
        s.sem_fio.limpar_senha();
        return s;
    }
    s
}

/// Desempilha o overlay do topo e devolve o foco para onde estava.
///
/// Separado de `go_back` porque as duas saídas do teclado de senha limpam
/// coisas diferentes: `B` (desistir) apaga **tudo**, inclusive o alvo; conectar
/// apaga só o texto digitado e **mantém** o alvo, que é o que `ResultadoWifi`
/// usa para dizer qual rede conectou.
///
/// A senha nunca sobrevive a nenhuma das duas: ela não persiste em lugar
/// nenhum do estado depois que a tela fecha.
pub(super) fn desempilhar(state: State) -> State {
    if state.overlays.is_empty() {
        return state;
    }
    let mut overlays = state.overlays.clone();
    let era_aviso_driver = matches!(
        state.top_overlay(),
        Some(Overlay::AvisoReinicio | Overlay::Atualizacao)
    );
    overlays.pop();

    let zone = match overlays.last() {
        Some(overlay) => overlay.zone(),
        // O popup do driver é aberto de dentro do painel de Configurações;
        // fechar deve devolver o foco à linha do driver, não à coluna lateral.
        None if era_aviso_driver => Zone::SettingsContent,
        None => state.tab.zone(),
    };
    let index = state.saved_focus.get(&zone).copied().unwrap_or(0);

    let s = State { overlays, shift: false, ..state };
    focus_on(s, zone, index)
}

pub(super) fn open_detail(state: State) -> State {
    match state.focus.zone {
        Zone::HomeCarousel => match state.home_games().get(state.carousel).copied() {
            Some(index) => {
                let state = State {
                    selected_game: Some(index),
                    ..state
                };
                push(state, Overlay::GameDetail)
            }
            None => state,
        },
        Zone::LibraryGrid => {
            let filtered = state.filtered_games();
            match filtered.get(state.focus.index).copied() {
                Some(game_index) => {
                    let state = State {
                        selected_game: Some(game_index),
                        ..state
                    };
                    push(state, Overlay::GameDetail)
                }
                None => state,
            }
        }
        _ => state,
    }
}

pub(super) fn open_search(state: State) -> State {
    if state.has_overlay() || state.screen != Screen::Running {
        return state;
    }
    let state = State {
        search_query: String::new(),
        ..state
    };
    push(state, Overlay::Search)
}

pub(super) fn toggle_quick_settings(state: State) -> State {
    if state.top_overlay() == Some(Overlay::QuickSettings) {
        return go_back(state);
    }
    if state.has_overlay() || state.screen != Screen::Running {
        return state;
    }
    push(state, Overlay::QuickSettings)
}

// ── ciclo de vida ────────────────────────────────────────────
