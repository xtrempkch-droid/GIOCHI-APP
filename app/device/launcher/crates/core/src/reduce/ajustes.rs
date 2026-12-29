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

/// Troca a fonte do carrossel da Home e reancora a posição nele.
///
/// A quantidade de itens no carrossel pode mudar (por exemplo, de cinco para
/// dois ao alternar "recentes" com apenas dois jogos abertos). Sem reancorar,
/// `carousel`/`focus.index` apontariam para fora da lista derivada.
pub(super) fn trocar_carrossel_home(
    state: State,
    modo: crate::state::CarrosselHome,
) -> State {
    let mut s = State {
        settings: Settings {
            home_carrossel: modo,
            ..state.settings
        },
        ..state
    };
    let len = s.home_games().len();
    s.carousel = s.carousel.min(len.saturating_sub(1));
    if s.focus.zone == Zone::HomeCarousel {
        s.focus.index = s.focus.index.min(len.saturating_sub(1));
    }
    s
}

/// Troca o driver de vídeo e empilha o aviso de reinício.
///
/// A gravação do arquivo `/user/.config/giochi/video_driver` é feita pela camada
/// `ui-sdl` (o núcleo não toca em disco); aqui só a decisão de estado e o
/// popup que o usuário pediu.
pub(super) fn trocar_driver_video(
    state: State,
    driver: crate::state::DriverVideo,
) -> State {
    if driver == state.settings.driver_video {
        return state;
    }
    let s = State {
        settings: Settings {
            driver_video: driver,
            ..state.settings
        },
        ..state
    };
    push(s, Overlay::AvisoReinicio)
}

/// Troca o modo USB. Quem aplica é o `ui-sdl` (`usb::aplicar`), e é ele que
/// mostra o toast de sucesso — se o comando do sistema falhar, o estado volta
/// ao modo anterior.
pub(super) fn trocar_modo_usb(state: State, modo: crate::state::ModoUsb) -> State {
    if modo == state.settings.modo_usb {
        return state;
    }
    State {
        settings: Settings {
            modo_usb: modo,
            ..state.settings
        },
        ..state
    }
}

/// `A` na linha 4 de Config › Sistema: pede a verificação/baixa.
///
/// A linha mostra o que o sistema já sabe (o `--auto` do boot/rede consulta e
/// baixa sozinho). Se a imagem já tem a atualização baixada, abre direto a
/// confirmação; senão pede ao `ui-sdl` um `--check` + `--baixar` e só empilha a
/// confirmação quando o resultado chegar (`Cmd::AtualizacaoEstado { abrir: true }`).
pub(super) fn iniciar_atualizacao(state: State) -> State {
    use crate::state::{AcaoAtualizacao, FaseAtualizacao};
    if state.atualizacao.ocupada() {
        return state;
    }
    if state.atualizacao.ausente {
        return toast_chave(state, crate::idioma::Chave::UpdateUnavailable);
    }
    if state.atualizacao.disponivel && state.atualizacao.baixado {
        return push(state, Overlay::Atualizacao);
    }
    State {
        atualizacao: crate::state::Atualizacao {
            fase: Some(FaseAtualizacao::Verificando),
            erro: None,
            ..state.atualizacao
        },
        pedido_atualizacao: Some(AcaoAtualizacao::Verificar),
        ..state
    }
}

/// Resultado de `--status`, `--check` ou `--baixar` vindo do `giochi-update`.
///
/// `abrir` só é verdadeiro quando o usuário pediu a verificação (A na linha 4):
/// a leitura inicial (`--status`) preenche a linha e não abre tela nenhuma.
pub(super) fn atualizacao_estado(state: State, estado: crate::state::Atualizacao, abrir: bool) -> State {
    use crate::idioma::Chave;
    let idioma = state.settings.idioma;
    let disponivel = estado.disponivel;
    let baixado = estado.baixado;
    let tem_erro = estado.erro.as_deref().is_some_and(|e| !e.is_empty());
    let s = State {
        atualizacao: estado,
        pedido_atualizacao: None,
        ..state
    };
    if !abrir {
        return s;
    }
    if tem_erro {
        let msg = s.atualizacao.erro_traduzido(idioma);
        return toast(s, &msg);
    }
    if disponivel && baixado {
        return push(s, Overlay::Atualizacao);
    }
    if disponivel {
        // O canal diz que há versão nova, mas a imagem não ficou baixada:
        // tratar como falha evita abrir uma confirmação que o `--instalar`
        // recusaria por falta do arquivo.
        let msg = s.atualizacao.erro_traduzido(idioma);
        return toast(s, &msg);
    }
    let msg = crate::idioma::texto(idioma, Chave::ToastUpdateNone);
    toast(s, msg)
}

/// `A` no overlay de confirmação: pede ao `ui-sdl` para chamar
/// `/usr/bin/giochi-update --instalar`.
///
/// O overlay fica aberto mostrando "instalando…" — o aplicador grava a imagem,
/// confere o sha256 e reinicia o aparelho. Em erro, o reducer desempilha e
/// mostra a mensagem no toast.
pub(super) fn confirmar_atualizacao(state: State) -> State {
    use crate::state::{AcaoAtualizacao, FaseAtualizacao};
    if state.atualizacao.fase == Some(FaseAtualizacao::Aplicando) {
        return state;
    }
    if !(state.atualizacao.disponivel && state.atualizacao.baixado) {
        return go_back(state);
    }
    State {
        atualizacao: crate::state::Atualizacao {
            fase: Some(FaseAtualizacao::Aplicando),
            erro: None,
            ..state.atualizacao
        },
        pedido_atualizacao: Some(AcaoAtualizacao::Instalar),
        ..state
    }
}

/// Resultado de `/usr/bin/giochi-update --instalar`.
pub(super) fn atualizacao_instalada(state: State, resultado: Result<String, String>) -> State {
    use crate::idioma::Chave;
    use crate::state::FaseAtualizacao;
    let idioma = state.settings.idioma;
    match resultado {
        Ok(_) => {
            let s = State {
                atualizacao: crate::state::Atualizacao {
                    fase: Some(FaseAtualizacao::Aplicando),
                    erro: None,
                    ..state.atualizacao
                },
                ..state
            };
            let msg = crate::idioma::texto(idioma, Chave::ToastUpdateRestarting);
            toast(s, msg)
        }
        Err(msg) => {
            let s = if state.top_overlay() == Some(Overlay::Atualizacao) {
                desempilhar(state)
            } else {
                state
            };
            let s = State {
                atualizacao: crate::state::Atualizacao {
                    fase: None,
                    erro: Some(msg.clone()),
                    ..s.atualizacao
                },
                ..s
            };
            let texto = crate::idioma::texto_com(idioma, Chave::ToastUpdateError, &msg);
            toast(s, &texto)
        }
    }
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
