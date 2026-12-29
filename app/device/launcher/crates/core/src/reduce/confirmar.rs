//! O que o botão `A` faz em cada zona — a maior decisão do reducer.
//!
//! Um `match` por `Zone` porque `A` significa coisas diferentes em cada lugar:
//! abrir o jogo no carrossel, marcar filtro na faixa, trocar categoria nos
//! ajustes, confirmar no diálogo. Juntar isso num módulo deixa visível que
//! **toda** zona tem um destino — e que uma zona nova sem ramo é um silêncio.

use super::*;

pub(super) fn confirm(state: State) -> State {
    // `A` dentro do testador não reabre nem confirma nada: o diagnóstico é
    // passivo, e a única saída é `B`.
    if state.top_overlay() == Some(Overlay::TesteControle) {
        return state;
    }

    let zone = state.focus.zone;
    let index = state.focus.index;

    match zone {
        Zone::HomeCarousel => {
            // **A aqui abre o jogo.** Antes só aparecia o aviso "Iniciando X..."
            // e nada acontecia: era um substituto de ação, não a ação.
            //
            // É o mesmo defeito que o botão "Jogar" da ficha tinha, uma camada
            // acima — a correção foi feita em `GameDetailActions` e este ramo
            // ficou para trás. E o rodapé da Home anuncia literalmente
            // `A — Jogar`, então a promessa estava na tela.
            //
            // O detalhe continua no X (`Cmd::Options` → `open_detail`), que é o
            // que o rodapé diz na tecla ao lado. Dois rótulos diferentes, dois
            // efeitos diferentes.
            //
            // Clona id e título antes de mover o estado: `toast` consome `state`
            // e o empréstimo de `focused_game` não pode sobreviver a isso.
            let alvo = state.focused_game().map(|game| (game.id, game.title.clone()));
            match alvo {
                Some((id, title)) => {
                    let msg = crate::idioma::texto_com(
                        state.settings.idioma,
                        crate::idioma::Chave::ToastStarting,
                        &title,
                    );
                    let s = toast(state, &msg);
                    State {
                        lancar: Some(Pedido::jogo(id)),
                        ..s
                    }
                }
                None => state,
            }
        }

        Zone::LibraryGrid => {
            let filtered = state.filtered_games();
            match filtered.get(index).copied() {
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

        // ── aba Apps ────────────────────────────────────────
        //
        // Antes isto era só `toast("Abrindo X...")`: a lista de apps era escrita
        // no código (`demo_apps()`) e nenhum deles existia no aparelho, então não
        // havia o que abrir. Com a detecção (§`deteccao`), o item é real e o
        // pedido de lançamento sai pelo mesmo caminho do jogo —
        // `state.lancar = Some(Pedido::app(i))` —, com o tipo separando os dois
        // índices.
        Zone::AppsGrid => {
            let alvo = state.apps.get(index).map(|app| (index, app.title.clone()));
            match alvo {
                Some((indice, title)) => {
                    let msg = crate::idioma::texto_com(
                        state.settings.idioma,
                        crate::idioma::Chave::ToastOpening,
                        &title,
                    );
                    let s = toast(state, &msg);
                    State {
                        lancar: Some(Pedido::app(indice as u32)),
                        ..s
                    }
                }
                None => state,
            }
        }

        Zone::SettingsSidebar => State {
            settings_category: index,
            ..state
        },

        // Cada linha do painel de configurações agora **faz alguma coisa**.
        //
        // Antes o painel da direita era só texto: `Zone::SettingsContent` não
        // existia, então nenhuma linha recebia foco e nada abria. Era a queixa
        // literal — "a aba de configuração não é navegável".
        Zone::SettingsContent => {
            let categoria = crate::state::SETTINGS_CATEGORIES
                .get(state.settings_category)
                .copied()
                .unwrap_or("about");
            match (categoria, index) {
                // Rede: a linha 0 abre Wi-Fi, a 1 abre Bluetooth.
                ("network", 0) => push(state, Overlay::WifiList),
                ("network", 1) => push(state, Overlay::BtList),
                ("sound", 0) => {
                    // Volume não abre tela: o ajuste é aqui mesmo, com ← →.
                    // Um overlay para um número seria mais passos, não menos.
                    let atual = state.settings.volume;
                    let msg = crate::idioma::texto_com(
                        state.settings.idioma,
                        crate::idioma::Chave::ToastVolume,
                        &atual.to_string(),
                    );
                    toast(state, &msg)
                }
                // Aparência: 0 é o tema, 1 é o idioma, 2 é a escala.
                //
                // A linha do idioma **não abre lista**: ← → já percorre os dez
                // e o efeito é imediato, então uma tela a mais só acrescentaria
                // passos entre a tecla e o resultado.
                ("appearance", 0) => {
                    let chave = if state.settings.tema.ha_escolha() {
                        crate::idioma::Chave::ToastUseArrows
                    } else {
                        crate::idioma::Chave::ToastThemeSingle
                    };
                    toast_chave(state, chave)
                }
                ("appearance", 1) => {
                    toast_chave(state, crate::idioma::Chave::ToastUseArrows)
                }
                ("appearance", 2) => {
                    toast_chave(state, crate::idioma::Chave::ToastScaleFollows)
                }
                ("appearance", 3) => {
                    toast_chave(state, crate::idioma::Chave::ToastUseArrows)
                }
                ("appearance", _) => {
                    toast_chave(state, crate::idioma::Chave::ToastScaleFollows)
                }
                // Controle: a última linha é a única que abre tela; as sete
                // anteriores são a legenda do mapa.
                ("controller", 7) => push(state, Overlay::TesteControle),
                ("system", 0) => toast(state, "launcher 0.1.0"),
                // Linhas ajustáveis de Sistema (desempenho, driver e modo USB)
                // não abrem tela: ← → já muda o valor, e o driver ainda mostra
                // o popup.
                ("system", 1) | ("system", 2) | ("system", 3) => {
                    toast_chave(state, crate::idioma::Chave::ToastUseArrows)
                }
                // Atualização do sistema (OTA): consulta o canal / baixa e
                // abre a confirmação; o aplicador é o `/usr/bin/giochi-update`.
                ("system", 4) => iniciar_atualizacao(state),
                _ => toast_chave(state, crate::idioma::Chave::ToastUseArrows),
            }
        }

        // Boas-vindas: `A` escolhe o idioma em foco.
        //
        // A lista é `Idioma::TODOS`, a mesma que a view desenha — dois lugares
        // descrevendo a mesma lista é como o carrossel ficou dessincronizado do
        // foco; aqui o índice vem do enum e a view só desenha a mesma ordem.
        Zone::IdiomaLista => match crate::idioma::Idioma::TODOS.get(index) {
            Some(idioma) => escolher_idioma(state, *idioma),
            None => state,
        },

        // Lista de redes: a última linha é "procurar de novo".
        Zone::WifiNetworks => {
            let total = state.sem_fio.redes.len();
            if index >= total {
                // Varredura: a UI precisa saber para chamar o `wpa_cli`.
                //
                // Num aparelho **sem rádio** (R35S) esta linha fica inerte: sem
                // a guarda, apertar A nela ligaria "procurando…" para sempre —
                // uma promessa que o hardware nunca vai cumprir.
                if state.sem_fio.tem_wifi == Some(false) {
                    return state;
                }
                State {
                    sem_fio: crate::state::SemFio {
                        escaneando: true,
                        erro: None,
                        ..state.sem_fio
                    },
                    ..state
                }
            } else {
                let rede = state.sem_fio.redes[index].clone();
                if rede.protegida && !rede.salva {
                    // Pede a senha: guarda o alvo e limpa o campo.
                    let s = State {
                        sem_fio: crate::state::SemFio {
                            alvo: Some(rede.ssid),
                            senha: String::new(),
                            senha_visivel: false,
                            erro: None,
                            ..state.sem_fio
                        },
                        ..state
                    };
                    push(s, Overlay::WifiPassword)
                } else {
                    // Rede aberta ou já salva: conecta direto.
                    State {
                        sem_fio: crate::state::SemFio {
                            alvo: Some(rede.ssid),
                            ..state.sem_fio
                        },
                        ..state
                    }
                }
            }
        }

        // O botão Conectar: a saída do teclado de senha.
        //
        // Sem esta zona a tela não tinha como confirmar nada — o comando
        // `ConectarSenha` existia e ninguém o emitia. `B` descartava o que foi
        // digitado, `A` digitava, e a senha nunca entrava em vigor.
        Zone::PasswordActions => reduce(state, Cmd::ConectarSenha),

        // Teclado virtual: mesma grade para a busca e para a senha; o destino
        // do caractere é que muda (`push_char` decide pelo overlay).
        //
        // Os dois braços eram separados e **divergiam** — o da senha tinha o
        // próprio `pop` e nunca aplicava camada nenhuma. Com o ABNT, um braço
        // só garante que a tecla que o desenho mostra é a que os dois caminhos
        // digitam.
        Zone::PasswordKeys | Zone::SearchKeyboard => {
            let row = index / KEYBOARD_COLS;
            let col = index % KEYBOARD_COLS;
            match KEYBOARD.get(row).and_then(|r| r.get(col)).copied() {
                Some(SHIFT) => State { shift: !state.shift, ..state },
                Some(BACKSPACE) => pop_char(state),
                Some(c) => {
                    let c = if state.shift { com_shift(c) } else { c };
                    push_char(state, c)
                }
                None => state,
            }
        }

        // Bluetooth: última linha é "procurar de novo".
        Zone::BtDevices => {
            let total = state.sem_fio.dispositivos.len();
            if index >= total {
                // Mesma guarda do Wi-Fi: sem rádio, "procurar" não faz nada.
                if state.sem_fio.tem_bt == Some(false) {
                    return state;
                }
                State {
                    sem_fio: crate::state::SemFio {
                        bt_escaneando: true,
                        ..state.sem_fio
                    },
                    ..state
                }
            } else {
                let mac = state.sem_fio.dispositivos[index].mac.clone();
                State {
                    sem_fio: crate::state::SemFio {
                        bt_alvo: Some(mac),
                        ..state.sem_fio
                    },
                    ..state
                }
            }
        }

        Zone::LibraryFilters => state,

        Zone::SearchResults => {
            let results = state.search_results();
            match results.get(index).copied() {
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

        Zone::QuickSettings => match index {
            3 => reduce(state, Cmd::ToggleWifi),
            4 => reduce(state, Cmd::ToggleBluetooth),
            5 => reduce(state, Cmd::ToggleHud),
            6 => to_sleeping(state),
            7 => to_boot(state),
            _ => state,
        },

        Zone::GameDetailActions => match index {
            0 => {
                // O "Jogar" mostrava `Iniciando X...` e não abria nada: era só
                // um aviso, e o usuário apertava de novo. O pedido de verdade
                // viaja em `state.lancar`; quem executa é o `ui-sdl`, que
                // precisa liberar o DRM antes de ceder a tela.
                let alvo = state
                    .selected_game
                    .and_then(|i| state.games.get(i))
                    .map(|game| (game.id, game.title.clone()));
                match alvo {
                    Some((id, title)) => {
                        let msg = crate::idioma::texto_com(
                            state.settings.idioma,
                            crate::idioma::Chave::ToastStarting,
                            &title,
                        );
                        let s = toast(go_back(state), &msg);
                        State {
                            lancar: Some(Pedido::jogo(id)),
                            ..s
                        }
                    }
                    None => state,
                }
            }
            1 => toggle_favorite(state),
            2 => toast_chave(state, crate::idioma::Chave::ToastGameOptions),
            3 => go_back(state),
            _ => state,
        },

        Zone::PowerActions => match index {
            0 => to_sleeping(state),
            1 => to_reboot(state),
            2 => to_shutdown(state),
            3 => go_back(state),
            _ => state,
        },
        // Aviso de reinício: A (e B, pelo `go_back`) fecham o popup.
        // Atualização: A confirma a instalação; B (pelo `go_back`) cancela.
        Zone::AvisoAcao => match state.top_overlay() {
            Some(Overlay::Atualizacao) => confirmar_atualizacao(state),
            _ => go_back(state),
        },
    }
}

pub(super) fn toggle_favorite(state: State) -> State {
    let Some(selected) = state.selected_game else {
        return state;
    };

    let mut games = state.games.clone();
    if let Some(game) = games.get_mut(selected) {
        game.favorite = !game.favorite;
    }

    let favorite = games.get(selected).map(|g| g.favorite).unwrap_or(false);
    let message = if favorite {
        "Adicionado aos favoritos"
    } else {
        "Removido dos favoritos"
    };

    toast(State { games, ..state }, message)
}

// ── pilha de overlays ────────────────────────────────────────
