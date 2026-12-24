//! Histórico de jogos abertos: alimenta o carrossel da Home.
//!
//! O carrossel mostra os últimos cinco jogos abertos ou os cinco mais jogados
//! (escolha em Config › Aparência). O launcher roda um processo por sessão de
//! jogo, então sem persistência a Home voltaria zerada toda vez que um jogo
//! fecha. O arquivo fica em `/user/.config/giochi/played`, ao lado das outras
//! preferências, em texto separado por tabulação:
//!
//! ```text
//! slug<TAB>ultima_abertura_unix<TAB>aberturas<TAB>segundos
//! ```
//!
//! ## Por que texto e não JSON
//!
//! É a mesma decisão de `preferencias.rs`: um corte de energia no meio da
//! escrita de um JSON deixa o arquivo truncado e o parser inteiro falha. Aqui
//! cada linha é independente — uma linha corrompida é ignorada e as outras
//! continuam valendo.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use giochi_launcher_core::Game;

use crate::catalogo::{Alvo, Catalogo};

/// Caminho do histórico de jogos abertos.
pub const ARQUIVO_HISTORICO: &str = "/user/.config/giochi/played";

/// O que o launcher lembra de um jogo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Estatistica {
    /// Segundos desde a época da última abertura; `0` = nunca aberto.
    pub last_played_at: u64,
    /// Quantas vezes o jogo foi aberto pelo launcher.
    pub play_count: u32,
    /// Tempo total de jogo, em segundos.
    pub seconds: u64,
}

impl Estatistica {
    pub fn horas(&self) -> f32 {
        self.seconds as f32 / 3600.0
    }
}

/// Histórico completo, indexado pelo slug do pacote.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Historico {
    pub itens: BTreeMap<String, Estatistica>,
}

impl Historico {
    pub fn carregar() -> Self {
        // Verificação de quadro no aparelho: o histórico de quem usa o console
        // poderia deixar a Home diferente da referência do PC e reprovar um
        // desenho certo. Com `GIOCHI_SEM_HISTORICO=1` os dois lados caem no
        // mesmo catálogo inicial.
        if let Ok(v) = std::env::var("GIOCHI_SEM_HISTORICO") {
            if matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "sim" | "yes") {
                return Self::default();
            }
        }
        Self::carregar_de(Path::new(ARQUIVO_HISTORICO))
    }

    /// Lê o arquivo tolerando linhas ruins e um arquivo ausente.
    pub fn carregar_de(caminho: &Path) -> Self {
        let Ok(texto) = fs::read_to_string(caminho) else {
            return Self::default();
        };
        Self::do_texto(&texto)
    }

    /// Parser puro — é o que os testes exercitam sem tocar em `/user`.
    pub fn do_texto(texto: &str) -> Self {
        let mut itens = BTreeMap::new();
        for linha in texto.lines() {
            let linha = linha.trim_end_matches('\r');
            if linha.trim().is_empty() || linha.trim_start().starts_with('#') {
                continue;
            }
            let mut campos = linha.split('\t');
            let Some(slug) = campos.next() else { continue };
            let slug = slug.trim();
            if slug.is_empty() {
                continue;
            }
            let Some(ultima) = campos.next().and_then(|v| v.trim().parse::<u64>().ok()) else {
                continue;
            };
            let Some(aberturas) = campos.next().and_then(|v| v.trim().parse::<u32>().ok()) else {
                continue;
            };
            let segundos = campos
                .next()
                .and_then(|v| v.trim().parse::<u64>().ok())
                .unwrap_or(0);
            itens.insert(
                slug.to_string(),
                Estatistica {
                    last_played_at: ultima,
                    play_count: aberturas,
                    seconds: segundos,
                },
            );
        }
        Self { itens }
    }

    pub fn salvar(&self) -> Result<(), String> {
        self.salvar_em(Path::new(ARQUIVO_HISTORICO))
    }

    pub fn salvar_em(&self, caminho: &Path) -> Result<(), String> {
        if let Some(dir) = caminho.parent() {
            fs::create_dir_all(dir)
                .map_err(|e| format!("criar {}: {e}", dir.display()))?;
        }
        let mut texto = String::from("# giochi-launcher: slug\tultima_abertura_unix\taberturas\tsegundos\n");
        for (slug, e) in &self.itens {
            texto.push_str(&format!(
                "{slug}\t{}\t{}\t{}\n",
                e.last_played_at, e.play_count, e.seconds
            ));
        }
        let mut tmp: PathBuf = caminho.to_path_buf();
        tmp.set_extension("tmp");
        fs::write(&tmp, texto).map_err(|e| format!("gravar {}: {e}", tmp.display()))?;
        fs::rename(&tmp, caminho)
            .map_err(|e| format!("mover para {}: {e}", caminho.display()))?;
        Ok(())
    }

    pub fn registrar_abertura(&mut self, slug: &str, agora_unix: u64) {
        let e = self.itens.entry(slug.to_string()).or_default();
        e.last_played_at = agora_unix;
        e.play_count = e.play_count.saturating_add(1);
    }

    pub fn registrar_duracao(&mut self, slug: &str, segundos: u64) {
        if segundos == 0 {
            return;
        }
        let e = self.itens.entry(slug.to_string()).or_default();
        e.seconds = e.seconds.saturating_add(segundos);
    }

    /// Copia as estatísticas para os `Game` alinhados com `alvos`.
    pub fn aplicar_em(&self, games: &mut [Game], alvos: &[Alvo]) {
        for (game, alvo) in games.iter_mut().zip(alvos.iter()) {
            let Some(e) = self.itens.get(&alvo.slug) else {
                continue;
            };
            game.hours = e.horas();
            game.last_played_at = e.last_played_at;
            game.play_count = e.play_count;
            game.last_played = data_iso(e.last_played_at);
        }
    }

    /// Atalho para o catálogo recém-detectado.
    pub fn aplicar_em_catalogo(&self, catalogo: &mut Catalogo) {
        self.aplicar_em(&mut catalogo.games, &catalogo.alvos);
    }
}

/// Data `YYYY-MM-DD` (UTC) a partir de segundos Unix; `"nunca"` para zero.
///
/// Sem crate de data: o launcher já é enxuto e o algoritmo civil-from-days
/// (Howard Hinnant) resolve com aritmética inteira.
pub fn data_iso(segundos: u64) -> String {
    if segundos == 0 {
        return "nunca".to_string();
    }
    let dias = (segundos / 86_400) as i64;
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut ano = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    if mes <= 2 {
        ano += 1;
    }
    format!("{ano:04}-{mes:02}-{dia:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(nome: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "giochi-historico-{nome}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn grava_e_le_de_volta() {
        let dir = temp("ida-volta");
        let arquivo = dir.join("played");
        let mut h = Historico::default();
        h.registrar_abertura("cobrinha", 1_700_000_000);
        h.registrar_duracao("cobrinha", 95);
        h.registrar_abertura("cobrinha", 1_700_000_100);
        h.salvar_em(&arquivo).expect("salvar");

        let lido = Historico::carregar_de(&arquivo);
        assert_eq!(lido, h);
        let e = lido.itens.get("cobrinha").unwrap();
        assert_eq!(e.play_count, 2);
        assert_eq!(e.last_played_at, 1_700_000_100);
        assert_eq!(e.seconds, 95);
        assert!(!dir.join("played.tmp").exists(), "temporário ficou para trás");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn linha_corrompida_nao_derruba_as_outras() {
        let texto = "# cabeçalho\n\
                     cobrinha\t1700000000\t3\t120\n\
                     linha sem campos\n\
                     ruim\tabc\t2\t4\n\
                     \t1\t1\t1\n\
                     drift\t1700000100\t1\t0\n";
        let h = Historico::do_texto(texto);
        assert_eq!(h.itens.len(), 2);
        assert_eq!(h.itens["cobrinha"].play_count, 3);
        assert_eq!(h.itens["drift"].seconds, 0);
    }

    #[test]
    fn aplicar_preenche_horas_ultima_e_contagem() {
        let mut h = Historico::default();
        h.registrar_abertura("a", 1_700_000_000);
        h.registrar_duracao("a", 7_200);
        let mut games = vec![
            Game::new(0, "A", "Cat", 0.0, "nunca", false),
            Game::new(1, "B", "Cat", 0.0, "nunca", false),
        ];
        let alvos = vec![
            Alvo {
                slug: "a".into(),
                dir: "/a".into(),
                entrypoint: "bin/a".into(),
                tipo: giochi_launcher_core::deteccao::Tipo::Jogo,
            },
            Alvo {
                slug: "b".into(),
                dir: "/b".into(),
                entrypoint: "bin/b".into(),
                tipo: giochi_launcher_core::deteccao::Tipo::Jogo,
            },
        ];
        h.aplicar_em(&mut games, &alvos);
        assert_eq!(games[0].hours, 2.0);
        assert_eq!(games[0].play_count, 1);
        assert_eq!(games[0].last_played_at, 1_700_000_000);
        assert!(games[0].last_played.starts_with("2023-"));
        assert_eq!(games[1].hours, 0.0);
        assert_eq!(games[1].last_played, "nunca");
    }

    #[test]
    fn data_iso_em_datas_conhecidas() {
        assert_eq!(data_iso(0), "nunca");
        assert_eq!(data_iso(86_400), "1970-01-02");
        assert_eq!(data_iso(1_700_000_000), "2023-11-14");
    }
}
