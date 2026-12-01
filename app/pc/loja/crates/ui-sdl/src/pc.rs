//! Geometria e interação de **PC**.
//!
//! # O que este app é, e o que ele não é
//!
//! A loja é o Giochi **no** PC, não do PC: ela vende e entrega jogos para o
//! **console Giochi** (aarch64, `/user/apps`). O PC é onde a pessoa compra,
//! organiza e manda para o console. Não existe, aqui, jogo que rode no PC.
//!
//! Isso muda o desenho: o **console** é o destino e aparece no cabeçalho da
//! conta (dispositivo, armazenamento, sincronizar) — não um "PC" genérico.
//!
//! # Por que a geometria mora num módulo puro
//!
//! **Toda decisão de "onde fica" e "o que foi clicado" mora aqui**, em funções
//! sobre números. O desenho pergunta as coordenadas e o clique pergunta as
//! mesmas. Duas fontes de verdade é o defeito que já dessincronizou o carrossel
//! do launcher: a tela mostrava uma coisa e o foco estava em outra.
//!
//! Nada aqui abre janela, lê arquivo ou conhece SDL.

/// Altura do cabeçalho. 64 px é a medida de app de desktop.
pub const BARRA_H: i32 = 64;
/// Margem lateral da página.
pub const MARGEM: i32 = 24;
/// Largura máxima do conteúdo. Acima disto o olho perde a linha.
pub const LARGURA_MAX: i32 = 1280;
/// Vão entre cartões e entre blocos.
pub const CALHA: i32 = 16;
/// Altura do bloco de destaque (o "hero").
pub const HERO_H: i32 = 172;
/// Altura da faixa de filtros.
pub const FAIXA_H: i32 = 52;
/// Largura mínima de um cartão da grade.
pub const CARD_MIN: i32 = 296;
/// Largura máxima do cartão. Numa janela estreita a grade tem uma coluna só, e
/// um cartão de 592 px de largura com 333 de arte parece um pôster, não uma
/// lista — o limite mantém a proporção de loja em qualquer tela.
pub const CARD_MAX: i32 = 430;
/// Altura do texto abaixo da arte: título, metadados e preço.
pub const CARD_TEXTO: i32 = 82;
/// Largura do painel de fontes dentro do destaque.
pub const PAINEL_FONTES: i32 = 292;
/// Rodapé com as dicas de teclado.
pub const RODAPE_H: i32 = 28;
/// Altura de botão.
pub const BOTAO_H: i32 = 32;
/// Altura de linha de tabela/lista.
pub const LINHA_H: i32 = 38;
/// Altura do painel do console (na conta).
pub const CONSOLE_H: i32 = 92;

/// Proporção da arte do cartão: 16:9, como a referência.
pub fn arte_h(largura_cartao: i32) -> i32 {
    (largura_cartao * 9 / 16).max(1)
}

/// Altura total do cartão.
pub fn cartao_h(largura_cartao: i32) -> i32 {
    arte_h(largura_cartao) + CARD_TEXTO
}

/// Largura útil: a página, menos as margens, limitada por [`LARGURA_MAX`].
pub fn largura_util(largura: i32) -> i32 {
    (largura - 2 * MARGEM).clamp(1, LARGURA_MAX)
}

/// Onde o conteúdo começa (centralizado quando a janela é maior que o máximo).
pub fn x0(largura: i32) -> i32 {
    (largura - largura_util(largura)) / 2
}

/// Em qual das três seções o usuário está.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Aba {
    Loja,
    Conta,
    Externas,
}

impl Aba {
    pub const TODAS: [Aba; 3] = [Aba::Loja, Aba::Conta, Aba::Externas];

    pub fn rotulo(self) -> &'static str {
        match self {
            Aba::Loja => "Loja",
            Aba::Conta => "Minha Conta",
            Aba::Externas => "Lojas Externas",
        }
    }
}

/// As sub-abas de "Minha Conta".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SubAba {
    Biblioteca,
    Instalados,
    Historico,
}

impl SubAba {
    pub const TODAS: [SubAba; 3] = [SubAba::Biblioteca, SubAba::Instalados, SubAba::Historico];

    pub fn rotulo(self) -> &'static str {
        match self {
            SubAba::Biblioteca => "Biblioteca",
            SubAba::Instalados => "Instalados no console",
            SubAba::Historico => "Histórico e licenças",
        }
    }
}

/// Filtro da vitrine. Os quatro são deriváveis do catálogo e do disco —
/// nenhum depende de campo que a assinatura não cobre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filtro {
    Todas,
    Gratis,
    Pagos,
    NoConsole,
}

impl Filtro {
    pub const TODOS: [Filtro; 4] =
        [Filtro::Todas, Filtro::Gratis, Filtro::Pagos, Filtro::NoConsole];

    pub fn rotulo(self) -> &'static str {
        match self {
            Filtro::Todas => "Todos",
            Filtro::Gratis => "Gratuitos",
            Filtro::Pagos => "Pagos",
            Filtro::NoConsole => "No console",
        }
    }
}

/// Ordem da grade. Substitui o "tipo" da referência, que exigiria um campo
/// `kind` que o catálogo assinado não carrega hoje.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ordem {
    Nome,
    Preco,
    Tamanho,
}

impl Ordem {
    pub fn rotulo(self) -> &'static str {
        match self {
            Ordem::Nome => "Nome A-Z",
            Ordem::Preco => "Menor preço",
            Ordem::Tamanho => "Menor tamanho",
        }
    }

    pub fn proxima(self) -> Ordem {
        match self {
            Ordem::Nome => Ordem::Preco,
            Ordem::Preco => Ordem::Tamanho,
            Ordem::Tamanho => Ordem::Nome,
        }
    }
}

/// O que o clique pode atingir.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Alvo {
    Aba(Aba),
    SubAba(SubAba),
    Filtro(Filtro),
    Ordem,
    /// Cartão da grade, por índice na lista **filtrada**.
    Cartao(usize),
    /// Linha de lista/tabela, por índice.
    Linha(usize),
    Acao(Acao),
}

/// Ação disparada por um botão.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Acao {
    /// Fecha o modal (o véu também é este alvo).
    Fechar,
    /// Abre o destaque do bloco principal.
    Destaque,
    /// Leva para "Lojas Externas".
    ConectarFontes,
    /// Dá foco ao campo de busca.
    FocarBusca,
    /// Limpa o campo de busca.
    LimparBusca,
    /// Pede a sincronização com o console.
    Sincronizar,
    /// Alterna "ocultar o que não cabe no console".
    AlternarIncompat,
    /// Compra/baixa o item do modal.
    Adquirir,
    /// "Já paguei" — só explica que quem confirma é o servidor.
    JaPaguei,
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

/// Qual alvo está sob o cursor. O **último** publicado vence: o desenho pinta na
/// ordem, e o modal é publicado depois do fundo — então um clique no modal não
/// atravessa para o cartão atrás dele.
pub fn acertar(areas: &[Area], x: i32, y: i32) -> Option<Alvo> {
    areas.iter().rev().find(|a| a.contem(x, y)).map(|a| a.alvo)
}

/// Limita a rolagem ao conteúdo que existe. Nunca devolve fora de `[0, max]`:
/// valor negativo faz o conteúdo sumir para cima, e o usuário não volta.
pub fn limitar_rolagem(pedido: i32, altura_conteudo: i32, altura_visivel: i32) -> i32 {
    let max = (altura_conteudo - altura_visivel).max(0);
    pedido.clamp(0, max)
}

/// Quantas colunas cabem numa grade de `largura` com cartões de no mínimo
/// `minimo`, respeitando a calha.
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

/// Largura de cada cartão, distribuindo o espaço que existe.
pub fn largura_do_cartao(util: i32, colunas: usize) -> i32 {
    let cols = colunas.max(1) as i32;
    ((util - (cols - 1) * CALHA) / cols).clamp(1, CARD_MAX)
}

/// Altura total que a grade ocupa, para a rolagem saber o limite.
pub fn altura_da_grade(itens: usize, util: i32) -> i32 {
    if itens == 0 {
        return 0;
    }
    let c = colunas(util, CARD_MIN);
    let w = largura_do_cartao(util, c);
    let linhas = itens.div_ceil(c);
    linhas as i32 * (cartao_h(w) + CALHA) - CALHA
}

/// Fração preenchida de uma barra de armazenamento.
///
/// `None` quando o total é desconhecido — e a tela diz "—" em vez de desenhar
/// 0 %, que seria informação **falsa**: um console cheio apareceria vazio.
pub fn fracao_de_espaco(usado: Option<u64>, total: Option<u64>) -> Option<f32> {
    match (usado, total) {
        (Some(u), Some(t)) if t > 0 => Some((u as f64 / t as f64).clamp(0.0, 1.0) as f32),
        _ => None,
    }
}

/// Texto de bytes legível. Sem número inventado: sem dado, quem chama diz "—".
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

/// Onde o texto do campo de busca começa e termina, dado o conteúdo e o cursor.
///
/// Mantém o cursor visível quando o texto é maior que a caixa: sem isso, digitar
/// 40 caracteres some no meio da palavra. Devolve índices em **bytes**, sempre
/// em fronteira de caractere — acento não pode entrar em pânico.
pub fn janela_do_cursor(texto: &str, cursor: usize, max_chars: usize) -> (usize, usize) {
    if max_chars == 0 {
        return (0, 0);
    }
    let chars: Vec<usize> = texto.char_indices().map(|(i, _)| i).collect();
    let n = chars.len();
    let cursor = cursor.min(n);
    // `cursor - max`, e não `cursor + 1 - max`: a janela mostra os caracteres
    // **antes** do cursor, e o cursor é desenhado depois dela.
    let inicio = cursor.saturating_sub(max_chars);
    let fim = (inicio + max_chars).min(n);
    let byte = |i: usize| if i >= n { texto.len() } else { chars[i] };
    (byte(inicio), byte(fim))
}

// ---------------------------------------------------------------
// Áreas — as mesmas para desenhar e para clicar
// ---------------------------------------------------------------

/// As pílulas de navegação do cabeçalho, dadas as **larguras medidas** dos
/// rótulos. Quem mede é o desenho (só ele tem a fonte).
pub fn areas_das_abas(x_ini: i32, y: i32, larguras: &[i32]) -> Vec<Area> {
    let mut x = x_ini;
    let mut v = Vec::new();
    for (i, w) in larguras.iter().enumerate() {
        let Some(aba) = Aba::TODAS.get(i).copied() else { break };
        // Cada pílula leva os selos ("12" na conta, "1" nas externas).
        let selo = if i == 0 { 0 } else { 34 };
        let pw = w + 24 + selo;
        v.push(Area::nova(Alvo::Aba(aba), x, y, pw, 32));
        x += pw + 4;
    }
    v
}

/// Os filtros da faixa, à esquerda.
pub fn areas_dos_filtros(x_ini: i32, y: i32, larguras: &[i32]) -> Vec<Area> {
    let mut x = x_ini;
    let mut v = Vec::new();
    for (i, w) in larguras.iter().enumerate() {
        let Some(f) = Filtro::TODOS.get(i).copied() else { break };
        let pw = w + 24;
        v.push(Area::nova(Alvo::Filtro(f), x, y, pw, 30));
        x += pw + 6;
    }
    v
}

/// As sub-abas da conta, à esquerda.
pub fn areas_das_subabas(x_ini: i32, y: i32, larguras: &[i32]) -> Vec<Area> {
    let mut x = x_ini;
    let mut v = Vec::new();
    for (i, w) in larguras.iter().enumerate() {
        let Some(s) = SubAba::TODAS.get(i).copied() else { break };
        let pw = w + 28;
        v.push(Area::nova(Alvo::SubAba(s), x, y, pw, 32));
        x += pw + 4;
    }
    v
}

/// Posições dos cartões da grade. Só o que está visível vira área clicável:
/// cartão fora da janela não pode responder ao clique.
pub fn areas_da_grade(
    n_itens: usize,
    x_ini: i32,
    topo: i32,
    util: i32,
    visivel: i32,
    rolagem: i32,
) -> Vec<Area> {
    let cols = colunas(util, CARD_MIN);
    let w = largura_do_cartao(util, cols);
    let h = cartao_h(w);
    let y0 = topo - rolagem;
    let mut v = Vec::new();
    for n in 0..n_itens {
        let col = (n % cols) as i32;
        let lin = (n / cols) as i32;
        let x = x_ini + col * (w + CALHA);
        let y = y0 + lin * (h + CALHA);
        if y + h < topo || y > topo + visivel {
            continue;
        }
        v.push(Area::nova(Alvo::Cartao(n), x, y, w, h));
    }
    v
}

/// Posições das linhas de uma lista/tabela que rola.
pub fn areas_das_linhas(
    n: usize,
    x_ini: i32,
    topo: i32,
    largura: i32,
    rolagem: i32,
    visivel: i32,
) -> Vec<Area> {
    let mut v = Vec::new();
    for i in 0..n {
        let y = topo + i as i32 * (LINHA_H + 6) - rolagem;
        if y + LINHA_H < topo || y > topo + visivel {
            continue;
        }
        v.push(Area::nova(Alvo::Linha(i), x_ini, y, largura, LINHA_H));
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
        // atravessar para o cartão atrás.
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
        // `x < x+w`, não `<=`: encostar no vizinho não pode selecionar dois.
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
        assert_eq!(limitar_rolagem(100, 300, 400), 0, "conteúdo menor que a janela");
    }

    #[test]
    fn a_grade_respeita_a_calha() {
        // 3 colunas de 296 + 2 calhas de 16 = 920; a quarta precisaria de 1232.
        assert_eq!(colunas(920, CARD_MIN), 3);
        assert_eq!(colunas(919, CARD_MIN), 2);
        assert_eq!(colunas(100, CARD_MIN), 1, "nunca zero colunas");
        assert_eq!(colunas(0, CARD_MIN), 1);
    }

    #[test]
    fn a_altura_da_grade_bate_com_o_numero_de_linhas() {
        let util = 4 * CARD_MIN + 3 * CALHA;
        let w = largura_do_cartao(util, colunas(util, CARD_MIN));
        let h = cartao_h(w);
        assert_eq!(colunas(util, CARD_MIN), 4);
        assert_eq!(altura_da_grade(0, util), 0);
        assert_eq!(altura_da_grade(4, util), h);
        assert_eq!(altura_da_grade(5, util), 2 * h + CALHA);
    }

    #[test]
    fn numa_janela_estreita_o_cartao_nao_vira_poster() {
        // Com uma coluna só, o cartão para em CARD_MAX em vez de ocupar a tela.
        assert_eq!(largura_do_cartao(592, 1), CARD_MAX);
        assert_eq!(largura_do_cartao(1132, 3), 366, "em três colunas nada muda");
    }

    #[test]
    fn a_arte_do_cartao_e_dezesseis_por_nove() {
        assert_eq!(arte_h(320), 180);
        assert_eq!(arte_h(1), 1, "nunca zero");
    }

    #[test]
    fn espaco_desconhecido_nao_vira_zero_por_cento() {
        assert_eq!(fracao_de_espaco(None, Some(100)), None);
        assert_eq!(fracao_de_espaco(Some(50), None), None);
        assert_eq!(fracao_de_espaco(Some(50), Some(0)), None);
        assert_eq!(fracao_de_espaco(Some(50), Some(100)), Some(0.5));
        assert_eq!(fracao_de_espaco(Some(500), Some(100)), Some(1.0));
    }

    #[test]
    fn o_cursor_fica_visivel_no_campo() {
        let t = "abcdefghij";
        assert_eq!(janela_do_cursor(t, 0, 4), (0, 4));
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

    #[test]
    fn a_pagina_e_centralizada_e_limitada() {
        // Numa janela enorme o conteúdo não estica: ele para em LARGURA_MAX.
        assert_eq!(largura_util(1180), 1180 - 2 * MARGEM);
        assert_eq!(largura_util(4000), LARGURA_MAX);
        assert_eq!(x0(4000), (4000 - LARGURA_MAX) / 2);
        assert_eq!(x0(1180), MARGEM);
    }

    #[test]
    fn so_o_cartao_visivel_vira_area_clicavel() {
        // Numa janela que mostra uma linha, os de baixo não respondem ao clique.
        let util = largura_util(1180);
        let cols = colunas(util, CARD_MIN);
        let w = largura_do_cartao(util, cols);
        let h = cartao_h(w);
        let areas = areas_da_grade(10, MARGEM, 300, util, h, 0);
        assert_eq!(areas.len(), cols, "publicou área de cartão fora da janela");
        // Com duas linhas visíveis, a rolagem de uma linha traz a segunda.
        let areas = areas_da_grade(10, MARGEM, 300, util, 2 * h + CALHA, h + CALHA);
        assert_eq!(areas.len(), cols * 2);
    }

    #[test]
    fn a_pilula_da_conta_e_mais_larga_por_causa_do_selo() {
        let areas = areas_das_abas(200, 16, &[30, 80, 100]);
        assert_eq!(areas.len(), 3);
        assert_eq!(areas[0].w, 30 + 24);
        assert_eq!(areas[1].w, 80 + 24 + 34, "a conta tem selo de contagem");
        assert!(areas[0].x + areas[0].w <= areas[1].x, "as pílulas se sobrepõem");
    }
}
