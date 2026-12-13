//! Energia, volume, brilho e sono.
//!
//! O toque curto no `KEY_POWER` dorme; segurar abre o menu **ao atingir o
//! limiar**, não ao soltar. Desligar limpa toast e overlays: o protótipo
//! disparava `showToastEffect` e `shutdown` no mesmo comando e a tela mostrava
//! "Reiniciando..." e "Sistema desligado" ao mesmo tempo.

use super::*;

pub(super) fn power_short(state: State) -> State {
    if state.has_overlay() || state.screen != Screen::Running {
        return state;
    }
    to_sleeping(state)
}

pub(super) fn power_hold(state: State) -> State {
    if state.has_overlay() || state.screen != Screen::Running {
        return state;
    }
    push(state, Overlay::PowerPopup)
}

pub(super) fn to_sleeping(state: State) -> State {
    State {
        screen: Screen::Sleeping,
        overlays: Vec::new(),
        toast: Toast::default(),
        ..state
    }
}

/// Desligar limpa toast e overlays.
///
/// O protótipo disparava `showToastEffect` e `shutdown` no mesmo comando: a tela
/// mostrava "Reiniciando..." e "Sistema desligado" ao mesmo tempo.
pub(super) fn to_shutdown(state: State) -> State {
    State {
        screen: Screen::Shutdown,
        overlays: Vec::new(),
        toast: Toast::default(),
        ..state
    }
}

/// Volta ao boot, preservando catálogo e apps.
pub(super) fn to_boot(state: State) -> State {
    let mut next = State::new(state.games.clone(), state.apps.clone());
    next.screen = Screen::Boot;
    next
}

/// Pede reinício do sistema.
pub(super) fn to_reboot(state: State) -> State {
    State {
        screen: Screen::Reboot,
        overlays: Vec::new(),
        toast: Toast::default(),
        ..state
    }
}

pub(super) fn reboot(state: State) -> State {
    to_boot(state)
}

// ── valores e busca ──────────────────────────────────────────

pub(super) fn set_volume(state: State, value: i16) -> State {
    let volume = value.clamp(0, 100) as u8;
    State {
        settings: Settings {
            volume,
            ..state.settings
        },
        ..state
    }
}

pub(super) fn set_brightness(state: State, value: i16) -> State {
    // O piso é do núcleo, e não da UI: qualquer caminho que chegue aqui — a
    // seta, o slider, um comando de diagnóstico — passa pelo mesmo limite. Com
    // `0` o `definir_fracao` escrevia `1/1666` (0,06%) e a tela ficava preta
    // com o launcher vivo, que é o pior tipo de defeito: parece travamento.
    let brightness = value.clamp(crate::state::BRILHO_MIN as i16, 100) as u8;
    State {
        settings: Settings {
            brightness,
            ..state.settings
        },
        ..state
    }
}

// ── idioma e tema ────────────────────────────────────────────
//
// As duas escolhas se parecem e **não** são iguais:
//
// - o idioma muda a tela inteira na hora e tem dois caminhos de chegada (linha
//   da aba Config e tela de boas-vindas); quem grava o arquivo é o `ui-sdl`,
//   porque o núcleo não toca em disco;
// - o tema muda a paleta e, com um tema só, não muda nada — a resposta certa
//   ali é **avisar** que há um tema, como já fazia o "Giochi Dark (único)", em
//   vez de deixar a seta sem efeito nenhum.
