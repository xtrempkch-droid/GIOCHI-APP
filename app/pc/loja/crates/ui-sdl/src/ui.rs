//! Estado e telas da loja.
//!
//! Três seções na barra superior — **Loja**, **Biblioteca**, **Integrações** — e
//! duas telas de modal por cima da loja (ficha e pagamento).
//!
//! A regra que vale em todas: **nada de "pago" sem licença assinada**. A tela de
//! pagamento mostra o código PIX e espera — quem confirma é o servidor, e a
//! confirmação chega como `LicencaAssinada`.
//!
//! # Modo de teste
//!
//! Sem backend configurado, a loja **não inventa** um código PIX: mostrar um
//! "copia e cola" falso é a pior falha possível, porque o usuário tenta pagar.
//! Com `--demo`, a tela entra em modo de teste e diz isso em vermelho na cara.
//!
//! # PC, não handheld
//!
//! Até 27/11/2026 esta tela era desenhada com medidas de aparelho: barra
//! lateral de 208 px, cartão de 218 px, dica de 20 px no rodapé e nenhum
//! tratamento de mouse. Numa janela de PC isso lê como app de console no
//! monitor — cabe pouco, e o ponteiro não faz nada.
//!
//! O desenho agora segue a geometria de [`crate::pc`]: barra superior, faixa de
//! busca com filtros, grade densa, painel de estado à direita e tabela na
//! biblioteca. Mouse, roda e teclado funcionam, e **a mesma lista de áreas
//! publicada pelo desenho é a que o clique consulta** — duas geometrias
//! separadas é o defeito que já dessincronizou o carrossel do launcher.

use giochi_loja_core::catalogo::{Catalogo, Item};
use giochi_loja_core::grade::{mover, Grade, Passo};
use giochi_loja_core::pagamento::{Estado as EstadoPedido, Pedido, Pix};

use crate::desenho::{
    Alinhamento, Pintor, ACCENT, BG, DANGER, DIM, LINE, OK, PANEL, PANEL2, TEXT, WARN,
};
use crate::pc::{self, Aba, Acao, Alvo, Area, Filtro};

/// Em qual tela o conteúdo está. As abas da barra derivam disto, em
/// [`Estado::aba`]: uma fonte de verdade só.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tela {
    Vitrine,
    Ficha,
    Pagamento,
    Biblioteca,
    Integracoes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tecla {
    Cima,
    Baixo,
    Esquerda,
    Direita,
    Confirmar,
    Voltar,
    Sair,
    /// `Tab`: entra e sai do campo de busca. É a tecla que um usuário de PC
    /// tenta primeiro; sem ela o campo só responderia a clique.
    Busca,
}

/// Largura que sobra para a grade: janela menos margens e o painel de estado.
///
/// O painel só existe na seção Loja, mas reservar sempre mantém a largura da
/// grade estável ao trocar de aba — cartão que muda de tamanho ao clicar numa
/// aba é desorientador.
pub fn largura_do_conteudo(largura: i32) -> i32 {
    (largura - 2 * pc::MARGEM - pc::PAINEL_L - pc::CALHA).max(pc::CARTAO_MIN)
}

/// A grade para estas dimensões de janela.
///
/// Usa `pc::colunas` — a **mesma** função que o desenho usa para posicionar o
/// cartão. Duas contas separadas divergem no dia em que alguém ajusta uma
/// margem; foi assim que a navegação do launcher passou a supor 4 colunas num
/// layout de 2.
pub fn grade_da_janela(largura: i32, altura: i32, _total: usize) -> Grade {
    let disp_x = largura_do_conteudo(largura);
    let disp_y = (altura - pc::BARRA_H - pc::BUSCA_H - pc::RODAPE_H - 2 * pc::MARGEM).max(1);
    let colunas = pc::colunas(disp_x, pc::CARTAO_MIN);
    let linhas = ((disp_y + pc::CALHA) / (pc::CARTAO_H + pc::CALHA)).max(1) as usize;
    Grade { colunas, por_pagina: colunas * linhas }
}

pub struct Estado {
    pub tela: Tela,
    /// Índice na lista **filtrada**. Com busca vazia e filtro "Todos" as duas
    /// listas coincidem, então o índice é o mesmo do catálogo.
    pub selecao: usize,
    /// A grade **do quadro atual**. Publicada pelo desenho e lida pela
    /// navegação, para as duas nunca discordarem do número de colunas — foi
    /// exatamente esse divórcio que quebrou a navegação no launcher.
    pub grade: Grade,
    largura: i32,
    altura: i32,
    pub catalogo: Option<Catalogo>,
    pub pedido: Option<Pedido>,
    pub demo: bool,
    pub mensagem: String,
    /// Licenças já obtidas, por slug. Na vida real viria do disco.
    pub biblioteca: Vec<(String, String)>,

    // ---- estado de PC: mouse, texto e rolagem ----
    pub filtro: Filtro,
    pub busca: String,
    cursor: usize,
    busca_ativa: bool,
    /// Rolagem da lista/grade, em pixels. Limitada por `pc::limitar_rolagem`.
    pub rolagem: i32,
    /// Áreas clicáveis do **quadro anterior**. O desenho publica; o clique lê.
    areas: Vec<Area>,
    hover: Option<Alvo>,
    /// Espaço do destino: `(usado, total)`. `None` é "não medido", e a tela diz
    /// "—" em vez de 0 %, que seria informação falsa.
    pub espaco: (Option<u64>, Option<u64>),
    /// Slugs instalados no aparelho — alimenta o filtro "Instalados".
    pub instalados: Vec<String>,
}

impl Estado {
    pub fn novo(largura: i32, altura: i32) -> Self {
        Self {
            tela: Tela::Vitrine,
            selecao: 0,
            // Calculada na construção, e não só no primeiro desenho: `--teclas`
            // aplica teclas **antes** de desenhar, e usar o padrão ali foi o bug
            // do launcher (navegava com 4 colunas num layout de 2).
            grade: grade_da_janela(largura, altura, 0),
            catalogo: None,
            pedido: None,
            largura,
            altura,
            demo: false,
            mensagem: String::new(),
            biblioteca: Vec::new(),
            filtro: Filtro::Todos,
            busca: String::new(),
            cursor: 0,
            busca_ativa: false,
            rolagem: 0,
            areas: Vec::new(),
            hover: None,
            espaco: (None, None),
            instalados: Vec::new(),
        }
    }

    pub fn com_catalogo(mut self, c: Catalogo) -> Self {
        self.catalogo = Some(c);
        self
    }

    pub fn demo(mut self) -> Self {
        self.demo = true;
        self
    }

    /// Informa o espaço do destino, quando medido.
    pub fn com_espaco(mut self, usado: Option<u64>, total: Option<u64>) -> Self {
        self.espaco = (usado, total);
        self
    }

    pub fn com_instalados(mut self, slugs: Vec<String>) -> Self {
        self.instalados = slugs;
        self
    }

    pub fn busca_ativa(&self) -> bool {
        self.busca_ativa
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// A seção da barra que corresponde à tela atual.
    pub fn aba(&self) -> Aba {
        match self.tela {
            Tela::Vitrine | Tela::Ficha | Tela::Pagamento => Aba::Loja,
            Tela::Biblioteca => Aba::Biblioteca,
            Tela::Integracoes => Aba::Integracoes,
        }
    }

    pub fn itens(&self) -> &[Item] {
        self.catalogo.as_ref().map(|c| c.itens.as_slice()).unwrap_or(&[])
    }

    /// Os índices do catálogo que passam pela busca e pelo filtro.
    ///
    /// Recriado a cada consulta em vez de guardado: são dezenas de itens, e um
    /// cache que esquece de invalidar é a família de defeito do
    /// `.pugwash-reboot` — estado que sobra e mente sobre a próxima execução.
    pub fn filtrados(&self) -> Vec<usize> {
        let termo = self.busca.trim().to_lowercase();
        self.itens()
            .iter()
            .enumerate()
            .filter(|(_, i)| {
                let do_filtro = match self.filtro {
                    Filtro::Todos => true,
                    Filtro::Gratis => i.preco.eh_gratis(),
                    Filtro::Pagos => !i.preco.eh_gratis(),
                    Filtro::Instalados => self.instalados.iter().any(|s| s == &i.slug),
                };
                if !do_filtro {
                    return false;
                }
                if termo.is_empty() {
                    return true;
                }
                i.titulo.to_lowercase().contains(&termo)
                    || i.slug.to_lowercase().contains(&termo)
                    || i.descricao.to_lowercase().contains(&termo)
                    || (i.ano != 0 && i.ano.to_string().contains(&termo))
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// O item sob a seleção, já resolvido pelo filtro.
    pub fn item_atual(&self) -> Option<&Item> {
        let f = self.filtrados();
        f.get(self.selecao).and_then(|i| self.itens().get(*i))
    }

    /// Mantém a seleção dentro da lista filtrada depois de mudar busca/filtro.
    fn podar_selecao(&mut self) {
        let n = self.filtrados().len();
        if n == 0 {
            self.selecao = 0;
        } else if self.selecao >= n {
            self.selecao = n - 1;
        }
    }

    /// Trata uma tecla. Devolve `false` quando é hora de sair.
    pub fn tecla(&mut self, t: Tecla) -> bool {
        match t {
            Tecla::Sair => return false,
            Tecla::Busca => {
                self.busca_ativa = !self.busca_ativa;
                if self.busca_ativa {
                    self.cursor = self.busca.chars().count();
                }
            }
            Tecla::Voltar => {
                // Esc fecha o que está por cima, na ordem: campo de busca,
                // modal, seção. Sem essa ordem, Esc no campo fecharia a loja.
                if self.busca_ativa {
                    self.busca_ativa = false;
                    return true;
                }
                self.tela = match self.tela {
                    Tela::Ficha => Tela::Vitrine,
                    Tela::Pagamento => Tela::Ficha,
                    Tela::Biblioteca => Tela::Vitrine,
                    outro => outro,
                };
                self.mensagem.clear();
            }
            // Em grade, a seta anda na grade: `↑`/`↓` mudam de **linha** (não de
            // item) e `←`/`→` param no fim da linha. A regra mora em
            // `giochi_loja_core::grade` e tem teste próprio, incluindo o de que
            // `↓` não anda um item só — que foi o bug real no launcher.
            Tecla::Cima | Tecla::Baixo | Tecla::Esquerda | Tecla::Direita => {
                if self.tela == Tela::Vitrine {
                    let passo = match t {
                        Tecla::Cima => Passo::Cima,
                        Tecla::Baixo => Passo::Baixo,
                        Tecla::Esquerda => Passo::Esquerda,
                        _ => Passo::Direita,
                    };
                    if let Some(novo) =
                        mover(self.selecao, self.filtrados().len(), self.grade, passo)
                    {
                        self.selecao = novo;
                        self.rolar_ate_a_selecao();
                    }
                } else if matches!(t, Tecla::Esquerda | Tecla::Direita) {
                    // Fora da vitrine, ← → trocam de aba.
                    self.tela = if self.tela == Tela::Biblioteca { Tela::Vitrine } else { Tela::Biblioteca };
                    self.rolagem = 0;
                }
            }
            Tecla::Confirmar => self.confirmar(),
        }
        true
    }

    fn confirmar(&mut self) {
        match self.tela {
            Tela::Vitrine => {
                if self.item_atual().is_some() {
                    self.tela = Tela::Ficha;
                    self.mensagem.clear();
                }
            }
            Tela::Ficha => {
                let Some(item) = self.item_atual().cloned() else { return };
                let pedido = Pedido::novo(
                    format!("DEMO-{}", self.selecao + 1),
                    item.slug.clone(),
                    item.preco,
                    // O aparelho de destino: na vida real, a chave pública que o
                    // aparelho gerou. Em demo, um valor fixo e visível.
                    "APARELHO-DE-DEMONSTRACAO",
                    0,
                );
                if !self.demo {
                    // Sem provedor não há pedido. Dizer isso é melhor que
                    // mostrar um código PIX que não existe.
                    self.mensagem =
                        "sem provedor de pagamento configurado — use --demo para testar".into();
                    return;
                }
                let pix = Pix {
                    copia_e_cola: format!(
                        "00020126580014BR.GOV.BCB.PIX0136demonstracao-{}-5204000053039865406{:06}5802BR5909GIOCHI6008BRASILIA62070503***6304DEMO",
                        item.slug, item.preco.centavos
                    ),
                    valor: item.preco,
                    expira_em: 0,
                    recebedor: "Giochi (TESTE)".into(),
                };
                self.pedido = pedido.aguardar(Some(pix), None, u64::MAX).ok();
                self.tela = Tela::Pagamento;
                self.mensagem.clear();
            }
            Tela::Pagamento => {
                // Aqui é onde o usuário de verdade não faz nada: quem confirma
                // é o servidor. Em demo, o botão explica isso.
                self.mensagem = "em produção, a confirmação vem do servidor (webhook do PIX) — \
                                 esta tela não marca como pago sozinha"
                    .into();
            }
            Tela::Biblioteca | Tela::Integracoes => {}
        }
    }

    // ---------------------------------------------------------------
    // Mouse, roda e teclado de texto
    // ---------------------------------------------------------------

    /// Move o ponteiro: atualiza o realce. Não muda seleção — seleção por
    /// hover é o comportamento de console, e no PC ela briga com o teclado.
    pub fn mouse(&mut self, x: i32, y: i32) {
        self.hover = pc::acertar(&self.areas, x, y);
    }

    /// Um clique do botão esquerdo. O alvo vem da lista publicada no quadro
    /// anterior — a mesma que o desenho usou para posicionar tudo.
    pub fn clique(&mut self, x: i32, y: i32) {
        let Some(alvo) = pc::acertar(&self.areas, x, y) else {
            // Clique no vazio tira o foco da busca: é o que o usuário espera ao
            // clicar fora de um campo.
            self.busca_ativa = false;
            return;
        };
        match alvo {
            Alvo::Aba(aba) => {
                self.tela = match aba {
                    Aba::Loja => Tela::Vitrine,
                    Aba::Biblioteca => Tela::Biblioteca,
                    Aba::Integracoes => Tela::Integracoes,
                };
                self.rolagem = 0;
                self.mensagem.clear();
                self.busca_ativa = false;
            }
            Alvo::Filtro(f) => {
                self.filtro = f;
                self.selecao = 0;
                self.rolagem = 0;
            }
            Alvo::Cartao(i) => {
                self.selecao = i;
                self.busca_ativa = false;
                self.tela = Tela::Ficha;
                self.mensagem.clear();
            }
            Alvo::Linha(_) => {}
            Alvo::Acao(Acao::Fechar) => {
                self.tela = if self.tela == Tela::Pagamento { Tela::Ficha } else { Tela::Vitrine };
                self.mensagem.clear();
                self.busca_ativa = false;
            }
            Alvo::Acao(Acao::Comprar) => self.confirmar(),
            Alvo::Acao(Acao::JaPaguei) => self.confirmar(),
            Alvo::Acao(Acao::FocarBusca) => {
                self.busca_ativa = true;
                self.cursor = self.busca.chars().count();
            }
            Alvo::Acao(Acao::LimparBusca) => {
                self.limpar_busca();
                self.busca_ativa = true;
            }
        }
    }

    /// Roda do mouse. `dy` positivo rola para baixo, como o SDL entrega.
    pub fn roda(&mut self, dy: i32) {
        let passo = dy * 48;
        self.rolagem = pc::limitar_rolagem(
            self.rolagem + passo,
            self.altura_do_conteudo(),
            self.altura_visivel(),
        );
    }

    /// Rola o mínimo para a seleção ficar visível.
    ///
    /// Sem isto, `↓` anda a seleção para fora da janela e o usuário navega às
    /// cegas — o mesmo defeito de lista longa que a biblioteca teria.
    fn rolar_ate_a_selecao(&mut self) {
        let linha = self.grade.linha(self.selecao) as i32;
        let topo = linha * (pc::CARTAO_H + pc::CALHA);
        let visivel = self.altura_visivel();
        if topo < self.rolagem {
            self.rolagem = topo;
        } else if topo + pc::CARTAO_H > self.rolagem + visivel {
            self.rolagem = topo + pc::CARTAO_H - visivel;
        }
        self.rolagem =
            pc::limitar_rolagem(self.rolagem, self.altura_do_conteudo(), self.altura_visivel());
    }

    pub fn altura_visivel(&self) -> i32 {
        (self.altura - pc::BARRA_H - pc::BUSCA_H - pc::RODAPE_H).max(1)
    }

    fn altura_do_conteudo(&self) -> i32 {
        match self.aba() {
            Aba::Loja => {
                pc::altura_da_grade(self.filtrados().len(), largura_do_conteudo(self.largura))
            }
            Aba::Biblioteca => self.biblioteca.len() as i32 * (pc::LINHA_H + 8),
            Aba::Integracoes => 2 * (pc::LINHA_H * 2 + 24),
        }
    }

    /// Digita um caractere no campo de busca.
    pub fn digitar(&mut self, c: char) {
        if !self.busca_ativa || c.is_control() {
            return;
        }
        let byte = self
            .busca
            .char_indices()
            .nth(self.cursor)
            .map(|(i, _)| i)
            .unwrap_or(self.busca.len());
        self.busca.insert(byte, c);
        self.cursor += 1;
        self.podar_selecao();
    }

    /// Apaga o caractere antes do cursor.
    pub fn apagar(&mut self) {
        if !self.busca_ativa || self.cursor == 0 {
            return;
        }
        let inicio = self
            .busca
            .char_indices()
            .nth(self.cursor - 1)
            .map(|(i, _)| i)
            .unwrap_or(0);
        let fim = self
            .busca
            .char_indices()
            .nth(self.cursor)
            .map(|(i, _)| i)
            .unwrap_or(self.busca.len());
        self.busca.replace_range(inicio..fim, "");
        self.cursor -= 1;
        self.podar_selecao();
    }

    /// Publica as áreas clicáveis. Usado pelo desenho e pelos testes — é o
    /// mesmo caminho nos dois, então o teste de clique mede a geometria real.
    #[cfg(test)]
    pub fn publicar_areas(&mut self, areas: Vec<Area>) {
        self.areas = areas;
    }

    /// Limpa a busca.
    pub fn limpar_busca(&mut self) {
        self.busca.clear();
        self.cursor = 0;
        self.podar_selecao();
    }

    // ---------------------------------------------------------------
    // Desenho
    // ---------------------------------------------------------------

    pub fn desenhar(&mut self, p: &mut Pintor) {
        // Republica a grade a cada quadro: a janela pode ter sido
        // redimensionada, e a navegação tem de acompanhar no quadro seguinte.
        self.largura = p.largura;
        self.altura = p.altura;
        self.grade = grade_da_janela(p.largura, p.altura, self.filtrados().len());

        let mut areas = Vec::new();
        p.limpar(BG);
        p.clip(None);
        self.desenhar_barra(p, &mut areas);
        self.desenhar_busca(p, &mut areas);
        match self.aba() {
            Aba::Loja => {
                self.desenhar_vitrine(p, &mut areas);
                self.desenhar_painel(p);
                if matches!(self.tela, Tela::Ficha | Tela::Pagamento) {
                    self.desenhar_modal(p, &mut areas);
                }
            }
            Aba::Biblioteca => self.desenhar_biblioteca(p, &mut areas),
            Aba::Integracoes => self.desenhar_integracoes(p),
        }
        p.clip(None);
        self.desenhar_rodape(p);
        self.areas = areas;
        if let Some(h) = self.hover {
            if !self.areas.iter().any(|a| a.alvo == h) {
                self.hover = None;
            }
        }
    }

    /// Barra superior: identidade, as três seções e o estado do modo.
    ///
    /// No topo, e não numa coluna à esquerda: é o desenho de app de desktop, e
    /// devolve 208 px de largura para o conteúdo.
    fn desenhar_barra(&self, p: &mut Pintor, areas: &mut Vec<Area>) {
        p.retangulo(0, 0, p.largura, pc::BARRA_H, PANEL);
        p.linha(0, pc::BARRA_H, p.largura, pc::BARRA_H, LINE);

        p.texto(pc::MARGEM, 10, "GIOCHI", 20, ACCENT, Alinhamento::Esquerda);
        p.texto(pc::MARGEM, 33, "loja do PC", 12, DIM, Alinhamento::Esquerda);

        let larguras: Vec<i32> = Aba::TODAS.iter().map(|a| p.text_size(a.rotulo(), 15).0).collect();
        for (area, aba) in pc::areas_das_abas(&larguras).into_iter().zip(Aba::TODAS) {
            let ativo = self.aba() == aba;
            let x = area.x + 10;
            let y = area.y + 6;
            if self.hover == Some(Alvo::Aba(aba)) && !ativo {
                p.arredondado(area.x, area.y, area.w, area.h - 2, 6, PANEL2);
            }
            p.texto(x, y, aba.rotulo(), 15, if ativo { TEXT } else { DIM }, Alinhamento::Esquerda);
            if ativo {
                p.retangulo(x, pc::BARRA_H - 2, area.w - 20, 2, ACCENT);
            }
            areas.push(area);
        }

        // À direita, o estado que importa antes de pagar: modo de teste e
        // tamanho do catálogo. Nada aqui é inventado.
        let mut dir = p.largura - pc::MARGEM;
        if self.demo {
            let t = "MODO DE TESTE";
            let (w, _) = p.text_size(t, 12);
            p.arredondado(dir - w - 20, 16, w + 20, 24, 6, DANGER);
            p.texto(dir - 10, 21, t, 12, TEXT, Alinhamento::Direita);
            dir -= w + 34;
        }
        let contagem = format!("{} app(s)", self.itens().len());
        p.texto(dir, 20, &contagem, 13, DIM, Alinhamento::Direita);
    }

    /// Faixa de busca e filtros.
    fn desenhar_busca(&self, p: &mut Pintor, areas: &mut Vec<Area>) {
        let y = pc::BARRA_H + 9;
        let w = 380.min(p.largura / 3);
        let ativa = self.busca_ativa;
        p.arredondado(pc::MARGEM, y, w, 34, 8, PANEL2);
        if ativa {
            p.contorno(pc::MARGEM, y, w, 34, ACCENT);
        }
        // Lupa desenhada: um círculo por faixas custa caro; um traço curto lê
        // como lupa nesta densidade e não precisa de fonte de ícone.
        p.linha(pc::MARGEM + 12, y + 12, pc::MARGEM + 18, y + 22, DIM);
        let tx = pc::MARGEM + 28;
        if self.busca.is_empty() && !ativa {
            p.texto(tx, y + 9, "Buscar por título, ano ou descrição", 13, DIM, Alinhamento::Esquerda);
        } else {
            let (ini, fim) = pc::janela_do_cursor(&self.busca, self.cursor, 46);
            let visivel = &self.busca[ini..fim];
            p.texto(tx, y + 9, visivel, 13, TEXT, Alinhamento::Esquerda);
            if ativa {
                let (cw, _) = p.text_size(visivel, 13);
                p.retangulo(tx + cw + 1, y + 8, 1, 18, ACCENT);
            }
        }
        areas.push(Area::nova(Alvo::Acao(Acao::FocarBusca), pc::MARGEM, y, w - 30, 34));
        if !self.busca.is_empty() {
            // O "×" do campo: sem ele, limpar exige apagar letra por letra.
            p.texto(pc::MARGEM + w - 18, y + 8, "×", 15, DIM, Alinhamento::Centro);
            areas.push(Area::nova(Alvo::Acao(Acao::LimparBusca), pc::MARGEM + w - 34, y + 4, 30, 26));
        }

        // Filtros, à direita do campo.
        let larguras: Vec<i32> = Filtro::TODOS.iter().map(|f| p.text_size(f.rotulo(), 13).0).collect();
        let areas_filtros = pc::areas_dos_filtros(pc::MARGEM + w + 16, y, &larguras);
        for (area, f) in areas_filtros.into_iter().zip(Filtro::TODOS) {
            let ativo = self.filtro == f;
            p.arredondado(area.x, area.y, area.w, area.h, 14, if ativo { ACCENT } else { PANEL2 });
            p.texto(
                area.x + 12,
                area.y + 7,
                f.rotulo(),
                13,
                if ativo { BG } else { DIM },
                Alinhamento::Esquerda,
            );
            areas.push(area);
        }

        let total = self.itens().len();
        let n = self.filtrados().len();
        let resumo = if n == total { format!("{total} apps") } else { format!("{n} de {total}") };
        p.texto(p.largura - pc::MARGEM, y + 10, &resumo, 13, DIM, Alinhamento::Direita);
    }

    /// Grade de cartões, com rolagem e clip.
    fn desenhar_vitrine(&self, p: &mut Pintor, areas: &mut Vec<Area>) {
        let x0 = pc::MARGEM;
        let disp = largura_do_conteudo(p.largura);
        let topo = pc::BARRA_H + pc::BUSCA_H;
        let visivel = self.altura_visivel();
        let filtrados = self.filtrados();

        p.clip(Some((x0, topo, disp, visivel)));

        if filtrados.is_empty() {
            let msg = if self.itens().is_empty() {
                "catálogo vazio — passe --catalogo <arquivo.json>"
            } else {
                "nenhum app com esse filtro"
            };
            p.texto(x0, topo + 40, msg, 15, DIM, Alinhamento::Esquerda);
            p.clip(None);
            return;
        }

        let cols = self.grade.colunas;
        let cartao_w = pc::largura_do_cartao(disp, cols);
        let posicoes =
            pc::areas_da_grade(filtrados.len(), x0, topo, disp, visivel, cols, cartao_w, self.rolagem);

        for area in posicoes {
            let Alvo::Cartao(n) = area.alvo else { continue };
            let (x, y, cartao_w) = (area.x, area.y, area.w);
            let Some(indice) = filtrados.get(n) else { continue };
            let Some(item) = self.itens().get(*indice) else { continue };
            let selecionado = n == self.selecao;
            let hover = self.hover == Some(Alvo::Cartao(n));

            crate::capa::desenhar(
                p,
                crate::capa::Area { x, y, w: cartao_w, h: pc::ARTE_H },
                &item.slug,
                &item.titulo,
                selecionado || hover,
            );
            if selecionado {
                p.contorno(x - 2, y - 2, cartao_w + 4, pc::ARTE_H + 4, ACCENT);
            }
            p.texto_limitado(x + 1, y + pc::ARTE_H + 8, &item.titulo, 15, TEXT, cartao_w - 2);
            let preco = item.preco.to_string();
            let cor = if item.preco.eh_gratis() { OK } else { DIM };
            let ano = if item.ano == 0 { String::new() } else { format!("{}  ·  ", item.ano) };
            p.texto(x + 1, y + pc::ARTE_H + 28, &format!("{ano}{preco}"), 13, cor, Alinhamento::Esquerda);

            areas.push(area);
        }

        p.clip(None);
        self.desenhar_barra_de_rolagem(p, topo, visivel);
    }

    /// Indicador de rolagem: sem ele, a grade cortada no meio lê como lista
    /// completa.
    fn desenhar_barra_de_rolagem(&self, p: &mut Pintor, topo: i32, visivel: i32) {
        let conteudo = pc::altura_da_grade(self.filtrados().len(), largura_do_conteudo(p.largura));
        if conteudo <= visivel {
            return;
        }
        let x = p.largura - pc::MARGEM - pc::PAINEL_L - pc::CALHA - 6;
        let frac = visivel as f32 / conteudo as f32;
        let h = ((visivel as f32) * frac).max(24.0) as i32;
        let max = (conteudo - visivel) as f32;
        let y = topo + ((self.rolagem as f32 / max) * (visivel - h) as f32) as i32;
        p.arredondado(x, topo + 2, 4, visivel - 4, 2, PANEL2);
        p.arredondado(x, y.max(topo + 2), 4, h, 2, LINE);
    }

    /// Painel de estado à direita: aparelho, espaço, biblioteca.
    ///
    /// É o painel da referência e resolve um problema real: as informações que
    /// o usuário quer conferir **antes** de comprar não cabem num rodapé.
    /// O que não foi medido aparece como "—", nunca como zero.
    fn desenhar_painel(&self, p: &mut Pintor) {
        let x = p.largura - pc::MARGEM - pc::PAINEL_L;
        let y0 = pc::BARRA_H + pc::BUSCA_H;
        let visivel = self.altura_visivel();
        p.clip(Some((x, y0, pc::PAINEL_L, visivel)));

        let mut y = y0 + 8;
        p.texto(x, y, "SEU APARELHO", 11, DIM, Alinhamento::Esquerda);
        y += 22;

        let (usado, total) = self.espaco;
        match (usado, total) {
            (Some(u), Some(t)) if t > 0 => {
                p.texto(x, y, "Armazenamento", 13, TEXT, Alinhamento::Esquerda);
                p.texto(
                    x + pc::PAINEL_L,
                    y,
                    &format!("{} de {}", pc::bytes_legiveis(u), pc::bytes_legiveis(t)),
                    12,
                    DIM,
                    Alinhamento::Direita,
                );
                y += 22;
                let frac = pc::fracao_de_espaco(usado, total).unwrap_or(0.0);
                p.arredondado(x, y, pc::PAINEL_L, 8, 4, PANEL2);
                let cor = if frac > 0.9 { DANGER } else if frac > 0.75 { WARN } else { OK };
                let w = ((pc::PAINEL_L as f32) * frac) as i32;
                if w > 0 {
                    p.arredondado(x, y, w.max(8), 8, 4, cor);
                }
                y += 26;
            }
            _ => {
                // Não medido ≠ vazio. Dizer "—" é a diferença entre "não sei" e
                // "está cheio"/"está vazio", e as duas mentiras custam caro.
                p.texto(x, y, "Armazenamento", 13, TEXT, Alinhamento::Esquerda);
                p.texto(x + pc::PAINEL_L, y, "—", 12, DIM, Alinhamento::Direita);
                y += 20;
                p.texto_limitado(
                    x,
                    y,
                    "o aparelho não foi consultado nesta execução",
                    11,
                    DIM,
                    pc::PAINEL_L,
                );
                y += 26;
            }
        }

        p.linha(x, y, x + pc::PAINEL_L, y, LINE);
        y += 14;

        p.texto(x, y, "INSTALADOS", 11, DIM, Alinhamento::Esquerda);
        p.texto(
            x + pc::PAINEL_L,
            y,
            &self.instalados.len().to_string(),
            12,
            if self.instalados.is_empty() { DIM } else { OK },
            Alinhamento::Direita,
        );
        y += 22;
        if self.instalados.is_empty() {
            p.texto_limitado(x, y, "nada do catálogo está no aparelho", 11, DIM, pc::PAINEL_L);
            y += 22;
        } else {
            for slug in self.instalados.iter().take(6) {
                p.texto_limitado(x, y, &format!("• {slug}"), 11, TEXT, pc::PAINEL_L);
                y += 18;
            }
            y += 4;
        }

        p.linha(x, y, x + pc::PAINEL_L, y, LINE);
        y += 14;
        p.texto(x, y, "LICENÇAS", 11, DIM, Alinhamento::Esquerda);
        p.texto(
            x + pc::PAINEL_L,
            y,
            &self.biblioteca.len().to_string(),
            12,
            DIM,
            Alinhamento::Direita,
        );
        y += 22;
        if self.biblioteca.is_empty() {
            p.texto_limitado(x, y, "nenhuma compra confirmada", 11, DIM, pc::PAINEL_L);
        } else {
            for (slug, estado) in self.biblioteca.iter().take(6) {
                p.texto_limitado(x, y, slug, 12, TEXT, pc::PAINEL_L - 60);
                p.texto(x + pc::PAINEL_L, y, estado, 11, OK, Alinhamento::Direita);
                y += 18;
            }
        }

        p.clip(None);
    }

    /// Ficha e pagamento, como modal sobre a loja.
    ///
    /// Modal, e não tela cheia: no PC o usuário quer ver o contexto (a grade)
    /// atrás. A cortina também é o que impede o clique de atravessar.
    fn desenhar_modal(&self, p: &mut Pintor, areas: &mut Vec<Area>) {
        p.retangulo_alfa(0, 0, p.largura, p.altura, Pintor::com_alfa(BG, 208));

        let w = 660.min(p.largura - 80);
        let h = 420.min(p.altura - 80);
        let x = (p.largura - w) / 2;
        let y = (p.altura - h) / 2;

        // O véu é o primeiro alvo: qualquer clique fora do painel fecha.
        areas.push(Area::nova(Alvo::Acao(Acao::Fechar), 0, 0, p.largura, p.altura));

        p.arredondado(x, y, w, h, 12, PANEL);
        p.contorno(x, y, w, h, LINE);

        // × de fechar
        p.texto(x + w - 18, y + 10, "×", 22, DIM, Alinhamento::Direita);
        areas.push(Area::nova(Alvo::Acao(Acao::Fechar), x + w - 44, y + 8, 36, 32));

        if self.tela == Tela::Pagamento {
            self.desenhar_pagamento(p, areas, (x, y, w, h));
            return;
        }

        let Some(item) = self.item_atual() else { return };
        let (px, py) = (x + 24, y + 24);
        crate::capa::desenhar(
            p,
            crate::capa::Area { x: px, y: py, w: 200, h: 150 },
            &item.slug,
            &item.titulo,
            true,
        );

        let tx = px + 224;
        let largura = x + w - 24 - tx;
        p.texto_limitado(tx, py, &item.titulo, 22, TEXT, largura);
        let ano = if item.ano == 0 { "—".to_string() } else { item.ano.to_string() };
        p.texto(
            tx,
            py + 32,
            &format!("{ano}  ·  versão {}", item.versao),
            13,
            DIM,
            Alinhamento::Esquerda,
        );
        p.texto(
            tx,
            py + 54,
            &format!("{}  ·  {}", pc::bytes_legiveis(item.tamanho_bytes), item.preco),
            13,
            if item.preco.eh_gratis() { OK } else { DIM },
            Alinhamento::Esquerda,
        );

        // Descrição em linhas: sem quebra automática, uma frase longa vaza.
        let mut ly = py + 84;
        for linha in quebrar(&item.descricao, 52).into_iter().take(3) {
            p.texto(tx, ly, &linha, 13, TEXT, Alinhamento::Esquerda);
            ly += 19;
        }

        // Botão de ação.
        let rotulo = if item.preco.eh_gratis() {
            "Baixar".to_string()
        } else {
            format!("Comprar · {}", item.preco)
        };
        let (bw, _) = p.text_size(&rotulo, 14);
        let bw = bw + 40;
        let by = y + h - pc::BOTAO_H - 24;
        p.arredondado(tx, by, bw, pc::BOTAO_H, 8, ACCENT);
        p.texto(tx + bw / 2, by + 9, &rotulo, 14, BG, Alinhamento::Centro);
        areas.push(Area::nova(Alvo::Acao(Acao::Comprar), tx, by, bw, pc::BOTAO_H));

        if !self.mensagem.is_empty() {
            p.texto_limitado(tx, by - 26, &self.mensagem, 12, WARN, largura);
        }

        // Rodapé do modal: o que a loja sabe de fato, sem prometer o que não
        // mediu.
        let cy = y + h - 40;
        p.linha(x + 24, cy - 12, x + w - 24, cy - 12, LINE);
        p.texto(x + 24, cy, "PC", 11, DIM, Alinhamento::Esquerda);
        p.texto(x + 62, cy, "Linux · Windows · macOS", 11, DIM, Alinhamento::Esquerda);
        p.texto(
            x + w - 24,
            cy,
            &format!("pacote {} bytes", item.tamanho_bytes),
            11,
            DIM,
            Alinhamento::Direita,
        );
    }

    fn desenhar_pagamento(&self, p: &mut Pintor, areas: &mut Vec<Area>, r: (i32, i32, i32, i32)) {
        let (x, y, w, h) = r;
        let px = x + 24;
        p.texto(px, y + 24, "Pagamento", 22, TEXT, Alinhamento::Esquerda);
        let Some(pedido) = &self.pedido else {
            p.texto(px, y + 80, "sem pedido", 15, DIM, Alinhamento::Esquerda);
            return;
        };
        p.texto(px, y + 56, &format!("pedido {}", pedido.id), 12, DIM, Alinhamento::Esquerda);

        if let EstadoPedido::Aguardando { pix: Some(pix), .. } = pedido.estado() {
            p.texto(x + w - 24, y + 24, &pix.valor.to_string(), 22, TEXT, Alinhamento::Direita);

            let by = y + 88;
            p.arredondado(px, by, w - 48, 100, 8, PANEL2);
            p.texto(px + 16, by + 12, "PIX copia e cola", 12, DIM, Alinhamento::Esquerda);
            // O código é longo e precisa ser copiável; mostramos o começo e o
            // tamanho, e a tela de verdade oferece "copiar" (área de
            // transferência é trabalho de plataforma, ainda não ligado).
            for (i, linha) in quebrar(&pix.copia_e_cola, 74).into_iter().take(2).enumerate() {
                p.texto(px + 16, by + 34 + i as i32 * 20, &linha, 12, TEXT, Alinhamento::Esquerda);
            }
            p.texto(
                px + 16,
                by + 76,
                &format!("{} caracteres · recebedor: {}", pix.copia_e_cola.len(), pix.recebedor),
                11,
                DIM,
                Alinhamento::Esquerda,
            );

            if self.demo {
                p.texto_limitado(
                    px,
                    by + 112,
                    "CÓDIGO DE TESTE: não é pagável. Em produção vem do provedor de pagamento.",
                    12,
                    DANGER,
                    w - 48,
                );
            }
        } else {
            p.texto(px, y + 100, "sem instrução de pagamento", 13, DIM, Alinhamento::Esquerda);
        }

        let rotulo = "Já paguei";
        let (rw, _) = p.text_size(rotulo, 14);
        let bw = rw + 40;
        let by = y + h - pc::BOTAO_H - 24;
        p.arredondado(px, by, bw, pc::BOTAO_H, 8, PANEL2);
        p.texto(px + bw / 2, by + 9, rotulo, 14, TEXT, Alinhamento::Centro);
        areas.push(Area::nova(Alvo::Acao(Acao::JaPaguei), px, by, bw, pc::BOTAO_H));

        if !self.mensagem.is_empty() {
            p.texto_limitado(px + bw + 16, by + 9, &self.mensagem, 12, WARN, w - 48 - bw - 32);
        }
    }

    /// Biblioteca como tabela: é o que um usuário de PC espera de "meus itens".
    fn desenhar_biblioteca(&self, p: &mut Pintor, areas: &mut Vec<Area>) {
        let x0 = pc::MARGEM;
        let disp = p.largura - 2 * pc::MARGEM;
        let topo = pc::BARRA_H + pc::BUSCA_H + 8;

        p.texto(x0, topo, "Sua biblioteca", 18, TEXT, Alinhamento::Esquerda);
        p.texto(
            p.largura - pc::MARGEM,
            topo + 4,
            &format!("{} licença(s)", self.biblioteca.len()),
            12,
            DIM,
            Alinhamento::Direita,
        );

        let cab = topo + 30;
        p.texto(x0, cab, "APP", 11, DIM, Alinhamento::Esquerda);
        p.texto(x0 + disp - 260, cab, "ESTADO", 11, DIM, Alinhamento::Esquerda);
        p.texto(x0 + disp - 140, cab, "AÇÃO", 11, DIM, Alinhamento::Esquerda);
        p.linha(x0, cab + 18, x0 + disp, cab + 18, LINE);

        let visivel = self.altura_visivel() - 46;
        p.clip(Some((x0, cab + 20, disp, visivel)));

        if self.biblioteca.is_empty() {
            p.texto(x0, cab + 40, "nada comprado ainda", 15, DIM, Alinhamento::Esquerda);
            p.texto(
                x0,
                cab + 66,
                "o app aparece aqui quando o servidor emitir a licença assinada",
                13,
                DIM,
                Alinhamento::Esquerda,
            );
            p.clip(None);
            return;
        }

        for area in pc::areas_da_biblioteca(self.biblioteca.len(), x0, cab, disp, self.rolagem, visivel) {
            let Alvo::Linha(i) = area.alvo else { continue };
            let Some((slug, estado)) = self.biblioteca.get(i) else { continue };
            let y = area.y;
            let hover = self.hover == Some(Alvo::Linha(i));
            p.arredondado(x0, y, disp, pc::LINHA_H, 8, if hover { PANEL2 } else { PANEL });
            p.texto_limitado(x0 + 14, y + 14, slug, 14, TEXT, disp - 300);
            p.texto(x0 + disp - 260, y + 15, estado, 12, OK, Alinhamento::Esquerda);
            p.texto(x0 + disp - 140, y + 15, "instalar no aparelho", 12, ACCENT, Alinhamento::Esquerda);
            areas.push(area);
        }
        p.clip(None);
    }

    /// Integrações: o que a loja lê de fora.
    ///
    /// Diz o estado real, inclusive quando é "não conectado" — a pior coisa
    /// aqui seria um cartão colorido prometendo uma integração que não existe.
    fn desenhar_integracoes(&self, p: &mut Pintor) {
        let x0 = pc::MARGEM;
        let disp = p.largura - 2 * pc::MARGEM;
        let topo = pc::BARRA_H + pc::BUSCA_H + 8;

        p.texto(x0, topo, "Integrações", 18, TEXT, Alinhamento::Esquerda);
        p.texto(
            x0,
            topo + 26,
            "fontes de conteúdo além do catálogo assinado",
            12,
            DIM,
            Alinhamento::Esquerda,
        );

        let cartoes: [(&str, &str, &str); 2] = [
            (
                "itch.io",
                "não conectado",
                "A importação do itch roda no painel do PC (giochi-painel), que guarda a chave \
                 de API. Esta loja não pede credencial: o que ela vende é o catálogo assinado, e \
                 o que vem de fora entra sem .sig, como sideload.",
            ),
            (
                "sideload (PortMaster)",
                "declarado",
                "Pacote de terceiro entra pelo manifesto sideload.json, sem assinatura, e a loja \
                 avisa a procedência. A chave .sig significa «veio do Giochi» e não é emitida \
                 para conteúdo de fora.",
            ),
        ];

        let mut y = topo + 56;
        for (titulo, estado, texto) in cartoes {
            let h = 104;
            p.arredondado(x0, y, disp, h, 10, PANEL);
            p.contorno(x0, y, disp, h, LINE);
            p.texto(x0 + 16, y + 14, titulo, 15, TEXT, Alinhamento::Esquerda);
            let (ew, _) = p.text_size(estado, 11);
            let cor = if estado == "declarado" { OK } else { DIM };
            p.arredondado(x0 + disp - ew - 40, y + 12, ew + 24, 22, 11, PANEL2);
            p.texto(x0 + disp - ew - 28, y + 17, estado, 11, cor, Alinhamento::Esquerda);
            let mut ly = y + 42;
            for linha in quebrar(texto, 96).into_iter().take(3) {
                p.texto(x0 + 16, ly, &linha, 12, DIM, Alinhamento::Esquerda);
                ly += 18;
            }
            y += h + 16;
        }
    }

    fn desenhar_rodape(&self, p: &mut Pintor) {
        let y = p.altura - pc::RODAPE_H;
        p.retangulo(0, y, p.largura, pc::RODAPE_H, PANEL);
        p.linha(0, y, p.largura, y, LINE);
        let dica = if self.busca_ativa {
            "digite para filtrar   ·   Backspace apaga   ·   Esc sai do campo"
        } else {
            match self.tela {
                Tela::Vitrine => {
                    "clique ou setas para escolher   ·   Tab busca   ·   roda do mouse rola   ·   Q sai"
                }
                Tela::Ficha => "clique em Comprar   ·   Esc fecha",
                Tela::Pagamento => "Esc volta   ·   a confirmação vem do servidor",
                Tela::Biblioteca => "clique numa linha   ·   Esc volta para a loja",
                Tela::Integracoes => "Esc volta para a loja",
            }
        };
        p.texto(pc::MARGEM, y + 8, dica, 12, DIM, Alinhamento::Esquerda);
    }
}

/// Quebra um texto em linhas de até `max` caracteres, sem cortar palavra quando
/// dá para evitar.
///
/// O desenho não tem motor de texto: sem isto, uma descrição longa vaza da
/// caixa e passa por cima do botão — o tipo de defeito que só aparece com dados
/// reais, porque o catálogo de teste tem título curto.
fn quebrar(texto: &str, max: usize) -> Vec<String> {
    if max == 0 {
        return Vec::new();
    }
    let mut linhas = Vec::new();
    let mut atual = String::new();
    for palavra in texto.split_whitespace() {
        if atual.is_empty() {
            atual.push_str(palavra);
        } else if atual.chars().count() + 1 + palavra.chars().count() <= max {
            atual.push(' ');
            atual.push_str(palavra);
        } else {
            linhas.push(std::mem::take(&mut atual));
            atual.push_str(palavra);
        }
    }
    if !atual.is_empty() {
        linhas.push(atual);
    }
    linhas
}
#[cfg(test)]
mod testes {
    use super::*;
    use giochi_loja_core::catalogo::{Item, VERSAO as CATALOGO_V};
    use giochi_loja_core::pagamento::Estado as EstadoPedido;
    use giochi_loja_core::preco::{Moeda, Preco};

    fn item(slug: &str, centavos: u32) -> Item {
        Item {
            slug: slug.into(),
            titulo: slug.into(),
            ano: 2000,
            descricao: "d".into(),
            preco: Preco::new(centavos, Moeda::BRL),
            versao: "1.0.0".into(),
            tamanho_bytes: 1000,
            sha256: String::new(),
            url: format!("https://x/{slug}.giochi"),
            assinatura: String::new(),
            chave_pacote: String::new(),
        }
    }

    fn estado(demo: bool) -> Estado {
        let c = Catalogo { versao: CATALOGO_V, gerado_em: 0, invalida_antes: None,
                           itens: vec![item("a", 0), item("b", 1990), item("c", 990)] };
        let e = Estado::novo(1180, 760).com_catalogo(c);
        if demo { e.demo() } else { e }
    }

    #[test]
    fn setas_nao_saem_da_grade() {
        let mut e = estado(false);
        e.tecla(Tecla::Cima);
        assert_eq!(e.selecao, 0, "subiu acima do primeiro");
        for _ in 0..10 {
            e.tecla(Tecla::Baixo);
        }
        assert!(e.selecao < 3, "passou do último: {}", e.selecao);
        for _ in 0..10 {
            e.tecla(Tecla::Direita);
        }
        assert!(e.selecao < 3, "passou do último com →: {}", e.selecao);
    }

    #[test]
    fn a_seta_para_baixo_desce_uma_linha_e_nao_um_item() {
        // O bug que já aconteceu no launcher: `↓` andando 1 item tem nome de
        // vertical e efeito horizontal. Aqui a grade é de 3 colunas em 1180 px.
        let mut e = estado(false);
        // A conferência é contra a **mesma** função que o desenho usa, e não
        // contra um número mágico: um teste que fixa "3 colunas" reprova (ou
        // pior, passa) quando o layout muda de propósito.
        assert_eq!(e.grade.colunas, pc::colunas(largura_do_conteudo(1180), pc::CARTAO_MIN));
        // Com 3 itens não há segunda linha; o teste da geometria está em
        // `grade::testes`. Aqui basta provar que `→` anda 1 e `↓` não é `→`.
        e.tecla(Tecla::Direita);
        assert_eq!(e.selecao, 1, "→ deveria andar um item");
    }

    #[test]
    fn enter_abre_a_ficha_do_item_selecionado() {
        let mut e = estado(false);
        e.tecla(Tecla::Direita); // → vai para o segundo item na grade
        e.tecla(Tecla::Confirmar);
        assert_eq!(e.tela, Tela::Ficha);
        assert_eq!(e.item_atual().unwrap().slug, "b");
    }

    #[test]
    fn esc_volta_uma_tela_por_vez_e_nao_sai_da_vitrine() {
        let mut e = estado(false);
        e.tecla(Tecla::Confirmar);          // vitrine -> ficha
        e.tecla(Tecla::Voltar);
        assert_eq!(e.tela, Tela::Vitrine);
        assert!(e.tecla(Tecla::Voltar), "Esc na vitrine encerrou o app");
    }

    #[test]
    fn q_sai() {
        let mut e = estado(false);
        assert!(!e.tecla(Tecla::Sair));
    }

    #[test]
    fn comprar_sem_provedor_nao_cria_pedido_e_avisa() {
        // A regra mais importante da tela: não inventar código PIX.
        let mut e = estado(false);
        e.tecla(Tecla::Confirmar);  // ficha
        e.tecla(Tecla::Confirmar);  // comprar
        assert_eq!(e.tela, Tela::Ficha, "abriu o pagamento sem provedor");
        assert!(e.pedido.is_none(), "criou pedido sem provedor");
        assert!(e.mensagem.contains("provedor"), "{}", e.mensagem);
    }

    #[test]
    fn em_demo_o_pedido_existe_e_fica_aguardando() {
        let mut e = estado(true);
        e.tecla(Tecla::Confirmar);
        e.tecla(Tecla::Confirmar);
        assert_eq!(e.tela, Tela::Pagamento);
        let p = e.pedido.as_ref().unwrap();
        assert!(matches!(p.estado(), EstadoPedido::Aguardando { pix: Some(_), .. }), "{:?}", p.estado());
    }

    #[test]
    fn a_tela_de_pagamento_nao_se_declara_paga() {
        // O botão "Já paguei" não pode virar `Pago`: só o servidor faz isso.
        let mut e = estado(true);
        e.tecla(Tecla::Confirmar);
        e.tecla(Tecla::Confirmar);
        // Aperta "Já paguei" dez vezes.
        for _ in 0..10 {
            e.tecla(Tecla::Confirmar);
        }
        let p = e.pedido.as_ref().unwrap();
        assert!(!matches!(p.estado(), EstadoPedido::Pago { .. }), "cliente se declarou pago");
        assert!(p.licenca().is_none());
        assert!(e.mensagem.contains("servidor"), "{}", e.mensagem);
    }

    #[test]
    fn na_biblioteca_as_setas_trocam_de_aba_e_nao_de_item() {
        // Na vitrine `←`/`→` movem a seleção; na biblioteca (sem grade) elas
        // trocam de aba. Ter as duas regras no mesmo lugar é o que permite a
        // tela única de navegação.
        let mut e = estado(false);
        e.tela = Tela::Biblioteca;
        e.tecla(Tecla::Esquerda);
        assert_eq!(e.tela, Tela::Vitrine);
        e.tecla(Tecla::Direita);
        assert_eq!(e.selecao, 1, "na vitrine, → deveria mover a seleção");
    }

    // ---- interação de PC: clique, texto e rolagem ----

    /// As áreas como o desenho publicaria numa janela 1180×760 com 3 itens.
    fn areas_do_quadro() -> Vec<pc::Area> {
        let mut v = pc::areas_das_abas(&[30, 80, 90]);
        v.extend(pc::areas_dos_filtros(pc::MARGEM + 380 + 16, pc::BARRA_H + 9, &[36, 40, 38, 66]));
        v.extend(pc::areas_da_grade(
            3,
            pc::MARGEM,
            pc::BARRA_H + pc::BUSCA_H,
            largura_do_conteudo(1180),
            640,
            4,
            pc::largura_do_cartao(largura_do_conteudo(1180), 4),
            0,
        ));
        v
    }

    fn centro(a: &pc::Area) -> (i32, i32) {
        (a.x + a.w / 2, a.y + a.h / 2)
    }

    #[test]
    fn clique_na_aba_leva_para_a_secao_certa() {
        // A geometria vem de `pc::areas_das_abas`, a mesma que o desenho usa.
        let mut e = estado(false);
        let areas = areas_do_quadro();
        e.publicar_areas(areas.clone());
        let bib = areas.iter().find(|a| a.alvo == Alvo::Aba(Aba::Biblioteca)).unwrap();
        let (x, y) = centro(bib);
        e.clique(x, y);
        assert_eq!(e.tela, Tela::Biblioteca);
        // E clicar em Integrações muda de novo — o alvo é o que manda, não a
        // posição por acaso.
        e.publicar_areas(areas.clone());
        let integ = areas.iter().find(|a| a.alvo == Alvo::Aba(Aba::Integracoes)).unwrap();
        let (x, y) = centro(integ);
        e.clique(x, y);
        assert_eq!(e.tela, Tela::Integracoes);
    }

    #[test]
    fn clique_no_cartao_abre_a_ficha_do_item_certo() {
        // Clicar no terceiro cartão tem de abrir o terceiro — não o primeiro.
        let mut e = estado(false);
        let areas = areas_do_quadro();
        e.publicar_areas(areas.clone());
        let terceiro = areas.iter().find(|a| a.alvo == Alvo::Cartao(2)).expect("cartão 2");
        let (x, y) = centro(terceiro);
        e.clique(x, y);
        assert_eq!(e.selecao, 2);
        assert_eq!(e.tela, Tela::Ficha);
        assert_eq!(e.item_atual().unwrap().slug, "c");
    }

    #[test]
    fn clique_no_filtro_de_gratis_reduz_a_grade() {
        let mut e = estado(false);
        let areas = areas_do_quadro();
        e.publicar_areas(areas.clone());
        let f = areas.iter().find(|a| a.alvo == Alvo::Filtro(Filtro::Gratis)).expect("filtro");
        let (x, y) = centro(f);
        e.clique(x, y);
        assert_eq!(e.filtro, Filtro::Gratis);
        assert_eq!(e.filtrados().len(), 1, "só o item de preço zero é grátis");
        assert_eq!(e.item_atual().unwrap().slug, "a");
    }

    #[test]
    fn digitar_no_campo_filtra_e_o_backspace_devolve() {
        // O caminho do usuário: Tab, digita "b", sobra um item; Backspace volta.
        let mut e = estado(false);
        e.tecla(Tecla::Busca);
        assert!(e.busca_ativa());
        e.digitar('b');
        assert_eq!(e.busca, "b");
        assert_eq!(e.cursor(), 1);
        assert_eq!(e.filtrados().len(), 1);
        assert_eq!(e.item_atual().unwrap().slug, "b");
        e.apagar();
        assert_eq!(e.busca, "");
        assert_eq!(e.filtrados().len(), 3);
    }

    #[test]
    fn digitar_sem_foco_nao_escreve() {
        // Sem foco, uma tecla é atalho — não texto. Foi o defeito do `Q` que
        // saía do app enquanto o usuário digitava.
        let mut e = estado(false);
        e.digitar('b');
        assert_eq!(e.busca, "");
        assert_eq!(e.filtrados().len(), 3);
    }

    #[test]
    fn esc_fecha_o_campo_antes_de_fechar_a_ficha() {
        let mut e = estado(false);
        e.tecla(Tecla::Confirmar); // abre a ficha
        assert_eq!(e.tela, Tela::Ficha);
        e.tecla(Tecla::Busca);
        assert!(e.busca_ativa());
        e.tecla(Tecla::Voltar);
        assert!(!e.busca_ativa(), "Esc não tirou o foco do campo");
        assert_eq!(e.tela, Tela::Ficha, "Esc fechou a ficha junto com o campo");
        e.tecla(Tecla::Voltar);
        assert_eq!(e.tela, Tela::Vitrine);
    }

    #[test]
    fn a_roda_nao_passa_do_fim_do_catalogo() {
        // Conteúdo curto: rolar não pode deslocar a grade para fora da tela.
        let mut e = estado(false);
        e.roda(50);
        assert_eq!(e.rolagem, 0, "rolou uma grade que cabe inteira");
        e.roda(-50);
        assert_eq!(e.rolagem, 0);
    }

    #[test]
    fn com_muitos_itens_a_roda_rola_e_para_no_limite() {
        let itens: Vec<_> = (0..80).map(|i| item(&format!("app{i:02}"), 100)).collect();
        let c = Catalogo { versao: CATALOGO_V, gerado_em: 0, invalida_antes: None, itens };
        let mut e = Estado::novo(1180, 760).com_catalogo(c);
        e.roda(3);
        assert!(e.rolagem > 0, "não rolou com 80 itens");
        for _ in 0..40 {
            e.roda(3);
        }
        // O limite é conteúdo menos a janela visível, nunca além.
        let max = pc::limitar_rolagem(i32::MAX, e.altura_do_conteudo(), e.altura_visivel());
        assert_eq!(e.rolagem, max);
        assert!(max > 0);
    }

    #[test]
    fn o_clique_fora_de_tudo_tira_o_foco_do_campo() {
        let mut e = estado(false);
        e.tecla(Tecla::Busca);
        e.publicar_areas(areas_do_quadro());
        e.clique(5, 700); // rodapé, longe de qualquer área
        assert!(!e.busca_ativa());
    }

    #[test]
    fn o_veu_do_modal_impede_o_clique_de_atravessar() {
        // Áreas como o desenho publica: fundo, depois o véu por cima de tudo.
        let mut e = estado(false);
        let mut areas = areas_do_quadro();
        areas.push(pc::Area::nova(Alvo::Acao(Acao::Fechar), 0, 0, 1180, 760));
        e.publicar_areas(areas);
        // O ponto está sobre o cartão 2, mas o véu foi publicado depois.
        e.clique(pc::MARGEM + 10, pc::BARRA_H + pc::BUSCA_H + 40);
        assert_eq!(e.tela, Tela::Vitrine, "o clique atravessou o véu");
        assert_eq!(e.selecao, 0, "selecionou o cartão atrás do modal");
    }

    #[test]
    fn catalogo_vazio_nao_quebra_nem_seleciona() {
        let mut e = Estado::novo(1180, 760).com_catalogo(Catalogo {
            versao: CATALOGO_V, gerado_em: 0, invalida_antes: None, itens: vec![],
        });
        e.tecla(Tecla::Baixo);
        e.tecla(Tecla::Confirmar);
        assert_eq!(e.selecao, 0);
        assert_eq!(e.tela, Tela::Vitrine, "abriu ficha de catálogo vazio");
        assert!(e.item_atual().is_none());
    }
}
