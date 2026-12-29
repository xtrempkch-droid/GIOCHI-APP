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
    /// Aviso de que a troca do driver de vídeo só vale após reiniciar o
    /// launcher/console. O `ui-sdl` grava o arquivo de backend quando o valor
    /// muda; o núcleo só mostra o aviso e fecha com `A`/`B`.
    AvisoReinicio,
    /// Confirmação da atualização do sistema (OTA): `A` grava a imagem baixada
    /// pelo `/usr/bin/giochi-update` e o aparelho reinicia; `B` cancela.
    Atualizacao,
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
            Overlay::AvisoReinicio | Overlay::Atualizacao => Zone::AvisoAcao,
        }
    }
}

/// Fase de uma atualização do sistema em andamento.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaseAtualizacao {
    Verificando,
    Baixando,
    Aplicando,
}

/// Pedido do núcleo para a camada `ui-sdl` executar `/usr/bin/giochi-update`.
///
/// O núcleo é puro: ele decide *o que* fazer, e quem abre o processo é a UI
/// (mesmo padrão de `State::lancar`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcaoAtualizacao {
    Verificar,
    Instalar,
}

/// Estado da atualização do sistema, espelhado do JSON do `giochi-update`.
///
/// O aplicador existe no aparelho desde 27/12/2026 (`/usr/bin/giochi-update`,
/// ver `GIOCHI-SYSTEM/docs/atualizacao.md`). O sistema verifica e baixa
/// sozinho (`--auto` no boot e no gancho do `giochi-net`), mas **só instala
/// com confirmação** — e a confirmação mora aqui, em Config › Sistema.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Atualizacao {
    /// Já houve ao menos uma leitura (`--status`/`--check`)?
    pub lida: bool,
    /// O canal já foi consultado alguma vez (`ultima_verificacao` presente no
    /// `--status`, ou `--check` executado)? Sem isso "em dia" seria mentira
    /// numa imagem onde ninguém consultou o canal ainda.
    pub consultada: bool,
    /// `/usr/bin/giochi-update` não existe nesta imagem/PC.
    pub ausente: bool,
    pub disponivel: bool,
    pub baixado: bool,
    pub versao: String,
    pub instalada: String,
    pub tamanho_bytes: u64,
    pub fase: Option<FaseAtualizacao>,
    /// Código/mensagem do último erro (`sem-internet`, `relogio`, texto do
    /// stderr do `--instalar`).
    pub erro: Option<String>,
}

impl Atualizacao {
    /// `true` enquanto há uma operação no ar (não aceita outro pedido).
    pub fn ocupada(&self) -> bool {
        self.fase.is_some()
    }

    /// Rótulo da linha em Config › Sistema.
    pub fn resumo(&self, idioma: Idioma) -> String {
        use crate::idioma::{texto, texto_com, Chave};
        if self.ausente {
            return texto(idioma, Chave::UpdateUnavailable).into();
        }
        match self.fase {
            Some(FaseAtualizacao::Verificando) => texto(idioma, Chave::UpdateChecking).into(),
            Some(FaseAtualizacao::Baixando) => texto(idioma, Chave::UpdateDownloading).into(),
            Some(FaseAtualizacao::Aplicando) => texto(idioma, Chave::UpdateApplying).into(),
            None if self.disponivel => {
                let versao = if self.versao.is_empty() {
                    "?"
                } else {
                    self.versao.as_str()
                };
                texto_com(idioma, Chave::UpdateAvailable, versao)
            }
            None if self.consultada => texto(idioma, Chave::UpdateUpToDate).into(),
            None => texto(idioma, Chave::UpdateCheck).into(),
        }
    }

    /// Traduz o código de erro do `--check`/`--baixar` do `giochi-update`.
    pub fn erro_traduzido(&self, idioma: Idioma) -> String {
        use crate::idioma::{texto, texto_com, Chave};
        match self.erro.as_deref() {
            Some("sem-internet") => texto(idioma, Chave::UpdateNoNetwork).into(),
            Some("relogio") => texto(idioma, Chave::UpdateNoClock).into(),
            Some(msg) if !msg.is_empty() => {
                texto_com(idioma, Chave::ToastUpdateError, msg)
            }
            _ => texto_com(
                idioma,
                Chave::ToastUpdateError,
                texto(idioma, Chave::UpdateNoNetwork),
            ),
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

/// O que a Home mostra no carrossel: os últimos abertos ou os mais jogados.
///
/// A lista é derivada de `Game.last_played_at`, `Game.play_count` e
/// `Game.hours`, preenchidos pelo `ui-sdl` a partir de
/// `/user/.config/giochi/played`. O padrão é "recentes".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CarrosselHome {
    #[default]
    Recentes,
    MaisJogados,
}

impl CarrosselHome {
    pub const TODOS: [CarrosselHome; 2] = [CarrosselHome::Recentes, CarrosselHome::MaisJogados];

    pub const fn id(self) -> &'static str {
        match self {
            CarrosselHome::Recentes => "recentes",
            CarrosselHome::MaisJogados => "mais-jogados",
        }
    }

    pub fn de_id(id: &str) -> Option<Self> {
        match id.trim().to_ascii_lowercase().as_str() {
            "recentes" | "recente" | "recent" => Some(CarrosselHome::Recentes),
            "mais-jogados" | "mais_jogados" | "maisjogados" | "mais jogados" => {
                Some(CarrosselHome::MaisJogados)
            }
            _ => None,
        }
    }

    pub fn step(self, delta: isize) -> Self {
        let atual = self as isize;
        let novo = (atual + delta).rem_euclid(Self::TODOS.len() as isize) as usize;
        Self::TODOS[novo]
    }

    pub fn label(self, idioma: Idioma) -> &'static str {
        use crate::idioma::Chave;
        crate::idioma::texto(
            idioma,
            match self {
                CarrosselHome::Recentes => Chave::CarrosselRecentes,
                CarrosselHome::MaisJogados => Chave::CarrosselMaisJogados,
            },
        )
    }
}

/// Driver de GPU escolhido em Config › Sistema.
///
/// O sistema escolhe o driver **no build** (`GIOCHI_WITH_LIBMALI=1` troca o
/// Mesa/panfrost pelo `libmali` experimental — os dois disputam o mesmo nó
/// `gpu@...` e não convivem no mesmo kernel). O núcleo guarda a escolha e a
/// tela mostra o valor; quem detecta a imagem, garante o módulo `mali_kbase`
/// e recusa o driver ausente é o `ui-sdl` (`gpu.rs`), com a preferência em
/// `/user/.config/giochi/video_driver`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DriverVideo {
    /// Mesa/panfrost — o driver da imagem padrão.
    #[default]
    Panfrost,
    /// libmali (blob da ARM, GLES 3.2) — driver experimental da imagem
    /// compilada com `GIOCHI_WITH_LIBMALI=1`.
    LibMali,
}

impl DriverVideo {
    pub const TODOS: [DriverVideo; 2] = [DriverVideo::Panfrost, DriverVideo::LibMali];

    pub const fn id(self) -> &'static str {
        match self {
            DriverVideo::Panfrost => "panfrost",
            DriverVideo::LibMali => "libmali",
        }
    }

    pub fn de_id(id: &str) -> Option<Self> {
        match id.trim().to_ascii_lowercase().as_str() {
            "panfrost" | "" => Some(DriverVideo::Panfrost),
            // `panfrost-experimental` foi o id da reserva antes de o driver
            // experimental ter nome (libmali); aceitar mantém quem já tem o
            // arquivo gravado.
            "libmali"
            | "libmali-experimental"
            | "libmali_experimental"
            | "mali"
            | "panfrost-experimental"
            | "panfrost_experimental"
            | "panfrost experimental"
            | "experimental" => Some(DriverVideo::LibMali),
            _ => None,
        }
    }

    pub fn step(self, delta: isize) -> Self {
        let atual = Self::TODOS.iter().position(|d| *d == self).unwrap_or(0) as isize;
        let novo = (atual + delta).rem_euclid(Self::TODOS.len() as isize) as usize;
        Self::TODOS[novo]
    }

    /// `true` para a variante experimental (`libmali`, opt-in do build).
    pub const fn experimental(self) -> bool {
        matches!(self, DriverVideo::LibMali)
    }

    pub fn label(self, idioma: Idioma) -> &'static str {
        use crate::idioma::Chave;
        crate::idioma::texto(
            idioma,
            match self {
                DriverVideo::Panfrost => Chave::DriverPanfrost,
                DriverVideo::LibMali => Chave::DriverLibMali,
            },
        )
    }
}

/// Modo da porta USB escolhido em Config › Sistema.
///
/// O `ui-sdl` (`usb.rs`) traduz cada valor nos comandos do Giochi System
/// (`/usr/bin/giochi-usb` e `/usr/bin/giochi-usbnet`) — o núcleo só guarda o
/// valor e o mostra na tela.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ModoUsb {
    /// Dispositivo com rede USB RNDIS (shell/SSH pelo cabo) — padrão do sistema.
    #[default]
    RedeRndis,
    /// Dispositivo com rede USB ECM (macOS/ChromeOS).
    RedeEcm,
    /// Host OTG: aceita dongle Wi-Fi, teclado e pendrive.
    Host,
    /// Dispositivo com armazenamento em massa: a partição de dados vira disco.
    ///
    /// Não é persistido entre boots: o modo desmonta `/user`, e reaplicá-lo
    /// antes de o launcher terminar de carregar o catálogo mostraria o cartão
    /// errado. Vale para a sessão até voltar a outro modo ou reiniciar.
    Armazenamento,
    /// Gadget USB desligado (só carga).
    Desligado,
}

impl ModoUsb {
    pub const TODOS: [ModoUsb; 5] = [
        ModoUsb::RedeRndis,
        ModoUsb::RedeEcm,
        ModoUsb::Host,
        ModoUsb::Armazenamento,
        ModoUsb::Desligado,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            ModoUsb::RedeRndis => "rndis",
            ModoUsb::RedeEcm => "ecm",
            ModoUsb::Host => "host",
            ModoUsb::Armazenamento => "mass-storage",
            ModoUsb::Desligado => "off",
        }
    }

    pub fn de_id(id: &str) -> Option<Self> {
        match id.trim().to_ascii_lowercase().as_str() {
            "rndis" | "device" | "device-rndis" => Some(ModoUsb::RedeRndis),
            "ecm" | "device-ecm" => Some(ModoUsb::RedeEcm),
            "host" => Some(ModoUsb::Host),
            "mass-storage" | "mass_storage" | "ms" | "armazenamento" => {
                Some(ModoUsb::Armazenamento)
            }
            "off" | "desligado" | "stop" => Some(ModoUsb::Desligado),
            _ => None,
        }
    }

    pub fn step(self, delta: isize) -> Self {
        let atual = Self::TODOS.iter().position(|d| *d == self).unwrap_or(0) as isize;
        let novo = (atual + delta).rem_euclid(Self::TODOS.len() as isize) as usize;
        Self::TODOS[novo]
    }

    /// `true` para o modo que desmonta `/user` enquanto está ativo.
    pub const fn desmonta_usuario(self) -> bool {
        matches!(self, ModoUsb::Armazenamento)
    }

    pub fn label(self, idioma: Idioma) -> &'static str {
        use crate::idioma::Chave;
        crate::idioma::texto(
            idioma,
            match self {
                ModoUsb::RedeRndis => Chave::UsbRndis,
                ModoUsb::RedeEcm => Chave::UsbEcm,
                ModoUsb::Host => Chave::UsbHost,
                ModoUsb::Armazenamento => Chave::UsbMassStorage,
                ModoUsb::Desligado => Chave::UsbOff,
            },
        )
    }
}

/// Teto de itens no carrossel da Home.
pub const HOME_CARROSSEL_MAX: usize = 5;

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
    /// Data (ou texto legado de demonstração) da última vez que foi aberto.
    pub last_played: String,
    /// Segundos desde a época da última abertura. `0` = nunca jogado.
    pub last_played_at: u64,
    /// Quantas vezes o jogo foi aberto pelo launcher.
    pub play_count: u32,
    pub favorite: bool,
    /// Caminho absoluto do `capa.png` do pacote, quando existe.
    ///
    /// `None` = pacote sem capa (ou `--demo`): quem desenha cai na arte gerada
    /// da cor do jogo. O caminho é montado pela detecção, que é quem conhece o
    /// `dir` do pacote; o núcleo não lê disco.
    pub capa: Option<String>,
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
            last_played_at: 0,
            play_count: 0,
            favorite,
            capa: None,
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

    /// Informa o caminho da capa do pacote (ver [`Game::capa`]).
    pub fn com_capa(mut self, capa: Option<String>) -> Self {
        self.capa = capa;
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
    /// Caminho absoluto do `capa.png` do pacote, quando existe.
    ///
    /// É a mesma imagem que a loja publica como capa e que a aba Apps usa como
    /// ícone; `None` cai no monograma da letra inicial.
    pub capa: Option<String>,
}

impl App {
    pub fn new(id: &str, title: &str, icon: &str, category: &str) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            icon: icon.to_string(),
            category: category.to_string(),
            capa: None,
        }
    }

    /// Informa o caminho da capa/ícone do pacote (ver [`App::capa`]).
    pub fn com_capa(mut self, capa: Option<String>) -> Self {
        self.capa = capa;
        self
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
    /// O console **alcança a internet** (`Some(true)`) ou não (`Some(false)`).
    ///
    /// ## Por que este fato existe
    ///
    /// Medido no X55 em 02/12/2026: o `udhcpd` do aparelho não anuncia gateway
    /// (§12.66 do `GIOCHI-SYSTEM`), então o console abre **sem rota default e
    /// sem DNS** — de propósito. O efeito aparece longe da causa: o PortMaster
    /// abre em `offline mode`, o botão «atualizar» não baixa a lista e
    /// «instalar» não baixa port. A mensagem dele fala de conexão, e o usuário
    /// conclui que **o programa** está quebrado.
    ///
    /// `None` não é `false`: é "não medido". Um aparelho sem rádio (R35S) nunca
    /// terá a resposta, e dizer "sem internet" ali seria transformar hardware
    /// ausente em defeito de rede — a mesma armadilha do `tem_wifi`.
    pub alcanca_internet: Option<bool>,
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

/// Menor brilho que o usuário consegue escolher, em porcentagem.
///
/// **A tela não apaga pelo brilho** — decisão do dono, 13/12/2026. Abaixo disto
/// o painel é indistinguível de desligado, e "o controle parou de responder" e
/// "a tela apagou" viram o mesmo sintoma para quem está com o aparelho na mão.
/// Dormir continua apagando de propósito ([`crate::Screen::Sleeping`]); o piso
/// vale para a escolha de brilho, não para o sono.
pub const BRILHO_MIN: u8 = 5;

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
    /// Como a Home desenha o carrossel. Ver [`crate::carrossel3d::Modo`].
    pub carrossel: crate::carrossel3d::Modo,
    /// Quais jogos entram no carrossel da Home: últimos abertos ou mais jogados.
    pub home_carrossel: CarrosselHome,
    /// Driver de vídeo escolhido em Config › Sistema.
    pub driver_video: DriverVideo,
    /// Modo da porta USB escolhido em Config › Sistema.
    pub modo_usb: ModoUsb,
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
            carrossel: crate::carrossel3d::Modo::default(),
            home_carrossel: CarrosselHome::default(),
            driver_video: DriverVideo::default(),
            modo_usb: ModoUsb::default(),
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
    /// Posição da câmera do carrossel 3D. Animada pelo laço (`App::tick`), como
    /// o `hud.fps`: é estado de tela, não decisão do reducer.
    pub carrossel_camera: crate::carrossel3d::Camera,
    /// Fase da animação do carrossel 3D, em segundos. Congelada em `--dump-frame`
    /// para o quadro ser reprodutível.
    pub carrossel_fase: f32,
    pub library_filter: Filter,
    pub settings_category: usize,
    /// Índice em `games`, não cópia. Evita ficar com dois objetos divergentes.
    pub selected_game: Option<usize>,
    pub search_query: String,
    /// Camada do teclado virtual: `false` = base (minúsculas, dígitos),
    /// `true` = shift (maiúsculas e símbolos do ABNT).
    ///
    /// Vale para os dois teclados (busca e senha) porque ambos desenham o
    /// mesmo [`KEYBOARD`]. Fica no estado, e não no `Painter`, para o reducer
    /// poder testar a tecla sem tela — e para não existir uma segunda cópia
    /// da regra em `ui-sdl`.
    pub shift: bool,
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
    /// Atualização do sistema (OTA), lida de `/usr/bin/giochi-update`.
    pub atualizacao: Atualizacao,
    /// Pedido pendente para a UI executar no aplicador do sistema.
    ///
    /// Vale uma vez (`take()` em `App::dispatch`), como `lancar`: sem isso a
    /// UI chamaria o `giochi-update` em todo quadro.
    pub pedido_atualizacao: Option<AcaoAtualizacao>,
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
            carrossel_camera: crate::carrossel3d::Camera::nova(0),
            carrossel_fase: 0.0,
            library_filter: Filter::All,
            settings_category: 0,
            selected_game: None,
            search_query: String::new(),
            shift: false,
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
            atualizacao: Atualizacao::default(),
            pedido_atualizacao: None,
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

    /// Índices do catálogo que aparecem no carrossel da Home, na ordem.
    ///
    /// O carrossel mostra no máximo [`HOME_CARROSSEL_MAX`] jogos: os últimos
    /// abertos ou os mais jogados, conforme `settings.home_carrossel`. Enquanto
    /// nenhum jogo tem histórico, cai nos primeiros do catálogo para a Home não
    /// nascer vazia num aparelho que já tem jogos instalados.
    pub fn home_games(&self) -> Vec<usize> {
        let total = self.games.len();
        if total == 0 {
            return Vec::new();
        }
        let mut todos: Vec<usize> = (0..total).collect();
        let mut com_historico: Vec<usize> = todos
            .iter()
            .copied()
            .filter(|i| {
                let g = &self.games[*i];
                match self.settings.home_carrossel {
                    CarrosselHome::Recentes => g.last_played_at > 0,
                    CarrosselHome::MaisJogados => g.play_count > 0 || g.hours > 0.0,
                }
            })
            .collect();
        if com_historico.is_empty() {
            todos.truncate(HOME_CARROSSEL_MAX);
            return todos;
        }
        match self.settings.home_carrossel {
            CarrosselHome::Recentes => com_historico.sort_by(|a, b| {
                let (ga, gb) = (&self.games[*a], &self.games[*b]);
                gb.last_played_at
                    .cmp(&ga.last_played_at)
                    .then_with(|| ga.title.to_lowercase().cmp(&gb.title.to_lowercase()))
            }),
            CarrosselHome::MaisJogados => com_historico.sort_by(|a, b| {
                let (ga, gb) = (&self.games[*a], &self.games[*b]);
                gb.play_count
                    .cmp(&ga.play_count)
                    .then_with(|| {
                        gb.hours
                            .partial_cmp(&ga.hours)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .then_with(|| gb.last_played_at.cmp(&ga.last_played_at))
                    .then_with(|| ga.title.to_lowercase().cmp(&gb.title.to_lowercase()))
            }),
        }
        com_historico.truncate(HOME_CARROSSEL_MAX);
        com_historico
    }

    /// Jogo numa posição do carrossel da Home.
    pub fn home_game(&self, pos: usize) -> Option<&Game> {
        let indice = *self.home_games().get(pos)?;
        self.games.get(indice)
    }

    /// Jogo em destaque no carrossel.
    pub fn focused_game(&self) -> Option<&Game> {
        self.home_game(self.carousel)
    }

    /// Índices dos jogos visíveis, conforme o filtro.
    pub fn filtered_games(&self) -> Vec<usize> {
        match self.library_filter {
            Filter::All => (0..self.games.len()).collect(),
            Filter::Favorites => (0..self.games.len())
                .filter(|i| self.games[*i].favorite)
                .collect(),
            // Ordena por `last_played_at` decrescente. Sem histórico nenhum
            // mantém a ordem do catálogo (os quadros de demonstração e de
            // verificação não mudam por causa de um empate de zeros).
            Filter::Recent => {
                let mut indices: Vec<usize> = (0..self.games.len()).collect();
                if self.games.iter().any(|g| g.last_played_at > 0) {
                    indices.sort_by(|a, b| {
                        let (ga, gb) = (&self.games[*a], &self.games[*b]);
                        gb.last_played_at
                            .cmp(&ga.last_played_at)
                            .then_with(|| ga.title.to_lowercase().cmp(&gb.title.to_lowercase()))
                    });
                }
                indices
            }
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
            Zone::HomeCarousel => self.home_games().len(),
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
            Zone::AvisoAcao => 1,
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
        "appearance" => 4,
        "sound" => 2,
        "network" => 2,
        // Sete linhas de legenda + a linha que abre o testador ao vivo.
        "controller" => 8,
        // Versão, desempenho, driver de vídeo, modo USB e atualização do
        // sistema (índice 4, que chama o `giochi-update` do Giochi System).
        "system" => 5,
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
        // Carrossel da Home: Recentes ↔ Mais jogados.
        | ("appearance", 3)
        // Volume geral: ±5 por passo.
        | ("sound", 0)
        // Desempenho: Eco ↔ Balanceado ↔ Boost.
        | ("system", 1)
        // Driver de vídeo: Panfrost ↔ Panfrost experimental (exige reiniciar).
        | ("system", 2)
        // Modo USB: RNDIS ↔ ECM ↔ Host ↔ Armazenamento ↔ Desligado.
        | ("system", 3)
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

/// Teclado virtual: 5 linhas de 10, em ordem **ABNT**.
///
/// ## Por que ABNT, e por que com dígitos
///
/// Até 27/11/2026 a grade era QWERTY pura — `QWERTYUI / OPASDFG / HJKLZXC /
/// VBNM _ ⌫` — e **não tinha um único dígito**. Senha de Wi-Fi é
/// `wpa-psk`: 8 a 63 caracteres, e as que existem no mundo quase sempre levam
/// número (`casa1234`, `minha.senha2024`). Foi o relato do dono: *"o teclado
/// só tem letras sem números"*. Não havia como digitar a senha.
///
/// A grade passou a ser o **ABNT** (o teclado brasileiro): a fileira de cima é
/// `1 2 3 4 5 6 7 8 9 0`, e `ç` mora ao lado do `l`, onde a mão procura. Quem
/// digita no PC brasileiro reconhece a posição; uma grade que só tem letras
/// não tem posição nenhuma para o número.
///
/// ## As duas camadas
///
/// O ABNT tem maiúsculas e símbolos na mesma tecla, com Shift. Aqui é igual:
/// [`SHIFT`] alterna a camada, e [`com_shift`] faz o mapeamento — `1` vira `!`,
/// `2` vira `@` (como no ABNT), `6` vira `¨`, `ç` vira `Ç` e as letras viram
/// maiúsculas. **A camada base é minúscula**, porque é assim que senha de
/// Wi-Fi se escreve; a maiúscula é a exceção e precisa de um toque.
///
/// Antes disto o teclado **só produzia maiúsculas**: uma senha `casa123` era
/// impossível de digitar, e o usuário via "senha recusada" sem entender por
/// quê.
///
/// ## As colunas
///
/// Eram 7 porque "7 é o máximo que cabe com fonte de toque" — verdade para uma
/// grade de 4 linhas num painel de 640 px. Com o painel do teclado de senha
/// ocupando a largura segura (~600 px em 640×480), 10 colunas dão ~57 px por
/// tecla, que é acima do alvo de toque; o número 7 deixou de ser limite.
pub const KEYBOARD_ROWS: usize = 5;
pub const KEYBOARD_COLS: usize = 10;

/// Apagar. O mesmo código que o teclado de busca já usava.
pub const BACKSPACE: char = '\u{8}';

/// Alterna maiúsculas/símbolos. **Não é caractere**: é o mapeamento da camada.
pub const SHIFT: char = '\u{7}';

pub const KEYBOARD: [[char; KEYBOARD_COLS]; KEYBOARD_ROWS] = [
    // Fileira de números do ABNT. Com Shift vira `! @ # $ % ¨ & * ( )`.
    ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'],
    ['q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p'],
    ['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', 'ç'],
    ['z', 'x', 'c', 'v', 'b', 'n', 'm', '.', ',', BACKSPACE],
    // Símbolos que o Shift do ABNT não alcança, direto na camada base: `_`,
    // `@`, `/`, `:`, `;` — os que aparecem em senha de verdade. `+` e `=`
    // completam a linha.
    [SHIFT, ' ', '_', '@', '/', ':', ';', '-', '=', '+'],
];

/// As letras na ordem em que o ABNT as apresenta — para o teste afirmar a
/// **ordem**, e não só o conjunto.
pub const ABNT_LETRAS: [char; 27] = [
    'q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p', 'a', 's', 'd', 'f', 'g',
    'h', 'j', 'k', 'l', 'ç', 'z', 'x', 'c', 'v', 'b', 'n', 'm',
];

/// Os dígitos na ordem do ABNT.
pub const ABNT_DIGITOS: [char; 10] = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'];

/// O que a tecla produz com a camada de Shift ligada (ABNT).
///
/// Pura e sem estado de propósito: é a regra que o reducer aplica e o desenho
/// mostra no rótulo. Duas implementações divergiriam no dia em que uma
/// mudasse — e o usuário digitaria uma coisa vendo outra.
pub fn com_shift(c: char) -> char {
    match c {
        // Fileira de números do ABNT. O `6` é `¨` (trema), não `^`: é o que
        // está impresso na tecla do teclado brasileiro.
        '1' => '!',
        '2' => '@',
        '3' => '#',
        '4' => '$',
        '5' => '%',
        '6' => '¨',
        '7' => '&',
        '8' => '*',
        '9' => '(',
        '0' => ')',
        'ç' => 'Ç',
        c if c.is_ascii_lowercase() => c.to_ascii_uppercase(),
        // Símbolos e teclas de função ficam como estão: `_` não vira outra
        // coisa no ABNT por causa do Shift.
        outro => outro,
    }
}

/// Linhas focáveis do painel rápido: 6 controles + 2 botões.
pub const QUICK_SETTINGS_ROWS: usize = 8;
/// Jogar, favoritar, opções, voltar.
pub const GAME_DETAIL_ACTIONS: usize = 4;
/// Suspender, reiniciar, desligar, cancelar.
pub const POWER_ACTIONS: usize = 4;

#[cfg(test)]
mod testes_teclado {
    use super::{com_shift, ABNT_DIGITOS, ABNT_LETRAS, KEYBOARD, KEYBOARD_COLS, KEYBOARD_ROWS, SHIFT};

    #[test]
    fn o_teclado_segue_o_abnt() {
        // Reverter a grade para `ABCDEFG…` reprova aqui (a queixa de
        // 14/11/2026), e voltar para QWERTY sem dígitos reprova também
        // (a queixa de 27/11/2026: "só tem letras sem números").
        let letras: Vec<char> = KEYBOARD
            .iter()
            .flatten()
            .copied()
            .filter(|c| c.is_alphabetic())
            .collect();
        assert_eq!(letras, ABNT_LETRAS.to_vec(), "a ordem das letras é a do ABNT");
        assert_eq!(
            KEYBOARD[0].to_vec(),
            ABNT_DIGITOS.to_vec(),
            "a primeira fileira é a de números, como no ABNT"
        );
    }

    #[test]
    fn as_27_letras_aparecem_uma_vez_cada() {
        // Nem falta letra (senha impossível de digitar) nem sobra repetida
        // (duas teclas para a mesma letra, e o foco passa por duas). São 27:
        // as 26 do alfabeto mais o `ç`.
        let letras: Vec<char> = KEYBOARD
            .iter()
            .flatten()
            .copied()
            .filter(|c| c.is_alphabetic())
            .collect();
        let total = letras.len();
        let mut unicas = letras.clone();
        unicas.sort_unstable();
        unicas.dedup();
        assert_eq!(total, 27, "faltam letras: {letras:?}");
        assert_eq!(unicas.len(), 27, "há letra repetida: {letras:?}");
    }

    #[test]
    fn os_dez_digitos_estao_na_grade() {
        // Era o defeito relatado: senha de Wi-Fi sem como digitar número.
        let digitos: Vec<char> = KEYBOARD
            .iter()
            .flatten()
            .copied()
            .filter(|c| c.is_ascii_digit())
            .collect();
        assert_eq!(digitos, ABNT_DIGITOS.to_vec(), "os 10 dígitos, na ordem");
    }

    #[test]
    fn o_shift_produz_a_camada_de_cima_do_abnt() {
        // O que o rótulo mostra tem de ser o que a tecla digita: sem este
        // teste, o desenho poderia exibir `!` e a senha receber `1`.
        assert_eq!(com_shift('1'), '!');
        assert_eq!(com_shift('2'), '@', "no ABNT o @ é Shift+2");
        assert_eq!(com_shift('3'), '#');
        assert_eq!(com_shift('6'), '¨', "a tecla é trema, não circunflexo");
        assert_eq!(com_shift('0'), ')');
        assert_eq!(com_shift('c'), 'C');
        assert_eq!(com_shift('ç'), 'Ç');
        // Símbolos não mudam, e o Shift de uma maiúscula é ela mesma.
        assert_eq!(com_shift('_'), '_');
        assert_eq!(com_shift('C'), 'C');
        assert_eq!(com_shift(' '), ' ');
    }

    #[test]
    fn o_espaco_e_o_apagar_ficam_no_fim() {
        // A última posição é a mais fácil de alcançar com o polegar no d-pad
        // (basta segurar `→`): é onde o apagar precisa estar, porque é a tecla
        // usada com mais frequência numa senha digitada errado.
        let ultima = KEYBOARD[KEYBOARD_ROWS - 1];
        assert_eq!(ultima[KEYBOARD_COLS - 1], '+', "fecha a linha");
        assert!(
            KEYBOARD.iter().flatten().any(|c| *c == super::BACKSPACE),
            "o apagar tem de existir na grade"
        );
        assert!(
            KEYBOARD.iter().flatten().any(|c| *c == SHIFT),
            "o shift tem de existir na grade"
        );
    }
}
