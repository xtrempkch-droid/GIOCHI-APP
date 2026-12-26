//! Preferências que sobrevivem ao boot: **idioma** e **tema**.
//!
//! ## Por que em arquivo, e não no estado do processo
//!
//! O launcher é iniciado pelo `giochi-init` e o processo termina a cada app que
//! roda. Tudo que não for gravado volta ao padrão de código no próximo boot — e
//! o usuário conclui que a escolha "não pegou". A gravação segue o mesmo
//! caminho do brilho (`/user/.config/giochi/brightness`), que é o arquivo que o
//! próprio `giochi-init` relê.
//!
//! ## Dois arquivos, um valor em cada
//!
//! `/user/.config/giochi/language` e `/user/.config/giochi/theme` guardam um
//! código curto (`en`, `pt`, `giochi-dark`). Um arquivo só com JSON exigiria um
//! leitor de JSON que não falha — e não há: `serde_json` transforma um arquivo
//! truncado por queda de energia em erro de parse. Um código de duas letras
//! lido com `trim` não tem esse problema, e é o mesmo formato dos outros três
//! arquivos da pasta.
//!
//! ## `GIOCHI_IDIOMA` existe para diagnóstico
//!
//! Igual a `GIOCHI_HORA_FIXA`: permite abrir o launcher num idioma sem tocar em
//! `/user` — é assim que se fotografa a mesma tela em dez idiomas no PC. A
//! variável **vence o arquivo**, porque é diagnóstico e não escolha; quem quer
//! a escolha apaga a variável.
//!
//! ## Gravar com `rename`, não com `>` direto
//!
//! Um corte de energia no meio da escrita deixaria o arquivo truncado — e um
//! arquivo truncado não é "sem preferência", é uma preferência que não parseia.
//! Grava no `.tmp` e move: o `rename` no mesmo sistema de arquivos é atômico.

use std::fs;
use std::path::{Path, PathBuf};

use giochi_launcher_core::idioma::Idioma;
use giochi_launcher_core::state::{CarrosselHome, DriverVideo, ModoUsb};
use giochi_launcher_core::tema::Tema;

/// Escolha do idioma da interface.
pub const ARQUIVO_IDIOMA: &str = "/user/.config/giochi/language";
/// Escolha do tema visual.
pub const ARQUIVO_TEMA: &str = "/user/.config/giochi/theme";
/// Backend de desenho do SDL. Ver [`Backend`].
pub const ARQUIVO_BACKEND: &str = "/user/.config/giochi/render";
/// Fonte do carrossel da Home: últimos abertos × mais jogados.
pub const ARQUIVO_HOME: &str = "/user/.config/giochi/home_carousel";
/// Driver de GPU escolhido em Config › Sistema (`panfrost` ou
/// `panfrost-experimental`).
///
/// É o arquivo que a implementação futura do driver experimental vai ler; hoje
/// o launcher só grava e mostra a escolha. Separado de
/// [`ARQUIVO_BACKEND`] (`render`, que escolhe o backend do SDL) de propósito:
/// são duas seleções diferentes.
pub const ARQUIVO_DRIVER: &str = "/user/.config/giochi/video_driver";
/// Modo USB escolhido em Config › Sistema (`rndis`, `ecm`, `host` ou `off`).
///
/// O `mass-storage` não é gravado aqui: desmonta `/user` e não é reaplicado no
/// boot. Ver `usb.rs`.
pub const ARQUIVO_USB_MODE: &str = "/user/.config/giochi/usb_mode";
/// Sobrepõe o arquivo do backend — diagnóstico, não escolha.
pub const VAR_BACKEND: &str = "GIOCHI_RENDER";
/// Sobrepõe o arquivo — diagnóstico, não escolha do usuário.
pub const VAR_IDIOMA: &str = "GIOCHI_IDIOMA";

/// Interpreta o conteúdo de um arquivo de preferência.
///
/// Pura de propósito: é a única parte desta camada que pode ser testada sem
/// `/user`. Aceita o que aparece na prática — `pt`, `pt-BR`, linha terminada em
/// `\n`, espaço sobrando, arquivo escrito à mão.
pub fn ler_codigo(conteudo: &str) -> Option<&str> {
    let linha = conteudo.lines().next().unwrap_or("").trim();
    (!linha.is_empty()).then_some(linha)
}

fn ler(caminho: &str) -> Option<String> {
    fs::read_to_string(caminho).ok()
}

fn gravar(caminho: &str, valor: &str) -> Result<(), String> {
    let destino = Path::new(caminho);
    if let Some(dir) = destino.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("criar {}: {e}", dir.display()))?;
    }
    let mut tmp: PathBuf = destino.to_path_buf();
    tmp.set_extension("tmp");
    // Uma linha só, terminada em `\n`: o arquivo continua legível com `cat` e
    // com `echo` de qualquer editor de texto do aparelho.
    fs::write(&tmp, format!("{valor}\n")).map_err(|e| format!("gravar {}: {e}", tmp.display()))?;
    fs::rename(&tmp, destino).map_err(|e| format!("mover para {}: {e}", destino.display()))?;
    Ok(())
}

/// Idioma efetivo: `GIOCHI_IDIOMA` primeiro, depois o arquivo.
///
/// `None` significa **primeira abertura** — é o que autoriza a tela de
/// boas-vindas. Não devolver o padrão aqui é deliberado: "não escolhido" e
/// "escolhido como inglês" são fatos diferentes, e só o primeiro deve perguntar.
pub fn carregar_idioma() -> Option<Idioma> {
    if let Ok(v) = std::env::var(VAR_IDIOMA) {
        if let Some(idioma) = Idioma::de_codigo(&v) {
            crate::log::registrar!("idioma: {VAR_IDIOMA}={} (diagnóstico: vence o arquivo)", idioma.codigo());
            return Some(idioma);
        }
        if !v.trim().is_empty() {
            crate::log::registrar!(
                "aviso: {VAR_IDIOMA}={v:?} não é um dos dez idiomas; ignorado \
                 (aceitos: en, zh, hi, es, fr, ar, bn, pt, ru, ur)"
            );
        }
    }
    let conteudo = ler(ARQUIVO_IDIOMA)?;
    match ler_codigo(&conteudo).and_then(Idioma::de_codigo) {
        Some(idioma) => Some(idioma),
        None => {
            // Arquivo existe e não parseia: isso **não** é primeira abertura (o
            // arquivo foi criado por alguém), então não se pergunta de novo — e
            // o aviso diz o que corrigir.
            crate::log::registrar!(
                "aviso: {} tem {conteudo:?}, que não é um idioma; usando o padrão",
                ARQUIVO_IDIOMA
            );
            None
        }
    }
}

pub fn salvar_idioma(idioma: Idioma) -> Result<(), String> {
    gravar(ARQUIVO_IDIOMA, idioma.codigo())
}

/// Tema gravado, se houver um válido.
pub fn carregar_tema() -> Option<Tema> {
    let conteudo = ler(ARQUIVO_TEMA)?;
    let codigo = ler_codigo(&conteudo)?;
    let tema = Tema::de_id(codigo);
    if tema.is_none() {
        crate::log::registrar!("aviso: {ARQUIVO_TEMA} tem {codigo:?}, que não é um tema; usando o padrão");
    }
    tema
}

pub fn salvar_tema(tema: Tema) -> Result<(), String> {
    gravar(ARQUIVO_TEMA, tema.id())
}

/// Fonte do carrossel da Home gravada; ausente/inválida cai em "recentes".
pub fn carregar_home_carrossel() -> CarrosselHome {
    carregar_home_carrossel_de(Path::new(ARQUIVO_HOME))
}

fn carregar_home_carrossel_de(caminho: &Path) -> CarrosselHome {
    let Some(conteudo) = fs::read_to_string(caminho).ok() else {
        return CarrosselHome::default();
    };
    match ler_codigo(&conteudo).and_then(CarrosselHome::de_id) {
        Some(modo) => modo,
        None => {
            crate::log::registrar!(
                "aviso: {} tem {conteudo:?}, que não é uma fonte de carrossel; usando recentes",
                caminho.display()
            );
            CarrosselHome::default()
        }
    }
}

pub fn salvar_home_carrossel(modo: CarrosselHome) -> Result<(), String> {
    gravar(ARQUIVO_HOME, modo.id())
}

/// Driver de GPU gravado em Config › Sistema; ausente/inválido cai em Panfrost.
pub fn carregar_driver() -> DriverVideo {
    carregar_driver_de(Path::new(ARQUIVO_DRIVER))
}

fn carregar_driver_de(caminho: &Path) -> DriverVideo {
    let Some(conteudo) = fs::read_to_string(caminho).ok() else {
        return DriverVideo::default();
    };
    match ler_codigo(&conteudo).and_then(DriverVideo::de_id) {
        Some(driver) => driver,
        None => {
            crate::log::registrar!(
                "aviso: {} tem {conteudo:?}, que não é um driver de vídeo; usando panfrost",
                caminho.display()
            );
            DriverVideo::default()
        }
    }
}

pub fn salvar_driver(driver: DriverVideo) -> Result<(), String> {
    gravar(ARQUIVO_DRIVER, driver.id())
}

/// Modo USB gravado; ausente/inválido devolve `None` (o launcher fica no modo
/// que o sistema já subiu).
pub fn carregar_modo_usb() -> Option<ModoUsb> {
    let conteudo = ler(ARQUIVO_USB_MODE)?;
    match ler_codigo(&conteudo).and_then(ModoUsb::de_id) {
        Some(modo) => Some(modo),
        None => {
            crate::log::registrar!(
                "aviso: {ARQUIVO_USB_MODE} tem {conteudo:?}, que não é um modo USB; ignorando"
            );
            None
        }
    }
}

pub fn salvar_modo_usb(modo: ModoUsb) -> Result<(), String> {
    gravar(ARQUIVO_USB_MODE, modo.id())
}

/// Aplica a escolha do driver de GPU antes da janela ser criada.
///
/// Hoje o aparelho usa o **Panfrost** atual (`Panfrost`), e o
/// `PanfrostExperimental` ainda não tem implementação: a função só registra a
/// escolha no log. Quando o driver experimental existir, é aqui que ele entra
/// (variáveis de ambiente, biblioteca/Mesa ou módulo carregado no boot pelo
/// `giochi-init`, que pode ler [`ARQUIVO_DRIVER`]).
pub fn aplicar_driver(driver: DriverVideo) {
    crate::log::registrar!(
        "driver de vídeo: {} ({})",
        driver.id(),
        if driver.experimental() {
            "experimental ainda não implementado — escolha gravada para uso futuro"
        } else {
            "panfrost atual"
        }
    );
}

/// Backend de desenho pedido ao SDL.
///
/// `Auto` é o padrão e deixa o SDL escolher — hoje isso dá `opengles2`. O
/// arquivo existe porque **o acelerado pode estar quebrado numa imagem
/// específica**, e aí o launcher precisa abrir mesmo assim:
///
/// medido no X55 em 13/12/2026 (imagem `main-71fa755b`), todo quadro
/// **apresentado** pelo `opengles2` provoca falha de página na GPU
/// (`panfrost: TRANSLATION_FAULT_1`), porque o patch de rotação por FBO do
/// `libSDL2` dessa imagem não sobrevive à Mali. O sintoma na tela é "pisca e
/// cai": desenha o primeiro quadro e o resto não aparece.
///
/// O caminho por `software` não falha e faz ~50 quadros/s no mesmo aparelho,
/// então `echo software > /user/.config/giochi/render` devolve a interface.
/// O defeito é da imagem, não deste app: o pedido está em
/// `docs/issues-para-outros-repos.md`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Backend {
    #[default]
    Auto,
    Software,
    Acelerado,
}

impl Backend {
    pub fn de_id(id: &str) -> Option<Self> {
        match id.trim().to_ascii_lowercase().as_str() {
            "auto" | "" => Some(Self::Auto),
            "software" | "sw" => Some(Self::Software),
            "opengles2" | "gles" | "acelerado" => Some(Self::Acelerado),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Software => "software",
            Self::Acelerado => "opengles2",
        }
    }

    /// Valor do hint `SDL_RENDER_DRIVER`; `None` em `Auto` = não mexer.
    pub fn hint(self) -> Option<&'static str> {
        match self {
            Self::Auto => None,
            Self::Software => Some("software"),
            Self::Acelerado => Some("opengles2"),
        }
    }
}

/// Backend efetivo: `GIOCHI_RENDER` (diagnóstico) → `--render` → arquivo.
///
/// A variável vence porque é ferramenta, e a ferramenta tem de poder medir o
/// que escolheria sem editar a escolha de quem usa o aparelho.
pub fn carregar_backend(forcado: Option<Backend>) -> Backend {
    if let Ok(v) = std::env::var(VAR_BACKEND) {
        match Backend::de_id(&v) {
            Some(b) => {
                crate::log::registrar!("render: {VAR_BACKEND}={} (diagnóstico: vence o arquivo)", b.id());
                return b;
            }
            None => crate::log::registrar!(
                "aviso: {VAR_BACKEND}={v:?} não é um backend; aceitos: auto, software, opengles2"
            ),
        }
    }
    if let Some(b) = forcado {
        return b;
    }
    let Some(conteudo) = ler(ARQUIVO_BACKEND) else {
        return Backend::Auto;
    };
    match ler_codigo(&conteudo).and_then(Backend::de_id) {
        Some(b) => {
            if b != Backend::Auto {
                crate::log::registrar!("render: {} (de {ARQUIVO_BACKEND})", b.id());
            }
            b
        }
        None => {
            crate::log::registrar!(
                "aviso: {ARQUIVO_BACKEND} tem {conteudo:?}, que não é um backend; usando auto"
            );
            Backend::Auto
        }
    }
}

pub fn salvar_backend(backend: Backend) -> Result<(), String> {
    gravar(ARQUIVO_BACKEND, backend.id())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O que aparece de verdade nos arquivos de `/user/.config/giochi`.
    ///
    /// Cada caso é um formato que já foi escrito à mão ou por `echo`: uma linha
    /// com `\n` final, espaço sobrando, a etiqueta BCP-47 inteira, e o arquivo
    /// vazio (que **não** pode virar idioma nenhum).
    #[test]
    fn le_o_que_aparece_no_arquivo() {
        assert_eq!(ler_codigo("pt\n"), Some("pt"));
        assert_eq!(ler_codigo("  en  \n"), Some("en"));
        assert_eq!(ler_codigo("pt-BR\n"), Some("pt-BR"));
        assert_eq!(ler_codigo(""), None);
        assert_eq!(ler_codigo("\n\n"), None);
        assert_eq!(ler_codigo("   "), None);
    }

    #[test]
    fn o_codigo_lido_volta_ao_idioma() {
        let de = |c: &str| ler_codigo(c).and_then(Idioma::de_codigo);
        assert_eq!(de("pt\n"), Some(Idioma::Pt));
        assert_eq!(de("zh-CN\n"), Some(Idioma::Zh));
        assert_eq!(de(" ur "), Some(Idioma::Ur));
        assert_eq!(de("tlh"), None);
    }

    /// O arquivo do backend aceita o que se escreve à mão no aparelho, e o id
    /// de volta é o mesmo que o `hint` do SDL espera.
    #[test]
    fn o_codigo_do_backend_volta_ao_backend() {
        let de = |c: &str| ler_codigo(c).and_then(Backend::de_id);
        assert_eq!(de("software\n"), Some(Backend::Software));
        assert_eq!(de(" auto "), Some(Backend::Auto));
        assert_eq!(de("opengles2\n"), Some(Backend::Acelerado));
        assert_eq!(de("gl\n"), None, "não inventa backend");

        // O id gravado é o que volta: `salvar` e `carregar` falam a mesma língua.
        for b in [Backend::Auto, Backend::Software, Backend::Acelerado] {
            assert_eq!(Backend::de_id(b.id()), Some(b));
        }
        assert_eq!(Backend::Auto.hint(), None, "auto não mexe no SDL");
        assert_eq!(Backend::Software.hint(), Some("software"));
        assert_eq!(Backend::Acelerado.hint(), Some("opengles2"));
    }

    #[test]
    fn driver_de_video_grava_e_volta() {
        for d in DriverVideo::TODOS {
            assert_eq!(DriverVideo::de_id(d.id()), Some(d));
        }
        assert_eq!(DriverVideo::de_id("panfrost"), Some(DriverVideo::Panfrost));
        assert_eq!(
            DriverVideo::de_id("panfrost-experimental"),
            Some(DriverVideo::PanfrostExperimental)
        );
        assert_eq!(DriverVideo::de_id("outro"), None);
        assert!(DriverVideo::PanfrostExperimental.experimental());
        assert!(!DriverVideo::Panfrost.experimental());
        assert_eq!(
            DriverVideo::Panfrost.step(1),
            DriverVideo::PanfrostExperimental
        );
        assert_eq!(
            DriverVideo::PanfrostExperimental.step(1),
            DriverVideo::Panfrost
        );

        let dir = std::env::temp_dir().join(format!(
            "giochi-pref-driver-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let arquivo = dir.join("video_driver");
        let caminho = arquivo.to_str().unwrap();
        gravar(caminho, DriverVideo::PanfrostExperimental.id()).expect("grava");
        assert_eq!(
            carregar_driver_de(&arquivo),
            DriverVideo::PanfrostExperimental
        );
        gravar(caminho, "outro").expect("grava inválido");
        assert_eq!(carregar_driver_de(&arquivo), DriverVideo::Panfrost);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn modo_usb_grava_e_volta() {
        for modo in ModoUsb::TODOS {
            assert_eq!(ModoUsb::de_id(modo.id()), Some(modo));
        }
        assert_eq!(ModoUsb::de_id("device"), Some(ModoUsb::RedeRndis));
        assert_eq!(ModoUsb::de_id("host"), Some(ModoUsb::Host));
        assert_eq!(ModoUsb::de_id("mass-storage"), Some(ModoUsb::Armazenamento));
        assert_eq!(ModoUsb::de_id("stop"), Some(ModoUsb::Desligado));
        assert_eq!(ModoUsb::de_id("outro"), None);
        assert_eq!(ModoUsb::RedeRndis.step(1), ModoUsb::RedeEcm);
        assert_eq!(ModoUsb::RedeRndis.step(-1), ModoUsb::Desligado);
        assert!(ModoUsb::Armazenamento.desmonta_usuario());
        assert!(!ModoUsb::RedeRndis.desmonta_usuario());

        let dir = std::env::temp_dir().join(format!(
            "giochi-pref-usb-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let arquivo = dir.join("usb_mode");
        gravar(arquivo.to_str().unwrap(), ModoUsb::RedeEcm.id()).expect("grava");
        assert_eq!(
            ler_codigo(&fs::read_to_string(&arquivo).unwrap()).and_then(ModoUsb::de_id),
            Some(ModoUsb::RedeEcm)
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn carrossel_da_home_grava_e_volta() {
        let dir = std::env::temp_dir().join(format!(
            "giochi-pref-home-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let arquivo = dir.join("home_carousel");
        let caminho = arquivo.to_str().unwrap();
        gravar(caminho, CarrosselHome::MaisJogados.id()).expect("grava");
        assert_eq!(
            carregar_home_carrossel_de(&arquivo),
            CarrosselHome::MaisJogados
        );
        gravar(caminho, "qualquer").expect("grava inválido");
        assert_eq!(carregar_home_carrossel_de(&arquivo), CarrosselHome::Recentes);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn o_codigo_do_tema_volta_ao_tema() {
        let de = |c: &str| ler_codigo(c).and_then(Tema::de_id);
        assert_eq!(de("giochi-dark\n"), Some(Tema::GiochiDark));
        assert_eq!(de("neon"), None);
    }

    /// Gravar e reler dá o mesmo valor, e o arquivo termina em `\n`.
    ///
    /// Usa um diretório temporário porque `/user` não existe no PC: o caminho é
    /// parâmetro das funções privadas justamente para isto.
    #[test]
    fn grava_e_le_de_volta() {
        let dir = std::env::temp_dir().join(format!("giochi-pref-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let arquivo = dir.join("language");
        let caminho = arquivo.to_str().unwrap();

        gravar(caminho, "ru").expect("grava");
        assert_eq!(fs::read_to_string(caminho).unwrap(), "ru\n");
        assert_eq!(
            ler_codigo(&fs::read_to_string(caminho).unwrap()).and_then(Idioma::de_codigo),
            Some(Idioma::Ru)
        );

        // Sobrescrever não deixa lixo do anterior.
        gravar(caminho, "bn").expect("regrava");
        assert_eq!(
            ler_codigo(&fs::read_to_string(caminho).unwrap()).and_then(Idioma::de_codigo),
            Some(Idioma::Bn)
        );
        // E o `.tmp` do `rename` não fica para trás.
        assert!(!dir.join("language.tmp").exists(), "o temporário tem de sumir");

        let _ = fs::remove_dir_all(&dir);
    }
}
