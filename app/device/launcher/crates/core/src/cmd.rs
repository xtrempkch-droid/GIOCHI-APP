//! Comandos de entrada.
//!
//! O protótipo usava strings (`'NAV_UP'`, `'CONFIRM'`) e um `switch` com
//! comparação de texto. Aqui são enums: erro de digitação vira erro de
//! compilação, e o `match` do reducer é exaustivo por obrigação do compilador.

/// Direção de navegação no foco.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// Tudo que pode acontecer com o launcher.
///
/// Deixou de ser `Copy` quando passou a carregar listas (`RedesWifi`,
/// `DispositivosBt`): uma varredura devolve `Vec`, e copiar isso a cada
/// despacho seria desperdício. `Clone` basta — o reducer consome o comando.
///
/// `Eq` saiu quando `Catalogo` entrou: `Game` carrega `hours: f32`, e `f32` não
/// é `Eq`. Nada no projeto exigia `Cmd: Eq` (não há `HashSet<Cmd>` nem ordenação
/// por comando) — `PartialEq` é o que os testes usam.
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    /// Direcional (d-pad ou analógico).
    Nav(Dir),
    /// Botão de confirmação (A).
    Confirm,
    /// Botão de voltar (B).
    Back,
    /// Botão de detalhes/opções (X).
    Options,
    /// Botão de busca (Y).
    Search,

    /// Aba anterior (L1 / ombro esquerdo).
    TabPrev,
    /// Próxima aba (R1 / ombro direito).
    TabNext,
    /// Sub-aba anterior (L2 / gatilho esquerdo).
    ///
    /// Hierarquia igual à do controle: L1/R1 troca de aba, L2/R2 troca de
    /// sub-aba dentro dela. Existe porque as sub-abas só eram alcançáveis
    /// movendo o foco até a faixa delas e andando de lado — "a navegação está
    /// como somente esquerda ou direita". Agora a troca funciona de qualquer
    /// ponto da aba, sem tirar o usuário de onde ele está olhando.
    SubPrev,
    /// Sub-aba seguinte (R2 / gatilho direito).
    SubNext,

    /// Abre/fecha o painel de ajustes rápidos (Select).
    ToggleQuickSettings,

    /// Toque curto no botão de energia.
    PowerShort,
    /// Toque longo no botão de energia.
    PowerHold,

    /// Acordar da suspensão.
    Wake,
    /// Reiniciar a partir do estado inicial.
    Reboot,
    /// Encerrar o boot simulado.
    BootDone,

    /// Esconder o toast atual.
    HideToast,

    /// Alternar Wi-Fi.
    ToggleWifi,
    /// Alternar Bluetooth.
    ToggleBluetooth,
    /// Alternar HUD de performance.
    ToggleHud,

    /// Alternar filtro da biblioteca.
    SetFilter(state::Filter),
    /// Definir modo de desempenho.
    SetPerf(state::Perf),
    /// Somar/subtrair volume, em passos de 5.
    AdjustVolume(i8),
    /// Somar/subtrair brilho, em passos de 5.
    AdjustBrightness(i8),
    /// Definir volume absoluto (toque no slider).
    SetVolume(u8),
    /// Definir brilho absoluto (toque no slider).
    SetBrightness(u8),

    /// Digitar um caractere na busca.
    SearchPush(char),
    /// Apagar o último caractere da busca.
    SearchBackspace,

    /// Atualizar leituras do HUD.
    TickHud,

    /// Atualizar o nível de bateria. `None` = sem leitura.
    SetBattery(Option<u8>),
    /// Temperatura do SoC em °C. `None` = sem sensor; a HUD mostra `—`.
    ///
    /// Comando separado de `SetBattery` porque as duas leituras falham por
    /// motivos diferentes (gauge ausente × zona térmica ausente) e a UI precisa
    /// poder mostrar uma sem a outra.
    SetTemperature(Option<u16>),
    /// Informar se há controle conectado.
    SetPad(bool),

    /// O que está instalado **mudou**: troca as duas listas.
    ///
    /// ## Por que é um comando do núcleo
    ///
    /// A detecção (varrer `/opt|/user/{games,apps}`) é efeito de disco e mora no
    /// `ui-sdl`. O que ela produz, porém, é **estado**, e trocar `games`/`apps`
    /// atrás das costas do reducer deixaria duas verdades sobre seleção e foco:
    /// `selected_game` e `carousel` são índices nessas listas, e um índice que
    /// apontava para o item 3 não aponta para nada quando sobram dois.
    ///
    /// O caso real, medido em 01/12/2026: o usuário instalou um jogo pelo painel
    /// com o launcher já rodando, e o cartão só apareceu no boot seguinte —
    /// "não detecta o jogo instalado". Detectar sem reancorar teria trocado
    /// aquele defeito por outro pior: um destaque apontando para fora da lista.
    Catalogo { jogos: Vec<state::Game>, apps: Vec<state::App> },

    // ── comandos de ponteiro/toque ─────────────────────────────
    //
    // O gamepad só consegue *mover* o foco; um dedo escolhe um alvo direto.
    // Sem estes comandos, a UI teria de simular dezenas de `Nav` para chegar
    // ao item tocado — e o resultado dependeria da ordem do layout.

    /// Move o foco para uma posição específica.
    FocusAt(focus::Zone, usize),
    /// Vai direto para uma aba.
    GoTab(state::Tab),
    /// Abre o detalhe do jogo pelo índice no catálogo.
    OpenGame(usize),
    /// Age sobre o app pelo índice.
    OpenApp(usize),
    /// Vai direto para uma categoria de configuração.
    GoSettingsCat(usize),

    // ── Wi-Fi e Bluetooth ────────────────────────────────────
    //
    // A UI **pede**; quem executa é o `ui-sdl` (`wpa_cli`, `bluetoothctl`).
    // O núcleo continua puro: estes comandos só mudam o que a tela sabe.

    /// Abre a lista de redes. Dispara `Cmd::PediScanWifi` do lado da UI.
    AbrirWifi,
    /// Uma varredura terminou.
    ///
    /// ## Por que `conectado` e `erro` são campos separados
    ///
    /// Eram **um** `Option<String>` só, e os dois produtores o preenchiam com
    /// significados diferentes: `escanear_wifi` punha ali o SSID conectado, e
    /// `com_erro` punha a mensagem de falha. O reducer chamava o campo de
    /// `erro` e o guardava em `sem_fio.erro` — então estar conectado fazia a
    /// tela dizer **"Erro: MinhaRede"**, e o `sem_fio.conectado` nunca era
    /// atualizado pela varredura.
    ///
    /// Era o defeito relatado em 27/11/2026: *"o wifi finge que conecta — ele
    /// aparece conectado na aba Config/Rede e BT mas não conecta"*. Dois fatos
    /// com um campo só produziam os dois sintomas ao mesmo tempo.
    RedesWifi {
        redes: Vec<crate::state::Rede>,
        /// SSID **de fato** conectado (`wpa_state=COMPLETED`), ou `None`.
        conectado: Option<String>,
        /// Por que a varredura não produziu lista. Separado do anterior.
        erro: Option<String>,
        /// O console alcança a internet? `None` = não medido (sem rádio).
        ///
        /// Vem junto da varredura porque é o momento em que o estado de rede
        /// muda: conectar ou cair uma rede muda as duas respostas ao mesmo
        /// tempo, e um `Cmd` separado poderia publicar metade do par.
        internet: Option<bool>,
    },
    /// Começou a varrer: a UI mostra "procurando…" em vez de lista vazia.
    EscaneandoWifi(bool),
    /// Escolheu a linha da lista. Rede protegida abre o teclado; aberta conecta.
    EscolherRede(usize),
    /// Confirmou a senha digitada.
    ConectarSenha,
    /// A rede **salva** não autenticou: a credencial guardada está errada.
    ///
    /// Existe porque "senha recusada" numa rede já salva não tem onde ser
    /// digitada de novo: a lista conecta direto em rede `salva`, e sem este
    /// comando o usuário via o erro e não tinha ação. O reducer reabre o
    /// teclado com o SSID e o motivo, e o `ui-sdl` já removeu a entrada velha
    /// do supplicant — sem isso o próximo `select_network` repetiria a mesma
    /// senha e falharia igual.
    RedeSalvaRecusada { ssid: String, motivo: String },
    /// Cancelou a senha (não conecta).
    CancelarSenha,
    /// Alterna mostrar a senha em claro. Não muda o valor, só o desenho.
    MostrarSenha,
    /// Resultado de uma tentativa de conexão. `None` = deu certo.
    ResultadoWifi(Option<String>),
    /// Conectou, mas a rede **não** foi salva no `wpa_supplicant.conf`.
    ///
    /// Carrega o SSID para a mensagem poder nomear a rede.
    ///
    /// ## Por que é um comando e não um `eprintln`
    ///
    /// Porque até 15/11/2026 o `save_config` falhava e só saía no stderr, que
    /// ninguém lê no aparelho. O usuário conectava, reiniciava, e o aparelho
    /// estava desconectado sem uma pista — a senha tinha de ser digitada de
    /// novo, e nada explicava por quê.
    ///
    /// Medido no X55 em 15/11/2026: `/etc/wpa_supplicant.conf` não tem
    /// `update_config=1`, então `save_config` responde `FAIL`. Até a imagem
    /// ganhar essa linha (é do **Giochi System**), a conexão vale só até o
    /// próximo boot — e a tela tem de dizer isso.
    ConectarSemSalvar(String),
    /// O que este aparelho tem de rádio. Enviado uma vez, na abertura.
    ///
    /// Não é resultado de varredura: é **capacidade**. Um aparelho sem rádio
    /// (R35S) nunca vai ter rede, e a tela precisa dizer isso em vez de
    /// "procurando…" para sempre ou "não conectado", que sugere que dá.
    CapacidadesSemFio { wifi: bool, bluetooth: bool },
    AbrirBluetooth,
    DispositivosBt(Vec<crate::state::DispositivoBt>, Option<String>),
    EscaneandoBt(bool),
    /// Escolheu um dispositivo da lista para parear.
    ParearBt(usize),
    ResultadoBt(Option<String>),

    // ── idioma e tema ────────────────────────────────────────
    //
    // Os dois são escolha do usuário e persistem em `/user/.config/giochi/`.
    // Viajam como comando porque quem grava o arquivo é o `ui-sdl` — o núcleo
    // não toca em disco, e o reducer continua puro.
    //
    // O idioma tem **dois** comandos de propósito: `TrocarIdioma` é a linha da
    // aba Config, e `IdiomaEscolhido` é a tela de boas-vindas. Separados porque
    // a boas-vindas fecha ao escolher e a linha de Config não muda de tela; um
    // comando só obrigaria o reducer a adivinhar onde estava o usuário.
    TrocarIdioma(crate::idioma::Idioma),
    IdiomaEscolhido(crate::idioma::Idioma),
    TrocarTema(crate::tema::Tema),

    // ── atualização do sistema (OTA) ─────────────────────────
    //
    // O núcleo decide e mostra; quem executa `/usr/bin/giochi-update` é o
    // `ui-sdl` (thread própria, como o Wi-Fi). Estes comandos trazem o
    // resultado de volta ao estado.
    /// Resultado de `--status`, `--check` ou `--baixar`.
    ///
    /// `abrir` = o usuário pediu a verificação (A na linha 4): só então a
    /// confirmação é empilhada. A leitura inicial (`--status`) preenche a linha
    /// sem abrir tela nenhuma.
    AtualizacaoEstado {
        estado: crate::state::Atualizacao,
        abrir: bool,
    },
    /// Fase intermediária publicada pelo worker (ex.: `Baixando`).
    AtualizacaoFase(Option<crate::state::FaseAtualizacao>),
    /// Resultado de `--instalar`: `Ok` = imagem gravada e reiniciando; `Err` =
    /// mensagem do aplicador, mostrada no toast.
    AtualizacaoInstalada(Result<String, String>),
}

impl Cmd {
    /// Este comando manda **conectar** com a senha que está no campo?
    ///
    /// ## Por que isto precisa existir
    ///
    /// O `ui-sdl` executa o `wpa_cli` em `executar_pedido`, que roda **antes**
    /// do reducer. Quem aperta `A` no botão Conectar envia `Cmd::Confirm` — e o
    /// reducer traduz isso em `Cmd::ConectarSenha`, que o `executar_pedido`
    /// nunca vê. A consequência, medida em 15/11/2026: a tela fechava, o toast
    /// dizia "Conectando a X...", e **nenhum comando saía** para o sistema.
    ///
    /// A regra fica aqui, em uma definição só, e os dois lados a consultam. Duas
    /// cópias da condição envelheceriam diferente — é o mesmo motivo pelo qual
    /// `settings_ajustavel` é consultada pelo reducer e pelo desenho.
    pub fn pede_conexao(&self, state: &state::State) -> bool {
        match self {
            Cmd::ConectarSenha => true,
            Cmd::Confirm => {
                state.focus.zone == focus::Zone::PasswordActions
                    && state.top_overlay() == Some(state::Overlay::WifiPassword)
            }
            _ => false,
        }
    }

    /// Comando que só existe porque uma pessoa mexeu no aparelho.
    ///
    /// É o que separa "o usuário pressionou algo" de "o sistema reportou algo".
    /// Só o primeiro acorda a tela: uma leitura de bateria que chega enquanto o
    /// aparelho dorme não pode acendê-lo, senão a tela ligaria sozinha.
    pub fn is_user_input(&self) -> bool {
        match self {
            Cmd::Nav(_)
            | Cmd::Confirm
            | Cmd::Back
            | Cmd::Options
            | Cmd::Search
            | Cmd::TabPrev
            | Cmd::TabNext
            | Cmd::SubPrev
            | Cmd::SubNext
            | Cmd::ToggleQuickSettings
            | Cmd::PowerShort
            | Cmd::PowerHold
            | Cmd::ToggleWifi
            | Cmd::ToggleBluetooth
            | Cmd::ToggleHud
            | Cmd::SetFilter(_)
            | Cmd::SetPerf(_)
            | Cmd::AdjustVolume(_)
            | Cmd::AdjustBrightness(_)
            | Cmd::SetVolume(_)
            | Cmd::SetBrightness(_)
            | Cmd::SearchPush(_)
            | Cmd::SearchBackspace
            | Cmd::FocusAt(_, _)
            | Cmd::GoTab(_)
            | Cmd::OpenGame(_)
            | Cmd::OpenApp(_)
            | Cmd::GoSettingsCat(_)
            | Cmd::AbrirWifi
            | Cmd::AbrirBluetooth
            | Cmd::EscolherRede(_)
            | Cmd::ConectarSenha
            | Cmd::CancelarSenha
            | Cmd::MostrarSenha
            | Cmd::ParearBt(_)
            | Cmd::TrocarIdioma(_)
            | Cmd::IdiomaEscolhido(_)
            | Cmd::TrocarTema(_) => true,

            // Relógio do HUD, bateria, temperatura, presença de controle, boot
            // e o próprio despertar não vêm de um dedo ou de um botão.
            Cmd::TickHud
            | Cmd::CapacidadesSemFio { .. }
            | Cmd::RedesWifi { .. }
            | Cmd::EscaneandoWifi(_)
            | Cmd::ResultadoWifi(_)
            | Cmd::RedeSalvaRecusada { .. }
            | Cmd::ConectarSemSalvar(_)
            | Cmd::DispositivosBt(_, _)
            | Cmd::EscaneandoBt(_)
            | Cmd::ResultadoBt(_)
            | Cmd::SetBattery(_)
            | Cmd::SetTemperature(_)
            // A detecção roda sozinha de 2 em 2 s; acender a tela por causa
            // dela faria o aparelho dormindo acordar sem ninguém tocar nele.
            | Cmd::Catalogo { .. }
            | Cmd::SetPad(_)
            | Cmd::BootDone
            | Cmd::HideToast
            | Cmd::Wake
            | Cmd::Reboot
            | Cmd::AtualizacaoEstado { .. }
            | Cmd::AtualizacaoFase(_)
            | Cmd::AtualizacaoInstalada(_) => false,
        }
    }
}

use crate::focus;
use crate::state;
