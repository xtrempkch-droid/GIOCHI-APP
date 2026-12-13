//! O carrossel 3D desenhado com o pintor atual.
//!
//! ## O que este módulo é, e o que ele **não** é
//!
//! A decisão do dono (13/12/2026) é que o 3D e o HUD **coexistem**: o carrossel
//! ganha perspectiva e o resto da interface continua no pintor de sempre. A
//! alternativa — trocar o renderizador inteiro pelo `RenderContext3D` — está
//! barrada por dois fatos medidos no fonte, não por gosto:
//!
//! 1. `GlContext::create` recebe `&giochi_engine::Window`, e esse tipo **possui**
//!    a janela SDL (`into_parts` é `pub(crate)`): um app que já entregou a janela
//!    ao `WindowCanvas` não consegue construir o contexto 3D;
//! 2. o `Window::new_opengl` do próprio engine diz que um renderer 2D na mesma
//!    janela "faz o SDL escolher o caminho software em alguns drivers"
//!    (ADR-037). Ou seja: os dois renderizadores não compartilham janela.
//!
//! O pedido do seam está em `docs/issues-para-outros-repos.md`. Até ele existir,
//! a geometria do carrossel é a mesma (`core::carrossel3d`) e quem a desenha é o
//! `SDL_RenderGeometry`, que o SDL 2.0.18+ oferece e o aparelho tem (2.30.12).
//! Quando o seam chegar, troca-se **este arquivo**, não a matemática.
//!
//! ## O que se ganha, e o que não se ganha
//!
//! Ganha-se a composição 3D: cartões em perspectiva, com giro, profundidade e
//! ordem de pintor. Não se ganha iluminação por pixel nem textura em perspectiva
//! real (o quadrilátero é dividido em dois triângulos, então o mapeamento é
//! afim por triângulo) — a diferença aparece só num giro muito forte, e o
//! `GIRO` de 32° fica longe disso.
//!
//! A capa desenhada é a **arte gerada** do tema (`game_base`/`game_accent`),
//! não o `capa.png` do pacote: carregar PNG exige a feature `image` do `sdl2`,
//! que é dependência de **link** nova (`libSDL2_image`) e precisa ser medida no
//! aparelho antes de entrar no entregável.

use giochi_launcher_core::carrossel3d::{self, Modo, Vista};
use giochi_launcher_core::state::State;
use giochi_launcher_core::Zone;
use sdl2::rect::Rect;

use crate::draw::Painter;
use crate::theme;
use crate::views::{self, GameLabel, Hit, Layout, Moldura};

/// Desenha a Home no modo 3D. Devolve `false` quando o modo é o de cartões —
/// quem chama não precisa perguntar duas vezes.
pub fn home(p: &mut Painter, state: &State, layout: &mut Layout) -> bool {
    if state.settings.carrossel != Modo::Tridimensional {
        return false;
    }
    let m = Moldura::de(p);
    let n = state.games.len();
    if n == 0 {
        // Catálogo vazio tem a mesma tela do modo 2D, e por um motivo: a
        // mensagem é a mesma. Duplicar o texto aqui criaria duas frases para o
        // mesmo estado.
        views::telas::home_cartoes(p, state, layout);
        return true;
    }

    let (l, a) = p.logical_size();
    let vista = Vista::nova(l as i32, a as i32);
    let selecionado = state.carousel.min(n - 1);
    let cena = carrossel3d::cena(
        &state.carrossel_camera,
        n,
        selecionado,
        vista,
        state.carrossel_fase,
    );

    // ── os cartões, do mais longe para o mais perto ──
    let mut alvo: Option<Rect> = None;
    for cartao in &cena {
        let game = &state.games[cartao.indice];
        let base = theme::game_base(game.id);
        let accent = theme::game_accent(game.id);

        // Profundidade vira luminosidade: o que está longe escurece. É o que
        // dá a leitura de "os de trás estão atrás" mesmo em fundo escuro, e
        // custa duas cores por cartão.
        let profundidade = ((cartao.profundidade - carrossel3d::RECUO)
            / (carrossel3d::PROFUNDIDADE * 3.0))
            .clamp(0.0, 1.0);
        let escurecer = if cartao.destaque { 0.0 } else { 0.25 + profundidade * 0.45 };
        let topo = theme::mix(base, theme::BLACK, escurecer);
        let fundo = theme::mix(topo, theme::BLACK, 0.35);

        // Borda: um quadrilátero um pouco maior, atrás. Para o destaque ela é o
        // accent do jogo; para os vizinhos, um fio claro quase invisível — o
        // suficiente para separar dois cartões que se sobrepõem.
        let (borda, expansao) = if cartao.destaque {
            (accent, 0.985)
        } else {
            (theme::with_alpha(theme::WHITE, 26), 0.97)
        };
        let cantos = cantos_f32(&cartao.cantos);
        p.quad(expandir(&cartao.cantos, expansao), [borda; 4]);
        p.quad(cantos, [topo, topo, fundo, fundo]);

        if cartao.destaque {
            let largura = (cantos[1].0 - cantos[0].0).abs();
            let altura = ((cantos[3].1 - cantos[0].1).abs() + (cantos[2].1 - cantos[1].1).abs()) / 2.0;
            alvo = Some(Rect::new(
                cantos[0].0 as i32,
                cantos[0].1 as i32,
                largura as u32,
                altura as u32,
            ));
        }
    }

    // ── título, categoria e botão, abaixo da faixa ──
    //
    // O texto **não** vai sobre o cartão girado: o `SDL2_ttf` desenha em eixo de
    // tela, e um título paralelo a uma borda inclinada exigiria rasterizar cada
    // glifo (o defeito que o `launcher-teste` pagou caro para descobrir). Abaixo
    // da faixa ele fica reto e legível, que é o que o olho procura.
    let game = &state.games[selecionado];
    let accent = theme::game_accent(game.id);
    let faixa_base = cena
        .iter()
        .find(|c| c.destaque)
        .map(|c| c.cantos[3].y)
        .unwrap_or(vista.altura * 0.6);
    let f_tit = theme::F_TITLE.min((m.main_h as f32 * 0.09) as u16);
    let centro = m.safe_x + m.safe_w / 2;

    // A faixa de pontos ancora no **rodapé**, e não na área do conteúdo: no
    // modo 3D o título ocupa o lugar onde ela ficava no modo de cartões, e a
    // primeira versão disto desenhou os pontos por cima das dicas de tecla
    // (medido: `dot_y` caía em 684 num painel de 720).
    let dot_y = m.foot_y - m.e(22).max(12);
    let h_tit = p.text_size("Ay", f_tit).1;
    let h_cat = p.text_size("Ay", theme::F_TINY).1;

    // O bloco (título, categoria) fica entre o cartão e os pontos. Se não
    // couber, o título sobe — e a categoria, que é o dado mais dispensável,
    // sai antes de qualquer sobreposição (a mesma política do modo 2D).
    let desejado = faixa_base as i32 + m.e(10);
    let limite = dot_y - m.e(8);
    let titulo_y = desejado.min(limite - h_tit).max(m.top);
    let titulo = cartao_titulo(&game.title, m.safe_w, p, f_tit);
    p.text_center(centro, titulo_y, &titulo, f_tit, theme::WHITE);

    let cat_y = titulo_y + h_tit + m.e(2);
    if cat_y + h_cat <= limite {
        let cat = format!("{} • {}", game.category.to_uppercase(), game.year_label());
        p.text_center(centro, cat_y, &cat, theme::F_TINY, accent);
    }

    // Sem botão "Jogar" desenhado: no modo 3D o cartão em destaque **é** o
    // alvo, e um botão em eixo de tela por cima de um desenho inclinado é a
    // mistura que o `launcher-teste` já pagou caro para aprender.
    let _ = Zone::HomeCarousel;

    if let Some(alvo) = alvo {
        layout.hits.push((alvo, Hit::Carousel(selecionado)));
    }

    // Pontos e legenda: a **mesma** função do modo de cartões, para as duas
    // telas não divergirem na contagem nem no destaque.
    views::telas::pontos_e_legenda(p, state, &m, dot_y, h_cat);
    true
}

fn cantos_f32(cantos: &[carrossel3d::Canto; 4]) -> [(f32, f32); 4] {
    [
        (cantos[0].x, cantos[0].y),
        (cantos[1].x, cantos[1].y),
        (cantos[2].x, cantos[2].y),
        (cantos[3].x, cantos[3].y),
    ]
}

/// Encolhe (ou cresce) o quadrilátero em torno do próprio centro.
fn expandir(cantos: &[carrossel3d::Canto; 4], fator: f32) -> [(f32, f32); 4] {
    let cx = (cantos[0].x + cantos[1].x + cantos[2].x + cantos[3].x) / 4.0;
    let cy = (cantos[0].y + cantos[1].y + cantos[2].y + cantos[3].y) / 4.0;
    [
        (cx + (cantos[0].x - cx) * fator, cy + (cantos[0].y - cy) * fator),
        (cx + (cantos[1].x - cx) * fator, cy + (cantos[1].y - cy) * fator),
        (cx + (cantos[2].x - cx) * fator, cy + (cantos[2].y - cy) * fator),
        (cx + (cantos[3].x - cx) * fator, cy + (cantos[3].y - cy) * fator),
    ]
}

/// Encurta o título até caber numa linha, com reticências.
///
/// O título do cartão do modo 2D quebra em duas linhas porque tem altura; aqui
/// ele fica entre a faixa e o rodapé, e duas linhas empurrariam a categoria para
/// cima dos pontos.
fn cartao_titulo(titulo: &str, largura: i32, p: &mut Painter, tamanho: u16) -> String {
    if p.text_size(titulo, tamanho).0 <= largura {
        return titulo.to_string();
    }
    let mut cortado: String = titulo.to_string();
    while !cortado.is_empty() && p.text_size(&format!("{cortado}…"), tamanho).0 > largura {
        cortado.pop();
    }
    format!("{cortado}…")
}

/// Atualiza a câmera do carrossel 3D para o quadro.
///
/// Devolve `true` quando a cena mudou (e a tela precisa ser redesenhada). Fora
/// do modo 3D é um no-op barato — o laço do app chama isto a 60 Hz.
pub fn animar(state: &mut State, dt: f32, congelado: bool) -> bool {
    if state.settings.carrossel != Modo::Tridimensional || congelado {
        return false;
    }
    let total = state.games.len();
    if total == 0 {
        return false;
    }
    let antes = (state.carrossel_camera.x, state.carrossel_camera.alvo);
    state.carrossel_camera.mirar(state.carousel, total);
    let movendo = state.carrossel_camera.avancar(dt);
    // A fase só avança enquanto há cena: um carrossel parado não paga animação.
    if movendo || antes != (state.carrossel_camera.x, state.carrossel_camera.alvo) {
        state.carrossel_fase += dt;
    }
    movendo
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_expandir_mantem_o_centro_e_cresce_os_cantos() {
        let cantos = [
            carrossel3d::Canto { x: 10.0, y: 10.0 },
            carrossel3d::Canto { x: 20.0, y: 10.0 },
            carrossel3d::Canto { x: 20.0, y: 20.0 },
            carrossel3d::Canto { x: 10.0, y: 20.0 },
        ];
        let maiores = expandir(&cantos, 1.1);
        let cx_antes = (10.0 + 20.0) / 2.0;
        let cx_depois = (maiores[0].0 + maiores[1].0) / 2.0;
        assert!((cx_antes - cx_depois).abs() < 0.01);
        assert!(maiores[1].0 > cantos[1].x, "não cresceu");
    }

    #[test]
    fn o_expandir_com_fator_menor_encolhe() {
        // A borda do cartão é desenhada **atrás** e um pouco menor: é o que
        // deixa um fio de accent aparecendo em volta.
        let cantos = [
            carrossel3d::Canto { x: 0.0, y: 0.0 },
            carrossel3d::Canto { x: 100.0, y: 0.0 },
            carrossel3d::Canto { x: 100.0, y: 100.0 },
            carrossel3d::Canto { x: 0.0, y: 100.0 },
        ];
        let menores = expandir(&cantos, 0.9);
        assert!(menores[1].0 < 100.0);
        assert!(menores[0].0 > 0.0);
    }
}
