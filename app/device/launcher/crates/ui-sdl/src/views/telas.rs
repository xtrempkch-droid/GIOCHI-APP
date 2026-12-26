//! As quatro telas de primeiro nível.
//!
//! `linhas_da_categoria` é a que já divergiu de `settings_rows` do núcleo: as
//! duas descrevem a mesma lista e o carrossel ficou dessincronizado. Há teste
//! reprovando se voltarem a divergir.

use super::*;

// ════════════════════════════════════════════════════════════
// HOME — carrossel
// ════════════════════════════════════════════════════════════
/// A Home no modo de **cartões** — o desenho de sempre.
///
/// O modo 3D é `views::carrossel3d::home`; quem escolhe é `views::home`, e a
/// escolha vem de `state.settings.carrossel`. As duas telas compartilham
/// `pontos_e_legenda`, para a contagem e o destaque não divergirem.
pub fn home_cartoes(p: &mut Painter, state: &State, layout: &mut Layout) {
    let m = Moldura::de(p);
    let home = state.home_games();
    let n = home.len();
    if n == 0 {
        // Duas linhas em vez de uma: "Catálogo vazio" descreve o sintoma, e
        // quem está com o aparelho na mão precisa saber a causa. Aconteceu
        // numa imagem nova, sem `index.json`, e a tela não dizia o que fazer.
        let cx = m.safe_x + m.safe_w / 2;
        let cy = m.top + m.main_h / 2;
        p.text_center(
            cx,
            cy - m.e(10),
            t(state, Chave::HomeEmptyTitle),
            theme::F_SMALL,
            theme::text(),
        );
        p.text_center(
            cx,
            cy + m.e(10),
            t(state, Chave::HomeEmptyHint),
            theme::F_TINY,
            theme::faint(),
        );
        return;
    }

    // ── o cartão se dimensiona pela área útil ──
    //
    // A versão anterior usava 520×320 fixos e escalava pela densidade. Num
    // painel 640×480 isso dava 260×160: o texto continuava com 26 px para um
    // cartão pela metade, e "meta" e o botão "Jogar" caíam no mesmo y — um
    // desenhado por cima do outro. Aqui o cartão é o maior que cabe mantendo a
    // proporção, e o conteúdo é empilhado de baixo para cima a partir das
    // métricas reais do texto, então não existe posição fixa para sobrepor.
    const ASPECTO: f32 = 520.0 / 320.0;
    let dock_h = m.e(64);
    let area_h = (m.main_h - dock_h).max(120);

    let mut card_w = if m.compacto {
        m.safe_w
    } else {
        m.safe_w.min(m.e(520))
    };
    let mut card_h = (card_w as f32 / ASPECTO).round() as i32;
    if card_h > area_h {
        card_h = area_h;
        card_w = (card_h as f32 * ASPECTO).round() as i32;
    }

    let y = m.top + area_h / 2 - card_h / 2;
    let x = m.safe_x + (m.safe_w - card_w) / 2;
    let radius = m.e(theme::RADIUS_CARD).max(4);

    // Vizinhos só quando sobra tela. Em 640×480 o cartão já ocupa a largura
    // útil; desenhar os laterais colocaria um por cima do outro.
    if !m.compacto && n > 1 {
        // Espaçamento derivado da largura do cartão: 0,81 é a distância em que
        // os cartões laterais encostam no central sem invadi-lo.
        let spacing = (card_w as f32 * 0.81).round() as i32;
        let cx = m.safe_x + m.safe_w / 2;
        // Com dois jogos, desenhar os dois vizinhos repetiria o mesmo cartão
        // dos lados. Só desenha um vizinho quando a lista tem dois itens.
        let offset_lados: &[i32] = if n == 2 { &[1] } else { &[-1, 1] };
        for offset in offset_lados {
            let pos = ((state.carousel as i32 + offset).rem_euclid(n as i32)) as usize;
            let idx = home[pos];
            let game = &state.games[idx];
            let w = (card_w as f32 * 0.62) as i32;
            let h = (card_h as f32 * 0.62) as i32;
            let bx = cx + offset * spacing - w / 2;
            let by = m.top + area_h / 2 - h / 2;
            let base = theme::game_base(game.id);
            let r = (radius as f32 * 0.62) as i32;
            p.vgradient_round_rect(bx, by, w, h, r, base, theme::mix(base, theme::BLACK, 0.35));
            if let Some(capa) = game.capa.as_deref() {
                let margem = m.e(12).max(6);
                let lado = (h - margem * 2).min(w - margem * 2).max(8);
                let _ = p.imagem(
                    capa,
                    bx + (w - lado) / 2,
                    by + (h - lado) / 2,
                    lado,
                    lado,
                );
            }
            p.fill_round_rect(bx, by, w, h, r, theme::with_alpha(theme::BLACK, 140));
        }
    }

    let game = &state.games[home[state.carousel.min(n - 1)]];
    let accent = theme::game_accent(game.id);
    let base = theme::game_base(game.id);

    // Halo: anel grosso antes do cartão, espessura pela densidade.
    let halo = m.e(2).max(1);
    p.stroke_round_rect(
        x - halo,
        y - halo,
        card_w + halo * 2,
        card_h + halo * 2,
        radius + halo,
        accent,
    );
    p.vgradient_round_rect(x, y, card_w, card_h, radius, base, theme::mix(base, theme::BLACK, 0.35));

    // Capa do pacote (`capa.png`) no lado direito do cartão. É quadrada; o
    // texto continua à esquerda, com a largura que sobra — sem capa, o cartão
    // mantém exatamente o desenho gerado de antes (letra ao fundo e texto
    // ocupando a largura toda).
    let pad = ((card_h as f32 * 0.07).round() as i32).max(m.pad);
    let capa = game.capa.as_deref();
    let gap_capa = m.e(16).max(8);
    let capa_lado = if capa.is_some() {
        (card_h - gap_capa * 2)
            .min((card_w as f32 * 0.52) as i32)
            .max(0)
    } else {
        0
    };
    let capa_x = x + card_w - gap_capa - capa_lado;
    let capa_y = y + (card_h - capa_lado) / 2;
    let desenhou_capa = capa.is_some_and(|c| p.imagem(c, capa_x, capa_y, capa_lado, capa_lado));

    if !desenhou_capa {
        // Letra grande ao fundo, proporcional ao cartão (não em px de projeto).
        let letter = game.title.chars().next().unwrap_or('?').to_string();
        let letter_px = ((card_h as f32) * 0.375).max(24.0) as u16;
        p.text_right(
            x + card_w - m.pad,
            y + m.pad / 2,
            &letter,
            letter_px,
            theme::with_alpha(theme::WHITE, 16),
        );
    }

    // ── pilha derivada das métricas do texto ──
    //
    // Ancorar tudo no fundo deixava o cartão com um vazio grande em cima: a
    // altura do cartão muda com o painel, a altura do texto não. O bloco
    // (categoria, título, meta) fica centrado entre o topo do cartão e o botão,
    // então o vazio se divide em cima e embaixo em vez de se acumular.
    let f_cat = theme::F_TINY;
    let f_tit = theme::F_TITLE;
    let f_meta = theme::F_SMALL;
    let h_cat = p.text_size("Ay", f_cat).1;
    let h_tit = p.text_size("Ay", f_tit).1;
    let h_meta = p.text_size("Ay", f_meta).1;
    let gap = (h_meta / 2).max(3);

    let btn_h = theme::TOUCH.min((card_h / 5).max(26));
    let jogar = t(state, Chave::HomePlay);
    let avail = if capa.is_some() {
        (capa_x - gap_capa - (x + pad)).max(m.e(60))
    } else {
        card_w - pad * 2
    };
    let btn_w = (p.text_size(jogar, f_meta).0 + 46).min(avail);
    let by = y + card_h - pad - btn_h;

    let (mut tit_a, mut tit_b) = split_title(&game.title, avail, &mut |s| p.text_size(s, f_tit).0);
    if capa.is_some() {
        tit_a = truncate(&tit_a, avail, &mut |s| p.text_size(s, f_tit).0);
        if !tit_b.is_empty() {
            tit_b = truncate(&tit_b, avail, &mut |s| p.text_size(s, f_tit).0);
        }
    }
    let linhas = if tit_b.is_empty() { 1 } else { 2 };

    // A categoria é o elemento mais dispensável: sai antes de qualquer
    // sobreposição, porque some uma informação secundária em vez de virar bug.
    let mut com_categoria = true;
    let mut bloco_h = h_cat + gap + linhas * h_tit + gap + h_meta;
    let area_top = y + pad;
    let area_bot = by - gap;
    if bloco_h > area_bot - area_top {
        com_categoria = false;
        bloco_h -= h_cat + gap;
    }
    let bloco_y = area_top + ((area_bot - area_top - bloco_h) / 2).max(0);

    let cat_y = bloco_y;
    let tit_y = if com_categoria { cat_y + h_cat + gap } else { bloco_y };
    let meta_y = tit_y + linhas * h_tit + gap;

    if com_categoria {
        let cat = game.category.to_uppercase();
        p.text_left(x + pad, cat_y, &cat, f_cat, accent);
    }

    p.text_left(x + pad, tit_y, &tit_a, f_tit, theme::WHITE);
    if !tit_b.is_empty() {
        p.text_left(x + pad, tit_y + h_tit, &tit_b, f_tit, theme::WHITE);
    }

    let meta = format!(
        "{} • {}",
        game.year_label(),
        game.play_label(state.settings.idioma)
    );
    let meta = truncate(&meta, avail, &mut |s| p.text_size(s, f_meta).0);
    p.text_left(x + pad, meta_y, &meta, f_meta, theme::with_alpha(theme::WHITE, 170));

    let bx = x + pad;
    p.fill_round_rect(bx, by, btn_w, btn_h, m.e(8).max(3), theme::with_alpha(theme::WHITE, 40));
    p.stroke_round_rect(bx, by, btn_w, btn_h, m.e(8).max(3), theme::with_alpha(theme::WHITE, 80));
    let icone = (h_meta as f32 * 1.1).round() as i32;
    p.icon("play", bx + m.e(20).max(10), by + btn_h / 2, icone, theme::WHITE);
    let ty = vcenter(by, btn_h, h_meta);
    p.text_left(bx + m.e(34).max(22), ty, jogar, f_meta, theme::WHITE);

    layout
        .hits
        .push((Rect::new(x, y, card_w as u32, card_h as u32), Hit::Carousel(state.carousel.min(n - 1))));

    let dot_y = m.top + area_h + dock_h / 2 - m.e(14).max(6);
    pontos_e_legenda(p, state, &m, dot_y, h_meta);
}

/// Pontos de posição e a legenda do item em foco.
///
/// Extraído para os dois modos da Home usarem a **mesma** contagem e o mesmo
/// destaque. Duas cópias desta laçada é como o carrossel do foco e o da tela
/// ficaram dessincronizados antes (§6.9 do `AGENTS.md`).
///
/// `dot_y` vem de quem chama porque os dois modos têm geometrias diferentes: no
/// de cartões a faixa de pontos fica no espaço reservado abaixo do cartão; no
/// 3D ela ancora no rodapé, porque o título ocupa o lugar onde ela ficava.
pub fn pontos_e_legenda(p: &mut Painter, state: &State, m: &Moldura, dot_y: i32, h_meta: i32) {
    let home = state.home_games();
    let n = home.len();
    if n == 0 {
        return;
    }
    let dot_gap = m.e(11).max(6);
    let ativo = m.e(18).max(10);
    let total = (n as i32 - 1) * dot_gap + ativo;
    let mut dx = m.safe_x + m.safe_w / 2 - total / 2;
    for i in 0..n {
        if i == state.carousel {
            p.fill_round_rect(dx, dot_y, ativo, m.e(6).max(3), m.e(3).max(1), theme::accent());
            dx += ativo + dot_gap - ativo;
        } else {
            let r = m.e(3).max(2);
            p.fill_circle(dx + r, dot_y + m.e(3).max(1), r, theme::with_alpha(theme::WHITE, 40));
            dx += dot_gap;
        }
    }

    // A legenda só entra se o rodapé não for atropelada por ela.
    let legenda_y = dot_y + m.e(14).max(8);
    if legenda_y + h_meta <= m.foot_y - m.e(4).max(2) {
        let game = &state.games[home[state.carousel.min(n - 1)]];
        let line = format!("{} • {} • {}", game.title, game.category, game.year_label());
        let line = truncate(&line, m.safe_w, &mut |s| p.text_size(s, theme::F_SMALL).0);
        p.text_center(m.safe_x + m.safe_w / 2, legenda_y, &line, theme::F_SMALL, theme::dim());
    }
}

// ════════════════════════════════════════════════════════════
// BIBLIOTECA
// ════════════════════════════════════════════════════════════
pub fn library(p: &mut Painter, state: &State, layout: &mut Layout) {
    let m = Moldura::de(p);
    let games = state.filtered_games();
    let focused_index = if state.focus.zone == Zone::LibraryGrid {
        Some(state.focus.index)
    } else {
        None
    };

    // Cabeçalho com filtros.
    p.text_left(
        m.safe_x + 4,
        m.top + 12,
        t(state, Chave::LibraryTitle),
        theme::F_TINY,
        theme::dim(),
    );

    let mut fx = m.safe_x + m.safe_w - 4;
    for filter in Filter::ALL.iter().rev() {
        let label = filter.label(state.settings.idioma);
        let w = p.text_size(label, theme::F_TINY).0 + 24;
        fx -= w;
        let active = state.library_filter == *filter;
        let focused = state.focus.zone == Zone::LibraryFilters
            && Filter::ALL.iter().position(|f| f == filter) == Some(state.focus.index);

        if active {
            p.fill_round_rect(fx, m.top + 6, w, 30, 15, theme::card());
            p.stroke_round_rect(fx, m.top + 6, w, 30, 15, theme::line2());
        }
        if focused {
            p.stroke_round_rect(fx, m.top + 6, w, 30, 15, theme::accent());
        }
        let color = if active { theme::text() } else { theme::dim() };
        let ty = vcenter(m.top + 6, 30, p.text_size(label, theme::F_TINY).1);
        p.text_center(fx + w / 2, ty, label, theme::F_TINY, color);
        layout
            .hits
            .push((Rect::new(fx, m.top + 6, w as u32, 30), Hit::Filter(*filter)));

        fx -= 5;
    }

    let grid_top = m.top + m.e(48).max(34);
    let grid_h = (m.main_h - (grid_top - m.top) - m.e(24).max(14)).max(40);
    let gap = m.e(9).max(4);
    // O arranjo sai da capacidade da página, não do número de itens visíveis:
    // a grade não pode mudar de forma quando o usuário vira a página.
    let alvo = games.len().clamp(1, LIB_PAGE);
    let grade = giochi_launcher_core::grade_de(alvo, m.safe_w - m.pad * 2, grid_h, gap);
    layout.grade_biblioteca = Some(grade);
    let (cols, rows) = grade_para(alvo, m.safe_w - m.pad * 2, grid_h, gap);
    let por_pagina = grade.por_pagina();
    let page = focused_index.map(|i| i / por_pagina).unwrap_or(0);
    let pages = games.len().div_ceil(por_pagina).max(1);
    let cell_w = (m.safe_w - m.pad * 2 - gap * (cols - 1)) / cols;
    let cell_h = (grid_h - gap * (rows - 1)) / rows;

    if games.is_empty() {
        p.text_center(
            m.safe_x + m.safe_w / 2,
            grid_top + grid_h / 2,
            t(state, Chave::LibraryEmpty),
            theme::F_SMALL,
            theme::faint(),
        );
        return;
    }

    let start = page * por_pagina;
    let r_tile = m.e(theme::RADIUS_TILE).max(3);
    // Métricas do texto, para o rodapé da célula não depender de 32/16 fixos:
    // numa célula de 110 px de altura esses deslocamentos caem um sobre o outro.
    let h_body = p.text_size("Ay", theme::F_BODY).1;
    let h_tiny = p.text_size("Ay", theme::F_TINY).1;
    let interno = m.e(10).max(5);

    for slot in 0..por_pagina {
        let Some(game_index) = games.get(start + slot).copied() else {
            break;
        };
        let game = &state.games[game_index];
        let row = slot as i32 / cols;
        let col = slot as i32 % cols;
        let x = m.safe_x + m.pad + col * (cell_w + gap);
        let y = grid_top + row * (cell_h + gap);

        let accent = theme::game_accent(game.id);
        let base = theme::game_base(game.id);
        p.vgradient_round_rect(x, y, cell_w, cell_h, r_tile, base, theme::mix(base, theme::BLACK, 0.4));

        let focused = focused_index == Some(start + slot);
        if focused {
            p.stroke_round_rect(x, y, cell_w, cell_h, r_tile, accent);
        }

        if game.favorite {
            p.icon("star", x + cell_w - m.e(16).max(10), y + m.e(16).max(8), m.e(12).max(8), theme::warn());
        }

        // Capa do pacote à esquerda, texto à direita. O quadrado é limitado a
        // 55 % da largura para nunca comer a coluna de texto nem em 640×480; a
        // célula é mais larga que alta, então a arte cabe inteira sem corte.
        let capa_lado = (cell_h - interno * 2)
            .min((cell_w as f32 * 0.55) as i32)
            .max(0);
        let desenhou_capa = game.capa.as_deref().is_some_and(|capa| {
            capa_lado >= m.e(40).max(24)
                && p.imagem(
                    capa,
                    x + interno,
                    y + (cell_h - capa_lado) / 2,
                    capa_lado,
                    capa_lado,
                )
        });

        if desenhou_capa {
            let tx = x + interno + capa_lado + m.e(10).max(5);
            let tw = (x + cell_w - interno - tx).max(20);
            let cat = game.category.to_uppercase();
            let cat = truncate(&cat, tw, &mut |s| p.text_size(s, theme::F_TINY).0);
            let cat_y = y + interno;
            p.text_left(tx, cat_y, &cat, theme::F_TINY, accent);
            let title_y = cat_y + h_tiny + m.e(4).max(2);
            let title = truncate(&game.title, tw, &mut |s| p.text_size(s, theme::F_BODY).0);
            p.text_left(tx, title_y, &title, theme::F_BODY, theme::WHITE);
            p.text_left(
                tx,
                title_y + h_body + m.e(2).max(1),
                &game.year_label(),
                theme::F_TINY,
                theme::with_alpha(theme::WHITE, 140),
            );
        } else {
            // Etiqueta de categoria.
            let cat = game.category.to_uppercase();
            let cw = p.text_size(&cat, theme::F_TINY).0 + m.e(12).max(8);
            let chip_h = h_tiny + m.e(6).max(3);
            p.fill_round_rect(
                x + interno,
                y + interno,
                cw,
                chip_h,
                m.e(3).max(1),
                theme::with_alpha(theme::BLACK, 120),
            );
            p.text_left(x + interno + m.e(6).max(3), y + interno + m.e(2).max(1), &cat, theme::F_TINY, accent);

            // Título e ano, ancorados no rodapé da célula.
            let year_y = y + cell_h - interno - h_tiny;
            let title_y = year_y - m.e(2).max(1) - h_body;
            if title_y > y + interno + chip_h + 2 {
                let title = truncate(&game.title, cell_w - interno * 2, &mut |s| p.text_size(s, theme::F_BODY).0);
                p.text_left(x + interno, title_y, &title, theme::F_BODY, theme::WHITE);
                p.text_left(
                    x + interno,
                    year_y,
                    &game.year_label(),
                    theme::F_TINY,
                    theme::with_alpha(theme::WHITE, 140),
                );
            }
        }

        layout
            .hits
            .push((Rect::new(x, y, cell_w as u32, cell_h as u32), Hit::Game(start + slot)));
    }

    let pager = format!("{} jogo(s) • página {}/{}", games.len(), page + 1, pages);
    p.text_center(m.safe_x + m.safe_w / 2, m.foot_y - 20, &pager, theme::F_TINY, theme::dim());
}

// ════════════════════════════════════════════════════════════
// APPS
// ════════════════════════════════════════════════════════════
pub fn apps(p: &mut Painter, state: &State, layout: &mut Layout) {
    let m = Moldura::de(p);

    if state.apps.is_empty() {
        // Antes a lista de apps era escrita no código (`demo_apps()`), então
        // esta tela era inalcançável. Com a detecção ela é o caso normal de um
        // aparelho recém-gravado — e dizer *onde* o launcher procurou é o que
        // transforma "não tem nada" em diagnóstico.
        layout.grade_apps = None;
        let cx = m.safe_x + m.safe_w / 2;
        let cy = m.top + m.main_h / 2;
        p.text_center(
            cx,
            cy - m.e(10),
            t(state, Chave::AppsEmptyTitle),
            theme::F_SMALL,
            theme::text(),
        );
        p.text_center(
            cx,
            cy + m.e(10),
            t(state, Chave::AppsEmptyHint),
            theme::F_TINY,
            theme::faint(),
        );
        return;
    }

    let gap = m.e(9).max(4);
    // Mesma conta do desenho, publicada para a navegação — ver `Layout`.
    let itens_apps = state.apps.len().max(1);
    layout.grade_apps = Some(giochi_launcher_core::grade_de(
        itens_apps,
        m.safe_w - m.pad * 2,
        m.main_h - m.pad * 2,
        gap,
    ));
    let (cols, rows) = grade_para(itens_apps, m.safe_w - m.pad * 2, m.main_h - m.pad * 2, gap);
    // Teto do ladrilho.
    //
    // A lista era fixa em oito (`demo_apps()`), então a grade nunca tinha menos
    // de oito itens e o ladrilho nunca foi esticado. Com a detecção, um aparelho
    // com **um** app produziria um único quadrado do tamanho da tela — que lê
    // como interface quebrada, não como grade. O teto não muda `cols`/`rows`
    // publicados, então a navegação continua seguindo a grade desenhada.
    let lado_max = m.e(150).clamp(56, 220);
    let cell_w = ((m.safe_w - m.pad * 2 - gap * (cols - 1)) / cols).min(lado_max);
    let cell_h = ((m.main_h - m.pad * 2 - gap * (rows - 1)) / rows).min(lado_max);
    let r_tile = m.e(theme::RADIUS_TILE).max(3);
    let h_body = p.text_size("Ay", theme::F_BODY).1;
    let h_tiny = p.text_size("Ay", theme::F_TINY).1;
    let interno = m.e(14).max(7);

    for (i, app) in state.apps.iter().enumerate() {
        let row = i as i32 / cols;
        let col = i as i32 % cols;
        if row >= rows {
            break;
        }
        let x = m.safe_x + m.pad + col * (cell_w + gap);
        let y = m.top + m.pad + row * (cell_h + gap);

        p.fill_round_rect(x, y, cell_w, cell_h, r_tile, theme::panel2());
        let focused = state.focus.zone == Zone::AppsGrid && state.focus.index == i;
        p.stroke_round_rect(
            x,
            y,
            cell_w,
            cell_h,
            r_tile,
            if focused { theme::accent() } else { theme::line() },
        );

        // Ícone do app: o `capa.png` do pacote pode substituir o monograma.
        // Ele é quadrado; num ladrilho quadrado ocupa quase tudo (inset de 4 px
        // para não encostar na borda arredondada), e o texto ganha um rodapé
        // escuro para continuar legível. Sem capa, o monograma de antes fica
        // exatamente igual.
        let inset = m.e(4).max(2);
        let lado = (cell_w - inset * 2).min(cell_h - inset * 2).max(8);
        let ix = x + (cell_w - lado) / 2;
        let iy = y + (cell_h - lado) / 2;
        let desenhou_capa = app
            .capa
            .as_deref()
            .is_some_and(|capa| p.imagem(capa, ix, iy, lado, lado));
        let mut topo_texto = y + interno;
        if desenhou_capa {
            let scrim_h = h_body + h_tiny + interno + m.e(8).max(4);
            p.fill_rect(
                ix,
                iy + lado - scrim_h,
                lado,
                scrim_h,
                theme::with_alpha(theme::BLACK, 150),
            );
        } else {
            // Monograma: primeira letra num quadrado, no mesmo tratamento dos
            // cartões de jogo. Evita depender de ícone por app.
            let letter = app.title.chars().next().unwrap_or('?').to_string();
            let mono = ((cell_h as f32 * 0.26) as i32).clamp(m.e(40).max(20), m.e(40).max(20) * 2);
            p.fill_round_rect(
                x + interno,
                y + interno,
                mono,
                mono,
                m.e(8).max(3),
                theme::with_alpha(theme::accent(), 40),
            );
            let f_mono = (mono as f32 * 0.5) as u16;
            let ty_mono = y + interno + (mono - p.text_size("A", f_mono).1) / 2;
            p.text_center(x + interno + mono / 2, ty_mono, &letter, f_mono, theme::accent());
            topo_texto = y + interno + mono + 2;
        }

        // Texto ancorado no rodapé, como na grade de jogos.
        let cat_y = y + cell_h - interno - h_tiny;
        let title_y = cat_y - m.e(2).max(1) - h_body;
        if title_y > topo_texto {
            let title = truncate(&app.title, cell_w - interno * 2, &mut |s| p.text_size(s, theme::F_BODY).0);
            p.text_left(x + interno, title_y, &title, theme::F_BODY, theme::text());
            let cat = truncate(&app.category, cell_w - interno * 2, &mut |s| p.text_size(s, theme::F_TINY).0);
            p.text_left(x + interno, cat_y, &cat, theme::F_TINY, theme::dim());
        }

        layout
            .hits
            .push((Rect::new(x, y, cell_w as u32, cell_h as u32), Hit::App(i)));
    }
}

// ════════════════════════════════════════════════════════════
// CONFIGURAÇÕES
// ════════════════════════════════════════════════════════════
pub fn settings(p: &mut Painter, state: &State, layout: &mut Layout) {
    let m = Moldura::de(p);
    // A coluna lateral era 230 px fixos: em 640×480 isso comia metade da tela e
    // deixava 224 px de conteúdo, onde título e valor caíam um sobre o outro.
    let side_w = ((m.safe_w as f32) * 0.30).round().clamp(110.0, 260.0) as i32;
    let side_x = m.safe_x + m.pad;
    let content_x = side_x + side_w + m.e(14).max(8);
    let content_w = (m.safe_x + m.safe_w - m.pad - content_x).max(80);
    let r_chip = m.e(theme::RADIUS_CHIP).max(3);
    let r_caixa = m.e(8).max(3);

    // Linha divisória.
    p.fill_rect(side_x + side_w, m.top + 6, 1, m.main_h - 16, theme::line());

    let mut y = m.top + 12;
    for (i, name) in SETTINGS_CATEGORIES.iter().enumerate() {
        let active = state.settings_category == i;
        let focused = state.focus.zone == Zone::SettingsSidebar && state.focus.index == i;
        let row_h = theme::TOUCH;

        let chip_w = side_w - m.e(12).max(6);
        if active {
            p.fill_round_rect(side_x, y, chip_w, row_h, r_chip, theme::card());
            p.stroke_round_rect(side_x, y, chip_w, row_h, r_chip, theme::line2());
        }
        if focused {
            p.stroke_round_rect(side_x, y, chip_w, row_h, r_chip, theme::accent());
        }

        let color = if active { theme::accent() } else { theme::dim() };
        let ty = vcenter(y, row_h, p.text_size(name, theme::F_SMALL).1);
        let label = label_for_category(name, state.settings.idioma);
        let label = truncate(&label, chip_w - m.e(12).max(6) * 2, &mut |s| p.text_size(s, theme::F_SMALL).0);
        p.text_left(side_x + m.e(12).max(6), ty, &label, theme::F_SMALL, color);

        layout
            .hits
            .push((Rect::new(side_x, y, chip_w as u32, row_h as u32), Hit::SettingsCat(i)));
        y += row_h + m.e(3).max(1);
    }

    // Conteúdo.
    let category = SETTINGS_CATEGORIES
        .get(state.settings_category)
        .copied()
        .unwrap_or("appearance");
    let heading = label_for_category(category, state.settings.idioma);
    p.text_left(content_x, m.top + 12, &heading, theme::F_BODY, theme::text());

    let rows = linhas_da_categoria(category, state);

    if category == "about" {
        // Cada linha vem da tabela de traduções. A linha vazia separa os dois
        // parágrafos e não é um texto a traduzir, por isso ela fica fora.
        let lines = [
            t(state, Chave::AboutLine1),
            "",
            t(state, Chave::AboutLine2),
            t(state, Chave::AboutLine3),
            "",
            t(state, Chave::AboutLine4),
            t(state, Chave::AboutLine5),
        ];
        let mut ay = m.top + m.e(40).max(26);
        let passo = p.text_size("Ay", theme::F_SMALL).1 + m.e(7).max(3);
        for line in lines {
            if ay + passo > m.foot_y {
                break;
            }
            let text = truncate(line, content_w, &mut |s| p.text_size(s, theme::F_SMALL).0);
            p.text_left(content_x, ay, &text, theme::F_SMALL, theme::dim());
            ay += passo;
        }
    } else {
        let mut ry = m.top + m.e(40).max(26);
        let borda = m.e(12).max(6);
        for (i, (title, value)) in rows.iter().enumerate() {
            if ry + theme::TOUCH > m.foot_y {
                break;
            }
            let focado = state.focus.zone == Zone::SettingsContent && state.focus.index == i;
            p.fill_round_rect(content_x, ry, content_w, theme::TOUCH, r_caixa, theme::with_alpha(theme::BLACK, 70));
            p.stroke_round_rect(
                content_x,
                ry,
                content_w,
                theme::TOUCH,
                r_caixa,
                if focado { theme::accent() } else { theme::line() },
            );
            layout
                .hits
                .push((Rect::new(content_x, ry, content_w as u32, theme::TOUCH as u32), Hit::SettingsRow(i)));
            // Título e valor no mesmo y: em 640×480 a coluna tem ~320 px, então
            // o título é truncado pelo espaço que sobra depois do valor. Sem
            // isso os dois se desenham por cima.
            let valor = truncate(value, (content_w / 2).max(40), &mut |s| p.text_size(s, theme::F_SMALL).0);
            let valor_w = p.text_size(&valor, theme::F_SMALL).0;
            let titulo = truncate(title, content_w - valor_w - borda * 3, &mut |s| p.text_size(s, theme::F_SMALL).0);
            let ty = vcenter(ry, theme::TOUCH, p.text_size(title, theme::F_SMALL).1);
            p.text_left(content_x + borda, ty, &titulo, theme::F_SMALL, theme::text());
            let vy = vcenter(ry, theme::TOUCH, p.text_size(value, theme::F_SMALL).1);
            p.text_right(content_x + content_w - borda, vy, &valor, theme::F_SMALL, theme::accent());
            ry += theme::TOUCH + m.e(7).max(3);
        }
    }
}

/// Linhas do painel de conteúdo de uma categoria.
///
/// Fica em função própria porque o **núcleo também precisa saber o número**:
/// `settings_rows()` decide até onde o foco pode andar. Antes ele era um `match`
/// separado, e dois lugares descrevendo a mesma lista é como o carrossel ficou
/// dessincronizado do foco. Aqui há um teste que compara os dois.
pub(crate) fn linhas_da_categoria(category: &str, state: &State) -> Vec<(String, String)> {
    match category {
        // Estes dois diziam o que **não é**:
        //
        // - "Tema Giochi Dark" sugeria uma lista de temas que não existe: a
        //   paleta é constante em `theme.rs`, uma só. O usuário apertou → para
        //   trocar e nada aconteceu, porque nada havia para trocar.
        // - "Letterbox centrado, sem corte" descrevia o layout anterior. Desde
        //   `draw::projecao` não há letterbox: a área de projeto **é** o painel
        //   (0,00 % de preto medido nos dois aparelhos).
        //
        // Substituto de dado ausente precisa ser declarado ausente, não
        // preenchido com o que era verdade antes — a mesma regra do
        // `year_label()`, que formatava o id do cartão.
        //
        // O idioma entrou **nesta** lista, e não numa categoria própria, porque
        // é onde a pessoa procura: a mesma tela que se abre para mudar o visual.
        // É o pedido do dono — "lá onde troca o tema terá a opção de trocar o
        // idioma".
        "appearance" => vec![
            (
                t(state, Chave::SetTheme).into(),
                state.settings.tema.rotulo().into(),
            ),
            (
                t(state, Chave::SetLanguage).into(),
                state.settings.idioma.nome_proprio().into(),
            ),
            (
                t(state, Chave::SetScale).into(),
                t(state, Chave::SetScaleValue).into(),
            ),
            (
                t(state, Chave::SetCarousel).into(),
                state.settings.home_carrossel.label(state.settings.idioma).into(),
            ),
        ],
        "sound" => vec![
            (
                t(state, Chave::SetVolume).into(),
                format!("{}%", state.settings.volume),
            ),
            (
                t(state, Chave::SetOutput).into(),
                t(state, Chave::SetOutputValue).into(),
            ),
        ],
        // O valor vem do que o sistema **respondeu**, não de um booleano da UI.
        //
        // Antes as duas linhas mostravam "Ligado/Desligado" de um campo que
        // ninguém alternava: a informação era sempre a mesma e não dizia se
        // havia conexão. Agora mostra o SSID conectado ou "não conectado".
        // Três estados, não dois: **não tem rádio** é diferente de **não
        // conectado**. O R35S não tem Wi-Fi nem Bluetooth (não existe nó de
        // rádio nos DTBs do r33s/r35s/r36s); ali "não conectado" sugeriria que
        // dá para conectar. Mesma regra do "Tema Giochi Dark": capacidade
        // ausente tem de ser declarada ausente.
        "network" => vec![
            (
                t(state, Chave::Wifi).into(),
                if state.sem_fio.tem_wifi == Some(false) {
                    t(state, Chave::SetNoRadio).into()
                } else {
                    match &state.sem_fio.conectado {
                        Some(ssid) => ssid.clone(),
                        None => t(state, Chave::SetNotConnected).into(),
                    }
                },
            ),
            (
                t(state, Chave::Bluetooth).into(),
                if state.sem_fio.tem_bt == Some(false) {
                    t(state, Chave::SetNoRadio).into()
                } else {
                    match &state.sem_fio.bt_conectado {
                        Some(mac) => state
                            .sem_fio
                            .dispositivos
                            .iter()
                            .find(|d| &d.mac == mac)
                            .map(|d| d.nome.clone())
                            .unwrap_or_else(|| mac.clone()),
                        None => t(state, Chave::SetNotConnected).into(),
                    }
                },
            ),
        ],
        // O nome do botão ("A / Cross") **não** é traduzido: é o que está
        // gravado no plástico do controle. O que ele faz é.
        "controller" => vec![
            ("A / Cross".into(), t(state, Chave::CtrlConfirm).into()),
            ("B / Circle".into(), t(state, Chave::CtrlBack).into()),
            ("X / Square".into(), t(state, Chave::CtrlDetails).into()),
            ("Y / Triangle".into(), t(state, Chave::CtrlSearch).into()),
            ("LB / RB".into(), t(state, Chave::CtrlSwitchTab).into()),
            ("Select".into(), t(state, Chave::CtrlQuick).into()),
            ("Start".into(), t(state, Chave::CtrlPower).into()),
            // A oitava linha não é legenda: abre o diagnóstico ao vivo.
            (t(state, Chave::CtrlTest).into(), "A".into()),
        ],
        "system" => vec![
            (t(state, Chave::SetVersion).into(), "launcher 0.1.0".into()),
            (
                t(state, Chave::SetPerformance).into(),
                state.settings.perf.label(state.settings.idioma).into(),
            ),
            (
                t(state, Chave::SetVideoDriver).into(),
                state.settings.driver_video.label(state.settings.idioma).into(),
            ),
            (
                t(state, Chave::SetUsbMode).into(),
                state.settings.modo_usb.label(state.settings.idioma).into(),
            ),
            // ATUALIZAÇÃO PELO LAUNCHER — esqueleto desativado de propósito.
            // A linha ainda não existe na tela; quando o mecanismo de download
            // e assinatura for implementado, ela entra aqui e o número de
            // linhas de "system" em `core::state::settings_rows` sobe para 5:
            //
            // (
            //     t(state, Chave::SetUpdate).into(),
            //     t(state, Chave::SetUpdateNotImplemented).into(),
            // ),
        ],
        _ => Vec::new(),
    }
}

pub(crate) fn label_for_category(name: &str, idioma: Idioma) -> String {
    let chave = match name {
        "appearance" => Chave::SetAppearance,
        "sound" => Chave::SetSound,
        "network" => Chave::SetNetwork,
        "controller" => Chave::SetController,
        "system" => Chave::SetSystem,
        _ => Chave::SetAbout,
    };
    idioma::texto(idioma, chave).to_string()
}
