//! Barra de cima, rodapé, avisos e o HUD.
//!
//! É o que existe em **todas** as telas: se uma dessas peças divergir entre
//! telas, o usuário vê duas interfaces no mesmo aparelho. `dicas` é o rodapé
//! que promete o que cada botão faz — e por isso ele é a fonte de verdade dos
//! rótulos: quando um ramo do `confirm` mudou de efeito e a dica ficou para
//! trás, a tela prometia `A — Jogar` e nada acontecia.

use super::*;

pub(crate) fn vcenter(y: i32, h: i32, text_h: i32) -> i32 {
    y + (h - text_h) / 2 - 1
}

/// Texto de uma chave no idioma escolhido.
///
/// Três letras em vez de `idioma::texto(state.settings.idioma, …)` em cada uma
/// das ~90 chamadas de desenho: a linha de desenho fica legível, e trocar o
/// tipo de retorno da tradução (para `Cow`, por exemplo) não vira uma edição em
/// cada tela.
pub(crate) fn t(state: &State, chave: Chave) -> &'static str {
    idioma::texto(state.settings.idioma, chave)
}

/// Idem, com um valor no lugar de `{}` (SSID, título do app, contagem).
pub(crate) fn tv(state: &State, chave: Chave, valor: &str) -> String {
    idioma::texto_com(state.settings.idioma, chave, valor)
}

// ════════════════════════════════════════════════════════════
// BARRA SUPERIOR
// ════════════════════════════════════════════════════════════
pub fn chrome_top(p: &mut Painter, state: &State, layout: &mut Layout) {
    let m = Moldura::de(p);
    p.fill_rect(m.safe_x, m.top - 1, m.safe_w, 1, theme::line());
    // Origem da barra: as medidas internas são em pixels de device (chip de
    // 36, ícone de 14), então tudo é deslocado por y0 em vez de começar em 10.
    let y0 = m.top - theme::TOPBAR_H;

    let blocked = state.has_overlay() || state.screen != giochi_launcher_core::Screen::Running;
    let mut x = m.safe_x;

    // No painel compacto as abas ficam só com o rótulo: o ícone custa 32 px por
    // aba e é o que fazia a barra inteira (4 abas + 6 indicadores) somar 660 px
    // numa largura útil de 480, desenhando um bloco por cima do outro.
    let com_icone = !m.compacto;

    for tab in Tab::ALL {
        let label = tab.label(state.settings.idioma);
        let text_w = p.text_size(label, theme::F_SMALL).0;
        let w = if com_icone { text_w + 34 + 22 } else { text_w + 24 };
        let active = tab == state.tab;

        if active {
            p.fill_round_rect(x, y0 + 10, w, 36, theme::RADIUS_CHIP, theme::card());
            p.stroke_round_rect(x, y0 + 10, w, 36, theme::RADIUS_CHIP, theme::line2());
        }
        let color = if active { theme::text() } else { theme::dim() };
        let icon_name = match tab {
            Tab::Home => "home",
            Tab::Library => "gamepad",
            Tab::Apps => "apps",
            Tab::Settings => "settings",
        };
        if com_icone {
            p.icon(icon_name, x + 18, y0 + 28, 14, color);
        }
        let texto_x = if com_icone { x + 32 } else { x + 12 };
        let ty = vcenter(y0 + 10, 36, p.text_size(label, theme::F_SMALL).1);
        p.text_left(texto_x, ty, label, theme::F_SMALL, color);

        if !blocked {
            layout.hits.push((Rect::new(x, y0 + 10, w as u32, 36), Hit::Tab(tab)));
        }
        x += w + 3;
    }

    // O bloco direito só desenha o que cabe à direita das abas. Cada indicador
    // é opcional; passar por cima das abas não é.
    let inicio_direito = x + 6;
    let cabe = |rx: i32, w: i32| rx - w >= inicio_direito;

    // Lado direito: controle, wifi, bateria, relógio, energia.
    let mut rx = m.safe_x + m.safe_w;

    // Botão de energia.
    let power_w = 34;
    rx -= power_w;
    p.fill_round_rect(rx, y0 + 11, power_w, 34, 6, theme::with_alpha(theme::danger(), 30));
    p.stroke_round_rect(rx, y0 + 11, power_w, 34, 6, theme::with_alpha(theme::danger(), 90));
    p.icon("power", rx + power_w / 2, y0 + 28, 16, theme::danger());
    layout
        .hits
        .push((Rect::new(rx, y0 + 11, power_w as u32, 34), Hit::PowerTap));
    rx -= 8;

    // Relógio.
    let clock = current_clock();
    let clock_w = p.text_size(&clock, theme::F_BODY).0;
    if cabe(rx, clock_w) {
        rx -= clock_w;
        p.text_right(rx + clock_w, y0 + 22, &clock, theme::F_BODY, theme::text());
        rx -= 10;
    }

    // Bateria.
    let battery = state.battery.map(|b| format!("{b}%")).unwrap_or_else(|| "—".into());
    if cabe(rx, p.text_size(&battery, theme::F_TINY).0 + 22) {
        rx = badge(p, layout, rx, &battery, theme::text(), None);
        rx -= 6;
    }

    // Wi-Fi e controle: indicadores de estado, os primeiros a sair quando a
    // barra está apertada — a mesma informação está em Ajustes.
    if !m.compacto {
        let wifi_on = state.settings.wifi;
        if cabe(rx, p.text_size("Wi-Fi", theme::F_TINY).0 + 34) {
            rx = badge(p, layout, rx, "Wi-Fi", if wifi_on { theme::ok() } else { theme::dim() }, Some("wifi"));
            rx -= 6;
        }

        let pad_label = if state.pad_connected { "ON" } else { "OFF" };
        let pad_color = if state.pad_connected { theme::ok() } else { theme::dim() };
        if cabe(rx, p.text_size(pad_label, theme::F_TINY).0 + 34) {
            rx = badge(p, layout, rx, pad_label, pad_color, Some("gamepad"));
            rx -= 6;
        }
    }

    // Ajustes rápidos.
    if cabe(rx, 34) {
        rx -= 34;
        p.fill_round_rect(rx, y0 + 11, 34, 34, 6, theme::panel2());
        p.icon("settings", rx + 17, y0 + 28, 16, theme::dim());
        rx -= 8;
    }

    // Texto "Giochi" à esquerda do bloco direito, se sobrar espaço.
    let _ = rx;
}

pub(crate) fn badge(
    p: &mut Painter,
    layout: &mut Layout,
    right: i32,
    label: &str,
    color: sdl2::pixels::Color,
    icon_name: Option<&str>,
) -> i32 {
    let text_w = p.text_size(label, theme::F_TINY).0;
    let has_icon = icon_name.is_some();
    let w = text_w + 20 + if has_icon { 16 } else { 0 };
    let x = right - w;
    p.fill_round_rect(x, 14, w, 28, 14, theme::with_alpha(theme::BLACK, 120));
    p.stroke_round_rect(x, 14, w, 28, 14, theme::line());
    let mut tx = x + 9;
    if let Some(name) = icon_name {
        p.icon(name, tx + 5, 28, 12, color);
        tx += 15;
    }
    let ty = vcenter(14, 28, p.text_size(label, theme::F_TINY).1);
    p.text_left(tx, ty, label, theme::F_TINY, color);
    let _ = layout;
    x
}

pub(crate) fn current_clock() -> String {
    // ## `GIOCHI_HORA_FIXA` existe para a comparação de quadros
    //
    // O relógio é lido do sistema, e o aparelho pode estar com a hora errada —
    // sem NTP, ele fica horas atrás do PC. Medido em 09/11/2026 na imagem nova
    // do X35H: aparelho `21:58 UTC` contra PC `03:44 UTC`. A comparação
    // pixel a pixel então acusava **99,9 %** em todas as telas, com a diferença
    // inteira em x 482..517, y 26..34 — os quatro dígitos do relógio. Nenhuma
    // regressão de desenho, e um portão que reprova sempre ensina a ignorá-lo.
    //
    // Repetir a captura não resolve (o minuto não vira em 1 s), e acertar o
    // relógio do aparelho seria mudar estado do sistema para fazer um teste
    // passar. Congelar nos **dois** lados é determinístico.
    if let Ok(fixa) = std::env::var("GIOCHI_HORA_FIXA") {
        if !fixa.is_empty() {
            return fixa;
        }
    }
    // Sem dependência de data/hora: o horário real vem do sistema via `chrono`
    // ou de `/proc/driver/rtc` na integração. Aqui fica explícito que é
    // provisório em vez de fingir um relógio.
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    formatar_relogio(secs)
}

/// `HH:MM` a partir de segundos Unix. Puro, para poder ser testado sem relógio.
pub(crate) fn formatar_relogio(secs: u64) -> String {
    let minutes = (secs / 60) % 60;
    let hours = (secs / 3600) % 24;
    format!("{hours:02}:{minutes:02}")
}

// ════════════════════════════════════════════════════════════
// RODAPÉ
// ════════════════════════════════════════════════════════════
/// Dicas do rodapé para o estado atual.
///
/// ## Por que é função, e não um `match` no meio do desenho
///
/// O rodapé já mentiu duas vezes: dizia `A — Jogar` numa aba onde `A` não
/// iniciava nada, e `Jogar` na Biblioteca, onde `A` abre a ficha. Um `match`
/// enterrado em 40 linhas de desenho não tem como ser testado, então a mentira
/// só aparece quando alguém olha a tela e desconfia.
///
/// Aqui a lista é dado: o teste pergunta "a Biblioteca anuncia L2/R2?" e
/// reprova se a resposta mudar sem que a tecla mude junto.
pub fn dicas(state: &State) -> Vec<(&'static str, &'static str)> {
    let i = state.settings.idioma;
    let t = |c: Chave| idioma::texto(i, c);
    match state.top_overlay() {
        Some(Overlay::Search) => vec![
            ("↑↓←→", t(Chave::HintNavigate)),
            ("A", t(Chave::HintSelect)),
            ("B", t(Chave::HintBack)),
        ],
        Some(Overlay::QuickSettings) => vec![
            ("↑↓", t(Chave::HintNavigate)),
            ("←→", t(Chave::HintAdjust)),
            ("B", t(Chave::HintClose)),
        ],
        Some(Overlay::GameDetail) => vec![
            ("←→", t(Chave::HintAction)),
            ("A", t(Chave::HintConfirm)),
            ("B", t(Chave::HintBack)),
        ],
        Some(Overlay::PowerPopup) => vec![
            ("↑↓", t(Chave::HintNavigate)),
            ("A", t(Chave::HintConfirm)),
            ("B", t(Chave::HintCancel)),
        ],
        Some(Overlay::WifiList) => vec![
            ("A", t(Chave::HintConnect)),
            ("B", t(Chave::HintBack)),
            ("↑↓", t(Chave::HintNetwork)),
        ],
        // Boas-vindas: as duas saídas ficam escritas. `B` **não** é "voltar"
        // aqui (não há para onde voltar) — é "ficar em inglês", e o rótulo diz
        // isso em vez de prometer uma volta que não existe.
        Some(Overlay::BoasVindas) => vec![
            ("↑↓", t(Chave::HintChoose)),
            ("A", t(Chave::HintConfirm)),
            ("B", t(Chave::WelcomeEnglishDefault)),
        ],
        // `↓ Conectar` entrou em 14/11/2026: a tela não tinha confirmação e a
        // senha digitada nunca entrava em vigor. O rodapé é o único lugar onde
        // o jogador descobre que existe uma saída.
        Some(Overlay::WifiPassword) => vec![
            ("A", t(Chave::HintType)),
            ("X", t(Chave::HintShow)),
            ("↓", t(Chave::HintConnect)),
            ("B", t(Chave::HintCancel)),
        ],
        Some(Overlay::BtList) => vec![
            ("A", t(Chave::HintPair)),
            ("B", t(Chave::HintBack)),
            ("↑↓", t(Chave::HintDevice)),
        ],
        // O testador é passivo: não há o que confirmar, só o que observar.
        Some(Overlay::TesteControle) => vec![("B", t(Chave::HintBack))],
        Some(Overlay::AvisoReinicio) => vec![
            ("A", t(Chave::HintConfirm)),
            ("B", t(Chave::HintBack)),
        ],
        Some(Overlay::Atualizacao) => vec![
            ("A", t(Chave::HintConfirm)),
            ("B", t(Chave::HintBack)),
        ],
        // Configurações: as dicas mudam com a coluna em foco.
        //
        // Antes havia uma dica só para a aba inteira, e ela não dizia que ← →
        // atravessa para o painel da direita nem que A abre Wi-Fi. O usuário
        // concluiu — com razão — que a aba não era navegável.
        None if state.tab == Tab::Settings && state.focus.zone == Zone::SettingsSidebar => vec![
            ("→", t(Chave::HintEnter)),
            ("L2/R2", t(Chave::HintCategory)),
            ("LB/RB", t(Chave::HintTab)),
            ("Select", t(Chave::HintQuick)),
        ],
        // Linha com valor ajustável: as setas ajustam, e a saída é o `B`.
        // Sem isto o rodapé prometia "← Categorias" numa linha onde ← ajustava.
        None if state.tab == Tab::Settings
            && state.focus.zone == Zone::SettingsContent
            && settings_ajustavel(state.settings_category, state.focus.index) =>
        {
            vec![
                ("←→", t(Chave::HintAdjust)),
                ("L2/R2", t(Chave::HintCategory)),
                ("B", t(Chave::HintCategories)),
            ]
        }
        None if state.tab == Tab::Settings => vec![
            ("A", t(Chave::HintOpen)),
            ("L2/R2", t(Chave::HintCategory)),
            ("←", t(Chave::HintCategories)),
            ("B", t(Chave::HintBack)),
        ],
        // O rodapé era um só para Home, Biblioteca e Apps — e as três fazem
        // coisas diferentes com o `A`: na Home ele abre o jogo, na Biblioteca
        // abre a ficha, nos Apps não abre nada. Dizer "Jogar" na Biblioteca era
        // a mesma mentira que o aviso "Iniciando..." sem iniciar: a tela
        // promete um efeito que a tecla não tem.
        None if state.tab == Tab::Home => vec![
            ("A", t(Chave::HintPlay)),
            ("X", t(Chave::HintDetails)),
            ("Y", t(Chave::HintSearch)),
            ("LB/RB", t(Chave::HintTab)),
            ("Select", t(Chave::HintQuick)),
        ],
        // Biblioteca: os gatilhos trocam o filtro. A dica aparece porque o
        // atalho não se descobre sozinho — a faixa de filtros também responde a
        // ← →, então quem não sabe do L2/R2 nunca tenta.
        None if state.tab == Tab::Library => vec![
            ("A", t(Chave::HintOpen)),
            ("X", t(Chave::HintDetails)),
            ("Y", t(Chave::HintSearch)),
            ("L2/R2", t(Chave::HintFilter)),
            ("LB/RB", t(Chave::HintTab)),
        ],
        // A grade de apps é de demonstração: os apps não estão no catálogo do
        // sistema, então não há entrypoint para executar. O rodapé diz o que a
        // tecla faz hoje, não o que faria com uma loja instalada.
        None if state.tab == Tab::Apps => vec![
            ("X", t(Chave::HintDetails)),
            ("LB/RB", t(Chave::HintTab)),
        ],
        None => vec![("LB/RB", t(Chave::HintTab))],
    }
}

pub fn chrome_foot(p: &mut Painter, state: &State) {
    let m = Moldura::de(p);
    p.fill_rect(m.safe_x, m.foot_y, m.safe_w, 1, theme::line());

    let hints = dicas(state);

    // Centralizado na faixa do rodapé. Antes era `foot_y + 18` fixo: num painel
    // de 480 px o chip de 16 px começava em y=468 e era cortado pela borda.
    let h_txt = p.text_size("Ay", theme::F_TINY).1;
    let chip_h = h_txt + 6;
    let faixa = (m.h - m.foot_y).max(chip_h);
    let chip_y = m.foot_y + (faixa - chip_h) / 2;
    let y = chip_y + (chip_h - h_txt) / 2;

    // A assinatura de versão sai quando não há largura: ela é a informação mais
    // dispensável do rodapé, e sobrepor as dicas seria pior.
    let build = format!(
        "giochi-launcher 0.1.0 • {}",
        state.settings.perf.label(state.settings.idioma)
    );
    let build_w = p.text_size(&build, theme::F_TINY).0;

    let mut x = m.safe_x + 4;
    let limite = m.safe_x + m.safe_w - 4 - build_w - 16;
    for (key, label) in &hints {
        let key_w = p.text_size(key, theme::F_TINY).0 + 10;
        let label_w = p.text_size(label, theme::F_TINY).0;
        if x + key_w + 5 + label_w > limite {
            break;
        }
        p.fill_round_rect(x, chip_y, key_w, chip_h, 3, theme::with_alpha(theme::WHITE, 20));
        let ky = vcenter(chip_y, chip_h, p.text_size(key, theme::F_TINY).1);
        p.text_left(x + 5, ky, key, theme::F_TINY, theme::accent());
        x += key_w + 5;
        p.text_left(x, y, label, theme::F_TINY, theme::dim());
        x += label_w + 12;
    }

    p.text_right(m.safe_x + m.safe_w - 4, y, &build, theme::F_TINY, theme::faint());
}

/// Quebra um título em duas linhas por espaço.
pub(crate) fn split_title(text: &str, max_w: i32, measure: &mut impl FnMut(&str) -> i32) -> (String, String) {
    let words: Vec<&str> = text.split(' ').collect();
    let mut first = String::new();
    let mut rest = String::new();
    for (i, word) in words.iter().enumerate() {
        if first.is_empty() {
            first.push_str(word);
            continue;
        }
        let candidate = format!("{first} {word}");
        if measure(&candidate) <= max_w {
            first = candidate;
        } else {
            rest = words[i..].join(" ");
            break;
        }
    }
    if rest.is_empty() {
        rest = String::new();
    }
    (first, rest)
}

// ════════════════════════════════════════════════════════════
// OVERLAYS
// ════════════════════════════════════════════════════════════
/// Uma linha centralizada sobre fundo limpo.
///
/// Usada no instante entre o pedido de desligar e o sistema parar, quando ainda
/// há tempo de desenhar um quadro.
pub fn mensagem_central(p: &mut Painter, texto: &str) {
    let m = Moldura::de(p);
    p.fill_rect(0, 0, m.w, m.h, theme::BLACK);
    p.text_center(m.w / 2, m.h / 2, texto, theme::F_BODY, theme::dim());
}

/// Tela de falha ao desligar/reiniciar.
///
/// Existe para o caso em que o comando **falha** — `poweroff` que retorna com
/// erro, binário ausente, permissão negada. Mostrar "Sistema desligado" nessa
/// situação é mentira: aqui o usuário lê o motivo real, que vem de
/// `system::executar`.
///
/// **Não** existe porque "o X55 não corta a energia". Isso já foi afirmado aqui
/// e é falso: medido em 03/11/2026, o `poweroff` do X55 desliga de fato. A tela
/// continua útil para qualquer falha — só não pressupõe uma causa específica.
pub fn aviso_sistema(p: &mut Painter, mensagem: &str, idioma: Idioma) {
    let m = Moldura::de(p);
    // Largura e posição vinham de 1280×720 fixos: num painel de 640 px o aviso
    // nascia fora da tela.
    let w = (m.w - m.safe_x).min(m.e(760).max(360));
    let x = m.centro(w);
    let h = m.e(120).max(84);
    let y = m.h - h - m.e(80).max(16);
    p.fill_round_rect(x, y, w, h, theme::RADIUS_PANEL, theme::panel2());
    p.stroke_round_rect(x, y, w, h, theme::RADIUS_PANEL, theme::danger());
    let cx = m.w / 2;
    p.text_center(
        cx,
        y + m.e(22).max(10),
        idioma::texto(idioma, Chave::PowerFailTitle),
        theme::F_BODY,
        theme::danger(),
    );
    let msg = truncate(mensagem, w - m.e(40).max(16), &mut |s| p.text_size(s, theme::F_TINY).0);
    p.text_center(cx, y + m.e(56).max(30), &msg, theme::F_TINY, theme::text());
    p.text_center(
        cx,
        y + m.e(84).max(48),
        idioma::texto(idioma, Chave::PowerFailHold),
        theme::F_TINY,
        theme::dim(),
    );
    p.text_center(
        cx,
        y + m.e(100).max(60),
        idioma::texto(idioma, Chave::PowerFailOk),
        theme::F_TINY,
        theme::dim(),
    );
}

// ════════════════════════════════════════════════════════════
// AVISOS
// ════════════════════════════════════════════════════════════
pub fn toast(p: &mut Painter, state: &State) {
    let m = Moldura::de(p);
    if !state.toast.visible || state.toast.message.is_empty() {
        return;
    }
    let text = &state.toast.message;
    let tw = p.text_size(text, theme::F_SMALL).0;
    let w = (tw + m.e(60).max(30)).min(m.safe_w);
    let h = m.e(38).max(24);
    let x = m.w / 2 - w / 2;
    let y = m.h - m.e(64) - h;

    panel(p, x, y, w, h);
    p.icon("check", x + 22, y + h / 2, 14, theme::accent());
    let ty = vcenter(y, h, p.text_size(text, theme::F_SMALL).1);
    p.text_left(x + 38, ty, text, theme::F_SMALL, theme::text());
}

pub fn hud(p: &mut Painter, state: &State) {
    let m = Moldura::de(p);
    if !state.settings.hud {
        return;
    }
    let w = 170;
    let h = 40;
    let x = m.w - m.e(170) - m.e(170);
    let y = 66;

    p.fill_round_rect(x, y, w, h, 8, theme::with_alpha(theme::BLACK, 180));
    p.stroke_round_rect(x, y, w, h, 8, theme::line2());

    let items = [
        ("FPS", if state.hud.fps > 0 { state.hud.fps.to_string() } else { "—".into() }),
        ("TEMP", "—".into()),
        ("TDP", "—".into()),
    ];
    let mut ix = x + 14;
    for (label, value) in items {
        p.text_left(ix, y + 8, label, theme::F_TINY, theme::dim());
        p.text_left(ix, y + 20, &value, theme::F_SMALL, theme::accent());
        ix += 54;
    }
}

pub(crate) fn truncate(text: &str, max_w: i32, measure: &mut impl FnMut(&str) -> i32) -> String {
    if measure(text) <= max_w {
        return text.to_string();
    }
    let mut out = String::new();
    for ch in text.chars() {
        let candidate = format!("{out}{ch}");
        if measure(&format!("{candidate}…")) > max_w {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    out
}

pub(crate) fn panel(p: &mut Painter, x: i32, y: i32, w: i32, h: i32) {
    p.fill_round_rect(x, y, w, h, theme::RADIUS_PANEL, theme::panel());
    p.stroke_round_rect(x, y, w, h, theme::RADIUS_PANEL, theme::line2());
}
