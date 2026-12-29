//! Idioma da interface: os dez do site, com inglês como padrão comercial.
//!
//! ## Por que os mesmos dez do site
//!
//! O site (`GIOCHI-OS`, `scripts/lib/i18n.mjs`) já é publicado nos dez idiomas
//! mais falados por número total de falantes (Ethnologue): inglês, chinês,
//! hindi, espanhol, francês, árabe, bengali, português, russo e urdu. Um
//! launcher com outra lista obrigaria a mesma pessoa a aprender duas listas, e
//! o idioma que ela escolheu na página não estaria no aparelho. A ordem também
//! é a do site, pelo mesmo motivo.
//!
//! ## Por que o padrão é inglês
//!
//! É o único dos dez que a maioria dos compradores de fora consegue ler sem ter
//! escolhido nada. Quem abre o aparelho pela primeira vez recebe a tela de
//! boas-vindas com a escolha; quem não escolher (ou apertar `B`) fica em inglês,
//! que é o padrão comercial do produto — e não o português de quem escreveu o
//! código.
//!
//! ## Por que uma tabela, e não dez `match`
//!
//! As traduções ficam **lado a lado**, uma linha por chave: quem revisa um
//! idioma vê a frase e a original na mesma linha. A completude não fica
//! dependendo de disciplina porque é verificada por dois testes:
//!
//! 1. `toda_chave_da_tabela_bate_com_o_enum` — a linha `i` da tabela é a
//!    chave `i` do enum (o `#[repr(usize)]` faz o índice da chave ser o próprio
//!    discriminante, então a consulta é `O(1)` e uma linha fora de ordem é
//!    reprovada em vez de traduzir a frase errada);
//! 2. `nenhum_texto_vazio` — nenhuma das dez colunas de nenhuma chave está
//!    vazia. Sem isto, "esqueci o urdu desta linha" apareceria como um rótulo
//!    em branco na tela, que é o mesmo defeito do `—` que nunca chega.
//!
//! ## O que este módulo **não** resolve: desenho de texto
//!
//! Ele diz *qual* frase mostrar. Quem desenha é o `ui-sdl`, e ali há duas
//! limitações medidas, ambas declaradas em `docs/idiomas.md`:
//!
//! - **fonte**: o `DejaVuSans.ttf` do aparelho não tem glifos de chinês,
//!   devanágari nem bengali. O `draw.rs` monta uma cadeia de fontes por idioma e
//!   escolhe, por string, a primeira que cobre todos os caracteres;
//! - **bidi/shaping**: o `SDL2_ttf` sem HarfBuzz não junta letras árabes nem
//!   aplica direção direita-para-esquerda. Árabe e urdu aparecem com letras
//!   isoladas e na ordem do código. `Dir::Rtl` está registrado aqui para quando
//!   o desenho souber usar, e o `App` avisa no log ao abrir num idioma RTL —
//!   declarar o que não está pronto é melhor que fingir que está.

/// Declara as chaves e a lista `TODAS` a partir de uma linha por chave.
macro_rules! chaves {
    ($($variante:ident => $chave:literal),* $(,)?) => {
        /// Chave de texto da interface.
        ///
        /// `#[repr(usize)]` de propósito: sem discriminante explícito, o índice
        /// da variante **é** a ordem de declaração, e a tabela de traduções pode
        /// ser consultada por índice em vez de por busca linear. Ver o teste
        /// `toda_chave_da_tabela_bate_com_o_enum`.
        #[repr(usize)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Chave {
            $($variante),*
        }

        impl Chave {
            /// Todas as chaves, na ordem da declaração.
            pub const TODAS: &'static [Chave] = &[$(Chave::$variante),*];

            /// Identificador estável da chave, como aparece na tabela.
            pub fn id(self) -> &'static str {
                match self {
                    $(Chave::$variante => $chave),*
                }
            }

            /// Posição na tabela. É o discriminante, por causa do `repr`.
            pub const fn indice(self) -> usize {
                self as usize
            }
        }
    };
}

chaves! {
    TabHome => "tab.home",
    TabLibrary => "tab.library",
    TabApps => "tab.apps",
    TabSettings => "tab.settings",

    HintNavigate => "hint.navigate",
    HintSelect => "hint.select",
    HintBack => "hint.back",
    HintAdjust => "hint.adjust",
    HintClose => "hint.close",
    HintAction => "hint.action",
    HintConfirm => "hint.confirm",
    HintCancel => "hint.cancel",
    HintConnect => "hint.connect",
    HintNetwork => "hint.network",
    HintType => "hint.type",
    HintShow => "hint.show",
    HintPair => "hint.pair",
    HintDevice => "hint.device",
    HintEnter => "hint.enter",
    HintCategory => "hint.category",
    HintTab => "hint.tab",
    HintQuick => "hint.quick",
    HintCategories => "hint.categories",
    HintOpen => "hint.open",
    HintPlay => "hint.play",
    HintDetails => "hint.details",
    HintSearch => "hint.search",
    HintFilter => "hint.filter",
    HintChoose => "hint.choose",

    HomeEmptyTitle => "home.empty.title",
    HomeEmptyHint => "home.empty.hint",
    HomePlay => "home.play",
    LibraryTitle => "library.title",
    LibraryEmpty => "library.empty",
    AppsEmptyTitle => "apps.empty.title",
    AppsEmptyHint => "apps.empty.hint",

    FilterAll => "filter.all",
    FilterFavorites => "filter.favorites",
    FilterRecent => "filter.recent",

    PerfEco => "perf.eco",
    PerfBalanced => "perf.balanced",
    PerfBoost => "perf.boost",

    SetAppearance => "set.appearance",
    SetSound => "set.sound",
    SetNetwork => "set.network",
    SetController => "set.controller",
    SetSystem => "set.system",
    SetAbout => "set.about",

    SetTheme => "set.theme",
    SetLanguage => "set.language",
    SetScale => "set.scale",
    SetScaleValue => "set.scale.value",
    SetVolume => "set.volume",
    SetOutput => "set.output",
    SetOutputValue => "set.output.value",
    Wifi => "wifi",
    Bluetooth => "bluetooth",
    SetNoRadio => "set.no_radio",
    SetNotConnected => "set.not_connected",
    SetVersion => "set.version",
    SetPerformance => "set.performance",

    CtrlConfirm => "ctrl.confirm",
    CtrlBack => "ctrl.back",
    CtrlDetails => "ctrl.details",
    CtrlSearch => "ctrl.search",
    CtrlSwitchTab => "ctrl.switch_tab",
    CtrlQuick => "ctrl.quick",
    CtrlPower => "ctrl.power",
    CtrlTest => "ctrl.test",

    AboutLine1 => "about.1",
    AboutLine2 => "about.2",
    AboutLine3 => "about.3",
    AboutLine4 => "about.4",
    AboutLine5 => "about.5",

    QuickTitle => "quick.title",
    QuickVolume => "quick.volume",
    QuickBrightness => "quick.brightness",
    QuickHud => "quick.hud",

    PowerTitle => "power.title",
    PowerSub => "power.sub",
    PowerSuspend => "power.suspend",
    PowerRestart => "power.restart",
    PowerShutdown => "power.shutdown",
    PowerCancel => "power.cancel",

    SearchPlaceholder => "search.placeholder",
    SearchEmpty => "search.empty",
    SearchResults => "search.results",
    SearchSpace => "search.space",

    DetailYear => "detail.year",
    DetailHours => "detail.hours",
    DetailLast => "detail.last",
    DetailFavorite => "detail.favorite",
    DetailYes => "detail.yes",
    DetailFavoriteAdd => "detail.favorite_add",
    DetailFavoriteRemove => "detail.favorite_remove",
    DetailOptions => "detail.options",

    GameNeverPlayed => "game.never_played",

    WifiConnected => "wifi.connected",
    WifiSaved => "wifi.saved",
    WifiOpen => "wifi.open",
    WifiNoRadioFooter => "wifi.no_radio.footer",
    WifiNoRadioEmpty => "wifi.no_radio.empty",
    WifiScanning => "wifi.scanning",
    WifiNone => "wifi.none",
    WifiNoneEmpty => "wifi.none.empty",
    WifiFound => "wifi.found",
    WifiScanAction => "wifi.scan_action",
    InternetNone => "internet.none",

    BtConnected => "bt.connected",
    BtPaired => "bt.paired",
    BtNoRadioFooter => "bt.no_radio.footer",
    BtNoRadioEmpty => "bt.no_radio.empty",
    BtScanning => "bt.scanning",
    BtNone => "bt.none",
    BtNoneEmpty => "bt.none.empty",
    BtFound => "bt.found",
    BtScanAction => "bt.scan_action",

    ScanAgain => "scan.again",
    ScanningShort => "scanning.short",
    ErrorPrefix => "error.prefix",

    PasswordTitle => "password.title",
    PasswordConnect => "password.connect",
    PasswordConnectEmpty => "password.connect_empty",

    ScreenSleep => "screen.sleep",
    ScreenOff => "screen.off",
    ScreenOffRestart => "screen.off.restart",
    ScreenReboot => "screen.reboot",
    PowerFailTitle => "power.fail.title",
    PowerFailHold => "power.fail.hold",
    PowerFailOk => "power.fail.ok",

    ToastConnected => "toast.connected",
    ToastConnecting => "toast.connecting",
    ToastNotSaved => "toast.not_saved",
    ToastPaired => "toast.paired",
    ToastOpening => "toast.opening",
    ToastStarting => "toast.starting",
    ToastVolume => "toast.volume",
    ToastThemeSingle => "toast.theme_single",
    ToastScaleFollows => "toast.scale_follows",
    ToastLanguage => "toast.language",
    ToastUseArrows => "toast.use_arrows",
    ToastGameOptions => "toast.game_options",

    WelcomeTitle => "welcome.title",
    WelcomeLede => "welcome.lede",
    WelcomeConfirm => "welcome.confirm",
    WelcomeEnglishDefault => "welcome.english_default",

    SetCarousel => "set.carousel",
    CarrosselRecentes => "carousel.recent",
    CarrosselMaisJogados => "carousel.most_played",
    SetVideoDriver => "set.video_driver",
    DriverPanfrost => "driver.panfrost",
    DriverLibMali => "driver.libmali",
    RestartTitle => "restart.title",
    RestartBody => "restart.body",
    RestartOk => "restart.ok",
    SetUsbMode => "set.usb_mode",
    UsbRndis => "usb.rndis",
    UsbEcm => "usb.ecm",
    UsbHost => "usb.host",
    UsbMassStorage => "usb.mass_storage",
    UsbOff => "usb.off",
    ToastUsbMode => "toast.usb_mode",
    ToastUsbError => "toast.usb_error",
    ToastDriverIndisponivel => "toast.driver_unavailable",

    // ── atualização do sistema (OTA) ─────────────────────────
    SetUpdate => "set.update",
    UpdateCheck => "update.check",
    UpdateChecking => "update.checking",
    UpdateDownloading => "update.downloading",
    UpdateApplying => "update.applying",
    UpdateUpToDate => "update.up_to_date",
    UpdateAvailable => "update.available",
    UpdateUnavailable => "update.unavailable",
    UpdateTitle => "update.title",
    UpdateBody => "update.body",
    UpdateConfirm => "update.confirm",
    UpdateNoNetwork => "update.no_network",
    UpdateNoClock => "update.no_clock",
    ToastUpdateNone => "toast.update_none",
    ToastUpdateError => "toast.update_error",
    ToastUpdateRestarting => "toast.update_restarting",
}

/// Direção de escrita.
///
/// Registrada porque é fato do idioma, não decoração: quem desenha precisa
/// saber para onde ancorar o texto no dia em que o desenho souber espelhar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Ltr,
    Rtl,
}

/// Idioma da interface.
///
/// `Default` é **inglês**: é o padrão comercial do produto e o que a tela de
/// boas-vindas oferece já selecionado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Idioma {
    #[default]
    En = 0,
    Zh = 1,
    Hi = 2,
    Es = 3,
    Fr = 4,
    Ar = 5,
    Bn = 6,
    Pt = 7,
    Ru = 8,
    Ur = 9,
}

impl Idioma {
    /// Os dez idiomas, na ordem do site.
    pub const TODOS: [Idioma; 10] = [
        Idioma::En,
        Idioma::Zh,
        Idioma::Hi,
        Idioma::Es,
        Idioma::Fr,
        Idioma::Ar,
        Idioma::Bn,
        Idioma::Pt,
        Idioma::Ru,
        Idioma::Ur,
    ];

    /// Idioma com que o aparelho nasce: inglês.
    pub const PADRAO: Idioma = Idioma::En;

    /// Posição na tabela de traduções. É o discriminante.
    pub const fn indice(self) -> usize {
        self as usize
    }

    /// Código curto, igual ao do site (`en`, `zh`, …). É o que vai para o
    /// arquivo `/user/.config/giochi/language`.
    pub const fn codigo(self) -> &'static str {
        match self {
            Idioma::En => "en",
            Idioma::Zh => "zh",
            Idioma::Hi => "hi",
            Idioma::Es => "es",
            Idioma::Fr => "fr",
            Idioma::Ar => "ar",
            Idioma::Bn => "bn",
            Idioma::Pt => "pt",
            Idioma::Ru => "ru",
            Idioma::Ur => "ur",
        }
    }

    /// Nome do idioma **no próprio idioma**. É o que a lista mostra: quem procura
    /// o seu idioma procura o próprio alfabeto, não "Chinese (Mandarin)".
    pub const fn nome_proprio(self) -> &'static str {
        match self {
            Idioma::En => "English",
            Idioma::Zh => "中文",
            Idioma::Hi => "हिन्दी",
            Idioma::Es => "Español",
            Idioma::Fr => "Français",
            Idioma::Ar => "العربية",
            Idioma::Bn => "বাংলা",
            Idioma::Pt => "Português",
            Idioma::Ru => "Русский",
            Idioma::Ur => "اردو",
        }
    }

    /// Nome em inglês, para log e documentação.
    pub const fn nome(self) -> &'static str {
        match self {
            Idioma::En => "English",
            Idioma::Zh => "Chinese (Mandarin)",
            Idioma::Hi => "Hindi",
            Idioma::Es => "Spanish",
            Idioma::Fr => "French",
            Idioma::Ar => "Arabic",
            Idioma::Bn => "Bengali",
            Idioma::Pt => "Portuguese",
            Idioma::Ru => "Russian",
            Idioma::Ur => "Urdu",
        }
    }

    /// Etiqueta BCP-47, a mesma do site.
    pub const fn bcp47(self) -> &'static str {
        match self {
            Idioma::En => "en",
            Idioma::Zh => "zh-CN",
            Idioma::Hi => "hi",
            Idioma::Es => "es",
            Idioma::Fr => "fr",
            Idioma::Ar => "ar",
            Idioma::Bn => "bn",
            Idioma::Pt => "pt-BR",
            Idioma::Ru => "ru",
            Idioma::Ur => "ur",
        }
    }

    pub const fn dir(self) -> Dir {
        match self {
            Idioma::Ar | Idioma::Ur => Dir::Rtl,
            _ => Dir::Ltr,
        }
    }

    /// Idioma a partir do código gravado no arquivo. Aceita o código curto e a
    /// etiqueta BCP-47 inteira (`pt-BR`), porque as duas aparecem em
    /// configuração escrita à mão.
    pub fn de_codigo(codigo: &str) -> Option<Idioma> {
        let codigo = codigo.trim().to_ascii_lowercase();
        let base = codigo.split(['-', '_']).next().unwrap_or("");
        Idioma::TODOS
            .iter()
            .copied()
            .find(|i| i.codigo() == base || i.bcp47().to_ascii_lowercase() == codigo)
    }

    pub fn proximo(self) -> Idioma {
        let i = (self.indice() + 1) % Idioma::TODOS.len();
        Idioma::TODOS[i]
    }

    pub fn anterior(self) -> Idioma {
        let i = (self.indice() + Idioma::TODOS.len() - 1) % Idioma::TODOS.len();
        Idioma::TODOS[i]
    }

    /// Amostra da escrita do idioma, para **medir** cobertura de fonte.
    ///
    /// Não é texto de interface: são caracteres que obrigatoriamente precisam
    /// de glifo na escrita deste idioma (nome próprio, dígito, letra). Serve a
    /// `--fontes` responder "este aparelho desenha este idioma?" medindo, e não
    /// deduzindo do tamanho da lista de fontes — a inferência errava justamente
    /// no caso mais comum: o português, cuja escrita o DejaVu cobre, recebia o
    /// veredito "pode sair com glifo faltando".
    pub const fn amostra(self) -> &'static str {
        match self {
            Idioma::En => "Giochi 0123",
            Idioma::Es => "Giochi añ 0123",
            Idioma::Fr => "Giochi éàç 0123",
            Idioma::Pt => "Giochi ãõç 0123",
            Idioma::Ru => "Гиочи 0123",
            Idioma::Ar => "جيوچي ٠١٢٣",
            Idioma::Ur => "گیوچی ٠١٢٣",
            Idioma::Hi => "गियोची ०१२३",
            Idioma::Bn => "গিওচি ০১২৩",
            Idioma::Zh => "吉欧奇 0123",
        }
    }

    /// Famílias de fonte que cobrem a escrita deste idioma, na ordem em que
    /// devem ser tentadas.
    ///
    /// São **nomes de arquivo**, não caminhos: onde procurar é assunto de quem
    /// desenha (`ui-sdl::draw`), que conhece as árvores do Buildroot e das
    /// distros. O núcleo só sabe qual escrita o idioma usa.
    ///
    /// A ordem importa e não é alfabética: a primeira da lista é a que desenha
    /// melhor o idioma, e as seguintes são o que costuma existir quando ela não
    /// está. `DejaVuSans.ttf` fecha todas — e é também o que aparece quando
    /// nenhuma das anteriores foi encontrada, ainda que sem os glifos.
    pub const fn fontes(self) -> &'static [&'static str] {
        match self {
            // Acentuação latina é coberta pelo DejaVu do aparelho.
            Idioma::En | Idioma::Es | Idioma::Fr | Idioma::Pt => &["DejaVuSans.ttf"],
            // Cirílico está no DejaVu; a Noto entra primeiro só por peso visual.
            Idioma::Ru => &["NotoSans-Regular.ttf", "DejaVuSans.ttf"],
            Idioma::Ar => &[
                "NotoNaskhArabic-Regular.ttf",
                "NotoSansArabic-Regular.ttf",
                "DejaVuSans.ttf",
            ],
            Idioma::Ur => &[
                "NotoNastaliqUrdu-Regular.ttf",
                "NotoNaskhArabic-Regular.ttf",
                "NotoSansArabic-Regular.ttf",
                "DejaVuSans.ttf",
            ],
            Idioma::Hi => &[
                "NotoSansDevanagari-Regular.ttf",
                "NotoSansDevanagariUI-Regular.ttf",
                "Lohit-Devanagari.ttf",
                "DejaVuSans.ttf",
            ],
            Idioma::Bn => &[
                "NotoSansBengali-Regular.ttf",
                "NotoSansBengaliUI-Regular.ttf",
                "Lohit-Bengali.ttf",
                "DejaVuSans.ttf",
            ],
            Idioma::Zh => &[
                "NotoSansCJK-Regular.ttc",
                "NotoSansCJKsc-Regular.otf",
                "NotoSansSC-Regular.otf",
                "wqy-zenhei.ttc",
                "wqy-microhei.ttc",
                "DejaVuSans.ttf",
            ],
        }
    }
}

/// Texto de uma chave no idioma pedido.
///
/// Nunca entra em pânico: uma tabela curta (erro de edição) devolve string
/// vazia em vez de derrubar o launcher — a tela fica sem um rótulo, e o teste
/// de completude acusa antes de chegar ao aparelho.
pub fn texto(idioma: Idioma, chave: Chave) -> &'static str {
    match TEXTOS.get(chave.indice()) {
        Some((_, colunas)) => colunas.get(idioma.indice()).copied().unwrap_or(""),
        None => "",
    }
}

/// Texto com um valor no lugar de `{}`.
///
/// Substituição literal em vez de `format!`: os textos traduzidos são dados, e
/// uma tradução com `{` solto viraria erro de formatação em tempo de execução.
pub fn texto_com(idioma: Idioma, chave: Chave, valor: &str) -> String {
    texto(idioma, chave).replacen("{}", valor, 1)
}

mod tabela;
pub use tabela::TEXTOS;

#[cfg(test)]
mod tests {
    use super::*;

    /// A linha `i` da tabela tem de ser a chave `i` do enum.
    ///
    /// A consulta é por índice (`Chave::indice()`), então uma linha inserida
    /// fora de ordem traduziria a frase errada **sem erro em lugar nenhum**:
    /// `Ajustes` apareceria onde devia estar `Idioma`. Este teste é o que
    /// transforma essa classe de defeito em build vermelho.
    #[test]
    fn toda_chave_da_tabela_bate_com_o_enum() {
        assert_eq!(
            TEXTOS.len(),
            Chave::TODAS.len(),
            "a tabela e o enum precisam ter o mesmo número de chaves"
        );
        for (i, chave) in Chave::TODAS.iter().enumerate() {
            assert_eq!(
                TEXTOS[i].0,
                chave.id(),
                "linha {i} da tabela é {:?} e a chave {i} do enum é {:?}",
                TEXTOS[i].0,
                chave.id()
            );
        }
    }

    /// Nenhuma tradução vazia, em nenhum dos dez idiomas.
    ///
    /// Um idioma em branco na tela não parece "faltou tradução": parece um
    /// rótulo que não carregou, e o usuário conclui que o app está quebrado.
    #[test]
    fn nenhum_texto_vazio() {
        for chave in Chave::TODAS {
            for idioma in Idioma::TODOS {
                let t = texto(idioma, *chave);
                assert!(
                    !t.trim().is_empty(),
                    "{} está vazio em {} ({})",
                    chave.id(),
                    idioma.nome(),
                    idioma.codigo()
                );
            }
        }
    }

    /// Os dez idiomas do site, na mesma ordem e com os mesmos códigos.
    #[test]
    fn os_dez_idiomas_sao_os_do_site() {
        let codigos: Vec<&str> = Idioma::TODOS.iter().map(|i| i.codigo()).collect();
        assert_eq!(
            codigos,
            vec!["en", "zh", "hi", "es", "fr", "ar", "bn", "pt", "ru", "ur"]
        );
        // O padrão do produto é inglês, e não o idioma de quem escreveu o app.
        assert_eq!(Idioma::default(), Idioma::En);
        assert_eq!(Idioma::PADRAO, Idioma::En);
    }

    /// O código do arquivo volta ao idioma certo, inclusive escrito à mão.
    #[test]
    fn codigo_do_arquivo_encontra_o_idioma() {
        assert_eq!(Idioma::de_codigo("pt"), Some(Idioma::Pt));
        assert_eq!(Idioma::de_codigo("pt-BR"), Some(Idioma::Pt));
        assert_eq!(Idioma::de_codigo(" PT_br "), Some(Idioma::Pt));
        assert_eq!(Idioma::de_codigo("zh-CN"), Some(Idioma::Zh));
        assert_eq!(Idioma::de_codigo("ur"), Some(Idioma::Ur));
        // Desconhecido não vira "o padrão" em silêncio: quem chama decide.
        assert_eq!(Idioma::de_codigo("tlh"), None);
        assert_eq!(Idioma::de_codigo(""), None);
    }

    /// `proximo`/`anterior` percorrem os dez e dão a volta.
    #[test]
    fn ciclo_dos_idiomas_da_a_volta_nos_dois_sentidos() {
        let mut i = Idioma::En;
        for _ in 0..Idioma::TODOS.len() {
            i = i.proximo();
        }
        assert_eq!(i, Idioma::En, "dez passos para a frente voltam ao começo");
        assert_eq!(Idioma::En.anterior(), Idioma::Ur, "para trás dá a volta");
        assert_eq!(Idioma::Ur.proximo(), Idioma::En);
    }

    /// Árabe e urdu são RTL — e o resto não é.
    #[test]
    fn rtl_esta_declarado() {
        assert_eq!(Idioma::Ar.dir(), Dir::Rtl);
        assert_eq!(Idioma::Ur.dir(), Dir::Rtl);
        for i in [Idioma::En, Idioma::Zh, Idioma::Hi, Idioma::Es, Idioma::Fr] {
            assert_eq!(i.dir(), Dir::Ltr);
        }
    }

    /// A amostra de cada idioma tem caracteres **próprios** da escrita, não só
    /// latinos.
    ///
    /// Se a amostra do chinês fosse "Giochi", o DejaVu a cobriria e `--fontes`
    /// diria "tem fonte" num aparelho que desenha quadradinhos. A regra que o
    /// teste afirma: os idiomas de escrita não-latina têm, na amostra, pelo
    /// menos um caractere fora do ASCII latino.
    #[test]
    fn a_amostra_usa_a_escrita_do_idioma() {
        for idioma in Idioma::TODOS {
            let amostra = idioma.amostra();
            assert!(!amostra.is_empty(), "{} sem amostra", idioma.nome());
            // Só o inglês pode ter amostra puramente ASCII: os outros três
            // latinos precisam do acento (é o que o DejaVu cobre além do ASCII,
            // e é o que se quer verificar).
            if idioma == Idioma::En {
                assert!(amostra.is_ascii(), "o inglês é a referência ASCII");
            } else {
                assert!(
                    !amostra.is_ascii() || idioma.fontes().len() > 1,
                    "{}: amostra só ASCII sem declarar fonte própria da escrita",
                    idioma.nome()
                );
            }
            // As latinas são ASCII+acento; as outras têm de ter algo fora do
            // latino, senão a medição não mede nada.
            if !matches!(idioma, Idioma::En | Idioma::Es | Idioma::Fr | Idioma::Pt) {
                assert!(
                    amostra.chars().any(|c| !c.is_ascii() && !('\u{80}'..='\u{24F}').contains(&c)),
                    "{}: amostra sem caractere da escrita própria ({amostra:?})",
                    idioma.nome()
                );
            }
        }
    }

    /// Todo idioma precisa de pelo menos uma fonte candidata, e o DejaVu fecha
    /// todas as listas — é o arquivo que o aparelho tem hoje.
    #[test]
    fn todo_idioma_indica_fonte() {
        for idioma in Idioma::TODOS {
            assert!(!idioma.fontes().is_empty(), "{} sem fonte", idioma.nome());
            assert_eq!(
                *idioma.fontes().last().unwrap(),
                "DejaVuSans.ttf",
                "a última fonte de {} tem de ser a que o aparelho sempre tem",
                idioma.nome()
            );
        }
        // Chinês, hindi e bengali não têm glifo no DejaVu: precisam de outra
        // fonte indicada, senão o idioma aparece como quadradinhos.
        for idioma in [Idioma::Zh, Idioma::Hi, Idioma::Bn] {
            assert!(
                idioma.fontes().len() > 1,
                "{} só aponta o DejaVu, que não cobre a escrita",
                idioma.nome()
            );
        }
    }

    /// `texto_com` troca o marcador e não engasga com chave de outra coluna.
    #[test]
    fn texto_com_substitui_o_marcador() {
        assert_eq!(
            texto_com(Idioma::En, Chave::WifiFound, "3"),
            "3 network(s) · A connects"
        );
        // Português usa o mesmo marcador, com o texto dele.
        assert_eq!(
            texto_com(Idioma::Pt, Chave::ToastLanguage, "English"),
            "Idioma: English"
        );
        // Chave sem marcador devolve o texto intacto.
        assert_eq!(texto_com(Idioma::En, Chave::HintBack, "x"), "Back");
    }

    /// O inglês é o texto de referência: as chaves curtas precisam caber no
    /// rodapé, e a régua é a mesma do desenho (nada acima de 18 caracteres).
    #[test]
    fn dicas_do_rodape_sao_curtas() {
        for codigo in ["en", "pt", "fr"] {
            let idioma = Idioma::de_codigo(codigo).unwrap();
            for chave in [
                Chave::HintNavigate,
                Chave::HintSelect,
                Chave::HintBack,
                Chave::HintAdjust,
                Chave::HintClose,
                Chave::HintConfirm,
                Chave::HintCancel,
                Chave::HintConnect,
                Chave::HintType,
                Chave::HintShow,
                Chave::HintPair,
                Chave::HintEnter,
                Chave::HintTab,
                Chave::HintOpen,
                Chave::HintPlay,
                Chave::HintDetails,
                Chave::HintSearch,
                Chave::HintFilter,
            ] {
                let t = texto(idioma, chave);
                // O rodapé trunca, mas uma dica longa empurra as outras para
                // fora da tela — o usuário perde a tecla que precisa.
                assert!(
                    t.chars().count() <= 18,
                    "{} em {} tem {} caracteres: {t:?}",
                    chave.id(),
                    idioma.nome(),
                    t.chars().count()
                );
            }
        }
    }
}
