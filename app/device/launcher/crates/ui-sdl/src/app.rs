//! Laço do aplicativo: eventos → comandos → estado → desenho.
//!
//! A regra que mantém isso simples: **a UI não decide nada**. Ela traduz
//! entrada em `Cmd`, chama o reducer e desenha o resultado. Toda a lógica
//! (navegação, pilha, permissões) vive no crate `core`, que é testável sem
//! placa.

use giochi_launcher_core::idioma::Idioma;
use giochi_launcher_core::tema::Tema;
use giochi_launcher_core::{
    Cmd, Dir, GamepadFrame, Mapper, Screen, State, Tab, Zone,
};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;

use crate::backlight::Backlight;
use crate::draw::{Painter, Rotation};
use crate::power::{PowerAction, PowerWatch};
use crate::system::{Acao, TentativaUnica};
use crate::volume::{abrir_mixer, MixerBox, Repeticao, Volume};
use crate::input_evdev::EvdevInput;
use crate::theme;
use crate::views::{self, Hit, Layout};

/// Quadros de boot antes de entrar na interface (~1 s a 60 Hz).
const BOOT_FRAMES: u32 = 60;

/// De quanto em quanto tempo conferir se o que está instalado mudou.
///
/// Dois segundos é o mesmo intervalo da releitura do `/dev/input`, e pelo mesmo
/// motivo: é rápido o bastante para o usuário não concluir "não detecta" e
/// barato o bastante para não custar quadro. A conferência em si é uma `stat`
/// por raiz (ver [`crate::catalogo::impressao`]); a varredura completa só roda
/// quando a assinatura muda.
const CATALOGO_POLL_S: f32 = 2.0;

pub struct App {
    pub state: State,
    mapper: Mapper,
    /// Último quadro do controle, para o testador ao vivo.
    ultimo_frame: GamepadFrame,
    painter: Painter,
    layout: Layout,
    /// Entrada por evdev. O SDL é usado só para desenhar — ver `input_evdev`.
    evdev: EvdevInput,
    window_size: (u32, u32),
    boot_frames: u32,
    /// Quadros realmente desenhados — divisor de `--desempenho`.
    quadros: u64,
    start_was_down: bool,
    fps_frames: u32,
    fps_elapsed: f32,
    /// Uma vez que a fonte falha, não repete o aviso a cada quadro.
    font_warned: bool,
    /// Só redesenha quando algo mudou.
    ///
    /// A UI é praticamente estática: sem animação, dois quadros seguidos são
    /// idênticos. Redesenhar 60 vezes por segundo uma tela que não mudou é gasto
    /// puro de CPU e bateria num portátil.
    ///
    /// Só redesenhar quando algo muda é mais barato que cachear textura: o
    /// catálogo é pequeno, mas o custo de recriar cada texto por quadro aparece
    /// no RK3326. Como não há animação, dois quadros seguidos são idênticos.
    dirty: bool,
    /// Tempo restante do aviso na tela, em segundos.
    toast_timer: f32,
    /// Último minuto desenhado, para atualizar o relógio.
    last_minute: u64,
    /// Tempo restante até reconferir o arquivo de rotação.
    rotation_poll: f32,
    /// Último valor de rotação que o arquivo pediu e a guarda do toolkit
    /// descartou. Serve para avisar **uma vez**, não a cada segundo.
    rotation_ignorada: Option<Rotation>,
    /// Bateria e temperatura do sistema. Ver `crate::energia`.
    energia: crate::energia::Energia,
    /// Tempo restante até a próxima leitura de energia.
    ///
    /// Separado da rotação de propósito: bateria muda em minutos, e girar a
    /// tela é uma ação humana. Um intervalo só para os dois obrigaria a escolher
    /// entre reler bateria rápido demais ou girar devagar demais.
    energia_poll: f32,
    /// Já saiu alguma linha `energia:` no log.
    ///
    /// A primeira é sempre registrada, mesmo sem mudança: é ela que diz ao
    /// operador se o aparelho tem medidor de bateria e sensor de temperatura.
    /// Depois disso, só quando algo muda — senão a linha vira ruído de 5 em 5 s.
    energia_registrada: bool,
    /// Backlight: apagar ao dormir, restaurar ao acordar.
    backlight: Backlight,
    /// Botão de energia físico.
    power: PowerWatch,
    /// Volume real do mixer (não só o número da UI).
    volume: Volume<MixerBox>,
    /// Repetição das teclas de volume enquanto seguradas.
    rep_cima: Repeticao,
    rep_baixo: Repeticao,
    /// Mensagem da última tentativa de desligar/reiniciar que falhou.
    aviso_sistema: Option<String>,
    /// Evita reexecutar `poweroff`/`reboot` a cada quadro quando falham.
    tentativa_desligar: TentativaUnica,
    /// Varredura e conexão de Wi-Fi/Bluetooth. Ver `crate::semfio`.
    sem_fio: crate::semfio::SemFio,
    /// Atualização do sistema (OTA): chama `/usr/bin/giochi-update` numa
    /// thread. Ver `crate::atualizacao`.
    atualizador: crate::atualizacao::Atualizador,
    /// Assinatura do que estava instalado na última revisão.
    ///
    /// `None` = ainda não revisou. É o que impede a primeira revisão de
    /// re-detectar à toa logo depois de o `main` já ter detectado.
    catalogo_visto: Option<crate::catalogo::Impressao>,
    /// Tempo restante até a próxima conferência do catálogo.
    catalogo_poll: f32,
    /// Camada de efeitos do tema `StarDust`. Inativa no tema padrão.
    efeitos: crate::efeitos::Efeitos,
    /// Tempo acumulado até o próximo quadro da animação de efeitos.
    efeitos_acum: f32,
    /// Cadência da animação de efeitos, em Hz.
    efeitos_fps: f32,
    /// A animação do carrossel 3D está congelada?
    ///
    /// `--dump-frame`: sem isso a fase avançaria entre a abertura e a captura,
    /// e duas execuções do mesmo comando dariam BMPs diferentes — o que
    /// invalidaria a comparação de quadro que o projeto usa como prova.
    animacao_congelada: bool,
}

/// Duração do aviso, igual ao protótipo.
const TOAST_SECONDS: f32 = 2.2;

impl App {
    /// Grava o último quadro em BMP. Ver `Painter::save_frame`.
    pub fn save_frame(&self, path: &str) -> Result<(), String> {
        self.painter.save_frame(path)
    }

    /// Chamadas de desenho feitas até agora (`--desempenho`).
    pub fn chamadas_de_desenho(&self) -> u64 {
        self.painter.chamadas()
    }

    /// Quantos quadros foram **desenhados** (o `render` sai cedo quando nada
    /// mudou). É o divisor certo de "chamadas por quadro": dividir pelo número
    /// de iterações do laço dava 10 num quadro que custa centenas — a régua
    /// medindo a intenção.
    pub fn quadros_desenhados(&self) -> u64 {
        self.quadros
    }

    /// Constrói o app.
    ///
    /// `idioma_forcado` vem de `--idioma`: existe para o diagnóstico poder abrir
    /// qualquer idioma sem tocar em `/user/.config/giochi/language`. Ele precisa
    /// ser **parâmetro** e não estado do `State`, porque `App::new` é quem lê o
    /// arquivo — e ler o arquivo depois do pedido o sobrescreveria em silêncio.
    /// A primeira versão desta mudança fazia isso: `--idioma pt` abria em inglês
    /// e o log dizia `idioma: English (en) — primeira abertura, o padrão é
    /// inglês`, logo abaixo de `--idioma: Portuguese (pt)`. Duas linhas
    /// contraditórias no mesmo log, que é a ferramenta medindo a intenção.
    pub fn new(
        painter: Painter,
        mut state: State,
        evdev: EvdevInput,
        idioma_forcado: Option<Idioma>,
        tema_forcado: Option<Tema>,
    ) -> Self {
        // O `giochi-init` já restaurou o brilho salvo no boot. Ler o hardware
        // evita a UI mostrar um número que não corresponde à tela — e evita o
        // app sobrescrever a escolha do usuário com um padrão de código.
        //
        // Fica fora do literal da struct para poder mexer em `state` antes dele
        // ser movido, e também porque a ordem importa: ler primeiro, montar
        // depois.
        // O botão de energia existe como **entrada** em alguns aparelhos e não
        // em outros: o X55 tem `rk805 pwrkey` (KEY_POWER = 116), o **R35S não
        // declara nenhum** — o botão dele corta energia no hardware e nunca
        // chega ao kernel. Sem saber disso, o toque curto para dormir parece bug.
        //
        // Lido do `/sys` porque é o que o kernel promete; o que ele **entrega**
        // ao apertar é outra pergunta (`aparelho.sh input`).
        if let Some(codigos) = capacidades_do_kernel() {
            if !giochi_launcher_core::capacidades::tem_power(&codigos) {
                crate::log::registrar!(
                    "aviso: nenhum /dev/input declara KEY_POWER ({} código(s) no total); \
                     toque curto para dormir indisponível neste aparelho — \
                     o menu de energia continua no START",
                    codigos.len()
                );
            }
        }

        let mut backlight = Backlight::discover();
        if let Some(pct) = backlight.fracao_atual() {
            state.settings.brightness = pct;
        }
        // `/user/config/launcher.json` (GIOCHI-APP#10) guarda o percentual
        // escolhido e vence o arquivo legado; reaplicá-lo também mantém o
        // `/user/.config/giochi/brightness` (que o `giochi-init` lê) em dia.
        if let Some(pct) = crate::preferencias::brilho_salvo_perfil() {
            backlight.definir_fracao(pct);
            state.settings.brightness = pct;
        }

        // Volume: o sistema não guarda estado ALSA (não há `alsactl` no init),
        // então a escolha do usuário vive em /user/.config/giochi/volume e é
        // reaplicada aqui. Ler o hardware primeiro e o arquivo depois garante
        // que a intenção do usuário vence o padrão do codec.
        let mut volume = Volume::novo(abrir_mixer());
        if volume.disponivel() {
            volume.restaurar_salvo();
        }
        if let Some(pct) = crate::preferencias::volume_salvo_perfil() {
            volume.definir(pct);
        }
        state.settings.volume = volume.atual();
        crate::log::registrar!(
            "volume: {}% ({})",
            volume.atual(),
            if volume.disponivel() {
                "mixer ALSA encontrado"
            } else {
                "sem mixer; a UI funciona sem som"
            }
        );

        // O estado pode **já** vir pedindo varredura: `--rede-real` marca
        // `escaneando` antes da janela abrir, e o retorno de um jogo reabre o
        // `App` com o estado que estava na tela. `sync_sem_fio` só enxerga
        // transições, então o pedido inicial sai aqui — sem isto a tela de
        // Wi-Fi fica "procurando…" para sempre e nenhum `wpa_cli` roda.
        let sem_fio = crate::semfio::SemFio::novo();
        // Capacidade vai para o estado **antes** de qualquer tela abrir: um
        // aparelho sem rádio (R35S) precisa que a linha diga "sem rádio" na
        // primeira vez que o usuário olhar, não depois de tentar.
        let capacidades = sem_fio.capacidades();
        if state.sem_fio.escaneando {
            sem_fio.pedir(crate::semfio::Pedido::EscanearWifi);
        }
        if state.sem_fio.bt_escaneando {
            sem_fio.pedir(crate::semfio::Pedido::EscanearBt);
        }

        // Atualização do sistema: a leitura local (`--status --json`, sem
        // rede) preenche a linha de Config › Sistema já na abertura.
        let atualizador = crate::atualizacao::Atualizador::novo();
        atualizador.pedir(crate::atualizacao::Pedido::Status);

        // ── idioma e tema ────────────────────────────────────
        //
        // A ordem importa: o idioma é lido **antes** de qualquer tela, porque
        // toda linha de log e todo rótulo dependem dele. `None` não é "inglês":
        // é "ninguém escolheu ainda", e é isso que autoriza a tela de
        // boas-vindas. Devolver o padrão aqui tornaria primeira abertura e
        // escolha explícita indistinguíveis.
        match idioma_forcado.or_else(crate::preferencias::carregar_idioma) {
            Some(idioma) => {
                state.settings.idioma = idioma;
                state.idioma_definido = true;
            }
            None => {
                state.settings.idioma = Idioma::PADRAO;
                state.idioma_definido = false;
            }
        }
        // O tema forçado vence o arquivo e **não grava**: é diagnóstico, como o
        // `--idioma`. A precedência tem de estar aqui, e não em quem chama,
        // porque é este `new` que lê o arquivo — ler depois do pedido o
        // sobrescreveria em silêncio (o defeito que o `--idioma` já teve).
        state.settings.tema = tema_forcado
            .or_else(crate::preferencias::carregar_tema)
            .unwrap_or(Tema::PADRAO);
        state.settings.home_carrossel = crate::preferencias::carregar_home_carrossel();
        crate::log::registrar!(
            "idioma: {} ({}){}",
            state.settings.idioma.nome(),
            state.settings.idioma.codigo(),
            if state.idioma_definido {
                ""
            } else {
                " — primeira abertura, o padrão é inglês"
            }
        );
        // Direções RTL: o `SDL2_ttf` sem HarfBuzz não junta letras árabes nem
        // aplica bidi. Dizer isso no log evita que "o árabe aparece com letras
        // soltas" seja tratado como regressão de desenho — ver `docs/idiomas.md`.
        if state.settings.idioma.dir() == giochi_launcher_core::idioma::Dir::Rtl {
            crate::log::registrar!(
                "aviso: {} é escrita da direita para a esquerda e o SDL2_ttf sem \
                 HarfBuzz não faz shaping; as letras aparecem isoladas e na ordem \
                 do código (limitação declarada, não regressão)",
                state.settings.idioma.nome()
            );
        }
        crate::log::registrar!("tema: {}", state.settings.tema.rotulo());
        crate::log::registrar!(
            "carrossel da home: {} (máx. {} jogos)",
            state.settings.home_carrossel.id(),
            giochi_launcher_core::state::HOME_CARROSSEL_MAX
        );

        let mut state = state;
        state = giochi_launcher_core::update(state, capacidades);

        // Primeira abertura: a escolha do idioma vem antes de tudo.
        //
        // Empilhado **antes** de qualquer outra coisa e com o foco já na linha
        // do idioma atual (inglês), então quem aperta `A` sem mexer em nada
        // confirma o padrão comercial. Durante o `Screen::Boot` o overlay fica
        // atrás da tela de boot — mas ele não é desenhado até `BootDone`, que é
        // quando a interface passa a existir.
        if !state.idioma_definido && !state.has_overlay() {
            state.overlays.push(giochi_launcher_core::Overlay::BoasVindas);
            state.focus = giochi_launcher_core::focus::Focus::at(
                giochi_launcher_core::Zone::IdiomaLista,
                state.settings.idioma.indice(),
            );
        }

        // Primeira abertura depois da atualização: consolida em
        // `/user/config/launcher.json` o que estava nos arquivos de
        // `/user/.config/giochi` (GIOCHI-APP#10). Se o perfil já existe, não
        // toca — cada escolha nova atualiza o campo correspondente.
        crate::preferencias::migrar_perfil(&state);

        // Lido **antes** do literal: `state` é movido para dentro dele, e o
        // campo de efeitos vem depois de `state` na ordem de avaliação.
        let efeitos_do_tema = state.settings.tema.efeitos();
        Self {
            state,
            mapper: Mapper::new(),
            ultimo_frame: GamepadFrame::default(),
            painter,
            layout: Layout::default(),
            evdev,
            window_size: (1280, 720),
            boot_frames: 0,
            quadros: 0,
            start_was_down: false,
            fps_frames: 0,
            fps_elapsed: 0.0,
            font_warned: false,
            dirty: true,
            toast_timer: 0.0,
            last_minute: 0,
            rotation_poll: 0.0,
            rotation_ignorada: None,
            energia: crate::energia::Energia::discover(),
            energia_registrada: false,
            // Zero no primeiro quadro: a barra superior abre com a leitura já
            // feita, em vez de mostrar `—` por dois segundos.
            energia_poll: 0.0,
            backlight,
            power: PowerWatch::novo(),
            volume,
            rep_cima: Repeticao::novo(),
            rep_baixo: Repeticao::novo(),
            aviso_sistema: None,
            tentativa_desligar: TentativaUnica::nova(),
            sem_fio,
            atualizador,
            // A impressão é tirada **agora**: o `main` acabou de detectar, e
            // revisar no primeiro quadro só gastaria uma varredura para
            // chegar ao mesmo resultado.
            catalogo_visto: Some(crate::catalogo::impressao()),
            catalogo_poll: CATALOGO_POLL_S,
            // O **tema** decide: `GiochiDark` não tem efeitos, `StarDust` tem.
            // Uma chave separada ("efeitos on/off") permitiria a combinação que
            // ninguém desenhou — efeitos sobre a paleta de produção — e faria o
            // usuário procurar qual combinação é a boa.
            efeitos: crate::efeitos::Efeitos::novo(efeitos_do_tema),
            efeitos_acum: 0.0,
            efeitos_fps: cadencia_de_efeitos(),
            animacao_congelada: false,
        }
    }

    /// Mostra um aviso na tela a partir da camada de UI.
    ///
    /// Existe para o retorno de um jogo: quando o processo não pôde ser
    /// iniciado, o motivo precisa aparecer — senão o usuário aperta "Jogar",
    /// volta para a Home sem explicação e conclui que o botão está quebrado.
    ///
    /// O temporizador é do `App`, não do estado (ver `tick_toast`), então
    /// precisa ser reiniciado aqui também.
    pub fn avisar(&mut self, mensagem: &str) {
        self.state.toast = giochi_launcher_core::Toast::show(mensagem);
        self.toast_timer = TOAST_SECONDS;
        self.dirty = true;
    }

    /// Pede o estado de volta e **libera a tela**.
    ///
    /// Consome o `App`, então o `Painter` é destruído no fim da função — e com
    /// ele o `WindowCanvas`, que é quem segura o DRM master. É isso que permite
    /// o jogo abrir o KMSDRM: medido no X35H, um segundo processo enquanto o
    /// launcher vive recebe `kmsdrm not available`.
    ///
    /// Também é por isso que esta função existe em vez de um método que só
    /// pausa o desenho: não há como "soltar" o master sem fechar o dispositivo.
    pub fn encerrar(self) -> State {
        // `..` descarta o resto: mapper (evita tecla presa ao voltar), layout,
        // medidores de FPS e o watch de energia.
        let Self { state, .. } = self;
        state
    }

    /// Consome o pedido de lançamento, se houver.
    ///
    /// `take()` e não `clone()`: o pedido vale uma vez. Sem isso o launcher
    /// tentaria iniciar o jogo em todo quadro e nunca mais desenharia nada.
    /// Pede uma ação de rede de fora do laço de entrada.
    ///
    /// Existe pelo mesmo motivo de `--lancar`: sem isto, provar que conectar e
    /// parear funcionam exigiria um dedo na tela — e verificação que depende de
    /// dedo não entra em rodada automatizada.
    pub fn pedir_sem_fio(&mut self, pedido: crate::semfio::Pedido) {
        self.sem_fio.pedir(pedido);
    }

    /// Texto do último aviso, para a linha de comando reportar o resultado.
    pub fn ultimo_aviso(&self) -> Option<&str> {
        self.state
            .toast
            .visible
            .then_some(self.state.toast.message.as_str())
    }

    pub fn tomar_pedido_de_lancamento(&mut self) -> Option<giochi_launcher_core::Pedido> {
        self.state.lancar.take()
    }

    fn dispatch(&mut self, cmd: Cmd) {
        // Rastro de entrada para diagnóstico em campo.
        //
        // Existe porque **não há como ver a tela de fora**: com KMSDRM o
        // `/dev/fb0` não é o buffer que está sendo varrido (devolve lixo), e
        // `--dump-frame` abre um processo novo, que sempre desenha o estado
        // inicial — nenhum dos dois mostra a instância viva.
        //
        // Com `GIOCHI_DEBUG_CMDS=1` cada comando vira uma linha no log, então
        // "apertei e nada aconteceu" deixa de ser adivinhação: se o comando
        // aparece, o app reagiu e o problema é de desenho; se não aparece, o
        // problema é antes do app (mapa, código, driver).
        if std::env::var("GIOCHI_DEBUG_CMDS").is_ok() {
            crate::log::registrar!("cmd: {cmd:?}  tela={:?}", self.state.screen);
        }

        let tela_antes = self.state.screen;
        let brilho_antes = self.state.settings.brightness;
        let volume_antes = self.state.settings.volume;
        let idioma_antes = self.state.settings.idioma;
        let tema_antes = self.state.settings.tema;
        let home_antes = self.state.settings.home_carrossel;
        let driver_antes = self.state.settings.driver_video;
        let usb_antes = self.state.settings.modo_usb;
        let before = self.state.clone();

        // O pedido que só a UI sabe executar é lido **antes** do reducer: são
        // comandos pass-through (o núcleo só declara que alguém precisa agir).
        self.executar_pedido(&cmd);

        let do_jogador = cmd.is_user_input();

        self.state = giochi_launcher_core::update(self.state.clone(), cmd);
        if self.state != before {
            self.dirty = true;
            // A rajada é a resposta visual ao **comando do jogador**, e é
            // chamada por quem sabe que uma tecla chegou — adivinhar comparando
            // estados erraria em `Back` sobre um overlay, que muda a pilha e
            // mais nada.
            //
            // `is_user_input` separa tecla de telemetria: sem ele, a bateria
            // chegando do `energia` a cada 5 s também dispara rajada — medido no
            // Star Dust, o `rastro` sozinho custava 20 chamadas num quadro sem
            // nenhuma tecla apertada.
            if self.efeitos.ativo() && do_jogador {
                let (l, a) = self.painter.logical_size();
                self.efeitos.rajada(l as i32, a as i32);
            }
        }
        self.sync_sem_fio(&before);
        self.sync_backlight(tela_antes, self.state.screen);
        self.sync_brilho(brilho_antes, self.state.settings.brightness);
        self.sync_volume(volume_antes, self.state.settings.volume);
        self.sync_idioma(idioma_antes, self.state.settings.idioma);
        self.sync_tema(tema_antes, self.state.settings.tema);
        self.sync_home_carrossel(home_antes, self.state.settings.home_carrossel);
        self.sync_driver_video(driver_antes, self.state.settings.driver_video);
        self.sync_modo_usb(usb_antes, self.state.settings.modo_usb);
        self.sync_sistema(tela_antes, self.state.screen);
        // Pedido de atualização: o núcleo decidiu o que fazer (`Verificar` na
        // linha 4, `Instalar` na confirmação); quem fala com o `giochi-update`
        // é a thread de `crate::atualizacao`.
        if let Some(pedido) = self.state.pedido_atualizacao.take() {
            match pedido {
                giochi_launcher_core::state::AcaoAtualizacao::Verificar => {
                    crate::log::registrar!(
                        "atualizacao: verificando o canal (giochi-update --check --json)"
                    );
                    self.atualizador.pedir(crate::atualizacao::Pedido::Verificar);
                }
                giochi_launcher_core::state::AcaoAtualizacao::Instalar => {
                    crate::log::registrar!(
                        "atualizacao: confirmado — chamando giochi-update --instalar"
                    );
                    self.atualizador.pedir(crate::atualizacao::Pedido::Instalar);
                }
            }
        }
    }

    /// Comandos que a UI traduz em ação de sistema.
    ///
    /// Só `ConectarSenha` precisa passar por aqui: os outros três efeitos
    /// (varrer, conectar direto, parear) são visíveis no estado, e
    /// `sync_sem_fio` os detecta por diferença. Um comando com efeito só no
    /// estado seria uma segunda rota para o mesmo fato.
    fn executar_pedido(&mut self, cmd: &Cmd) {
        // `pede_conexao` e não `if let Cmd::ConectarSenha`: quem aperta `A` no
        // botão Conectar envia `Confirm`, e o reducer traduz em `ConectarSenha`
        // **depois** que este método já rodou. Comparar só com o comando direto
        // fazia a tela fechar, o toast prometer "Conectando…" e nenhum `wpa_cli`
        // ser chamado — um botão que não conecta nada.
        if cmd.pede_conexao(&self.state) {
            if let Some(ssid) = self.state.sem_fio.alvo.clone() {
                let senha = self.state.sem_fio.senha.clone();
                if senha.is_empty() {
                    // Senha em branco numa rede protegida só produziria um
                    // `FAIL` do supplicant. Dizer o que falta é mais útil.
                    self.avisar("digite a senha (X mostra o que foi digitado)");
                    return;
                }
                self.sem_fio.pedir(crate::semfio::Pedido::Conectar { ssid, senha });
            }
        }
    }

    /// Traduz mudanças de estado em trabalho de sistema.
    ///
    /// O reducer marca **o que** o usuário quer; aqui se descobre **quando**
    /// executar. Comparar antes/depois evita repetir a varredura a cada quadro
    /// — o campo `escaneando` fica verdadeiro por vários segundos.
    fn sync_sem_fio(&mut self, antes: &State) {
        use crate::semfio::Pedido;

        if self.state.sem_fio.escaneando && !antes.sem_fio.escaneando {
            self.sem_fio.pedir(Pedido::EscanearWifi);
        }
        if self.state.sem_fio.bt_escaneando && !antes.sem_fio.bt_escaneando {
            self.sem_fio.pedir(Pedido::EscanearBt);
        }

        // Rede escolhida. Sem o overlay de senha na frente, é conexão direta —
        // rede aberta ou já salva. Com o overlay, o usuário ainda vai digitar.
        if self.state.sem_fio.alvo.is_some()
            && self.state.sem_fio.alvo != antes.sem_fio.alvo
            && self.state.top_overlay() != Some(giochi_launcher_core::Overlay::WifiPassword)
        {
            if let Some(ssid) = self.state.sem_fio.alvo.clone() {
                self.sem_fio.pedir(Pedido::Conectar {
                    ssid,
                    senha: String::new(),
                });
            }
        }

        if let Some(mac) = self.state.sem_fio.bt_alvo.clone() {
            if antes.sem_fio.bt_alvo.as_deref() != Some(mac.as_str()) {
                self.sem_fio.pedir(Pedido::Parear { mac });
            }
        }
    }

    /// Desenha uma vez antes de executar o comando do sistema.
    ///
    /// `poweroff` bloqueia até o sistema parar. Sem este quadro, a tela ficaria
    /// congelada no menu de energia durante todo o desligamento — o usuário
    /// acharia que travou. Aqui ele lê o que está acontecendo.
    fn avisar_antes_de_executar(&mut self, mensagem: &str) {
        self.painter.clear(theme::bg());
        views::mensagem_central(&mut self.painter, mensagem);
        self.painter.present();
        crate::log::registrar!("sistema: {mensagem}");
    }

    /// Executa o desligar/reiniciar de verdade.
    ///
    /// O núcleo só troca a tela: ele é puro e precisa continuar testável sem
    /// hardware. Quem chama `poweroff` é esta camada.
    ///
    /// Se o comando **falhar**, a mensagem vai para a tela — um aparelho que
    /// mostra "Sistema desligado" e continua ligado é pior que um que diz o que
    /// deu errado.
    ///
    /// Esta documentação já afirmou que "no X55 acontece, porque o PMIC não
    /// declara `system-power-controller`". **É falso e foi medido:** o `poweroff`
    /// do X55 corta a energia (03/11/2026). O tratamento de falha continua
    /// correto e necessário; o que saiu foi a causa inventada.
    fn sync_sistema(&mut self, antes: Screen, agora: Screen) {
        // Qualquer saída das telas de sistema libera nova tentativa. Sem isso,
        // depois de uma falha o usuário não conseguiria pedir de novo.
        if !matches!(agora, Screen::Shutdown | Screen::Reboot) {
            self.tentativa_desligar.resetar();
            self.aviso_sistema = None;
        }

        match agora {
            Screen::Shutdown if antes != Screen::Shutdown => {
                if self.tentativa_desligar.primeira_vez() {
                    self.avisar_antes_de_executar("Sistema desligado.");
                    self.aviso_sistema = Some(crate::system::executar(Acao::Desligar));
                    self.dirty = true;
                }
            }
            // A condição vira `guarda` do padrão: o `if` interno só existia
            // para decidir se este braço faz alguma coisa.
            Screen::Reboot
                if antes != Screen::Reboot && self.tentativa_desligar.primeira_vez() =>
            {
                self.avisar_antes_de_executar("Reiniciando...");
                self.aviso_sistema = Some(crate::system::executar(Acao::Reiniciar));
                self.dirty = true;
            }
            _ => {}
        }
    }

    /// Grava o idioma escolhido.
    ///
    /// Compara antes e depois pelo mesmo motivo de `sync_volume`: o `dispatch`
    /// roda em **todo** comando, e escrever o arquivo a cada quadro gastaria o
    /// cartão SD à toa (uma escrita por tecla, para sempre).
    ///
    /// Falha na gravação **avisa**: a escolha continua valendo nesta sessão, mas
    /// some no próximo boot. Silêncio aqui é a mesma família do `save_config` do
    /// Wi-Fi que respondia `FAIL` só no stderr.
    fn sync_idioma(&mut self, antes: Idioma, agora: Idioma) {
        if antes == agora {
            return;
        }
        match crate::preferencias::salvar_idioma(agora) {
            Ok(()) => crate::log::registrar!(
                "idioma: {} -> {} ({})",
                antes.codigo(),
                agora.codigo(),
                agora.nome()
            ),
            Err(e) => crate::log::registrar!(
                "aviso: idioma não salvo ({e}) — a escolha vale até o próximo boot"
            ),
        }
    }

    /// Grava o tema escolhido. Ver `sync_idioma` para o "porquê comparar".
    fn sync_tema(&mut self, antes: Tema, agora: Tema) {
        if antes == agora {
            return;
        }
        match crate::preferencias::salvar_tema(agora) {
            Ok(()) => crate::log::registrar!("tema: {} -> {}", antes.id(), agora.id()),
            Err(e) => crate::log::registrar!("aviso: tema não salvo ({e}) — a escolha vale até o próximo boot"),
        }
        // O tema carrega a camada visual inteira, não só a paleta: o Star Dust
        // *é* a interface com efeitos, e trocar a paleta sem ligar os efeitos
        // deixaria duas variantes visuais idênticas.
        self.efeitos = crate::efeitos::Efeitos::novo(agora.efeitos());
        self.efeitos_acum = 0.0;
        self.dirty = true;
        crate::log::registrar!(
            "efeitos: {} — {}",
            if agora.efeitos() { "ligados" } else { "desligados" },
            crate::efeitos::Efeitos::lista()
        );
    }

    /// Grava a fonte do carrossel da Home. Ver `sync_idioma` para o "porquê
    /// comparar antes de escrever": o `dispatch` roda em todo comando.
    fn sync_home_carrossel(
        &mut self,
        antes: giochi_launcher_core::state::CarrosselHome,
        agora: giochi_launcher_core::state::CarrosselHome,
    ) {
        if antes == agora {
            return;
        }
        match crate::preferencias::salvar_home_carrossel(agora) {
            Ok(()) => crate::log::registrar!(
                "carrossel da home: {} -> {}",
                antes.id(),
                agora.id()
            ),
            Err(e) => crate::log::registrar!(
                "aviso: carrossel da home não salvo ({e}) — a escolha vale até o próximo boot"
            ),
        }
    }

    /// Aplica a escolha do driver de GPU feita em Config › Sistema.
    ///
    /// O sistema escolhe o driver no build (`panfrost` na imagem padrão,
    /// `libmali` experimental com `GIOCHI_WITH_LIBMALI=1`) e os dois não
    /// convivem no mesmo kernel. Por isso escolher o driver que a imagem não
    /// tem é recusado: o estado volta ao driver real, o popup de reinício sai
    /// e um toast explica. Gravar a preferência nesse caso faria o próximo
    /// boot ignorá-la em silêncio.
    ///
    /// Quando a escolha é permitida (o driver da imagem, ou no PC sem GPU
    /// detectada), a preferência é gravada e o popup `Overlay::AvisoReinicio`
    /// que o reducer empilhou continua valendo — reiniciar aplica o driver.
    fn sync_driver_video(
        &mut self,
        antes: giochi_launcher_core::state::DriverVideo,
        agora: giochi_launcher_core::state::DriverVideo,
    ) {
        if antes == agora {
            return;
        }
        if !crate::gpu::pode_selecionar(agora) {
            let idioma = self.state.settings.idioma;
            let real = crate::gpu::driver_da_imagem().unwrap_or(antes);
            crate::log::registrar!(
                "aviso: driver de vídeo {} não está nesta imagem — mantendo {}",
                agora.id(),
                real.id()
            );
            self.state.settings.driver_video = real;
            if self.state.top_overlay() == Some(giochi_launcher_core::Overlay::AvisoReinicio) {
                self.state.overlays.pop();
                let indice = self
                    .state
                    .saved_focus
                    .get(&giochi_launcher_core::Zone::SettingsContent)
                    .copied()
                    .unwrap_or(2);
                self.state.focus = giochi_launcher_core::focus::Focus::at(
                    giochi_launcher_core::Zone::SettingsContent,
                    indice,
                );
            }
            self.dirty = true;
            let msg = giochi_launcher_core::idioma::texto_com(
                idioma,
                giochi_launcher_core::Chave::ToastDriverIndisponivel,
                agora.label(idioma),
            );
            self.avisar(&msg);
            return;
        }
        match crate::preferencias::salvar_driver(agora) {
            Ok(()) => crate::log::registrar!(
                "driver de vídeo: {} -> {} (gravado em {}; reinício necessário)",
                antes.id(),
                agora.id(),
                crate::preferencias::ARQUIVO_DRIVER
            ),
            Err(e) => crate::log::registrar!(
                "aviso: driver de vídeo não salvo ({e}) — a escolha vale até o próximo boot"
            ),
        }
    }

    /// Aplica o modo USB escolhido em Config › Sistema.
    ///
    /// A troca é imediata (os scripts do sistema reconfiguram a porta) e por
    /// isso o estado mostra o que de fato ficou ativo: se o comando falhar,
    /// relê o modo real e avisa na tela. `Armazenamento` não é persistido —
    /// desmonta `/user` e não é reaplicado no boot.
    fn sync_modo_usb(
        &mut self,
        antes: giochi_launcher_core::state::ModoUsb,
        agora: giochi_launcher_core::state::ModoUsb,
    ) {
        use giochi_launcher_core::state::ModoUsb;
        if antes == agora {
            return;
        }
        let idioma = self.state.settings.idioma;
        match crate::usb::aplicar(agora) {
            Ok(()) => {
                if !agora.desmonta_usuario() {
                    if let Err(e) = crate::preferencias::salvar_modo_usb(agora) {
                        crate::log::registrar!(
                            "aviso: modo USB não salvo ({e}) — a escolha vale até o próximo boot"
                        );
                    }
                }
                crate::log::registrar!(
                    "usb: modo {} -> {} ({})",
                    antes.id(),
                    agora.id(),
                    agora.label(idioma)
                );
                let msg = giochi_launcher_core::idioma::texto_com(
                    idioma,
                    giochi_launcher_core::Chave::ToastUsbMode,
                    agora.label(idioma),
                );
                self.avisar(&msg);
            }
            Err(e) => {
                crate::log::registrar!("aviso: modo USB {} falhou: {e}", agora.id());
                let real = crate::usb::modo_atual().unwrap_or(antes);
                self.state.settings.modo_usb = real;
                let msg = giochi_launcher_core::idioma::texto_com(
                    idioma,
                    giochi_launcher_core::Chave::ToastUsbError,
                    &e,
                );
                self.avisar(&msg);
            }
        }
        // `Armazenamento` deixa `/user` fora do ar: a revisão de catálogo
        // acharia tudo sumido e trocaria as listas por vazio.
        if self.state.settings.modo_usb == ModoUsb::Armazenamento {
            self.catalogo_poll = CATALOGO_POLL_S;
        }
    }

    /// Leva o volume da UI ao mixer.
    ///
    /// Antes disto o volume era só um número: mudar na tela não mudava o som.
    fn sync_volume(&mut self, antes: u8, agora: u8) {
        if antes == agora || !self.volume.disponivel() {
            return;
        }
        let aplicado = self.volume.definir(agora);
        crate::log::registrar!("volume: {antes}% -> {aplicado}%");
        crate::preferencias::salvar_volume(aplicado);
    }

    /// Leva o slider de brilho ao hardware.
    ///
    /// Antes disto o controle era decorativo: mudava o número na tela e nada no
    /// painel. O núcleo guarda a intenção (`settings.brightness`); quem escreve
    /// em `sysfs` é a camada de UI, porque o núcleo é puro e testável sem
    /// hardware.
    fn sync_brilho(&mut self, antes: u8, agora: u8) {
        if antes == agora || !self.backlight.disponivel() {
            return;
        }
        self.backlight.definir_fracao(agora);
        crate::preferencias::salvar_brilho(agora);
    }

    /// Apaga o painel ao dormir e devolve o brilho ao acordar.
    ///
    /// Fica aqui, e não no núcleo, porque é escrita em `sysfs`: o núcleo é puro
    /// de propósito e precisa continuar testável sem hardware.
    fn sync_backlight(&mut self, antes: Screen, agora: Screen) {
        if antes == agora || !self.backlight.disponivel() {
            return;
        }
        match agora {
            Screen::Sleeping => {
                self.backlight.apagar();
                crate::log::registrar!("sono: backlight apagado");
            }
            // Só restaura quando sai do sono de fato. Ir para `Shutdown` ou
            // `Boot` deixa a tela como está, senão a mensagem de desligado
            // ficaria invisível.
            Screen::Running if antes == Screen::Sleeping => {
                self.backlight.restaurar();
                crate::log::registrar!("acordado: backlight restaurado");
            }
            _ => {}
        }
    }

    pub fn handle_event(&mut self, event: &Event) -> bool {
        match event {
            Event::Quit { .. } => return false,

            Event::KeyDown {
                keycode: Some(key), ..
            } => {
                if let Some(cmd) = keyboard_command(*key) {
                    self.dispatch(cmd);
                }
                // No PC, o Enter também acorda e reinicia.
                if *key == Keycode::Return {
                    match self.state.screen {
                        Screen::Sleeping => self.dispatch(Cmd::Wake),
                        Screen::Shutdown => self.dispatch(Cmd::Reboot),
                        _ => {}
                    }
                }
            }

            Event::MouseButtonDown {
                x, y, mouse_btn, ..
            } if *mouse_btn == sdl2::mouse::MouseButton::Left => {
                self.pointer(*x, *y);
            }

            Event::FingerDown { x, y, .. } => {
                // Coordenadas de toque vêm normalizadas (0..1).
                let px = (x * self.window_size.0 as f32) as i32;
                let py = (y * self.window_size.1 as f32) as i32;
                self.pointer(px, py);
            }

            Event::Window {
                win_event: sdl2::event::WindowEvent::SizeChanged(w, h),
                ..
            } => {
                self.window_size = (*w as u32, *h as u32);
            }

            _ => {}
        }
        true
    }

    /// Um toque escolhe um alvo direto — não simula navegação.
    fn pointer(&mut self, window_x: i32, window_y: i32) {
        match self.state.screen {
            Screen::Sleeping => {
                self.dispatch(Cmd::Wake);
                return;
            }
            Screen::Shutdown | Screen::Reboot => {
                self.dispatch(Cmd::Reboot);
                return;
            }
            Screen::Boot => return,
            Screen::Running => {}
        }

        let Some((x, y)) = self.painter.window_to_logical(window_x, window_y) else {
            return;
        };
        let Some(hit) = self.layout.hit(x, y) else {
            return;
        };

        match hit {
            Hit::Tab(tab) => self.dispatch(Cmd::GoTab(tab)),
            Hit::Filter(filter) => self.dispatch(Cmd::SetFilter(filter)),
            Hit::Carousel(index) => {
                // Igual ao protótipo: o cartão lateral entra no centro, e só o
                // cartão central abre o detalhe. `index` é posição na lista
                // derivada da Home; `OpenGame` espera índice do catálogo.
                if self.state.carousel == index {
                    if let Some(game_index) = self.state.home_games().get(index).copied() {
                        self.dispatch(Cmd::OpenGame(game_index));
                    }
                } else {
                    self.dispatch(Cmd::FocusAt(Zone::HomeCarousel, index));
                }
            }
            Hit::Game(slot) => {
                // `slot` é a posição na lista filtrada, não no catálogo.
                if let Some(game_index) = self.state.filtered_games().get(slot).copied() {
                    self.dispatch(Cmd::OpenGame(game_index));
                }
            }
            Hit::App(index) => self.dispatch(Cmd::OpenApp(index)),
            Hit::SettingsCat(index) => self.dispatch(Cmd::GoSettingsCat(index)),
            Hit::SettingsRow(index) => {
                self.dispatch(Cmd::FocusAt(Zone::SettingsContent, index));
                self.dispatch(Cmd::Confirm);
            }
            Hit::WifiNet(index) => {
                self.dispatch(Cmd::FocusAt(Zone::WifiNetworks, index));
                self.dispatch(Cmd::Confirm);
            }
            Hit::PasswordKey(index) => {
                self.dispatch(Cmd::FocusAt(Zone::PasswordKeys, index));
                self.dispatch(Cmd::Confirm);
            }
            Hit::PasswordConfirm => {
                self.dispatch(Cmd::FocusAt(Zone::PasswordActions, 0));
                self.dispatch(Cmd::Confirm);
            }
            Hit::Idioma(index) => {
                // Tocar no idioma é escolher o idioma: na tela de boas-vindas a
                // lista tem uma decisão só, e pedir dois toques ("focar" e
                // "confirmar") num aparelho de toque seria passos sem motivo.
                self.dispatch(Cmd::FocusAt(Zone::IdiomaLista, index));
                self.dispatch(Cmd::Confirm);
            }
            Hit::BtDevice(index) => {
                self.dispatch(Cmd::FocusAt(Zone::BtDevices, index));
                self.dispatch(Cmd::Confirm);
            }
            Hit::QsRow(index) => {
                self.dispatch(Cmd::FocusAt(Zone::QuickSettings, index));
                self.dispatch(Cmd::Confirm);
            }
            Hit::QsButton(index) => {
                self.dispatch(Cmd::FocusAt(Zone::QuickSettings, index as usize));
                self.dispatch(Cmd::Confirm);
            }
            Hit::DetailButton(index) => {
                self.dispatch(Cmd::FocusAt(Zone::GameDetailActions, index));
                self.dispatch(Cmd::Confirm);
            }
            Hit::PowerButton(index) => {
                self.dispatch(Cmd::FocusAt(Zone::PowerActions, index));
                self.dispatch(Cmd::Confirm);
            }
            Hit::Key(index) => {
                self.dispatch(Cmd::FocusAt(Zone::SearchKeyboard, index));
                self.dispatch(Cmd::Confirm);
            }
            Hit::Result(index) => {
                self.dispatch(Cmd::FocusAt(Zone::SearchResults, index));
                self.dispatch(Cmd::Confirm);
            }
            Hit::AvisoOk => self.dispatch(Cmd::Confirm),
            Hit::PowerTap => self.dispatch(Cmd::PowerShort),
        }
    }

    /// Avança a tela de boot até `Running`, como o laço faria.
    ///
    /// Existe para o `--teclas`. A tela inicial é `Boot`, e o reducer ignora
    /// `TabNext`/`Nav` nela (`tab_step` exige `Screen::Running`) — então sem
    /// este avanço a ferramenta aplicava as teclas em `Boot`, o estado não
    /// mudava, e ela imprimia `foco HomeCarousel 0` como se tivesse medido
    /// alguma coisa. É o pior tipo de defeito em ferramenta de diagnóstico:
    /// resposta plausível e nenhum efeito.
    ///
    /// Medido em 07/11/2026: `--teclas r` no PC e no R35S devolvia
    /// `HomeCarousel 0` em vez de `LibraryGrid`.
    pub fn avancar_boot(&mut self) {
        // O limite é a própria constante do boot: se ela mudar, o laço acompanha.
        let mut quadros = 0;
        while self.state.screen == Screen::Boot && quadros <= BOOT_FRAMES {
            self.tick(1.0 / 60.0);
            quadros += 1;
        }
    }

    /// Chamado a cada quadro: gamepad, relógios e boot.
    pub fn tick(&mut self, delta_seconds: f32) {
        if self.state.screen == Screen::Boot {
            self.boot_frames += 1;
            if self.boot_frames >= BOOT_FRAMES {
                self.dispatch(Cmd::BootDone);
            }
        }

        self.poll_gamepad(delta_seconds);
        self.tick_sem_fio();
        self.tick_atualizacao();
        self.tick_toast(delta_seconds);
        self.tick_rotation(delta_seconds);
        self.tick_energia(delta_seconds);
        // O catálogo é revisado no `main`, que é quem guarda a cópia usada no
        // lançamento — ver `App::revisar_catalogo`.

        // O carrossel 3D se move sozinho: a câmera interpola até o item
        // escolhido. Fora do modo 3D é um no-op, e congelado (captura) também.
        if views::carrossel3d::animar(&mut self.state, delta_seconds, self.animacao_congelada) {
            self.dirty = true;
        }

        // Os efeitos animam por contagem de quadro, então alguém precisa dizer
        // que a tela mudou. A cadência é própria (`GIOCHI_EFEITOS_FPS`) porque
        // animar brasas a 60 Hz numa tela parada é gasto de bateria sem ganho
        // visível — medido no Star Dust: 23,8 fps no R35S com os oito efeitos.
        if self.efeitos.ativo() && self.state.screen == Screen::Running {
            self.efeitos_acum += delta_seconds;
            let passo = 1.0 / self.efeitos_fps.max(1.0);
            if self.efeitos_acum >= passo {
                self.efeitos_acum = 0.0;
                self.dirty = true;
            }
        }

        self.fps_frames += 1;
        self.fps_elapsed += delta_seconds;
        if self.fps_elapsed >= 1.0 {
            self.state.hud.fps = (self.fps_frames as f32 / self.fps_elapsed).round() as u16;
            self.fps_frames = 0;
            self.fps_elapsed = 0.0;
            // O HUD mostra um número que muda a cada segundo; sem isso ele
            // congelaria com o redesenho condicional.
            if self.state.settings.hud {
                self.dirty = true;
            }
        }

        // O relógio da barra superior muda a cada minuto. É a única coisa que
        // obriga redesenho sem interação do usuário.
        let minute = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() / 60)
            .unwrap_or(0);
        if minute != self.last_minute {
            self.last_minute = minute;
            self.dirty = true;
        }
    }

    /// Congela a animação do carrossel — o caminho de `--dump-frame`.
    pub fn congelar_animacao(&mut self) {
        self.animacao_congelada = true;
    }

    /// `true` quando a camada de efeitos está desenhando.
    pub fn efeitos_ativos(&self) -> bool {
        self.efeitos.ativo()
    }

    /// A camada de efeitos, para o `--desempenho` separar desenho de efeito.
    pub fn efeitos(&self) -> &crate::efeitos::Efeitos {
        &self.efeitos
    }

    /// Desliga a camada mesmo que o tema a peça (`--sem-efeitos`).
    ///
    /// Existe para a comparação de quadro: com o tema Star Dust escolhido e a
    /// camada desligada, o desenho tem de ser **idêntico** ao do tema de
    /// produção. Sem esta chave, a prova de "o clone não regrediu" dependeria de
    /// qual tema está gravado no aparelho.
    pub fn desligar_efeitos(&mut self) {
        self.efeitos = crate::efeitos::Efeitos::novo(false);
        self.dirty = true;
    }

    /// Adianta a animação sem desenhar — o caminho do `--dump-frame`.
    ///
    /// Sem isto o BMP do Star Dust depende de quantos quadros o laço desenhou
    /// antes da captura, e duas execuções do mesmo comando dariam arquivos
    /// diferentes — o que invalidaria a comparação de quadro usada como prova
    /// de "o clone não regrediu" (AGENTS §7).
    pub fn preparar_efeitos(&mut self, quadros: u32) {
        if !self.efeitos.ativo() {
            return;
        }
        let (l, a) = self.painter.logical_size();
        let cor = crate::efeitos::destaque(&self.state);
        self.efeitos.semear(l as i32, a as i32);
        self.efeitos.avancar(quadros, l as i32, a as i32, cor);
        self.dirty = true;
    }

    /// Confere se o que está instalado mudou — **sem reiniciar**.
    ///
    /// ## O defeito que isto conserta
    ///
    /// Medido em 01/12/2026: o usuário instalou um jogo pelo painel do PC com o
    /// launcher já rodando, e o cartão não apareceu. A detecção acontecia **uma
    /// vez**, na abertura do processo — "não aparece" e "não existe" ficavam
    /// indistinguíveis de novo, agora com o agravante de que o dado estava
    /// certo no disco.
    ///
    /// ## Como custa pouco
    ///
    /// A cada [`CATALOGO_POLL_S`] segundos tira-se a [`catalogo::impressao`]
    /// (uma `stat` e uma contagem de entradas por raiz) e compara-se com a
    /// anterior. A varredura completa — abrir `index.json` e ler um
    /// `metadata.json` por app — só roda quando a assinatura muda, que é quando
    /// alguém instalou ou removeu algo.
    ///
    /// Devolve o catálogo novo para quem guarda a cópia usada no lançamento
    /// (`main`), porque `state.games` e `alvos` têm de andar juntos: o índice
    /// pedido no `Pedido` é posição nas duas listas.
    pub fn revisar_catalogo(&mut self, delta_seconds: f32) -> Option<crate::catalogo::Catalogo> {
        // Em armazenamento em massa `/user` está com o PC (desmontado); uma
        // revisão aqui leria o disco sem os jogos e publicaria catálogo vazio.
        if self.state.settings.modo_usb.desmonta_usuario() {
            return None;
        }
        self.catalogo_poll -= delta_seconds;
        if self.catalogo_poll > 0.0 {
            return None;
        }
        self.catalogo_poll = CATALOGO_POLL_S;

        let agora = crate::catalogo::impressao();
        if self.catalogo_visto.as_ref() == Some(&agora) {
            return None;
        }
        crate::log::registrar!(
            "catálogo: assinatura mudou — revisando (sem reiniciar o launcher)"
        );

        // Ports **antes** de detectar: um port instalado pela GUI do PortMaster
        // fica em `/user/ports` e só vira cartão em `/user/apps` por este
        // sincronizador. Rodar só na abertura deixava o port invisível até o
        // próximo boot.
        let relatorio = crate::portmaster::sincronizar(
            &crate::portmaster::raiz_ports(),
            &crate::portmaster::raiz_apps(),
        );
        if let Some(linha) = relatorio.resumo() {
            crate::log::registrar!("{linha}");
        }

        // Emuladores instalados em `/user/retroarch` e `/user/ppsspp` também
        // viram cartões antes da detecção: instalar com o launcher aberto tem
        // de mostrar o ícone na aba Apps sem esperar o próximo boot.
        let relatorio = crate::emuladores::sincronizar(
            &crate::emuladores::raiz_retroarch(),
            &crate::emuladores::raiz_psp(),
            &crate::portmaster::raiz_apps(),
        );
        if let Some(linha) = relatorio.resumo() {
            crate::log::registrar!("{linha}");
        }

        // Jogos J2ME (`.jar`/`.jad`) soltos em `/user/games` viram cartões
        // `kind: game` como os demais — antes da detecção, como os emuladores.
        let relatorio = crate::j2me::sincronizar_padrao();
        if let Some(linha) = relatorio.resumo() {
            crate::log::registrar!("{linha}");
        }
        for aviso in &relatorio.avisos {
            crate::log::registrar!("j2me: {aviso}");
        }

        // ROMs soltas em /user/roms, /user/ppsspp/jogos ou /user/games viram
        // cartões kind: game — o mesmo sync da abertura, antes da detecção.
        let relatorio = crate::roms::sincronizar_padrao();
        if let Some(linha) = relatorio.resumo() {
            crate::log::registrar!("{linha}");
        }
        for aviso in &relatorio.avisos {
            crate::log::registrar!("roms: {aviso}");
        }

        let c = match crate::catalogo::Catalogo::detectar_podado() {
            Ok(mut c) => {
                let historico = crate::historico::Historico::carregar();
                historico.aplicar_em_catalogo(&mut c);
                c
            }
            Err(e) => {
                // Disco ilegível por um instante (cartão em I/O) não pode
                // esvaziar a tela: fica o catálogo que já estava lá.
                crate::log::registrar!("catálogo: revisão falhou ({e}); mantendo o anterior");
                self.catalogo_visto = Some(crate::catalogo::impressao());
                return None;
            }
        };

        // Depois do `sincronizar`: ele **escreve** em `/user/apps`, e gravar a
        // impressão anterior faria a próxima revisão disparar de novo à toa.
        self.catalogo_visto = Some(crate::catalogo::impressao());

        // ## O log diz **o que** apareceu e o que saiu
        //
        // Só a contagem ("3 app(s)") responde "detectou?" mas não "detectou o
        // meu?". Nomear o que mudou é o que transforma o log em resposta para
        // a pergunta que o usuário faz de verdade — e foi uma delas que gerou
        // esta revisão periódica.
        let jogos_antes: Vec<String> = self.state.games.iter().map(|g| g.title.clone()).collect();
        let apps_antes: Vec<String> = self.state.apps.iter().map(|a| a.id.clone()).collect();
        for g in &c.games {
            if !jogos_antes.contains(&g.title) {
                crate::log::registrar!("catálogo: entrou o jogo «{}»", g.title);
            }
        }
        for g in &jogos_antes {
            if !c.games.iter().any(|n| &n.title == g) {
                crate::log::registrar!("catálogo: saiu o jogo «{g}»");
            }
        }
        for a in &c.apps {
            if !apps_antes.contains(&a.id) {
                crate::log::registrar!("catálogo: entrou o app «{}»", a.id);
            }
        }
        for a in &apps_antes {
            if !c.apps.iter().any(|n| &n.id == a) {
                crate::log::registrar!("catálogo: saiu o app «{a}»");
            }
        }

        self.dispatch(Cmd::Catalogo { jogos: c.games.clone(), apps: c.apps.clone() });
        Some(c)
    }

    /// Troca as listas sem passar pela assinatura do disco.
    ///
    /// Usado na volta de um app: o `main` já detectou, e aqui só se aplica. A
    /// assinatura é **atualizada junto** — sem isso a revisão seguinte veria
    /// uma diferença que já não existe e varreria o disco outra vez.
    pub fn repor_catalogo(
        &mut self,
        jogos: Vec<giochi_launcher_core::Game>,
        apps: Vec<giochi_launcher_core::App>,
    ) {
        self.dispatch(Cmd::Catalogo { jogos, apps });
        self.catalogo_visto = Some(crate::catalogo::impressao());
        self.catalogo_poll = CATALOGO_POLL_S;
    }

    /// Aplica o que a thread de Wi-Fi/Bluetooth devolveu.
    ///
    /// Sem drenar o canal a lista nunca sai de "procurando…": o resultado existe
    /// e ninguém o lê. É o mesmo cuidado do `evdev`, que precisa de `poll()` a
    /// cada quadro para não acumular evento.
    fn tick_sem_fio(&mut self) {
        for cmd in self.sem_fio.colher() {
            self.dispatch(cmd);
        }
    }

    /// Drena o que a thread de atualização devolveu.
    ///
    /// Sem isto o `--check`/`--baixar`/`--instalar` rodaria e o resultado não
    /// chegaria à tela — a linha ficaria em "verificando…" para sempre.
    fn tick_atualizacao(&mut self) {
        for cmd in self.atualizador.colher() {
            match &cmd {
                Cmd::AtualizacaoEstado { estado, .. } => {
                    crate::log::registrar!(
                        "atualizacao: canal={} disponivel={} baixado={} versao={} instalada={}{}",
                        if estado.ausente { "ausente" } else { "giochi-update" },
                        estado.disponivel,
                        estado.baixado,
                        if estado.versao.is_empty() { "-" } else { &estado.versao },
                        if estado.instalada.is_empty() { "-" } else { &estado.instalada },
                        estado
                            .erro
                            .as_ref()
                            .map(|e| format!(" erro={e}"))
                            .unwrap_or_default()
                    );
                }
                Cmd::AtualizacaoInstalada(Ok(_)) => {
                    crate::log::registrar!(
                        "atualizacao: giochi-update --instalar gravou a imagem — reiniciando"
                    );
                }
                Cmd::AtualizacaoInstalada(Err(e)) => {
                    crate::log::registrar!("aviso: atualização falhou: {e}");
                }
                _ => {}
            }
            self.dispatch(cmd);
        }
    }

    /// Lê bateria e temperatura do sistema a cada 5 s.
    ///
    /// ## Por que 5 s e não a cada quadro
    ///
    /// São quatro arquivos de `sysfs` por `power_supply`/`thermal_zone`, abertos
    /// e lidos. A 60 Hz isso são centenas de `open`/`read`/`close` por segundo
    /// num RK3566 — e a bateria não muda entre dois quadros. A temperatura
    /// também não.
    ///
    /// ## Por que comando e não escrita direta
    ///
    /// O estado é do núcleo. Escrever daqui deixaria duas rotas para o mesmo
    /// campo, e a que ninguém está olhando envelhece diferente.
    fn tick_energia(&mut self, delta_seconds: f32) {
        self.energia_poll -= delta_seconds;
        if self.energia_poll > 0.0 {
            return;
        }
        self.energia_poll = 5.0;

        let bateria = self.energia.bateria();
        let nivel = bateria
            .as_ref()
            .and_then(|b| b.percentual)
            .map(|p| p.round() as u8);

        // `GIOCHI_BATERIA_FIXA` e `GIOCHI_TEMPERATURA_FIXA` congelam os dois
        // indicadores da barra superior.
        //
        // Motivo medido em 09/11/2026 no X35H: o aparelho tem célula (mostra
        // `78%`) e o PC não (`—`). A comparação pixel a pixel continuava em
        // 99,6 % **depois** de o relógio ser congelado, com 1277 px divergentes
        // na faixa de status — badge de bateria, não desenho. Comparar quadros
        // de máquinas diferentes exige congelar o que vem do hardware delas.
        let nivel = std::env::var("GIOCHI_BATERIA_FIXA")
            .ok()
            .and_then(|v| v.trim().parse::<u8>().ok())
            .or(nivel);

        let temperatura = std::env::var("GIOCHI_TEMPERATURA_FIXA")
            .ok()
            .and_then(|v| v.trim().parse::<u16>().ok())
            .or_else(|| self.energia.temperatura());

        // Só registra quando o valor muda: log a cada 5 s afogaria o resto.
        //
        // A temperatura entra na **mesma** linha de propósito. Antes ela era
        // silenciosa, e uma leitura que falha (sensor some, caminho muda) ficava
        // invisível: a HUD mostrava `—` e ninguém sabia se era ausência real ou
        // bug. O log tem de cobrir os dois lados.
        //
        // A decisão vive em `energia_deve_registrar` porque ela já esteve
        // errada de um jeito que nenhum teste pegava: `hud.temp_c` é `u16` e não
        // tem valor para "sem leitura", então `None != Some(0)` dava **sempre
        // verdadeiro** e um aparelho sem sensor imprimia a linha a cada 5 s
        // (medido no R35S). Ver o teste `sem_sensor_nao_registra_a_cada_leitura`.
        let deve_registrar = energia_deve_registrar(
            nivel,
            self.state.battery,
            temperatura,
            self.state.hud.temp_c,
            self.energia_registrada,
        );
        if deve_registrar {
            self.energia_registrada = true;
            crate::log::registrar!(
                "energia: bateria {} · temperatura {}",
                match (&bateria, nivel) {
                    (Some(b), Some(n)) => format!("{n}% ({})", b.status),
                    (Some(b), None) => format!("sem leitura ({})", b.status),
                    _ => "sem medidor".to_string(),
                },
                match temperatura {
                    Some(t) => format!("{t}C"),
                    None => "sem sensor".to_string(),
                }
            );
        }

        self.dispatch(Cmd::SetBattery(nivel));
        self.dispatch(Cmd::SetTemperature(temperatura));
    }

    /// Relê `/user/.config/giochi/rotation` de vez em quando.
    ///
    /// Uma vez por segundo, porque ler arquivo a 60 Hz é desperdício e o efeito
    /// desejado (girar a tela) é humano, não animação. Serve para conferir o
    /// sentido **com a tela aberta**: os dois sentidos diferem 180°, então quem
    /// olha sabe na hora se está certo.
    fn tick_rotation(&mut self, delta_seconds: f32) {
        self.rotation_poll -= delta_seconds;
        if self.rotation_poll > 0.0 {
            return;
        }
        self.rotation_poll = 1.0;

        let Some(declarada) = crate::draw::rotacao_do_arquivo() else {
            return;
        };
        // A mesma guarda da abertura: numa imagem cujo toolkit já gira, o
        // arquivo continua valendo para o **painel** e não para a janela —
        // aplicá-lo aqui daria 180° fora (issue #13).
        let rot = self.painter.rotacao_aplicavel(declarada);
        if rot != declarada {
            if self.rotation_ignorada != Some(declarada) {
                self.rotation_ignorada = Some(declarada);
                crate::log::registrar!(
                    "rotação: {declarada:?} ignorada — a janela já veio paisagem (o toolkit girou)"
                );
            }
            return;
        }
        self.rotation_ignorada = None;
        if rot == self.painter.rotation() {
            return;
        }
        match self.painter.set_rotation(rot) {
            Ok(()) => {
                crate::log::registrar!("rotação alterada em tempo real: {rot:?}");
                self.dirty = true;
            }
            Err(e) => crate::log::registrar!("aviso: não foi possível girar a tela ({e})"),
        }
    }

    /// O aviso some sozinho.
    ///
    /// O núcleo expõe `Toast` e `HideToast`, mas não tem relógio — de propósito:
    /// tempo não pertence ao estado, pertence ao laço. Sem esta contagem, o aviso
    /// ficaria na tela para sempre, que era um bug do protótipo antes do
    /// `setTimeout` entrar.
    fn tick_toast(&mut self, delta_seconds: f32) {
        if self.state.toast.visible {
            self.toast_timer -= delta_seconds;
            if self.toast_timer <= 0.0 {
                self.toast_timer = 0.0;
                self.dispatch(Cmd::HideToast);
            }
        } else {
            self.toast_timer = TOAST_SECONDS;
        }
    }

    fn poll_gamepad(&mut self, delta_seconds: f32) {
        self.evdev.poll();

        let connected = self.evdev.device_count() > 0;
        if connected != self.state.pad_connected {
            self.dispatch(Cmd::SetPad(connected));
        }

        // `frame()` devolve valor, então o empréstimo de `evdev` termina antes de
        // `mapper` e `dispatch` precisarem de `&mut self`.
        let frame: GamepadFrame = self.evdev.frame();
        // O testador ao vivo desenha exatamente este quadro; guardar evita uma
        // segunda leitura que poderia discordar da navegação.
        self.ultimo_frame = frame;

        // `update` roda mesmo com a tela dormindo: se ficasse de fora, a borda e
        // a repetição internas envelheceriam e o primeiro quadro depois de
        // acordar emitiria um `Confirm` fantasma — o usuário acordaria dentro de
        // um jogo por causa do botão segurado.
        let commands = self.mapper.update(frame);

        // `start` abre o menu de energia: ação de borda, fora do `Mapper`.
        let start_down = self.evdev.start_pressed();
        let start_edge = start_down && !self.start_was_down;
        self.start_was_down = start_down;

        // Dormindo ou desligado, a primeira entrada acorda — e só isso. O resto
        // do quadro é descartado aqui para o botão que acorda não agir: era
        // exatamente o caso relatado no aparelho, em que nenhum botão voltava
        // porque só toque e teclado chamavam `Wake`.
        // Botão de energia físico. Fora do `buttons.map` porque é botão do
        // sistema (PMIC), não do controle — ver `crate::power`.
        let power_down = self.evdev.power_pressed();
        let power_acao = self.power.update(power_down, delta_seconds);

        match self.state.screen {
            Screen::Sleeping | Screen::Shutdown | Screen::Reboot => {
                if !commands.is_empty() || start_edge || power_down {
                    let cmd = if self.state.screen == Screen::Sleeping {
                        Cmd::Wake
                    } else {
                        Cmd::Reboot
                    };
                    crate::log::registrar!("acordando: entrada com a tela travada");
                    // O gesto serviu para acordar: consumir evita que soltar o
                    // botão emita `Curto` e durma de novo em seguida.
                    self.power.consumir();
                    self.dispatch(cmd);
                }
                return;
            }
            Screen::Boot | Screen::Running => {}
        }

        for cmd in commands {
            self.dispatch(cmd);
        }
        if start_edge {
            self.dispatch(Cmd::PowerHold);
        }

        // Teclas de volume do aparelho (`gpio-keys-vol`, declaradas no mapa).
        let (cima, baixo) = self.evdev.volume_pressed();
        let passos_cima = self.rep_cima.update(cima, delta_seconds);
        let passos_baixo = self.rep_baixo.update(baixo, delta_seconds);
        if passos_cima > 0 {
            self.dispatch(Cmd::AdjustVolume(passos_cima as i8));
        }
        if passos_baixo > 0 {
            self.dispatch(Cmd::AdjustVolume(-(passos_baixo as i8)));
        }

        match power_acao {
            Some(PowerAction::Longo) => {
                crate::log::registrar!(
                    "botão de energia: segurado {:.1}s, abrindo menu de energia",
                    self.power.segurado()
                );
                self.dispatch(Cmd::PowerHold);
            }
            Some(PowerAction::Curto) => {
                crate::log::registrar!("botão de energia: toque curto, dormindo");
                self.dispatch(Cmd::PowerShort);
            }
            None => {}
        }
    }

    /// Aplica um comando como se viesse do controle.
    ///
    /// Existe para o `--teclas`: sem ele, a ferramenta de diagnóstico teria de
    /// reimplementar a navegação (ou mexer no estado por fora), e passaria a
    /// testar uma cópia em vez do caminho real.
    pub fn aplicar(&mut self, cmd: Cmd) {
        self.dispatch(cmd);
    }

    pub fn estado(&self) -> &State {
        &self.state
    }

    pub fn render(&mut self) {
        // Nada mudou: não redesenha. Ver `dirty` na struct.
        if !self.dirty {
            return;
        }
        self.dirty = false;
        self.quadros += 1;

        // A paleta do tema escolhido vale para o quadro inteiro. Trocar de tema
        // com a tela aberta muda as cores no quadro seguinte, então a decisão é
        // refeita a cada quadro em vez de fixada na abertura.
        theme::definir_tema(self.state.settings.tema);
        self.painter.clear(theme::bg());

        // Brilho ambiente no topo, na cor do jogo em foco. Faixas de alfa
        // decrescente: sem shader, e o custo é uma dúzia de retângulos.
        // As medidas saem de `Moldura`, não de 1280×720 fixo: num painel 4:3
        // uma faixa de 1280 de largura passa da borda e o brilho fica torto.
        if let Some(game) = self.state.focused_game() {
            let glow = theme::game_accent(game.id);
            let m = views::Moldura::de(&self.painter);
            let faixa = m.e(22);
            let mut y = 0;
            let mut alpha = 46;
            while y < m.e(260) && alpha > 0 {
                self.painter
                    .fill_rect(0, y, m.w, faixa, theme::with_alpha(glow, alpha as u8));
                y += faixa;
                alpha -= 4;
            }
        }

        // A camada de efeitos é **fundo**: entra aqui, sobre o fundo azul e
        // antes das views. A ordem pedida pelo dono é fundo azul → efeitos de
        // poeira → varredura horizontal → caixas e textos; desenhada depois das
        // views (como era), a banda de luz passava por cima do texto e dos
        // cartões 3D.
        //
        // Só com a tela em uso: dormir apaga o backlight e mostra a lua — brasa
        // subindo ali diria que o aparelho está acordado.
        if self.efeitos.ativo() && self.state.screen == Screen::Running {
            self.efeitos.desenhar(&mut self.painter, &self.state);
        }

        self.layout = Layout::default();

        views::chrome_top(&mut self.painter, &self.state, &mut self.layout);

        match self.state.tab {
            Tab::Home => views::home(&mut self.painter, &self.state, &mut self.layout),
            Tab::Library => views::library(&mut self.painter, &self.state, &mut self.layout),
            Tab::Apps => views::apps(&mut self.painter, &self.state, &mut self.layout),
            Tab::Settings => views::settings(&mut self.painter, &self.state, &mut self.layout),
        }

        views::chrome_foot(&mut self.painter, &self.state);

        // Aviso de falha de desligar/reiniciar. Fica por cima da tela preta para
        // que o usuário saiba por que o aparelho continua ligado.
        if let Some(msg) = self.aviso_sistema.clone() {
            views::aviso_sistema(&mut self.painter, &msg, self.state.settings.idioma);
        }
        views::overlays(
            &mut self.painter,
            &self.state,
            &mut self.layout,
            &self.ultimo_frame,
        );
        views::toast(&mut self.painter, &self.state);
        views::hud(&mut self.painter, &self.state);

        // O desenho é quem sabe quantas colunas cabem no painel. Publicar esse
        // número no estado é o que faz o d-pad seguir a grade que está na tela:
        // antes a navegação tinha 4 colunas próprias e a view desenhava 2×2 com
        // 4 jogos, então o destaque pulava em diagonal na aba Jogos.
        //
        // Um quadro de atraso é irrelevante: o arranjo só muda se o painel ou a
        // quantidade de itens mudar, e ambos vêm antes do próximo `handle_event`.
        if let Some(grade) = self.layout.grade_biblioteca {
            self.state.grade_biblioteca = grade;
        }
        if let Some(grade) = self.layout.grade_apps {
            self.state.grade_apps = grade;
        }

        // O halo do foco é a única parte da camada que entra depois das views:
        // ele lê `layout.hits`, o retângulo que a tela publicou ao desenhar. As
        // faixas ficam por fora do retângulo focado — não cobrem a caixa nem o
        // texto dela.
        if self.efeitos.ativo() && self.state.screen == Screen::Running {
            self.efeitos
                .desenhar_halo(&mut self.painter, &self.state, &self.layout);
        }

        if !self.font_warned && self.painter.text_size("x", 12).0 == 0 {
            crate::log::registrar!(
                "aviso: nenhuma fonte carregada — o texto não será desenhado.\n\
                 Coloque um TTF em assets/fonts/ ou passe --font <caminho>."
            );
            self.font_warned = true;
        }

        self.painter.present();
    }
}

/// Cadência da animação de efeitos, em Hz.
///
/// `GIOCHI_EFEITOS_FPS` existe para medir: comparar 15, 30 e 60 Hz no aparelho
/// responde "quanto custa animar", que é pergunta diferente de "quanto custa
/// desenhar". Valor inválido cai no padrão — um número que vem de fora e não
/// parseia não pode zerar a animação em silêncio.
fn cadencia_de_efeitos() -> f32 {
    std::env::var("GIOCHI_EFEITOS_FPS")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .filter(|v| (1.0..=240.0).contains(v))
        .unwrap_or(30.0)
}

fn keyboard_command(key: Keycode) -> Option<Cmd> {
    match key {
        Keycode::Up => Some(Cmd::Nav(Dir::Up)),
        Keycode::Down => Some(Cmd::Nav(Dir::Down)),
        Keycode::Left => Some(Cmd::Nav(Dir::Left)),
        Keycode::Right => Some(Cmd::Nav(Dir::Right)),
        Keycode::Return | Keycode::Space => Some(Cmd::Confirm),
        Keycode::Escape => Some(Cmd::Back),
        Keycode::X => Some(Cmd::Options),
        Keycode::Y => Some(Cmd::Search),
        Keycode::Q => Some(Cmd::TabPrev),
        Keycode::E => Some(Cmd::TabNext),
        // Equivalentes de teclado aos gatilhos, para testar no PC: `[` e `]`
        // ficam ao lado direito, como L2/R2 no controle.
        Keycode::LeftBracket => Some(Cmd::SubPrev),
        Keycode::RightBracket => Some(Cmd::SubNext),
        Keycode::Tab => Some(Cmd::ToggleQuickSettings),
        Keycode::P => Some(Cmd::PowerShort),
        _ => None,
    }


}

/// Todos os códigos de tecla que os dispositivos de entrada declaram.
///
/// Junta o `capabilities/key` de cada `event*`. Devolve `None` quando não há
/// nada para ler — em teste no PC, ou numa imagem sem `/sys/class/input`.
/// `None` é **diferente** de lista vazia: o primeiro é "não medido", o segundo
/// seria "medido e não declara nada", e o launcher não deve avisar sobre o
/// primeiro.
///
/// Cada arquivo é decodificado **separadamente**: a ordem decrescente das
/// palavras vale por arquivo, e concatenar todos antes de decodificar deslocaria
/// os códigos dos arquivos seguintes.
fn capacidades_do_kernel() -> Option<Vec<u16>> {
    let entradas = std::fs::read_dir("/sys/class/input").ok()?;
    let mut todos = Vec::new();
    let mut leu = false;
    for entrada in entradas.flatten() {
        if !entrada.file_name().to_string_lossy().starts_with("event") {
            continue;
        }
        let arquivo = entrada.path().join("device/capabilities/key");
        if let Ok(texto) = std::fs::read_to_string(&arquivo) {
            todos.extend(giochi_launcher_core::capacidades::decodificar(&texto));
            leu = true;
        }
    }
    if !leu {
        return None;
    }
    todos.sort_unstable();
    todos.dedup();
    Some(todos)
}

/// Decide se a linha `energia:` deve sair no log agora.
///
/// ## O bug que esta função existe para impedir
///
/// `hud.temp_c` é `u16`, e `0` é o sentinela de "desconhecido" (a HUD desenha
/// `—`). A comparação anterior era `temperatura.map(|t| t as u16) !=
/// Some(self.state.hud.temp_c)`, e num aparelho **sem sensor** o lado esquerdo é
/// `None`: `None != Some(0)` é sempre verdadeiro, então a linha saía a cada 5 s
/// para sempre. Medido no R35S em 06/11/2026 — o console serial recebia
/// `energia: bateria sem medidor · temperatura sem sensor` oito vezes em 40 s,
/// que é justamente o canal usado quando o USB não sobe.
///
/// Comparar `None` com o **mesmo sentinela** que a HUD usa resolve de uma vez:
/// sem sensor, o valor é 0 e não muda.
///
/// ## E por que a primeira linha é sempre registrada
///
/// Porque é ela que responde "este aparelho tem medidor e sensor?" — a pergunta
/// que o operador faz ao abrir o app. Depois dela, silêncio até algo mudar.
fn energia_deve_registrar(
    nivel: Option<u8>,
    nivel_anterior: Option<u8>,
    temperatura: Option<u16>,
    temperatura_na_hud: u16,
    ja_registrou: bool,
) -> bool {
    if !ja_registrou {
        return true;
    }
    nivel != nivel_anterior || temperatura.unwrap_or(0) != temperatura_na_hud
}

#[cfg(test)]
mod testes_energia {
    use super::energia_deve_registrar;

    #[test]
    fn sem_sensor_nao_registra_a_cada_leitura() {
        // O defeito medido no R35S: aparelho sem sensor de temperatura
        // imprimindo a linha a cada 5 s. `None` comparado com `Some(0)` é
        // sempre diferente, e "sempre diferente" aqui é ruído permanente no
        // único canal que existe quando o USB não sobe.
        let primeira = energia_deve_registrar(None, None, None, 0, true);
        assert!(
            !primeira,
            "sem sensor e sem mudança de bateria, a linha não pode sair de novo"
        );
    }

    #[test]
    fn a_primeira_leitura_sempre_sai() {
        // Mesmo sem nada para reportar: é a linha que diz "aqui não há medidor
        // nem sensor", e sem ela a HUD mostra `—` sem explicação.
        assert!(energia_deve_registrar(None, None, None, 0, false));
        assert!(energia_deve_registrar(Some(78), None, Some(41), 0, false));
    }

    #[test]
    fn sensor_estavel_nao_registra() {
        assert!(!energia_deve_registrar(Some(78), Some(78), Some(41), 41, true));
    }

    #[test]
    fn temperatura_que_muda_registra() {
        assert!(energia_deve_registrar(Some(78), Some(78), Some(43), 41, true));
    }

    #[test]
    fn bateria_que_muda_registra() {
        // Bateria e temperatura dividem a linha, então qualquer uma das duas
        // mudando é motivo para registrar as duas.
        assert!(energia_deve_registrar(Some(77), Some(78), Some(41), 41, true));
    }

    #[test]
    fn sensor_que_desaparece_registra_uma_vez() {
        // `41` na HUD e `None` na leitura: o sensor sumiu. Isso precisa
        // aparecer — uma vez. Na leitura seguinte o sentinela já está em 0 e o
        // silêncio volta.
        assert!(energia_deve_registrar(Some(78), Some(78), None, 41, true));
        assert!(!energia_deve_registrar(Some(78), Some(78), None, 0, true));
    }
}
