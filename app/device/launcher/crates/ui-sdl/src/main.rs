//! Entrada do launcher.
//!
//! Uso:
//!   giochi-launcher                 janela 1280×720
//!   giochi-launcher --fullscreen    tela cheia
//!   giochi-launcher --font <ttf>    fonte alternativa
//!   giochi-launcher --dump-frame <bmp>
//!                                   desenha a Home num BMP e sai
//!   giochi-launcher --testar-backlight
//!                                   apaga o painel 2 s e restaura
//!   giochi-launcher --brilho 40     aplica 40% pelo mesmo caminho do slider
//!   giochi-launcher --volume 30     aplica 30% no mixer, pelo mesmo caminho da UI
//!   giochi-launcher --mostrar-volume
//!                                   imprime o volume atual do mixer e sai
//!   giochi-launcher --espiar-input [segundos]
//!                                   mostra cada tecla que chega do kernel
//!   giochi-launcher --checar-energia
//!                                   mostra o que o device tree declara sobre energia
//!   giochi-launcher --idioma zh     abre já no idioma pedido (não grava)
//!   giochi-launcher --boas-vindas   força a tela de escolha de idioma
//!   giochi-launcher --fontes        lista a cadeia de fontes do idioma e sai
//!
//! `--idioma` e `--boas-vindas` existem para **medir** o que é difícil de medir
//! no aparelho: fotografar a mesma tela em dez idiomas no PC, e ver a primeira
//! abertura sem apagar `/user/.config/giochi/language`. O primeiro **não grava**
//! a escolha — se gravasse, cada foto mudaria o estado do aparelho.
//!
//! `GIOCHI_GLES` escolhe o backend, e cada valor faz uma coisa:
//!
//! | valor | efeito |
//! | --- | --- |
//! | ausente | deixa o SDL escolher — no X55 isso já é `opengles2` (medido) |
//! | `1` / qualquer outro | pede `opengles2` |
//! | `0` / `false` | pede `software` |
//!
//! A tabela existe porque a documentação dizia "defina `GIOCHI_GLES=1` no
//! aparelho, deixe vazio no PC" — e no X55 as duas coisas davam o mesmo
//! resultado. O que a variável consegue de fato é o oposto: **forçar software**
//! num aparelho onde o acelerado funciona, que é o que permite comparar os dois.

mod apoio;
mod app;
mod atualizacao;
mod avulsos;
mod cenarios;
mod backlight;
mod catalogo;
mod display;
mod draw;
// A camada de efeitos do tema Star Dust. Mora aqui, e não no app separado, desde
// que o tema passou a ser escolha do usuário (issue #11): o `launcher-star-dust`
// a inclui por `#[path]`, como faz com `views.rs` — a dependência vai do app
// para o launcher, nunca ao contrário.
mod efeitos;
mod emuladores;
mod energia;
mod gpu;
mod historico;
mod icons;
mod input_evdev;
mod j2me;
mod log;
mod portmaster;
mod power;
mod preferencias;
mod roms;
mod semfio;
mod system;
mod theme;
mod usb;
mod views;
mod volume;

use std::time::{Duration, Instant};

use giochi_launcher_core::State;

use apoio::*;
use cenarios::*;

fn main() -> Result<(), String> {
    log::iniciar("giochi-launcher");
    let args: Vec<String> = std::env::args().skip(1).collect();
    let fullscreen = args.iter().any(|a| a == "--fullscreen");
    // Diagnóstico: desenha um quadro e sai. Serve para conferir a UI com
    // `SDL_VIDEODRIVER=dummy`, numa máquina sem tela.
    let dump_frame = args
        .iter()
        .position(|a| a == "--dump-frame")
        .and_then(|i| args.get(i + 1))
        .cloned();
    // Espera antes de gravar o quadro, em milissegundos.
    //
    // Existe porque algumas telas só ficam prontas depois de trabalho
    // assíncrono: a lista de redes chega do `wpa_cli` uns 5 s depois de abrir.
    // Sem esta espera o BMP sai em "Procurando…" e a foto não prova nada sobre
    // a lista.
    let espera_ms: u64 = args
        .iter()
        .position(|a| a == "--esperar-ms")
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let font_path = args
        .iter()
        .position(|a| a == "--font")
        .and_then(|i| args.get(i + 1))
        .cloned()
        .unwrap_or_else(default_font);

    // `--desempenho <segundos>`: mede o que a issue #7 pede — draws por quadro
    // e RSS — **no aparelho**, e sai. Existe porque "roda liso" no PC não diz
    // nada sobre um R35S com 981 MiB: o teto de lá é de submissão de desenho
    // (49 kdraws/s medidos pelo System, contra 90,7 na X55).
    let medir_segundos: Option<f32> = args
        .iter()
        .position(|a| a == "--desempenho")
        .map(|i| {
            args.get(i + 1)
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(10.0)
        });

    // `--idioma <codigo>`: abre neste idioma sem gravar nada.
    //
    // Aceita o código curto e a etiqueta BCP-47, pela mesma função que lê o
    // arquivo. Um código inválido **falha** com a lista em vez de abrir em
    // inglês: quem digitou `--idioma pt-BR ` esperando português e recebeu
    // inglês procuraria o defeito na tradução.
    let idioma_forcado = match args.iter().position(|a| a == "--idioma") {
        Some(i) => {
            let codigo = args
                .get(i + 1)
                .ok_or("--idioma precisa de um código (en, zh, hi, es, fr, ar, bn, pt, ru, ur)")?;
            Some(
                giochi_launcher_core::idioma::Idioma::de_codigo(codigo).ok_or_else(|| {
                    format!(
                        "--idioma {codigo:?} não é um dos dez: en, zh, hi, es, fr, ar, bn, pt, ru, ur"
                    )
                })?,
            )
        }
        None => None,
    };
    // `--tema <id>`: abre neste tema sem gravar nada — o par do `--idioma`.
    //
    // Existe porque o tema agora carrega a camada visual inteira (o Star Dust é
    // um tema, não outro binário) e medir as duas variantes exigia mexer em
    // `/user/.config/giochi/theme`, que é a escolha **do usuário**. Um id
    // desconhecido falha com a lista, como o `--idioma`: abrir no padrão faria
    // quem digitou `--tema stardust` concluir que o tema não existe.
    let tema_forcado = match args.iter().position(|a| a == "--tema") {
        Some(i) => {
            let id = args.get(i + 1).ok_or("--tema precisa de um id")?;
            Some(giochi_launcher_core::tema::Tema::de_id(id).ok_or_else(|| {
                let lista: Vec<&str> = giochi_launcher_core::tema::Tema::TODOS
                    .iter()
                    .map(|t| t.id())
                    .collect();
                format!("--tema {id:?} não é um dos temas: {}", lista.join(", "))
            })?)
        }
        None => None,
    };
    // `--carrossel 2d|3d`: escolhe o desenho da Home **sem gravar**.
    //
    // O padrão é o 3D desde a medição no X55 (13/12/2026, §6.2b do AGENTS.md);
    // `GIOCHI_CARROSSEL` existe para o `giochi-init` (e para quem estiver
    // medindo) trocar o modo sem passar argumento. Id desconhecido falha com a
    // lista, como o `--tema`.
    let carrossel_forcado = match args.iter().position(|a| a == "--carrossel") {
        Some(i) => {
            let id = args.get(i + 1).ok_or("--carrossel precisa de 2d ou 3d")?;
            Some(giochi_launcher_core::carrossel3d::Modo::de_id(id).ok_or_else(|| {
                format!("--carrossel {id:?} não existe (use 2d ou 3d)")
            })?)
        }
        None => std::env::var("GIOCHI_CARROSSEL")
            .ok()
            .and_then(|v| giochi_launcher_core::carrossel3d::Modo::de_id(&v)),
    };
    let forcar_boas_vindas = args.iter().any(|a| a == "--boas-vindas");

    if avulsos::catalogo_adicionar(&args)? {
        return Ok(());
    }


    if avulsos::simbolos(&args)? {
        return Ok(());
    }


    // `GIOCHI_GLES`: escolhe o backend de desenho. Três estados, porque antes
    // ela testava só a **presença** da variável (`is_ok()`) e então
    // `GIOCHI_GLES=0` ligava o GLES — o oposto do que o nome promete.
    //
    // Medido no X55 em 06/11/2026: sem a variável o SDL já abre `opengles2`
    // (acelerado, textura 8192x8192), então "forçar GLES" não muda nada. O que
    // só a variável consegue é o contrário — pedir `software` num aparelho onde
    // o acelerado funciona, que é o que se quer para comparar os dois backends.
    //
    // `GIOCHI_GLES` continua valendo (é a variável que a documentação e o
    // `aparelho.sh verificar` usam); `GIOCHI_RENDER` e `--render` são o mesmo
    // pedido com nome novo, e `/user/.config/giochi/render` é a escolha que
    // sobrevive ao boot. A precedência está em `preferencias::carregar_backend`.
    let render_forcado = match args.iter().position(|a| a == "--render") {
        Some(i) => {
            let id = args.get(i + 1).ok_or("--render precisa de auto, software ou opengles2")?;
            Some(preferencias::Backend::de_id(id).ok_or_else(|| {
                format!("--render {id:?} não existe (use auto, software ou opengles2)")
            })?)
        }
        None => None,
    };
    let backend = match std::env::var("GIOCHI_GLES").as_deref() {
        Ok("0") | Ok("false") | Ok("nao") | Ok("não") => {
            crate::log::registrar!("GIOCHI_GLES=0: pedindo o backend por software");
            preferencias::Backend::Software
        }
        Ok(_) => {
            crate::log::registrar!("GIOCHI_GLES: pedindo opengles2");
            preferencias::Backend::Acelerado
        }
        Err(_) => preferencias::carregar_backend(render_forcado),
    };
    if let Some(hint) = backend.hint() {
        sdl2::hint::set("SDL_RENDER_DRIVER", hint);
    }
    // `--render` **grava**, ao contrário do `--idioma` e do `--tema`.
    //
    // A diferença não é capricho: os outros dois mudam o que está na tela agora,
    // e quem passou a chave está olhando. Este conserta uma tela que **não
    // abre** — e um conserto que some no reboot é o defeito de novo, com a
    // pessoa achando que não funcionou. `--render auto` desfaz.
    if let Some(b) = render_forcado {
        match preferencias::salvar_backend(b) {
            Ok(()) => crate::log::registrar!("render: {} gravado em {}", b.id(), preferencias::ARQUIVO_BACKEND),
            Err(e) => crate::log::registrar!("aviso: não gravei o backend — {e}"),
        }
    }

    // Driver de GPU em Config › Sistema (`panfrost` ↔ `libmali` experimental).
    // O sistema escolhe o driver no build (`GIOCHI_WITH_LIBMALI=1` para o
    // libmali); aqui o launcher detecta a imagem, carrega o `mali_kbase` se for
    // o modo libmali e devolve o driver efetivo para a tela. Ver `gpu.rs`.
    let driver_video = gpu::preparar_inicial(preferencias::carregar_driver_salvo());

    if avulsos::testar_backlight(&args)? {
        return Ok(());
    }


    if avulsos::brilho(&args)? {
        return Ok(());
    }


    if avulsos::volume(&args)? {
        return Ok(());
    }


    if avulsos::mostrar_volume(&args)? {
        return Ok(());
    }


    if avulsos::espiar_input_cmd(&args)? {
        return Ok(());
    }


    if avulsos::checar_energia(&args)? {
        return Ok(());
    }


    if avulsos::fontes(&args, idioma_forcado, &font_path)? {
        return Ok(());
    }


    // Pastas do contrato em `/user` (issue #8). Antes da sincronização de
    // ports, que escreve em `/user/apps`: criar depois deixaria o primeiro
    // port da imagem antiga sem cartão.
    garantir_pastas_do_usuario();

    if avulsos::sincronizar_ports(&args)? {
        return Ok(());
    }

    if avulsos::sincronizar_emuladores(&args)? {
        return Ok(());
    }

    if avulsos::sincronizar_j2me(&args)? {
        return Ok(());
    }

    if avulsos::sincronizar_roms(&args)? {
        return Ok(());
    }


    let sdl = sdl2::init()?;
    let video = sdl.video()?;

    // Tamanho do output. Existe para testar um painel que não temos em mãos:
    // com `SDL_VIDEODRIVER=dummy` e `--tamanho 640x480`, o `set_logical_size`
    // letterboxa exatamente como faria no X35H, e o quadro mostra o resultado.
    let (mut largura, mut altura) = (1280u32, 720u32);
    if let Some(i) = args.iter().position(|a| a == "--tamanho") {
        let pedido = args.get(i + 1).ok_or("--tamanho precisa de LARGURAxALTURA")?;
        let (l, a) = pedido
            .split_once(['x', 'X'])
            .ok_or("--tamanho espera LARGURAxALTURA, ex.: 640x480")?;
        largura = l.trim().parse().map_err(|_| format!("largura inválida: {l}"))?;
        altura = a.trim().parse().map_err(|_| format!("altura inválida: {a}"))?;
        if largura == 0 || altura == 0 {
            return Err("--tamanho não aceita zero".into());
        }
    }

    // `--tela` existe para poder olhar QUALQUER tela num tamanho de painel que
    // não temos em mãos. Sem ele, `--dump-frame` só mostra a Home e a adaptação
    // das outras telas fica sem como conferir.
    let tela_inicial = match args.iter().position(|a| a == "--tela") {
        Some(i) => Some(
            args.get(i + 1)
                .ok_or("--tela precisa de um nome")?
                .to_ascii_lowercase(),
        ),
        None => None,
    };

    let mut builder = video.window("Giochi Launcher", largura, altura);
    if fullscreen {
        builder.fullscreen_desktop();
    }
    let window = builder
        .position_centered()
        .resizable()
        .build()
        .map_err(|e| format!("janela: {e}"))?;

    // A cadeia de fontes depende do idioma: a principal desenha o latim, e as
    // seguintes só entram quando ela não cobre a escrita. Ver
    // `draw::cadeia_de_fontes`.
    let idioma_das_fontes = idioma_forcado
        .or_else(crate::preferencias::carregar_idioma)
        .unwrap_or(giochi_launcher_core::idioma::Idioma::PADRAO);
    let cadeia = draw::cadeia_de_fontes(idioma_das_fontes, &font_path);

    let painter = draw::Painter::new(window, &cadeia)?;
    informar_projecao(&painter);

    // ── detecção ────────────────────────────────────────────
    //
    // O que abre vem do **disco**: jogos de `/opt/giochi/games` e
    // `/user/games`, apps de `/opt/giochi/apps` e `/user/apps`. O índice
    // publicado continua sendo lido, mas como complemento, para o que estiver
    // fora dessas raízes (cartão montado noutro caminho).
    //
    // ## O que isto substitui
    //
    // A aba Apps desenhava oito apps escritos no código (`demo_apps()`) —
    // Música, RetroArch, Arquivos, Terminal… — e nenhum deles existia no
    // aparelho. Apertar `A` mostrava "Abrindo X..." e nada abria. É o mesmo
    // "cartão que abre nada" que a Home já teve com quatro jogo de demonstração.
    //
    // Detectar em vez de listar resolve os dois lados: o que aparece é o que
    // existe, e um app copiado para a pasta aparece **sem** alguém rodar um
    // script no PC.
    // ── ports do PortMaster ─────────────────────────────────
    //
    // O PortMaster instala em `/user/ports` e o launcher varre `/user/apps`.
    // Materializar o cartão aqui é o que faz um port instalado pela GUI
    // aparecer na aba Apps: a GUI roda **sem** o launcher (o KMSDRM é
    // exclusivo), o supervisor reinicia o launcher ao sair, e esta linha roda
    // antes da detecção. Nenhum script no PC, nenhum passo manual.
    //
    // Falha aqui nunca impede a interface de subir: o pior caso é um port que
    // não aparece, com a linha `aviso:` dizendo por quê.
    {
        let relatorio = portmaster::sincronizar(&portmaster::raiz_ports(), &portmaster::raiz_apps());
        if let Some(linha) = relatorio.resumo() {
            crate::log::registrar!("{linha}");
        }
        for aviso in &relatorio.avisos {
            crate::log::registrar!("ports: {aviso}");
        }
    }

    // ── emuladores instalados em /user ──────────────────────
    //
    // RetroArch, PPSSPP e os cores moram em `/user/retroarch` e `/user/ppsspp`,
    // fora de `/user/apps` — onde o launcher procura os cartões. Sem esta ponte
    // o emulador fica instalado, funciona por SSH e não aparece em lugar nenhum
    // na interface. Mesma regra dos ports: falha nunca impede a abertura; o
    // pior caso é um cartão que não aparece e um `aviso:` dizendo por quê.
    {
        let relatorio = emuladores::sincronizar(
            &emuladores::raiz_retroarch(),
            &emuladores::raiz_psp(),
            &portmaster::raiz_apps(),
        );
        if let Some(linha) = relatorio.resumo() {
            crate::log::registrar!("{linha}");
        }
        for aviso in &relatorio.avisos {
            crate::log::registrar!("emuladores: {aviso}");
        }
    }

    // ── jogos Java ME (.jar / .jad) em /user/games ──────────
    //
    // O `giochi-j2me --jogos` lê arquivos avulsos; o launcher lista pastas com
    // `metadata.json`. Esta ponte materializa um cartão `kind: game` por
    // arquivo — e só quando o core FreeJ2ME está instalado em `/user/retroarch`.
    {
        let relatorio = j2me::sincronizar_padrao();
        if let Some(linha) = relatorio.resumo() {
            crate::log::registrar!("{linha}");
        }
        for aviso in &relatorio.avisos {
            crate::log::registrar!("j2me: {aviso}");
        }
    }

    // ── ROMs em /user/roms, /user/ppsspp/jogos e /user/games ──────────
    // Viram cartões `kind: game` na aba Jogos, já abrindo no core certo.
    {
        let relatorio = roms::sincronizar_padrao();
        if let Some(linha) = relatorio.resumo() {
            crate::log::registrar!("{linha}");
        }
        for aviso in &relatorio.avisos {
            crate::log::registrar!("roms: {aviso}");
        }
    }

    let demo_explicito = args.iter().any(|a| a == "--demo");
    let mut historico = historico::Historico::carregar();

    let (mut state, mut catalogo) = {
        // `--demo` **força** a demonstração, e não "só se não houver nada".
        //
        // Antes ela era um consolo: valia apenas quando o catálogo saía vazio.
        // Num PC sem catálogo isso dava o mesmo resultado, então ninguém viu —
        // mas num **aparelho com conteúdo** a flag era ignorada em silêncio, e
        // quem compara dois quadros (o `verificar`, o `verificar-telas`) media
        // demo contra catálogo real sem saber. Medido no R35S em 02/12/2026:
        // `--demo` nos dois lados, **97,9 %** de acerto e 96,0 % em blocos 8×8 —
        // e a diferença não era desenho, era o catálogo do aparelho aparecendo.
        //
        // A flag diz o que faz: com ela, o conteúdo é o de demonstração; sem
        // ela, o real. `--sem-demo` continua sendo o nome explícito do padrão.
        if demo_explicito {
            crate::log::registrar!("--demo: catálogo de demonstração (forçado)");
            (State::new(demo_games(), demo_apps()), None)
        } else {
        match catalogo::Catalogo::detectar_podado() {
            Ok(mut c) => {
                // A poda (tema e entrypoint ausente) mora em `detectar_podado`,
                // porque os três momentos que detectam — abertura, volta de um
                // app e revisão periódica — precisam da mesma.
                // Apps vazio é um resultado legítimo: a aba diz "nenhum app
                // instalado" em vez de inventar oito.
                historico.aplicar_em_catalogo(&mut c);
                let (games, apps) = (c.games.clone(), c.apps.clone());
                (State::new(games, apps), Some(c))
            }
            Err(e) => {
                // ## O catálogo de demonstração era um mentiroso
                //
                // Quando o `index.json` não existia, o launcher desenhava
                // quatro jogos (Arcade Volleyball, Colossal Cave, Spacewar,
                // Shattered Pixel Dungeon) e oito apps que **não estão no
                // aparelho**. Apertar A dava "este app não está no catálogo do
                // sistema" — um cartão que aparece e não abre, que é
                // exatamente o que `podar_sem_binario` existe para impedir.
                //
                // O Giochi System avisou disso pelo canal: numa imagem nova o
                // selftest dizia `[WARN] sem /opt/giochi/apps/index.json`.
                // A resposta certa não é o System embarcar o arquivo; é o app
                // **não inventar conteúdo**. A demonstração continua existindo
                // para foto e protótipo, mas agora só com `--demo`.
                crate::log::registrar!("catálogo: {e}");
                (State::new(Vec::new(), Vec::new()), None)
            }
        }
        }
    };

    // A tela de Config › Sistema mostra a escolha lida antes da janela; `--tela
    // aviso-driver` ainda pode forçá-la para fotografar o popup.
    state.settings.driver_video = driver_video;

    // Modo USB: aplica a escolha salva (quando há uma e difere do estado real)
    // e mostra na tela o que está de fato ativo. `Armazenamento` nunca é
    // reaplicado no boot.
    state.settings.modo_usb = usb::preparar_inicial();
    crate::log::registrar!("usb: modo ativo {}", state.settings.modo_usb.id());

    // Idioma forçado pela linha de comando: muda a interface desta sessão e
    // **não** grava. `idioma_definido` fica `true` porque a pergunta "primeira
    // abertura?" já foi respondida por quem passou a chave — senão a tela de
    // boas-vindas cobriria justamente a foto que se queria tirar.
    if let Some(idioma) = idioma_forcado {
        state.settings.idioma = idioma;
        state.idioma_definido = true;
        state.overlays.retain(|o| *o != giochi_launcher_core::Overlay::BoasVindas);
        crate::log::registrar!("--idioma: {} ({}) — não grava", idioma.nome(), idioma.codigo());
    }

    // `--boas-vindas`: força a tela, mesmo com idioma já escolhido ou forçado.
    // É a única forma de conferir o layout dela numa máquina que já respondeu.
    if forcar_boas_vindas {
        state.idioma_definido = false;
        if !state.overlays.contains(&giochi_launcher_core::Overlay::BoasVindas) {
            state.overlays.push(giochi_launcher_core::Overlay::BoasVindas);
        }
        state.focus = giochi_launcher_core::focus::Focus::at(
            giochi_launcher_core::Zone::IdiomaLista,
            state.settings.idioma.indice(),
        );
        crate::log::registrar!("--boas-vindas: tela de escolha de idioma forçada");
    }

    if let Some(tela) = tela_inicial.as_deref() {
        abrir_tela(&mut state, tela)?;
        // O foco tem de acompanhar a tela.
        //
        // Faltava, e o efeito era medível: `--tela senha --teclas down,a`
        // reportava `foco HomeCarousel 0` porque o overlay era empilhado à mão
        // (`overlays.push`) sem passar por `focus_on`. O `↓` caía no carrossel e
        // nada acontecia — uma ferramenta de diagnóstico que não alcança a tela
        // que diz estar fotografando.
        //
        // É a mesma família do `--teclas` que aplicava antes de `Screen::Running`
        // (§13 do AGENTS.md): ferramenta que mede a intenção em vez do efeito.
        if let Some(overlay) = state.top_overlay() {
            let zona = overlay.zone();
            // Índice inicial: o idioma em vigor na lista de idiomas, e a
            // primeira linha em qualquer outro overlay.
            //
            // O `0` fixo fazia `--tela idiomas --idioma pt` destacar **inglês**
            // (linha 0) mesmo com o aparelho em português — e como o título da
            // tela é desenhado no idioma em foco, a foto saía com título em
            // inglês numa execução em que o log dizia `--idioma: Portuguese`.
            // Medido em 15/11/2026: os quadros `en` e `pt` da boas-vindas saíam
            // idênticos na área do painel.
            let indice = if zona == giochi_launcher_core::Zone::IdiomaLista {
                state.settings.idioma.indice()
            } else {
                0
            };
            state.focus = giochi_launcher_core::focus::Focus::at(zona, indice);
        }
        crate::log::registrar!("tela forcada por --tela: {tela}");
    }

    // `--sem-radio`: finge um aparelho sem Wi-Fi nem Bluetooth.
    //
    // Existe porque não há R35S na mão e ele **não tem rádio**: a única forma de
    // ver a tela que o usuário daquele aparelho vai ver é simular a capacidade
    // ausente. Sem esta chave, a verificação do R35S no lado do app ficaria
    // esperando hardware que talvez não venha.
    if args.iter().any(|a| a == "--sem-radio") {
        state = giochi_launcher_core::update(
            state,
            giochi_launcher_core::Cmd::CapacidadesSemFio {
                wifi: false,
                bluetooth: false,
            },
        );
        crate::log::registrar!("--sem-radio: aparelho simulado sem rádio (perfil R35S)");
    }

    // `--rede-real`: descarta o exemplo e pede uma varredura de verdade.
    //
    // As telas de rede abrem com dados de exemplo para fotografar o layout sem
    // hardware. Isso é bom para olhar o desenho e péssimo para provar que o
    // `wpa_cli` funciona: a foto mostraria números inventados e chamaria de
    // sucesso. Este sinal limpa o exemplo e liga a varredura real.
    if args.iter().any(|a| a == "--rede-real") {
        state.sem_fio.redes.clear();
        state.sem_fio.dispositivos.clear();
        state.sem_fio.conectado = None;
        state.sem_fio.erro = None;
        state.sem_fio.escaneando = true;
        state.sem_fio.bt_escaneando = true;
        crate::log::registrar!("--rede-real: varredura de verdade pedida");
    }

    // `--foco zona:indice`: coloca o destaque onde o teste precisa vê-lo.
    //
    // Existe porque um quadro parado no estado inicial nunca mostra o anel de
    // foco da tela fotografada — e foi justamente a falta de foco no painel de
    // configurações a queixa do usuário. Sem isto, "tem anel" e "não tem anel"
    // produzem o mesmo BMP.
    if let Some(i) = args.iter().position(|a| a == "--foco") {
        let pedido = args.get(i + 1).ok_or("--foco precisa de zona:indice")?;
        let (zona, indice) = pedido
            .split_once(':')
            .ok_or_else(|| format!("--foco espera zona:indice, veio {pedido}"))?;
        let zona = zona_com_nome(zona).ok_or_else(|| format!("--foco: zona desconhecida: {zona}"))?;
        let indice: usize = indice
            .parse()
            .map_err(|_| format!("--foco: índice inválido: {indice}"))?;
        state.focus = giochi_launcher_core::Focus::at(zona, indice);
        // Andar na coluna troca a categoria no reducer (`nav`); o flag tem de
        // fazer o mesmo, senão o destaque e o conteúdo divergem — que é
        // exatamente o estado que ele deveria ajudar a investigar.
        if zona == giochi_launcher_core::Zone::SettingsSidebar
            && indice < giochi_launcher_core::SETTINGS_CATEGORIES.len()
        {
            state.settings_category = indice;
        }
        crate::log::registrar!(
            "foco forcado por --foco: {zona:?} {indice} (categoria {})",
            state.settings_category
        );
    }

    // `--categoria <nome|indice>`: escolhe a categoria das configurações.
    //
    // `--tela ajustes` só troca a aba; a categoria fica na primeira. Sem esta
    // chave não havia como fotografar "Som" nem exercitar uma linha ajustável
    // — e `--foco categorias:N` sozinho era **enganoso**: punha o destaque na
    // coluna sem mudar `settings_category`, então o `A` abria a linha da
    // categoria anterior. O diagnóstico media outro estado e chamava de ok.
    if let Some(i) = args.iter().position(|a| a == "--categoria") {
        let pedido = args.get(i + 1).ok_or("--categoria precisa de um nome")?;
        let indice = pedido
            .parse::<usize>()
            .ok()
            .filter(|n| *n < giochi_launcher_core::SETTINGS_CATEGORIES.len())
            .or_else(|| {
                giochi_launcher_core::SETTINGS_CATEGORIES
                    .iter()
                    .position(|c| c.eq_ignore_ascii_case(pedido))
            })
            .ok_or_else(|| {
                format!(
                    "--categoria: {pedido} desconhecida\nuse: {}",
                    giochi_launcher_core::SETTINGS_CATEGORIES.join(", ")
                )
            })?;
        state.settings_category = indice;
        state.tab = giochi_launcher_core::Tab::Settings;
        crate::log::registrar!("--categoria: {pedido} (indice {indice})");
    }

    // `--teclas "left,left,up"`: despacha uma sequência de comandos.
    //
    // Existe porque a navegação não tem como ser provada de fora: `--foco`
    // posiciona o destaque, mas não consegue mostrar o **resultado de andar**.
    // Foi justamente uma seta que não voltava ("não consigo voltar") que
    // passou por 169 testes verdes — o teste olhava o estado, não o caminho.
    //
    // Aceita só teclas: é diagnóstico de navegação, não um interpretador.
    // As teclas são **traduzidas** aqui e aplicadas depois, com o `App` já
    // montado e um quadro desenhado.
    //
    // A ordem não é detalhe: o arranjo da grade (colunas e itens por página) é
    // publicado pelo desenho. Aplicando as teclas antes do primeiro quadro, a
    // navegação usaria o padrão do estado — 4 colunas — que é exatamente o
    // número errado que causou o bug, e a ferramenta mostraria o comportamento
    // antigo como se fosse o atual.
    let sequencia: Option<(String, Vec<giochi_launcher_core::Cmd>)> =
        if let Some(i) = args.iter().position(|a| a == "--teclas") {
            let lista = args.get(i + 1).ok_or("--teclas precisa de uma lista")?;
            let mut cmds = Vec::new();
            for tecla in lista.split(',').map(|t| t.trim()).filter(|t| !t.is_empty()) {
                cmds.push(match tecla.to_ascii_lowercase().as_str() {
                    "up" | "cima" => giochi_launcher_core::Cmd::Nav(giochi_launcher_core::Dir::Up),
                    "down" | "baixo" => giochi_launcher_core::Cmd::Nav(giochi_launcher_core::Dir::Down),
                    "left" | "esquerda" => giochi_launcher_core::Cmd::Nav(giochi_launcher_core::Dir::Left),
                    "right" | "direita" => giochi_launcher_core::Cmd::Nav(giochi_launcher_core::Dir::Right),
                    "a" | "confirmar" => giochi_launcher_core::Cmd::Confirm,
                    "l2" | "subprev" => giochi_launcher_core::Cmd::SubPrev,
                    "r2" | "subnext" => giochi_launcher_core::Cmd::SubNext,
                    "l" | "tabprev" => giochi_launcher_core::Cmd::TabPrev,
                    "r" | "tabnext" => giochi_launcher_core::Cmd::TabNext,
                    "b" | "voltar" => giochi_launcher_core::Cmd::Back,
                    "x" | "opcoes" => giochi_launcher_core::Cmd::Options,
                    // Letra solta: digita na busca ou na senha.
                    //
                    // Sem isto, exercitar o teclado de senha de fora era
                    // impossivel — e o defeito "nao ha como confirmar a senha"
                    // so apareceu com um dedo no aparelho porque nenhuma
                    // ferramenta conseguia digitar.
                    "apagar" | "backspace" => giochi_launcher_core::Cmd::SearchBackspace,
                    letra if letra.chars().count() == 1 => {
                        giochi_launcher_core::Cmd::SearchPush(letra.chars().next().unwrap())
                    }
                    outra => return Err(format!("--teclas: tecla desconhecida: {outra}")),
                });
            }
            Some((lista.clone(), cmds))
        } else {
            None
        };

    // `--lancar <id|slug>`: pede o lançamento já na abertura.
    //
    // Existe porque o caminho "abrir display → rodar app → reabrir" não tem
    // como ser exercitado de fora: `/dev/fb0` devolve lixo sob KMSDRM e
    // `--dump-frame` abre processo novo. Sem isto, verificar o lançamento
    // exigiria um dedo no aparelho, e verificação que depende de dedo não
    // entra em rodada automatizada.
    //
    // Escreve em `state.lancar`, que é exatamente o campo que o reducer do
    // botão "Jogar" preenche — então o teste percorre o mesmo código, não uma
    // cópia dele.
    //
    // Aceita jogo **e** app, e o pedido leva o tipo: os dois índices valem 0 ao
    // mesmo tempo, então "abrir o 0" seria ambíguo. `--lancar app:0` e
    // `--lancar jogo:0` desfazem a ambiguidade; um slug também serve.
    if let Some(i) = args.iter().position(|a| a == "--lancar") {
        let pedido = args.get(i + 1).ok_or("--lancar precisa de id ou slug")?;
        state.lancar = Some(interpretar_pedido(pedido, &state, catalogo.as_ref())?);
        crate::log::registrar!("--lancar: pedido de lançamento para {pedido}");
    }

    // Entrada por evdev: o SDL fica só com a janela e o desenho.
    let map = input_evdev::ButtonsMap::load(std::path::Path::new(
        input_evdev::DEFAULT_MAP_PATH,
    ));
    if !map.is_complete() {
        crate::log::registrar!(
            "aviso: mapa de botões incompleto; usando o padrão embutido onde faltar"
        );
    }
    let evdev = input_evdev::EvdevInput::open(std::path::Path::new("/dev/input"), map.clone());
    if evdev.device_count() == 0 {
        crate::log::registrar!(
            "aviso: nenhum dispositivo em /dev/input — o controle não responderá.\n\
             No PC, isso é esperado se você não tem controle conectado."
        );
    }

    if let Some(modo) = carrossel_forcado {
        state.settings.carrossel = modo;
        crate::log::registrar!("--carrossel: {} — não grava", modo.id());
    }

    let mut app = app::App::new(painter, state, evdev, idioma_forcado, tema_forcado);

    // Captura: adiantar a animação **antes** do primeiro desenho. O caminho de
    // dump avança um número fixo de quadros, então o BMP não depende de quanto
    // o processo levou para abrir a janela — duas execuções do mesmo comando dão
    // o mesmo arquivo, que é o que permite comparar quadro com quadro.
    //
    // `--sem-efeitos` desliga a camada para a captura, independentemente do
    // tema: é como se confere, byte a byte, que o tema Star Dust **desligado** é
    // o launcher de produção (AGENTS §7).
    // `GIOCHI_EFEITOS=0` é o par de ambiente do `--sem-efeitos`: serve para o
    // `giochi-init` (ou quem estiver medindo bateria) desligar a camada sem
    // tocar na escolha de tema que o usuário gravou.
    let sem_efeitos = args.iter().any(|a| a == "--sem-efeitos")
        || std::env::var("GIOCHI_EFEITOS").map(|v| v == "0").unwrap_or(false);
    if sem_efeitos {
        app.desligar_efeitos();
    }
    if dump_frame.is_some() {
        // Sem congelar, a fase do carrossel 3D andaria entre a abertura e a
        // captura e o BMP deixaria de ser reprodutível.
        app.congelar_animacao();
        let quadros: u32 = args
            .iter()
            .position(|a| a == "--efeitos-quadros")
            .and_then(|i| args.get(i + 1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(90);
        app.preparar_efeitos(quadros);
    }

    // O supervisor desistiu de reiniciar? Ele grava o motivo em
    // `/run/giochi/launcher-parado` e dorme — a tela fica parada, sem texto, e
    // "tela parada" é indistinguível de "não ligou".
    //
    // O arquivo **normalmente não existe**: numa arrancada nova o `giochi-init`
    // apaga o rastro (§R12 — estado que sobra mentiria sobre a próxima). Quem o
    // encontra é quem subiu o launcher **com o supervisor desistido**, que é o
    // caso de quem entra por SSH para diagnosticar. É pouco, e é melhor que
    // nada: antes, esse launcher abria como se nada tivesse acontecido.
    if let Some(d) = system::Desistencia::ler(std::path::Path::new(system::ARQUIVO_PARADO)) {
        let frase = d.explicacao();
        crate::log::registrar!("sistema: o supervisor desistiu de reiniciar — {frase}");
        app.avisar(&frase);
    }

    // `--teclas`: um quadro primeiro (para o desenho publicar o arranjo da
    // grade), depois a sequência pelo mesmo `dispatch` da entrada real.
    if let Some((lista, cmds)) = sequencia {
        // A tela inicial é `Boot`, e nela o reducer ignora navegação e troca de
        // aba: sem este avanço as teclas não fazem nada e o estado impresso é o
        // inicial. Ver `App::avancar_boot`.
        app.avancar_boot();
        app.render();
        for cmd in cmds {
            app.aplicar(cmd);
            // Um quadro por comando, como no laço real: é o desenho que publica
            // o arranjo da grade, e ele muda quando a aba ou o filtro muda.
            app.render();
        }
        // O filtro e a categoria entram no log porque "o gatilho trocou de
        // sub-aba" é exatamente o que se quer provar — e o foco sozinho não
        // mostra isso (ele fica na grade de propósito).
        let estado = app.estado();
        crate::log::registrar!(
            "--teclas: {} -> foco {:?} {} | filtro {} | categoria {} | grade {}x{}",
            lista,
            estado.focus.zone,
            estado.focus.index,
            estado.library_filter.label(estado.settings.idioma),
            giochi_launcher_core::SETTINGS_CATEGORIES
                .get(estado.settings_category)
                .copied()
                .unwrap_or("?"),
            estado.grade_biblioteca.cols(),
            estado.grade_biblioteca.por_pagina()
        );

        // Sai depois de imprimir: `--teclas` é diagnóstico, e ficar no laço
        // dependia de um `timeout` que o aparelho não tem (`sh: timeout: not
        // found`) — a ferramenta travava em vez de responder. Com
        // `--dump-frame` o laço continua, porque a foto é o resultado.
        // Só sai quando não há outro diagnóstico pendente: `--lancar` e
        // `--conectar` acontecem **no laço**, e sair aqui os engoliria em
        // silêncio.
        let tem_lancamento = app.estado().lancar.is_some();
        let tem_rede = args
            .iter()
            .any(|a| a == "--conectar" || a == "--parear");
        if dump_frame.is_none() && !tem_lancamento && !tem_rede {
            return Ok(());
        }
    }

    // `--conectar ssid[:senha]` e `--parear mac`: exercitam o caminho de rede
    // sem dedo na tela. Imprimem o resultado e saem — são diagnóstico, não uso
    // normal, e por isso não esperam o laço de entrada.
    if let Some(i) = args.iter().position(|a| a == "--conectar") {
        let pedido = args.get(i + 1).ok_or("--conectar precisa de ssid[:senha]")?;
        let (ssid, senha) = pedido.split_once(':').unwrap_or((pedido, ""));
        crate::log::registrar!("--conectar: {ssid} (senha de {} caractere(s))", senha.chars().count());
        app.pedir_sem_fio(semfio::Pedido::Conectar {
            ssid: ssid.to_string(),
            senha: senha.to_string(),
        });
    }
    if let Some(i) = args.iter().position(|a| a == "--parear") {
        let mac = args.get(i + 1).ok_or("--parear precisa de um MAC")?;
        crate::log::registrar!("--parear: {mac}");
        app.pedir_sem_fio(semfio::Pedido::Parear {
            mac: mac.to_string(),
        });
    }
    let diagnosticando = args.iter().any(|a| a == "--conectar") || args.iter().any(|a| a == "--parear");

    let mut events = sdl.event_pump()?;
    let mut last = Instant::now();
    let inicio = Instant::now();
    // Quadros de verdade, contados. Assumir 60 Hz deu "10 por quadro" num
    // quadro que tinha 116 — a régua medindo a intenção (§13).
    let mut quadros_desenhados: u64 = 0;

    'outer: loop {
        quadros_desenhados += 1;
        for event in events.poll_iter() {
            if !app.handle_event(&event) {
                break 'outer;
            }
        }

        // Pedido de lançamento: o núcleo decidiu *o que* abrir, e aqui é o
        // único lugar que sabe *como* — fechar o display, rodar, reabrir.
        //
        // Antes desta checagem o botão "Jogar" só mostrava um aviso: o estado
        // mudava e nada abria. Sem este trecho o app escolhido no cartão
        // continuaria inalcançável.
        if let Some(pedido) = app.tomar_pedido_de_lancamento() {
            // `alvo` e `alvo_app` são listas diferentes: usar o índice do app na
            // lista de jogos abriria o jogo errado — e o sintoma ("abriu outra
            // coisa") não aponta para cá.
            let alvo = catalogo
                .as_ref()
                .and_then(|c| match pedido.tipo {
                    giochi_launcher_core::deteccao::Tipo::Jogo => c.alvo(pedido.indice),
                    giochi_launcher_core::deteccao::Tipo::App => c.alvo_app(pedido.indice),
                })
                .cloned();
            let slug_jogo = match pedido.tipo {
                giochi_launcher_core::deteccao::Tipo::Jogo => catalogo
                    .as_ref()
                    .and_then(|c| c.alvos.get(pedido.indice as usize))
                    .map(|a| a.slug.clone()),
                giochi_launcher_core::deteccao::Tipo::App => None,
            };
            crate::log::registrar!(
                "lançamento: tipo={:?} indice={} alvo={}",
                pedido.tipo,
                pedido.indice,
                alvo.as_ref()
                    .map(|a| a.slug.as_str())
                    .unwrap_or("(sem alvo no catálogo)")
            );

            // Consome o `App`: o `Painter` morre aqui e o DRM master é liberado.
            // Sem isso o filho recebe `kmsdrm not available` — medido no X35H.
            let estado = app.encerrar();
            let inicio_sessao = Instant::now();
            let agora_unix = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            if let Some(slug) = slug_jogo.as_deref() {
                historico.registrar_abertura(slug, agora_unix);
                if let Err(e) = historico.salvar() {
                    crate::log::registrar!("aviso: histórico de jogos não salvo ({e})");
                }
            }

            let mut recado: Option<String> = None;
            match alvo {
                Some(alvo) => match system::lancar_com_saida(&alvo, Some(&map)) {
                    Ok(system::Lancamento::EncerradoAMao) => {
                        recado = Some(
                            "jogo encerrado à mão (START+B por 1,5 s)".to_string(),
                        );
                    }
                    Ok(system::Lancamento::Terminou(codigo)) => {
                        crate::log::registrar!(
                            "sessão: {} terminou (status {})",
                            alvo.slug,
                            codigo.map(|c| c.to_string()).unwrap_or_else(|| "sinal".into())
                        );
                    }
                    Err(e) => {
                        crate::log::registrar!("sessão: {} não iniciou — {e}", alvo.slug);
                        recado = Some(e);
                    }
                },
                None => {
                    recado = Some(
                        "este app não está no catálogo do sistema: sem caminho para executar"
                            .to_string(),
                    );
                }
            }
            let decorrido = inicio_sessao.elapsed().as_secs();
            if let Some(slug) = slug_jogo.as_deref() {
                historico.registrar_duracao(slug, decorrido);
                if let Err(e) = historico.salvar() {
                    crate::log::registrar!("aviso: histórico de jogos não salvo ({e})");
                }
                crate::log::registrar!(
                    "sessão: {slug} durou {decorrido}s — voltando à interface"
                );
            }

            // Reabre a tela — o jogo pode ter deixado o conector em qualquer
            // modo, então a janela é criada do zero, não "reaproveitada".
            // A cadeia segue o idioma **atual**: o usuário pode ter trocado de
            // idioma enquanto o jogo rodava, e a tela que volta tem de abrir na
            // escrita nova.
            let mut estado = estado;
            // O catálogo pode ter mudado enquanto o app rodava — o usuário
            // instala pelo painel do PC com o jogo aberto no console. Voltar
            // para uma lista velha é o mesmo defeito de "não detecta", só que
            // com uma janela de tempo maior.
            let novo_catalogo = catalogo::Catalogo::detectar_podado()
                .ok()
                .map(|mut c| {
                    historico.aplicar_em_catalogo(&mut c);
                    c
                });
            if novo_catalogo.is_none() {
                if let Some(c) = catalogo.as_ref() {
                    historico.aplicar_em(&mut estado.games, &c.alvos);
                }
            }

            let cadeia = draw::cadeia_de_fontes(estado.settings.idioma, &font_path);
            let painter = criar_painter(&video, largura, altura, fullscreen, &cadeia)?;
            informar_projecao(&painter);
            let evdev = input_evdev::EvdevInput::open(
                std::path::Path::new("/dev/input"),
                map.clone(),
            );
            app = app::App::new(painter, estado, evdev, idioma_forcado, tema_forcado);
            if let Some(c) = novo_catalogo {
                let (games, apps) = (c.games.clone(), c.apps.clone());
                app.repor_catalogo(games, apps);
                catalogo = Some(c);
            }

            if let Some(msg) = recado {
                app.avisar(&msg);
            }
            last = Instant::now();
        }

        let now = Instant::now();
        let delta = now.duration_since(last).as_secs_f32();
        last = now;

        app.tick(delta.min(0.1));

        // O que está instalado pode ter mudado com o launcher aberto: instalar
        // pelo painel do PC não reinicia o aparelho. A revisão é barata (uma
        // `stat` por raiz a cada 2 s) e só varre o disco quando a assinatura
        // muda — ver `App::revisar_catalogo`.
        if let Some(novo) = app.revisar_catalogo(delta.min(0.1)) {
            catalogo = Some(novo);
        }

        app.render();

        // Diagnóstico de rede: o veredito é o aviso na tela, então espera ele
        // aparecer (ou desiste) e encerra com o texto no stderr.
        if diagnosticando {
            if let Some(msg) = app.ultimo_aviso() {
                crate::log::registrar!("rede: {msg}");
                return Ok(());
            }
            if inicio.elapsed().as_secs() > 40 {
                crate::log::registrar!("rede: sem resposta em 40 s");
                return Ok(());
            }
        }

        if let Some(path) = dump_frame.as_deref()
            .filter(|_| inicio.elapsed().as_millis() as u64 >= espera_ms)
        {
            // Com `--tela` a tela pedida pode não ser `Running` (sono, desligar).
            // Nesse caso grava no primeiro quadro, senão o laço nunca termina.
            let alvo = app.state.screen == giochi_launcher_core::Screen::Running
                || tela_inicial.is_some();
            if alvo {
                app.save_frame(path)?;
                break;
            }
        }

        // Trava em ~60 Hz sem depender de vsync do backend.
        let frame = Duration::from_micros(16_666);
        let elapsed = now.elapsed();
        if elapsed < frame {
            std::thread::sleep(frame - elapsed);
        }

        // `--desempenho`: a medida vai para a saída, não para o olho de quem
        // olha a tela. Conta **chamadas de backend**, que é o que limita este
        // aparelho, e lê o RSS do `/proc` — nenhuma das duas é estimativa.
        if let Some(segundos) = medir_segundos {
            let decorrido = inicio.elapsed().as_secs_f32();
            if decorrido >= segundos {
                let chamadas = app.chamadas_de_desenho();
                // Quadros **desenhados** — o `render` sai cedo quando nada muda,
                // e dividir pelas iterações do laço daria um número 30× menor.
                let quadros = app.quadros_desenhados().max(1);
                let (rss, pico) = system::memoria().unwrap_or((0, 0));
                // A camada de efeitos é medida **separada** do resto: "o quadro
                // ficou caro" e "o efeito ficou caro" são perguntas diferentes,
                // e um número só responde a mais barata das duas.
                let efeitos = if app.efeitos_ativos() {
                    let e = app.efeitos();
                    format!(
                        " · efeitos {} chamada(s)/quadro, {} brasa(s), {} brilho(s)",
                        e.desenhos(),
                        e.brasas(),
                        e.brilhos()
                    )
                } else {
                    String::new()
                };
                println!(
                    "desempenho: {chamadas} chamada(s) de desenho em {quadros} quadro(s) \
                     desenhado(s) de {quadros_desenhados} ({decorrido:.1} s) — {:.0} por \
                     quadro · RSS {rss} MiB (pico {pico} MiB){efeitos}",
                    chamadas as f64 / quadros as f64
                );
                break;
            }
        }
    }

    crate::log::registrar!("=== launcher encerrando (fim do laço) ===");
    Ok(())
}
