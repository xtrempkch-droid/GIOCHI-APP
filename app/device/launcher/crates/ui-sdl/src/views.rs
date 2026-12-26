//! Desenho das telas e coleta de áreas tocáveis.
//!
//! Cada função desenha e, quando um elemento é interativo, registra seu
//! retângulo num [`Layout`]. É assim que o toque funciona sem duplicar
//! geometria: quem desenha sabe onde o elemento está, então é quem registra.
//! Separar "desenhar" de "calcular posições" seria a receita para os dois
//! saírem de sincronia.

use giochi_launcher_core::idioma::{self, Chave, Idioma};
use giochi_launcher_core::state::{
    settings_ajustavel, Filter, Overlay, Tab, KEYBOARD, KEYBOARD_COLS, QUICK_SETTINGS_ROWS,
    SETTINGS_CATEGORIES,
};
use giochi_launcher_core::State;
use giochi_launcher_core::Zone;
use sdl2::rect::Rect;

use crate::draw::{Clip, Painter};
use crate::theme;

/// Medidas do layout para o painel atual, **em proporção**.
///
/// # Por que isto existe
///
/// O layout era escrito em coordenadas fixas de 1280×720. Num painel 640×480 o
/// SDL escalava 0,5 e `F_TINY` (9 px) virava **4,5 px** — ilegível. Medido no
/// X35H: o texto saía com metade do tamanho do X55.
///
/// Agora o espaço de projeto é o painel (ver `draw::projecao`), então a escala é
/// sempre 1,0 e as fontes mantêm o tamanho em pixels. Em troca, as posições
/// precisam ser calculadas: é o que esta struct faz.
///
/// Os números continuam sendo **os mesmos do desenho em 1280×720** — mudam por
/// proporção, não por gosto. Num painel 1280×720 o resultado é idêntico ao
/// anterior, o que permite conferir a mudança comparando frames.
#[derive(Clone, Copy, Debug)]
pub struct Moldura {
    pub w: i32,
    pub h: i32,
    /// Escala em relação ao desenho de referência (1280×720).
    pub k: f32,
    /// Margem lateral confortável.
    pub safe_x: i32,
    /// Largura útil entre as margens.
    pub safe_w: i32,
    /// Topo da área de conteúdo (abaixo da barra superior).
    pub top: i32,
    /// Altura da área de conteúdo (entre a barra e o rodapé).
    pub main_h: i32,
    /// Y do rodapé.
    pub foot_y: i32,
    pub pad: i32,
    /// Painel pequeno o bastante para o desenho de 1280×720 não caber por
    /// proporção: as telas trocam para a variante densa.
    ///
    /// O corte é por **pixels de device**, não por proporção: 640×480 e 800×600
    /// são painéis onde o texto de 13 px ocupa fração grande da tela e onde
    /// mostrar três cartões lado a lado deixa cada um com menos de 90 px úteis.
    pub compacto: bool,
}

impl Moldura {
    pub fn de(p: &Painter) -> Self {
        let (w, h) = p.logical_size();
        let (w, h) = (w as i32, h as i32);
        // A referência é 1280×720. `k` escala espessuras e raios (o que não dá
        // para fazer só por proporção de largura/altura).
        let k = (w as f32 / 1280.0).min(h as f32 / 720.0);
        // As barras **não** escalam. O conteúdo delas é texto e área de toque em
        // pixels de device (chip de 36 px, ícone de 14 px), então encolhê-las
        // pela densidade fazia o chip vazar da barra e o rodapé sair pela borda
        // de baixo: medido em 640×480, o rodapé desenhava até y=484 num painel
        // de 480. Elas reservam a altura do projeto em qualquer painel.
        let barra = theme::TOPBAR_H;
        let rodape = theme::FOOTER_H;
        let margem = (theme::SAFE_X as f32 * k).round() as i32;
        let top = barra;
        let main_h = (h - barra - rodape).max(1);
        Self {
            w,
            h,
            k,
            safe_x: margem,
            safe_w: (w - margem * 2).max(1),
            top,
            main_h,
            foot_y: barra + main_h,
            pad: (12.0 * k).round().max(4.0) as i32,
            compacto: w < 900 || h < 560,
        }
    }

    /// Escala um comprimento do desenho de referência.
    pub fn e(&self, v: i32) -> i32 {
        (v as f32 * self.k).round() as i32
    }

    /// X para centralizar uma caixa de largura `w`.
    pub fn centro(&self, w: i32) -> i32 {
        (self.w - w) / 2
    }
}

pub const LIB_PAGE: usize = 8;

/// Reexportado do núcleo: existe **uma** implementação.
///
/// Estava aqui, e o núcleo tinha outra ideia do arranjo (4 colunas fixas) — o
/// desenho escolhia 2×2 e a navegação andava como se fossem 4. Ver
/// [`giochi_launcher_core::Grade`].
pub use giochi_launcher_core::grade_para;

/// Ação disparada por um toque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Tab(Tab),
    Filter(Filter),
    Carousel(usize),
    Game(usize),
    App(usize),
    SettingsCat(usize),
    /// Linha do painel de configurações.
    SettingsRow(usize),
    /// Rede Wi-Fi na lista (o último índice é "procurar").
    WifiNet(usize),
    /// Tecla do teclado de senha.
    PasswordKey(usize),
    /// Botão "Conectar" do teclado de senha.
    PasswordConfirm,
    /// Idioma na lista de boas-vindas.
    Idioma(usize),
    /// Dispositivo Bluetooth na lista.
    BtDevice(usize),
    QsRow(usize),
    QsButton(u8),
    DetailButton(usize),
    PowerButton(usize),
    AvisoOk,
    Key(usize),
    Result(usize),
    PowerTap,
}

/// Áreas tocáveis do quadro atual.
#[derive(Default)]
pub struct Layout {
    pub hits: Vec<(Rect, Hit)>,
    /// Arranjo da grade de jogos deste quadro.
    ///
    /// O desenho é quem sabe quantas colunas cabem — depende de geometria e de
    /// métrica de fonte. A navegação precisa do mesmo número para o d-pad
    /// seguir a grade que está na tela, então o valor é publicado aqui e o
    /// `App` o copia para o estado. Sem isso havia duas verdades: 4 colunas na
    /// navegação e 2×2 no desenho.
    pub grade_biblioteca: Option<giochi_launcher_core::Grade>,
    /// Idem para a aba Apps.
    pub grade_apps: Option<giochi_launcher_core::Grade>,
}

impl Layout {
    pub fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        self.hits
            .iter()
            .find(|(rect, _)| {
                x >= rect.x()
                    && y >= rect.y()
                    && x < rect.x() + rect.width() as i32
                    && y < rect.y() + rect.height() as i32
            })
            .map(|(_, hit)| *hit)
    }
}


// `#[path]` explícito porque este arquivo é **incluído por caminho** no Star
// Dust (`#[path = ".../views.rs"] mod views;`). Sem o prefixo, o `mod chrome;`
// seria procurado em `src/chrome.rs` — ao lado do `views.rs` — em vez de em
// `src/views/chrome.rs`, e o Star Dust deixaria de compilar. O caminho é
// relativo ao diretório **deste** arquivo nos dois casos.
#[path = "views/chrome.rs"]
mod chrome;
#[path = "views/overlays.rs"]
mod overlays;
#[path = "views/semfio.rs"]
mod semfio;
#[path = "views/telas.rs"]
mod telas;
/// O carrossel 3D (modo `Tridimensional`). Ver o topo do módulo para o motivo
/// de ele ser desenhado pelo pintor atual e não pelo `RenderContext3D`.
#[path = "views/carrossel3d.rs"]
pub(crate) mod carrossel3d;

pub(crate) use chrome::*;
pub(crate) use overlays::*;
pub(crate) use semfio::*;
pub(crate) use telas::*;

/// A Home: 3D quando escolhido, cartões caso contrário.
///
/// A escolha é **da tela**, não de quem chama: existem três chamadores (o
/// laço, as capturas de `--tela` e o Star Dust) e um deles esquecer de
/// perguntar seria um modo que aparece num lugar e não no outro.
pub(crate) fn home(p: &mut Painter, state: &State, layout: &mut Layout) {
    if !carrossel3d::home(p, state, layout) {
        home_cartoes(p, state, layout);
    }
}

/// Extensão local para rótulos que não existem no núcleo.
trait GameLabel {
    fn year_label(&self) -> String;
    fn play_label(&self, idioma: Idioma) -> String;
}

impl GameLabel for giochi_launcher_core::Game {
    fn year_label(&self) -> String {
        // O ano vem do catálogo. Já foi `#{:03}` com o id: o cartão mostrava
        // `Spacewar • Ação • #002`, que é o índice do cartão e não informação
        // nenhuma — o usuário viu na tela e perguntou o que era. Um número
        // interno não pode aparecer como se fosse dado do jogo.
        if self.year > 0 {
            self.year.to_string()
        } else {
            "—".to_string()
        }
    }

    fn play_label(&self, idioma: Idioma) -> String {
        if self.hours > 0.0 {
            format!("{:.1}h", self.hours)
        } else {
            idioma::texto(idioma, Chave::GameNeverPlayed).to_string()
        }
    }
}




#[cfg(test)]
mod tests {
    use super::{formatar_relogio, grade_para};

    fn chaves(state: &giochi_launcher_core::State) -> Vec<&'static str> {
        super::dicas(state).iter().map(|(k, _)| *k).collect()
    }

    /// O relógio é o que fazia a comparação de quadros reprovar 99,9 %.
    ///
    /// Aparelho sem NTP fica horas atrás do PC; os quatro dígitos do relógio
    /// diferiam e o portão acusava divergência em todas as telas. `formatar_`
    /// `relogio` é a parte pura — `GIOCHI_HORA_FIXA` (lida em `current_clock`)
    /// é o que congela os dois lados.
    #[test]
    fn relogio_formata_hh_mm() {
        assert_eq!(formatar_relogio(0), "00:00");
        assert_eq!(formatar_relogio(59), "00:00");
        assert_eq!(formatar_relogio(60), "00:01");
        // 2026-11-09 03:44 UTC (o instante medido no PC nesta rodada)
        assert_eq!(formatar_relogio(1_794_195_840), "03:44");
        // vira o dia, e a hora volta a zero em vez de mostrar 24
        assert_eq!(formatar_relogio(86_400), "00:00");
        assert_eq!(formatar_relogio(23 * 3600 + 59 * 60), "23:59");
    }

    /// O rodapé só pode anunciar o gatilho onde ele faz alguma coisa.
    ///
    /// O rodapé já mentiu duas vezes (`A — Jogar` que não iniciava, `Jogar` na
    /// Biblioteca onde `A` abre a ficha). Anunciar "L2/R2" numa aba sem sub-aba
    /// seria a terceira — e o usuário apertaria a tecla sem retorno nenhum.
    #[test]
    fn rodape_so_anuncia_gatilho_onde_ele_age() {
        use giochi_launcher_core::{State, Tab};

        let state = State::new(Vec::new(), Vec::new());

        for tab in [Tab::Library, Tab::Settings] {
            let s = State { tab, ..state.clone() };
            assert!(
                chaves(&s).contains(&"L2/R2"),
                "{tab:?} tem sub-abas e o rodapé precisa dizer qual tecla as troca"
            );
        }

        for tab in [Tab::Home, Tab::Apps] {
            let s = State { tab, ..state.clone() };
            assert!(
                !chaves(&s).contains(&"L2/R2"),
                "{tab:?} não tem sub-abas: anunciar o gatilho seria promessa vazia"
            );
        }
    }

    /// `A` só é anunciado como "Jogar" na Home, que é a única aba onde ele inicia.
    ///
    /// A comparação é com a **chave traduzida**, não com um texto: o padrão do
    /// aparelho é inglês e o usuário pode estar em qualquer um dos dez idiomas.
    /// Amarrar o teste a "Jogar" reprovaria as dez traduções sem que a regra
    /// tivesse mudado.
    #[test]
    fn rodape_nao_promete_jogar_onde_a_apenas_abre() {
        use giochi_launcher_core::idioma::{texto, Chave};
        use giochi_launcher_core::{Idioma, State, Tab};

        let base = State::new(Vec::new(), Vec::new());
        let acao = |tab: Tab, idioma: Idioma| {
            let mut s = State { tab, ..base.clone() };
            s.settings.idioma = idioma;
            super::dicas(&s)
                .iter()
                .find(|(k, _)| *k == "A")
                .map(|(_, v)| v.to_string())
        };

        for idioma in [Idioma::En, Idioma::Pt, Idioma::Zh] {
            assert_eq!(
                acao(Tab::Home, idioma).as_deref(),
                Some(texto(idioma, Chave::HintPlay)),
                "na Home o A inicia: {}",
                idioma.nome()
            );
            assert_eq!(
                acao(Tab::Library, idioma).as_deref(),
                Some(texto(idioma, Chave::HintOpen)),
                "na Biblioteca o A abre a ficha: {}",
                idioma.nome()
            );
            assert_eq!(
                acao(Tab::Apps, idioma),
                None,
                "nos Apps o A não faz nada ({})",
                idioma.nome()
            );
        }
    }

    /// A linha do idioma mostra o idioma **escolhido**, no idioma da interface.
    ///
    /// É o que o dono pediu: a opção de trocar o idioma mora onde se troca o
    /// tema. Se a linha mostrasse `Idioma: Idioma` (rótulo traduzido, valor não)
    /// o usuário que não lê o idioma atual não teria como saber onde está.
    #[test]
    fn linha_de_idioma_mostra_o_idioma_escolhido() {
        use giochi_launcher_core::{Idioma, State};

        let base = State::new(Vec::new(), Vec::new());
        let linha = |idioma: Idioma| {
            let mut s = State { ..base.clone() };
            s.settings.idioma = idioma;
            super::linhas_da_categoria("appearance", &s)
        };

        let pt = linha(Idioma::Pt);
        assert_eq!(pt.len(), 4, "tema, idioma, escala e carrossel");
        assert_eq!(pt[0].0, "Tema");
        assert_eq!(pt[0].1, "Giochi Dark", "nome do tema não se traduz");
        assert_eq!(pt[1].0, "Idioma");
        assert_eq!(pt[1].1, "Português", "o valor é o nome no próprio idioma");

        // Em chinês, o rótulo muda e o valor continua sendo o nome nativo.
        let zh = linha(Idioma::Zh);
        assert_eq!(zh[1].0, "语言");
        assert_eq!(zh[1].1, "中文");

        // O inglês é o padrão comercial: quem não escolheu nada cai aqui.
        let en = linha(Idioma::En);
        assert_eq!(en[1].0, "Language");
        assert_eq!(en[1].1, "English");
    }

    /// As linhas novas mostram o valor escolhido no idioma da interface.
    #[test]
    fn linha_do_carrossel_e_do_driver_mostram_a_escolha() {
        use giochi_launcher_core::state::{CarrosselHome, DriverVideo};
        use giochi_launcher_core::{Idioma, State};

        let mut s = State::new(Vec::new(), Vec::new());
        s.settings.idioma = Idioma::Pt;
        s.settings.home_carrossel = CarrosselHome::MaisJogados;
        s.settings.driver_video = DriverVideo::PanfrostExperimental;

        let ap = super::linhas_da_categoria("appearance", &s);
        assert_eq!(ap[3].0, "Carrossel");
        assert_eq!(ap[3].1, "Mais jogados");

        let sis = super::linhas_da_categoria("system", &s);
        assert_eq!(sis[2].0, "Driver de vídeo");
        assert_eq!(sis[2].1, "Panfrost (experimental)");
        assert_eq!(sis[3].0, "Modo USB");
        assert_eq!(sis[3].1, "Dispositivo (RNDIS)", "valor padrão do modo USB");
    }

    /// A linha da escala continua sendo informativa, e não um ajuste.
    #[test]
    fn linha_de_escala_declara_que_acompanha_o_painel() {
        use giochi_launcher_core::State;

        let s = State::new(Vec::new(), Vec::new());
        let linhas = super::linhas_da_categoria("appearance", &s);
        assert_eq!(linhas[2].0, "Scale");
        assert_eq!(linhas[2].1, "follows the panel");
    }

    /// O núcleo e o desenho precisam concordar sobre quantas linhas a categoria
    /// tem.
    ///
    /// Divergir não dá erro em lugar nenhum: o foco simplesmente para antes da
    /// última linha, ou anda por uma linha que não existe. É a mesma classe de
    /// erro do carrossel dessincronizado — dois lugares descrevendo a mesma
    /// lista. Este teste é o elo que faltava entre `views::linhas_da_categoria`
    /// e `state::settings_rows`.
    #[test]
    fn foco_e_desenho_concordam_no_numero_de_linhas() {
        use giochi_launcher_core::{settings_rows, State, SETTINGS_CATEGORIES};

        let state = State::new(Vec::new(), Vec::new());
        for (i, categoria) in SETTINGS_CATEGORIES.iter().enumerate() {
            let desenhadas = super::linhas_da_categoria(categoria, &state).len();
            assert_eq!(
                desenhadas,
                settings_rows(i),
                "categoria {categoria} (índice {i}): o desenho tem {desenhadas}                  linha(s) e o foco permite {}",
                settings_rows(i)
            );
        }
    }

    /// As escolhas medidas nos painéis que existem de fato.
    ///
    /// 640×480 e 1280×720 são aparelhos reais (X35H e X55); os números aqui são
    /// os que o app desenha, não exemplos inventados.
    #[test]
    fn grade_de_quatro_itens_usa_duas_colunas() {
        // Área útil medida no X35H: safe_w 480 menos 12 de padding, 377 de altura.
        assert_eq!(grade_para(4, 468, 377, 5), (2, 2));
        // E no X55, 936×538: 4 colunas por 1 linha deixariam a célula em pé.
        assert_eq!(grade_para(4, 936, 538, 9), (2, 2));
    }

    #[test]
    fn grade_de_oito_itens_mantem_quatro_colunas_no_painel_grande() {
        assert_eq!(grade_para(8, 936, 538, 9), (4, 2));
    }

    #[test]
    fn grade_de_tres_itens_nao_deixa_coluna_sobrando() {
        assert_eq!(grade_para(3, 468, 413, 5), (2, 2));
    }

    /// A célula precisa caber um título: uma tira de 30 px de largura tem área,
    /// mas não serve. `grade_para` recusa proporções fora de 0,62..2,2.
    #[test]
    fn grade_nunca_escolhe_celula_em_tira() {
        for itens in 1..=12 {
            for (w, h) in [(468, 377), (936, 538), (600, 300), (300, 400)] {
                let (cols, rows) = grade_para(itens, w, h, 5);
                let cw = (w - 5 * (cols - 1)) / cols;
                let ch = (h - 5 * (rows - 1)) / rows;
                assert!(cols >= 1 && rows >= 1, "grade vazia para {itens} itens");
                assert!(
                    (cols * rows) as usize >= itens,
                    "{itens} itens não cabem em {cols}x{rows}"
                );
                let aspecto = cw as f32 / ch as f32;
                if itens > 1 {
                    assert!(
                        (0.62..=2.2).contains(&aspecto) || cols == 1,
                        "célula {cw}x{ch} (aspecto {aspecto:.2}) para {itens} itens"
                    );
                }
            }
        }
    }

    /// Um item só não tem com o que comparar: a grade degenera para 1×1.
    #[test]
    fn grade_de_um_item_ocupa_tudo() {
        assert_eq!(grade_para(1, 468, 377, 5), (1, 1));
    }

    /// O rótulo de ano é do **jogo**, não do cartão.
    ///
    /// Já esteve errado: `year_label` devolvia `#{:03}` com o id e o cartão
    /// mostrava `Spacewar • Ação • #002`. Lido na tela do X35H, isso passa por
    /// informação do jogo — o usuário perguntou o que era. Índice interno não
    /// pode chegar ao desenho.
    #[test]
    fn ano_do_jogo_nao_e_o_indice_do_cartao() {
        use super::GameLabel;
        use giochi_launcher_core::Game;

        let g = Game::new(7, "Spacewar", "Ação", 0.0, "nunca", false).com_ano(1962);
        assert_eq!(g.year_label(), "1962");
        assert_ne!(g.year_label(), "#007");

        // Sem ano no catálogo a UI diz que não sabe; não inventa número.
        let sem_ano = Game::new(7, "Spacewar", "Ação", 0.0, "nunca", false);
        assert_eq!(sem_ano.year_label(), "—");
    }
}

