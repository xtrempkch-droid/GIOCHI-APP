//! Tema visual — a paleta **e** a camada de efeitos de cada variante.
//!
//! ## O que existe hoje, e o que isto destrava
//!
//! Até 15/11/2026 a linha "Tema" da aba Config mostrava `Giochi Dark (único)` e
//! a seta → não fazia nada — não por bug, mas porque nada havia para trocar. O
//! texto dizia "único" justamente para não prometer uma lista que não existia.
//!
//! Hoje há **dois**: o `Giochi Dark` (só paleta) e o **`Star Dust`**, que é a
//! mesma interface com a camada de efeitos que era um app separado
//! (`app/device/launcher-star-dust`). A pergunta da issue #11 — "variações
//! visuais como temas selecionáveis dentro do próprio launcher" — é esta:
//! o estado, a navegação e a entrada continuam um só, e o que troca é a camada
//! visual. O app separado continua existindo para provar, byte a byte, que é a
//! mesma base (§7 do `AGENTS.md`).
//!
//! Este módulo é o **degrau que faltava**: o tema passa a ser dado do estado
//! (`Settings::tema`), com ciclo, persistência e rótulo traduzido, exatamente
//! como o idioma. Quem desenha consulta `theme::paleta(state.settings.tema)`, e
//! a paleta de cada tema mora no `ui-sdl` porque é cor, não regra.
//!
//! ## Como acrescentar um tema (é o que "base pronta" significa)
//!
//! 1. uma variante aqui e a entrada em [`Tema::TODOS`];
//! 2. um `Paleta` novo em `ui-sdl/src/theme.rs`, devolvido por
//!    `theme::paleta(tema)` para essa variante;
//! 3. [`Tema::efeitos`] dizendo se a camada de efeitos entra (padrão: não);
//! 4. nada mais. A linha da aba Config, o ciclo com ← →, a gravação em
//!    `/user/.config/giochi/theme` e o desenho já leem o estado.
//!
//! O passo 2 é onde o compilador ajuda: `paleta` tem `match` exaustivo, então
//! acrescentar variante sem paleta não compila.
//!
//! ## Por que o nome do tema não é traduzido
//!
//! "Giochi Dark" é nome próprio do produto, como o próprio "Giochi". Traduzir
//! nomes de tema faria o mesmo tema aparecer com dois nomes em dois idiomas, e
//! quem procura um tema procura pelo nome que viu.

/// Tema visual do launcher.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Tema {
    /// A paleta escura original, transcrita do protótipo.
    #[default]
    GiochiDark = 0,
    /// A mesma paleta com a camada de efeitos do Star Dust (brasas, vinheta,
    /// scanlines, halo do foco…). Era o app `launcher-star-dust`; virou tema
    /// pela issue #11, para o usuário escolher sem trocar de binário.
    StarDust = 1,
}

impl Tema {
    /// Todos os temas, na ordem em que a seta → percorre.
    pub const TODOS: [Tema; 2] = [Tema::GiochiDark, Tema::StarDust];

    /// Tema com que o aparelho nasce.
    pub const PADRAO: Tema = Tema::GiochiDark;

    /// Identificador estável, gravado em `/user/.config/giochi/theme`.
    pub const fn id(self) -> &'static str {
        match self {
            Tema::GiochiDark => "giochi-dark",
            Tema::StarDust => "star-dust",
        }
    }

    /// Nome próprio do tema, **sem tradução** (ver o topo do módulo).
    pub const fn rotulo(self) -> &'static str {
        match self {
            Tema::GiochiDark => "Giochi Dark",
            Tema::StarDust => "Star Dust",
        }
    }

    /// Este tema desenha a camada de efeitos por cima da interface?
    ///
    /// É dado do tema, e não uma chave de configuração à parte: duas chaves
    /// ("paleta" e "efeitos") permitiriam a combinação que ninguém desenhou —
    /// efeitos sobre a paleta errada —, e o usuário teria de descobrir qual
    /// combinação é a boa. Quem escolhe escolhe uma variante visual inteira.
    pub const fn efeitos(self) -> bool {
        match self {
            Tema::GiochiDark => false,
            Tema::StarDust => true,
        }
    }

    pub const fn indice(self) -> usize {
        self as usize
    }

    pub fn de_id(id: &str) -> Option<Tema> {
        let id = id.trim().to_ascii_lowercase();
        Tema::TODOS.iter().copied().find(|t| t.id() == id)
    }

    pub fn proximo(self) -> Tema {
        let i = (self.indice() + 1) % Tema::TODOS.len();
        Tema::TODOS[i]
    }

    pub fn anterior(self) -> Tema {
        let i = (self.indice() + Tema::TODOS.len() - 1) % Tema::TODOS.len();
        Tema::TODOS[i]
    }

    /// Há mais de um tema para escolher?
    ///
    /// A tela usa isto para não prometer uma troca que não existe: com um tema
    /// só, o rodapé não anuncia "← → Ajustar" nessa linha e a seta avisa por
    /// toast em vez de fingir que trocou alguma coisa. É a mesma regra do
    /// `settings_ajustavel` — a dica só aparece onde a tecla age.
    pub fn ha_escolha(self) -> bool {
        Tema::TODOS.len() > 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_tema_padrao_e_o_dark() {
        assert_eq!(Tema::default(), Tema::GiochiDark);
        assert_eq!(Tema::PADRAO, Tema::GiochiDark);
    }

    #[test]
    fn o_ida_e_volta_do_arquivo_encontra_o_tema() {
        assert_eq!(Tema::de_id("giochi-dark"), Some(Tema::GiochiDark));
        assert_eq!(Tema::de_id("  GIOCHI-DARK "), Some(Tema::GiochiDark));
        // Desconhecido não cai no padrão em silêncio: quem lê o arquivo decide.
        assert_eq!(Tema::de_id("neon"), None);
    }

    /// O ciclo percorre todos os temas e volta ao começo.
    ///
    /// Com **um** tema isto é um no-op de propósito — e é o teste que continua
    /// valendo quando o segundo entrar: `TODOS.len()` passos para a frente têm
    /// de devolver o mesmo tema, e um passo para trás também.
    #[test]
    fn ciclo_percorre_todos_e_volta() {
        for tema in Tema::TODOS {
            let mut t = tema;
            for _ in 0..Tema::TODOS.len() {
                t = t.proximo();
            }
            assert_eq!(t, tema, "{} não voltou a si mesmo", tema.id());
            assert_eq!(tema.anterior().proximo(), tema);
        }
    }

    /// Com **dois** temas, a tela promete escolha — e o `ha_escolha` diz isso.
    ///
    /// Este teste era o inverso ("um tema so não promete escolha") e reprovou
    /// no dia em que o Star Dust entrou, exatamente como devia: ele obrigou a
    /// revisar o texto da linha de Aparência, que agora anuncia "← → Ajustar".
    #[test]
    fn com_dois_temas_a_tela_promete_escolha() {
        assert_eq!(Tema::TODOS.len(), 2);
        assert!(Tema::GiochiDark.ha_escolha());
        assert_ne!(Tema::GiochiDark.proximo(), Tema::GiochiDark);
        assert_eq!(Tema::GiochiDark.proximo(), Tema::StarDust);
        assert_eq!(Tema::StarDust.proximo(), Tema::GiochiDark);
    }

    /// Só o Star Dust desenha efeitos, e isso é dado do tema.
    ///
    /// Duas chaves separadas ("paleta" e "efeitos") permitiriam a combinação
    /// que ninguém desenhou; a variante visual é inteira.
    #[test]
    fn os_efeitos_sao_do_tema_e_nao_uma_chave_aparte() {
        assert!(!Tema::GiochiDark.efeitos(), "o launcher de produção não tem efeitos");
        assert!(Tema::StarDust.efeitos());
    }

    /// O id gravado em `/user/.config/giochi/theme` volta ao mesmo tema.
    #[test]
    fn o_star_dust_sobrevive_ao_arquivo() {
        assert_eq!(Tema::de_id("star-dust"), Some(Tema::StarDust));
        assert_eq!(Tema::de_id(" Star-Dust "), Some(Tema::StarDust));
        for tema in Tema::TODOS {
            assert_eq!(Tema::de_id(tema.id()), Some(tema));
        }
    }
}
