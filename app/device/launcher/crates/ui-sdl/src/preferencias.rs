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
//!
//! ## `/user/config/launcher.json` (GIOCHI-APP#10)
//!
//! A configuração consolidada mora em `/user/config/launcher.json` — a pasta
//! que o Giochi System passou a criar em 03/12/2026. Os arquivos de
//! `/user/.config/giochi/` **continuam sendo gravados**: o `giochi-init` lê
//! `brightness` no boot, e as ferramentas desta árvore leem os outros. A
//! primeira abertura depois da atualização **migra** o que estava neles para o
//! JSON; depois disso a leitura prefere o JSON (que é atualizado a cada
//! escolha) e o arquivo legado é espelho de compatibilidade.
//!
//! Um JSON truncado por queda de energia é tratado como "sem perfil": cada
//! campo cai no arquivo legado, e o aviso diz o que aconteceu.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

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
/// Driver de GPU escolhido em Config › Sistema (`panfrost` ou `libmali`).
///
/// Separado de [`ARQUIVO_BACKEND`] (`render`, que escolhe o backend do SDL) de
/// propósito: são duas seleções diferentes. Quem aplica a escolha é `gpu.rs`,
/// que detecta o driver da imagem (o sistema escolhe no build) e recusa o que
/// a imagem não tem.
pub const ARQUIVO_DRIVER: &str = "/user/.config/giochi/video_driver";
/// Modo USB escolhido em Config › Sistema (`rndis`, `ecm`, `host` ou `off`).
///
/// O `mass-storage` não é gravado aqui: desmonta `/user` e não é reaplicado no
/// boot. Ver `usb.rs`.
pub const ARQUIVO_USB_MODE: &str = "/user/.config/giochi/usb_mode";
/// Configuração consolidada (GIOCHI-APP#10): `/user/config/launcher.json`.
pub const ARQUIVO_PERFIL: &str = "/user/config/launcher.json";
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

/// No PC (e no CI) `/user` não existe: gravar o perfil ali falharia a cada
/// abertura. O caminho dos testes é temporário e não passa por esta guarda.
fn sem_user(caminho: &Path) -> bool {
    caminho == Path::new(ARQUIVO_PERFIL) && !Path::new("/user").is_dir()
}

/// Lê o objeto do `launcher.json`.
///
/// `None` = arquivo ausente (cai tudo nos legados). `Some(mapa)` = existe e
/// parseou; corrompido devolve `Some(vazio)` **com aviso**, porque um arquivo
/// que existe e não parseia não é "sem preferência": é preferência perdida, e
/// o log precisa dizer isso.
fn ler_perfil_de(caminho: &Path) -> Option<Map<String, Value>> {
    let texto = fs::read_to_string(caminho).ok()?;
    match serde_json::from_str::<Value>(&texto) {
        Ok(Value::Object(mapa)) => Some(mapa),
        Ok(_) => {
            crate::log::registrar!(
                "aviso: {} não é um objeto JSON; usando os arquivos de /user/.config/giochi",
                caminho.display()
            );
            Some(Map::new())
        }
        Err(e) => {
            crate::log::registrar!(
                "aviso: {} não parseia ({e}); usando os arquivos de /user/.config/giochi",
                caminho.display()
            );
            Some(Map::new())
        }
    }
}

fn perfil_str_em(caminho: &Path, chave: &str) -> Option<String> {
    let mapa = ler_perfil_de(caminho)?;
    let s = mapa.get(chave)?.as_str()?.trim();
    (!s.is_empty()).then(|| s.to_string())
}

fn perfil_num_em(caminho: &Path, chave: &str) -> Option<u64> {
    ler_perfil_de(caminho)?.get(chave)?.as_u64()
}

fn gravar_perfil_em(caminho: &Path, mapa: &Map<String, Value>) -> Result<(), String> {
    let destino = caminho;
    if let Some(dir) = destino.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("criar {}: {e}", dir.display()))?;
    }
    let mut tmp: PathBuf = destino.to_path_buf();
    tmp.set_extension("tmp");
    let texto = serde_json::to_string_pretty(&Value::Object(mapa.clone()))
        .map_err(|e| format!("serializar perfil: {e}"))?;
    fs::write(&tmp, format!("{texto}\n")).map_err(|e| format!("gravar {}: {e}", tmp.display()))?;
    fs::rename(&tmp, destino).map_err(|e| format!("mover para {}: {e}", destino.display()))?;
    Ok(())
}

fn atualizar_campo_em(caminho: &Path, chave: &str, valor: Value) -> Result<(), String> {
    if sem_user(caminho) {
        return Ok(());
    }
    let mut mapa = ler_perfil_de(caminho).unwrap_or_default();
    mapa.entry("versao".to_string()).or_insert_with(|| json!(1));
    mapa.insert(chave.to_string(), valor);
    gravar_perfil_em(caminho, &mapa)
}

/// Atualiza um campo do perfil — melhor esforço: a escolha já foi gravada no
/// arquivo legado, e falhar aqui não pode virar erro na tela do usuário.
fn registrar_campo(chave: &str, valor: Value) {
    if let Err(e) = atualizar_campo_em(Path::new(ARQUIVO_PERFIL), chave, valor) {
        crate::log::registrar!("aviso: {ARQUIVO_PERFIL}: {e}");
    }
}

/// Valor de texto do perfil (vazio e não-texto contam como ausente).
fn perfil_str(chave: &str) -> Option<String> {
    perfil_str_em(Path::new(ARQUIVO_PERFIL), chave)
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
    if let Some(codigo) = perfil_str("idioma") {
        match Idioma::de_codigo(&codigo) {
            Some(idioma) => return Some(idioma),
            None => crate::log::registrar!(
                "aviso: {ARQUIVO_PERFIL} tem idioma={codigo:?}, que não é um dos dez; caindo no arquivo legado"
            ),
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
    let r = gravar(ARQUIVO_IDIOMA, idioma.codigo());
    registrar_campo("idioma", json!(idioma.codigo()));
    r
}

/// Tema gravado, se houver um válido.
pub fn carregar_tema() -> Option<Tema> {
    if let Some(id) = perfil_str("tema") {
        match Tema::de_id(&id) {
            Some(tema) => return Some(tema),
            None => crate::log::registrar!(
                "aviso: {ARQUIVO_PERFIL} tem tema={id:?}, que não é um tema; caindo no arquivo legado"
            ),
        }
    }
    let conteudo = ler(ARQUIVO_TEMA)?;
    let codigo = ler_codigo(&conteudo)?;
    let tema = Tema::de_id(codigo);
    if tema.is_none() {
        crate::log::registrar!("aviso: {ARQUIVO_TEMA} tem {codigo:?}, que não é um tema; usando o padrão");
    }
    tema
}

pub fn salvar_tema(tema: Tema) -> Result<(), String> {
    let r = gravar(ARQUIVO_TEMA, tema.id());
    registrar_campo("tema", json!(tema.id()));
    r
}

/// Fonte do carrossel da Home gravada; ausente/inválida cai em "recentes".
pub fn carregar_home_carrossel() -> CarrosselHome {
    if let Some(id) = perfil_str("carrossel_home") {
        match CarrosselHome::de_id(&id) {
            Some(modo) => return modo,
            None => crate::log::registrar!(
                "aviso: {ARQUIVO_PERFIL} tem carrossel_home={id:?}; ignorando (segue o arquivo legado)"
            ),
        }
    }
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
    let r = gravar(ARQUIVO_HOME, modo.id());
    registrar_campo("carrossel_home", json!(modo.id()));
    r
}

/// Driver de GPU gravado em Config › Sistema, ou `None` quando ninguém
/// escolheu ainda (arquivo ausente) — "não escolhido" ≠ "escolhido panfrost":
/// numa imagem libmali o padrão do build é o libmali.
pub fn carregar_driver_salvo() -> Option<DriverVideo> {
    if let Some(id) = perfil_str("driver_video") {
        if let Some(driver) = DriverVideo::de_id(&id) {
            return Some(driver);
        }
        crate::log::registrar!(
            "aviso: {ARQUIVO_PERFIL} tem driver_video={id:?}, que não é um driver; caindo no arquivo legado"
        );
    }
    carregar_driver_de(Path::new(ARQUIVO_DRIVER))
}

fn carregar_driver_de(caminho: &Path) -> Option<DriverVideo> {
    let conteudo = fs::read_to_string(caminho).ok()?;
    match ler_codigo(&conteudo).and_then(DriverVideo::de_id) {
        Some(driver) => Some(driver),
        None => {
            crate::log::registrar!(
                "aviso: {} tem {conteudo:?}, que não é um driver de vídeo; ignorando",
                caminho.display()
            );
            None
        }
    }
}

pub fn salvar_driver(driver: DriverVideo) -> Result<(), String> {
    let r = gravar(ARQUIVO_DRIVER, driver.id());
    registrar_campo("driver_video", json!(driver.id()));
    r
}

/// Modo USB gravado; ausente/inválido devolve `None` (o launcher fica no modo
/// que o sistema já subiu).
pub fn carregar_modo_usb() -> Option<ModoUsb> {
    if let Some(id) = perfil_str("modo_usb") {
        if let Some(modo) = ModoUsb::de_id(&id) {
            return Some(modo);
        }
        crate::log::registrar!(
            "aviso: {ARQUIVO_PERFIL} tem modo_usb={id:?}, que não é um modo USB; caindo no arquivo legado"
        );
    }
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
    let r = gravar(ARQUIVO_USB_MODE, modo.id());
    registrar_campo("modo_usb", json!(modo.id()));
    r
}

/// Brilho escolhido no `launcher.json` (percentual, 5..=100). `None` = sem
/// perfil ou campo ausente — quem chama segue com o arquivo legado.
pub fn brilho_salvo_perfil() -> Option<u8> {
    brilho_salvo_em(Path::new(ARQUIVO_PERFIL))
}

fn brilho_salvo_em(caminho: &Path) -> Option<u8> {
    let pct = u8::try_from(perfil_num_em(caminho, "brilho")?).ok()?;
    Some(pct.clamp(giochi_launcher_core::state::BRILHO_MIN, 100))
}

/// Grava o brilho (percentual) no perfil consolidado — espelho do arquivo que
/// o `backlight` escreve para o `giochi-init`.
pub fn salvar_brilho(pct: u8) {
    registrar_campo(
        "brilho",
        json!(pct.clamp(giochi_launcher_core::state::BRILHO_MIN, 100)),
    );
}

/// Volume escolhido no `launcher.json` (0..=100).
pub fn volume_salvo_perfil() -> Option<u8> {
    volume_salvo_em(Path::new(ARQUIVO_PERFIL))
}

fn volume_salvo_em(caminho: &Path) -> Option<u8> {
    let pct = u8::try_from(perfil_num_em(caminho, "volume")?).ok()?;
    Some(pct.min(100))
}

/// Grava o volume no perfil consolidado — espelho do arquivo legado.
pub fn salvar_volume(pct: u8) {
    registrar_campo("volume", json!(pct.min(100)));
}

/// Consolida em `/user/config/launcher.json` o que estava nos arquivos de
/// `/user/.config/giochi/` (GIOCHI-APP#10).
///
/// Só cria o arquivo: se o perfil já existe, cada escolha nova atualiza o
/// campo correspondente e a migração não o sobrescreve. Os valores de
/// diagnóstico (`--idioma`, `--tema`) não entram — a origem é o arquivo legado,
/// não o estado forçado desta sessão.
pub fn migrar_perfil(state: &giochi_launcher_core::State) {
    let perfil = PerfilInicial {
        idioma: ler(ARQUIVO_IDIOMA).and_then(|c| ler_codigo(&c).and_then(Idioma::de_codigo)),
        tema: ler(ARQUIVO_TEMA).and_then(|c| ler_codigo(&c).and_then(Tema::de_id)),
        brilho: state.settings.brightness,
        volume: state.settings.volume,
        home: state.settings.home_carrossel,
        driver: state.settings.driver_video,
        usb: state.settings.modo_usb,
        render: ler(ARQUIVO_BACKEND).and_then(|c| ler_codigo(&c).and_then(Backend::de_id)),
    };
    let caminho = Path::new(ARQUIVO_PERFIL);
    match migrar_perfil_em(caminho, &perfil) {
        Ok(true) => crate::log::registrar!(
            "perfil: {ARQUIVO_PERFIL} criado a partir de /user/.config/giochi \
             (idioma={} tema={} brilho={} volume={})",
            perfil.idioma.map(|i| i.codigo()).unwrap_or("-"),
            perfil.tema.map(|t| t.id()).unwrap_or("-"),
            perfil.brilho,
            perfil.volume
        ),
        Ok(false) => {}
        Err(e) => crate::log::registrar!("aviso: perfil: {e}"),
    }
}

/// Valores que a migração consolida no `launcher.json`.
struct PerfilInicial {
    idioma: Option<Idioma>,
    tema: Option<Tema>,
    brilho: u8,
    volume: u8,
    home: CarrosselHome,
    driver: DriverVideo,
    usb: ModoUsb,
    render: Option<Backend>,
}

/// Núcleo da migração, com caminho explícito para o teste usar temporário.
///
/// Devolve `Ok(true)` quando criou o arquivo e `Ok(false)` quando ele já
/// existia (não sobrescreve) ou quando não há `/user` (PC/CI).
fn migrar_perfil_em(caminho: &Path, p: &PerfilInicial) -> Result<bool, String> {
    if caminho.exists() || sem_user(caminho) {
        return Ok(false);
    }
    let mut mapa = Map::new();
    mapa.insert("versao".to_string(), json!(1));
    if let Some(i) = p.idioma {
        mapa.insert("idioma".to_string(), json!(i.codigo()));
    }
    if let Some(t) = p.tema {
        mapa.insert("tema".to_string(), json!(t.id()));
    }
    mapa.insert(
        "brilho".to_string(),
        json!(p.brilho.clamp(giochi_launcher_core::state::BRILHO_MIN, 100)),
    );
    mapa.insert("volume".to_string(), json!(p.volume.min(100)));
    mapa.insert("carrossel_home".to_string(), json!(p.home.id()));
    mapa.insert("driver_video".to_string(), json!(p.driver.id()));
    mapa.insert("modo_usb".to_string(), json!(p.usb.id()));
    if let Some(b) = p.render {
        mapa.insert("render".to_string(), json!(b.id()));
    }
    gravar_perfil_em(caminho, &mapa)?;
    Ok(true)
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
    if let Some(id) = perfil_str("render") {
        if let Some(b) = Backend::de_id(&id) {
            if b != Backend::Auto {
                crate::log::registrar!("render: {} (de {ARQUIVO_PERFIL})", b.id());
            }
            return b;
        }
        crate::log::registrar!(
            "aviso: {ARQUIVO_PERFIL} tem render={id:?}, que não é um backend; caindo no arquivo legado"
        );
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
    let r = gravar(ARQUIVO_BACKEND, backend.id());
    registrar_campo("render", json!(backend.id()));
    r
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
        assert_eq!(DriverVideo::de_id("libmali"), Some(DriverVideo::LibMali));
        // O id antigo da reserva experimental vira o driver que de fato existe.
        assert_eq!(
            DriverVideo::de_id("panfrost-experimental"),
            Some(DriverVideo::LibMali)
        );
        assert_eq!(DriverVideo::de_id("experimental"), Some(DriverVideo::LibMali));
        assert_eq!(DriverVideo::de_id("outro"), None);
        assert!(DriverVideo::LibMali.experimental());
        assert!(!DriverVideo::Panfrost.experimental());
        assert_eq!(DriverVideo::Panfrost.step(1), DriverVideo::LibMali);
        assert_eq!(DriverVideo::LibMali.step(1), DriverVideo::Panfrost);

        let dir = std::env::temp_dir().join(format!(
            "giochi-pref-driver-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let arquivo = dir.join("video_driver");
        let caminho = arquivo.to_str().unwrap();
        assert_eq!(carregar_driver_de(&arquivo), None, "sem arquivo = não escolhido");
        gravar(caminho, DriverVideo::LibMali.id()).expect("grava");
        assert_eq!(carregar_driver_de(&arquivo), Some(DriverVideo::LibMali));
        gravar(caminho, "outro").expect("grava inválido");
        assert_eq!(carregar_driver_de(&arquivo), None);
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

    /// O `launcher.json` guarda os campos, atualiza um sem apagar os outros e
    /// um arquivo corrompido não derruba a leitura (vira "sem perfil").
    #[test]
    fn perfil_json_grava_campos_sem_apagar_os_outros() {
        let dir = std::env::temp_dir().join(format!("giochi-perfil-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let caminho = dir.join("launcher.json");

        // Ausente: nenhum campo.
        assert_eq!(perfil_str_em(&caminho, "idioma"), None);
        assert_eq!(perfil_num_em(&caminho, "brilho"), None);

        atualizar_campo_em(&caminho, "idioma", json!("pt")).expect("grava idioma");
        atualizar_campo_em(&caminho, "brilho", json!(60)).expect("grava brilho");
        assert_eq!(perfil_str_em(&caminho, "idioma").as_deref(), Some("pt"));
        assert_eq!(perfil_num_em(&caminho, "brilho"), Some(60));
        let texto = fs::read_to_string(&caminho).unwrap();
        assert!(texto.contains("\"versao\""), "o schema fica no arquivo: {texto}");
        assert!(texto.ends_with('\n'));

        // Sobrescrever um campo preserva o outro; o `.tmp` do rename some.
        atualizar_campo_em(&caminho, "idioma", json!("en")).expect("regrava idioma");
        assert_eq!(perfil_str_em(&caminho, "idioma").as_deref(), Some("en"));
        assert_eq!(perfil_num_em(&caminho, "brilho"), Some(60));
        assert!(!dir.join("launcher.tmp").exists());

        // Corrompido: lê como vazio e a próxima escrita recupera o arquivo.
        fs::write(&caminho, "{ isso não é json").unwrap();
        assert_eq!(perfil_str_em(&caminho, "idioma"), None);
        atualizar_campo_em(&caminho, "volume", json!(45)).expect("recupera");
        assert_eq!(perfil_num_em(&caminho, "volume"), Some(45));

        let _ = fs::remove_dir_all(&dir);
    }

    /// A migração cria o `launcher.json` a partir dos legados uma vez só e não
    /// sobrescreve escolhas feitas depois.
    #[test]
    fn migracao_do_perfil_cria_uma_vez_e_nao_sobrescreve() {
        let dir = std::env::temp_dir().join(format!("giochi-migra-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let caminho = dir.join("launcher.json");

        let perfil = PerfilInicial {
            idioma: Some(Idioma::Pt),
            tema: Some(Tema::StarDust),
            brilho: 65,
            volume: 45,
            home: CarrosselHome::MaisJogados,
            driver: DriverVideo::Panfrost,
            usb: ModoUsb::RedeRndis,
            render: Some(Backend::Acelerado),
        };
        let criou = migrar_perfil_em(&caminho, &perfil).expect("migra");
        assert!(criou);
        assert_eq!(perfil_str_em(&caminho, "idioma").as_deref(), Some("pt"));
        assert_eq!(perfil_str_em(&caminho, "tema").as_deref(), Some("star-dust"));
        assert_eq!(perfil_num_em(&caminho, "brilho"), Some(65));
        assert_eq!(perfil_num_em(&caminho, "volume"), Some(45));
        assert_eq!(
            perfil_str_em(&caminho, "carrossel_home").as_deref(),
            Some("mais-jogados")
        );
        assert_eq!(
            perfil_str_em(&caminho, "driver_video").as_deref(),
            Some("panfrost")
        );
        assert_eq!(perfil_str_em(&caminho, "modo_usb").as_deref(), Some("rndis"));
        assert_eq!(perfil_str_em(&caminho, "render").as_deref(), Some("opengles2"));

        // Segunda chamada: o arquivo existe, então não mexe no que o usuário
        // escolheu depois (mesmo que os argumentos sejam outros).
        let perfil2 = PerfilInicial {
            idioma: Some(Idioma::En),
            tema: None,
            brilho: 20,
            volume: 10,
            home: CarrosselHome::Recentes,
            driver: DriverVideo::Panfrost,
            usb: ModoUsb::RedeRndis,
            render: None,
        };
        let criou2 = migrar_perfil_em(&caminho, &perfil2).expect("segunda");
        assert!(!criou2);
        assert_eq!(perfil_str_em(&caminho, "idioma").as_deref(), Some("pt"));
        assert_eq!(perfil_num_em(&caminho, "brilho"), Some(65));

        let _ = fs::remove_dir_all(&dir);
    }

    /// O percentual do brilho no JSON respeita o piso de 5% — um `1` gravado à
    /// mão não pode reabrir o aparelho no escuro (`AGENTS` §6.5); o volume para
    /// em 100. Ausente ou fora de faixa não inventa valor.
    #[test]
    fn brilho_e_volume_do_perfil_ficam_na_faixa() {
        let dir = std::env::temp_dir().join(format!("giochi-perfil-faixa-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let caminho = dir.join("launcher.json");
        assert_eq!(brilho_salvo_em(&caminho), None);
        assert_eq!(volume_salvo_em(&caminho), None);

        atualizar_campo_em(&caminho, "brilho", json!(1)).unwrap();
        atualizar_campo_em(&caminho, "volume", json!(150)).unwrap();
        assert_eq!(brilho_salvo_em(&caminho), Some(5), "abaixo do piso vira 5%");
        assert_eq!(volume_salvo_em(&caminho), Some(100), "acima de 100 para em 100");

        atualizar_campo_em(&caminho, "brilho", json!(70)).unwrap();
        atualizar_campo_em(&caminho, "volume", json!(35)).unwrap();
        assert_eq!(brilho_salvo_em(&caminho), Some(70));
        assert_eq!(volume_salvo_em(&caminho), Some(35));

        // Campo errado (texto onde se espera número) conta como ausente.
        atualizar_campo_em(&caminho, "brilho", json!("alto")).unwrap();
        assert_eq!(brilho_salvo_em(&caminho), None);

        let _ = fs::remove_dir_all(&dir);
    }
}
