//! Wi-Fi, Bluetooth e o testador de controle.
//!
//! Wi-Fi e Bluetooth são a mesma forma — uma lista com um item final que
//! dispara nova varredura — e por isso passam pelo mesmo `painel_lista`.
//! Escrever duas telas quase iguais garantiria que uma envelhecesse diferente
//! da outra.

use super::*;

struct Lista<'a> {
    titulo: &'a str,
    rodape: String,
    itens: Vec<(String, String)>, // (título, detalhe)
    /// Texto do item final ("Procurar redes", "Procurar aparelhos").
    acao: &'a str,
    /// Texto do item final quando não há nada na lista. Vazio = usa `acao`.
    vazio: String,
}

fn painel_lista(p: &mut Painter, state: &State, layout: &mut Layout, lista: Lista, zona: Zone) {
    let m = Moldura::de(p);
    let w = m.safe_w.min(m.e(620).max(300));
    let x = m.w / 2 - w / 2;

    let linha_h = m.e(theme::TOUCH).max(34);
    let gap = m.e(4).max(2);
    let total = lista.itens.len() + 1;
    let altura_lista = linha_h * total as i32 + gap * (total as i32 - 1).max(0);

    let cabecalho = m.e(44).max(28);
    let rodape_h = m.e(26).max(18);
    let h = (cabecalho + altura_lista + rodape_h + m.e(16).max(8)).min(m.main_h);
    let y = (m.top + (m.main_h - h) / 2).max(m.top);

    p.fill_round_rect(x, y, w, h, m.e(theme::RADIUS_PANEL).max(4), theme::panel());
    p.stroke_round_rect(x, y, w, h, m.e(theme::RADIUS_PANEL).max(4), theme::line2());
    p.text_left(x + m.e(16).max(8), y + m.e(12).max(6), lista.titulo, theme::F_BODY, theme::text());

    let mut ry = y + cabecalho;
    let borda = m.e(10).max(5);

    for (i, (titulo, detalhe)) in lista.itens.iter().enumerate() {
        let focado = state.focus.zone == zona && state.focus.index == i;
        p.fill_round_rect(x + m.e(6).max(3), ry, w - m.e(12).max(6), linha_h, m.e(8).max(3),
            if focado { theme::panel2() } else { theme::with_alpha(theme::BLACK, 70) });
        if focado {
            p.stroke_round_rect(x + m.e(6).max(3), ry, w - m.e(12).max(6), linha_h, m.e(8).max(3), theme::accent());
        }
        let dw = p.text_size(detalhe, theme::F_TINY).0;
        let t = truncate(titulo, w - borda * 3 - dw, &mut |s| p.text_size(s, theme::F_SMALL).0);
        let ty = vcenter(ry, linha_h, p.text_size(&t, theme::F_SMALL).1);
        p.text_left(x + borda, ty, &t, theme::F_SMALL, theme::text());
        let dy = vcenter(ry, linha_h, p.text_size(detalhe, theme::F_TINY).1);
        p.text_right(x + w - borda, dy, detalhe, theme::F_TINY, theme::accent());
        layout.hits.push((
            Rect::new(x + m.e(6).max(3), ry, (w - m.e(12).max(6)) as u32, linha_h as u32),
            if zona == Zone::BtDevices { Hit::BtDevice(i) } else { Hit::WifiNet(i) },
        ));
        ry += linha_h + gap;
    }

    // Item final: nova varredura. Sempre presente, mesmo com lista vazia — é o
    // único caminho de volta quando a primeira varredura não achou nada.
    let i = lista.itens.len();
    let focado = state.focus.zone == zona && state.focus.index == i;
    p.fill_round_rect(x + m.e(6).max(3), ry, w - m.e(12).max(6), linha_h, m.e(8).max(3),
        if focado { theme::panel2() } else { theme::with_alpha(theme::BLACK, 70) });
    if focado {
        p.stroke_round_rect(x + m.e(6).max(3), ry, w - m.e(12).max(6), linha_h, m.e(8).max(3), theme::accent());
    }
    let texto_acao = if lista.vazio.is_empty() { lista.acao.to_string() } else { lista.vazio.to_string() };
    let cor = if lista.vazio.is_empty() { theme::accent() } else { theme::dim() };
    let ty = vcenter(ry, linha_h, p.text_size(&texto_acao, theme::F_SMALL).1);
    p.text_left(x + borda, ty, &texto_acao, theme::F_SMALL, cor);
    layout.hits.push((
        Rect::new(x + m.e(6).max(3), ry, (w - m.e(12).max(6)) as u32, linha_h as u32),
        if zona == Zone::BtDevices { Hit::BtDevice(i) } else { Hit::WifiNet(i) },
    ));

    // Rodapé: o estado real, não uma promessa.
    let rodape = truncate(&lista.rodape, w - borda * 2, &mut |s| p.text_size(s, theme::F_TINY).0);
    p.text_left(x + borda, y + h - rodape_h + m.e(4).max(2), &rodape, theme::F_TINY, theme::dim());
}

pub(crate) fn wifi_list(p: &mut Painter, state: &State, layout: &mut Layout) {
    let sf = &state.sem_fio;

    let itens: Vec<(String, String)> = sf
        .redes
        .iter()
        .map(|r| {
            let detalhe = if Some(&r.ssid) == sf.conectado.as_ref() {
                t(state, Chave::WifiConnected).to_string()
            } else if r.salva {
                t(state, Chave::WifiSaved).to_string()
            } else if r.protegida {
                format!("{}% ▮", r.sinal)
            } else {
                t(state, Chave::WifiOpen).to_string()
            };
            (r.ssid.clone(), detalhe)
        })
        .collect();

    let (rodape, vazio) = if sf.tem_wifi == Some(false) {
        (
            t(state, Chave::WifiNoRadioFooter).to_string(),
            t(state, Chave::WifiNoRadioEmpty).to_string(),
        )
    } else if let Some(erro) = &sf.erro {
        // O motivo vem da camada de sistema (wpa_cli/BlueZ) e é diagnóstico:
        // ele cita `wpa_state` e códigos do BlueZ, que não se traduzem. Ver
        // `docs/idiomas.md` — é a única parte da tela que não acompanha o
        // idioma, e o porquê está escrito lá.
        (tv(state, Chave::ErrorPrefix, erro), String::new())
    } else if sf.escaneando {
        (
            t(state, Chave::WifiScanning).to_string(),
            t(state, Chave::ScanningShort).to_string(),
        )
    } else if sf.alcanca_internet == Some(false) && sf.conectado.is_some() {
        // O estado que gera o relato "o PortMaster não atualiza": Wi-Fi
        // conectado, e o console sem rota/DNS. A mensagem diz **a consequência**
        // (ports), porque "sem internet" sozinho não explica por que o programa
        // parece quebrado.
        (
            t(state, Chave::InternetNone).to_string(),
            sf.conectado.clone().unwrap_or_default(),
        )
    } else if itens.is_empty() {
        (
            t(state, Chave::WifiNone).to_string(),
            t(state, Chave::WifiNoneEmpty).to_string(),
        )
    } else {
        (
            tv(state, Chave::WifiFound, &itens.len().to_string()),
            t(state, Chave::ScanAgain).to_string(),
        )
    };

    painel_lista(
        p,
        state,
        layout,
        Lista {
            titulo: t(state, Chave::Wifi),
            rodape,
            itens,
            acao: t(state, Chave::WifiScanAction),
            vazio: if vazio.is_empty() { String::new() } else { vazio },
        },
        Zone::WifiNetworks,
    );
}

pub(crate) fn bt_list(p: &mut Painter, state: &State, layout: &mut Layout) {
    let sf = &state.sem_fio;
    let itens: Vec<(String, String)> = sf
        .dispositivos
        .iter()
        .map(|d| {
            let detalhe = if Some(&d.mac) == sf.bt_conectado.as_ref() {
                t(state, Chave::BtConnected).to_string()
            } else if d.pareado {
                t(state, Chave::BtPaired).to_string()
            } else {
                d.mac.clone()
            };
            (d.nome.clone(), detalhe)
        })
        .collect();

    let (rodape, vazio) = if sf.tem_bt == Some(false) {
        (
            t(state, Chave::BtNoRadioFooter).to_string(),
            t(state, Chave::BtNoRadioEmpty).to_string(),
        )
    } else if let Some(erro) = &sf.erro {
        (tv(state, Chave::ErrorPrefix, erro), String::new())
    } else if sf.bt_escaneando {
        (
            t(state, Chave::BtScanning).to_string(),
            t(state, Chave::ScanningShort).to_string(),
        )
    } else if itens.is_empty() {
        (
            t(state, Chave::BtNone).to_string(),
            t(state, Chave::BtNoneEmpty).to_string(),
        )
    } else {
        (
            tv(state, Chave::BtFound, &itens.len().to_string()),
            t(state, Chave::ScanAgain).to_string(),
        )
    };

    painel_lista(
        p,
        state,
        layout,
        Lista {
            titulo: t(state, Chave::Bluetooth),
            rodape,
            itens,
            acao: t(state, Chave::BtScanAction),
            vazio,
        },
        Zone::BtDevices,
    );
}

/// Diagnóstico ao vivo do controle: botões e os dois eixos.
///
/// Não altera nada e não tem foco — a única saída é `B`. O quadro vem do mesmo
/// `EvdevInput` que alimenta a navegação, então o que aparece aqui é exatamente
/// o que o launcher está lendo, não uma segunda leitura que poderia discordar.
pub(crate) fn teste_controle(
    p: &mut Painter,
    state: &State,
    frame: &giochi_launcher_core::GamepadFrame,
) {
    let m = Moldura::de(p);
    let w = m.safe_w.min(m.e(460).max(300));
    let h = m.main_h.min(m.e(380).max(250));
    let x = m.centro(w);
    let y = (m.top + (m.main_h - h) / 2).max(m.top);
    let borda = m.e(14).max(6);
    let raio = m.e(theme::RADIUS_PANEL).max(4);

    p.fill_round_rect(x, y, w, h, raio, theme::panel());
    p.stroke_round_rect(x, y, w, h, raio, theme::line2());
    p.text_center(
        x + w / 2,
        y + m.e(12).max(6),
        t(state, Chave::CtrlTest),
        theme::F_BODY,
        theme::text(),
    );

    let botoes = [
        ("A", frame.confirm),
        ("B", frame.back),
        ("X", frame.options),
        ("Y", frame.search),
        ("L1", frame.tab_prev),
        ("R1", frame.tab_next),
        ("L2", frame.sub_prev),
        ("R2", frame.sub_next),
        ("Select", frame.quick_settings),
        ("↑", frame.dpad_up),
        ("↓", frame.dpad_down),
        ("←", frame.dpad_left),
        ("→", frame.dpad_right),
    ];

    let topo = y + m.e(44).max(24);
    let reservado = m.e(96).max(54);
    let linha_h = ((h - (topo - y) - reservado) / 7).max(16);
    let col_w = (w - borda * 3) / 2;
    for (i, (nome, ativo)) in botoes.iter().enumerate() {
        let col = i % 2;
        let lin = i / 2;
        let bx = x + borda + col as i32 * (col_w + borda);
        let by = topo + lin as i32 * linha_h;
        let altura = linha_h - m.e(3).max(2);
        p.fill_round_rect(
            bx,
            by,
            col_w,
            altura,
            m.e(5).max(2),
            if *ativo { theme::accent() } else { theme::panel2() },
        );
        let ty = by + (altura - p.text_size(nome, theme::F_TINY).1) / 2;
        p.text_left(
            bx + m.e(8).max(4),
            ty,
            nome,
            theme::F_TINY,
            if *ativo { theme::BLACK } else { theme::text() },
        );
    }

    // Eixos: barra centrada, marcador na posição normalizada.
    let base = y + h - m.e(74).max(44);
    let label_w = m.e(16).max(8);
    let bar_w = (w - borda * 2 - label_w).max(20);
    let bar_x = x + borda + label_w;
    for (i, (nome, valor)) in [("X", frame.stick_x), ("Y", frame.stick_y)]
        .iter()
        .enumerate()
    {
        let ey = base + i as i32 * m.e(30).max(18);
        let bar_h = m.e(6).max(4);
        p.text_left(x + borda, ey, nome, theme::F_TINY, theme::dim());
        p.fill_round_rect(bar_x, ey + m.e(6).max(3), bar_w, bar_h, bar_h / 2, theme::panel2());
        let centro = bar_x + bar_w / 2;
        p.fill_rect(centro - 1, ey + m.e(3).max(2), 2, m.e(12).max(6), theme::line2());
        let pos = (valor.clamp(-1.0, 1.0) * 0.5 + 0.5) * bar_w as f32;
        let mx = (bar_x as f32 + pos).round() as i32;
        p.fill_circle(mx, ey + m.e(9).max(5), m.e(7).max(4), theme::accent());
    }
}

/// Teclado de senha.
///
/// Reusa o `KEYBOARD` da busca — mesma grade, mesmas teclas, `Cmd` diferente.
/// Inventar um teclado de senha separado duplicaria 40 linhas de layout para
/// ganhar nada: os caracteres são os mesmos.
/// Rótulo de uma tecla da grade — o que o reducer vai produzir com ela.
///
/// Existe para o desenho e a digitação não divergirem: com duas camadas, uma
/// tecla pode digitar `!` e mostrar `1`. Aqui o rótulo do Shift **não** mostra
/// a camada (mostrar `@` no lugar do `2` mudaria a posição que a memória
/// muscular conhece); quem mostra a camada é o destaque do `⇧`.
pub(crate) fn rotulo_da_tecla(state: &State, ch: char) -> String {
    match ch {
        giochi_launcher_core::SHIFT => "⇧".to_string(),
        giochi_launcher_core::BACKSPACE => {
            if state.top_overlay() == Some(Overlay::WifiPassword) {
                "⌫".to_string()
            } else {
                "<".to_string()
            }
        }
        ' ' => {
            if state.top_overlay() == Some(Overlay::WifiPassword) {
                "␣".to_string()
            } else {
                t(state, Chave::SearchSpace).to_string()
            }
        }
        c => c.to_string(),
    }
}

pub(crate) fn wifi_password(p: &mut Painter, state: &State, layout: &mut Layout) {
    use giochi_launcher_core::{KEYBOARD, KEYBOARD_COLS};

    let m = Moldura::de(p);
    // ABNT tem 10 colunas: com o painel em 600 (largura de 4 linhas de 7) as
    // teclas cairiam para ~30 px num 640×480. O painel ocupa a largura segura,
    // e 10 teclas ficam com ~57 px — acima do alvo de toque.
    let w = m.safe_w.min(m.e(900)).max(300);
    let x = m.w / 2 - w / 2;

    let ssid = state.sem_fio.alvo.clone().unwrap_or_default();
    let campo_h = m.e(34).max(24);
    let tecla_h = m.e(theme::TOUCH).max(30);
    let gap = m.e(4).max(2);
    let linhas = KEYBOARD.len() as i32;
    let cabecalho = m.e(30).max(20);
    // Soma o botão Conectar: sem ele o painel terminaria em cima da própria
    // saída, e o botão desenharia fora da moldura.
    let h = (cabecalho
        + campo_h
        + gap * 2
        + tecla_h * linhas
        + gap * (linhas - 1)
        + gap * 2
        + tecla_h
        + m.e(20).max(10))
        .min(m.main_h);
    let y = (m.top + (m.main_h - h) / 2).max(m.top);

    p.fill_round_rect(x, y, w, h, m.e(theme::RADIUS_PANEL).max(4), theme::panel());
    p.stroke_round_rect(x, y, w, h, m.e(theme::RADIUS_PANEL).max(4), theme::line2());

    let titulo_bruto = tv(state, Chave::PasswordTitle, &ssid);
    let titulo = truncate(&titulo_bruto, w - m.e(24).max(12), &mut |s| p.text_size(s, theme::F_BODY).0);
    p.text_left(x + m.e(12).max(6), y + m.e(8).max(4), &titulo, theme::F_BODY, theme::text());

    // Campo: bolinhas ou claro, alternado por X. O comprimento aparece sempre —
    // sem isso não se sabe se a tecla pegou.
    let cy = y + cabecalho;
    let borda = m.e(10).max(5);
    p.fill_round_rect(x + m.e(8).max(4), cy, w - m.e(16).max(8), campo_h, m.e(6).max(3),
        theme::with_alpha(theme::BLACK, 120));
    p.stroke_round_rect(x + m.e(8).max(4), cy, w - m.e(16).max(8), campo_h, m.e(6).max(3), theme::line());
    let visivel = &state.sem_fio.senha;
    let mostrado = if state.sem_fio.senha_visivel {
        visivel.clone()
    } else {
        "•".repeat(visivel.chars().count().min(32))
    };
    let mostrado = truncate(&mostrado, w - m.e(28).max(14), &mut |s| p.text_size(s, theme::F_BODY).0);
    let ty = vcenter(cy, campo_h, p.text_size(&mostrado, theme::F_BODY).1);
    p.text_left(x + borda + m.e(4).max(2), ty, &mostrado, theme::F_BODY, theme::accent());

    // Teclado.
    let ky0 = cy + campo_h + gap * 2;
    let tecla_w = (w - m.e(16).max(8) - gap * (KEYBOARD_COLS as i32 - 1)) / KEYBOARD_COLS as i32;
    for (r, linha) in KEYBOARD.iter().enumerate() {
        for (c, ch) in linha.iter().enumerate() {
            let idx = r * KEYBOARD_COLS + c;
            let focado = state.focus.zone == Zone::PasswordKeys && state.focus.index == idx;
            let tx = x + m.e(8).max(4) + c as i32 * (tecla_w + gap);
            let ty2 = ky0 + r as i32 * (tecla_h + gap);
            let rotulo = rotulo_da_tecla(state, *ch);
            // O Shift ligado precisa aparecer **mesmo sem foco**: é o estado
            // que decide se a tecla digita `1` ou `!`, e escondê-lo faria o
            // usuário digitar a senha errada achando que viu a certa.
            let shift_ligado = *ch == giochi_launcher_core::SHIFT && state.shift;
            let fundo_tecla = if focado {
                theme::accent()
            } else if shift_ligado {
                theme::with_alpha(theme::accent(), 120)
            } else {
                theme::panel2()
            };
            p.fill_round_rect(tx, ty2, tecla_w, tecla_h, m.e(6).max(3), fundo_tecla);
            if focado {
                p.stroke_round_rect(tx, ty2, tecla_w, tecla_h, m.e(6).max(3), theme::WHITE);
            }
            let cor = if focado || shift_ligado { theme::bg() } else { theme::text() };
            let tcy = vcenter(ty2, tecla_h, p.text_size(&rotulo, theme::F_SMALL).1);
            p.text_center(tx + tecla_w / 2, tcy, &rotulo, theme::F_SMALL, cor);
            layout.hits.push((
                Rect::new(tx, ty2, tecla_w as u32, tecla_h as u32),
                Hit::PasswordKey(idx),
            ));
        }
    }

    // Botão Conectar — a saída do teclado.
    //
    // ## Por que ele existe
    //
    // Até 14/11/2026 a tela não tinha como confirmar nada. `A` digitava, `B`
    // descartava, e a senha nunca entrava em vigor: o comando `ConectarSenha`
    // estava no enum e **ninguém o emitia**. O relato do dono foi literal —
    // *"quando se digita a senha não há como confirmar"*.
    //
    // Ele fica **abaixo** do teclado e não dentro da grade de propósito: `A`
    // numa tecla digita, e uma célula da grade que não digitasse quebraria a
    // regra que a fileira de 7 colunas estabelece. Fora dela, o foco é um lugar
    // diferente com um significado diferente — e o `↓` da última linha chega
    // aqui.
    //
    // Desabilitado com o campo vazio: um `FAIL` do supplicant não ensina nada,
    // e o `ui-sdl` já avisa o motivo quando o usuário insiste.
    let by = ky0 + linhas * tecla_h + (linhas - 1) * gap + gap * 2;
    let bx = x + m.e(8).max(4);
    let bw = w - m.e(16).max(8);
    let bh = tecla_h;
    let focado = state.focus.zone == Zone::PasswordActions;
    let vazio = state.sem_fio.senha.is_empty();
    let fundo = if vazio {
        theme::panel2()
    } else if focado {
        theme::accent()
    } else {
        theme::with_alpha(theme::accent(), 90)
    };
    p.fill_round_rect(bx, by, bw, bh, m.e(6).max(3), fundo);
    if focado {
        p.stroke_round_rect(bx, by, bw, bh, m.e(6).max(3), theme::WHITE);
    }
    let rotulo = if vazio {
        t(state, Chave::PasswordConnectEmpty)
    } else {
        t(state, Chave::PasswordConnect)
    };
    let cor = if vazio {
        theme::dim()
    } else if focado {
        theme::bg()
    } else {
        theme::text()
    };
    let tcy = vcenter(by, bh, p.text_size(rotulo, theme::F_BODY).1);
    p.text_center(bx + bw / 2, tcy, rotulo, theme::F_BODY, cor);
    layout.hits.push((
        Rect::new(bx, by, bw as u32, bh as u32),
        Hit::PasswordConfirm,
    ));
}
