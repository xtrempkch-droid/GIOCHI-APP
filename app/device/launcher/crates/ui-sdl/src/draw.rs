//! Painter: as primitivas de desenho sobre o `SDL_Renderer`.
//!
//! ## Por que escalar com `set_logical_size`
//!
//! O protótipo calculava a escala à mão e errava (usava 960 e 1280 no mesmo
//! cálculo, cortando 106 px de cada lado em 640×480). O SDL2 já resolve isso:
//! `set_logical_size(1280, 720)` desenha num espaço fixo e o SDL letterboxa
//! mantendo proporção. Todo desenho abaixo usa coordenadas de **projeto**, e a
//! conversão de toque é `window_to_logical`.
//!
//! ## Por que gradiente em faixas
//!
//! `SDL_Renderer` não tem gradiente. Em vez de shader próprio (que exigiria
//! GLES direto e quebraria o backend software do SDL), o gradiente é
//! aproximado por faixas de 4 px. Com 4 px de altura a diferença é invisível e
//! o custo é baixo (~80 chamadas por cartão).

#[cfg(any(feature = "texto", feature = "imagem"))]
use std::collections::HashMap;

use sdl2::pixels::{Color, PixelFormatEnum};
use sdl2::rect::{FPoint, Rect};
use sdl2::render::{BlendMode, Vertex, VertexIndices, WindowCanvas};
use sdl2::surface::Surface;
#[cfg(any(feature = "texto", feature = "imagem"))]
use sdl2::render::TextureCreator;
#[cfg(feature = "imagem")]
use sdl2::image::LoadTexture;
#[cfg(feature = "imagem")]
use sdl2::render::Texture;
#[cfg(feature = "texto")]
use sdl2::ttf::{Font, Sdl2TtfContext};
use sdl2::video::Window;
#[cfg(any(feature = "texto", feature = "imagem"))]
use sdl2::video::WindowContext;

use crate::icons::{self, Prim};
use crate::theme;

/// Alinhamento horizontal do texto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Rotação do desenho em relação ao espaço de projeto.
///
/// Existe porque o painel do aparelho é retrato (720x1280) enquanto a UI é
/// desenhada em 1280x720. Sem girar, o conteúdo sai deitado e com tarja preta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rotation {
    None,
    /// 90° no sentido horário: o topo do projeto vai para a direita do painel.
    Cw90,
    /// 90° no sentido anti-horário: o topo do projeto vai para a esquerda do
    /// painel.
    Ccw90,
}

// Não existe constante dizendo qual sentido este aparelho usa. A orientação é
// um fato do sistema (montagem do painel), publicado em
// `/sys/class/graphics/fbcon/rotate`, e é lida por `crate::display`. Um app que
// carrega "o X55 precisa de anti-horário" fica errado na primeira revisão de
// hardware — e esse é o tipo de erro que o usuário percebe como "de ponta a
// cabeça" sem ter como diagnosticar.

/// Onde o app procura a fonte, em ordem.
///
/// Cobre Buildroot, Debian/Ubuntu e Arch — e o **Buildroot é o que importa**:
/// no aparelho a fonte fica em `/usr/share/fonts/dejavu/`, que não estava nesta
/// lista e fazia a UI aparecer sem nenhum rótulo, mesmo com a biblioteca e o
/// arquivo presentes.
pub const CANDIDATOS_FONTE: [&str; 6] = [
    "assets/fonts/DejaVuSans.ttf",
    "/usr/share/fonts/dejavu/DejaVuSans.ttf",          // Buildroot (Giochi System)
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", // Debian/Ubuntu
    "/usr/share/fonts/TTF/DejaVuSans.ttf",             // Arch
    "/usr/share/fonts/dejavu-sans/DejaVuSans.ttf",     // algumas distros
    "app/device/launcher/assets/fonts/DejaVuSans.ttf",
];

/// Diretórios onde as fontes de escrita não-latina costumam estar.
///
/// A ordem é "do mais específico do projeto para o mais genérico do sistema", e
/// cobre Buildroot, Debian/Ubuntu e Arch — o Buildroot é o que importa, porque é
/// o aparelho. Se nenhum deles tiver a fonte do idioma, a cadeia simplesmente
/// não cresce: o texto daquele idioma sai com glifo faltando e o log avisa uma
/// vez, em vez de o app recusar-se a abrir.
pub const DIRETORIOS_FONTE: [&str; 11] = [
    "assets/fonts",
    "app/device/launcher/assets/fonts",
    "/usr/share/fonts/truetype/noto",   // Debian/Ubuntu (Noto por escrita)
    "/usr/share/fonts/noto",            // Arch
    "/usr/share/fonts/opentype/noto",   // CJK costuma ser .ttc aqui
    // O Buildroot instala cada pacote de fonte na **sua própria** pasta, não
    // numa comum: `wqy-zenhei` vai para `/usr/share/fonts/wqy-zenhei/`. Sem
    // estas três entradas, ligar `BR2_PACKAGE_WQY_ZENHEI=y` na imagem não
    // mudaria nada no app — ele procuraria o arquivo num diretório onde o
    // pacote nunca o põe, e o chinês continuaria em quadradinhos **sem nenhum
    // erro**. É a classe de defeito do `--fontes` deduzindo em vez de medir.
    "/usr/share/fonts/wqy-zenhei",
    "/usr/share/fonts/wqy-microhei",
    "/usr/share/fonts/truetype/wqy",
    "/usr/share/fonts/truetype/dejavu", // o que o Buildroot tem hoje
    "/usr/share/fonts/dejavu",
    "/usr/share/fonts/TTF",
];

/// Monta a cadeia de fontes para um idioma: a principal primeiro, e depois as
/// que o idioma declara e que **existem** neste sistema.
///
/// ## Por que a principal continua na frente
///
/// O `DejaVuSans.ttf` é a fonte do resto da interface — títulos de jogo, números,
/// relógio. Trocá-la pela fonte do idioma mudaria o desenho de tudo que é latino.
/// A escolha é **por string**, em `Painter::fonte_para`: um texto em chinês não é
/// coberto pela principal e desce a cadeia; um título de jogo em latim é coberto
/// pela principal e fica exatamente como era.
///
/// ## O que ela garante
///
/// A lista nunca é vazia e nunca repete caminho. `principal` está sempre na
/// posição 0, mesmo que não exista — é o caminho que o aviso de "fonte não
/// carregada" imprime, e é o que o operador precisa ver para corrigir.
pub fn cadeia_de_fontes(idioma: giochi_launcher_core::idioma::Idioma, principal: &str) -> Vec<String> {
    use giochi_launcher_core::idioma::Idioma;

    let mut cadeia = vec![principal.to_string()];
    // As fontes do idioma escolhido vêm primeiro: é o texto que o usuário lê o
    // tempo todo, e a ordem decide qual fonte desenha quando mais de uma cobre
    // o mesmo caractere.
    acrescentar_fontes(&mut cadeia, idioma);
    // E as dos outros nove **também**, porque a lista de idiomas mostra todos os
    // nomes nativos o tempo todo — nas boas-vindas e em Config › Aparência. Sem
    // isto, a lista de quem está em inglês desenha „中文" como quadradinhos, e
    // justamente a linha que a pessoa precisa escolher fica ilegível. Medido no
    // PC em 15/11/2026: `nenhuma das 1 fonte(s) cobre "中文"`.
    for outra in Idioma::TODOS {
        if outra != idioma {
            acrescentar_fontes(&mut cadeia, outra);
        }
    }
    cadeia
}

/// Acrescenta à cadeia as fontes que `idioma` declara e que existem no sistema.
fn acrescentar_fontes(cadeia: &mut Vec<String>, idioma: giochi_launcher_core::idioma::Idioma) {
    for nome in idioma.fontes() {
        for dir in DIRETORIOS_FONTE {
            let caminho = format!("{dir}/{nome}");
            if std::path::Path::new(&caminho).exists() && !cadeia.iter().any(|c| c == &caminho) {
                cadeia.push(caminho);
                break;
            }
        }
    }
}

/// Mede quantos caracteres de `amostra` a fonte `caminho` desenha.
///
/// ## Por que medir, e não deduzir
///
/// A primeira versão de `--fontes` decidia pelo **tamanho da cadeia**: cadeia de
/// um elemento virava "pode sair com glifo faltando". Medido no R35S em
/// 15/11/2026, isso dava o veredito errado para o **português** — a escrita
/// latina está no DejaVu, e o app dizia que faltava fonte. Deduzir do tamanho é
/// a ferramenta medindo a configuração em vez do efeito (§13 do AGENTS.md).
///
/// Aqui a pergunta é feita ao próprio `TTF_GlyphIsProvided`, que é quem responde
/// `true` ou `false` por caractere. `None` = não deu para abrir a fonte.
///
/// `sdl2::ttf::init()` **não** exige dispositivo de vídeo: é isso que permite
/// rodar o diagnóstico por SSH num aparelho sem tela.
pub fn cobertura_da_fonte(caminho: &str, amostra: &str) -> Option<(usize, usize)> {
    #[cfg(feature = "texto")]
    {
        let ttf = sdl2::ttf::init().ok()?;
        let fonte = ttf.load_font(caminho, 14).ok()?;
        let total = amostra.chars().count();
        let cobertos = amostra
            .chars()
            .filter(|c| c.is_whitespace() || fonte.find_glyph(*c).is_some())
            .count();
        Some((cobertos, total))
    }
    #[cfg(not(feature = "texto"))]
    {
        let _ = (caminho, amostra);
        None
    }
}

/// Espaço de projeto de referência — a proporção (16:9), não o tamanho.
///
/// O espaço de projeto **real** é o do painel: ver [`projecao`]. Estas
/// constantes ficam para os testes de rotação e como proporção de referência do
/// layout.
pub const DESIGN_W: i32 = 1280;
pub const DESIGN_H: i32 = 720;

/// Tamanhos envolvidos em desenhar num painel de tamanho qualquer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Projecao {
    /// Espaço de projeto, em paisagem. É nele que o layout trabalha.
    pub design: (i32, i32),
    /// Espaço lógico que o SDL recebe. Igual ao output, então a escala é 1.
    pub logico: (u32, u32),
}

/// Calcula o espaço de projeto para um painel de `out` pixels.
///
/// # Por que o projeto acompanha o painel
///
/// A versão anterior projetava sempre em 1280×720 e deixava o SDL escalar. Num
/// painel 640×480 isso dá escala **0,5** — e aí `F_TINY` (9 px) vira **4,5 px**
/// de device, ilegível. Medido no X35H: o texto encolhia pela metade em relação
/// ao X55, onde a escala é 1,0.
///
/// Com o projeto = painel, a escala é **sempre 1,0**: a fonte de 9 px ocupa
/// 9 px de device em qualquer aparelho, e o layout usa a tela inteira em vez de
/// deixar faixa preta. O custo é que o layout precisa ser proporcional — é o que
/// `views::Moldura` faz.
pub fn projecao(rot: Rotation, out: (u32, u32)) -> Projecao {
    let (ow, oh) = out;
    match rot {
        // Sem giro: o projeto é o painel como está. 4:3 usa 4:3 inteiro.
        Rotation::None => Projecao {
            design: (ow as i32, oh as i32),
            logico: (ow, oh),
        },
        // Com giro: o painel é retrato e o projeto é paisagem, com as medidas
        // trocadas. O espaço lógico continua sendo o do dispositivo (as
        // primitivas emitem coordenadas já giradas), então escala 1,0 também.
        Rotation::Cw90 | Rotation::Ccw90 => Projecao {
            design: (oh as i32, ow as i32),
            logico: (ow, oh),
        },
    }
}

// ── matemática da rotação (pura, testável sem SDL) ──────────

/// Ponto do espaço de projeto → espaço de dispositivo.
///
/// `design` é o tamanho do projeto **em paisagem** (ver [`projecao`]); sob
/// rotação ele é o que vira largura do dispositivo.
pub fn rotate_point(rot: Rotation, design: (i32, i32), x: i32, y: i32) -> (i32, i32) {
    match rot {
        Rotation::None => (x, y),
        Rotation::Cw90 => (design.1 - y, x),
        Rotation::Ccw90 => (y, design.0 - x),
    }
}

/// Inverso de [`rotate_point`].
pub fn unrotate_point(rot: Rotation, design: (i32, i32), x: i32, y: i32) -> (i32, i32) {
    match rot {
        Rotation::None => (x, y),
        Rotation::Cw90 => (y, design.1 - x),
        Rotation::Ccw90 => (design.0 - y, x),
    }
}

/// Retângulo do espaço de projeto → espaço de dispositivo.
///
/// Um retângulo alinhado aos eixos continua retângulo sob múltiplo de 90°, então
/// largura e altura trocam e o canto é reposicionado. É isso que permite girar
/// canto arredondado, borda e gradiente sem tratamento especial.
pub fn rotate_rect(
    rot: Rotation,
    design: (i32, i32),
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> (i32, i32, i32, i32) {
    match rot {
        Rotation::None => (x, y, w, h),
        Rotation::Cw90 => (design.1 - y - h, x, h, w),
        Rotation::Ccw90 => (y, design.0 - x - w, h, w),
    }
}

/// Interpreta `0`, `90`, `270`/`ccw`. `None` = não configurado.
fn rotacao_de_valor(valor: &str) -> Option<Rotation> {
    match valor.trim() {
        "0" => Some(Rotation::None),
        "90" | "cw" => Some(Rotation::Cw90),
        "270" | "ccw" => Some(Rotation::Ccw90),
        _ => None,
    }
}

/// De onde ler a rotação configurada, na ordem de precedência.
///
/// O arquivo existe para o aparelho: `giochi-init` inicia o launcher sem
/// variáveis de ambiente, então sem ele trocar o sentido exigiria recompilar.
/// Fica no mesmo diretório do brilho salvo, que o init já usa.
const ROTATION_FILE: &str = "/user/.config/giochi/rotation";

/// Só o arquivo — a variável de ambiente é lida uma vez, na abertura.
///
/// Separado porque o laço quer exatamente isso: mudanças em disco, não em
/// ambiente (que exigiria reiniciar o processo de qualquer forma).
pub fn rotacao_do_arquivo() -> Option<Rotation> {
    std::fs::read_to_string(ROTATION_FILE)
        .ok()
        .and_then(|t| rotacao_de_valor(&t))
}

/// Rotação e a fonte que a decidiu, na ordem de precedência documentada em
/// `crate::display`.
///
/// `formato_retrato` é o último recurso: só entra quando ninguém declarou nada.
fn rotacao_configurada(formato_retrato: bool) -> (Rotation, crate::display::Fonte) {
    use crate::display::{rotacao_aplicavel, Fonte};

    let (declarada, fonte) = rotacao_declarada(formato_retrato);

    // A guarda contra girar duas vezes: numa imagem cujo `libSDL2` já gira o
    // quadro, a janela chega paisagem e o declarado continua sendo a rotação
    // do **painel**. Aplicá-la aqui daria 180° fora (issue #13).
    let aplicavel = rotacao_aplicavel(declarada, formato_retrato);
    if aplicavel != declarada {
        return (aplicavel, Fonte::Toolkit);
    }
    (aplicavel, fonte)
}

/// A rotação **declarada** pelo ambiente, pelo usuário ou pelo sistema — sem a
/// guarda do toolkit, que é aplicada em [`rotacao_configurada`].
fn rotacao_declarada(formato_retrato: bool) -> (Rotation, crate::display::Fonte) {
    use crate::display::{rotacao_do_sistema_com_fonte, Fonte};

    if let Ok(v) = std::env::var("GIOCHI_ROTATE") {
        if let Some(rot) = rotacao_de_valor(&v) {
            return (rot, Fonte::Ambiente);
        }
    }
    if let Some(rot) = rotacao_do_arquivo() {
        return (rot, Fonte::Usuario);
    }
    // A fonte pode ser `SistemaCmdline`: o sysfs do X55 dizia 0 enquanto o
    // `cmdline` pedia `fbcon=rotate:3`. Sem esse cruzamento o app desenhava em
    // projeto 720×1280 num painel retrato.
    if let Some((rot, fonte)) = rotacao_do_sistema_com_fonte() {
        return (rot, fonte);
    }

    // Ninguém declarou. Se o painel é retrato, algo precisa ser escolhido;
    // registra que foi palpite para não virar folclore depois.
    let rot = if formato_retrato {
        Rotation::Ccw90
    } else {
        Rotation::None
    };
    (rot, Fonte::Deduzido)
}

/// Recorte retangular, para desenhar listas que rolam.
#[derive(Clone, Copy, Debug)]
pub struct Clip {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub struct Painter {
    canvas: WindowCanvas,
    /// Quantas chamadas de backend foram feitas desde a criação.
    ///
    /// A pergunta que isto responde é a da issue #7: o teto deste aparelho é de
    /// **submissão**, não de shader — medido pelo Giochi System em 49,0 kdraws/s
    /// no R35S contra 90,7 na X55, com 4000 retângulos pequenos. Um quadro com
    /// 4000 elementos tem teto de ~12 fps **com a GPU ociosa**, e o jeito de
    /// saber se um quadro chegou perto disso é contar, não estimar.
    ///
    /// Conta o que o desenho pede ao SDL — `fill_rect`, `draw_line`, `copy`,
    /// `clear` —, e não chamadas às funções públicas daqui: `fill_round_rect`
    /// são várias bandas, e cada banda é uma submissão.
    pub chamadas: u64,
    /// Guardado porque `Texture` empresta do `TextureCreator`. Criar um por
    /// texto obrigaria a manter os dois vivos ao mesmo tempo dentro da função.
    #[cfg(any(feature = "texto", feature = "imagem"))]
    creator: TextureCreator<WindowContext>,
    /// Texturas de capa já carregadas, por caminho.
    ///
    /// `Some(None)` é "tentei e não deu" — o cache guarda a falha para não
    /// tentar abrir o PNG de novo a cada quadro. Depender de `unsafe_textures`
    /// (feature do `sdl2`) é o que permite guardar a `Texture` ao lado do
    /// `TextureCreator`: as duas são filhas do mesmo canvas e morrem com ele.
    #[cfg(feature = "imagem")]
    texturas: HashMap<String, Option<Texture>>,
    #[cfg(feature = "texto")]
    ttf: Option<&'static Sdl2TtfContext>,
    /// Fonte por tamanho. Guardadas sem empréstimo do `Painter`, por isso
    /// `'static`: ver `take_font`.
    #[cfg(feature = "texto")]
    fonts: HashMap<(u16, usize), Font<'static, 'static>>,
    /// Cadeia de fontes, em ordem de preferência. A primeira é a principal.
    ///
    /// Existe porque **uma fonte não cobre dez idiomas**: o `DejaVuSans.ttf` do
    /// aparelho não tem glifos de chinês, devanágari nem bengali. Em vez de
    /// trocar a fonte do app inteiro por idioma (o que mudaria também os títulos
    /// dos jogos, em latim), a cadeia é consultada **por string**: a primeira
    /// fonte que cobre todos os caracteres daquele texto desenha aquele texto.
    #[cfg(feature = "texto")]
    fontes: Vec<&'static str>,
    /// Memória de cobertura por (fonte, caractere).
    ///
    /// `TTF_GlyphIsProvided` é uma chamada em C por caractere por string por
    /// quadro. Guardar a resposta mantém o custo no primeiro quadro de cada
    /// texto novo — e o texto da interface muda muito mais por tradução do que
    /// por quadro.
    #[cfg(feature = "texto")]
    cobertura: HashMap<(usize, char), bool>,
    /// Já reclamamos de quais pares (fonte, tamanho) que não carregam?
    ///
    /// `take_font` é chamado por texto, a cada quadro. Sem esta marca, um
    /// caminho errado imprime o mesmo aviso dezenas de vezes por segundo e
    /// soterra o resto do log — no X35H foram 12 linhas iguais antes de qualquer
    /// outra informação. É um conjunto, e não um booleano, desde que a cadeia
    /// passou a ter mais de uma fonte: só a que falta precisa ser anunciada.
    #[cfg(feature = "texto")]
    fontes_reclamadas: std::collections::HashSet<(usize, u16)>,
    clip_stack: Vec<Option<Clip>>,
    rot: Rotation,
    /// Tamanho do espaço de projeto, em paisagem. Acompanha o painel: ver
    /// [`projecao`]. É daqui que `views::Moldura` tira as proporções.
    design: (i32, i32),
}

impl Painter {
    /// Constrói o painter com uma **cadeia** de fontes (a primeira é a
    /// principal).
    ///
    /// A lista vem de [`cadeia_de_fontes`], que resolve o que existe no sistema
    /// para o idioma escolhido. Uma cadeia de um elemento é o caso de sempre:
    /// fonte principal e mais nada.
    pub fn new(window: Window, font_paths: &[String]) -> Result<Self, String> {
        // Sem a feature `texto` a lista existe só para manter a mesma assinatura
        // nos dois builds; o `cfg` evita o aviso de variável não usada.
        #[cfg(not(feature = "texto"))]
        let _ = font_paths;

        let mut canvas = window
            .into_canvas()
            .present_vsync()
            .build()
            .map_err(|e| format!("canvas: {e}"))?;

        canvas.set_blend_mode(BlendMode::Blend);

        // Rotação: variável de ambiente, depois arquivo, depois dedução pelo
        // formato do output. Painel retrato com projeto paisagem só fecha
        // girando.
        let (ow, oh) = canvas
            .output_size()
            .unwrap_or((DESIGN_W as u32, DESIGN_H as u32));
        let (rot, fonte) = rotacao_configurada(oh > ow);
        crate::log::registrar!(
            "rotação: {rot:?} (fonte: {}) [output {ow}x{oh}]",
            fonte.descricao()
        );

        // O espaço lógico é o do painel, então a escala é 1,0 e nada encolhe.
        // O espaço de projeto acompanha o painel; quem posiciona é
        // `views::Moldura`, em proporção — ver `projecao`.
        let proj = projecao(rot, (ow, oh));
        let (lw, lh) = proj.logico;
        canvas
            .set_logical_size(lw, lh)
            .map_err(|e| format!("logical size: {e}"))?;

        // Qual backend o SDL abriu de fato — não qual foi pedido.
        //
        // `SDL_RENDER_DRIVER=<inválido>` **cai em silêncio** para outro driver,
        // então pedir `opengles2` não prova nada sobre o que rodou. No RK3326 a
        // diferença é entre o backend acelerado e o software, que é o plano B:
        // sem este registro, "GLES2 funciona" seria suposição.
        let info = canvas.info();
        crate::log::registrar!(
            "renderer: {} ({}{}; textura máx {}x{})",
            info.name,
            if info.flags & 0x0000_0002 != 0 {
                "acelerado"
            } else {
                "software"
            },
            if info.flags & 0x0000_0008 != 0 {
                ", vsync"
            } else {
                ""
            },
            info.max_texture_width,
            info.max_texture_height
        );

        #[cfg(any(feature = "texto", feature = "imagem"))]
        let creator = canvas.texture_creator();

        // `SDL2_image`: inicializa uma vez, como o TTF. Se a biblioteca não
        // decodificar PNG, as capas caem na arte gerada — não é erro fatal.
        #[cfg(feature = "imagem")]
        {
            use std::sync::Once;
            static IMAGEM: Once = Once::new();
            IMAGEM.call_once(|| {
                match sdl2::image::init(sdl2::image::InitFlag::PNG | sdl2::image::InitFlag::JPG) {
                    Ok(ctx) => std::mem::forget(ctx),
                    Err(e) => crate::log::registrar!(
                        "aviso: SDL2_image indisponível ({e}); as capas não serão desenhadas"
                    ),
                }
            });
        }

        #[cfg(feature = "texto")]
        {
            // `Sdl2TtfContext` **não pode ser inicializado duas vezes**: o
            // `SDL2_ttf` guarda estado global e a segunda chamada de
            // `ttf::init()` devolve `SDL2_TTF has already been initialized`.
            //
            // Isso passou a importar quando o launcher começou a reabrir a
            // janela ao voltar de um jogo: a primeira abertura inicializava o
            // TTF, e a segunda **perdia todo o texto** — a interface voltava
            // sem nenhum rótulo, e o único sinal era um aviso no log.
            //
            // Por isso o contexto é um singleton por thread (o desenho é todo
            // na thread principal). `thread_local` evita exigir `Send`/`Sync`
            // de um tipo que guarda ponteiro cru do SDL.
            thread_local! {
                static TTF: std::cell::RefCell<Option<&'static Sdl2TtfContext>> =
                    const { std::cell::RefCell::new(None) };
            }

            let ttf: Option<&'static Sdl2TtfContext> = TTF.with(|celula| {
                let mut guardado = celula.borrow_mut();
                if guardado.is_none() {
                    match sdl2::ttf::init() {
                        // Vazado de propósito: precisa viver mais que as
                        // fontes, e o programa termina antes disso importar.
                        Ok(contexto) => *guardado = Some(Box::leak(Box::new(contexto))),
                        Err(e) => {
                            crate::log::registrar!(
                                "aviso: TTF indisponível ({e}); o texto não será desenhado"
                            );
                            return None;
                        }
                    }
                }
                *guardado
            });

            // Os caminhos precisam ser `'static` para a `Font` ser `'static`.
            let fontes: Vec<&'static str> = font_paths
                .iter()
                .filter(|c| !c.is_empty())
                .map(|c| Box::leak(c.clone().into_boxed_str()) as &'static str)
                .collect();
            let fontes = if fontes.is_empty() {
                vec!["assets/fonts/DejaVuSans.ttf"]
            } else {
                fontes
            };
            crate::log::registrar!(
                "fontes: {} candidata(s) — {}",
                fontes.len(),
                fontes.join(", ")
            );

            Ok(Self {
                canvas,
                chamadas: 0,
                creator,
                ttf,
                fonts: HashMap::new(),
                fontes,
                cobertura: HashMap::new(),
                fontes_reclamadas: std::collections::HashSet::new(),
                #[cfg(feature = "imagem")]
                texturas: HashMap::new(),
                clip_stack: Vec::new(),
                rot,
                design: proj.design,
            })
        }

        #[cfg(not(feature = "texto"))]
        {
            crate::log::registrar!("aviso: compilado sem a feature `texto`; nenhum texto será desenhado");
            Ok(Self {
                canvas,
                chamadas: 0,
                #[cfg(feature = "imagem")]
                creator,
                #[cfg(feature = "imagem")]
                texturas: HashMap::new(),
                clip_stack: Vec::new(),
                rot,
                // Esquecido quando `design` entrou (layout adaptativo): o build
                // sem texto ficou sem compilar e ninguém viu, porque o caminho
                // exercitado era sempre o com texto.
                design: proj.design,
            })
        }
    }

    /// Carrega (ou reaproveita) a fonte `indice` no tamanho `size`.
    #[cfg(feature = "texto")]
    fn take_font(&mut self, size: u16, indice: usize) -> Option<Font<'static, 'static>> {
        let chave = (size, indice);
        if let Some(font) = self.fonts.remove(&chave) {
            return Some(font);
        }
        let ttf = self.ttf?;
        let caminho = *self.fontes.get(indice)?;
        match ttf.load_font(caminho, size) {
            Ok(font) => Some(font),
            Err(e) => {
                // Uma vez por par (fonte, tamanho): `take_font` é chamado a cada
                // texto, a cada quadro, e o aviso repetido soterra o log.
                if self.fontes_reclamadas.insert((indice, size)) {
                    crate::log::registrar!("aviso: fonte não carregada ({e}) em {caminho}");
                    crate::log::registrar!("  procurei em: {}", CANDIDATOS_FONTE.join(", "));
                    crate::log::registrar!("  passe --font <caminho> ou ponha o .ttf em assets/fonts/");
                }
                None
            }
        }
    }

    /// `true` se a fonte `indice` tem glifo para `c`.
    ///
    /// Sem a feature `texto` não há fonte: responde `true` para o layout não
    /// depender de cobertura, que ali não existe.
    #[cfg(feature = "texto")]
    fn cobre(&mut self, indice: usize, c: char) -> bool {
        if let Some(sabido) = self.cobertura.get(&(indice, c)) {
            return *sabido;
        }
        // Espaço e quebra de linha não precisam de glifo para o layout.
        let resposta = if c.is_whitespace() {
            true
        } else {
            match self.take_font(12, indice) {
                Some(font) => {
                    let tem = font.find_glyph(c).is_some();
                    // Devolve ao cache: sem isto, cada consulta recarregaria a
                    // fonte do disco e o quadro cairia de 60 para poucos fps.
                    self.fonts.insert((12, indice), font);
                    tem
                }
                None => false,
            }
        };
        self.cobertura.insert((indice, c), resposta);
        resposta
    }

    /// Índice da primeira fonte da cadeia que cobre **todos** os caracteres.
    ///
    /// Cair na principal quando nenhuma cobre é o comportamento certo: melhor um
    /// texto com glifos faltando na fonte que o resto do app usa do que trocar a
    /// fonte da string e mudar o peso visual do parágrafo inteiro.
    #[cfg(feature = "texto")]
    fn fonte_para(&mut self, texto: &str, size: u16) -> usize {
        let total = self.fontes.len();
        for indice in 0..total {
            if texto.chars().all(|c| self.cobre(indice, c)) {
                return indice;
            }
        }
        let indice = 0;
        // Um aviso por par (fonte, tamanho) já é suficiente para o operador
        // saber que aquele idioma não tem fonte no aparelho.
        if self.fontes_reclamadas.insert((indice, size)) {
            let amostra: String = texto.chars().take(24).collect();
            crate::log::registrar!(
                "aviso: nenhuma das {} fonte(s) cobre \"{amostra}\" — o texto sai \
                 com glifo faltando (instale a fonte do idioma; ver docs/idiomas.md)",
                total
            );
        }
        indice
    }

    // ── quadro ───────────────────────────────────────────────

    pub fn clear(&mut self, color: Color) {
        self.chamadas += 1;
        self.canvas.set_draw_color(color);
        self.canvas.clear();
    }

    pub fn present(&mut self) {
        self.canvas.present();
    }

    /// Quantas chamadas de backend foram feitas até agora.
    pub fn chamadas(&self) -> u64 {
        self.chamadas
    }

    /// A **mesma** régua de [`Self::chamadas`], com o nome que a camada de
    /// efeitos usa desde o Star Dust.
    ///
    /// Um contador próprio para os efeitos mediria a intenção: o que custa é a
    /// chamada ao backend, e um lote é uma. Manter um número só é a diferença
    /// entre "o efeito custa 25" e "custa 182" com o mesmo quadro — o defeito
    /// que o contador de dentro do módulo de efeitos tinha.
    pub fn desenhos(&self) -> u64 {
        self.chamadas
    }

    /// Rotação em uso agora.
    pub fn rotation(&self) -> Rotation {
        self.rot
    }

    /// A rotação que **de fato** se aplica a um valor declarado agora.
    ///
    /// A releitura do arquivo usa esta conta: numa imagem cujo toolkit já gira,
    /// o arquivo pode dizer 270 e a janela já estar paisagem — aplicar ali
    /// daria 180° fora ([`crate::display::rotacao_aplicavel`]).
    pub fn rotacao_aplicavel(&self, declarada: Rotation) -> Rotation {
        let (ow, oh) = self
            .canvas
            .output_size()
            .unwrap_or((DESIGN_W as u32, DESIGN_H as u32));
        crate::display::rotacao_aplicavel(declarada, oh > ow)
    }

    /// Troca a rotação com o launcher já aberto.
    ///
    /// Existe para conferir o sentido no aparelho sem recompilar: quem olha a
    /// tela sabe em um segundo se está certo, e os dois sentidos diferem 180°.
    pub fn set_rotation(&mut self, rot: Rotation) -> Result<(), String> {
        if rot == self.rot {
            return Ok(());
        }
        self.rot = rot;
        let out = self
            .canvas
            .output_size()
            .unwrap_or((DESIGN_W as u32, DESIGN_H as u32));
        let proj = projecao(rot, out);
        self.canvas
            .set_logical_size(proj.logico.0, proj.logico.1)
            .map_err(|e| format!("logical size: {e}"))?;
        self.design = proj.design;
        self.clip_stack.clear();
        Ok(())
    }

    /// Tamanho do espaço de projeto **em paisagem**.
    ///
    /// É o que o layout usa: num painel 640×480 dá `(640, 480)`; num 720×1280
    /// girado dá `(1280, 720)`. Nunca é o espaço lógico do SDL quando há giro —
    /// este é retrato, e o layout não raciocina em retrato.
    pub fn logical_size(&self) -> (u32, u32) {
        (self.design.0.max(1) as u32, self.design.1.max(1) as u32)
    }

    /// Tamanho real do painel, em pixels de dispositivo.
    ///
    /// Diferente de [`Self::logical_size`] quando há giro: o projeto é paisagem
    /// e o painel é retrato. Serve para registrar no log o painel que o SDL
    /// abriu de fato — que não é necessariamente o `--tamanho` pedido, porque
    /// `kmsdrm` ignora o pedido e usa o modo do conector.
    pub fn painel(&self) -> (u32, u32) {
        let (dw, dh) = self.logical_size();
        match self.rot {
            Rotation::None => (dw, dh),
            Rotation::Cw90 | Rotation::Ccw90 => (dh, dw),
        }
    }

    /// Grava o quadro atual em BMP.
    ///
    /// Serve para conferir o desenho numa máquina sem tela, com
    /// `SDL_VIDEODRIVER=dummy` — é a única forma de validar a UI aqui sem
    /// hardware. Não é usado no aparelho.
    pub fn save_frame(&self, path: &str) -> Result<(), String> {
        let (w, h) = self.canvas.output_size()?;
        // **`read_pixels` NÃO respeita o deslocamento do viewport.** O SDL
        // calcula o letterbox centrado (num painel 640x480 com projeto
        // 1280x720: `viewport y = 120` lógicos = 60 px de device, simétrico) e
        // a tela mostra assim, mas a leitura devolve o conteúdo a partir de
        // (0,0). O BMP fica com a faixa toda embaixo mesmo estando centrada.
        //
        // Isto já causou um diagnóstico errado: medi "0 px em cima, 120
        // embaixo" e concluí que o conteúdo estava pendurado no topo. O usuário
        // olhou a tela e disse que a faixa era em cima **e** embaixo — estava
        // certo, e a ferramenta é que mentia.
        //
        // Quem for comparar posição de faixa a partir de BMP precisa saber
        // disto. O percentual de preto continua válido; a **posição** não.
        if std::env::var("GIOCHI_DEBUG_FRAME").is_ok() {
            crate::log::registrar!(
                "frame: output {w}x{h}  logical_size {:?}  viewport {:?} (em unidades lógicas)  scale {:?}",
                self.canvas.logical_size(),
                self.canvas.viewport(),
                self.canvas.scale()
            );
        }
        let format = PixelFormatEnum::ABGR8888;
        let mut pixels = self.canvas.read_pixels(None, format)?;
        let pitch = w * format.byte_size_per_pixel() as u32;
        let surface = Surface::from_data(&mut pixels, w, h, pitch, format)?;
        surface.save_bmp(path)
    }

    /// Converte coordenada de janela (toque) para o espaço de projeto.
    ///
    /// O wrapper `Canvas::window_to_logical` **não existe** no `sdl2` 0.37, mas
    /// o `SDL_RenderWindowToLogical` do C existe e faz exatamente esta conta.
    /// Refazê-la aqui evita `unsafe` sobre o ponteiro cru do renderer, que é
    /// privado no crate. É a mesma matemática: escala uniforme
    /// (`min` dos dois eixos) e letterbox centrado.
    pub fn window_to_logical(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        let (out_w, out_h) = self.canvas.output_size().ok()?;
        let (lw, lh) = self.logical_size();
        if out_w == 0 || out_h == 0 {
            return None;
        }
        let scale = (out_w as f32 / lw as f32).min(out_h as f32 / lh as f32);
        let off_x = (out_w as f32 - lw as f32 * scale) / 2.0;
        let off_y = (out_h as f32 - lh as f32 * scale) / 2.0;
        let lx = ((x as f32 - off_x) / scale).round() as i32;
        let ly = ((y as f32 - off_y) / scale).round() as i32;
        // Com rotação, o espaço lógico é o do dispositivo: desfaz o giro para
        // que o toque volte a cair nas coordenadas de projeto usadas pelo layout.
        Some(self.unmap_point(lx, ly))
    }

    // ── recorte ──────────────────────────────────────────────

    pub fn push_clip(&mut self, clip: Clip) {
        let previous = self.clip_stack.last().copied().flatten();
        let merged = match previous {
            Some(p) => intersect(p, clip),
            None => Some(clip),
        };
        self.clip_stack.push(merged);
        self.apply_clip();
    }

    pub fn pop_clip(&mut self) {
        self.clip_stack.pop();
        self.apply_clip();
    }

    fn apply_clip(&mut self) {
        let clip = self
            .clip_stack
            .last()
            .copied()
            .flatten()
            .map(|c| {
                let (x, y, w, h) = self.map_rect(c.x, c.y, c.w, c.h);
                Clip { x, y, w, h }
            });
        match clip {
            Some(c) => {
                self.canvas
                    .set_clip_rect(Rect::new(c.x, c.y, c.w.max(0) as u32, c.h.max(0) as u32));
            }
            None => self.canvas.set_clip_rect(None),
        }
    }

    // ── retângulos ───────────────────────────────────────────

    /// Converte um retângulo do espaço de projeto para o do dispositivo.
    ///
    /// Gira 90° no sentido horário: `(x, y) → (ALT - y - h, x)` e os eixos
    /// trocam. Um retângulo continua retângulo, então canto arredondado, borda e
    /// gradiente não precisam de tratamento especial — basta entrar aqui.
    fn map_rect(&self, x: i32, y: i32, w: i32, h: i32) -> (i32, i32, i32, i32) {
        rotate_rect(self.rot, self.design, x, y, w, h)
    }

    fn map_point(&self, x: i32, y: i32) -> (i32, i32) {
        rotate_point(self.rot, self.design, x, y)
    }

    /// Inverso de `map_point`: do dispositivo para o projeto.
    fn unmap_point(&self, x: i32, y: i32) -> (i32, i32) {
        unrotate_point(self.rot, self.design, x, y)
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        let (x, y, w, h) = self.map_rect(x, y, w, h);
        self.fill_rect_dev(x, y, w, h, color);
    }

    /// Vários retângulos numa única chamada ao backend.
    ///
    /// O lote existe porque o custo deste aparelho é de **submissão**: as
    /// scanlines da camada de efeitos são ~160 retângulos de 1 px, e um por
    /// chamada custaria 160 submissões por quadro (medido no R35S: ~13 ms de
    /// folga dentro dos 16,67 ms do vsync). Em lote é **uma**.
    ///
    /// Cada retângulo é girado individualmente — um retângulo girado de 90°
    /// continua alinhado aos eixos, então o lote é válido em qualquer rotação.
    pub fn fill_rects(&mut self, rects: &[(i32, i32, i32, i32)], color: Color) {
        let mut lote: Vec<Rect> = Vec::with_capacity(rects.len());
        for &(x, y, w, h) in rects {
            if w <= 0 || h <= 0 {
                continue;
            }
            let (x, y, w, h) = self.map_rect(x, y, w, h);
            lote.push(Rect::new(x, y, w as u32, h as u32));
        }
        if lote.is_empty() {
            return;
        }
        self.chamadas += 1;
        self.canvas.set_draw_color(color);
        let _ = self.canvas.fill_rects(&lote);
    }

    /// Vários círculos numa única chamada: as varreduras de todos vão num lote.
    ///
    /// `fill_circle` já usa retângulos, mas **por círculo**. As brasas dos
    /// efeitos chegam a 130 por quadro, o que seriam 130 chamadas; aqui é uma.
    /// Os círculos precisam ter a mesma cor — quem tem alfa variável separa em
    /// faixas e chama uma vez por faixa, que é o que a camada faz.
    pub fn fill_circles(&mut self, circulos: &[(i32, i32, i32)], color: Color) {
        if circulos.is_empty() {
            return;
        }
        let mut lote: Vec<Rect> = Vec::with_capacity(circulos.len() * 8);
        for &(cx, cy, r) in circulos {
            if r <= 0 {
                continue;
            }
            let (cx, cy) = self.map_point(cx, cy);
            for dy in -r..=r {
                let meia = ((r * r - dy * dy) as f32).sqrt().round() as i32;
                if meia > 0 {
                    lote.push(Rect::new(cx - meia, cy + dy, (meia * 2) as u32, 1));
                }
            }
        }
        if lote.is_empty() {
            return;
        }
        self.chamadas += 1;
        self.canvas.set_draw_color(color);
        let _ = self.canvas.fill_rects(&lote);
    }

    /// Quadrilátero com **cor por canto**, em espaço de projeto.
    ///
    /// É a primitiva do carrossel 3D: o núcleo devolve quatro cantos já
    /// projetados (`core::carrossel3d`) e o desenho só os pinta. Sem ela, o
    /// carrossel teria de ser decomposto em retângulos alinhados aos eixos, e o
    /// trapézio do giro não existiria.
    ///
    /// Usa `SDL_RenderGeometry` (SDL 2.0.18+; o aparelho tem 2.30.12) — dois
    /// triângulos, um lote, uma chamada ao backend. O gradiente é interpolado
    /// por vértice, então custa o mesmo que a cor chapada.
    ///
    /// Os cantos vêm no sentido horário (TL, TR, BR, BL) e **cada um** passa
    /// pela rotação da tela: a primitiva mapeia uma vez, como todas as outras.
    pub fn quad(&mut self, cantos: [(f32, f32); 4], cores: [Color; 4]) {
        let c: Vec<(f32, f32)> = cantos
            .iter()
            .map(|(x, y)| self.map_point_f(*x, *y))
            .collect();
        let vertices: Vec<Vertex> = c
            .iter()
            .zip(cores.iter())
            .map(|((x, y), cor)| Vertex {
                position: FPoint::new(*x, *y),
                color: *cor,
                tex_coord: FPoint::new(0.0, 0.0),
            })
            .collect();
        self.chamadas += 1;
        let _ = self
            .canvas
            .render_geometry(&vertices, None, VertexIndices::U16(&[0, 1, 2, 0, 2, 3]));
    }

    /// Quadrilátero com a **capa do pacote** como textura, em espaço de projeto.
    ///
    /// É o par texturizado de [`Self::quad`] para o carrossel 3D: os cantos vão
    /// em TL, TR, BR, BL e os tex_coords percorrem `0..1` na mesma ordem, então
    /// a imagem acompanha o trapézio da perspectiva. Devolve `false` quando não
    /// há imagem (feature `imagem` desligada, arquivo ausente ou PNG inválido) —
    /// quem chama cai na arte gerada.
    pub fn quad_imagem(
        &mut self,
        cantos: [(f32, f32); 4],
        caminho: &str,
        cor: Color,
    ) -> bool {
        #[cfg(feature = "imagem")]
        {
            if !self.texturas.contains_key(caminho) {
                self.carregar_textura(caminho);
            }
            if !matches!(self.texturas.get(caminho), Some(Some(_))) {
                return false;
            }
            let c: Vec<(f32, f32)> = cantos
                .iter()
                .map(|(x, y)| self.map_point_f(*x, *y))
                .collect();
            let uv = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
            let vertices: Vec<Vertex> = c
                .iter()
                .zip(uv.iter())
                .map(|((x, y), (u, v))| Vertex {
                    position: FPoint::new(*x, *y),
                    color: cor,
                    tex_coord: FPoint::new(*u, *v),
                })
                .collect();
            self.chamadas += 1;
            let textura = self
                .texturas
                .get(caminho)
                .and_then(|t| t.as_ref())
                .expect("a existência foi conferida acima");
            let r = self.canvas.render_geometry(
                &vertices,
                Some(textura),
                VertexIndices::U16(&[0, 1, 2, 0, 2, 3]),
            );
            let _ = r;
            true
        }
        #[cfg(not(feature = "imagem"))]
        {
            let _ = (cantos, caminho, cor);
            false
        }
    }

    /// Desenha a imagem em `caminho` dentro do retângulo de projeto.
    ///
    /// Devolve `true` quando a textura foi desenhada; `false` quando a imagem
    /// não carrega (o chamador escolhe a arte gerada). A rotação usa a mesma
    /// regra do texto: o destino fica no tamanho original, girado em torno do
    /// centro do retângulo girado — passar o retângulo já rotacionado para
    /// `copy_ex` comprimiria a imagem antes de girá-la.
    pub fn imagem(&mut self, caminho: &str, x: i32, y: i32, w: i32, h: i32) -> bool {
        #[cfg(feature = "imagem")]
        {
            if w <= 0 || h <= 0 {
                return false;
            }
            if !self.texturas.contains_key(caminho) {
                self.carregar_textura(caminho);
            }
            let Some(Some(textura)) = self.texturas.get(caminho) else {
                return false;
            };
            let girado = rotate_rect(self.rot, self.design, x, y, w, h);
            let (destino, angulo) = match self.rot {
                Rotation::None => (
                    Rect::new(girado.0, girado.1, girado.2 as u32, girado.3 as u32),
                    0.0,
                ),
                Rotation::Cw90 | Rotation::Ccw90 => {
                    let (cx, cy) = (girado.0 + girado.2 / 2, girado.1 + girado.3 / 2);
                    let angulo = if self.rot == Rotation::Cw90 { 90.0 } else { 270.0 };
                    (
                        Rect::new(cx - w / 2, cy - h / 2, w as u32, h as u32),
                        angulo,
                    )
                }
            };
            self.chamadas += 1;
            let r = if angulo == 0.0 {
                self.canvas.copy(textura, None, Some(destino))
            } else {
                self.canvas
                    .copy_ex(textura, None, Some(destino), angulo, None, false, false)
            };
            let _ = r;
            true
        }
        #[cfg(not(feature = "imagem"))]
        {
            let _ = (caminho, x, y, w, h);
            false
        }
    }

    /// Carrega e guarda a textura de `caminho`, ou guarda a falha uma vez.
    ///
    /// O `None` no cache evita repetir `IMG_LoadTexture` (e o aviso no log) a
    /// cada quadro de um pacote com capa corrompida.
    #[cfg(feature = "imagem")]
    fn carregar_textura(&mut self, caminho: &str) {
        let textura = match self.creator.load_texture(caminho) {
            Ok(mut textura) => {
                textura.set_blend_mode(BlendMode::Blend);
                Some(textura)
            }
            Err(e) => {
                crate::log::registrar!("aviso: capa não carregada ({e}) em {caminho}");
                None
            }
        };
        self.texturas.insert(caminho.to_string(), textura);
    }

    /// O mesmo mapeamento de `map_point`, em `f32`.
    ///
    /// A versão inteira arredonda e serve ao desenho alinhado ao pixel; o
    /// quadrilátero vem da projeção em ponto flutuante e arredondar cada canto
    /// antes do `render_geometry` faria a borda do trapézio tremer quando a
    /// câmera se move.
    fn map_point_f(&self, x: f32, y: f32) -> (f32, f32) {
        match self.rot {
            Rotation::None => (x, y),
            Rotation::Cw90 => (self.design.1 as f32 - y, x),
            Rotation::Ccw90 => (y, self.design.0 as f32 - x),
        }
    }

    /// Linha em espaço de projeto.
    ///
    /// Os ícones já desenham linha solta; a versão pública em espaço de projeto
    /// não existia. A camada de efeitos precisa dela para o rastro de comando,
    /// e expor aqui evita que os efeitos repitam a matemática de rotação.
    pub fn line(&mut self, a: (i32, i32), b: (i32, i32), color: Color) {
        let a = self.map_point(a.0, a.1);
        let b = self.map_point(b.0, b.1);
        self.chamadas += 1;
        self.canvas.set_draw_color(color);
        let _ = self.canvas.draw_line(a, b);
    }

    /// Retângulo com cantos arredondados, por varredura de linhas.
    pub fn fill_round_rect(&mut self, x: i32, y: i32, w: i32, h: i32, radius: i32, color: Color) {
        let (x, y, w, h) = self.map_rect(x, y, w, h);
        self.fill_round_rect_dev(x, y, w, h, radius, color);
    }

    pub fn stroke_round_rect(&mut self, x: i32, y: i32, w: i32, h: i32, radius: i32, color: Color) {
        let (x, y, w, h) = self.map_rect(x, y, w, h);
        self.stroke_round_rect_dev(x, y, w, h, radius, color);
    }

    // ── primitivas em espaço de dispositivo ──────────────────
    //
    // Tudo abaixo recebe coordenadas já transformadas. Existem para que as
    // funções públicas façam o mapeamento uma única vez: sem essa separação,
    // `stroke_round_rect` chamaria `fill_rect` e as coordenadas seriam giradas
    // duas vezes.

    fn fill_rect_dev(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.chamadas += 1;
        self.canvas.set_draw_color(color);
        let _ = self
            .canvas
            .fill_rect(Rect::new(x, y, w as u32, h as u32));
    }

    fn stroke_rect_dev(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.chamadas += 1;
        self.canvas.set_draw_color(color);
        let _ = self
            .canvas
            .draw_rect(Rect::new(x, y, w as u32, h as u32));
    }

    fn fill_round_rect_dev(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        radius: i32,
        color: Color,
    ) {
        if w <= 0 || h <= 0 {
            return;
        }
        let r = radius.min(w / 2).min(h / 2).max(0);
        if r == 0 {
            self.fill_rect_dev(x, y, w, h, color);
            return;
        }

        let mut spans: Vec<Rect> = Vec::with_capacity(h as usize);
        for row in 0..h {
            let inset = if row < r {
                corner_inset(row, r)
            } else if row >= h - r {
                corner_inset(h - 1 - row, r)
            } else {
                0
            };
            let width = w - inset * 2;
            if width > 0 {
                spans.push(Rect::new(x + inset, y + row, width as u32, 1));
            }
        }

        self.canvas.set_draw_color(color);
        self.chamadas += 1;
        let _ = self.canvas.fill_rects(&spans);
    }

    fn stroke_round_rect_dev(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        radius: i32,
        color: Color,
    ) {
        if w <= 0 || h <= 0 {
            return;
        }
        let r = radius.min(w / 2).min(h / 2).max(0);
        if r == 0 {
            self.stroke_rect_dev(x, y, w, h, color);
            return;
        }
        // Retas centrais.
        self.fill_rect_dev(x + r, y, w - 2 * r, 1, color);
        self.fill_rect_dev(x + r, y + h - 1, w - 2 * r, 1, color);
        self.fill_rect_dev(x, y + r, 1, h - 2 * r, color);
        self.fill_rect_dev(x + w - 1, y + r, 1, h - 2 * r, color);
        // Cantos.
        self.arc_corner_dev(x + r, y + r, r, 180.0, 270.0, color);
        self.arc_corner_dev(x + w - r, y + r, r, 270.0, 360.0, color);
        self.arc_corner_dev(x + w - r, y + h - r, r, 0.0, 90.0, color);
        self.arc_corner_dev(x + r, y + h - r, r, 90.0, 180.0, color);
    }

    #[allow(clippy::too_many_arguments)]
    fn arc_corner_dev(&mut self, cx: i32, cy: i32, r: i32, from: f32, to: f32, color: Color) {
        let steps = (r as f32 * 1.6).max(6.0) as i32;
        self.canvas.set_draw_color(color);
        let mut previous: Option<(i32, i32)> = None;
        for i in 0..=steps {
            let t = from + (to - from) * (i as f32 / steps as f32);
            let rad = t.to_radians();
            let point = (
                cx + (rad.cos() * r as f32).round() as i32,
                cy + (rad.sin() * r as f32).round() as i32,
            );
            if let Some(prev) = previous {
                self.chamadas += 1;
                let _ = self.canvas.draw_line(prev, point);
            }
            previous = Some(point);
        }
    }

    /// Gradiente vertical dentro de um retângulo arredondado.
    ///
    /// Faixas de 4 px. O inset do canto é calculado pela borda mais restritiva
    /// da faixa, o que evita degrau visível.
    ///
    /// Sob rotação, cada faixa é um retângulo e é girada junto: o gradiente
    /// acompanha a imagem sem precisar de eixo alternativo.
    #[allow(clippy::too_many_arguments)]
    pub fn vgradient_round_rect(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        radius: i32,
        top: Color,
        bottom: Color,
    ) {
        if w <= 0 || h <= 0 {
            return;
        }
        const BAND: i32 = 4;
        let r = radius.min(w / 2).min(h / 2).max(0);
        let mut row = 0;
        while row < h {
            let band_h = BAND.min(h - row);
            let inset_top = inset_at(row, r, h);
            let inset_bottom = inset_at(row + band_h - 1, r, h);
            let inset = inset_top.max(inset_bottom);
            let t = row as f32 / (h.max(2) - 1) as f32;
            let color = theme::mix(top, bottom, t);
            let width = w - inset * 2;
            if width > 0 {
                self.fill_rect(x + inset, y + row, width, band_h, color);
            }
            row += BAND;
        }
    }

    // ── linhas e círculos ────────────────────────────────────

    fn stroke_circle_dev(&mut self, cx: i32, cy: i32, r: i32, color: Color) {
        if r <= 0 {
            return;
        }
        self.canvas.set_draw_color(color);
        let steps = (r as f32 * 6.0).max(12.0) as i32;
        let mut previous: Option<(i32, i32)> = None;
        for i in 0..=steps {
            let t = std::f32::consts::TAU * (i as f32 / steps as f32);
            let point = (
                cx + (t.cos() * r as f32).round() as i32,
                cy + (t.sin() * r as f32).round() as i32,
            );
            if let Some(prev) = previous {
                self.chamadas += 1;
                let _ = self.canvas.draw_line(prev, point);
            }
            previous = Some(point);
        }
    }

    pub fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, color: Color) {
        if r <= 0 {
            return;
        }
        let (cx, cy) = self.map_point(cx, cy);
        let mut spans: Vec<Rect> = Vec::with_capacity((r * 2) as usize);
        for dy in -r..=r {
            let half = ((r * r - dy * dy) as f32).sqrt().round() as i32;
            if half > 0 {
                spans.push(Rect::new(cx - half, cy + dy, (half * 2) as u32, 1));
            }
        }
        self.canvas.set_draw_color(color);
        self.chamadas += 1;
        let _ = self.canvas.fill_rects(&spans);
    }

    // ── ícones ───────────────────────────────────────────────

    /// Desenha um ícone centrado em (cx, cy) com o tamanho dado em unidades de
    /// projeto. `size` é a aresta da caixa 24×24 escalada.
    ///
    /// O mapeamento do ícone já aplica a rotação no *ponto*, então o
    /// preenchimento por varredura roda no espaço do dispositivo. Isso funciona
    /// para polígono em qualquer ângulo, ao contrário de girar só o retângulo
    /// envolvente.
    pub fn icon(&mut self, name: &str, cx: i32, cy: i32, size: i32, color: Color) {
        let Some(icon) = icons::get(name) else {
            return;
        };
        let scale = size as f32 / 24.0;
        let rot = self.rot;
        let design = self.design;
        let map = move |x: f32, y: f32| -> (i32, i32) {
            let px = cx - size / 2 + (x * scale).round() as i32;
            let py = cy - size / 2 + (y * scale).round() as i32;
            rotate_point(rot, design, px, py)
        };

        for prim in icon.prims {
            match prim {
                Prim::Line(x1, y1, x2, y2) => {
                    let a = map(*x1, *y1);
                    let b = map(*x2, *y2);
                    self.canvas.set_draw_color(color);
                    self.chamadas += 1;
                    let _ = self.canvas.draw_line(a, b);
                }
                Prim::Poly(points, filled) => {
                    if points.len() < 2 {
                        continue;
                    }
                    if *filled {
                        self.fill_polygon(points, &map, color);
                    } else {
                        self.canvas.set_draw_color(color);
                        for pair in points.windows(2) {
                            let a = map(pair[0].0, pair[0].1);
                            let b = map(pair[1].0, pair[1].1);
                            self.chamadas += 1;
                    let _ = self.canvas.draw_line(a, b);
                        }
                    }
                }
                Prim::Circle(x, y, r) => {
                    let center = map(*x, *y);
                    let radius = (r * scale).round().max(1.0) as i32;
                    self.stroke_circle_dev(center.0, center.1, radius, color);
                }
                Prim::Rect(x, y, w, h) => {
                    let a = map(*x, *y);
                    let b = map(x + w, y + h);
                    let (rx, ry) = (a.0.min(b.0), a.1.min(b.1));
                    self.stroke_rect_dev(rx, ry, (b.0 - a.0).abs(), (b.1 - a.1).abs(), color);
                }
            }
        }
    }

    fn fill_polygon(
        &mut self,
        points: &[(f32, f32)],
        map: &impl Fn(f32, f32) -> (i32, i32),
        color: Color,
    ) {
        let mapped: Vec<(i32, i32)> = points.iter().map(|(x, y)| map(*x, *y)).collect();
        let min_y = mapped.iter().map(|p| p.1).min().unwrap_or(0);
        let max_y = mapped.iter().map(|p| p.1).max().unwrap_or(0);

        let mut spans: Vec<Rect> = Vec::new();
        for y in min_y..=max_y {
            let mut crossings: Vec<i32> = Vec::new();
            for i in 0..mapped.len() {
                let (x1, y1) = mapped[i];
                let (x2, y2) = mapped[(i + 1) % mapped.len()];
                if (y1 <= y && y2 > y) || (y2 <= y && y1 > y) {
                    let t = (y - y1) as f32 / (y2 - y1) as f32;
                    crossings.push((x1 as f32 + t * (x2 - x1) as f32).round() as i32);
                }
            }
            crossings.sort_unstable();
            for pair in crossings.chunks(2) {
                if pair.len() == 2 && pair[1] > pair[0] {
                    spans.push(Rect::new(pair[0], y, (pair[1] - pair[0]) as u32, 1));
                }
            }
        }
        if !spans.is_empty() {
            self.canvas.set_draw_color(color);
            self.chamadas += 1;
        let _ = self.canvas.fill_rects(&spans);
        }
    }

    // ── texto ────────────────────────────────────────────────

    #[cfg(feature = "texto")]
    pub fn text_size(&mut self, text: &str, size: u16) -> (i32, i32) {
        let indice = self.fonte_para(text, size);
        let Some(font) = self.take_font(size, indice) else {
            return (0, 0);
        };
        let measured = font.size_of(text).unwrap_or((0, 0));
        self.fonts.insert((size, indice), font);
        (measured.0 as i32, measured.1 as i32)
    }

    /// Sem TTF, o layout precisa de uma noção de altura para centralizar.
    /// Aproximar por `size` mantém as faixas de texto no lugar em vez de
    /// colapsar tudo na mesma linha.
    #[cfg(not(feature = "texto"))]
    pub fn text_size(&mut self, _text: &str, size: u16) -> (i32, i32) {
        (0, size as i32)
    }

    /// Desenha texto e devolve a largura usada.
    #[cfg(feature = "texto")]
    pub fn text(&mut self, x: i32, y: i32, text: &str, size: u16, color: Color, align: Align) -> i32 {
        if text.is_empty() {
            return 0;
        }
        let indice = self.fonte_para(text, size);
        let Some(font) = self.take_font(size, indice) else {
            return 0;
        };

        let rendered = font.render(text).blended(color);
        let mut width = 0;

        if let Ok(surface) = rendered {
            width = surface.width() as i32;
            let destino = match align {
                Align::Left => x,
                Align::Center => x - width / 2,
                Align::Right => x - width,
            };
            // Texto é **desenho**: precisa girar como todo o resto.
            //
            // Já esteve fora da rotação — `copy` num retângulo de espaço de
            // projeto enquanto `fill_rect`/`stroke` passavam por `rotate_rect`.
            // Num painel retrato o resultado era o pior tipo de bug: interface
            // deitada certa e texto a 90° dela. Medido no X55 e relatado por
            // quem estava olhando a tela.
            //
            // ## Por que o retângulo de destino NÃO é o girado
            //
            // `SDL_RenderCopyEx` **escala a textura para caber no destino e só
            // depois gira**. Passar aqui o retângulo de medidas trocadas (o que
            // `rotate_rect` devolve para 90°) comprime o texto antes de girá-lo:
            // ele sai deformado, e ainda "parece" um texto girado.
            //
            // O que denunciou foi contar pixels claros — **611 no aparelho
            // contra 1275 no PC**, com a mesma caixa e o mesmo aspecto.
            // Percentual de acerto não vê isso; olhar de longe também não.
            //
            // A saída é deixar o destino no tamanho **original** e ancorá-lo no
            // **centro do retângulo girado**. Sem mudança de tamanho não há
            // escala, e girar em torno do centro mantém o centro — então o
            // resultado cai exatamente onde `rotate_rect` mandou.
            let altura_txt = surface.height() as i32;
            let girado = rotate_rect(self.rot, self.design, destino, y, width, altura_txt);
            let (cx, cy) = (girado.0 + girado.2 / 2, girado.1 + girado.3 / 2);
            let dst = match self.rot {
                Rotation::None => Rect::new(destino, y, width as u32, altura_txt as u32),
                _ => Rect::new(
                    cx - width / 2,
                    cy - altura_txt / 2,
                    width.max(0) as u32,
                    altura_txt.max(0) as u32,
                ),
            };
            if let Ok(texture) = self.creator.create_texture_from_surface(&surface) {
                match self.rot {
                    Rotation::None => {
                        self.chamadas += 1;
                        let _ = self.canvas.copy(&texture, None, Some(dst));
                    }
                    Rotation::Cw90 => {
                        self.chamadas += 1;
                        let _ = self.canvas.copy_ex(&texture, None, Some(dst), 90.0, None, false, false);
                    }
                    Rotation::Ccw90 => {
                        self.chamadas += 1;
                        let _ = self.canvas.copy_ex(&texture, None, Some(dst), 270.0, None, false, false);
                    }
                }
                // `unsafe_textures` tira o `Drop` da `Texture`: ela só morre
                // quando o canvas morre. Esta textura é de UM texto, de UM
                // quadro — sem destruir aqui fica uma SDL_Texture viva por
                // texto por quadro. Medido no X55 em 27/12/2026 com o tema
                // `star-dust` (30 fps contínuos): ~2,7 mappings por quadro,
                // 65530 até estourar `max_map_count` em ~150 s e o processo
                // morrer de SIGSEGV. O `Painter` (dono do `creator`) está
                // vivo aqui, que é a condição do `destroy`.
                //
                // SAFETY: o `TextureCreator`/`Canvas` de `self` vive mais que
                // esta textura local.
                unsafe { texture.destroy() };
            }
        }

        self.fonts.insert((size, indice), font);
        width
    }

    #[cfg(not(feature = "texto"))]
    pub fn text(
        &mut self,
        _x: i32,
        _y: i32,
        _text: &str,
        _size: u16,
        _color: Color,
        _align: Align,
    ) -> i32 {
        0
    }

    pub fn text_left(&mut self, x: i32, y: i32, text: &str, size: u16, color: Color) -> i32 {
        self.text(x, y, text, size, color, Align::Left)
    }

    pub fn text_center(&mut self, cx: i32, y: i32, text: &str, size: u16, color: Color) -> i32 {
        self.text(cx, y, text, size, color, Align::Center)
    }

    pub fn text_right(&mut self, rx: i32, y: i32, text: &str, size: u16, color: Color) -> i32 {
        self.text(rx, y, text, size, color, Align::Right)
    }
}

/// Inset horizontal do canto arredondado na linha `row`.
fn corner_inset(row: i32, r: i32) -> i32 {
    let dy = (r - 1 - row) as f32;
    let rr = r as f32;
    (rr - (rr * rr - dy * dy).max(0.0).sqrt()).round() as i32
}

/// Inset considerando topo e base do retângulo.
fn inset_at(row: i32, r: i32, h: i32) -> i32 {
    if r == 0 {
        return 0;
    }
    if row < r {
        corner_inset(row, r)
    } else if row >= h - r {
        corner_inset(h - 1 - row, r)
    } else {
        0
    }
}

fn intersect(a: Clip, b: Clip) -> Option<Clip> {
    let x = a.x.max(b.x);
    let y = a.y.max(b.y);
    let right = (a.x + a.w).min(b.x + b.w);
    let bottom = (a.y + a.h).min(b.y + b.h);
    if right <= x || bottom <= y {
        return None;
    }
    Some(Clip {
        x,
        y,
        w: right - x,
        h: bottom - y,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODOS: [Rotation; 3] = [Rotation::None, Rotation::Cw90, Rotation::Ccw90];
    /// Projeto de referência (16:9) usado nos testes de matemática pura.
    const REF: (i32, i32) = (DESIGN_W, DESIGN_H);

    #[test]
    fn le_os_valores_de_configuracao() {
        assert_eq!(rotacao_de_valor("0"), Some(Rotation::None));
        assert_eq!(rotacao_de_valor("90"), Some(Rotation::Cw90));
        assert_eq!(rotacao_de_valor("270"), Some(Rotation::Ccw90));
        assert_eq!(rotacao_de_valor("270\n"), Some(Rotation::Ccw90), "aceita newline");
        assert_eq!(rotacao_de_valor(" ccw "), Some(Rotation::Ccw90));
        assert_eq!(rotacao_de_valor(""), None);
        assert_eq!(rotacao_de_valor("lixo"), None);
        assert_eq!(rotacao_de_valor("180"), None, "180 não é suportado");
    }

    #[test]
    fn ida_e_volta_devolve_o_ponto() {
        for rot in TODOS {
            for (x, y) in [(0, 0), (1279, 0), (0, 719), (1279, 719), (640, 360)] {
                let (dx, dy) = rotate_point(rot, REF, x, y);
                assert_eq!(
                    unrotate_point(rot, REF, dx, dy),
                    (x, y),
                    "{rot:?} perdeu ({x},{y})"
                );
            }
        }
    }

    #[test]
    fn fbcon_3_põe_a_origem_no_canto_inferior_esquerdo() {
        // Este teste amarra o app ao **console do boot**, que é a única
        // testemunha do sentido certo: o kernel já gira a tela, o usuário vê o
        // texto do console em pé, e um app que gire ao contrário aparece de
        // cabeça para baixo.
        //
        // Medido na X55 em 03/12/2026 (`fbcon=rotate:3`), lendo o framebuffer
        // cru enquanto o console mostrava uma linha de texto na primeira linha
        // lógica:
        //
        //   texto do console no `fb0`: x 2..11 · y 1145..1279
        //
        // Ou seja: a origem lógica cai no **canto inferior-esquerdo** do painel
        // retrato, e a linha do topo corre para **cima** pela borda esquerda.
        // `FB_ROTATE_CCW` é o valor 3 do kernel (`include/uapi/linux/fb.h`), e
        // é isso que `rotacao_do_valor_fbcon` traduz para `Ccw90`.
        //
        // O launcher faz o mesmo com o espaço de projeto: `(0,0)` cai em
        // `(0, DESIGN_W-1)`, que é o mesmo canto. Se alguém inverter o sentido
        // (trocar `Cw90` por `Ccw90` no mapeamento), este teste reprova — e o
        // sintoma no aparelho seria a interface de cabeça para baixo, que é
        // difícil de distinguir de "rotação errada" a olho nu.
        let (x, y, w, h) = rotate_rect(Rotation::Ccw90, REF, 0, 0, 1, 1);
        assert_eq!((x, y), (0, DESIGN_W - 1), "origem do projeto: canto inferior esquerdo");

        // E a linha do topo do projeto (y=0) tem de correr pela **borda
        // esquerda**, de baixo para cima — a mesma direção do texto do console.
        let (x0, y0, _, _) = rotate_rect(Rotation::Ccw90, REF, 0, 0, 1, 1);
        let (x1, y1, _, _) = rotate_rect(Rotation::Ccw90, REF, DESIGN_W - 1, 0, 1, 1);
        assert_eq!((x0, x1), (0, 0), "a linha do topo fica na coluna 0");
        assert_eq!(y0, DESIGN_W - 1, "começa no fim do eixo y");
        assert_eq!(y1, 0, "termina no começo do eixo y");
        let _ = (w, h);

        // O canto oposto (fim do projeto) vai para o topo-esquerdo: se os dois
        // cantos fossem para o mesmo lado, o painel teria tarja.
        let (xf, yf, _, _) = rotate_rect(Rotation::Ccw90, REF, DESIGN_W - 1, DESIGN_H - 1, 1, 1);
        assert_eq!((xf, yf), (DESIGN_H - 1, 0), "fim do projeto: canto superior esquerdo");
    }

    #[test]
    fn rotacao_cobre_o_painel_inteiro() {
        // Os quatro cantos do projeto precisam cair nos quatro cantos do painel
        // retrato: se algum sair fora, aparece tarja preta.
        for rot in [Rotation::Cw90, Rotation::Ccw90] {
            let mut xs = Vec::new();
            let mut ys = Vec::new();
            for (x, y) in [(0, 0), (DESIGN_W, 0), (0, DESIGN_H), (DESIGN_W, DESIGN_H)] {
                let (dx, dy) = rotate_point(rot, REF, x, y);
                xs.push(dx);
                ys.push(dy);
            }
            xs.sort_unstable();
            ys.sort_unstable();
            assert_eq!((xs[0], xs[3]), (0, DESIGN_H), "{rot:?} eixo X");
            assert_eq!((ys[0], ys[3]), (0, DESIGN_W), "{rot:?} eixo Y");
        }
    }

    #[test]
    fn um_sentido_e_o_outro_mais_180_graus() {
        // Esta é a relação que explica o sintoma: girar para o lado errado não
        // "quase" acerta — entrega a imagem de cabeça para baixo, exatamente
        // 180°. Um giro de 180° no painel é (dx,dy) → (ALT-dx, LARG-dy).
        for (x, y) in [(0, 0), (100, 0), (0, 50), (1279, 719), (640, 360)] {
            let (cwx, cwy) = rotate_point(Rotation::Cw90, REF, x, y);
            let (ccwx, ccwy) = rotate_point(Rotation::Ccw90, REF, x, y);
            let de_cabeca_para_baixo = (DESIGN_H - ccwx, DESIGN_W - ccwy);
            assert_eq!(
                (cwx, cwy),
                de_cabeca_para_baixo,
                "({x},{y}): horário deve ser o anti-horário virado 180°"
            );
        }
    }

    #[test]
    fn retangulo_gira_trocando_largura_e_altura() {
        // Barra do topo: 1280x56 em (0,0). Anti-horário põe o topo à esquerda.
        let (x, y, w, h) = rotate_rect(Rotation::Ccw90, REF, 0, 0, DESIGN_W, 56);
        assert_eq!((w, h), (56, DESIGN_W));
        assert_eq!(x, 0, "topo vai para a borda esquerda");
        assert_eq!(y, 0);

        // Rodapé: 1280x54 no fim do eixo Y.
        let (x, _, w, h) = rotate_rect(Rotation::Ccw90, REF, 0, DESIGN_H - 54, DESIGN_W, 54);
        assert_eq!((w, h), (54, DESIGN_W));
        assert_eq!(x, DESIGN_H - 54, "rodapé vai para a borda direita");
    }

    #[test]
    fn retangulo_fica_dentro_do_painel() {
        for rot in [Rotation::Cw90, Rotation::Ccw90] {
            let (x, y, w, h) = rotate_rect(rot, REF, 0, 0, DESIGN_W, DESIGN_H);
            assert_eq!((x, y), (0, 0), "{rot:?} origem");
            assert_eq!((w, h), (DESIGN_H, DESIGN_W), "{rot:?} tamanho");
        }
    }

    #[test]
    fn canto_do_retangulo_bate_com_o_ponto_girado() {
        // O canto superior-esquerdo do retângulo girado tem de coincidir com o
        // giro do canto superior-esquerdo do original — senão clip e desenho
        // divergem sob rotação.
        for rot in [Rotation::Cw90, Rotation::Ccw90] {
            let (x, y, w, h) = (10, 20, 100, 40);
            let (rx, ry, rw, rh) = rotate_rect(rot, REF, x, y, w, h);
            let (px, py) = rotate_point(rot, REF, x, y);
            // Sob rotação o "canto" que vira origem depende do sentido.
            let origem_esperada = match rot {
                Rotation::Cw90 => (rx + rw, ry),
                Rotation::Ccw90 => (rx, ry + rh),
                Rotation::None => (rx, ry),
            };
            assert_eq!(
                (px, py),
                origem_esperada,
                "{rot:?}: ponto girado não casa com o retângulo girado"
            );
        }
    }

    #[test]
    fn projecao_acompanha_o_painel_e_nao_encolhe() {
        // O bug real: projeto fixo 1280x720 num painel 640x480 dá escala 0,5 e
        // F_TINY (9 px) vira 4,5 px. Com projeto = painel, escala é 1,0.
        let p = projecao(Rotation::None, (640, 480));
        assert_eq!(p.design, (640, 480), "projeto deve ser o painel");
        assert_eq!(p.logico, (640, 480), "lógico = output ⇒ escala 1,0");
        let escala = p.logico.0 as f32 / p.design.0 as f32;
        assert_eq!(escala, 1.0);
    }

    #[test]
    fn projecao_com_giro_troca_as_medidas() {
        // Painel retrato 720x1280: projeto em paisagem 1280x720, lógico igual
        // ao output (o SDL recebe o espaço do dispositivo).
        let p = projecao(Rotation::Ccw90, (720, 1280));
        assert_eq!(p.design, (1280, 720));
        assert_eq!(p.logico, (720, 1280));
    }

    #[test]
    fn projecao_de_16_9_nao_muda_nada() {
        // Contraprova: num painel que já é 1280x720 o projeto é o mesmo de
        // antes, então o layout não pode regredir.
        let p = projecao(Rotation::None, (1280, 720));
        assert_eq!(p.design, (1280, 720));
        assert_eq!(p.logico, (1280, 720));
    }

    /// A cadeia nunca é vazia, começa pela principal e não repete caminho.
    ///
    /// Ela é **maior** que as fontes do idioma escolhido de propósito: a lista
    /// de idiomas desenha os dez nomes nativos, com quatro escritas diferentes.
    ///
    /// Começar pela principal é o que mantém o desenho latino idêntico: a fonte
    /// do idioma só entra quando a principal **não** cobre aquele texto.
    #[test]
    fn cadeia_de_fontes_comeca_pela_principal() {
        use giochi_launcher_core::idioma::Idioma;

        let principal = "/nao/existe/DejaVuSans.ttf";
        for idioma in Idioma::TODOS {
            let cadeia = cadeia_de_fontes(idioma, principal);
            assert_eq!(cadeia[0], principal, "{} perdeu a principal", idioma.nome());
            let mut vistos = cadeia.clone();
            vistos.sort();
            vistos.dedup();
            assert_eq!(vistos.len(), cadeia.len(), "{} repetiu fonte", idioma.nome());
        }
    }

    /// Cada arquivo que a cadeia aponta **existe** — é o contrato de
    /// `cadeia_de_fontes`, que só acrescenta o que encontrou no disco.
    ///
    /// Se a lista trouxesse um caminho inexistente, `take_font` falharia em
    /// silêncio para aquela entrada e o idioma voltaria a sair com glifo
    /// faltando, agora com uma fonte "configurada" no log.
    #[test]
    fn cadeia_so_aponta_arquivo_que_existe() {
        use giochi_launcher_core::idioma::Idioma;

        for idioma in Idioma::TODOS {
            let cadeia = cadeia_de_fontes(idioma, "/nao/existe/DejaVuSans.ttf");
            for caminho in cadeia.iter().skip(1) {
                assert!(
                    std::path::Path::new(caminho).exists(),
                    "{}: {caminho} não existe",
                    idioma.nome()
                );
            }
        }
    }
    /// A lista de diretórios tem de conter os caminhos **do Buildroot**, e não só
    /// os das distros de PC.
    ///
    /// O Buildroot instala cada pacote de fonte na sua própria pasta
    /// (`wqy-zenhei` → `/usr/share/fonts/wqy-zenhei/`), diferente do Debian, que
    /// usa `/usr/share/fonts/truetype/noto/`. Quando os diretórios do Buildroot
    /// faltavam aqui, ligar `BR2_PACKAGE_WQY_ZENHEI=y` na imagem **não mudaria
    /// nada**: o app procuraria o arquivo onde o pacote nunca o põe, o chinês
    /// continuaria em quadradinhos, e nenhum erro apareceria em lugar nenhum —
    /// nem no app, nem no log, nem no build. É a mesma família do `--fontes` que
    /// deduzia cobertura (medir a configuração em vez do efeito).
    ///
    /// Este teste é o elo que faltava: ele não prova que a fonte existe no
    /// aparelho (isso é `--fontes`), mas prova que o **app sabe onde procurar**
    /// quando a imagem passar a trazê-la.
    #[test]
    fn a_lista_cobre_os_diretorios_do_buildroot() {
        let do_buildroot = [
            "/usr/share/fonts/wqy-zenhei",
            "/usr/share/fonts/wqy-microhei",
            "/usr/share/fonts/truetype/wqy",
            "/usr/share/fonts/dejavu",
        ];
        for dir in do_buildroot {
            assert!(
                DIRETORIOS_FONTE.contains(&dir),
                "{dir} saiu de DIRETORIOS_FONTE: um pacote de fonte do Buildroot \
                 instalado ali deixa de ser encontrado, sem erro nenhum"
            );
        }
        // E os das distros de PC continuam, senão o desenvolvimento local (e o
        // `--dump-frame` que gera a referência) perde as fontes.
        for dir in [
            "/usr/share/fonts/truetype/noto",
            "/usr/share/fonts/opentype/noto",
        ] {
            assert!(DIRETORIOS_FONTE.contains(&dir), "{dir} saiu da lista");
        }
        // `assets/fonts` primeiro: é onde o app empacotado pode trazer a fonte.
        assert_eq!(DIRETORIOS_FONTE[0], "assets/fonts");
    }
}
