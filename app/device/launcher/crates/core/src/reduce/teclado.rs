//! O teclado virtual: digitar no campo **visível**.
//!
//! Com o teclado de senha aberto, o campo visível é a senha e a busca não está
//! na tela — escrever na busca ali seria digitar em algo que ninguém vê.

use super::*;

/// Digita um caractere no campo **visível**.
///
/// Quando o teclado de senha está aberto, o campo visível é a senha e a busca
/// não está na tela. Escrever na busca ali seria digitar em algo que ninguém
/// vê — e o `--teclas` nunca conseguiria exercitar o caminho da senha, que é
/// justamente onde estava o defeito "não há como confirmar".
pub(super) fn push_char(state: State, c: char) -> State {
    if state.top_overlay() == Some(Overlay::WifiPassword) {
        return State {
            sem_fio: crate::state::SemFio {
                senha: format!("{}{c}", state.sem_fio.senha),
                ..state.sem_fio
            },
            ..state
        };
    }
    let mut query = state.search_query.clone();
    query.push(c);
    State {
        search_query: query,
        ..state
    }
}

pub(super) fn pop_char(state: State) -> State {
    if state.top_overlay() == Some(Overlay::WifiPassword) {
        let mut senha = state.sem_fio.senha.clone();
        senha.pop();
        return State {
            sem_fio: crate::state::SemFio {
                senha,
                ..state.sem_fio
            },
            ..state
        };
    }
    let mut query = state.search_query.clone();
    query.pop();
    State {
        search_query: query,
        ..state
    }
}
