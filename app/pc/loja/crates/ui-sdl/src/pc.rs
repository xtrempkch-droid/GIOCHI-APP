//! Geometria e interação de **PC**.
//!
//! # Por que este módulo existe
//!
//! Até aqui a loja era desenhada com as medidas de um aparelho: barra lateral
//! de 208 px, cartão de 218 px, fonte de 20 px nas dicas e um rodapé dizendo
//! "↑ ↓ escolher · Enter abrir". Isso é o desenho de um handheld — alvo grande,
//! pouca informação por tela, tudo por botão. Numa janela de PC ele lê como um
//! app de console rodando no monitor: cabe pouco, e o mouse não faz nada.
//!
//! A referência visual é a loja de PC (`loja.teste.v2.html`): barra superior
//! com as seções, densidade alta, alvos de 28–36 px, texto de 13–15 px, painel
//! de estado à direita e um campo de busca de verdade.
//!
//! # A regra que evita repetir o erro
//!
//! **Toda decisão de "onde fica" e "o que foi clicado" mora aqui**, em funções
//! puras sobre números. O desenho pergunta as coordenadas, e o clique pergunta
//! as mesmas. Duas fontes de verdade (uma no desenho, outra no teste de clique)
//! é o defeito que já dessincronizou o carrossel do launcher: a tela mostrava
//! uma coisa e o foco estava em outra.
//!
//! Nada aqui abre janela, lê arquivo ou conhece SDL — dá para testar tudo.

/// Altura da barra superior. 56 px é a medida de app de desktop: cabe o rótulo
/// de 15 px com folga e não come a tela.
pub const BARRA_H: i32 = 56;
/// Faixa de busca e filtros, logo abaixo da barra.
pub const BUSCA_H: i32 = 52;
/// Rodapé com as dicas de teclado. Menor que a barra: não é conteúdo.
pub const RODAPE_H: i32 = 30;
/// Painel de estado à direita (aparelho, armazenamento, atividade).
pub const PAINEL_L: i32 = 268;
/// Margem lateral do conteúdo.
pub const MARGEM: i32 = 24;
/// Vão entre cartões.
pub const CALHA: i32 = 16;
/// Largura mínima de um cartão da grade.
pub const CARTAO_MIN: i32 = 186;
/// Altura da arte do cartão (proporção de capa de loja, 3:4).
pub const ARTE_H: i32 = 152;
/// Altura total do cartão: arte + duas linhas de texto.
pub const CARTAO_H: i32 = ARTE_H + 54;
/// Altura de cada linha de lista (biblioteca, integrações).
pub const LINHA_H: i32 = 46;
/// Altura de um botão de ação.
pub const BOTAO_H: i32 = 34;

/// Em qual seção da barra superior o usuário está.
///
/// São três, como na referência: a loja, o que é dele, e o que ele conectou.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Aba {
    Loja,
    Biblioteca,
    Integracoes,
}

impl Aba {
    pub const TODAS: [Aba; 3] = [Aba::Loja, Aba::Biblioteca, Aba::Integracoes];

    pub fn rotulo(self) -> &'static str {
        match self {
            Aba::Loja => "Loja",
            Aba::Biblioteca => "Biblioteca",
            Aba::Integracoes => "Integrações",
        }
    }
}

/// Filtro de preço/propriedade, na faixa de busca.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filtro {
    Todos,
    Gratis,
    Pagos,
    Instalados,
}

impl Filtro {
    pub const TODOS: [Filtro; 4] = [Filtro::Todos, Filtro::Gratis, Filtro::Pagos, Filtro::Instalados];

    pub fn rotulo(self) -> &'static str {
        match self {
            Filtro::Todos => "Todos",
            Filtro::Gratis => "Grátis",
            Filtro::Pagos => "Pagos",
            Filtro::Instalados => "Instalados",
        }
    }
}

/// O que o clique pode atingir. O desenho publica a lista, o clique consulta a
/// mesma lista — não há segunda geometria.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Alvo {
    Aba(Aba),
    Filtro(Filtro),
    /// Cartão da grade, por índice no catálogo **filtrado**.
    Cartao(usize),
    /// Linha da biblioteca, por índice.
    Linha(usize),
    /// Botão de ação da ficha/modal.
    Acao(Acao),
}

/// Ação disparada por um botão.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Acao {
    Fechar,
    Comprar,
    JaPaguei,
    /// Dá foco ao campo de busca (o corpo do campo é clicável).
    FocarBusca,
    /// Limpa o texto do campo (o "×" que aparece com busca escrita).
    LimparBusca,
}

/// Retângulo clicável com o alvo que ele representa.
#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub alvo: Alvo,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Area {
    pub fn nova(alvo: Alvo, x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { alvo, x, y, w, h }
    }

    pub fn contem(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

/// Qual alvo está sob o cursor. O **último** publicado vence: o desenho pinta
/// na ordem, e o modal é publicado depois do fundo — então um clique no modal
/// não atravessa para o cartão que está atrás.
pub fn acertar(areas: &[Area], x: i32, y: i32) -> Option<Alvo> {
    areas.iter().rev().find(|a| a.contem(x, y)).map(|a| a.alvo)
}

/// Limita a rolagem ao conteúdo que existe.
///
/// Devolver valor negativo é o erro clássico: o conteúdo "sobe" e some, e o
/// usuário não tem como voltar. A função nunca devolve fora de `[0, max]`.
pub fn limitar_rolagem(pedido: i32, altura_conteudo: i32, altura_visivel: i32) -> i32 {
    let max = (altura_conteudo - altura_visivel).max(0);
    pedido.clamp(0, max)
}

/// Quantas colunas cabem numa grade de largura `largura` com cartões de no
/// mínimo `minimo`, respeitando a calha.
pub fn colunas(largura: i32, minimo: i32) -> usize {
    if largura <= 0 || minimo <= 0 {
        return 1;
    }
    let mut n = 1;
    while (n + 1) * minimo + n * CALHA <= largura {
        n += 1;
    }
    n as usize
}

/// Altura total que a grade ocupa, para a rolagem saber o limite.
pub fn altura_da_grade(itens: usize, largura: i32) -> i32 {
    if itens == 0 {
        return 0;
    }
    let c = colunas(largura, CARTAO_MIN);
    let linhas = itens.div_ceil(c);
    linhas as i32 * (CARTAO_H + CALHA) - CALHA
}

/// Fração preenchida de uma barra de armazenamento.
///
/// `None` quando o total é desconhecido — e a tela tem de dizer "—" em vez de
/// desenhar 0 %, que é uma informação **falsa**: um aparelho cheio apareceria
/// vazio. Mesma família do `Option<bool>` do Wi-Fi no launcher.
pub fn fracao_de_espaco(usado: Option<u64>, total: Option<u64>) -> Option<f32> {
    match (usado, total) {
        (Some(u), Some(t)) if t > 0 => Some((u as f64 / t as f64).clamp(0.0, 1.0) as f32),
        _ => None,
    }
}

/// Texto de bytes legível. Sem número inventado: sem dado, "—".
pub fn bytes_legiveis(b: u64) -> String {
    const UNIDADES: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut v = b as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNIDADES.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{b} B")
    } else if v >= 100.0 {
        format!("{v:.0} {}", UNIDADES[u])
    } else {
        format!("{v:.1} {}", UNIDADES[u])
    }
}

/// Onde o texto do campo de busca começa e termina, dado o conteúdo e o
/// cursor. Mantém o cursor visível quando o texto é maior que a caixa: sem
/// isso, digitar 40 caracteres some no meio da palavra.
///
/// Devolve `(recorte_inicio, recorte_fim)` em **bytes** — o chamador corta a
/// `&str` por esses índices. Índices fora de fronteira de caractere são
/// corrigidos para baixo, para nunca entrar em pânico com acento.
pub fn janela_do_cursor(texto: &str, cursor: usize, max_chars: usize) -> (usize, usize) {
    if max_chars == 0 {
        return (0, 0);
    }
    let chars: Vec<usize> = texto.char_indices().map(|(i, _)| i).collect();
    let n = chars.len();
    let cursor = cursor.min(n);
    // `cursor - max`, e não `cursor + 1 - max`: a janela mostra os caracteres
    // **antes** do cursor, e é depois dela que o cursor é desenhado.
    let inicio = cursor.saturating_sub(max_chars);
    let fim = (inicio + max_chars).min(n);
    let byte = |i: usize| -> usize {
        if i >= n {
            texto.len()
        } else {
            chars[i]
        }
    };
    (byte(inicio), byte(fim))
}

/// Posições das abas na barra superior, dadas as **larguras medidas** dos
/// rótulos. Quem mede é o desenho (só ele tem a fonte); quem decide onde fica é
/// esta função — e o teste usa as mesmas larguras medidas.
pub fn areas_das_abas(larguras: &[i32]) -> Vec<Area> {
    let mut x = 150;
    let mut v = Vec::new();
    for (i, w) in larguras.iter().enumerate() {
        let Some(aba) = Aba::TODAS.get(i).copied() else { break };
        v.push(Area::nova(Alvo::Aba(aba), x - 10, 12, w + 20, 32));
        x += w + 34;
    }
    v
}

/// Posições dos filtros, à direita do campo de busca.
pub fn areas_dos_filtros(x0: i32, y: i32, larguras: &[i32]) -> Vec<Area> {
    let mut x = x0;
    let mut v = Vec::new();
    for (i, w) in larguras.iter().enumerate() {
        let Some(f) = Filtro::TODOS.get(i).copied() else { break };
        let fw = w + 24;
        v.push(Area::nova(Alvo::Filtro(f), x, y + 3, fw, 28));
        x += fw + 8;
    }
    v
}

/// Posições dos cartões da grade.
///
/// Uma função só, consumida pelo desenho **e** pelos testes. Devolve apenas o
/// que está visível: cartão fora da janela não gera área clicável, senão o
/// clique pegaria um item que o usuário não está vendo.
#[allow(clippy::too_many_arguments)]
pub fn areas_da_grade(
    n_itens: usize,
    x0: i32,
    topo: i32,
    disp: i32,
    visivel: i32,
    colunas: usize,
    largura_cartao: i32,
    rolagem: i32,
) -> Vec<Area> {
    let cols = colunas.max(1) as i32;
    let y0 = topo + 8 - rolagem;
    let mut v = Vec::new();
    for n in 0..n_itens {
        let col = n as i32 % cols;
        let lin = n as i32 / cols;
        let x = x0 + col * (largura_cartao + CALHA);
        let y = y0 + lin * (CARTAO_H + CALHA);
        if y + CARTAO_H < topo || y > topo + visivel {
            continue;
        }
        let w = if cols > 1 {
            // O último cartão da linha encosta na borda, como os outros.
            largura_cartao
        } else {
            disp
        };
        v.push(Area::nova(Alvo::Cartao(n), x, y, w, CARTAO_H));
    }
    v
}

/// Largura de cada cartão, distribuindo o espaço que existe.
pub fn largura_do_cartao(disp: i32, colunas: usize) -> i32 {
    let cols = colunas.max(1) as i32;
    ((disp - (cols - 1) * CALHA) / cols).max(1)
}

/// Posições das linhas da biblioteca.
pub fn areas_da_biblioteca(n: usize, x0: i32, cabecalho: i32, disp: i32, rolagem: i32, visivel: i32) -> Vec<Area> {
    let mut v = Vec::new();
    for i in 0..n {
        let y = cabecalho + 26 + i as i32 * (LINHA_H + 8) - rolagem;
        if y + LINHA_H < cabecalho || y > cabecalho + visivel {
            continue;
        }
        v.push(Area::nova(Alvo::Linha(i), x0, y, disp, LINHA_H));
    }
    v
}

#[cfg(test)]
mod testes {
    use super::*;

    fn area(alvo: Alvo, x: i32, y: i32, w: i32, h: i32) -> Area {
        Area::nova(alvo, x, y, w, h)
    }

    #[test]
    fn o_ultimo_publicado_vence() {
        // O modal é publicado depois do fundo: clique dentro dele não pode
        // atravessar para o cartão que está atrás. Era o defeito do overlay
        // da senha no launcher.
        let areas = [
            area(Alvo::Cartao(3), 10, 10, 200, 200),
            area(Alvo::Acao(Acao::Fechar), 40, 40, 40, 20),
        ];
        assert_eq!(acertar(&areas, 50, 45), Some(Alvo::Acao(Acao::Fechar)));
        assert_eq!(acertar(&areas, 20, 20), Some(Alvo::Cartao(3)));
        assert_eq!(acertar(&areas, 400, 400), None);
    }

    #[test]
    fn a_borda_direita_e_inferior_nao_pertencem_ao_retangulo() {
        // `x < x+w`, não `<=`: encostar no cartão vizinho não pode selecionar
        // dois. Sem teste, o `<=` passa despercebido porque o clique cai no
        // meio na maior parte do tempo.
        let a = area(Alvo::Aba(Aba::Loja), 0, 0, 100, 40);
        assert!(a.contem(0, 0));
        assert!(a.contem(99, 39));
        assert!(!a.contem(100, 39));
        assert!(!a.contem(99, 40));
    }

    #[test]
    fn a_rolagem_nao_passa_do_conteudo_nem_do_topo() {
        assert_eq!(limitar_rolagem(-50, 1000, 400), 0, "rolou para cima do topo");
        assert_eq!(limitar_rolagem(999, 1000, 400), 600, "passou do fim");
        assert_eq!(limitar_rolagem(200, 1000, 400), 200);
        // Conteúdo menor que a janela: não há para onde rolar.
        assert_eq!(limitar_rolagem(100, 300, 400), 0);
    }

    #[test]
    fn a_grade_respeita_a_calha() {
        // 3 colunas de 186 + 2 calhas de 16 = 590; a quarta precisaria de 806.
        assert_eq!(colunas(590, CARTAO_MIN), 3);
        assert_eq!(colunas(589, CARTAO_MIN), 2);
        assert_eq!(colunas(100, CARTAO_MIN), 1, "nunca zero colunas");
        assert_eq!(colunas(0, CARTAO_MIN), 1);
    }

    #[test]
    fn a_altura_da_grade_bate_com_o_numero_de_linhas() {
        // 4 colunas de 3 itens = 1 linha; 5 itens em 4 colunas = 2 linhas.
        let l = 4 * CARTAO_MIN + 3 * CALHA;
        assert_eq!(colunas(l, CARTAO_MIN), 4);
        assert_eq!(altura_da_grade(0, l), 0);
        assert_eq!(altura_da_grade(3, l), CARTAO_H);
        assert_eq!(altura_da_grade(5, l), 2 * CARTAO_H + CALHA);
    }

    #[test]
    fn espaco_desconhecido_nao_vira_zero_por_cento() {
        // A regra: `None` não é "vazio". Um aparelho cheio apareceria vazio.
        assert_eq!(fracao_de_espaco(None, Some(100)), None);
        assert_eq!(fracao_de_espaco(Some(50), None), None);
        assert_eq!(fracao_de_espaco(Some(50), Some(0)), None);
        assert_eq!(fracao_de_espaco(Some(50), Some(100)), Some(0.5));
        assert_eq!(fracao_de_espaco(Some(500), Some(100)), Some(1.0), "passou de 100 %");
    }

    #[test]
    fn o_cursor_fica_visivel_no_campo() {
        let t = "abcdefghij";
        assert_eq!(janela_do_cursor(t, 0, 4), (0, 4));
        // Cursor no fim: a janela anda e o último caractere aparece.
        let (i, f) = janela_do_cursor(t, 10, 4);
        assert_eq!(&t[i..f], "ghij");
        // Com acento, os índices têm de cair em fronteira de caractere.
        let t2 = "caféé";
        let (i2, f2) = janela_do_cursor(t2, 5, 3);
        assert_eq!(&t2[i2..f2], "féé");
    }

    #[test]
    fn bytes_legiveis_nao_arredonda_para_zero() {
        assert_eq!(bytes_legiveis(0), "0 B");
        assert_eq!(bytes_legiveis(900), "900 B");
        assert_eq!(bytes_legiveis(1536), "1.5 KB");
        assert_eq!(bytes_legiveis(2 * 1024 * 1024 * 1024), "2.0 GB");
    }
}
