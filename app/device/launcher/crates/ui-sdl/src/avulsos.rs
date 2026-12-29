//! Comandos que rodam **sem abrir a interface**.
//!
//! São dez, e todos nasceram como `if args… { …; return Ok(()); }` no meio do
//! `main()`, que chegou a 944 linhas por causa disso. Aqui cada um é uma função
//! que devolve `Ok(true)` quando tratou o pedido: o `main` não precisa saber
//! qual comando existe, só perguntar um por um.
//!
//! ## Por que `Ok(false)` em vez de `Option`
//!
//! Porque o erro importa. `--brilho 150` num aparelho sem backlight gravaável
//! tem de **falhar**, e falhar com a mensagem de quem tentou; um `None` que
//! significa "não era comigo" e outro que significa "tentei e não deu" é o
//! mesmo campo contando dois fatos (AGENTS.md §13).

use std::time::Duration;

use giochi_launcher_core::idioma::Idioma;

use crate::{backlight, catalogo, draw, emuladores, input_evdev, portmaster, system, volume};

/// `--catalogo-adicionar`: roda e sai.
///
/// Devolve `Ok(true)` quando tratou o pedido — quem chamou sai do `main`.
/// `Ok(false)` significa "não era comigo", e o launcher segue para a interface.
pub(crate) fn catalogo_adicionar(args: &[String]) -> Result<bool, String> {
    // `--catalogo-adicionar <dir>`: põe um app instalado no índice do aparelho.
    //
    // Existe para o aparelho se catalogar **sozinho**, sem Node e sem PC. O
    // caminho natural num portátil é copiar o `.giochi` para o cartão e instalar
    // ali; exigir SSH + Node para o cartão aparecer na tela tornaria o cartão
    // inútil.
    //
    // Grava em arquivo temporário e move: um corte de energia no meio da escrita
    // deixaria JSON truncado no lugar do catálogo, e o launcher leria lixo.
    let Some(i) = args.iter().position(|a| a == "--catalogo-adicionar") else {
        return Ok(false);
    };
        let dir = args
            .get(i + 1)
            .ok_or("--catalogo-adicionar precisa da pasta do app")?;
        let caminho_meta = std::path::Path::new(dir).join("metadata.json");
        let texto_meta = std::fs::read_to_string(&caminho_meta)
            .map_err(|e| format!("{}: {e}", caminho_meta.display()))?;
        let meta: serde_json::Value =
            serde_json::from_str(&texto_meta).map_err(|e| format!("metadata inválido: {e}"))?;

        let caminho_indice = catalogo::caminho();
        let atual = std::fs::read_to_string(&caminho_indice).unwrap_or_else(|_| {
            // Catálogo ausente não é erro: é o primeiro app do aparelho.
            r#"{"schemaVersion":1,"apps":[]}"#.to_string()
        });

        let novo = catalogo::adicionar_ao_indice(&atual, dir, &meta)?;
        let temporario = caminho_indice.with_extension("json.novo");
        std::fs::write(&temporario, novo)
            .map_err(|e| format!("{}: {e}", temporario.display()))?;
        std::fs::rename(&temporario, &caminho_indice)
            .map_err(|e| format!("não consegui mover para {}: {e}", caminho_indice.display()))?;

        let quantos = serde_json::from_str::<serde_json::Value>(
            &std::fs::read_to_string(&caminho_indice).unwrap_or_default(),
        )
        .ok()
        .and_then(|v| v.get("apps").and_then(|a| a.as_array()).map(|a| a.len()))
        .unwrap_or(0);
        crate::log::registrar!("catálogo: {caminho_indice:?} agora com {quantos} app(s)");
    Ok(true)
}


/// `--simbolos`: roda e sai.
///
/// Devolve `Ok(true)` quando tratou o pedido — quem chamou sai do `main`.
/// `Ok(false)` significa "não era comigo", e o launcher segue para a interface.
pub(crate) fn simbolos(args: &[String]) -> Result<bool, String> {
    // `--simbolos`: imprime o que o tradutor de `buttons.map` entende e sai.
    //
    // Serve para verificar o mapa de um aparelho **sem o aparelho**: se o mapa
    // declara um símbolo que não está nesta lista, o botão é descartado em
    // silêncio (aconteceu duas vezes, ver AGENTS.md). A lista é a do próprio
    // tradutor, não uma cópia — `scripts/verificar-mapa.mjs` compara com ela.
    if !(args.iter().any(|a| a == "--simbolos")) {
        return Ok(false);
    }
        for simbolo in input_evdev::SIMBOLOS_CONHECIDOS {
            println!("{simbolo}");
        }
    Ok(true)
}


/// `--testar-backlight`: roda e sai.
///
/// Devolve `Ok(true)` quando tratou o pedido — quem chamou sai do `main`.
/// `Ok(false)` significa "não era comigo", e o launcher segue para a interface.
pub(crate) fn testar_backlight(args: &[String]) -> Result<bool, String> {
    // Diagnóstico de campo: prova que o caminho do backlight funciona neste
    // painel, sem precisar passar pelo menu de energia. A tela pisca de
    // propósito — é o sinal de que escreveu no sysfs.
    if !(args.iter().any(|a| a == "--testar-backlight")) {
        return Ok(false);
    }
        let mut bl = backlight::Backlight::discover();
        if !bl.disponivel() {
            crate::log::registrar!("nenhum /sys/class/backlight/*/brightness gravável");
            return Err("sem backlight".into());
        }
        println!("apagando o painel por 2 s...");
        bl.apagar();
        std::thread::sleep(Duration::from_secs(2));
        println!("restaurando...");
        bl.restaurar();
        println!("ok");
    Ok(true)
}


/// `--brilho`: roda e sai.
///
/// Devolve `Ok(true)` quando tratou o pedido — quem chamou sai do `main`.
/// `Ok(false)` significa "não era comigo", e o launcher segue para a interface.
pub(crate) fn brilho(args: &[String]) -> Result<bool, String> {
    // Exercita exatamente a função que o slider usa, para provar que o caminho
    // chega ao painel — e que a escolha fica gravada para o `giochi-init`.
    let Some(i) = args.iter().position(|a| a == "--brilho") else {
        return Ok(false);
    };
        let pct: u8 = args
            .get(i + 1)
            .and_then(|v| v.parse().ok())
            .ok_or("--brilho precisa de um valor de 0 a 100")?;
        let mut bl = backlight::Backlight::discover();
        if !bl.disponivel() {
            return Err("nenhum /sys/class/backlight/*/brightness gravável".into());
        }
        let antes = bl.fracao_atual();
        bl.definir_fracao(pct);
        println!(
            "brilho: {antes:?}% -> {:?}% (pedido {pct}%)",
            bl.fracao_atual()
        );
    Ok(true)
}


/// `--volume`: roda e sai.
///
/// Devolve `Ok(true)` quando tratou o pedido — quem chamou sai do `main`.
/// `Ok(false)` significa "não era comigo", e o launcher segue para a interface.
pub(crate) fn volume(args: &[String]) -> Result<bool, String> {
    // Diagnóstico de volume: usa o mesmo `Volume` que a UI, então prova o
    // caminho inteiro (descoberta do elemento, faixa do hardware, persistência).
    let Some(i) = args.iter().position(|a| a == "--volume") else {
        return Ok(false);
    };
        let pct: u8 = args
            .get(i + 1)
            .and_then(|v| v.parse().ok())
            .ok_or("--volume precisa de um valor de 0 a 100")?;
        let mut v = volume::Volume::novo(volume::abrir_mixer());
        if !v.disponivel() {
            return Err("nenhum mixer ALSA com volume de reprodução".into());
        }
        let antes = v.atual();
        v.definir(pct);
        println!("volume: {antes}% -> {}% (pedido {pct}%)", v.atual());
    Ok(true)
}


/// `--mostrar-volume`: roda e sai.
///
/// Devolve `Ok(true)` quando tratou o pedido — quem chamou sai do `main`.
/// `Ok(false)` significa "não era comigo", e o launcher segue para a interface.
pub(crate) fn mostrar_volume(args: &[String]) -> Result<bool, String> {

    if !(args.iter().any(|a| a == "--mostrar-volume")) {
        return Ok(false);
    }
        let v = volume::Volume::novo(volume::abrir_mixer());
        match v.disponivel() {
            true => println!("volume do mixer: {}%", v.atual()),
            false => println!("sem mixer com volume de reprodução"),
        }
    Ok(true)
}


/// `--espiar-input`: roda e sai.
///
/// Devolve `Ok(true)` quando tratou o pedido — quem chamou sai do `main`.
/// `Ok(false)` significa "não era comigo", e o launcher segue para a interface.
pub(crate) fn espiar_input_cmd(args: &[String]) -> Result<bool, String> {
    // Espião de entrada: responde "o evento chega ao sistema?" separado de
    // "o app faz algo com ele?". Sem isso, botão mudo não é diagnosticável.
    let Some(i) = args.iter().position(|a| a == "--espiar-input") else {
        return Ok(false);
    };
        let segundos: u64 = args
            .get(i + 1)
            .and_then(|v| v.parse().ok())
            .unwrap_or(15);
        espiar_input(segundos)?;
    Ok(true)
}


/// `--checar-energia`: roda e sai.
///
/// Devolve `Ok(true)` quando tratou o pedido — quem chamou sai do `main`.
/// `Ok(false)` significa "não era comigo", e o launcher segue para a interface.
pub(crate) fn checar_energia(args: &[String]) -> Result<bool, String> {
    // Diagnóstico que NÃO desliga: mostra o que o device tree declara.
    //
    // Não é veredito sobre o `poweroff`: no X55 a propriedade não existe e o
    // aparelho desliga normalmente (medido). Serve para comparar aparelhos e
    // perceber mudança no device tree.
    if !(args.iter().any(|a| a == "--checar-energia")) {
        return Ok(false);
    }
        let declarado = system::declaracao_de_energia();
        println!(
            "system-power-controller no device tree: {}",
            if declarado { "declarado" } else { "ausente" }
        );
        println!();
        println!("isto é informação, não veredito: no X55 a propriedade é ausente");
        println!("e `poweroff` desliga o aparelho de verdade (medido em 03/11/2026).");
        println!("para saber se desliga, o caminho é desligar.");
    Ok(true)
}


/// `--fontes`: roda e sai.
///
/// Devolve `Ok(true)` quando tratou o pedido — quem chamou sai do `main`.
/// `Ok(false)` significa "não era comigo", e o launcher segue para a interface.
pub(crate) fn fontes(args: &[String], idioma_forcado: Option<Idioma>, font_path: &str) -> Result<bool, String> {
    // `--fontes` sai **antes** de pedir um dispositivo de vídeo.
    //
    // É um diagnóstico para rodar por SSH num aparelho sem tela: a primeira
    // versão imprimia depois de `video.window(...)`, e no R35S em 15/11/2026 o
    // comando respondeu `Error: "No available video device"` — a ferramenta que
    // responde "por que o chinês sai como quadradinhos?" recusava-se a rodar
    // justamente onde a pergunta aparece. Mesma família do `--tamanho` que não
    // conferia o drawable (§13): a ferramenta medindo a intenção.
    if !(args.iter().any(|a| a == "--fontes")) {
        return Ok(false);
    }
        let idioma = idioma_forcado
            .or_else(crate::preferencias::carregar_idioma)
            .unwrap_or(giochi_launcher_core::idioma::Idioma::PADRAO);
        let cadeia = draw::cadeia_de_fontes(idioma, font_path);
        println!("idioma: {} ({})", idioma.nome(), idioma.codigo());
        println!(
            "escritas deste idioma: {}",
            idioma.fontes().join(", ")
        );
        println!("cadeia resolvida neste aparelho:");
        for (i, caminho) in cadeia.iter().enumerate() {
            let existe = std::path::Path::new(caminho).exists();
            println!(
                "  {i}: {caminho}{}",
                if existe { "" } else { "   [NÃO EXISTE]" }
            );
        }
        // O veredito é **medido**, e não deduzido do tamanho da lista: a
        // primeira versão dizia "sem fonte" para o português porque a cadeia
        // tinha um elemento, e a escrita latina está no DejaVu. Ver
        // `draw::cobertura_da_fonte`.
        let amostra = idioma.amostra();
        let mut melhor: Option<(usize, usize, &str)> = None;
        for caminho in &cadeia {
            if let Some((cobertos, total)) = draw::cobertura_da_fonte(caminho, amostra) {
                // `map_or` e não `is_none_or`: este último é 1.82 e o MSRV do
                // workspace é 1.75. Clippy com `-D warnings` reprova a diferença.
                if melhor.map_or(true, |(c, _, _)| cobertos > c) {
                    melhor = Some((cobertos, total, caminho));
                }
                if cobertos == total {
                    break;
                }
            }
        }
        println!("amostra da escrita: {amostra:?}");
        match melhor {
            Some((cobertos, total, fonte)) => {
                println!(
                    "veredito: {cobertos}/{total} caractere(s) cobertos por {fonte}"
                );
                if cobertos < total {
                    println!(
                        "          o texto deste idioma sai com glifo faltando — \
                         instale a fonte da escrita (docs/idiomas.md)"
                    );
                }
            }
            None => println!(
                "veredito: não consegui abrir nenhuma fonte da cadeia; \
                 nada de texto será desenhado"
            ),
        }
    Ok(true)
}


/// `--sincronizar-ports`: roda e sai.
///
/// Devolve `Ok(true)` quando tratou o pedido — quem chamou sai do `main`.
/// `Ok(false)` significa "não era comigo", e o launcher segue para a interface.
pub(crate) fn sincronizar_ports(args: &[String]) -> Result<bool, String> {
    // Ports do PortMaster: materializa `/user/ports` → cartões em `/user/apps`.
    //
    // A bandeira existe porque é o único jeito de conferir o resultado por SSH
    // sem abrir a interface — e abrir a interface custa uma volta do
    // `giochi-init`, cuja cota de reinício é pequena (§13).
    if !(args.iter().any(|a| a == "--sincronizar-ports")) {
        return Ok(false);
    }
        let relatorio = portmaster::sincronizar(&portmaster::raiz_ports(), &portmaster::raiz_apps());
        for aviso in &relatorio.avisos {
            println!("aviso: {aviso}");
        }
        match relatorio.resumo() {
            Some(linha) => println!("{linha}"),
            None => println!(
                "ports: {} não existe — nada a sincronizar (é o caso do PC)",
                portmaster::raiz_ports().display()
            ),
        }
    Ok(true)
}

/// `--sincronizar-emuladores`: materializa os cartões e sai.
///
/// Mesmo motivo do `--sincronizar-ports`: conferir por SSH sem abrir a
/// interface, que custa uma volta do `giochi-init`.
pub(crate) fn sincronizar_emuladores(args: &[String]) -> Result<bool, String> {
    if !args.iter().any(|a| a == "--sincronizar-emuladores") {
        return Ok(false);
    }
    let relatorio = emuladores::sincronizar(
        &emuladores::raiz_retroarch(),
        &emuladores::raiz_psp(),
        &portmaster::raiz_apps(),
    );
    for aviso in &relatorio.avisos {
        println!("aviso: {aviso}");
    }
    match relatorio.resumo() {
        Some(linha) => println!("{linha}"),
        None => println!(
            "emuladores: nada instalado em {} / {} — nada a sincronizar",
            emuladores::raiz_retroarch().display(),
            emuladores::raiz_psp().display()
        ),
    }
    Ok(true)
}

/// `--sincronizar-j2me`: materializa os cartões dos `.jar`/`.jad` e sai.
pub(crate) fn sincronizar_j2me(args: &[String]) -> Result<bool, String> {
    if !args.iter().any(|a| a == "--sincronizar-j2me") {
        return Ok(false);
    }
    let relatorio = crate::j2me::sincronizar_padrao();
    for aviso in &relatorio.avisos {
        println!("aviso: {aviso}");
    }
    match relatorio.resumo() {
        Some(linha) => println!("{linha}"),
        None => println!(
            "j2me: nenhum .jar/.jad ou core FreeJ2ME ausente — nada a sincronizar"
        ),
    }
    Ok(true)
}

/// `--sincronizar-roms`: materializa os cartões das ROMs e sai.
pub(crate) fn sincronizar_roms(args: &[String]) -> Result<bool, String> {
    if !args.iter().any(|a| a == "--sincronizar-roms") {
        return Ok(false);
    }
    let relatorio = crate::roms::sincronizar_padrao();
    for aviso in &relatorio.avisos {
        println!("aviso: {aviso}");
    }
    match relatorio.resumo() {
        Some(linha) => println!("{linha}"),
        None => println!("roms: nenhuma ROM encontrada ou emulador ausente — nada a sincronizar"),
    }
    Ok(true)
}

pub(crate) fn espiar_input(segundos: u64) -> Result<(), String> {
    use std::time::{Duration, Instant};

    let dir = std::path::Path::new("/dev/input");
    let entradas = std::fs::read_dir(dir).map_err(|e| format!("{dir:?}: {e}"))?;

    let mut dispositivos = Vec::new();
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        let nome_arquivo = caminho.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !nome_arquivo.starts_with("event") {
            continue;
        }
        let nome = std::fs::read_to_string(
            std::path::Path::new("/sys/class/input")
                .join(nome_arquivo)
                .join("device/name"),
        )
        .map(|t| t.trim().to_string())
        .unwrap_or_else(|_| "?".into());

        match std::fs::File::open(&caminho) {
            Ok(f) => dispositivos.push((caminho, nome, f)),
            Err(e) => crate::log::registrar!("nao consegui abrir {}: {e}", caminho.display()),
        }
    }

    if dispositivos.is_empty() {
        return Err("nenhum /dev/input/event* legível".into());
    }

    println!(
        "espiando {} dispositivo(s) por {segundos}s — pressione os botões agora",
        dispositivos.len()
    );
    for (caminho, nome, _) in &dispositivos {
        println!("  {} [{nome}]", caminho.display());
    }

    // `read` bloqueante numa thread por dispositivo, com timeout por quadro.
    let (tx, rx) = std::sync::mpsc::channel();
    for (_caminho, nome, arquivo) in dispositivos {
        let tx = tx.clone();
        std::thread::spawn(move || {
            use std::io::Read;
            let mut arquivo = arquivo;
            // 24 bytes = `struct input_event` em 64 bits (timeval 16 + 3 u16 + pad).
            let mut buf = [0u8; 24];
            // `while let` em vez de `loop`+`match`: a única saída é a falha de
            // leitura (o dispositivo sumiu), e o `break` implícito diz isso
            // sem precisar de um braço que só serve para sair.
            while arquivo.read_exact(&mut buf).is_ok() {
                let tipo = u16::from_ne_bytes([buf[16], buf[17]]);
                let codigo = u16::from_ne_bytes([buf[18], buf[19]]);
                let valor = i32::from_ne_bytes([buf[20], buf[21], buf[22], buf[23]]);
                // EV_KEY = 1. Ignora autorepeat (2) para não inundar.
                if tipo == 1 && valor != 2 {
                    let _ = tx.send((nome.clone(), codigo, valor));
                }
            }
        });
    }

    let limite = Instant::now() + Duration::from_secs(segundos);
    let mut vistos = 0u32;
    while Instant::now() < limite {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok((nome, codigo, valor)) => {
                let acao = if valor == 1 { "DOWN" } else { "UP  " };
                let apelido = nome_de_tecla(codigo);
                println!("{acao} codigo={codigo:<4} {apelido:<16} [{nome}]");
                vistos += 1;
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => break,
        }
    }

    println!("--- {vistos} evento(s) ---");
    if vistos == 0 {
        println!("nada chegou: o problema é antes do app (driver, DTS ou botão)");
    }
    Ok(())
}

pub(crate) fn nome_de_tecla(codigo: u16) -> &'static str {
    match codigo {
        114 => "KEY_VOLUMEDOWN",
        115 => "KEY_VOLUMEUP",
        116 => "KEY_POWER",
        102 => "KEY_HOME",
        0x220 => "BTN_DPAD_UP",
        0x221 => "BTN_DPAD_DOWN",
        0x222 => "BTN_DPAD_LEFT",
        0x223 => "BTN_DPAD_RIGHT",
        0x130 => "BTN_SOUTH(A)",
        0x131 => "BTN_EAST(B)",
        0x133 => "BTN_NORTH(X)",
        0x134 => "BTN_WEST(Y)",
        0x136 => "BTN_TL(L)",
        0x137 => "BTN_TR(R)",
        0x13a => "BTN_SELECT",
        0x13b => "BTN_START",
        0x13c => "BTN_MODE",
        _ => "?",
    }
}
