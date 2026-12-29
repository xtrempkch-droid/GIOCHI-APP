//! ROMs em `/user` viram cartões na aba Jogos.
//!
//! ## Por que isto existe
//!
//! Os emuladores do Giochi System leem as ROMs como **arquivos avulsos** em
//! `/user/roms/<sistema>`, `/user/ppsspp/jogos` ou `/user/games` (e pastas com
//! dados do ScummVM). O launcher lista **pastas com `metadata.json`**; sem esta
//! ponte o jogo existe no disco, o emulador abre por SSH, e na aba Jogos não
//! aparece nada.
//!
//! Antes cada **core** do RetroArch virava um cartão na aba Apps. Abrir aquele
//! cartão não abria a ROM: o script passava `-L <core> --menu`, e o RetroArch
//! ignora `-L` quando `--menu` está presente (o core tipo volta a `DUMMY`),
//! então o menu abria sem core carregado e sem conteúdo. Core não é app: o
//! cartão da ROM sim, e ele chega já no emulador certo com o cfg do sistema.
//!
//! ## O padrão é o mesmo de [`crate::j2me`] e [`crate::emuladores`]
//!
//! O launcher materializa em `/user/games/<slug>/`:
//!
//! - `metadata.json` — `kind: "game"`, `category: <console>`, título e slug;
//! - `bin/<slug>` (0755) — chama o wrapper do sistema (`giochi-ds --rodar
//!   <rom>`, `giochi-psp --rodar <rom>`, `giochi-retro --rodar <core> <rom>`
//!   etc.), com o mapa do controle reaplicado antes;
//! - `capa.png` — o ícone do console (o mesmo asset dos emuladores);
//! - `.giochi-rom` — a marca que a poda usa (só o que tem a marca é apagado).
//!
//! Só cria/mantém cartão quando o core e o wrapper necessários existem: um
//! cartão que aparece e morre com "core ausente" é o "cartão que aparece e não
//! abre" que a detecção existe para evitar. O cartão de PS2 também exige a
//! BIOS (sem ela o core não abre nenhum jogo — quem avisa é a sincronização).
//!
//! ## Ambiguidade de extensão em `/user/games`
//!
//! `.iso` é de PS2 e de PSP, `.chd`/`.cue`/`.m3u` são de Dreamcast e de PS2.
//! Nas pastas por sistema (`/user/roms/ps2`, `/user/roms/dreamcast`,
//! `/user/ppsspp/jogos`) a pasta decide. Em `/user/games` vale a extensão
//! exclusiva (`.gdi`/`.cdi` → Dreamcast; `.iso`/`.img`/`.elf` → PS2) e, no
//! empate, o cartão vai para Dreamcast com um aviso no log que manda mover
//! para `/user/roms/ps2` quem quiser PS2.

use std::fs;
use std::path::{Path, PathBuf};

/// Marca do diretório criado por este módulo. Só o que tem esta marca é podado.
const MARCA: &str = ".giochi-rom";

/// Sistema/console de uma ROM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sistema {
    Psp,
    Nds,
    Nes,
    Gba,
    Megadrive,
    N64,
    Dc,
    Scummvm,
    Ps2,
    TresDs,
}

impl Sistema {
    const TODOS: &'static [Sistema] = &[
        Sistema::Nes,
        Sistema::Gba,
        Sistema::Megadrive,
        Sistema::N64,
        Sistema::Nds,
        Sistema::Dc,
        Sistema::Scummvm,
        Sistema::Ps2,
        Sistema::TresDs,
        Sistema::Psp,
    ];

    /// Identificador curto, usado no slug e no nome do diretório do cartão.
    pub fn id(self) -> &'static str {
        match self {
            Sistema::Psp => "psp",
            Sistema::Nds => "nds",
            Sistema::Nes => "nes",
            Sistema::Gba => "gba",
            Sistema::Megadrive => "megadrive",
            Sistema::N64 => "n64",
            Sistema::Dc => "dc",
            Sistema::Scummvm => "scummvm",
            Sistema::Ps2 => "ps2",
            Sistema::TresDs => "3ds",
        }
    }

    /// Nome mostrado na categoria do cartão.
    pub fn titulo(self) -> &'static str {
        match self {
            Sistema::Psp => "PSP",
            Sistema::Nds => "Nintendo DS",
            Sistema::Nes => "NES",
            Sistema::Gba => "Game Boy Advance",
            Sistema::Megadrive => "Mega Drive",
            Sistema::N64 => "Nintendo 64",
            Sistema::Dc => "Dreamcast",
            Sistema::Scummvm => "ScummVM",
            Sistema::Ps2 => "PlayStation 2",
            Sistema::TresDs => "Nintendo 3DS",
        }
    }

    /// Core libretro em `/user/retroarch/cores`, quando o sistema usa RetroArch.
    pub fn arquivo_core(self) -> Option<&'static str> {
        match self {
            Sistema::Psp => None,
            Sistema::Nds => Some("melonds_libretro.so"),
            Sistema::Nes => Some("fceumm_libretro.so"),
            Sistema::Gba => Some("mgba_libretro.so"),
            Sistema::Megadrive => Some("genesis_plus_gx_libretro.so"),
            Sistema::N64 => Some("parallel_n64_gles_libretro.so"),
            Sistema::Dc => Some("flycast_gles_libretro.so"),
            Sistema::Scummvm => Some("scummvm_libretro.so"),
            Sistema::Ps2 => Some("pcsx2_libretro.so"),
            Sistema::TresDs => Some("azahar_libretro.so"),
        }
    }

    /// Wrapper do sistema que sabe abrir o jogo (e aplicar opções específicas).
    ///
    /// `None` nos sistemas libretro que não têm wrapper: o cartão chama
    /// `giochi-retro --rodar <core> <rom>` direto.
    fn wrapper(self) -> Option<&'static str> {
        match self {
            Sistema::Psp => Some("giochi-psp"),
            Sistema::Nds => Some("giochi-ds"),
            Sistema::Dc => Some("giochi-dc"),
            Sistema::Scummvm => Some("giochi-scummvm"),
            Sistema::Ps2 => Some("giochi-ps2"),
            Sistema::TresDs => Some("giochi-3ds"),
            Sistema::Nes | Sistema::Gba | Sistema::Megadrive | Sistema::N64 => None,
        }
    }

    /// Pastas de `/user/roms` que o wrapper do sistema varre.
    fn pastas_em_roms(self) -> &'static [&'static str] {
        match self {
            Sistema::Psp => &[],
            Sistema::Nds => &["ds"],
            Sistema::Nes => &["nes"],
            Sistema::Gba => &["gba"],
            Sistema::Megadrive => &["megadrive"],
            Sistema::N64 => &["n64"],
            Sistema::Dc => &["dreamcast", "dc"],
            Sistema::Scummvm => &["scummvm"],
            Sistema::Ps2 => &["ps2"],
            Sistema::TresDs => &["3ds", "n3ds"],
        }
    }

    fn extensoes(self) -> &'static [&'static str] {
        match self {
            Sistema::Psp => &["iso", "cso"],
            Sistema::Nds => &["nds", "dsi"],
            Sistema::Nes => &["nes"],
            Sistema::Gba => &["gba", "gb", "gbc"],
            Sistema::Megadrive => &["md", "gen", "bin", "sms"],
            Sistema::N64 => &["n64", "z64", "v64"],
            Sistema::Dc => &["gdi", "cue", "chd", "cdi", "m3u"],
            Sistema::Scummvm => &["scummvm", "scumm"],
            Sistema::Ps2 => &["iso", "chd", "m3u", "cue", "img", "elf"],
            Sistema::TresDs => &["3ds", "cia", "cci", "app", "3dsx"],
        }
    }

    fn capa(self) -> &'static [u8] {
        match self {
            Sistema::Psp => include_bytes!("../assets/emuladores/ppsspp.png"),
            Sistema::Nds => include_bytes!("../assets/emuladores/nds.png"),
            Sistema::Nes => include_bytes!("../assets/emuladores/nes.png"),
            Sistema::Gba => include_bytes!("../assets/emuladores/gba.png"),
            Sistema::Megadrive => include_bytes!("../assets/emuladores/megadrive.png"),
            Sistema::N64 => include_bytes!("../assets/emuladores/n64.png"),
            Sistema::Dc => include_bytes!("../assets/emuladores/dc.png"),
            Sistema::Scummvm => include_bytes!("../assets/emuladores/scummvm.png"),
            Sistema::Ps2 => include_bytes!("../assets/emuladores/ps2.png"),
            Sistema::TresDs => include_bytes!("../assets/emuladores/3ds.png"),
        }
    }
}

/// Raiz de dados do usuário (`/user`), com sobreposição para testes
/// (`GIOCHI_ROMS_RAIZ`).
pub fn raiz_usuario() -> PathBuf {
    match std::env::var_os("GIOCHI_ROMS_RAIZ") {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from("/user"),
    }
}

/// Diretório dos wrappers do sistema (`/usr/bin`), com sobreposição para
/// testes (`GIOCHI_ROMS_BIN_DIR`).
pub fn bin_dir() -> PathBuf {
    match std::env::var_os("GIOCHI_ROMS_BIN_DIR") {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from("/usr/bin"),
    }
}

/// Destino dos cartões: `<raiz_usuario>/games` (ou `GIOCHI_ROMS_CARDS`).
pub fn destino_padrao(raiz_usuario: &Path) -> PathBuf {
    match std::env::var_os("GIOCHI_ROMS_CARDS") {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => raiz_usuario.join("games"),
    }
}

/// Sincroniza com os caminhos padrão (e as sobreposições de ambiente).
pub fn sincronizar_padrao() -> Relatorio {
    let raiz = raiz_usuario();
    sincronizar(
        &raiz,
        &crate::emuladores::raiz_retroarch(),
        &crate::emuladores::raiz_psp(),
        &bin_dir(),
        &destino_padrao(&raiz),
    )
}

/// Raízes que a assinatura barata do catálogo precisa observar.
pub fn raizes_de_observacao() -> Vec<String> {
    raizes_de_observacao_de(&raiz_usuario(), &crate::emuladores::raiz_psp())
}

fn raizes_de_observacao_de(raiz_usuario: &Path, raiz_psp: &Path) -> Vec<String> {
    let mut v = Vec::new();
    let mut push = |p: &Path| {
        let s = p.to_string_lossy().into_owned();
        if !v.contains(&s) {
            v.push(s);
        }
    };

    let games = raiz_usuario.join("games");
    push(&games);
    for sub in subpastas(&games) {
        if !sub.join("metadata.json").exists() {
            push(&sub);
        }
    }

    let roms = raiz_usuario.join("roms");
    push(&roms);
    for sistema in Sistema::TODOS {
        for pasta in sistema.pastas_em_roms() {
            let dir = roms.join(pasta);
            push(&dir);
            for sub in subpastas(&dir) {
                if !sub.join("metadata.json").exists() {
                    push(&sub);
                }
            }
        }
    }

    let psp_jogos = raiz_psp.join("jogos");
    push(&psp_jogos);
    for sub in subpastas(&psp_jogos) {
        if !sub.join("metadata.json").exists() {
            push(&sub);
        }
    }
    v
}

/// Uma ROM (ou pasta de jogo do ScummVM) encontrada no disco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jogo {
    pub origem: PathBuf,
    pub titulo: String,
    pub sistema: Sistema,
}

/// O que a sincronização fez, para o log e para os testes.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Relatorio {
    pub jogos: usize,
    pub criados: usize,
    pub atualizados: usize,
    pub iguais: usize,
    pub removidos: usize,
    pub ignorados: usize,
    pub avisos: Vec<String>,
}

impl Relatorio {
    /// Uma linha para o log, ou `None` quando não há ROM nem o que dizer.
    pub fn resumo(&self) -> Option<String> {
        if self.jogos == 0 && self.removidos == 0 {
            return None;
        }
        let cartoes = self.jogos.saturating_sub(self.ignorados);
        let mut linha = format!(
            "roms: {} jogo(s) — {} cartão(ões) ({} novo(s), {} atualizado(s), {} igual(es), {} removido(s))",
            self.jogos,
            cartoes,
            self.criados,
            self.atualizados,
            self.iguais,
            self.removidos
        );
        if self.ignorados > 0 {
            linha.push_str(&format!(", {} ignorado(s) sem core/emulador", self.ignorados));
        }
        Some(linha)
    }
}

/// Sincroniza as ROMs das raízes para cartões em `destino`.
pub fn sincronizar(
    raiz_usuario: &Path,
    raiz_retroarch: &Path,
    raiz_psp: &Path,
    bin_dir: &Path,
    destino: &Path,
) -> Relatorio {
    let mut rel = Relatorio::default();
    let (mut jogos, avisos_listagem) = listar(raiz_usuario, raiz_psp);
    rel.avisos.extend(avisos_listagem);
    rel.jogos = jogos.len();
    jogos.sort_by(|a, b| a.origem.cmp(&b.origem));

    let mut vivos: Vec<String> = Vec::new();
    let mut usados: Vec<String> = Vec::new();
    let mut motivos: Vec<(Sistema, Option<String>)> = Vec::new();
    let mut ignorados_por_sistema: Vec<(Sistema, usize)> = Vec::new();

    for jogo in &jogos {
        let motivo = match motivos.iter().find(|(s, _)| *s == jogo.sistema) {
            Some((_, m)) => m.clone(),
            None => {
                let m = motivo_indisponivel(jogo.sistema, raiz_retroarch, raiz_psp, bin_dir);
                motivos.push((jogo.sistema, m.clone()));
                m
            }
        };
        if motivo.is_some() {
            rel.ignorados += 1;
            match ignorados_por_sistema.iter_mut().find(|(s, _)| *s == jogo.sistema) {
                Some((_, n)) => *n += 1,
                None => ignorados_por_sistema.push((jogo.sistema, 1)),
            }
            continue;
        }
        let base = slug_de(jogo.sistema, &jogo.titulo);
        let mut slug = base.clone();
        let mut n = 2;
        while usados.contains(&slug) {
            slug = format!("{base}-{n}");
            n += 1;
        }
        usados.push(slug.clone());
        vivos.push(slug.clone());
        sincronizar_cartao(destino, jogo, &slug, bin_dir, &mut rel);
    }

    for (sistema, quantidade) in &ignorados_por_sistema {
        if let Some((_, Some(motivo))) = motivos.iter().find(|(s, _)| s == sistema) {
            rel.avisos.push(format!(
                "{}: {} jogo(s) ignorado(s) — {}",
                sistema.id(),
                quantidade,
                motivo
            ));
        }
    }

    // Se o core/emulador sumiu, os cartões antigos também saem.
    podar(destino, &vivos, &mut rel);
    rel
}

fn motivo_indisponivel(
    sistema: Sistema,
    raiz_retroarch: &Path,
    raiz_psp: &Path,
    bin_dir: &Path,
) -> Option<String> {
    if sistema == Sistema::Psp {
        if !raiz_psp.join("bin/PPSSPPSDL").is_file() {
            return Some(format!(
                "PPSSPP não instalado (falta {})",
                raiz_psp.join("bin/PPSSPPSDL").display()
            ));
        }
        if !tem_assets_ppsspp(raiz_psp) {
            return Some(format!(
                "PPSSPP sem assets em {} (reinstale com aparelho.sh emulador ppsspp)",
                raiz_psp.join("assets").display()
            ));
        }
        let wrapper = bin_dir.join("giochi-psp");
        if !wrapper.is_file() {
            return Some(format!("wrapper ausente: {}", wrapper.display()));
        }
        return None;
    }

    let retro = bin_dir.join("giochi-retro");
    if !retro.is_file() {
        return Some(format!("wrapper ausente: {}", retro.display()));
    }
    if !raiz_retroarch.join("bin/retroarch").is_file() {
        return Some(format!(
            "RetroArch não instalado (falta {})",
            raiz_retroarch.join("bin/retroarch").display()
        ));
    }
    if let Some(core) = sistema.arquivo_core() {
        let arquivo = raiz_retroarch.join("cores").join(core);
        if !arquivo.is_file() {
            return Some(format!("core ausente: {}", arquivo.display()));
        }
    }
    if let Some(nome) = sistema.wrapper() {
        let wrapper = bin_dir.join(nome);
        if !wrapper.is_file() {
            return Some(format!("wrapper ausente: {}", wrapper.display()));
        }
    }
    if sistema == Sistema::Ps2 && !bios_ps2_presente(raiz_retroarch) {
        let bios = bios_ps2_dir(raiz_retroarch);
        return Some(format!(
            "BIOS do PS2 ausente em {} — copie um dump legal (SCPH-*.bin)",
            bios.display()
        ));
    }
    None
}

fn bios_ps2_dir(raiz_retroarch: &Path) -> PathBuf {
    raiz_retroarch
        .join(".config/retroarch/system/pcsx2/bios")
}

fn bios_ps2_presente(raiz_retroarch: &Path) -> bool {
    let dir = bios_ps2_dir(raiz_retroarch);
    let Ok(entradas) = fs::read_dir(dir) else {
        return false;
    };
    entradas.flatten().any(|e| e.path().is_file())
}

fn tem_assets_ppsspp(raiz_psp: &Path) -> bool {
    let assets = raiz_psp.join("assets");
    let Ok(entradas) = fs::read_dir(assets) else {
        return false;
    };
    entradas.flatten().any(|e| {
        e.path().is_file()
            && e.file_name()
                .to_string_lossy()
                .to_ascii_lowercase()
                .ends_with(".ttf")
    })
}

fn sincronizar_cartao(
    destino: &Path,
    jogo: &Jogo,
    slug: &str,
    bin_dir: &Path,
    rel: &mut Relatorio,
) {
    let dir = destino.join(slug);
    let marca = dir.join(MARCA);
    if dir.exists() && !marca.exists() {
        rel.avisos.push(format!(
            "{} já existe e não veio dos cartões de ROM; pulando {}",
            dir.display(),
            jogo.titulo
        ));
        return;
    }

    let script = dir.join("bin").join(slug);
    let metadados = dir.join("metadata.json");
    let capa = dir.join("capa.png");
    let origem = jogo.origem.to_string_lossy().into_owned();
    let existia = metadados.is_file();
    let mut mudou = false;

    match escrever(&script, &script_de(jogo, bin_dir)) {
        Ok(m) => mudou |= m,
        Err(e) => {
            rel.avisos
                .push(format!("não consegui escrever {}: {e}", script.display()));
            return;
        }
    }
    if let Err(e) = dar_execucao(&script) {
        rel.avisos
            .push(format!("não consegui dar +x em {}: {e}", script.display()));
    }
    match escrever(&metadados, &metadata_de(jogo, slug)) {
        Ok(m) => mudou |= m,
        Err(e) => {
            rel.avisos
                .push(format!("não consegui escrever {}: {e}", metadados.display()));
            return;
        }
    }
    match escrever_bytes(&capa, jogo.sistema.capa()) {
        Ok(m) => mudou |= m,
        Err(e) => {
            rel.avisos
                .push(format!("não consegui escrever {}: {e}", capa.display()));
        }
    }
    match escrever(&marca, &format!("{origem}\n")) {
        Ok(m) => mudou |= m,
        Err(e) => {
            rel.avisos
                .push(format!("não consegui escrever {}: {e}", marca.display()));
            return;
        }
    }
    if mudou {
        if existia {
            rel.atualizados += 1;
        } else {
            rel.criados += 1;
        }
    } else {
        rel.iguais += 1;
    }
}

fn escapar_shell(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn script_de(jogo: &Jogo, bin_dir: &Path) -> String {
    let titulo = jogo.titulo.replace(['\n', '\r'], " ");
    let categoria = jogo.sistema.titulo();
    let origem = escapar_shell(&jogo.origem.to_string_lossy());
    let retro = escapar_shell(&bin_dir.join("giochi-retro").to_string_lossy());
    let controle = if jogo.sistema == Sistema::Psp {
        escapar_shell(&bin_dir.join("giochi-psp").to_string_lossy())
    } else {
        retro.clone()
    };
    let acao = if let Some(wrapper) = jogo.sistema.wrapper() {
        let caminho = escapar_shell(&bin_dir.join(wrapper).to_string_lossy());
        format!("exec {caminho} --rodar {origem} \"$@\"")
    } else {
        let core = jogo.sistema.arquivo_core().unwrap_or_default();
        format!(
            "RAIZ=\"${{GIOCHI_RETROARCH_DIR:-/user/retroarch}}\"\n\
             exec {retro} --rodar \"$RAIZ/cores/{core}\" {origem} \"$@\""
        )
    };
    format!(
        r#"#!/bin/sh
# Gerado pelo launcher do Giochi — {titulo} ({categoria}).
#
# O cartão abre a ROM direto no emulador do Giochi System, que aplica o cfg do
# sistema, o mapa do controle e delega o DRM exclusivo ao giochi-retro.
# Este cartão só o chama.
#
# Não edite: este arquivo é reescrito quando a sincronização roda.
{controle} --controle >/dev/null 2>&1 || true
{acao}
"#
    )
}

fn metadata_de(jogo: &Jogo, slug: &str) -> String {
    let json = serde_json::json!({
        "title": jogo.titulo,
        "slug": slug,
        "arch": "aarch64",
        "runtime": "native",
        "entrypoint": format!("bin/{slug}"),
        "kind": "game",
        "category": jogo.sistema.titulo(),
    });
    let mut texto = serde_json::to_string_pretty(&json).unwrap_or_default();
    texto.push('\n');
    texto
}

fn escrever(caminho: &Path, conteudo: &str) -> Result<bool, String> {
    if let Ok(atual) = fs::read_to_string(caminho) {
        if atual == conteudo {
            return Ok(false);
        }
    }
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).map_err(|e| e.to_string())?;
    }
    fs::write(caminho, conteudo).map_err(|e| e.to_string())?;
    Ok(true)
}

fn escrever_bytes(caminho: &Path, conteudo: &[u8]) -> Result<bool, String> {
    if let Ok(atual) = fs::read(caminho) {
        if atual == conteudo {
            return Ok(false);
        }
    }
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).map_err(|e| e.to_string())?;
    }
    fs::write(caminho, conteudo).map_err(|e| e.to_string())?;
    Ok(true)
}

#[cfg(unix)]
fn dar_execucao(caminho: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let atual = fs::metadata(caminho)
        .map_err(|e| e.to_string())?
        .permissions();
    if atual.mode() & 0o777 != 0o755 {
        fs::set_permissions(caminho, fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn podar(destino: &Path, vivos: &[String], rel: &mut Relatorio) {
    let Ok(entradas) = fs::read_dir(destino) else {
        return;
    };
    let mut itens: Vec<PathBuf> = entradas.flatten().map(|e| e.path()).collect();
    itens.sort();
    for dir in itens {
        if !dir.is_dir() || !dir.join(MARCA).exists() {
            continue;
        }
        let Some(nome) = dir.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if vivos.iter().any(|v| v == nome) {
            continue;
        }
        match fs::remove_dir_all(&dir) {
            Ok(()) => rel.removidos += 1,
            Err(e) => rel
                .avisos
                .push(format!("não consegui remover {}: {e}", dir.display())),
        }
    }
}

fn slug_de(sistema: Sistema, titulo: &str) -> String {
    let prefixo = format!("rom-{}-", sistema.id());
    let mut base = prefixo.clone();
    let mut ultimo_hifen = true;
    for c in titulo.chars() {
        let c = c.to_ascii_lowercase();
        if c.is_ascii_alphanumeric() {
            base.push(c);
            ultimo_hifen = false;
        } else if !ultimo_hifen {
            base.push('-');
            ultimo_hifen = true;
        }
    }
    while base.ends_with('-') {
        base.pop();
    }
    if base == prefixo {
        base.push_str("jogo");
    }
    base
}

fn ext_minuscula(caminho: &Path) -> String {
    caminho
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default()
}

fn subpastas(dir: &Path) -> Vec<PathBuf> {
    let Ok(entradas) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut v: Vec<PathBuf> = entradas
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| !n.starts_with('.'))
                .unwrap_or(true)
        })
        .collect();
    v.sort();
    v
}

fn arquivos(dir: &Path) -> Vec<PathBuf> {
    let Ok(entradas) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut v: Vec<PathBuf> = entradas
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| !n.starts_with('.'))
                .unwrap_or(true)
        })
        .collect();
    v.sort();
    v
}

fn tem_dados_scummvm(dir: &Path) -> bool {
    const EXTS: &[&str] = &[
        "scummvm", "scumm", "dsk", "000", "pak", "itk", "lfl", "clu", "res", "trs",
    ];
    arquivos(dir)
        .iter()
        .any(|f| EXTS.contains(&ext_minuscula(f).as_str()))
}

fn tem_gdi(dir: &Path) -> bool {
    arquivos(dir).iter().any(|f| ext_minuscula(f) == "gdi")
}

fn tem_ext_ps2_exclusiva(dir: &Path) -> bool {
    arquivos(dir)
        .iter()
        .any(|f| matches!(ext_minuscula(f).as_str(), "iso" | "img" | "elf"))
}

fn inferir_generico(arq: &Path, ext: &str) -> Option<(Sistema, Option<String>)> {
    match ext {
        "nes" => Some((Sistema::Nes, None)),
        "gba" | "gb" | "gbc" => Some((Sistema::Gba, None)),
        "md" | "gen" | "sms" => Some((Sistema::Megadrive, None)),
        "n64" | "z64" | "v64" => Some((Sistema::N64, None)),
        "nds" | "dsi" => Some((Sistema::Nds, None)),
        "gdi" | "cdi" => Some((Sistema::Dc, None)),
        "iso" | "img" | "elf" => Some((Sistema::Ps2, None)),
        "3ds" | "cia" | "cci" | "app" | "3dsx" => Some((Sistema::TresDs, None)),
        "scummvm" | "scumm" => Some((Sistema::Scummvm, None)),
        "cue" | "m3u" | "chd" => {
            let dir = arq.parent().unwrap_or(Path::new("."));
            if tem_gdi(dir) {
                return Some((Sistema::Dc, None));
            }
            let nome = arq.to_string_lossy().to_ascii_lowercase();
            if nome.contains("ps2") || tem_ext_ps2_exclusiva(dir) {
                return Some((Sistema::Ps2, None));
            }
            Some((
                Sistema::Dc,
                Some(format!(
                    "{}: extensão ambígua (Dreamcast ou PS2) — tratada como Dreamcast; para PlayStation 2 ponha em /user/roms/ps2",
                    arq.display()
                )),
            ))
        }
        _ => None,
    }
}

fn adicionar(
    origem: &Path,
    sistema: Sistema,
    titulo: String,
    achados: &mut Vec<Jogo>,
    vistos: &mut Vec<PathBuf>,
    avisos: &mut Vec<String>,
    aviso: Option<String>,
) {
    let chave = fs::canonicalize(origem).unwrap_or_else(|_| origem.to_path_buf());
    if vistos.contains(&chave) {
        return;
    }
    vistos.push(chave);
    if let Some(a) = aviso {
        avisos.push(a);
    }
    let titulo = titulo.trim();
    achados.push(Jogo {
        origem: origem.to_path_buf(),
        titulo: if titulo.is_empty() {
            "jogo".into()
        } else {
            titulo.to_string()
        },
        sistema,
    });
}

fn titulo_de(origem: &Path) -> String {
    let nome = if origem.is_dir() {
        origem.file_name()
    } else {
        origem.file_stem()
    };
    nome.and_then(|n| n.to_str()).unwrap_or("jogo").to_string()
}

fn listar_arquivos(
    dir: &Path,
    sistema_fixo: Option<Sistema>,
    achados: &mut Vec<Jogo>,
    vistos: &mut Vec<PathBuf>,
    avisos: &mut Vec<String>,
) {
    for arq in arquivos(dir) {
        let ext = ext_minuscula(&arq);
        if ext.is_empty() || matches!(ext.as_str(), "jar" | "jad") {
            continue;
        }
        match sistema_fixo {
            Some(sis) => {
                if sis.extensoes().contains(&ext.as_str()) {
                    adicionar(&arq, sis, titulo_de(&arq), achados, vistos, avisos, None);
                }
            }
            None => {
                if let Some((sis, aviso)) = inferir_generico(&arq, &ext) {
                    adicionar(
                        &arq,
                        sis,
                        titulo_de(&arq),
                        achados,
                        vistos,
                        avisos,
                        aviso,
                    );
                }
            }
        }
    }
}

fn listar_pasta_sistema(
    dir: &Path,
    sistema: Sistema,
    achados: &mut Vec<Jogo>,
    vistos: &mut Vec<PathBuf>,
    avisos: &mut Vec<String>,
) {
    if !dir.is_dir() {
        return;
    }
    if sistema == Sistema::Scummvm {
        for arq in arquivos(dir) {
            let ext = ext_minuscula(&arq);
            if matches!(ext.as_str(), "scummvm" | "scumm") {
                adicionar(&arq, sistema, titulo_de(&arq), achados, vistos, avisos, None);
            }
        }
        for sub in subpastas(dir) {
            if sub.join("metadata.json").exists() {
                continue;
            }
            if tem_dados_scummvm(&sub) {
                adicionar(&sub, sistema, titulo_de(&sub), achados, vistos, avisos, None);
            }
        }
        return;
    }
    listar_arquivos(dir, Some(sistema), achados, vistos, avisos);
    for sub in subpastas(dir) {
        if sub.join("metadata.json").exists() {
            continue;
        }
        listar_arquivos(&sub, Some(sistema), achados, vistos, avisos);
    }
}

fn listar_games(
    games: &Path,
    achados: &mut Vec<Jogo>,
    vistos: &mut Vec<PathBuf>,
    avisos: &mut Vec<String>,
) {
    if !games.is_dir() {
        return;
    }
    listar_arquivos(games, None, achados, vistos, avisos);
    for sub in subpastas(games) {
        if sub.join("metadata.json").exists() {
            continue;
        }
        if tem_dados_scummvm(&sub) {
            adicionar(
                &sub,
                Sistema::Scummvm,
                titulo_de(&sub),
                achados,
                vistos,
                avisos,
                None,
            );
        }
        listar_arquivos(&sub, None, achados, vistos, avisos);
    }
}

fn listar(raiz_usuario: &Path, raiz_psp: &Path) -> (Vec<Jogo>, Vec<String>) {
    let mut achados = Vec::new();
    let mut vistos = Vec::new();
    let mut avisos = Vec::new();

    for sistema in Sistema::TODOS {
        for pasta in sistema.pastas_em_roms() {
            let dir = raiz_usuario.join("roms").join(pasta);
            listar_pasta_sistema(&dir, *sistema, &mut achados, &mut vistos, &mut avisos);
        }
    }
    listar_pasta_sistema(
        &raiz_psp.join("jogos"),
        Sistema::Psp,
        &mut achados,
        &mut vistos,
        &mut avisos,
    );
    listar_games(
        &raiz_usuario.join("games"),
        &mut achados,
        &mut vistos,
        &mut avisos,
    );
    (achados, avisos)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(nome: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "giochi-roms-{nome}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp");
        dir
    }

    struct Ambiente {
        raiz: PathBuf,
        ra: PathBuf,
        psp: PathBuf,
        bin: PathBuf,
    }

    fn ambiente(nome: &str) -> Ambiente {
        let raiz = temp(nome);
        let ra = raiz.join("retroarch");
        let psp = raiz.join("ppsspp");
        let bin = raiz.join("bin");
        fs::create_dir_all(ra.join("bin")).unwrap();
        fs::write(ra.join("bin/retroarch"), "#!/bin/sh\n").unwrap();
        fs::write(ra.join("bin/retroarch.cfg"), "video_driver = \"glcore\"\n").unwrap();
        fs::create_dir_all(ra.join("cores")).unwrap();
        for core in [
            "parallel_n64_gles_libretro.so",
            "melonds_libretro.so",
            "fceumm_libretro.so",
            "mgba_libretro.so",
            "genesis_plus_gx_libretro.so",
            "flycast_gles_libretro.so",
            "scummvm_libretro.so",
            "pcsx2_libretro.so",
            "azahar_libretro.so",
        ] {
            fs::write(ra.join("cores").join(core), "ELF").unwrap();
        }
        fs::create_dir_all(psp.join("bin")).unwrap();
        fs::write(psp.join("bin/PPSSPPSDL"), "#!/bin/sh\n").unwrap();
        fs::create_dir_all(psp.join("assets")).unwrap();
        fs::write(psp.join("assets/Roboto-Regular.ttf"), b"f").unwrap();
        fs::create_dir_all(&bin).unwrap();
        for w in [
            "giochi-retro",
            "giochi-psp",
            "giochi-ds",
            "giochi-dc",
            "giochi-scummvm",
            "giochi-ps2",
            "giochi-3ds",
        ] {
            fs::write(bin.join(w), "#!/bin/sh\n").unwrap();
        }
        Ambiente { raiz, ra, psp, bin }
    }

    fn plantar_rom(raiz: &Path, rel: &str) -> PathBuf {
        let p = raiz.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, b"rom").unwrap();
        p
    }

    #[test]
    fn roms_dos_sistemas_viram_cartoes_kind_game() {
        let amb = ambiente("sistemas");
        plantar_rom(&amb.raiz, "roms/nes/mario.nes");
        plantar_rom(&amb.raiz, "roms/gba/pokemon.gba");
        plantar_rom(&amb.raiz, "roms/megadrive/sonic.md");
        plantar_rom(&amb.raiz, "roms/n64/zeldinha.z64");
        plantar_rom(&amb.raiz, "roms/ds/chrono.nds");
        plantar_rom(&amb.raiz, "roms/dreamcast/crazy.gdi");
        plantar_rom(&amb.raiz, "roms/ps2/shadow.iso");
        plantar_rom(&amb.raiz, "roms/3ds/homebrew.3dsx");
        plantar_rom(&amb.raiz, "ppsspp/jogos/mhp3rd.iso");
        plantar_rom(&amb.raiz, "roms/scummvm/bass/sky.dsk");
        // BIOS do PS2 para o cartão de PS2 existir.
        let bios = bios_ps2_dir(&amb.ra);
        fs::create_dir_all(&bios).unwrap();
        fs::write(bios.join("SCPH-70004.bin"), b"bios").unwrap();

        let destino = amb.raiz.join("games");
        let rel = sincronizar(&amb.raiz, &amb.ra, &amb.psp, &amb.bin, &destino);
        assert_eq!(rel.jogos, 10, "{rel:?}");
        assert_eq!(rel.criados, 10, "{rel:?}");
        assert_eq!(rel.ignorados, 0, "{rel:?}");
        assert_eq!(rel.avisos, Vec::<String>::new());

        let casos = [
            ("rom-nes-mario", "NES", "fceumm_libretro.so", "roms/nes/mario.nes"),
            ("rom-gba-pokemon", "Game Boy Advance", "mgba_libretro.so", "roms/gba/pokemon.gba"),
            ("rom-megadrive-sonic", "Mega Drive", "genesis_plus_gx_libretro.so", "roms/megadrive/sonic.md"),
            ("rom-n64-zeldinha", "Nintendo 64", "parallel_n64_gles_libretro.so", "roms/n64/zeldinha.z64"),
            ("rom-nds-chrono", "Nintendo DS", "giochi-ds", "roms/ds/chrono.nds"),
            ("rom-dc-crazy", "Dreamcast", "giochi-dc", "roms/dreamcast/crazy.gdi"),
            ("rom-ps2-shadow", "PlayStation 2", "giochi-ps2", "roms/ps2/shadow.iso"),
            ("rom-3ds-homebrew", "Nintendo 3DS", "giochi-3ds", "roms/3ds/homebrew.3dsx"),
            ("rom-psp-mhp3rd", "PSP", "giochi-psp", "ppsspp/jogos/mhp3rd.iso"),
            ("rom-scummvm-bass", "ScummVM", "giochi-scummvm", "roms/scummvm/bass"),
        ];
        for (slug, categoria, esperado, origem) in casos {
            let dir = destino.join(slug);
            let meta: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(dir.join("metadata.json")).unwrap()).unwrap();
            assert_eq!(meta["kind"], "game", "{slug}");
            assert_eq!(meta["category"], categoria, "{slug}");
            assert_eq!(meta["entrypoint"], format!("bin/{slug}"), "{slug}");
            assert_eq!(meta["title"], slug.strip_prefix("rom-").unwrap().split_once('-').unwrap().1, "{slug}");
            let script = fs::read_to_string(dir.join("bin").join(slug)).unwrap();
            if !script.contains(&amb.bin.join("giochi-psp").display().to_string()) {
                assert!(
                    script.contains(&amb.bin.join("giochi-retro").display().to_string()),
                    "{slug}: {script}"
                );
            }
            assert!(script.contains("--controle"), "{slug}: {script}");
            assert!(script.contains(esperado), "{slug}: {script}");
            assert!(script.contains(&amb.raiz.join(origem).display().to_string()), "{slug}: {script}");
            assert!(dir.join(MARCA).is_file(), "{slug}");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let modo = fs::metadata(dir.join("bin").join(slug)).unwrap().permissions().mode() & 0o777;
                assert_eq!(modo, 0o755, "{slug} sem +x");
            }
            let png = fs::read(dir.join("capa.png")).unwrap();
            assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
            assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), 320);
        }
        // Sem NDS/PS2, o script de NDS chama o wrapper e o de NES chama o
        // giochi-retro com o core.
        let nes = fs::read_to_string(destino.join("rom-nes-mario/bin/rom-nes-mario")).unwrap();
        assert!(nes.contains("--rodar \"$RAIZ/cores/fceumm_libretro.so\""), "{nes}");
        let nds = fs::read_to_string(destino.join("rom-nds-chrono/bin/rom-nds-chrono")).unwrap();
        assert!(nds.contains("giochi-ds' --rodar"), "{nds}");

        // Segunda rodada: nada muda.
        let denovo = sincronizar(&amb.raiz, &amb.ra, &amb.psp, &amb.bin, &destino);
        assert_eq!(denovo.criados, 0, "{denovo:?}");
        assert_eq!(denovo.atualizados, 0, "{denovo:?}");
        assert_eq!(denovo.iguais, 10, "{denovo:?}");
        let _ = fs::remove_dir_all(&amb.raiz);
    }

    #[test]
    fn games_classifica_por_extensao_e_respeita_cartoes_e_scummvm() {
        let amb = ambiente("games");
        plantar_rom(&amb.raiz, "games/solitario.nes");
        plantar_rom(&amb.raiz, "games/pack/forza.gdi");
        plantar_rom(&amb.raiz, "games/ps2/shadow.iso");
        plantar_rom(&amb.raiz, "games/bass/sky.dsk");
        let bios = bios_ps2_dir(&amb.ra);
        fs::create_dir_all(&bios).unwrap();
        fs::write(bios.join("SCPH-70004.bin"), b"bios").unwrap();
        // Cartão existente (metadata.json) não pode ser varrido como pasta de jogo.
        fs::create_dir_all(amb.raiz.join("games/app-qualquer/bin")).unwrap();
        fs::write(amb.raiz.join("games/app-qualquer/metadata.json"), "{}").unwrap();
        fs::write(amb.raiz.join("games/app-qualquer/ignorado.nes"), b"x").unwrap();
        plantar_rom(&amb.raiz, "games/pack2/nao-e-rom.jar");

        let destino = amb.raiz.join("games");
        let rel = sincronizar(&amb.raiz, &amb.ra, &amb.psp, &amb.bin, &destino);
        assert_eq!(rel.jogos, 4, "{rel:?}");
        assert!(destino.join("rom-nes-solitario").is_dir());
        assert!(destino.join("rom-dc-forza").is_dir());
        assert!(destino.join("rom-ps2-shadow").is_dir());
        assert!(destino.join("rom-scummvm-bass").is_dir());
        assert!(!destino.join("rom-nes-ignorado").exists());
        assert!(!destino.join("app-qualquer/rom-nes-ignorado").exists());

        // Reprocessar com os cartões já em `games` não cria cartão dos cartões.
        let denovo = sincronizar(&amb.raiz, &amb.ra, &amb.psp, &amb.bin, &destino);
        assert_eq!(denovo.criados, 0, "{denovo:?}");
        assert_eq!(denovo.iguais, 4, "{denovo:?}");
        let _ = fs::remove_dir_all(&amb.raiz);
    }

    #[test]
    fn sem_core_ou_wrapper_ignora_e_poda_cartao_antigo() {
        let amb = ambiente("poda");
        plantar_rom(&amb.raiz, "roms/nes/mario.nes");
        plantar_rom(&amb.raiz, "roms/gba/pokemon.gba");
        let destino = amb.raiz.join("games");
        let rel = sincronizar(&amb.raiz, &amb.ra, &amb.psp, &amb.bin, &destino);
        assert_eq!(rel.criados, 2, "{rel:?}");
        assert!(destino.join("rom-nes-mario").is_dir());
        assert!(destino.join("rom-gba-pokemon").is_dir());

        // Pasta alheia sem marca nunca é podada.
        let alheia = destino.join("meu-app");
        fs::create_dir_all(&alheia).unwrap();
        fs::write(alheia.join("dono.txt"), "x").unwrap();

        // Remove o core de GBA: só o cartão de GBA sai (e o aviso explica).
        fs::remove_file(amb.ra.join("cores/mgba_libretro.so")).unwrap();
        let rel = sincronizar(&amb.raiz, &amb.ra, &amb.psp, &amb.bin, &destino);
        assert_eq!(rel.removidos, 1, "{rel:?}");
        assert_eq!(rel.ignorados, 1, "{rel:?}");
        assert!(!destino.join("rom-gba-pokemon").exists());
        assert!(destino.join("rom-nes-mario").is_dir());
        assert!(rel.avisos.iter().any(|a| a.contains("core ausente")), "{:?}", rel.avisos);

        // Remove o wrapper giochi-retro: o cartão de NES também sai.
        fs::remove_file(amb.bin.join("giochi-retro")).unwrap();
        let rel = sincronizar(&amb.raiz, &amb.ra, &amb.psp, &amb.bin, &destino);
        assert_eq!(rel.removidos, 1, "{rel:?}");
        assert_eq!(rel.ignorados, 2, "{rel:?}");
        assert!(!destino.join("rom-nes-mario").exists());
        assert!(alheia.is_dir());

        let _ = fs::remove_dir_all(&amb.raiz);
    }

    #[test]
    fn ps2_sem_bios_nao_vira_cartao_e_avisa() {
        let amb = ambiente("ps2");
        plantar_rom(&amb.raiz, "roms/ps2/shadow.iso");
        let destino = amb.raiz.join("games");
        let rel = sincronizar(&amb.raiz, &amb.ra, &amb.psp, &amb.bin, &destino);
        assert_eq!(rel.criados, 0, "{rel:?}");
        assert_eq!(rel.ignorados, 1, "{rel:?}");
        assert!(!destino.join("rom-ps2-shadow").exists());
        assert!(
            rel.avisos.iter().any(|a| a.contains("BIOS do PS2 ausente")),
            "{:?}",
            rel.avisos
        );

        let bios = bios_ps2_dir(&amb.ra);
        fs::create_dir_all(&bios).unwrap();
        fs::write(bios.join("SCPH-70004.bin"), b"bios").unwrap();
        let rel = sincronizar(&amb.raiz, &amb.ra, &amb.psp, &amb.bin, &destino);
        assert_eq!(rel.criados, 1, "{rel:?}");
        assert!(destino.join("rom-ps2-shadow").is_dir());
        let _ = fs::remove_dir_all(&amb.raiz);
    }

    #[test]
    fn ppsspp_sem_assets_nao_cria_cartao_de_psp() {
        let amb = ambiente("psp");
        plantar_rom(&amb.raiz, "ppsspp/jogos/jogo.iso");
        fs::remove_dir_all(amb.psp.join("assets")).unwrap();
        let destino = amb.raiz.join("games");
        let rel = sincronizar(&amb.raiz, &amb.ra, &amb.psp, &amb.bin, &destino);
        assert_eq!(rel.criados, 0, "{rel:?}");
        assert_eq!(rel.ignorados, 1, "{rel:?}");
        assert!(rel.avisos.iter().any(|a| a.contains("assets")), "{:?}", rel.avisos);
        let _ = fs::remove_dir_all(&amb.raiz);
    }

    #[test]
    fn apostrofo_e_espaco_no_caminho_sao_escapados() {
        let amb = ambiente("apostrofo");
        plantar_rom(&amb.raiz, "roms/nes/bob's game.nes");
        let destino = amb.raiz.join("games");
        let rel = sincronizar(&amb.raiz, &amb.ra, &amb.psp, &amb.bin, &destino);
        assert_eq!(rel.criados, 1, "{rel:?}");
        let script = fs::read_to_string(destino.join("rom-nes-bob-s-game/bin/rom-nes-bob-s-game")).unwrap();
        assert!(script.contains("bob'\\''s game.nes"), "{script}");
        assert!(script.contains(&format!("--rodar \"$RAIZ/cores/fceumm_libretro.so\" '{}'", amb.raiz.join("roms/nes/bob'\\''s game.nes").display())), "{script}");
        let _ = fs::remove_dir_all(&amb.raiz);
    }

    #[cfg(unix)]
    #[test]
    fn script_executado_chama_wrapper_com_rom_e_controle() {
        use std::os::unix::fs::PermissionsExt;
        let amb = ambiente("executa");
        plantar_rom(&amb.raiz, "roms/nes/bob's game.nes");
        plantar_rom(&amb.raiz, "roms/ds/chrono.nds");

        let chamadas = amb.raiz.join("chamadas.txt");
        for w in ["giochi-retro", "giochi-ds"] {
            let caminho = amb.bin.join(w);
            let script = format!(
                "#!/bin/sh\nprintf '%s\n' \"$*\" >> '{}'\n",
                chamadas.display()
            );
            fs::write(&caminho, script).unwrap();
            fs::set_permissions(&caminho, fs::Permissions::from_mode(0o755)).unwrap();
        }

        let destino = amb.raiz.join("games");
        let rel = sincronizar(&amb.raiz, &amb.ra, &amb.psp, &amb.bin, &destino);
        assert_eq!(rel.criados, 2, "{rel:?}");

        let nes = std::process::Command::new(destino.join("rom-nes-bob-s-game/bin/rom-nes-bob-s-game"))
            .env("GIOCHI_RETROARCH_DIR", &amb.ra)
            .output()
            .expect("executar cartão de NES");
        assert!(nes.status.success(), "{:?}", nes.stderr);
        let nds = std::process::Command::new(destino.join("rom-nds-chrono/bin/rom-nds-chrono"))
            .env("GIOCHI_RETROARCH_DIR", &amb.ra)
            .output()
            .expect("executar cartão de NDS");
        assert!(nds.status.success(), "{:?}", nds.stderr);

        let texto = fs::read_to_string(&chamadas).expect("chamadas");
        assert!(texto.contains("--controle"), "{texto}");
        assert!(
            texto.contains(&format!(
                "--rodar {}/cores/fceumm_libretro.so {}",
                amb.ra.display(),
                amb.raiz.join("roms/nes/bob's game.nes").display()
            )),
            "o caminho com espaço e apóstrofo chegou quebrado: {texto}"
        );
        assert!(
            texto.contains(&format!("--rodar {}", amb.raiz.join("roms/ds/chrono.nds").display())),
            "{texto}"
        );
        let _ = fs::remove_dir_all(&amb.raiz);
    }

    #[test]
    fn extensao_ambigua_em_games_vira_dreamcast_com_aviso() {
        let amb = ambiente("ambiguo");
        plantar_rom(&amb.raiz, "games/jogo.chd");
        // Pasta com .gdi presente => Dreamcast sem aviso.
        plantar_rom(&amb.raiz, "games/pack/forza.cue");
        plantar_rom(&amb.raiz, "games/pack/forza.gdi");
        // Nome com ps2 => PS2.
        plantar_rom(&amb.raiz, "games/ps2-shadow.cue");
        let bios = bios_ps2_dir(&amb.ra);
        fs::create_dir_all(&bios).unwrap();
        fs::write(bios.join("SCPH-70004.bin"), b"bios").unwrap();
        let destino = amb.raiz.join("games");
        let rel = sincronizar(&amb.raiz, &amb.ra, &amb.psp, &amb.bin, &destino);
        assert!(destino.join("rom-dc-jogo").is_dir(), "{rel:?}");
        assert!(destino.join("rom-dc-forza").is_dir(), "{rel:?}");
        assert!(destino.join("rom-ps2-ps2-shadow").is_dir(), "{rel:?}");
        assert!(
            rel.avisos.iter().any(|a| a.contains("ambígua") && a.contains("/user/roms/ps2")),
            "{:?}",
            rel.avisos
        );
        let _ = fs::remove_dir_all(&amb.raiz);
    }

    #[test]
    fn raizes_de_observacao_incluem_roms_games_e_ppsspp() {
        let amb = ambiente("observacao");
        plantar_rom(&amb.raiz, "roms/nes/mario.nes");
        plantar_rom(&amb.raiz, "games/pack/forza.gdi");
        plantar_rom(&amb.raiz, "ppsspp/jogos/jogo.iso");
        fs::create_dir_all(amb.raiz.join("games/cartao")).unwrap();
        fs::write(amb.raiz.join("games/cartao/metadata.json"), "{}").unwrap();

        let raizes = raizes_de_observacao_de(&amb.raiz, &amb.psp);
        let contem = |p: PathBuf| raizes.contains(&p.to_string_lossy().into_owned());
        assert!(contem(amb.raiz.join("games")));
        assert!(contem(amb.raiz.join("games/pack")));
        assert!(!contem(amb.raiz.join("games/cartao")), "cartão não precisa ser observado");
        assert!(contem(amb.raiz.join("roms/nes")));
        assert!(contem(amb.raiz.join("roms/gba")), "pasta que ainda não existe também é observada");
        assert!(contem(amb.raiz.join("ppsspp/jogos")));
        let _ = fs::remove_dir_all(&amb.raiz);
    }
}

