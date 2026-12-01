//! Estado do launcher.
//!
//! Tudo que a tela precisa desenhar está aqui. Nada de `Math.random()` nem de
//! valor fixo: o protótipo mostrava bateria 89% e FPS aleatório, o que dá a
//! impressão de sistema funcionando quando não há leitura nenhuma.

use std::collections::HashMap;

use crate::deteccao::Tipo;
use crate::focus::{Focus, Zone};
use crate::idioma::Idioma;
use crate::tema::Tema;

/// Abas do topo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Home,
    Library,
    Apps,
    Settings,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Tab::Home, Tab::Library, Tab::Apps, Tab::Settings];

    pub fn zone(self) -> Zone {
        match self {
            Tab::Home => Zone::HomeCarousel,
            Tab::Library => Zone::LibraryGrid,
            Tab::Apps => Zone::AppsGrid,
            Tab::Settings => Zone::SettingsSidebar,
        }
    }

    pub fn label(self, idioma: Idioma) -> &'static str {
        use crate::idioma::Chave;
        crate::idioma::texto(
            idioma,
            match self {
                Tab::Home => Chave::TabHome,
                Tab::Library => Chave::TabLibrary,
                Tab::Apps => Chave::TabApps,
                Tab::Settings => Chave::TabSettings,
            },
        )
    }

    /// Aba vizinha, com wrap. `delta` só faz sentido em -1 ou 1.
    pub fn step(self, delta: isize) -> Tab {
        let all = Tab::ALL;
        let current = all.iter().position(|t| *t == self).unwrap_or(0) as isize;
        let len = all.len() as isize;
        let next = (current + delta).rem_euclid(len) as usize;
        all[next]
    }
}

/// Fase do ciclo de vida. O protótipo misturava isso em três booleanos
/// (`booting`, `sleeping`, `shutdown`) que podiam ficar verdadeiros ao mesmo
/// tempo e desenhar dois overlays contraditórios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Boot,
    Running,
    Sleeping,
    /// Desligar pedido pelo usuário. O sistema é desligado pela camada de UI.
    Shutdown,
    /// Reiniciar pedido pelo usuário. Distinto de [`Screen::Boot`] porque
    /// `Boot` também é o estado inicial: sem esta variante, "reiniciar" e
    /// "primeiro boot" seriam a mesma tela e ninguém saberia quando chamar
    /// `reboot`.
    Reboot,
}

/// Overlays empilháveis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    Search,
    QuickSettings,
    GameDetail,
    PowerPopup,
    /// Lista de redes Wi-Fi descobertas, com opção de escanear e conectar.
    WifiList,
    /// Teclado para a senha da rede escolhida.
    WifiPassword,
    /// Dispositivos Bluetooth descobertos.
    BtList,
    /// Diagnóstico ao vivo de botões e eixos do controle.
    ///
    /// A categoria "Controle" só mostrava a legenda do mapa: não havia como
    /// responder "este botão chega?" sem abrir um app de terceiro. O quadro vem
    /// do `EvdevInput`, que já é lido todo quadro.
    TesteControle,
    /// Escolha do idioma na primeira abertura.
    ///
    /// Existe porque um aparelho que sai da caixa em inglês sem perguntar nada
    /// deixa o comprador que não lê inglês parado na primeira tela. A escolha
    /// acontece **antes** de o resto da interface aparecer traduzido: o
    /// overlay é desenhado já no idioma que está em foco na lista, então quem
    /// está escolhendo vê o próprio idioma antes de confirmar.
    BoasVindas,
}

impl Overlay {
    pub fn zone(self) -> Zone {
        match self {
            Overlay::Search => Zone::SearchKeyboard,
            Overlay::QuickSettings => Zone::QuickSettings,
            Overlay::GameDetail => Zone::GameDetailActions,
            Overlay::PowerPopup => Zone::PowerActions,
            Overlay::WifiList => Zone::WifiNetworks,
            Overlay::WifiPassword => Zone::PasswordKeys,
            Overlay::BtList => Zone::BtDevices,
            // O testador não tem alvo de foco: lê o controle e fecha com B.
            // Reusar `SettingsContent` mantém o foco de onde o usuário veio.
            Overlay::TesteControle => Zone::SettingsContent,
            Overlay::BoasVindas => Zone::IdiomaLista,
        }
    }
}

/// Modo de desempenho.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perf {
    Eco,
    Balanced,
    Boost,
}

impl Perf {
    pub const ALL: [Perf; 3] = [Perf::Eco, Perf::Balanced, Perf::Boost];

    pub fn step(self, delta: isize) -> Perf {
        let all = Perf::ALL;
        let current = all.iter().position(|p| *p == self).unwrap_or(1) as isize;
        let len = all.len() as isize;
        all[(current + delta).rem_euclid(len) as usize]
    }

    pub fn label(self, idioma: Idioma) -> &'static str {
        use crate::idioma::Chave;
        let chave = match self {
            Perf::Eco => Chave::PerfEco,
            Perf::Balanced => Chave::PerfBalanced,
            Perf::Boost => Chave::PerfBoost,
        };
        crate::idioma::texto(idioma, chave)
    }
}

/// Filtro da biblioteca.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    Favorites,
    Recent,
}

impl Filter {
    pub const ALL: [Filter; 3] = [Filter::All, Filter::Favorites, Filter::Recent];

    /// Rótulo no idioma da interface.
    ///
    /// Era `&'static str` em português fixo. Com dez idiomas, o rótulo tem de
    /// passar pelo mesmo caminho de todo o resto — senão a aba Jogos fica com
    /// três palavras em português no meio de uma interface em chinês.
    pub fn label(self, idioma: Idioma) -> &'static str {
        use crate::idioma::Chave;
        crate::idioma::texto(
            idioma,
            match self {
                Filter::All => Chave::FilterAll,
                Filter::Favorites => Chave::FilterFavorites,
                Filter::Recent => Chave::FilterRecent,
            },
        )
    }
}

/// Entrada do catálogo.
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub id: u32,
    pub title: String,
    pub category: String,
    /// Ano de lançamento. `0` significa **desconhecido** — o catálogo do
    /// sistema pode não trazer o campo, e inventar um valor seria pior que
    /// dizer que não se sabe.
    pub year: u16,
    pub hours: f32,
    pub last_played: String,
    pub favorite: bool,
}

impl Game {
    pub fn new(
        id: u32,
        title: &str,
        category: &str,
        hours: f32,
        last_played: &str,
        favorite: bool,
    ) -> Self {
        Self {
            id,
            title: title.to_string(),
            category: category.to_string(),
            year: 0,
            hours,
            last_played: last_played.to_string(),
            favorite,
        }
    }

    /// Informa o ano de lançamento.
    ///
    /// Fica fora de `new` porque o ano vem do catálogo e é opcional: quem monta
    /// um `Game` de teste não precisa saber que o ano existe.
    pub fn com_ano(mut self, year: u16) -> Self {
        self.year = year;
        self
    }
}

/// Aplicativo do sistema.
#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub id: String,
    pub title: String,
    /// Nome do ícone no tema, **não** emoji. Em console sem fonte de emoji o
    /// caractere vira retângulo vazio.
    pub icon: String,
    pub category: String,
}

impl App {
    pub fn new(id: &str, title: &str, icon: &str, category: &str) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            icon: icon.to_string(),
            category: category.to_string(),
        }
    }
}

/// Pedido de lançamento: o tipo do item e a posição na lista daquele tipo.
///
/// `Tipo` é o que separa "abrir o jogo 0" de "abrir o app 0". Os dois números
/// existem ao mesmo tempo e significam coisas diferentes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pedido {
    pub tipo: Tipo,
    pub indice: u32,
}

impl Pedido {
    pub fn jogo(indice: u32) -> Pedido {
        Pedido {
            tipo: Tipo::Jogo,
            indice,
        }
    }

    pub fn app(indice: u32) -> Pedido {
        Pedido {
            tipo: Tipo::App,
            indice,
        }
    }
}

/// Uma rede Wi-Fi vista pelo `wpa_supplicant`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Rede {
    pub ssid: String,
    /// Sinal em 0..=100, derivado do `signal` do `wpa_cli` (que vem em dBm).
    pub sinal: u8,
    /// Tem criptografia. Rede aberta não pede senha.
    pub protegida: bool,
    /// Já existe um bloco salvo para ela em `/etc/wpa_supplicant.conf`.
    pub salva: bool,
}

/// Dispositivo Bluetooth descoberto.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct DispositivoBt {
    pub mac: String,
    pub nome: String,
    pub pareado: bool,
}

/// Estado das conexões sem fio.
///
/// ## Por que isto vive no núcleo, e não na UI
///
/// O reducer é puro e testável sem hardware — e "qual rede escolher", "que
/// teclas formam a senha", "o que acontece ao confirmar" são decisões, não
/// desenho. A UI só desenha o resultado e traduz tecla em `Cmd`; quem executa
/// `wpa_cli` é o `ui-sdl`, como já acontece com `poweroff`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SemFio {
    pub redes: Vec<Rede>,
    /// Escaneamento em andamento — a UI mostra "procurando…" em vez de lista
    /// vazia, que pareceria "nenhuma rede".
    pub escaneando: bool,
    /// Último erro do `wpa_cli`, para aparecer na tela em vez de só no log.
    pub erro: Option<String>,
    /// SSID escolhido, esperando a senha.
    pub alvo: Option<String>,
    /// Senha sendo digitada. Limpa ao abrir e ao confirmar — nunca persiste.
    pub senha: String,
    pub senha_visivel: bool,
    pub dispositivos: Vec<DispositivoBt>,
    pub bt_escaneando: bool,
    /// MAC escolhido para parear.
    pub bt_alvo: Option<String>,
    pub conectado: Option<String>,
    pub bt_conectado: Option<String>,
    /// O aparelho **tem** rádio Wi-Fi.
    ///
    /// `None` = ainda não se sabe (antes da primeira sondagem). Existe porque
    /// "não conectado" e "não tem rádio" são fatos diferentes, e a tela dizia o
    /// primeiro nos dois casos. O R35S **não tem rádio nenhum** (medido no DTB:
    /// não existe nó de Wi-Fi nos DTBs do R33S/R35S/R36S), então lá a linha
    /// "Wi-Fi — não conectado" prometia uma capacidade inexistente — a mesma
    /// classe do "Tema Giochi Dark" que sugeria uma lista de temas.
    pub tem_wifi: Option<bool>,
    /// Idem para Bluetooth.
    pub tem_bt: Option<bool>,
}

impl SemFio {
    /// Sem rádio de fábrica? Só responde `true` com certeza — `None` não é
    /// ausência.
    pub fn sem_radio(&self) -> bool {
        self.tem_wifi == Some(false) && self.tem_bt == Some(false)
    }

    pub fn limpar_senha(&mut self) {
        self.senha.clear();
        self.senha_visivel = false;
        self.alvo = None;
    }
}

/// Configurações gerais do aparelho.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub volume: u8,
    pub brightness: u8,
    pub perf: Perf,
    pub wifi: bool,
    pub bluetooth: bool,
    pub hud: bool,
    /// Idioma da interface. Padrão **inglês** — ver [`crate::idioma`].
    pub idioma: Idioma,
    /// Tema visual. A paleta é do `ui-sdl`; aqui mora a escolha.
    pub tema: Tema,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 70,
            brightness: 80,
            perf: Perf::Balanced,
            wifi: true,
            bluetooth: true,
            hud: false,
            idioma: Idioma::PADRAO,
            tema: Tema::PADRAO,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Toast {
    pub message: String,
    pub visible: bool,
}

impl Toast {
    pub fn show(message: &str) -> Self {
        Self {
            message: message.to_string(),
            visible: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HUD {
    pub fps: u16,
    pub temp_c: u16,
    pub tdp_w: u16,
}

/// Estado completo.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub screen: Screen,
    pub tab: Tab,
    /// Overlays empilhados. O último é o que recebe foco.
    pub overlays: Vec<Overlay>,
    pub focus: Focus,
    pub saved_focus: HashMap<Zone, usize>,
    pub games: Vec<Game>,
    pub apps: Vec<App>,
    pub carousel: usize,
    pub library_filter: Filter,
    pub settings_category: usize,
    /// Índice em `games`, não cópia. Evita ficar com dois objetos divergentes.
    pub selected_game: Option<usize>,
    pub search_query: String,
    pub settings: Settings,
    pub hud: HUD,
    pub toast: Toast,
    /// Nível de bateria. `None` quando não há leitura — a UI mostra "—" em vez
    /// de inventar número.
    pub battery: Option<u8>,
    /// Controle detectado. A barra superior mostra o estado real.
    pub pad_connected: bool,
    /// Wi-Fi e Bluetooth: redes, dispositivos, senha em digitação.
    pub sem_fio: SemFio,
    /// Pedido de lançamento: **que** item abrir e de que tipo.
    ///
    /// O núcleo decide **que** iniciar; quem sabe abrir processo e liberar o
    /// display é o `ui-sdl`. Por isso o pedido viaja como dado no estado, e não
    /// como ação lateral do reducer — o reducer continua puro e testável.
    ///
    /// ## Por que carrega o tipo, e não só o id
    ///
    /// Com a aba Apps passando a detectar apps de verdade, os dois índices
    /// (`games` e `apps`) são independentes e **dois deles valem 0** ao mesmo
    /// tempo em qualquer aparelho que tenha um jogo e um app. Um pedido que
    /// levasse só o número abriria o jogo errado — e o defeito apareceria como
    /// "abriu outra coisa", longe da causa. O tipo é o que torna o pedido
    /// inequívoco; é a mesma lição da loja, onde `PacoteVerificado` e
    /// `LicencaAssinada` são tipos diferentes por uma razão prática.
    ///
    /// Quem consome é `App::tomar_pedido_de_lancamento`, com `take()`: o pedido
    /// vale uma vez. Sem isso o launcher tentaria iniciar o app em todo quadro.
    pub lancar: Option<Pedido>,
    /// Arranjo da grade de jogos, **publicado pelo desenho**.
    ///
    /// A view escolhe as colunas por geometria (`grade_para`) e pagina; a
    /// navegação precisa desse mesmo número para o d-pad seguir a grade que está
    /// na tela. Antes eram duas verdades — 4 colunas fixas aqui, 2×2 lá — e o
    /// destaque pulava em diagonal na aba Jogos.
    pub grade_biblioteca: crate::viewport::Grade,
    /// Idem para a aba Apps.
    pub grade_apps: crate::viewport::Grade,
    /// O idioma já foi escolhido por alguém (ou veio do arquivo)?
    ///
    /// `false` só na primeira abertura de um aparelho sem
    /// `/user/.config/giochi/language` (e sem `--idioma` na linha de comando).
    /// É o que autoriza a tela de boas-vindas: reapresentá-la a cada boot
    /// obrigaria quem já escolheu a escolher de novo, e um overlay que
    /// reaparece é indistinguível de um app que esqueceu a configuração.
    pub idioma_definido: bool,
}

impl State {
    pub fn new(games: Vec<Game>, apps: Vec<App>) -> Self {
        Self {
            screen: Screen::Boot,
            tab: Tab::Home,
            overlays: Vec::new(),
            focus: Focus::new(Zone::HomeCarousel),
            saved_focus: HashMap::new(),
            games,
            apps,
            carousel: 0,
            library_filter: Filter::All,
            settings_category: 0,
            selected_game: None,
            search_query: String::new(),
            settings: Settings::default(),
            hud: HUD::default(),
            toast: Toast::default(),
            battery: None,
            pad_connected: false,
            sem_fio: SemFio::default(),
            lancar: None,
            grade_biblioteca: crate::viewport::Grade::default(),
            grade_apps: crate::viewport::Grade::default(),
            idioma_definido: false,
        }
    }

    /// Estado de teste/desenvolvimento: idioma já definido.
    ///
    /// Os testes de núcleo descrevem o launcher **em uso**, não a primeira
    /// abertura; quem exercita as boas-vindas diz isso explicitamente com
    /// `idioma_definido: false`.
    pub fn new_com_idioma(games: Vec<Game>, apps: Vec<App>, idioma: Idioma) -> Self {
        let mut s = Self::new(games, apps);
        s.settings.idioma = idioma;
        s.idioma_definido = true;
        s
    }

    /// Overlay no topo da pilha, se houver.
    pub fn top_overlay(&self) -> Option<Overlay> {
        self.overlays.last().copied()
    }

    pub fn has_overlay(&self) -> bool {
        !self.overlays.is_empty()
    }

    /// Zona que deve receber foco agora.
    ///
    /// Derivada, nunca armazenada à parte — é assim que o foco e a pilha não
    /// saem de sincronia.
    pub fn expected_zone(&self) -> Zone {
        match self.top_overlay() {
            Some(overlay) => overlay.zone(),
            None => self.tab.zone(),
        }
    }

    /// Jogo em destaque no carrossel.
    pub fn focused_game(&self) -> Option<&Game> {
        self.games.get(self.carousel)
    }

    /// Índices dos jogos visíveis, conforme o filtro.
    pub fn filtered_games(&self) -> Vec<usize> {
        match self.library_filter {
            Filter::All => (0..self.games.len()).collect(),
            Filter::Favorites => (0..self.games.len())
                .filter(|i| self.games[*i].favorite)
                .collect(),
            // O protótipo ordenava pela posição no vetor original, o que não é
            // "recente" — era a ordem de cadastro. Aqui a ordem é a de
            // `last_played_at`, e o vetor já é mantido ordenado por ela.
            Filter::Recent => (0..self.games.len()).collect(),
        }
    }

    /// Índices dos jogos que casam com a busca.
    pub fn search_results(&self) -> Vec<usize> {
        let query = self.search_query.trim().to_lowercase();
        if query.is_empty() {
            return Vec::new();
        }
        (0..self.games.len())
            .filter(|i| self.games[*i].title.to_lowercase().contains(&query))
            .collect()
    }

    /// Quantidade de itens focáveis na zona.
    pub fn zone_len(&self, zone: Zone) -> usize {
        match zone {
            Zone::HomeCarousel => self.games.len(),
            Zone::LibraryFilters => Filter::ALL.len(),
            Zone::LibraryGrid => self.filtered_games().len(),
            Zone::AppsGrid => self.apps.len(),
            Zone::SettingsSidebar => SETTINGS_CATEGORIES.len(),
            Zone::SettingsContent => settings_rows(self.settings_category),
            Zone::SearchKeyboard => KEYBOARD_ROWS * KEYBOARD_COLS,
            Zone::WifiNetworks => self.sem_fio.redes.len() + 1, // + "procurar de novo"
            Zone::PasswordKeys => KEYBOARD_ROWS * KEYBOARD_COLS,
            // Um: o botão "Conectar". É uma linha só de propósito — a tela tem
            // uma decisão a tomar ("usar esta senha?"), não uma lista.
            Zone::PasswordActions => 1,
            Zone::BtDevices => self.sem_fio.dispositivos.len() + 1,
            Zone::SearchResults => self.search_results().len(),
            Zone::QuickSettings => QUICK_SETTINGS_ROWS,
            Zone::GameDetailActions => GAME_DETAIL_ACTIONS,
            Zone::PowerActions => POWER_ACTIONS,
            // Uma linha por idioma: a lista **é** o `Idioma::TODOS`, então não
            // há número escrito à mão para envelhecer quando o décimo primeiro
            // idioma entrar.
            Zone::IdiomaLista => Idioma::TODOS.len(),
        }
    }
}

/// Quantas linhas o painel de conteúdo de uma categoria tem.
///
/// Precisa bater com o que `views::settings` desenha — senão o foco anda por
/// linhas que não existem, ou para antes da última. É a mesma classe de erro do
/// carrossel dessincronizado: dois lugares descrevendo a mesma lista.
pub fn settings_rows(category: usize) -> usize {
    match SETTINGS_CATEGORIES.get(category).copied().unwrap_or("about") {
        // Tema, Idioma e Escala. O idioma entrou aqui junto com o tema porque é
        // onde a pessoa procura: a linha de aparência é a mesma que se abre
        // para trocar o visual.
        "appearance" => 3,
        "sound" => 2,
        "network" => 2,
        // Sete linhas de legenda + a linha que abre o testador ao vivo.
        "controller" => 8,
        "system" => 2,
        _ => 0,
    }
}

/// Uma linha do painel tem valor ajustável com ← →?
///
/// ## Por que isto é função, e não um `if` no reducer
///
/// Foi exatamente um `if` solto antes de `navigate()` que **engoliu a seta
/// esquerda** e prendeu o usuário dentro do painel: a condição cobria qualquer
/// linha, e o `return state` do ramo não-ajustável impedia a navegação de
/// voltar para a coluna. A tela ficava sem saída — relatado no aparelho como
/// "se eu entrar em uma das configs não consigo voltar".
///
/// A regra precisa ser **dado**, não controle de fluxo: quem desenha a tela e
/// quem move o foco consultam a mesma resposta. `views` usa isto para escolher
/// as dicas do rodapé, então a tela não pode prometer "←→ Ajustar" numa linha
/// que não ajusta nada.
pub fn settings_ajustavel(category: usize, index: usize) -> bool {
    let categoria = SETTINGS_CATEGORIES.get(category).copied().unwrap_or("");
    matches!(
        (categoria, index),
        // Tema: ← → percorre `Tema::TODOS`. Com um tema só o valor não muda,
        // mas a linha continua sendo a mesma quando o segundo entrar.
        ("appearance", 0)
        // Idioma: ← → percorre os dez e o efeito é imediato na tela inteira.
        | ("appearance", 1)
        // Volume geral: ±5 por passo.
        | ("sound", 0)
        // Desempenho: Eco ↔ Balanceado ↔ Boost.
        | ("system", 1)
    )
}

/// Categorias da aba Config.
pub const SETTINGS_CATEGORIES: [&str; 6] = [
    "appearance",
    "sound",
    "network",
    "controller",
    "system",
    "about",
];

/// Teclado virtual: 4 linhas de 7, em ordem **QWERTY**.
///
/// ## Por que QWERTY e não alfabético
///
/// Até 14/11/2026 a grade era `ABCDEFG / HIJKLMN / OPQRSTU / VWXYZ`, isto é,
/// **alfabética**. Quem digita no PC não procura a letra pelo alfabeto — a mão
/// vai direto para onde o QWERTY põe a tecla. Numa grade alfabética essa memória
/// muscular erra sempre, e digitar uma senha de 12 caracteres vira caça.
///
/// A grade é fixa em 7 colunas por causa do painel de 640×480 (7 teclas legíveis
/// é o máximo que cabe com fonte de toque). O QWERTY verdadeiro tem 10 colunas,
/// então ele é **quebrado em leitura**: a sequência `Q W E R T Y U I O P A S D F
/// G H J K L Z X C V B N M` preenche a grade da esquerda para a direita, de
/// cima para baixo. Isso preserva a ordem e a vizinhança horizontal; o que se
/// perde é o deslocamento da segunda linha, que exigiria larguras desiguais.
///
/// A ordem é verificada por teste — `o_teclado_esta_em_qwerty` reprova se
/// alguém reverter para alfabético.
pub const KEYBOARD_ROWS: usize = 4;
pub const KEYBOARD_COLS: usize = 7;
pub const KEYBOARD: [[char; KEYBOARD_COLS]; KEYBOARD_ROWS] = [
    ['Q', 'W', 'E', 'R', 'T', 'Y', 'U'],
    ['I', 'O', 'P', 'A', 'S', 'D', 'F'],
    ['G', 'H', 'J', 'K', 'L', 'Z', 'X'],
    ['C', 'V', 'B', 'N', 'M', ' ', '\u{8}'],
];

/// As 26 letras na ordem em que o teclado as apresenta.
///
/// Existe para o teste poder afirmar a **ordem**, não só o conjunto: um teclado
/// com as 26 letras em ordem alfabética também teria todas elas.
pub const QWERTY: [char; 26] = [
    'Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P', 'A', 'S', 'D', 'F', 'G',
    'H', 'J', 'K', 'L', 'Z', 'X', 'C', 'V', 'B', 'N', 'M',
];


/// Linhas focáveis do painel rápido: 6 controles + 2 botões.
pub const QUICK_SETTINGS_ROWS: usize = 8;
/// Jogar, favoritar, opções, voltar.
pub const GAME_DETAIL_ACTIONS: usize = 4;
/// Suspender, reiniciar, desligar, cancelar.
pub const POWER_ACTIONS: usize = 4;

#[cfg(test)]
mod testes_teclado {
    use super::{KEYBOARD, KEYBOARD_COLS, KEYBOARD_ROWS, QWERTY};

    #[test]
    fn o_teclado_esta_em_qwerty() {
        // Reverter a grade para `ABCDEFG…` reprova aqui. É a contraprova do
        // pedido do dono em 14/11/2026: "teclado modo qwert".
        let letras: Vec<char> = KEYBOARD
            .iter()
            .flatten()
            .copied()
            .filter(|c| c.is_ascii_alphabetic())
            .collect();
        assert_eq!(
            letras,
            QWERTY.to_vec(),
            "a ordem das letras na grade tem de ser a do QWERTY"
        );
    }

    #[test]
    fn as_26_letras_aparecem_uma_vez_cada() {
        // Nem falta letra (senha impossível de digitar) nem sobra repetida
        // (duas teclas para a mesma letra, e o foco passa por duas).
        let mut letras: Vec<char> = KEYBOARD
            .iter()
            .flatten()
            .copied()
            .filter(|c| c.is_ascii_alphabetic())
            .collect();
        let total = letras.len();
        let mut unicas = letras.clone();
        unicas.sort_unstable();
        unicas.dedup();
        assert_eq!(total, 26, "faltam letras: {letras:?}");
        assert_eq!(unicas.len(), 26, "há letra repetida: {letras:?}");
        letras.clear();
    }

    #[test]
    fn o_espaco_e_o_apagar_ficam_no_fim() {
        // A última posição é a mais fácil de alcançar com o polegar no d-pad
        // (basta segurar `→`): é onde o apagar precisa estar, porque é a tecla
        // usada com mais frequência numa senha digitada errado.
        let ultima = KEYBOARD[KEYBOARD_ROWS - 1];
        assert_eq!(ultima[KEYBOARD_COLS - 1], '\u{8}', "apagar na última coluna");
        assert_eq!(ultima[KEYBOARD_COLS - 2], ' ', "espaço ao lado do apagar");
    }
}
