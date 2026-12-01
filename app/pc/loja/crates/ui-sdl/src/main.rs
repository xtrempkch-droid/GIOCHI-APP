//! Entrada da loja.
//!
//!   giochi-loja                          janela 1180×760 com o catálogo embutido
//!   giochi-loja --catalogo <arq.json>    carrega um catálogo assinado
//!   giochi-loja --demo                   habilita o fluxo de pagamento de teste
//!   giochi-loja --dump-frame <arq.bmp>   desenha a tela atual num BMP e sai
//!   giochi-loja --teclas up,down,enter   aplica teclas e imprime a tela resultante
//!   giochi-loja --teclas down --json     imprime o estado em JSON (ASCII puro)
//!   giochi-loja --fonte <arquivo.ttf>    fonte alternativa
//!
//! `--dump-frame` e `--teclas` existem pelo mesmo motivo que no launcher: uma
//! interface que só pode ser vista com olho humano não entra em verificação
//! automática, e foi assim que o launcher ficou meses sem prova de que desenhava.
//! Com os dois, dá para comparar quadros pixel a pixel e provar que a navegação
//! mudou o que devia mudar.
//!
//! `SDL_VIDEODRIVER=dummy` faz o mesmo caminho rodar sem tela — no PC, e é
//! assim que o teste roda.

mod capa;
mod desenho;
mod pc;
mod ui;

/// Código de tecla para `Tecla`, para quando o campo de busca tem foco e as
/// setas ainda precisam navegar. `None` quer dizer que nao e tecla de navegacao.
fn tecla_de_code(k: Keycode) -> Option<Tecla> {
    match k {
        Keycode::Up => Some(Tecla::Cima),
        Keycode::Down => Some(Tecla::Baixo),
        Keycode::Left => Some(Tecla::Esquerda),
        Keycode::Right => Some(Tecla::Direita),
        Keycode::Return | Keycode::KpEnter => Some(Tecla::Confirmar),
        _ => None,
    }
}

use giochi_loja_core::catalogo::{Catalogo, CatalogoAssinado};
use sdl2::event::Event;
use sdl2::mouse::MouseButton;
use sdl2::keyboard::Keycode;
use ui::{Estado, Tecla};

/// Chave que o provedor "simulado" aceita. Ver `--ativar` no `--ajuda`.
const CHAVE_DE_TESTE: &str = "CHAVE-DE-TESTE-1";

const LARGURA: u32 = 1180;
const ALTURA: u32 = 760;

fn ajuda() {
    println!(
        r#"giochi-loja — loja do Giochi para o PC

  --catalogo <arquivo>   catálogo assinado (JSON)
  --demo                 fluxo de pagamento de teste (código PIX não pagável)
  --dump-frame <bmp>     desenha e grava um BMP, sem abrir janela
  --teclas <lista>       teclas separadas por vírgula: up,down,left,right,enter,esc
  --tamanho <LxA>        tamanho da janela (padrão 1180x760); o layout se adapta
  --clique <x,y>         clique do mouse em coordenadas da janela (repetível);
                         o alvo vem das áreas que o desenho publicou, então isto
                         exercita o caminho real: desenhar -> acertar -> agir
  --json                 imprime o estado em JSON, sem texto acentuado
  --fonte <ttf>          fonte alternativa
  --chave-catalogo <arg> chave pública do catálogo: arquivo .pem ou o valor
  --ativar <chave>       ativa uma chave de licença e imprime JSON (sai com 3 se falhar)
  --provedor <nome>      simulado (padrão) ou lemonsqueezy
                         simulado aceita só a chave "CHAVE-DE-TESTE-1", com
                         limite de 1 instância: exercita sucesso, chave inválida
                         e limite atingido
  --aparelho <arg>       chave pública do aparelho: base64 ou arquivo
  --cartao <dir>         cartão/destino montado: lê os apps instalados em
                         <dir>/games e <dir>/apps e mede o espaço (Unix)
  --mensagem-catalogo    imprime os bytes que o binário assina/verifica
  --ajuda                esta mensagem

Variáveis:
  GIOCHI_LOJA_FONTE      mesma coisa que --fonte
  SDL_VIDEODRIVER=dummy  roda sem tela (necessário para --dump-frame no PC)

Sem --catalogo a loja abre com um catálogo de demonstração para que a tela
possa ser vista. O catálogo de verdade é assinado e, sem --chave-catalogo, a
assinatura não é conferida — a loja diz isso na abertura."#
    );
}

/// Catálogo de demonstração: existe para a tela ter conteúdo sem rede.
///
/// Ele **não** é assinado, e a loja avisa. Um catálogo embutido que fingisse ser
/// o real seria a mesma mentira do `#002` que apareceu no cartão do launcher.
///
/// Todo item aqui é **jogo de console** (aarch64, `/user/apps`): esta loja roda
/// no PC, mas não vende nada que rode no PC. Um título que se dissesse "para PC"
/// seria o erro de conceito que o layout existe para evitar.
fn catalogo_de_demonstracao() -> Catalogo {
    use giochi_loja_core::catalogo::Item;
    use giochi_loja_core::preco::{Moeda, Preco};

    // Tamanhos variados de propósito: é o que dá sentido ao painel de espaço, ao
    // "ocultar o que não cabe" e à ordenação por tamanho.
    let item = |slug: &str, titulo: &str, ano: u16, centavos: u32, desc: &str| Item {
        slug: slug.into(),
        titulo: titulo.into(),
        ano,
        descricao: desc.into(),
        preco: Preco::new(centavos, Moeda::BRL),
        versao: "1.0.0".into(),
        tamanho_bytes: (slug.len() as u64 * 7 + centavos as u64) * 9_731,
        sha256: String::new(),
        url: format!("https://cdn.giochi.example/{slug}.giochi"),
        assinatura: String::new(),
        chave_pacote: String::new(),
    };

    Catalogo {
        versao: giochi_loja_core::catalogo::VERSAO,
        gerado_em: 0,
        invalida_antes: None,
        itens: vec![
            item("arcade-volleyball", "Arcade Volleyball", 1988, 0,
                 "Vôlei de praia em dois contra dois, port nativo em C++ e SDL2, roda no console."),
            item("pacman", "Pac-Man", 1980, 1990,
                 "Labirinto 21x21 com quatro fantasmas de perseguição distinta. Nativo em Rust."),
            item("cobrinha", "Cobrinha", 1997, 990,
                 "Grade de 24 colunas com passos discretos. O clássico da cobrinha."),
            item("volley", "Volley", 1988, 1490,
                 "Vôlei em Rust e SDL2, feito neste repositório para exercitar o ciclo lançar/voltar."),
            // Mais itens de demonstração de propósito: com 4 itens a grade de
            // 1180 px cabe numa linha só, e a verificação do CI ("↓ desce uma
            // **linha**") passaria sem exercitar nada. Doze itens dão três
            // linhas e uma grade com cara de loja no `--dump-frame`.
            item("spacewar", "Spacewar!", 1962, 0,
                 "Dois jogadores, gravidade central e torpedos. O primeiro jogo de tela de vídeo."),
            item("neon-drift", "Neon Drift", 2024, 2990,
                 "Corrida noturna com rastro de luz. Nativo em Rust, roda a 60 quadros no console."),
            item("pong", "Pong", 1972, 0,
                 "Duas raquetes, uma bola e o placar. O mínimo que ainda é um jogo."),
            item("tetris", "Tetris", 1984, 1990,
                 "Sete peças, campo de dez colunas e velocidade crescente."),
            item("asteroids", "Asteroids", 1979, 1490,
                 "Campo aberto, rochas que se dividem e inércia de verdade."),
            item("xadrez", "Xadrez", 1997, 2490,
                 "Motor simples com abertura de livro e três níveis de dificuldade."),
            item("paciencia", "Paciência", 1990, 990,
                 "Klondike clássico, com arrastar de carta e desfazer ilimitado."),
            item("lunar-lander", "Lunar Lander", 1979, 0,
                 "Pouso com gravidade, combustível e terreno gerado por semente."),
        ],
    }
}

fn tecla_de(texto: &str) -> Option<Tecla> {
    Some(match texto {
        "up" | "cima" => Tecla::Cima,
        "down" | "baixo" => Tecla::Baixo,
        "left" | "esquerda" => Tecla::Esquerda,
        "right" | "direita" => Tecla::Direita,
        "enter" | "confirmar" => Tecla::Confirmar,
        "esc" | "voltar" => Tecla::Voltar,
        _ => return None,
    })
}

fn fonte_padrao() -> String {
    // A fonte não vai no repositório (mesma decisão do launcher). Ordem:
    // variável, CWD, caminhos do sistema. No Windows e no macOS o caminho do
    // sistema resolve; se nada existir, o texto simplesmente não aparece e o
    // layout continua de pé.
    if let Ok(f) = std::env::var("GIOCHI_LOJA_FONTE") {
        return f;
    }
    for c in [
        "assets/fonts/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/Library/Fonts/Arial.ttf",
        "C:\\Windows\\Fonts\\segoeui.ttf",
    ] {
        if std::path::Path::new(c).is_file() {
            return c.to_string();
        }
    }
    String::new()
}

/// Slugs instalados num destino: diretórios em `games/` e `apps/`.
///
/// A convenção é a do Giochi System: um pacote instalado é um **diretório**
/// `<raiz>/games/<slug>` (o `.giochi` copiado para lá **não** é instalação —
/// quem extrai é o aparelho). Contar arquivo `.giochi` como instalado seria
/// mentir sobre o que o launcher vai encontrar.
fn instalados_em(raiz: &str) -> Vec<String> {
    let mut slugs = Vec::new();
    for sub in ["games", "apps"] {
        let Ok(entradas) = std::fs::read_dir(format!("{raiz}/{sub}")) else { continue };
        for e in entradas.flatten() {
            if !e.path().is_dir() {
                continue;
            }
            if let Some(nome) = e.file_name().to_str() {
                slugs.push(nome.to_string());
            }
        }
    }
    slugs.sort();
    slugs.dedup();
    slugs
}

/// Interpreta a saída do `df -kP`. Pura, para poder ser testada.
///
/// O formato do `-P` é POSIX: seis campos, e o **sexto** é o ponto de
/// montagem — mas ele pode conter espaço, então o recorte é por contagem a
/// partir da esquerda, e o resto da linha é o ponto.
///
/// Devolve `None` quando a linha não serve. Zero não é resposta: um total de
/// zero significa "não mediu", e a tela tem de poder dizer "—".
fn interpretar_df(texto: &str) -> (Option<u64>, Option<u64>, Option<String>) {
    // Linha 1 é o cabeçalho; a 2 é a do caminho pedido.
    let Some(linha) = texto.lines().nth(1) else { return (None, None, None) };
    let campos: Vec<&str> = linha.split_whitespace().collect();
    // filesystem, total, usado, disponível, capacidade, ponto
    if campos.len() < 6 {
        return (None, None, None);
    }
    let total_k: u64 = campos[1].parse().unwrap_or(0);
    let usado_k: u64 = campos[2].parse().unwrap_or(0);
    if total_k == 0 {
        return (None, None, None);
    }
    // Do sexto campo em diante, junto: o ponto de montagem pode ter espaço.
    let ponto = campos[5..].join(" ");
    (Some(usado_k * 1024), Some(total_k * 1024), Some(ponto))
}

/// Espaço usado, total e **ponto de montagem** do sistema de arquivos que
/// contém `caminho`.
///
/// `std` não tem `statvfs`, e acrescentar uma dependência para ler dois números
/// custa mais do que vale (o `Cargo.lock` é commitado e o CI usa `--locked`).
/// No Unix, `df -kP` responde. **No Windows devolve `None`** — e a tela diz "—",
/// que é a verdade: não medimos. Zero seria mentira.
///
/// # Por que o ponto de montagem também volta
///
/// Porque sem ele o número pode ser de outra coisa. `--cartao /tmp/copia` mede
/// o disco do **PC**, não o cartão do console — e a tela mostraria "Cartão do
/// console (/user)" com o espaço do computador. Medido: apontei para uma cópia
/// do `/user` do X55 e o `df` respondeu o `tmpfs` do `/tmp`.
fn espaco_em(caminho: &str) -> (Option<u64>, Option<u64>, Option<String>) {
    if !cfg!(unix) {
        return (None, None, None);
    }
    let Ok(saida) = std::process::Command::new("df").arg("-kP").arg(caminho).output() else {
        return (None, None, None);
    };
    if !saida.status.success() {
        return (None, None, None);
    }
    interpretar_df(&String::from_utf8_lossy(&saida.stdout))
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let mut catalogo_path: Option<String> = None;
    let mut dump: Option<String> = None;
    let mut teclas: Vec<String> = Vec::new();
    let mut demo = false;
    let mut fonte = fonte_padrao();
    let mut chave_catalogo: Option<String> = None;
    let mut json = false;
    let mut mostrar_mensagem = false;
    let mut ativar: Option<String> = None;
    let mut provedor_nome: String = "simulado".into();
    let mut aparelho_b64: Option<String> = None;
    let mut cartao: Option<String> = None;
    let mut cliques: Vec<String> = Vec::new();
    let mut tamanho: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--ajuda" | "-h" => {
                ajuda();
                return Ok(());
            }
            "--catalogo" => {
                i += 1;
                catalogo_path = args.get(i).cloned();
            }
            "--dump-frame" => {
                i += 1;
                dump = args.get(i).cloned();
            }
            "--teclas" => {
                i += 1;
                teclas = args
                    .get(i)
                    .map(|s| s.split(',').map(|x| x.trim().to_string()).collect())
                    .unwrap_or_default();
            }
            "--fonte" => {
                i += 1;
                fonte = args.get(i).cloned().unwrap_or(fonte);
            }
            "--chave-catalogo" => {
                i += 1;
                chave_catalogo = args.get(i).cloned();
            }
            "--demo" => demo = true,
            "--json" => json = true,
            // Diagnóstico do contrato: imprime exatamente os bytes que este
            // binário assina/verifica. Foi o que permitiu achar a divergência
            // com o gerador em JS, e voltará a ser útil na próxima mudança de
            // formato.
            "--mensagem-catalogo" => mostrar_mensagem = true,
            // Ativação sem tela: é o caminho que o CI e o suporte usam, e o
            // mesmo código que a tela chama.
            "--ativar" => {
                i += 1;
                ativar = args.get(i).cloned();
            }
            "--provedor" => {
                i += 1;
                provedor_nome = args.get(i).cloned().unwrap_or(provedor_nome);
            }
            "--tamanho" => {
                i += 1;
                tamanho = args.get(i).cloned();
            }
            "--clique" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    cliques.push(v.clone());
                }
            }
            "--cartao" => {
                i += 1;
                cartao = args.get(i).cloned();
            }
            "--aparelho" => {
                i += 1;
                aparelho_b64 = args.get(i).cloned();
            }
            outro => return Err(format!("argumento desconhecido: {outro} (use --ajuda)")),
        }
        i += 1;
    }

    // Catálogo: arquivo, ou demonstração.
    let catalogo = if let Some(caminho) = &catalogo_path {
        let texto = std::fs::read_to_string(caminho)
            .map_err(|e| format!("não consegui ler {caminho}: {e}"))?;
        let assinado = CatalogoAssinado::de_json(&texto)
            .map_err(|e| format!("{caminho}: {e}"))?;

        match &chave_catalogo {
            Some(b64) => {
                // Aceita **caminho de arquivo** ou o valor direto. Quem publica
                // tem o `.pub.pem` no disco; exigir que ele cole a chave no
                // terminal é o tipo de atrito que produz erro de aspas — e
                // produzir "chave com 0 bytes" como primeira mensagem.
                let chave = if std::path::Path::new(b64).is_file() {
                    giochi_loja_core::ChavePublica::de_arquivo(b64)
                } else {
                    giochi_loja_core::ChavePublica::de_texto(b64)
                }
                .map_err(|e| format!("chave do catálogo ({b64}): {e}"))?;
                // Verificar é obrigatório quando a chave é dada: um catálogo que
                // não passa não abre, e a loja não "avisa e continua".
                assinado
                    .verificar(&chave)
                    .map_err(|e| format!("catálogo recusado: {e}"))?;
                eprintln!("catálogo verificado contra a chave informada");
                assinado.catalogo
            }
            None => {
                eprintln!(
                    "AVISO catálogo carregado SEM verificação de assinatura \
                     (passe --chave-catalogo); os itens podem ser de qualquer origem"
                );
                assinado.catalogo
            }
        }
    } else {
        eprintln!("nenhum --catalogo: usando o catálogo de demonstração (não assinado)");
        catalogo_de_demonstracao()
    };

    // A chave pública do aparelho: em produção vem do arquivo que o aparelho
    // gerou; aqui pode vir por flag, para exercitar o fluxo no PC.
    let aparelho = match &aparelho_b64 {
        Some(v) if std::path::Path::new(v).is_file() => {
            giochi_loja_core::ChavePublica::de_arquivo(v).map_err(|e| e.to_string())?
        }
        Some(v) => giochi_loja_core::ChavePublica::de_texto(v).map_err(|e| e.to_string())?,
        // Sem --aparelho, uma chave de demonstração **derivada**: 32 bytes
        // quaisquer não formam um ponto Ed25519 válido, e usar `de_bytes` aqui
        // dava "a chave não é Ed25519".
        None => giochi_loja_core::ChavePublica::de_semente(&[7u8; 32]),
    };

    if let Some(chave) = &ativar {
        use giochi_loja_core::provedor::{LemonSqueezy, Provedor, Simulado};
        // O provedor é escolhido por nome, e "simulado" existe para o CI: sem
        // rede e sem credencial não há como exercitar o caminho de erro do
        // limite de instâncias, que é o que substitui o nosso backend.
        let provedor: Box<dyn Provedor> = match provedor_nome.as_str() {
            "lemonsqueezy" => Box::new(LemonSqueezy::default()),
            // A chave de teste é **fixa**. Construir o simulado com a chave
            // digitada fazia ele aceitar qualquer coisa — e o teste de chave
            // errada passava sem provar nada. Chave fixa + limite 1 exercita os
            // três caminhos: sucesso, chave inválida e limite atingido.
            "simulado" => Box::new(Simulado::com_chave(CHAVE_DE_TESTE, 1)),
            outro => return Err(format!("provedor desconhecido: {outro}")),
        };
        // O app vem do catálogo já carregado. Sem `--catalogo`, o de
        // demonstração serve: a ativação não depende de o app existir.
        let app_do_pedido = catalogo
            .itens
            .first()
            .map(|i| i.slug.clone())
            .unwrap_or_else(|| "desconhecido".into());
        match provedor.ativar(chave, &aparelho, &app_do_pedido) {
            Ok(a) => {
                println!(
                    "{}",
                    serde_json::json!({
                        "ativado": true,
                        "provedor": a.provedor,
                        "app": a.app,
                        "instancia": a.instancia,
                        "revalidar_em": a.revalidar_em,
                    })
                );
                return Ok(());
            }
            Err(e) => {
                println!("{}", serde_json::json!({ "ativado": false, "erro": e.to_string() }));
                std::process::exit(3);
            }
        }
    }

    if mostrar_mensagem {
        // A mensagem canônica do catálogo **como carregado**, antes de qualquer
        // transformação: é o que o gerador precisa produzir byte a byte.
        print!("{}", String::from_utf8_lossy(&catalogo.mensagem()));
        return Ok(());
    }

    // O tamanho é resolvido **antes** do estado: `--teclas` e `--clique` aplicam
    // sobre a grade real, e usar o padrão aqui foi o bug que fez o launcher
    // navegar com 4 colunas num layout de 2.
    let (largura, altura) = match &tamanho {
        None => (LARGURA, ALTURA),
        Some(t) => {
            let (l, a) = t
                .split_once(['x', 'X'])
                .ok_or_else(|| format!("--tamanho espera LxA — recebi {t}"))?;
            let l: u32 = l.trim().parse().map_err(|_| format!("largura inválida em {t}"))?;
            let a: u32 = a.trim().parse().map_err(|_| format!("altura inválida em {t}"))?;
            if l < 640 || a < 480 {
                return Err(format!("--tamanho {t}: o mínimo é 640x480 (a barra e o painel não cabem abaixo disso)"));
            }
            (l, a)
        }
    };

    let mut estado = Estado::novo(largura as i32, altura as i32).com_catalogo(catalogo);
    if demo {
        estado = estado.demo();
    }
    // `--cartao` aponta para o cartão SD montado (ou para a pasta que a loja
    // usa como destino). Só com ele o painel mostra números; sem ele, "—".
    if let Some(raiz) = &cartao {
        let instalados = instalados_em(raiz);
        let (usado, total, montagem) = espaco_em(raiz);
        estado = estado
            .com_instalados(instalados)
            .com_espaco(usado, total)
            .com_montagem(montagem);
    }

    // Carrega a fonte antes de abrir a janela: `ttf::init()` não pode ser
    // chamado duas vezes, e guardar o contexto é o que evita isso quando a
    // janela é recriada.
    let mut ttf: Option<&'static sdl2::ttf::Sdl2TtfContext> = None;
    if !fonte.is_empty() {
        let ok = sdl2::ttf::init().is_ok();
        if ok {
            // `init` devolve a cada chamada um contexto novo; o `Box::leak` é o
            // preço de um tipo que não é `Send`/`Sync` e precisa viver o
            // processo inteiro. O launcher faz o mesmo, pelo mesmo motivo.
            ttf = Some(Box::leak(Box::new(sdl2::ttf::init().map_err(|e| e.to_string())?)));
        }
    }

    // `--teclas` sem `--dump-frame` pressupõe que alguém quer ver a tela final;
    // sem driver gráfico isso não existe. O caminho é sempre: aplicar teclas,
    // desenhar, gravar.
    let headless = dump.is_some();

    let sdl = sdl2::init()?;
    let _ttf_guard = sdl2::ttf::init().ok();
    let video = sdl.video()?;

    // `position_centered` devolve um `WindowBuilder` diferente do de
    // `window()`, então as duas metades do `if` não têm o mesmo tipo. O jeito
    // que compila é montar um builder só e encadear a posição à parte.
    // Redimensionável: é uma janela de PC, e o layout já se recalcula a cada
    // quadro (`grade_da_janela` lê `pintor.largura`).
    let mut builder = video.window("Giochi Loja", largura, altura);
    builder.resizable();
    if !headless {
        builder.position_centered();
    }
    let janela = builder.build().map_err(|e| e.to_string())?;
    let canvas = janela.into_canvas().build().map_err(|e| e.to_string())?;

    let mut pintor = desenho::Pintor::novo(canvas, ttf, fonte, largura as i32, altura as i32);

    // Aplica as teclas pedidas antes do primeiro desenho: a tela final é a que
    // importa, e desenhar o estado inicial primeiro foi o bug do `--teclas` no
    // launcher (usava a grade de 4 colunas, que era o valor padrão, e não o real).
    let mut saiu = false;
    for nome in &teclas {
        match tecla_de(nome) {
            Some(t) => {
                if !estado.tecla(t) {
                    saiu = true;
                    break;
                }
            }
            None => return Err(format!("tecla desconhecida: {nome}")),
        }
    }
    // `--json` existe porque **verificação de CI não pode depender de texto
    // acentuado**. O PowerShell 5.1 lê a saída de um processo nativo com a code
    // page OEM, e "seleção" chega como "seleÃ§Ã£o" — o mesmo defeito que já
    // quebrou a perna Windows dos apps de Python. Aqui a saída de máquina é
    // ASCII puro e o texto bonito fica para o humano.
    // Um desenho antes dos cliques: é ele que publica as áreas. Sem isso o
    // clique não teria onde acertar, e o teste mediria o vazio.
    for par in &cliques {
        estado.desenhar(&mut pintor);
        let (x, y) = par
            .split_once(',')
            .ok_or_else(|| format!("--clique espera x,y — recebi {par}"))?;
        let x: i32 = x.trim().parse().map_err(|_| format!("x inválido em {par}"))?;
        let y: i32 = y.trim().parse().map_err(|_| format!("y inválido em {par}"))?;
        estado.clique(x, y);
    }

    if json {
        println!(
            "{}",
            serde_json::json!({
                "modal": format!("{:?}", estado.modal),
                "aba": format!("{:?}", estado.aba),
                "busca": estado.busca,
                "cursor": estado.cursor(),
                "subaba": format!("{:?}", estado.subaba),
                // O que veio do disco. Sem isto no JSON, "não medido" e "medi
                // zero" ficam indistinguíveis para a verificação — e a regra
                // da tela é justamente que eles não são a mesma coisa.
                "instalados": estado.instalados.clone(),
                "espaco_usado": estado.espaco().0,
                "espaco_total": estado.espaco().1,
                // Onde o número foi medido. `null` = não medido; `/home` ou `/`
                // = o valor é do PC, não do cartão.
                "espaco_montagem": estado.montagem(),
                "incompat_oculto": estado.incompat_oculto,
                "filtro": format!("{:?}", estado.filtro),
                "rolagem": estado.rolagem,
                "selecao": estado.selecao,
                "item": estado.catalogo.as_ref()
                    .and_then(|c| c.itens.get(estado.selecao))
                    .map(|i| i.slug.clone()),
                "preco_centavos": estado.catalogo.as_ref()
                    .and_then(|c| c.itens.get(estado.selecao))
                    .map(|i| i.preco.centavos),
                "mensagem": estado.mensagem,
                // A grade vai no JSON para a verificação poder afirmar o
                // invariante ("↓ anda exatamente uma linha") em vez de fixar um
                // número que muda com o layout — foi o que quebrou o CI quando
                // a lista virou grade.
                "colunas": estado.grade.colunas,
                "por_pagina": estado.grade.por_pagina,
            })
        );
    } else {
        println!(
            "aba: {:?}  modal: {:?}  seleção: {}  {}{}",
            estado.aba,
            estado.modal,
            estado.selecao,
            estado
                .catalogo
                .as_ref()
                .and_then(|c| c.itens.get(estado.selecao))
                .map(|i| format!("item: {} · {}", i.titulo, i.preco))
                .unwrap_or_else(|| "sem item".into()),
            if estado.mensagem.is_empty() { String::new() } else { format!("  msg: {}", estado.mensagem) }
        );
    }

    estado.desenhar(&mut pintor);

    if let Some(caminho) = &dump {
        pintor.para_bmp(caminho)?;
        eprintln!("quadro gravado: {caminho}");
        return Ok(());
    }
    if saiu {
        return Ok(());
    }

    // O teclado de texto só é ligado quando o campo de busca tem foco: com
    // `text_input` ativo, `Q` vira letra em vez de "sair". O laço liga e desliga
    // conforme o estado, uma vez por quadro.
    let mut texto_ligado = false;
    let mut eventos = sdl.event_pump()?;
    'laco: loop {
        for evento in eventos.poll_iter() {
            let t = match evento {
                Event::Quit { .. } => break 'laco,
                Event::MouseMotion { x, y, .. } => {
                    estado.mouse(x, y);
                    None
                }
                Event::MouseButtonDown { x, y, mouse_btn: MouseButton::Left, .. } => {
                    estado.clique(x, y);
                    None
                }
                Event::MouseWheel { y, .. } => {
                    estado.roda(y);
                    None
                }
                Event::TextInput { text, .. } => {
                    for c in text.chars() {
                        estado.digitar(c);
                    }
                    None
                }
                Event::KeyDown { keycode: Some(k), .. } => {
                    // Backspace e as setas dentro do campo: o `TextInput` não
                    // cobre edição. Fora do campo, `Backspace` não faz nada.
                    if estado.busca_ativa() {
                        match k {
                            Keycode::Backspace => {
                                estado.apagar();
                                continue;
                            }
                            Keycode::Escape => {
                                estado.tecla(Tecla::Voltar);
                                continue;
                            }
                            Keycode::Up | Keycode::Down | Keycode::Return
                            | Keycode::KpEnter => {
                                if let Some(t) = tecla_de_code(k) {
                                    if !estado.tecla(t) {
                                        break 'laco;
                                    }
                                }
                                continue;
                            }
                            _ => {}
                        }
                    }
                    match k {
                        Keycode::Up => Some(Tecla::Cima),
                        Keycode::Down => Some(Tecla::Baixo),
                        Keycode::Left => Some(Tecla::Esquerda),
                        Keycode::Right => Some(Tecla::Direita),
                        Keycode::Tab => Some(Tecla::Busca),
                        Keycode::Return | Keycode::KpEnter => Some(Tecla::Confirmar),
                        Keycode::Escape => Some(Tecla::Voltar),
                        Keycode::Q => Some(Tecla::Sair),
                        _ => None,
                    }
                }
                _ => None,
            };
            if let Some(t) = t {
                if !estado.tecla(t) {
                    break 'laco;
                }
            }
        }
        // Liga/desliga o texto conforme o foco do campo, e só quando muda.
        let quer_texto = estado.busca_ativa();
        if quer_texto != texto_ligado {
            if quer_texto {
                video.text_input().start();
            } else {
                video.text_input().stop();
            }
            texto_ligado = quer_texto;
        }
        estado.desenhar(&mut pintor);
        pintor.canvas.present();
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
    Ok(())
}

#[cfg(test)]
mod testes_disco {
    use super::*;

    #[test]
    fn le_a_linha_do_df_posix() {
        let saida = "Filesystem 1024-blocks Used Available Capacity Mounted on\n\
                     /dev/sdb1  32450486272 288571392 32161914880       1% /media/GIOCHI_USER\n";
        let (usado, total, ponto) = interpretar_df(saida);
        assert_eq!(usado, Some(288571392 * 1024));
        assert_eq!(total, Some(32450486272 * 1024));
        assert_eq!(ponto.as_deref(), Some("/media/GIOCHI_USER"));
    }

    #[test]
    fn o_ponto_de_montagem_pode_ter_espaco() {
        // O recorte por `split_whitespace` a seco perderia "Meu Cartao".
        let saida = "Filesystem 1024-blocks Used Available Capacity Mounted on\n\
                     /dev/sdc1  100 40 60 40% /media/Meu Cartao SD\n";
        let (_, total, ponto) = interpretar_df(saida);
        assert_eq!(total, Some(100 * 1024));
        assert_eq!(ponto.as_deref(), Some("/media/Meu Cartao SD"));
    }

    #[test]
    fn total_zero_nao_e_medida() {
        // "0 de 0" seria informação falsa: um cartão cheio apareceria vazio.
        let saida = "Filesystem 1024-blocks Used Available Capacity Mounted on\n\
                     x  0 0 0 0% /mnt\n";
        assert_eq!(interpretar_df(saida), (None, None, None));
    }

    #[test]
    fn linha_truncada_nao_vira_numero_inventado() {
        assert_eq!(interpretar_df(""), (None, None, None));
        assert_eq!(interpretar_df("Filesystem 1024-blocks Used\n/dev/x 10 5\n"), (None, None, None));
    }
}
