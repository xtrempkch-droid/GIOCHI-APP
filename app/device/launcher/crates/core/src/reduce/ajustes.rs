//! Ajustes do usuário (idioma, tema) e o aviso de rodapé.
//!
//! `escolher_idioma` fecha a boas-vindas porque a escolha acabou de ser feita:
//! mantê-la aberta faria o usuário apertar de novo para nada, com a interface
//! já traduzida atrás do painel.

use super::*;

/// Troca o idioma pela linha da aba Config (a tela de boas-vindas não abre).
pub(super) fn trocar_idioma(state: State, idioma: crate::idioma::Idioma) -> State {
    let s = State {
        settings: Settings { idioma, ..state.settings },
        idioma_definido: true,
        ..state
    };
    let nome = idioma.nome_proprio();
    let msg = crate::idioma::texto_com(s.settings.idioma, crate::idioma::Chave::ToastLanguage, nome);
    toast(s, &msg)
}

/// Escolhe o idioma na tela de boas-vindas e fecha a tela.
///
/// Fecha **porque a escolha acabou de ser feita**: manter a boas-vindas aberta
/// depois do `A` faria o usuário apertar de novo para nada, e a interface já
/// está traduzida atrás do painel.
pub(super) fn escolher_idioma(state: State, idioma: crate::idioma::Idioma) -> State {
    let s = State {
        settings: Settings { idioma, ..state.settings },
        idioma_definido: true,
        overlays: state
            .overlays
            .iter()
            .copied()
            .filter(|o| *o != Overlay::BoasVindas)
            .collect(),
        ..state
    };
    let s = if s.top_overlay().is_some() {
        s
    } else {
        State {
            focus: Focus::new(s.tab.zone()),
            ..s
        }
    };
    let nome = idioma.nome_proprio();
    let msg = crate::idioma::texto_com(s.settings.idioma, crate::idioma::Chave::ToastLanguage, nome);
    toast(s, &msg)
}

/// Troca o tema; com um tema só, diz que há um.
pub(super) fn trocar_tema(state: State, tema: crate::tema::Tema) -> State {
    let s = State {
        settings: Settings { tema, ..state.settings },
        ..state
    };
    if !tema.ha_escolha() {
        let msg = crate::idioma::texto(s.settings.idioma, crate::idioma::Chave::ToastThemeSingle);
        return toast(s, msg);
    }
    // Com duas opções o toast passa a nomear o tema escolhido, que é a
    // informação que a tela não dá sozinha numa lista curta.
    toast(s, tema.rotulo())
}

pub(super) fn toast(state: State, message: &str) -> State {
    State {
        toast: Toast::show(message),
        ..state
    }
}

/// Toast com uma chave traduzida, lendo o idioma **antes** de consumir o estado.
///
/// `toast(state, texto(state.settings.idioma, …))` não compila: a ordem de
/// avaliação move o estado para `toast` primeiro. E `&'static str` de retorno de
/// `texto` não segura empréstimo, então duas linhas resolvem sem clonar o
/// estado inteiro — que tem o catálogo dentro.
pub(super) fn toast_chave(state: State, chave: crate::idioma::Chave) -> State {
    let msg = crate::idioma::texto(state.settings.idioma, chave);
    toast(state, msg)
}
