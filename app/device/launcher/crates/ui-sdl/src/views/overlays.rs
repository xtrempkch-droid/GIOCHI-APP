//! Os painéis que se empilham sobre a tela.
//!
//! Todos compartilham a mesma moldura (`panel`) e a mesma regra: quem está por
//! cima recebe o foco, e o `B` desempilha na ordem inversa.

use super::*;

pub fn overlays(
    p: &mut Painter,
    state: &State,
    layout: &mut Layout,
    frame: &giochi_launcher_core::GamepadFrame,
) {
    let m = Moldura::de(p);
    if state.overlays.is_empty() && state.screen == giochi_launcher_core::Screen::Running {
        return;
    }

    // Escurece o fundo.
    p.fill_rect(0, 0, m.w, m.h, theme::with_alpha(theme::BLACK, 200));

    for overlay in &state.overlays {
        match overlay {
            Overlay::QuickSettings => quick_settings(p, state, layout),
            Overlay::GameDetail => game_detail(p, state, layout),
            Overlay::PowerPopup => power_popup(p, state, layout),
            Overlay::Search => search(p, state, layout),
            Overlay::WifiList => wifi_list(p, state, layout),
            Overlay::WifiPassword => wifi_password(p, state, layout),
            Overlay::BtList => bt_list(p, state, layout),
            Overlay::TesteControle => teste_controle(p, state, frame),
            Overlay::BoasVindas => boas_vindas(p, state, layout),
            Overlay::AvisoReinicio => aviso_reinicio(p, state, layout),
            Overlay::Atualizacao => atualizacao_confirma(p, state, layout),
        }
    }

    match state.screen {
        giochi_launcher_core::Screen::Sleeping => {
            p.fill_rect(0, 0, m.w, m.h, theme::BLACK);
            let cx = m.w / 2;
            let lua = m.e(72).max(40);
            p.icon("moon", cx, m.h / 2 - m.e(28).max(12), lua, theme::with_alpha(theme::accent(), 130));
            let aviso = t(state, Chave::ScreenSleep);
            let aviso = truncate(aviso, m.safe_w, &mut |s| p.text_size(s, theme::F_SMALL).0);
            p.text_center(cx, m.h / 2 + m.e(20).max(10), &aviso, theme::F_SMALL, theme::dim());
        }
        giochi_launcher_core::Screen::Shutdown => {
            p.fill_rect(0, 0, m.w, m.h, theme::BLACK);
            let cx = m.w / 2;
            p.text_center(
                cx,
                m.h / 2 - m.e(12).max(6),
                t(state, Chave::ScreenOff),
                theme::F_BODY,
                theme::faint(),
            );
            p.text_center(
                cx,
                m.h / 2 + m.e(14).max(8),
                t(state, Chave::ScreenOffRestart),
                theme::F_SMALL,
                theme::faint(),
            );
        }
        giochi_launcher_core::Screen::Reboot => {
            p.fill_rect(0, 0, m.w, m.h, theme::BLACK);
            p.text_center(
                m.w / 2,
                m.h / 2,
                t(state, Chave::ScreenReboot),
                theme::F_BODY,
                theme::dim(),
            );
        }
        giochi_launcher_core::Screen::Boot => {
            p.fill_rect(0, 0, m.w, m.h, theme::BLACK);
            let cx = m.w / 2;
            p.text_center(cx, m.h / 2 - m.e(42).max(24), "GIOCHI", theme::F_LOGO, theme::accent());
            p.text_center(cx, m.h / 2 + m.e(2).max(1), "launcher 0.1.0", theme::F_TINY, theme::faint());
        }
        giochi_launcher_core::Screen::Running => {}
    }
}

pub(crate) fn quick_settings(p: &mut Painter, state: &State, layout: &mut Layout) {
    let m = Moldura::de(p);
    // O painel era 520×388 em y=140 fixos: num painel 480 px de altura ele
    // terminava em y=528, fora da tela, e os dois botões ficavam invisíveis.
    let w = m.safe_w.min(m.e(520).max(300));
    let x = m.centro(w);
    // 6 controles + 2 botões, igual ao `QUICK_SETTINGS_ROWS` do núcleo.
    let rows = QUICK_SETTINGS_ROWS - 2;
    let row_h = m.e(40).max(30);
    let gap_r = m.e(6).max(3);
    let header = m.e(48).max(32);
    let btn_h = m.e(theme::TOUCH).max(30);
    let borda = m.e(16).max(8);
    let h = header + rows as i32 * (row_h + gap_r) + btn_h + borda * 2;
    let y = ((m.h - h) / 2).max(m.top);
    let r_painel = m.e(theme::RADIUS_PANEL).max(4);
    let r_caixa = m.e(8).max(3);
    p.fill_round_rect(x, y, w, h, r_painel, theme::panel());
    p.stroke_round_rect(x, y, w, h, r_painel, theme::line2());

    p.text_left(
        x + borda,
        y + borda,
        t(state, Chave::QuickTitle),
        theme::F_BODY,
        theme::text(),
    );

    let focused = |index: usize| state.focus.zone == Zone::QuickSettings && state.focus.index == index;
    let mut ry = y + header;

    for index in 0..rows {
        if focused(index) {
            p.stroke_round_rect(x + 8, ry, w - 16, row_h, r_caixa, theme::accent());
        }
        p.fill_round_rect(x + 8, ry, w - 16, row_h, r_caixa, theme::with_alpha(theme::BLACK, 70));

        let (label, icon_name) = match index {
            0 => (t(state, Chave::QuickVolume), "vol"),
            1 => (t(state, Chave::QuickBrightness), "sun"),
            2 => (t(state, Chave::SetPerformance), "bolt"),
            3 => (t(state, Chave::Wifi), "wifi"),
            4 => (t(state, Chave::Bluetooth), "bt"),
            _ => (t(state, Chave::QuickHud), "chart"),
        };
        let icone = (row_h as f32 * 0.35) as i32;
        p.icon(icon_name, x + borda + icone / 2, ry + row_h / 2, icone, theme::accent());
        let ty = vcenter(ry, row_h, p.text_size(label, theme::F_SMALL).1);
        p.text_left(x + borda + icone + m.e(6).max(3), ty, label, theme::F_SMALL, theme::text());

        // Barra e valor em fração da largura: em 520 px fixos a barra tinha
        // 220 px; num painel estreito ela passava do painel.
        let bar_x = x + (w as f32 * 0.40) as i32;
        let bar_w = (w as f32 * 0.40) as i32;
        match index {
            0 | 1 => {
                let value = if index == 0 { state.settings.volume } else { state.settings.brightness };
                let bar_y = ry + row_h / 2 - 3;
                p.fill_round_rect(bar_x, bar_y, bar_w, 6, 3, theme::with_alpha(theme::WHITE, 30));
                p.fill_round_rect(bar_x, bar_y, (bar_w * value as i32 / 100).max(2), 6, 3, theme::accent());
                p.text_right(x + w - borda, ty, &format!("{value}%"), theme::F_TINY, theme::accent());
            }
            2 => {
                p.text_right(
                    x + w - borda,
                    ty,
                    state.settings.perf.label(state.settings.idioma),
                    theme::F_TINY,
                    theme::accent(),
                );
            }
            _ => {
                let on = match index {
                    3 => state.settings.wifi,
                    4 => state.settings.bluetooth,
                    _ => state.settings.hud,
                };
                let trilho = m.e(34).max(22);
                let knob_x = x + w - borda - trilho;
                let trilho_y = ry + row_h / 2 - m.e(8).max(5);
                p.fill_round_rect(knob_x, trilho_y, trilho, m.e(16).max(10), m.e(8).max(3), if on { theme::with_alpha(theme::accent(), 80) } else { theme::with_alpha(theme::WHITE, 30) });
                let r = m.e(7).max(4);
                let dot_x = if on { knob_x + trilho - r * 2 - m.e(2).max(1) } else { knob_x + m.e(2).max(1) };
                p.fill_circle(dot_x + r, trilho_y + m.e(8).max(5), r, if on { theme::accent() } else { theme::dim() });
            }
        }

        layout
            .hits
            .push((Rect::new(x + 8, ry, (w - 16) as u32, row_h as u32), Hit::QsRow(index)));
        ry += row_h + 6;
    }

    // Ações.
    let btn_w = (w - borda * 2 - m.e(8).max(4)) / 2;
    let by = y + h - borda - btn_h;
    let acoes = [t(state, Chave::PowerSuspend), t(state, Chave::PowerRestart)];
    for (i, label) in acoes.iter().enumerate() {
        let bx = x + 8 + i as i32 * (btn_w + 8);
        let danger = i == 1;
        p.fill_round_rect(
            bx,
            by,
            btn_w,
            btn_h,
            r_caixa,
            if danger { theme::with_alpha(theme::danger(), 40) } else { theme::panel2() },
        );
        if focused(6 + i) {
            p.stroke_round_rect(bx, by, btn_w, btn_h, r_caixa, theme::accent());
        }
        let ty = vcenter(by, btn_h, p.text_size(label, theme::F_SMALL).1);
        p.text_center(bx + btn_w / 2, ty, label, theme::F_SMALL, if danger { theme::danger() } else { theme::text() });
        layout.hits.push((
            Rect::new(bx, by, btn_w as u32, btn_h as u32),
            Hit::QsButton(6 + i as u8),
        ));
    }
}

pub(crate) fn game_detail(p: &mut Painter, state: &State, layout: &mut Layout) {
    let m = Moldura::de(p);
    let Some(game) = state.selected_game.and_then(|i| state.games.get(i)) else {
        return;
    };

    // Largura de 760 fixa dava x negativo num painel de 640: o painel nascia
    // fora da tela dos dois lados.
    let w = m.safe_w.min(m.e(760).max(320));
    let x = m.centro(w);
    let borda = m.e(24).max(10);
    let hero_h = m.e(210).max(120);
    let acoes_h = m.e(theme::TOUCH).max(30) + m.e(24).max(8);
    let h = hero_h + acoes_h;
    let y = ((m.h - h) / 2).max(m.top);
    let r_painel = m.e(theme::RADIUS_PANEL).max(4);

    p.fill_round_rect(x, y, w, h, r_painel, theme::panel());

    let accent = theme::game_accent(game.id);
    let base = theme::game_base(game.id);
    p.vgradient_round_rect(x, y, w, hero_h, r_painel, base, theme::mix(base, theme::BLACK, 0.4));

    // Capa do pacote no canto direito do hero, quando existe. O texto e as
    // estatísticas ganham a largura que sobra à esquerda dela — sem capa, o
    // desenho é o de antes (letra d'água e largura cheia).
    let capa_lado = if game.capa.is_some() {
        (hero_h - m.e(20).max(8) * 2).min(m.e(180).max(60)).max(0)
    } else {
        0
    };
    let capa_x = x + w - borda - capa_lado;
    let capa_y = y + (hero_h - capa_lado) / 2;
    let desenhou_capa = game.capa.as_deref().is_some_and(|capa| {
        capa_lado >= m.e(48).max(24) && p.imagem(capa, capa_x, capa_y, capa_lado, capa_lado)
    });

    if !desenhou_capa {
        let letter = game.title.chars().next().unwrap_or('?').to_string();
        let letter_px = ((hero_h as f32) * 0.52).max(24.0) as u16;
        p.text_right(x + w - borda, y + m.e(4).max(2), &letter, letter_px, theme::with_alpha(theme::WHITE, 18));
    }

    let largura_titulo = if desenhou_capa {
        (capa_x - m.e(12).max(6) - (x + borda)).max(80)
    } else {
        w - borda * 2
    };
    p.text_left(x + borda, y + m.e(22).max(10), &game.category.to_uppercase(), theme::F_TINY, accent);
    let titulo = truncate(&game.title, largura_titulo, &mut |s| p.text_size(s, theme::F_HERO).0);
    p.text_left(x + borda, y + m.e(42).max(20), &titulo, theme::F_HERO, theme::WHITE);

    // Estatísticas.
    let stats = [
        (t(state, Chave::DetailYear), game.year_label()),
        (t(state, Chave::DetailHours), game.play_label(state.settings.idioma)),
        (t(state, Chave::DetailLast), game.last_played.clone()),
        (
            t(state, Chave::DetailFavorite),
            if game.favorite {
                t(state, Chave::DetailYes).into()
            } else {
                "—".into()
            },
        ),
    ];
    // As estatísticas se distribuem na largura útil em vez de andarem 150 px
    // fixos: em 640×480 a quarta coluna caía fora do painel.
    let largura_stats = if desenhou_capa {
        (capa_x - m.e(12).max(6) - (x + borda)).max(120)
    } else {
        w - borda * 2
    };
    let coluna = largura_stats / stats.len() as i32;
    let stats_y = y + hero_h - m.e(90).max(46);
    for (i, (label, value)) in stats.iter().enumerate() {
        let sx = x + borda + coluna * i as i32;
        p.text_left(sx, stats_y, label, theme::F_TINY, theme::with_alpha(theme::WHITE, 140));
        let v = truncate(value, coluna - m.e(8).max(4), &mut |s| p.text_size(s, theme::F_BODY).0);
        p.text_left(sx, stats_y + m.e(16).max(8), &v, theme::F_BODY, theme::WHITE);
    }

    // Ações.
    let labels = [
        t(state, Chave::HomePlay).to_string(),
        if game.favorite {
            t(state, Chave::DetailFavoriteRemove).to_string()
        } else {
            t(state, Chave::DetailFavoriteAdd).to_string()
        },
        t(state, Chave::DetailOptions).to_string(),
        t(state, Chave::HintBack).to_string(),
    ];
    let gap = m.e(8).max(3);
    let btn_w = ((w - borda * 2 - gap * (labels.len() as i32 - 1)) / labels.len() as i32).max(40);
    let btn_h = m.e(theme::TOUCH).max(30);
    let mut bx = x + borda;
    let by = y + hero_h + m.e(12).max(4);
    for (i, label) in labels.iter().enumerate() {
        let focused = state.focus.zone == Zone::GameDetailActions && state.focus.index == i;
        let primary = i == 0;
        let r = m.e(8).max(3);
        p.fill_round_rect(bx, by, btn_w, btn_h, r, if primary { theme::accent() } else { theme::panel2() });
        if focused {
            p.stroke_round_rect(bx, by, btn_w, btn_h, r, theme::WHITE);
        }
        let color = if primary { theme::bg() } else { theme::text() };
        let ty = vcenter(by, btn_h, p.text_size(label, theme::F_SMALL).1);
        let rotulo = truncate(label, btn_w - m.e(12).max(6), &mut |s| p.text_size(s, theme::F_SMALL).0);
        p.text_center(bx + btn_w / 2, ty, &rotulo, theme::F_SMALL, color);
        layout.hits.push((
            Rect::new(bx, by, btn_w as u32, btn_h as u32),
            Hit::DetailButton(i),
        ));
        bx += btn_w + gap;
    }
}

pub(crate) fn power_popup(p: &mut Painter, state: &State, layout: &mut Layout) {
    let m = Moldura::de(p);
    // 340×340 em y=190 fixos terminavam em y=530 num painel de 480 de altura:
    // metade do menu ficava fora da tela.
    let labels = [
        t(state, Chave::PowerSuspend),
        t(state, Chave::PowerRestart),
        t(state, Chave::PowerShutdown),
        t(state, Chave::PowerCancel),
    ];
    let borda = m.e(20).max(8);
    let btn_h = m.e(theme::TOUCH).max(30);
    let gap = m.e(5).max(2);
    let icone = m.e(48).max(28);
    let header = icone + m.e(46).max(24);
    let w = m.safe_w.min(m.e(340).max(260));
    let x = m.centro(w);
    let h = header + labels.len() as i32 * (btn_h + gap) + borda;
    let y = ((m.h - h) / 2).max(m.top);
    let r_painel = m.e(theme::RADIUS_PANEL).max(4);
    let r_btn = m.e(7).max(3);
    p.fill_round_rect(x, y, w, h, r_painel, theme::panel());
    p.stroke_round_rect(x, y, w, h, r_painel, theme::line2());

    let cx = x + w / 2;
    p.fill_round_rect(cx - icone / 2, y + m.e(20).max(8), icone, icone, m.e(12).max(4), theme::with_alpha(theme::danger(), 40));
    p.icon("power", cx, y + m.e(20).max(8) + icone / 2, (icone as f32 * 0.46) as i32, theme::danger());

    p.text_center(
        cx,
        y + icone + m.e(12).max(4),
        t(state, Chave::PowerTitle),
        theme::F_BODY,
        theme::text(),
    );
    p.text_center(
        cx,
        y + icone + m.e(34).max(18),
        t(state, Chave::PowerSub),
        theme::F_TINY,
        theme::dim(),
    );

    let mut by = y + header;
    for (i, label) in labels.iter().enumerate() {
        let danger = i == 2;
        let focused = state.focus.zone == Zone::PowerActions && state.focus.index == i;
        p.fill_round_rect(
            x + borda,
            by,
            w - borda * 2,
            btn_h,
            r_btn,
            if danger { theme::with_alpha(theme::danger(), 200) } else { theme::panel2() },
        );
        if focused {
            p.stroke_round_rect(x + borda, by, w - borda * 2, btn_h, r_btn, theme::accent());
        }
        let color = if danger { theme::WHITE } else if i == 3 { theme::dim() } else { theme::text() };
        let ty = vcenter(by, btn_h, p.text_size(label, theme::F_SMALL).1);
        p.text_center(cx, ty, label, theme::F_SMALL, color);
        layout.hits.push((
            Rect::new(x + borda, by, (w - borda * 2) as u32, btn_h as u32),
            Hit::PowerButton(i),
        ));
        by += btn_h + gap;
    }
}

/// Tela de boas-vindas: a escolha do idioma na primeira abertura.
///
/// ## Por que a tela existe
///
/// O aparelho sai de fábrica em inglês, que é o padrão comercial. Quem não lê
/// inglês abriria o produto e encontraria uma interface que não entende, sem
/// caminho de volta antes de aprender onde ficam os ajustes. Perguntar uma vez,
/// antes de mostrar o resto, resolve isso com uma tela.
///
/// ## Ela aparece uma vez só
///
/// Quem decide é `State::idioma_definido`, e quem o liga é a escolha (ou o
/// arquivo `/user/.config/giochi/language` já existente). Uma tela que
/// reaparece a cada boot obrigaria quem já escolheu a escolher de novo.
///
/// ## O título muda com o foco
///
/// Título e instrução são desenhados **no idioma que está sob o cursor**, não
/// no atual (que ainda é o padrão). É o único jeito de quem chegou aqui sem
/// entender inglês confirmar que escolheu o idioma certo antes de apertar `A`:
/// ele vê a frase na própria língua enquanto anda na lista.
pub(crate) fn boas_vindas(p: &mut Painter, state: &State, layout: &mut Layout) {
    let m = Moldura::de(p);
    let idiomas = Idioma::TODOS;
    let foco = state.focus.index.min(idiomas.len() - 1);
    let idioma_foco = idiomas[foco];

    let borda = m.e(18).max(8);
    let w = m.safe_w.min(m.e(560).max(280));
    let x = m.centro(w);

    let h_titulo = p.text_size("Ay", theme::F_HERO).1;
    let h_corpo = p.text_size("Ay", theme::F_SMALL).1;
    let h_tiny = p.text_size("Ay", theme::F_TINY).1;
    let gap = m.e(8).max(4);

    let cabecalho = borda + h_titulo + gap + h_corpo * 2 + gap;
    let rodape = borda + h_tiny;
    // Dez linhas têm de caber na altura que sobra. O piso de 22 px mantém a
    // linha tocável; se não couber, o painel rola para fora — e aí a escolha
    // ainda funciona pelo d-pad, que não depende de geometria.
    let disponivel = (m.main_h - cabecalho - rodape).max(1);
    let linha_h = (disponivel / idiomas.len() as i32).clamp(22, 38);
    let h = (cabecalho + linha_h * idiomas.len() as i32 + rodape).min(m.main_h);
    let y = (m.top + (m.main_h - h) / 2).max(m.top);

    let r_painel = m.e(theme::RADIUS_PANEL).max(4);
    p.fill_round_rect(x, y, w, h, r_painel, theme::panel());
    p.stroke_round_rect(x, y, w, h, r_painel, theme::line2());

    let cx = x + w / 2;
    let ty = y + borda;
    p.text_center(
        cx,
        ty,
        idioma::texto(idioma_foco, Chave::WelcomeTitle),
        theme::F_HERO,
        theme::accent(),
    );

    // A instrução ocupa até duas linhas: em 640×480 ela não cabe numa só em
    // nenhum dos dez idiomas.
    let lede = idioma::texto(idioma_foco, Chave::WelcomeLede);
    let (l1, l2) = split_title(lede, w - borda * 2, &mut |s| p.text_size(s, theme::F_SMALL).0);
    let ly = ty + h_titulo + gap;
    p.text_center(cx, ly, &l1, theme::F_SMALL, theme::dim());
    if !l2.is_empty() {
        p.text_center(cx, ly + h_corpo, &l2, theme::F_SMALL, theme::dim());
    }

    let mut ry = y + cabecalho;
    let r_linha = m.e(8).max(3);
    for (i, idioma) in idiomas.iter().enumerate() {
        let focado = i == foco;
        let largura = w - borda * 2;
        p.fill_round_rect(
            x + borda,
            ry,
            largura,
            linha_h,
            r_linha,
            if focado {
                theme::with_alpha(theme::accent(), 40)
            } else {
                theme::with_alpha(theme::BLACK, 70)
            },
        );
        if focado {
            p.stroke_round_rect(x + borda, ry, largura, linha_h, r_linha, theme::accent());
        }

        let cor = if focado { theme::text() } else { theme::dim() };
        let ny = vcenter(ry, linha_h, p.text_size(idioma.nome_proprio(), theme::F_SMALL).1);
        p.text_left(x + borda + gap, ny, idioma.nome_proprio(), theme::F_SMALL, cor);

        // O nome em inglês fica à direita e em tom apagado. Ele não é enfeite:
        // se a fonte do aparelho não tiver os glifos daquele idioma (chinês,
        // devanágari, bengali — ver `docs/idiomas.md`), a linha esquerda sai
        // vazia, e sem esta segunda coluna a lista teria dez linhas anônimas.
        let ny_ingles = vcenter(ry, linha_h, p.text_size(idioma.nome(), theme::F_TINY).1);
        p.text_right(
            x + w - borda - gap,
            ny_ingles,
            idioma.nome(),
            theme::F_TINY,
            theme::faint(),
        );

        layout.hits.push((
            Rect::new(x + borda, ry, largura as u32, linha_h as u32),
            Hit::Idioma(i),
        ));
        ry += linha_h;
    }

    // Rodapé: o inglês já está escolhido e `A` confirma o que está em foco.
    let nota = format!(
        "{}: {}",
        idioma::texto(idioma_foco, Chave::WelcomeConfirm),
        idioma_foco.nome_proprio()
    );
    p.text_center(
        cx,
        y + h - rodape + m.e(2).max(1),
        &nota,
        theme::F_TINY,
        theme::faint(),
    );
}

/// Aviso de que a troca do driver de vídeo exige reiniciar o console.
///
/// O driver é gravado em `/user/.config/giochi/video_driver` no momento da
/// troca; como o driver de GPU só é carregado no boot, a sessão atual não
/// muda de driver. O popup informa isso e fecha com `A`/`B`.
pub(crate) fn aviso_reinicio(p: &mut Painter, state: &State, layout: &mut Layout) {
    let m = Moldura::de(p);
    let borda = m.e(24).max(10);
    let w = m.safe_w.min(m.e(620).max(280));
    let x = m.centro(w);
    let h_tit = p.text_size("Ay", theme::F_BODY).1;
    let h_corpo = p.text_size("Ay", theme::F_SMALL).1;
    let gap = m.e(10).max(4);
    let btn_h = m.e(theme::TOUCH).max(30);
    let r_painel = m.e(theme::RADIUS_PANEL).max(4);
    let r_btn = m.e(8).max(3);

    let driver = state.settings.driver_video.label(state.settings.idioma);
    let corpo = idioma::texto_com(state.settings.idioma, Chave::RestartBody, driver);
    let mut linhas = Vec::new();
    quebrar_linhas(&corpo, (w - borda * 2).max(60), &mut |s| p.text_size(s, theme::F_SMALL).0, &mut linhas);
    let h = borda + h_tit + gap + linhas.len() as i32 * h_corpo
        + gap * 2
        + btn_h
        + borda;
    let y = ((m.h - h) / 2).max(m.top);

    p.fill_round_rect(x, y, w, h, r_painel, theme::panel());
    p.stroke_round_rect(x, y, w, h, r_painel, theme::accent());

    let cx = x + w / 2;
    p.text_center(cx, y + borda, t(state, Chave::RestartTitle), theme::F_BODY, theme::accent());
    let mut ly = y + borda + h_tit + gap;
    for linha in &linhas {
        p.text_center(cx, ly, linha, theme::F_SMALL, theme::text());
        ly += h_corpo;
    }

    let btn_w = (w - borda * 2).min(m.e(260).max(120));
    let bx = x + (w - btn_w) / 2;
    let by = y + h - borda - btn_h;
    p.fill_round_rect(bx, by, btn_w, btn_h, r_btn, theme::accent());
    let ty = vcenter(by, btn_h, p.text_size(t(state, Chave::RestartOk), theme::F_SMALL).1);
    p.text_center(cx, ty, t(state, Chave::RestartOk), theme::F_SMALL, theme::bg());
    layout.hits.push((
        Rect::new(bx, by, btn_w as u32, btn_h as u32),
        Hit::AvisoOk,
    ));
}

/// Confirmação da atualização do sistema (OTA).
///
/// O `--instalar` grava a imagem no cartão e reinicia o aparelho — então a
/// confirmação mostra o que vai acontecer (incluindo que `/user` é preservado)
/// antes de o botão `A` chamar o aplicador. Enquanto o aplicador roda, o botão
/// mostra "instalando…" e o `B` não cancela (`go_back` ignora).
pub(crate) fn atualizacao_confirma(p: &mut Painter, state: &State, layout: &mut Layout) {
    let m = Moldura::de(p);
    let borda = m.e(24).max(10);
    let w = m.safe_w.min(m.e(620).max(280));
    let x = m.centro(w);
    let h_tit = p.text_size("Ay", theme::F_BODY).1;
    let h_corpo = p.text_size("Ay", theme::F_SMALL).1;
    let gap = m.e(10).max(4);
    let btn_h = m.e(theme::TOUCH).max(30);
    let r_painel = m.e(theme::RADIUS_PANEL).max(4);
    let r_btn = m.e(8).max(3);

    let idioma = state.settings.idioma;
    let versao = if state.atualizacao.versao.is_empty() {
        "?"
    } else {
        state.atualizacao.versao.as_str()
    };
    let titulo = idioma::texto_com(idioma, Chave::UpdateTitle, versao);
    let corpo = t(state, Chave::UpdateBody);
    let mut linhas = Vec::new();
    quebrar_linhas(
        corpo,
        (w - borda * 2).max(60),
        &mut |s| p.text_size(s, theme::F_SMALL).0,
        &mut linhas,
    );
    let h = borda + h_tit + gap + linhas.len() as i32 * h_corpo + gap * 2 + btn_h + borda;
    let y = ((m.h - h) / 2).max(m.top);

    p.fill_round_rect(x, y, w, h, r_painel, theme::panel());
    p.stroke_round_rect(x, y, w, h, r_painel, theme::accent());

    let cx = x + w / 2;
    p.text_center(cx, y + borda, &titulo, theme::F_BODY, theme::accent());
    let mut ly = y + borda + h_tit + gap;
    for linha in &linhas {
        p.text_center(cx, ly, linha, theme::F_SMALL, theme::text());
        ly += h_corpo;
    }

    let aplicando = state.atualizacao.fase
        == Some(giochi_launcher_core::state::FaseAtualizacao::Aplicando);
    let rotulo = if aplicando {
        t(state, Chave::UpdateApplying)
    } else {
        t(state, Chave::UpdateConfirm)
    };
    let btn_w = (w - borda * 2).min(m.e(260).max(120));
    let bx = x + (w - btn_w) / 2;
    let by = y + h - borda - btn_h;
    p.fill_round_rect(
        bx,
        by,
        btn_w,
        btn_h,
        r_btn,
        if aplicando { theme::line2() } else { theme::accent() },
    );
    let ty = vcenter(by, btn_h, p.text_size(rotulo, theme::F_SMALL).1);
    p.text_center(
        cx,
        ty,
        rotulo,
        theme::F_SMALL,
        if aplicando { theme::text() } else { theme::bg() },
    );
    if !aplicando {
        layout.hits.push((
            Rect::new(bx, by, btn_w as u32, btn_h as u32),
            Hit::AvisoOk,
        ));
    }
}

/// Quebra texto em linhas por largura, palavra a palavra.
fn quebrar_linhas(
    texto: &str,
    max_w: i32,
    measure: &mut impl FnMut(&str) -> i32,
    destino: &mut Vec<String>,
) {
    let mut linha = String::new();
    for palavra in texto.split_whitespace() {
        let candidata = if linha.is_empty() {
            palavra.to_string()
        } else {
            format!("{linha} {palavra}")
        };
        if measure(&candidata) <= max_w || linha.is_empty() {
            linha = candidata;
        } else {
            destino.push(std::mem::take(&mut linha));
            linha = palavra.to_string();
        }
    }
    if !linha.is_empty() {
        destino.push(linha);
    }
}

pub(crate) fn search(p: &mut Painter, state: &State, layout: &mut Layout) {
    let m = Moldura::de(p);
    // 900×520 em y=110 fixos: num painel 640×480 o painel nascia em x=-130 e
    // terminava em y=630. Agora a caixa cabe, e as teclas se dividem na largura
    // que sobra em vez de manterem 52 px cada.
    let borda = m.e(16).max(6);
    let linha_y = m.e(48).max(26);
    let gap = m.e(5).max(2);
    let cols_res = if m.compacto { 0 } else { 1 };
    let key_w_base = m.e(52).max(26);
    let min_w_teclado = KEYBOARD_COLS as i32 * key_w_base + (KEYBOARD_COLS as i32 - 1) * gap + borda * 2;
    let w = m.safe_w.min(m.e(900).max(min_w_teclado));
    // Com resultados ao lado, a área do teclado fica com ~60% da largura.
    let faixa_teclado = if cols_res == 1 { (w as f32 * 0.62) as i32 } else { w - borda * 2 };
    let key_w = ((faixa_teclado - gap * (KEYBOARD_COLS as i32 - 1)) / KEYBOARD_COLS as i32).max(16);
    let key_h = m.e(theme::TOUCH).max(26);
    let h_teclado = linha_y + KEYBOARD.len() as i32 * (key_h + gap) + borda;
    let h = m.main_h.min(m.e(520).max(h_teclado));
    let x = m.centro(w);
    let y = m.top + (m.main_h - h) / 2;
    let r_painel = m.e(theme::RADIUS_PANEL).max(4);
    p.fill_round_rect(x, y, w, h, r_painel, theme::panel());
    p.stroke_round_rect(x, y, w, h, r_painel, theme::line2());

    p.icon("search", x + borda + m.e(10).max(4), y + m.e(30).max(14), m.e(18).max(10), theme::accent());
    let query = if state.search_query.is_empty() {
        t(state, Chave::SearchPlaceholder).to_string()
    } else {
        state.search_query.clone()
    };
    let qcolor = if state.search_query.is_empty() { theme::faint() } else { theme::text() };
    p.text_left(x + borda + m.e(28).max(12), y + m.e(22).max(10), &query, theme::F_BODY, qcolor);
    p.fill_rect(x, y + linha_y, w, 1, theme::line());

    // Teclado.
    let kb_x = x + borda;
    let kb_y = y + linha_y + m.e(12).max(4);
    let r_tecla = m.e(7).max(3);

    // `enumerate` em vez de indexar pelo laço: a posição na grade **é** a
    // posição do caractere, e ler `KEYBOARD[row][col]` deixava as duas
    // dependentes de `row`/`col` continuarem sincronizados à mão.
    for (row, linha) in KEYBOARD.iter().enumerate() {
        for (col, &ch) in linha.iter().enumerate() {
            let index = row * KEYBOARD_COLS + col;
            let kx = kb_x + col as i32 * (key_w + gap);
            let ky = kb_y + row as i32 * (key_h + gap);
            let focused = state.focus.zone == Zone::SearchKeyboard && state.focus.index == index;

            p.fill_round_rect(kx, ky, key_w, key_h, r_tecla, theme::panel2());
            p.stroke_round_rect(kx, ky, key_w, key_h, r_tecla, if focused { theme::accent() } else { theme::line() });


            let label = rotulo_da_tecla(state, ch);
            let color = if focused { theme::accent() } else { theme::text() };
            let ty = vcenter(ky, key_h, p.text_size(&label, theme::F_SMALL).1);
            p.text_center(kx + key_w / 2, ty, &label, theme::F_SMALL, color);

            layout.hits.push((
                Rect::new(kx, ky, key_w as u32, key_h as u32),
                Hit::Key(index),
            ));
        }
    }

    // Resultados.
    //
    // Com resultados ao lado (painel largo) a coluna fica à direita do teclado.
    // Num painel estreito não sobra largura para isso: em 640×480 o teclado
    // ocupa a caixa inteira e a coluna era espremida em 60 px na borda, por
    // cima das teclas. Ali os resultados vão **abaixo** do teclado.
    let results = state.search_results();
    let abaixo = m.compacto;
    let (res_x, res_w, res_topo) = if abaixo {
        (
            x + borda,
            w - borda * 2,
            kb_y + KEYBOARD.len() as i32 * (key_h + gap) + m.e(8).max(4),
        )
    } else {
        let rx = kb_x + KEYBOARD_COLS as i32 * (key_w + gap) + m.e(14).max(6);
        (rx, (x + w - borda - rx).max(60), kb_y)
    };
    let titulo_res = tv(state, Chave::SearchResults, &results.len().to_string());
    p.text_left(res_x, res_topo, &titulo_res, theme::F_TINY, theme::dim());

    let mut ry = res_topo + m.e(20).max(10);
    let clip_top = ry;
    let clip_h = (y + h - borda - ry).max(20);
    p.push_clip(Clip { x: res_x, y: clip_top, w: res_w, h: clip_h });

    if results.is_empty() {
        p.text_center(
            res_x + res_w / 2,
            ry + 30,
            t(state, Chave::SearchEmpty),
            theme::F_SMALL,
            theme::faint(),
        );
    } else {
        for (i, game_index) in results.iter().enumerate() {
            let game = &state.games[*game_index];
            let row_h = theme::TOUCH;
            let focused = state.focus.zone == Zone::SearchResults && state.focus.index == i;

            p.fill_round_rect(res_x, ry, res_w, row_h - 4, 7, theme::panel2());
            p.stroke_round_rect(res_x, ry, res_w, row_h - 4, 7, if focused { theme::accent() } else { theme::line() });

            let accent = theme::game_accent(game.id);
            p.fill_round_rect(res_x + 8, ry + 8, 28, 28, 5, accent);

            let title = truncate(&game.title, res_w - 60, &mut |s| p.text_size(s, theme::F_SMALL).0);
            let ty = vcenter(ry, row_h - 4, p.text_size(&title, theme::F_SMALL).1);
            p.text_left(res_x + 44, ty, &title, theme::F_SMALL, theme::text());

            layout.hits.push((
                Rect::new(res_x, ry, res_w as u32, (row_h - 4) as u32),
                Hit::Result(i),
            ));
            ry += row_h;
        }
    }

    p.pop_clip();
}
