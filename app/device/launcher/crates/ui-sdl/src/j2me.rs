//! Jogos Java ME (.jar / .jad) em `/user/games` viram cartões na aba Jogos.
//!
//! ## Por que isto existe
//!
//! O Giochi System suporta J2ME desde 29/12/2026 (`giochi-j2me` +
//! FreeJ2ME em `/user`, ver `GIOCHI-SYSTEM/docs/j2me.md`). Os jogos são
//! **arquivos avulsos** (`*.jar`, ou `*.jad` que aponta o `.jar`) em
//! `/user/games`, `/user/roms/j2me` ou `/user/j2me` — e o launcher detecta
//! **pastas com `metadata.json`**. Sem esta ponte a lista de jogos mostraria
//! tudo menos os jogos de celular.
//!
//! O padrão é o mesmo de [`crate::emuladores`] e [`crate::portmaster`]: o
//! launcher materializa em `/user/games/<slug>/` um cartão com `metadata.json`
//! (`kind: game`, `category: J2ME`), o script `bin/<slug>` e a marca
//! [`MARCA`]. A pasta do cartão é reescrita só quando muda e podada quando o
//! arquivo de origem some.
//!
//! ## O que este módulo **não** faz
//!
//! - Não instala o emulador: quem o instala é o programa de PC
//!   (`giochi-store emuladores --id j2me` / `aparelho.sh emulador j2me`).
// - Não lê o `.jad`: quem resolve o `MIDlet-Jar-URL` (relativo, absoluto,
//!   `file://`) e delega o DRM ao `giochi-retro` é o `giochi-j2me --rodar`.
//   O cartão só empacota o caminho absoluto do arquivo.
// - Não toca em diretório que não tenha a marca; um cartão de outro origem no
//   mesmo caminho é preservado e o aviso vai para o log.

use std::fs;
use std::path::{Path, PathBuf};

/// Marca do diretório criado por este módulo. Só o que tem esta marca é podado.
const MARCA: &str = ".giochi-j2me";

/// Caminho do wrapper do Giochi System, com sobreposição por ambiente.
pub fn caminho_j2me() -> PathBuf {
    match std::env::var("GIOCHI_J2ME_BIN") {
        Ok(v) if !v.trim().is_empty() => PathBuf::from(v),
        _ => PathBuf::from("/usr/bin/giochi-j2me"),
    }
}

/// Raiz dos cartões gerados. Fica em `/user/games` porque o `kind` é `game` —
/// o detector o classificaria fora do lugar em `/user/apps`.
pub fn raiz_cartoes() -> PathBuf {
    match std::env::var("GIOCHI_J2ME_CARDS") {
        Ok(v) if !v.trim().is_empty() => PathBuf::from(v),
        _ => PathBuf::from("/user/games"),
    }
}

/// Raízes onde o `giochi-j2me --jogos` procura (com um nível de subpasta).
///
/// `GIOCHI_J2ME_DIRS` (separado por `:`) sobrepõe as três — existe para os
/// testes no PC, onde `/user/games` não existe.
pub fn raizes_de_jogos() -> Vec<PathBuf> {
    match std::env::var("GIOCHI_J2ME_DIRS") {
        Ok(v) if !v.trim().is_empty() => v
            .split(':')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(PathBuf::from)
            .collect(),
        _ => vec![
            PathBuf::from("/user/games"),
            PathBuf::from("/user/roms/j2me"),
            PathBuf::from("/user/j2me"),
        ],
    }
}

/// Marcador de que o core FreeJ2ME está instalado em `/user/retroarch/cores`.
///
/// O cartão só é criado/ mantido quando o core está presente: um cartão que
/// aparece e morre com "core ausente" é o "cartão que aparece e não abre" que
/// a detecção existe para evitar.
pub fn core_instalado() -> PathBuf {
    crate::emuladores::raiz_retroarch()
        .join("cores")
        .join("freej2me_libretro.so")
}

/// Sincroniza com os caminhos padrão (e as sobreposições de ambiente).
pub fn sincronizar_padrao() -> Relatorio {
    sincronizar(
        &raizes_de_jogos(),
        &raiz_cartoes(),
        &caminho_j2me(),
        &core_instalado(),
    )
}

/// Raízes que a assinatura barata do catálogo precisa observar.
pub fn raizes_de_observacao() -> Vec<String> {
    raizes_de_jogos()
        .into_iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

/// Um arquivo J2ME encontrado no disco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jogo {
    /// Caminho absoluto do `.jar` ou `.jad`.
    pub origem: PathBuf,
    /// Título mostrado no cartão (nome do arquivo sem extensão).
    pub titulo: String,
}

/// O que a sincronização fez, para o log e para os testes.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Relatorio {
    pub jogos: usize,
    pub criados: usize,
    pub atualizados: usize,
    pub iguais: usize,
    pub removidos: usize,
    pub avisos: Vec<String>,
}

impl Relatorio {
    /// Uma linha para o log, ou `None` quando não há jogo nem o que dizer.
    pub fn resumo(&self) -> Option<String> {
        if self.jogos == 0 && self.removidos == 0 {
            return None;
        }
        Some(format!(
            "j2me: {} jogo(s) .jar/.jad — {} cartão(ões) ({} novo(s), {} atualizado(s), {} igual(es), {} removido(s))",
            self.jogos,
            self.jogos,
            self.criados,
            self.atualizados,
            self.iguais,
            self.removidos
        ))
    }
}

/// Sincroniza os `.jar`/`.jad` das raízes para cartões em `destino`.
///
/// `bin` é o caminho do `giochi-j2me` que o script chama; `core` é o marcador
/// do core FreeJ2ME (sem ele, nada é criado e os cartões antigos saem).
pub fn sincronizar(raizes: &[PathBuf], destino: &Path, bin: &Path, core: &Path) -> Relatorio {
    let mut rel = Relatorio::default();
    let mut vivos: Vec<String> = Vec::new();
    if !core.is_file() {
        podar(destino, &vivos, &mut rel);
        return rel;
    }
    let mut jogos = listar(raizes);
    rel.jogos = jogos.len();
    jogos.sort_by(|a, b| a.origem.cmp(&b.origem));

    let mut usados: Vec<String> = Vec::new();
    for jogo in &jogos {
        let mut slug = slug_de(&jogo.titulo);
        let mut n = 2;
        while usados.contains(&slug) {
            slug = format!("{}-{n}", slug_de(&jogo.titulo));
            n += 1;
        }
        usados.push(slug.clone());
        vivos.push(jogo.origem.to_string_lossy().into_owned());
        sincronizar_cartao(destino, jogo, &slug, bin, &mut rel);
    }
    podar(destino, &vivos, &mut rel);
    rel
}

/// Lista os `.jar`/`.jad` das raízes, um nível de subpasta, sem duplicar o
/// par `jogo.jar` + `jogo.jad` de mesmo nome (o mesmo critério do
/// `giochi-j2me --jogos`).
fn listar(raizes: &[PathBuf]) -> Vec<Jogo> {
    let mut achados = Vec::new();
    let mut vistos: Vec<PathBuf> = Vec::new();
    for raiz in raizes {
        if !raiz.is_dir() {
            continue;
        }
        listar_pasta(raiz, &mut achados, &mut vistos);
        let Ok(entradas) = fs::read_dir(raiz) else {
            continue;
        };
        let mut subpastas: Vec<PathBuf> = entradas
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .filter(|p| !p.join(MARCA).exists() && !p.join("metadata.json").exists())
            .collect();
        subpastas.sort();
        for sub in subpastas {
            listar_pasta(&sub, &mut achados, &mut vistos);
        }
    }
    achados
}

fn listar_pasta(dir: &Path, achados: &mut Vec<Jogo>, vistos: &mut Vec<PathBuf>) {
    let Ok(entradas) = fs::read_dir(dir) else {
        return;
    };
    let mut arquivos: Vec<PathBuf> = entradas.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    arquivos.sort();
    for arq in &arquivos {
        let ext = arq
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if ext != "jar" && ext != "jad" {
            continue;
        }
        if ext == "jad" && tem_jar_irmao(arq) {
            continue;
        }
        if vistos.contains(arq) {
            continue;
        }
        vistos.push(arq.clone());
        let titulo = arq
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("jogo")
            .trim()
            .to_string();
        achados.push(Jogo {
            origem: arq.clone(),
            titulo: if titulo.is_empty() { "jogo".into() } else { titulo },
        });
    }
}

fn tem_jar_irmao(jad: &Path) -> bool {
    let Some(stem) = jad.file_stem().and_then(|s| s.to_str()) else {
        return false;
    };
    let dir = jad.parent().unwrap_or(Path::new("."));
    dir.join(format!("{stem}.jar")).is_file() || dir.join(format!("{stem}.JAR")).is_file()
}

fn slug_de(titulo: &str) -> String {
    let mut base = String::from("j2me-");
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
    if base == "j2me-" || base.is_empty() {
        base.push_str("jogo");
    }
    base
}

fn sincronizar_cartao(destino: &Path, jogo: &Jogo, slug: &str, bin: &Path, rel: &mut Relatorio) {
    let dir = destino.join(slug);
    let marca = dir.join(MARCA);
    let origem = jogo.origem.to_string_lossy().into_owned();
    if dir.exists() && !marca.exists() {
        rel.avisos.push(format!(
            "{} já existe e não veio dos cartões J2ME; pulando {}",
            dir.display(),
            jogo.titulo
        ));
        return;
    }
    if let Ok(anterior) = fs::read_to_string(&marca) {
        if anterior.trim() != origem {
            rel.avisos.push(format!(
                "{} pertence a {} (marca); pulando {}",
                dir.display(),
                anterior.trim(),
                jogo.titulo
            ));
            return;
        }
    }

    let script = dir.join("bin").join(slug);
    let metadados = dir.join("metadata.json");
    let existia = metadados.is_file();
    let mut mudou = false;

    match escrever(&script, &script_de(jogo, bin)) {
        Ok(m) => mudou |= m,
        Err(e) => {
            rel.avisos.push(format!("não consegui escrever {}: {e}", script.display()));
            return;
        }
    }
    if let Err(e) = dar_execucao(&script) {
        rel.avisos.push(format!("não consegui dar +x em {}: {e}", script.display()));
    }
    match escrever(&metadados, &metadata_de(jogo, slug)) {
        Ok(m) => mudou |= m,
        Err(e) => {
            rel.avisos
                .push(format!("não consegui escrever {}: {e}", metadados.display()));
            return;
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

fn script_de(jogo: &Jogo, bin: &Path) -> String {
    let titulo = jogo.titulo.replace(['\n', '\r'], " ");
    let bin = bin.to_string_lossy().replace('\'', "'\\''");
    let origem = jogo.origem.to_string_lossy().replace('\'', "'\\''");
    format!(
        r#"#!/bin/sh
# Gerado pelo launcher do Giochi — jogo Java ME ({titulo}).
#
# O arquivo original ({origem}) é executado pelo giochi-j2me do Giochi System,
# que resolve o MIDlet-Jar-URL quando o arquivo é .jad e delega o DRM exclusivo
# ao giochi-retro. Este cartão só o chama.
#
# Não edite: este arquivo é reescrito quando o jogo muda.
exec '{bin}' --rodar '{origem}' "$@"
"#,
        titulo = titulo,
        bin = bin,
        origem = origem,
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
        "category": "J2ME",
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

#[cfg(unix)]
fn dar_execucao(caminho: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let atual = fs::metadata(caminho).map_err(|e| e.to_string())?.permissions();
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
        if !dir.is_dir() {
            continue;
        }
        let Ok(origem) = fs::read_to_string(dir.join(MARCA)) else {
            continue;
        };
        let origem = origem.trim();
        if vivos.iter().any(|v| v == origem) {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(nome: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "giochi-j2me-{nome}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp");
        dir
    }

    fn plantar_core(dir: &Path) -> PathBuf {
        let core = dir.join("freej2me_libretro.so");
        fs::create_dir_all(dir).unwrap();
        fs::write(&core, "so").unwrap();
        core
    }

    #[test]
    fn jar_e_jad_viram_cartoes_kind_game() {
        let dir = temp("cartoes");
        let jogos = dir.join("games");
        let destino = dir.join("games");
        fs::create_dir_all(&jogos).unwrap();
        fs::write(jogos.join("spacewar.jar"), "jar").unwrap();
        fs::write(jogos.join("spacewar.jad"), "MIDlet-Jar-URL: spacewar.jar\n").unwrap();
        fs::write(jogos.join("puzzle.jar"), "jar").unwrap();
        fs::write(jogos.join("puzzle.jad"), "MIDlet-Jar-URL: outer.jar\n").unwrap();
        let core = plantar_core(&dir.join("core"));

        let rel = sincronizar(std::slice::from_ref(&jogos), &destino, Path::new("/usr/bin/giochi-j2me"), &core);
        // spacewar.jar + puzzle.jar + puzzle.jad (sem puzzle.jar? tem — espera: o
        // critério do giochi-j2me é `jogo.jar` + `jogo.jad` de MESMO nome: então
        // puzzle.jad com puzzle.jar de mesmo nome também é pulado).
        assert_eq!(rel.jogos, 2, "o par jogo.jar + jogo.jad não duplica");
        assert_eq!(rel.criados, 2);
        assert_eq!(rel.avisos, Vec::<String>::new());

        let card = destino.join("j2me-spacewar");
        let meta: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(card.join("metadata.json")).unwrap()).unwrap();
        assert_eq!(meta["kind"], "game");
        assert_eq!(meta["category"], "J2ME");
        assert_eq!(meta["entrypoint"], "bin/j2me-spacewar");
        assert_eq!(meta["title"], "spacewar");
        let script = fs::read_to_string(card.join("bin/j2me-spacewar")).unwrap();
        assert!(script.contains("exec '/usr/bin/giochi-j2me' --rodar '"));
        assert!(script.contains("spacewar.jar"));
        assert!(card.join(MARCA).is_file());
        // Segunda rodada não reescreve nada.
        let rel2 = sincronizar(std::slice::from_ref(&jogos), &destino, Path::new("/usr/bin/giochi-j2me"), &core);
        assert_eq!(rel2.iguais, 2);
        assert_eq!(rel2.criados, 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn jed_sem_jar_de_mesmo_nome_e_listado_e_jad_de_outro_nome_tambem() {
        let dir = temp("jad");
        let jogos = dir.join("games");
        fs::create_dir_all(&jogos).unwrap();
        fs::write(jogos.join("so.jad"), "MIDlet-Jar-URL: so_do_disco.jar\n").unwrap();
        fs::write(jogos.join("so_do_disco.jar"), "jar").unwrap();
        fs::write(jogos.join("outro.jar"), "jar").unwrap();
        let core = plantar_core(&dir.join("core"));
        let destino = dir.join("dest");
        let rel = sincronizar(&[jogos], &destino, Path::new("/usr/bin/giochi-j2me"), &core);
        assert_eq!(rel.jogos, 3, "so.jad, so_do_disco.jar e outro.jar");
        assert!(destino.join("j2me-so/bin/j2me-so").is_file());
        let script = fs::read_to_string(destino.join("j2me-so/bin/j2me-so")).unwrap();
        assert!(script.contains("so.jad"), "o cartão entrega o .jad ao wrapper");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sem_o_core_nenhum_cartao_e_criado_e_os_antigos_saem() {
        let dir = temp("sem-core");
        let jogos = dir.join("games");
        fs::create_dir_all(&jogos).unwrap();
        fs::write(jogos.join("a.jar"), "jar").unwrap();
        let core = plantar_core(&dir.join("core"));
        let destino = dir.join("dest");
        let rel = sincronizar(std::slice::from_ref(&jogos), &destino, Path::new("/usr/bin/giochi-j2me"), &core);
        assert_eq!(rel.criados, 1);
        let rel = sincronizar(&[jogos], &destino, Path::new("/usr/bin/giochi-j2me"), &dir.join("ausente"));
        assert_eq!(rel.jogos, 0);
        assert_eq!(rel.removidos, 1);
        assert!(!destino.join("j2me-a").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn jogo_removido_poda_o_cartao_e_diretorio_estranho_e_preservado() {
        let dir = temp("poda");
        let jogos = dir.join("games");
        fs::create_dir_all(&jogos).unwrap();
        fs::write(jogos.join("a.jar"), "jar").unwrap();
        let core = plantar_core(&dir.join("core"));
        let destino = dir.join("dest");
        sincronizar(std::slice::from_ref(&jogos), &destino, Path::new("/usr/bin/giochi-j2me"), &core);
        assert!(destino.join("j2me-a").is_dir());
        fs::remove_file(jogos.join("a.jar")).unwrap();
        let rel = sincronizar(std::slice::from_ref(&jogos), &destino, Path::new("/usr/bin/giochi-j2me"), &core);
        assert_eq!(rel.removidos, 1);
        assert!(!destino.join("j2me-a").exists());

        // Diretório sem a marca nunca é tocado (mesmo que o nome colida).
        fs::write(jogos.join("b.jar"), "jar").unwrap();
        fs::create_dir_all(destino.join("j2me-b")).unwrap();
        fs::write(destino.join("j2me-b/meu.txt"), "x").unwrap();
        let rel = sincronizar(&[jogos], &destino, Path::new("/usr/bin/giochi-j2me"), &core);
        assert_eq!(rel.avisos.len(), 1);
        assert!(destino.join("j2me-b/meu.txt").is_file());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn subpasta_com_metadata_nao_e_varrida_e_subpasta_comum_e() {
        let dir = temp("sub");
        let jogos = dir.join("games");
        fs::create_dir_all(jogos.join("pacote")).unwrap();
        fs::create_dir_all(jogos.join("meus-jogos")).unwrap();
        fs::write(jogos.join("pacote/metadata.json"), "{}").unwrap();
        fs::write(jogos.join("pacote/interno.jar"), "jar").unwrap();
        fs::write(jogos.join("meus-jogos/sub.jar"), "jar").unwrap();
        let core = plantar_core(&dir.join("core"));
        let destino = dir.join("dest");
        let rel = sincronizar(&[jogos], &destino, Path::new("/usr/bin/giochi-j2me"), &core);
        assert_eq!(rel.jogos, 1);
        assert!(destino.join("j2me-sub/bin/j2me-sub").is_file());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn nome_com_apostrofo_nao_quebra_o_script() {
        let dir = temp("apostrofo");
        let jogos = dir.join("games");
        fs::create_dir_all(&jogos).unwrap();
        fs::write(jogos.join("bob's game.jar"), "jar").unwrap();
        let core = plantar_core(&dir.join("core"));
        let destino = dir.join("dest");
        let rel = sincronizar(&[jogos], &destino, Path::new("/usr/bin/giochi-j2me"), &core);
        assert_eq!(rel.criados, 1);
        let script = fs::read_to_string(destino.join("j2me-bob-s-game/bin/j2me-bob-s-game")).unwrap();
        assert!(script.contains("bob'\\''s game.jar"), "{script}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn raizes_incluem_as_tres_pastas_do_giochi_j2me() {
        // Sem `GIOCHI_J2ME_DIRS` o padrão são as três que o wrapper varre.
        if std::env::var_os("GIOCHI_J2ME_DIRS").is_none() {
            let r = raizes_de_jogos();
            assert_eq!(r.len(), 3);
            assert_eq!(r[0], PathBuf::from("/user/games"));
            assert_eq!(r[1], PathBuf::from("/user/roms/j2me"));
            assert_eq!(r[2], PathBuf::from("/user/j2me"));
        }
    }
}
