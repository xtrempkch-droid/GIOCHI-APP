//! Estado e telas da loja.
//!
//! # O que esta loja é
//!
//! O **Giochi no PC**: aqui a pessoa compra, organiza e manda para o **console
//! Giochi** (aarch64, `/user/apps`). Não existe jogo que rode no PC, e a tela
//! não promete isso em lugar nenhum.
//!
//! # As três seções
//!
//! ```text
//! Loja            destaque + fontes ativas + filtros + grade de cartões
//! Minha Conta     o console (dispositivo, espaço, sincronizar) + biblioteca,
//!                 instalados e histórico
//! Lojas Externas  itch.io, repositório comunitário e Steam (a ponte, não binário)
//! ```
//!
//! # A regra que vale em todas
//!
//! **Nada de "pago" sem licença assinada.** A tela de pagamento mostra o código
//! PIX e espera — quem confirma é o servidor, e a confirmação chega como
//! `LicencaAssinada`. Sem provedor configurado a loja **não inventa** um código:
//! um "copia e cola" falso é a pior falha possível, porque o usuário tenta pagar.
//!
//! # O que é medido e o que é dito
//!
//! Espaço do console, apps instalados e licenças vêm do disco; quando não foram
//! medidos a tela diz "—", nunca `0` (um console cheio apareceria vazio). As
//! fontes externas dizem o estado real, inclusive "não conectado".

use giochi_loja_core::catalogo::{Catalogo, Item};
use giochi_loja_core::grade::{mover, Grade, Passo};
use giochi_loja_core::pagamento::{Estado as EstadoPedido, Pedido, Pix};

use crate::desenho::{
    Alinhamento, Pintor, ACCENT, BG, CARD, DANGER, DIM, LINE, OK, PANEL, PANEL2, ROSA, TEXT, WARN,
};
use crate::pc::{self, Aba, Acao, Alvo, Area, Filtro, Ordem, SubAba};

/// O que está por cima da seção atual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modal {
    Nenhum,
    Ficha,
    Pagamento,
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

/// A grade para estas dimensões, calculada pela mesma função que o desenho usa.
///
/// Uma função só, para desenho e navegação. Duas contas separadas divergem no
/// dia em que alguém ajusta uma margem; foi assim que a navegação do launcher
/// passou a supor 4 colunas num layout de 2.
pub fn grade_da_janela(largura: i32, altura: i32) -> Grade {
    let util = pc::largura_util(largura);
    let cols = pc::colunas(util, pc::CARD_MIN);
    let w = pc::largura_do_cartao(util, cols);
    let visivel = (altura - pc::RODAPE_H
        - (pc::BARRA_H + 20 + pc::HERO_H + pc::CALHA + pc::FAIXA_H + pc::CALHA))
        .max(1);
    let linhas = (visivel / (pc::cartao_h(w) + pc::CALHA)).max(1) as usize;
    Grade { colunas: cols, por_pagina: cols * linhas }
}

pub struct Estado {
    pub aba: Aba,
    pub subaba: SubAba,
    pub modal: Modal,
    pub filtro: Filtro,
    pub ordem: Ordem,
    pub busca: String,
    cursor: usize,
    busca_ativa: bool,
    /// Rolagem da área de conteúdo. Limitada por `pc::limitar_rolagem`.
    pub rolagem: i32,
    /// Índice na lista **filtrada** (grade da loja ou da biblioteca).
    pub selecao: usize,
    /// Índice na lista do console (instalados) e do histórico.
    pub selecao_linha: usize,
    /// A grade do quadro atual. Publicada pelo desenho e lida pela navegação,
    /// para as duas nunca discordarem do número de colunas — foi esse divórcio
    /// que quebrou a navegação do launcher.
    pub grade: Grade,
    /// Áreas clicáveis do **quadro anterior**. O desenho publica; o clique lê.
    areas: Vec<Area>,
    hover: Option<Alvo>,
    /// Espaço do console: `(usado, total)`. `None` é "não medido".
    pub espaco: (Option<u64>, Option<u64>),
    /// Onde o espaço foi medido. `None` = não medido. Serve para a tela não
    /// chamar de "cartão do console" o disco do PC quando `--cartao` aponta
    /// para uma cópia.
    pub montagem: Option<String>,
    /// Slugs que já estão no console — do disco, um diretório por app.
    pub instalados: Vec<String>,
    pub catalogo: Option<Catalogo>,
    pub pedido: Option<Pedido>,
    pub demo: bool,
    pub mensagem: String,
    /// Licenças já obtidas, por slug. Na vida real viria do disco assinado.
    pub biblioteca: Vec<(String, String)>,
    /// "Ocultar o que não cabe no console". Só age quando o espaço **foi**
    /// medido: sem medida, esconder seria adivinhar.
    pub incompat_oculto: bool,
    largura: i32,
    altura: i32,
}

impl Estado {
    pub fn novo(largura: i32, altura: i32) -> Self {
        Self {
            aba: Aba::Loja,
            subaba: SubAba::Biblioteca,
            modal: Modal::Nenhum,
            filtro: Filtro::Todas,
            ordem: Ordem::Nome,
            busca: String::new(),
            cursor: 0,
            busca_ativa: false,
            rolagem: 0,
            selecao: 0,
            selecao_linha: 0,
            // Calculada na construção, e não só no primeiro desenho: `--teclas`
            // aplica teclas **antes** de desenhar, e usar o padrão ali foi o bug
            // do launcher (navegava com 4 colunas num layout de 2).
            grade: grade_da_janela(largura, altura),
            areas: Vec::new(),
            hover: None,
            espaco: (None, None),
            montagem: None,
            instalados: Vec::new(),
            catalogo: None,
            pedido: None,
            demo: false,
            mensagem: String::new(),
            biblioteca: Vec::new(),
            incompat_oculto: false,
            largura,
            altura,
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

    /// Informa o espaço do console, quando medido.
    pub fn com_espaco(mut self, usado: Option<u64>, total: Option<u64>) -> Self {
        self.espaco = (usado, total);
        self
    }

    /// O espaço medido, para a verificação poder afirmar "não medido".
    pub fn espaco(&self) -> (Option<u64>, Option<u64>) {
        self.espaco
    }

    pub fn montagem(&self) -> Option<String> {
        self.montagem.clone()
    }

    pub fn com_montagem(mut self, ponto: Option<String>) -> Self {
        self.montagem = ponto;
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

    pub fn itens(&self) -> &[Item] {
        self.catalogo.as_ref().map(|c| c.itens.as_slice()).unwrap_or(&[])
    }

    /// Espaço livre no console, quando medido.
    fn livre(&self) -> Option<u64> {
        match self.espaco {
            (Some(u), Some(t)) => Some(t.saturating_sub(u)),
            _ => None,
        }
    }

    /// O item cabe no console? `None` = não medido, e **não medido não é
    /// incompatível**: esconder por falta de dado é inventar.
    pub fn cabe_no_console(&self, item: &Item) -> Option<bool> {
        self.livre().map(|l| item.tamanho_bytes <= l)
    }

    /// Se o app já está no console (do disco).
    pub fn instalado(&self, slug: &str) -> bool {
        self.instalados.iter().any(|s| s == slug)
    }

    /// Os índices do catálogo que passam por filtro, busca, ordem e o
    /// "ocultar incompatíveis".
    ///
    /// Recalculado a cada consulta em vez de guardado: são dezenas de itens, e
    /// um cache que esquece de invalidar é a família de defeito do
    /// `.pugwash-reboot` — estado que sobra e mente sobre a próxima execução.
    pub fn filtrados(&self) -> Vec<usize> {
        let termo = self.busca.trim().to_lowercase();
        let mut v: Vec<usize> = self
            .itens()
            .iter()
            .enumerate()
            .filter(|(_, i)| {
                let do_filtro = match self.filtro {
                    Filtro::Todas => true,
                    Filtro::Gratis => i.preco.eh_gratis(),
                    Filtro::Pagos => !i.preco.eh_gratis(),
                    Filtro::NoConsole => self.instalado(&i.slug),
                };
                if !do_filtro {
                    return false;
                }
                if self.incompat_oculto && self.cabe_no_console(i) == Some(false) {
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
            .collect();
        match self.ordem {
            Ordem::Nome => v.sort_by(|a, b| {
                self.itens()[*a].titulo.to_lowercase().cmp(&self.itens()[*b].titulo.to_lowercase())
            }),
            Ordem::Preco => v.sort_by_key(|i| self.itens()[*i].preco.centavos),
            Ordem::Tamanho => v.sort_by_key(|i| self.itens()[*i].tamanho_bytes),
        }
        v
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

    fn trocar_aba(&mut self, aba: Aba) {
        self.aba = aba;
        self.modal = Modal::Nenhum;
        self.rolagem = 0;
        self.mensagem.clear();
        self.busca_ativa = false;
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
                if self.modal != Modal::Nenhum {
                    self.modal =
                        if self.modal == Modal::Pagamento { Modal::Ficha } else { Modal::Nenhum };
                    self.mensagem.clear();
                    return true;
                }
                if self.aba != Aba::Loja {
                    self.trocar_aba(Aba::Loja);
                }
            }
            Tecla::Cima | Tecla::Baixo | Tecla::Esquerda | Tecla::Direita => {
                // Em grade, a seta anda na grade: `↑`/`↓` mudam de **linha** (não
                // de item) e `←`/`→` param no fim da linha. A regra mora em
                // `giochi_loja_core::grade` e tem teste próprio, incluindo o de
                // que `↓` não anda um item só — que foi o bug real no launcher.
                if self.grid_visivel() {
                    let passo = match t {
                        Tecla::Cima => Passo::Cima,
                        Tecla::Baixo => Passo::Baixo,
                        Tecla::Esquerda => Passo::Esquerda,
                        _ => Passo::Direita,
                    };
                    if let Some(novo) =
                        mover(self.selecao, self.itens_da_grade().len(), self.grade, passo)
                    {
                        self.selecao = novo;
                        self.rolar_ate_a_selecao();
                    }
                } else if self.aba == Aba::Conta {
                    // Nas listas da conta (instalados, histórico) as setas andam
                    // uma linha por vez: não é grade.
                    let n = self.linhas_da_conta();
                    match t {
                        Tecla::Baixo => {
                            if self.selecao_linha + 1 < n {
                                self.selecao_linha += 1;
                            }
                        }
                        Tecla::Cima => {
                            self.selecao_linha = self.selecao_linha.saturating_sub(1);
                        }
                        _ => {}
                    }
                }
            }
            Tecla::Confirmar => self.confirmar(),
        }
        true
    }

    /// Há grade para navegar? (Loja ou a biblioteca da conta.)
    fn grid_visivel(&self) -> bool {
        self.aba == Aba::Loja
            || (self.aba == Aba::Conta && self.subaba != SubAba::Instalados
                && self.subaba != SubAba::Historico)
    }

    /// Itens da grade atual: a vitrine ou a biblioteca.
    fn itens_da_grade(&self) -> Vec<&Item> {
        match self.aba {
            Aba::Loja => self.filtrados().into_iter().filter_map(|i| self.itens().get(i)).collect(),
            Aba::Conta => self.itens_da_biblioteca(),
            Aba::Externas => Vec::new(),
        }
    }

    /// Os itens que o usuário já tem licença — a grade de "Minha Conta".
    fn itens_da_biblioteca(&self) -> Vec<&Item> {
        self.itens()
            .iter()
            .filter(|i| self.biblioteca.iter().any(|(s, _)| s == &i.slug))
            .collect()
    }

    fn linhas_da_conta(&self) -> usize {
        match self.subaba {
            SubAba::Instalados => self.instalados.len(),
            SubAba::Historico => self.biblioteca.len(),
            SubAba::Biblioteca => 0,
        }
    }

    fn confirmar(&mut self) {
        match self.modal {
            Modal::Nenhum => {
                if self.item_da_grade().is_some() {
                    self.modal = Modal::Ficha;
                    self.mensagem.clear();
                }
            }
            Modal::Ficha => self.adquirir(),
            Modal::Pagamento => {
                // Quem confirma é o servidor. O botão explica isso em vez de
                // marcar como pago.
                self.mensagem = "em produção, a confirmação vem do servidor (webhook do PIX) — \
                                 esta tela não marca como pago sozinha"
                    .into();
            }
        }
    }

    /// O item do modal/ficha: na loja é o selecionado; na conta é o da
    /// biblioteca selecionada.
    pub fn item_da_grade(&self) -> Option<&Item> {
        match self.aba {
            Aba::Loja => self.item_atual(),
            Aba::Conta => self.itens_da_biblioteca().get(self.selecao).copied(),
            Aba::Externas => None,
        }
    }

    /// Compra/baixa o item da ficha. Em demo, gera um PIX de teste; fora de
    /// demo, **recusa** e diz por quê.
    fn adquirir(&mut self) {
        let Some(item) = self.item_da_grade().cloned() else { return };
        let pedido = Pedido::novo(
            format!("DEMO-{}", self.selecao + 1),
            item.slug.clone(),
            item.preco,
            // O console de destino: na vida real, a chave pública que ele gerou.
            "CONSOLE-DE-DEMONSTRACAO",
            0,
        );
        if !self.demo {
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
        self.modal = Modal::Pagamento;
        self.mensagem.clear();
    }

    // ---------------------------------------------------------------
    // Mouse, roda e teclado de texto
    // ---------------------------------------------------------------

    /// Move o ponteiro: atualiza o realce. Não muda seleção — seleção por hover
    /// é comportamento de console e, no PC, briga com o teclado.
    pub fn mouse(&mut self, x: i32, y: i32) {
        self.hover = pc::acertar(&self.areas, x, y);
    }

    /// Um clique do botão esquerdo. O alvo vem da lista publicada no quadro
    /// anterior — a mesma que o desenho usou para posicionar tudo.
    pub fn clique(&mut self, x: i32, y: i32) {
        let Some(alvo) = pc::acertar(&self.areas, x, y) else {
            // Clique no vazio tira o foco da busca: é o que se espera ao clicar
            // fora de um campo.
            self.busca_ativa = false;
            return;
        };
        match alvo {
            Alvo::Aba(a) => self.trocar_aba(a),
            Alvo::SubAba(s) => {
                self.subaba = s;
                self.rolagem = 0;
                self.selecao = 0;
                self.selecao_linha = 0;
            }
            Alvo::Filtro(f) => {
                self.filtro = f;
                self.selecao = 0;
                self.rolagem = 0;
            }
            Alvo::Ordem => {
                self.ordem = self.ordem.proxima();
                self.selecao = 0;
                self.rolagem = 0;
            }
            Alvo::Cartao(i) => {
                self.selecao = i;
                self.busca_ativa = false;
                self.modal = Modal::Ficha;
                self.mensagem.clear();
            }
            Alvo::Linha(i) => {
                self.selecao_linha = i;
                self.busca_ativa = false;
            }
            Alvo::Acao(a) => self.acao(a),
        }
    }

    fn acao(&mut self, a: Acao) {
        match a {
            Acao::Fechar => {
                self.modal =
                    if self.modal == Modal::Pagamento { Modal::Ficha } else { Modal::Nenhum };
                self.mensagem.clear();
                self.busca_ativa = false;
            }
            Acao::Destaque => {
                self.selecao = 0;
                self.modal = Modal::Ficha;
                self.mensagem.clear();
            }
            Acao::ConectarFontes => self.trocar_aba(Aba::Externas),
            Acao::FocarBusca => {
                self.busca_ativa = true;
                self.cursor = self.busca.chars().count();
            }
            Acao::LimparBusca => {
                self.limpar_busca();
                self.busca_ativa = true;
            }
            Acao::Sincronizar => {
                // A loja nativa não copia para o console: quem faz isso é o
                // `giochi-store`/painel, com o cartão montado. Dizer o comando é
                // melhor que fingir uma sincronização que não aconteceu.
                self.mensagem = if self.livre().is_some() {
                    "o envio é feito pelo giochi-store / painel (copiar não é instalar: o \
                     console extrai o pacote)"
                        .into()
                } else {
                    "console não localizado: monte o cartão e abra com --cartao <dir>".into()
                };
            }
            Acao::AlternarIncompat => {
                if self.livre().is_some() {
                    self.incompat_oculto = !self.incompat_oculto;
                    self.selecao = 0;
                    self.rolagem = 0;
                } else {
                    self.mensagem = "sem o espaço medido não dá para saber o que cabe".into();
                }
            }
            Acao::Adquirir => self.adquirir(),
            Acao::JaPaguei => {
                self.mensagem = "em produção, a confirmação vem do servidor (webhook do PIX) — \
                                 esta tela não marca como pago sozinha"
                    .into();
            }
        }
    }

    /// Roda do mouse. `dy` positivo rola para baixo, como o SDL entrega.
    pub fn roda(&mut self, dy: i32) {
        let passo = dy * 56;
        self.rolagem = pc::limitar_rolagem(
            self.rolagem + passo,
            self.altura_do_conteudo(),
            self.altura_visivel(),
        );
    }

    /// Rola o mínimo para a seleção ficar visível. Sem isto, `↓` anda a seleção
    /// para fora da janela e o usuário navega às cegas.
    fn rolar_ate_a_selecao(&mut self) {
        let util = pc::largura_util(self.largura);
        let cols = self.grade.colunas.max(1);
        let w = pc::largura_do_cartao(util, cols);
        let h = pc::cartao_h(w);
        let linha = self.grade.linha(self.selecao) as i32;
        let topo = linha * (h + pc::CALHA);
        let visivel = self.altura_visivel();
        if topo < self.rolagem {
            self.rolagem = topo;
        } else if topo + h > self.rolagem + visivel {
            self.rolagem = topo + h - visivel;
        }
        self.rolagem =
            pc::limitar_rolagem(self.rolagem, self.altura_do_conteudo(), self.altura_visivel());
    }

    /// Altura da área que rola, em pixels.
    pub fn altura_visivel(&self) -> i32 {
        let topo = match self.aba {
            Aba::Loja => pc::BARRA_H + 20 + pc::HERO_H + pc::CALHA + pc::FAIXA_H + pc::CALHA,
            Aba::Conta => pc::BARRA_H + 20 + pc::CONSOLE_H + pc::CALHA + pc::FAIXA_H + pc::CALHA,
            Aba::Externas => pc::BARRA_H + 20,
        };
        (self.altura - pc::RODAPE_H - topo).max(1)
    }

    fn altura_do_conteudo(&self) -> i32 {
        let util = pc::largura_util(self.largura);
        match self.aba {
            Aba::Loja => pc::altura_da_grade(self.filtrados().len(), util),
            Aba::Conta => match self.subaba {
                SubAba::Biblioteca => {
                    pc::altura_da_grade(self.itens_da_biblioteca().len(), util)
                }
                SubAba::Instalados | SubAba::Historico => {
                    self.linhas_da_conta() as i32 * (pc::LINHA_H + 6)
                }
            },
            Aba::Externas => 0,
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

    /// Limpa a busca.
    pub fn limpar_busca(&mut self) {
        self.busca.clear();
        self.cursor = 0;
        self.podar_selecao();
    }

    /// Publica as áreas clicáveis. Usado pelo desenho e pelos testes — é o
    /// mesmo caminho nos dois, então o teste de clique mede a geometria real.
    #[cfg(test)]
    pub fn publicar_areas(&mut self, areas: Vec<Area>) {
        self.areas = areas;
    }

    // ---------------------------------------------------------------
    // Desenho
    // ---------------------------------------------------------------

    pub fn desenhar(&mut self, p: &mut Pintor) {
        // Republica a geometria a cada quadro: a janela pode ter sido
        // redimensionada, e a navegação tem de acompanhar no quadro seguinte.
        self.largura = p.largura;
        self.altura = p.altura;
        self.grade = grade_da_janela(p.largura, p.altura);

        let mut areas = Vec::new();
        p.limpar(BG);
        p.clip(None);
        self.desenhar_barra(p, &mut areas);
        match self.aba {
            Aba::Loja => self.desenhar_loja(p, &mut areas),
            Aba::Conta => self.desenhar_conta(p, &mut areas),
            Aba::Externas => self.desenhar_externas(p, &mut areas),
        }
        if self.modal != Modal::Nenhum {
            self.desenhar_modal(p, &mut areas);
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

    // -- peças reutilizadas -----------------------------------------

    /// Pílula de navegação/filtro: fundo arredondado, rótulo centrado e, quando
    /// ativa, cor de ação com texto escuro.
    fn pilula(&self, p: &mut Pintor, area: Area, ativo: bool, rotulo: &str, cor: crate::desenho::Color) {
        let fundo = if ativo { cor } else { PANEL2 };
        p.arredondado(area.x, area.y, area.w, area.h, 8, fundo);
        let (tw, th) = p.text_size(rotulo, 13);
        p.texto(
            area.x + (area.w - tw) / 2,
            area.y + (area.h - th) / 2,
            rotulo,
            13,
            if ativo { BG } else { DIM },
            Alinhamento::Esquerda,
        );
    }

    /// Selo de contagem, ao lado do rótulo da pílula.
    fn selo(&self, p: &mut Pintor, area: Area, texto: &str, cor: crate::desenho::Color) {
        let (tw, th) = p.text_size(texto, 11);
        let w = (tw + 12).max(20);
        let x = area.x + area.w - w - 6;
        let y = area.y + (area.h - 18) / 2;
        p.arredondado(x, y, w, 18, 6, PANEL);
        p.texto(x + (w - tw) / 2, y + (18 - th) / 2, texto, 11, cor, Alinhamento::Esquerda);
    }

    /// Quadrado arredondado com uma ou duas letras: é o "ícone" desta interface.
    ///
    /// Desenhar SVG exigiria um rasterizador; um quadrado com iniciais lê como
    /// ícone nesta densidade e não custa uma dependência.
    fn icone(
        &self,
        p: &mut Pintor,
        x: i32,
        y: i32,
        tam: i32,
        letra: &str,
        cor: crate::desenho::Color,
    ) {
        p.arredondado(x, y, tam, tam, 10, PANEL2);
        p.contorno(x, y, tam, tam, cor);
        let (tw, th) = p.text_size(letra, (tam / 2).max(10) as u16);
        p.texto(x + (tam - tw) / 2, y + (tam - th) / 2, letra, (tam / 2).max(10) as u16, cor, Alinhamento::Esquerda);
    }

    // -- cabeçalho ---------------------------------------------------

    fn desenhar_barra(&self, p: &mut Pintor, areas: &mut Vec<Area>) {
        p.retangulo(0, 0, p.largura, pc::BARRA_H, PANEL);
        p.linha(0, pc::BARRA_H, p.largura, pc::BARRA_H, LINE);

        let x = pc::x0(p.largura);
        self.icone(p, x, 14, 36, "G", ACCENT);
        p.texto(x + 48, 12, "Giochi Store", 16, TEXT, Alinhamento::Esquerda);
        p.texto(x + 48, 33, "ARM64 • Multi-Store", 10, DIM, Alinhamento::Esquerda);

        // Pílulas de navegação.
        let larguras: Vec<i32> =
            Aba::TODAS.iter().map(|a| p.text_size(a.rotulo(), 13).0).collect();
        let nav = pc::areas_das_abas(x + 214, 16, &larguras);
        // Fundo do grupo, atrás das pílulas.
        if let (Some(pri), Some(ult)) = (nav.first(), nav.last()) {
            p.arredondado(pri.x - 4, 16, ult.x + ult.w - pri.x + 8, 32, 10, PANEL2);
        }
        let selos = [String::new(), self.biblioteca.len().to_string(), "1".to_string()];
        let cores = [ACCENT, ACCENT, DANGER];
        for (i, area) in nav.iter().enumerate() {
            let ativo = self.aba == Aba::TODAS[i];
            self.pilula(p, *area, ativo, Aba::TODAS[i].rotulo(), ACCENT);
            if !selos[i].is_empty() {
                self.selo(p, *area, &selos[i], if ativo { BG } else { cores[i] });
            }
            areas.push(*area);
        }

        // À direita: conta e estado do backend. Só cabem se sobrar espaço ao
        // lado das pílulas — numa janela estreita eles são omitidos, e não
        // desenhados por cima do menu.
        let fim_das_pilulas = nav.last().map(|a| a.x + a.w).unwrap_or(x);
        let mut dir = p.largura - pc::MARGEM;
        let estado = if self.demo { "Simulação" } else { "Sem backend" };
        let (ew, _) = p.text_size(estado, 11);
        let pw = ew + 34;
        if dir - pw < fim_das_pilulas + 16 {
            return;
        }
        p.arredondado(dir - pw, 16, pw, 32, 8, PANEL2);
        p.arredondado(dir - pw + 10, 28, 8, 8, 4, if self.demo { WARN } else { DIM });
        p.texto(dir - pw + 24, 24, estado, 11, DIM, Alinhamento::Esquerda);
        dir -= pw + 10;

        let conta = "jogador@giochi";
        let (cw, _) = p.text_size(conta, 12);
        let cw = cw + 44;
        if dir - cw < fim_das_pilulas + 16 {
            return;
        }
        p.arredondado(dir - cw, 16, cw, 32, 8, PANEL2);
        p.arredondado(dir - cw + 8, 24, 16, 16, 8, ACCENT);
        p.texto(dir - cw + 32, 24, conta, 12, TEXT, Alinhamento::Esquerda);
    }

    // -- seção Loja --------------------------------------------------

    fn desenhar_loja(&self, p: &mut Pintor, areas: &mut Vec<Area>) {
        let x = pc::x0(p.largura);
        let util = pc::largura_util(p.largura);
        self.desenhar_destaque(p, areas, x, pc::BARRA_H + 20, util);
        let y_faixa = pc::BARRA_H + 20 + pc::HERO_H + pc::CALHA;
        self.desenhar_faixa(p, areas, x, y_faixa, util);
        let topo = y_faixa + pc::FAIXA_H + pc::CALHA;
        self.desenhar_grade(p, areas, x, topo, util);
    }

    /// O bloco de destaque: à esquerda a chamada; à direita as fontes ativas.
    ///
    /// O destaque é o **primeiro item do catálogo** — não um banner escolhido a
    /// dedo. Um banner editorial sem editor é conteúdo inventado.
    fn desenhar_destaque(&self, p: &mut Pintor, areas: &mut Vec<Area>, x: i32, y: i32, util: i32) {
        p.arredondado(x, y, util, pc::HERO_H, 14, PANEL);
        p.contorno(x, y, util, pc::HERO_H, LINE);

        // Numa janela estreita o painel de fontes não cabe ao lado do texto:
        // ele sai, e a chamada usa a largura toda. Melhor perder o painel que
        // desenhar dois textos por cima um do outro.
        let painel = util >= 900;
        let limite = if painel { util - pc::PAINEL_FONTES - 90 } else { util - 56 };

        let destaque = self.itens().first();
        let tx = x + 28;
        // Selo de catálogo.
        let selo = "CATÁLOGO UNIFICADO • ARM64 NATIVO";
        let (sw, _) = p.text_size(selo, 10);
        p.arredondado(tx, y + 18, sw + 20, 22, 11, PANEL2);
        p.texto(tx + 10, y + 23, selo, 10, ACCENT, Alinhamento::Esquerda);

        let titulo = destaque.map(|i| i.titulo.clone()).unwrap_or_else(|| "Catálogo vazio".into());
        p.texto_limitado(tx, y + 50, &titulo, 24, TEXT, limite);

        let descricao = destaque
            .map(|i| i.descricao.clone())
            .unwrap_or_else(|| "passe --catalogo <arquivo.json> para carregar".into());
        let mut dy = y + 86;
        for linha in quebrar(&descricao, (limite / 7).max(20) as usize).into_iter().take(2) {
            p.texto_limitado(tx, dy, &linha, 13, DIM, limite);
            dy += 19;
        }

        // Ações: adquirir o destaque e conectar as lojas externas.
        let rotulo = match destaque {
            Some(i) if i.preco.eh_gratis() => format!("Baixar {}", i.titulo),
            Some(i) => format!("Adquirir {} · {}", i.titulo, i.preco),
            None => "Sem item".into(),
        };
        let (bw, _) = p.text_size(&rotulo, 13);
        // Piso de 132 px: numa janela estreita o botão não pode virar um traço.
        let bw = (bw + 36).clamp(132, limite.max(132));
        let by = y + pc::HERO_H - 20 - pc::BOTAO_H;
        p.arredondado(tx, by, bw, pc::BOTAO_H, 8, ACCENT);
        p.texto_limitado(tx + 18, by + 8, &rotulo, 13, BG, bw - 36);
        areas.push(Area::nova(Alvo::Acao(Acao::Destaque), tx, by, bw, pc::BOTAO_H));

        let secundario = "Conectar lojas externas";
        let (cw, _) = p.text_size(secundario, 13);
        let cw = cw + 32;
        let cx = tx + bw + 12;
        if cx + cw <= x + 28 + limite {
            p.arredondado(cx, by, cw, pc::BOTAO_H, 8, PANEL2);
            p.contorno(cx, by, cw, pc::BOTAO_H, LINE);
            p.texto(cx + 16, by + 8, secundario, 13, TEXT, Alinhamento::Esquerda);
            areas.push(Area::nova(Alvo::Acao(Acao::ConectarFontes), cx, by, cw, pc::BOTAO_H));
        }

        if !painel {
            return;
        }
        // Painel de fontes: o estado **real** de cada uma.
        let px = x + util - pc::PAINEL_FONTES - 20;
        let py = y + 20;
        let ph = pc::HERO_H - 40;
        p.arredondado(px, py, pc::PAINEL_FONTES, ph, 10, BG);
        p.contorno(px, py, pc::PAINEL_FONTES, ph, LINE);
        p.texto(px + 16, py + 12, "FONTES ATIVAS", 10, DIM, Alinhamento::Esquerda);
        p.linha(px + 16, py + 30, px + pc::PAINEL_FONTES - 16, py + 30, LINE);
        let fontes: [(&str, &str, crate::desenho::Color); 4] = [
            ("Giochi Official", "catálogo assinado", OK),
            // "ARM64" sozinho prometia o que a API v1 não entrega: ela não informa
            // arquitetura. Quem informa é a API nova, por coleção
            // (`scanned_platforms`), e quem a lê é o painel — daí o rótulo.
            ("itch.io (coleções)", "use o painel", DIM),
            ("Comunidade / ports", "não conectado", DIM),
            ("Steam (x86_64)", "sem binário ARM64", WARN),
        ];
        let mut fy = py + 38;
        for (nome, estado, cor) in fontes {
            p.texto(px + 16, fy, nome, 11, TEXT, Alinhamento::Esquerda);
            p.texto(px + pc::PAINEL_FONTES - 16, fy, estado, 10, cor, Alinhamento::Direita);
            fy += 22;
        }
    }

    /// Faixa de filtros, ordem e busca.
    fn desenhar_faixa(&self, p: &mut Pintor, areas: &mut Vec<Area>, x: i32, y: i32, util: i32) {
        p.arredondado(x, y, util, pc::FAIXA_H, 10, PANEL);
        p.contorno(x, y, util, pc::FAIXA_H, LINE);

        let larguras: Vec<i32> =
            Filtro::TODOS.iter().map(|f| p.text_size(f.rotulo(), 13).0).collect();
        let chips = pc::areas_dos_filtros(x + 16, y + 11, &larguras);
        for (i, area) in chips.iter().enumerate() {
            self.pilula(p, *area, self.filtro == Filtro::TODOS[i], Filtro::TODOS[i].rotulo(), ACCENT);
            areas.push(*area);
        }

        // À direita: ordem (seletor que cicla) e busca.
        let busca_w = 240.min(util / 3);
        let bx = x + util - 16 - busca_w;
        p.arredondado(bx, y + 10, busca_w, 32, 8, BG);
        p.contorno(bx, y + 10, busca_w, 32, if self.busca_ativa { ACCENT } else { LINE });
        p.linha(bx + 12, y + 20, bx + 17, y + 29, DIM);
        let tx = bx + 26;
        if self.busca.is_empty() && !self.busca_ativa {
            p.texto(tx, y + 19, "Buscar no catálogo…", 12, DIM, Alinhamento::Esquerda);
        } else {
            let (ini, fim) = pc::janela_do_cursor(&self.busca, self.cursor, 26);
            let visivel = &self.busca[ini..fim];
            p.texto(tx, y + 19, visivel, 12, TEXT, Alinhamento::Esquerda);
            if self.busca_ativa {
                let (cw, _) = p.text_size(visivel, 12);
                p.retangulo(tx + cw + 1, y + 18, 1, 16, ACCENT);
            }
        }
        areas.push(Area::nova(Alvo::Acao(Acao::FocarBusca), bx, y + 10, busca_w - 28, 32));
        if !self.busca.is_empty() {
            p.texto(bx + busca_w - 14, y + 17, "×", 14, DIM, Alinhamento::Centro);
            areas.push(Area::nova(Alvo::Acao(Acao::LimparBusca), bx + busca_w - 30, y + 12, 24, 28));
        }

        let ordem_rotulo = format!("{} ▾", self.ordem.rotulo());
        let (ow, _) = p.text_size(&ordem_rotulo, 12);
        let ow = ow + 24;
        let ox = bx - 12 - ow;
        p.arredondado(ox, y + 10, ow, 32, 8, BG);
        p.contorno(ox, y + 10, ow, 32, LINE);
        p.texto(ox + 12, y + 19, &ordem_rotulo, 12, DIM, Alinhamento::Esquerda);
        areas.push(Area::nova(Alvo::Ordem, ox, y + 10, ow, 32));

        // Contagem: "N itens" ou "N de M" quando há filtro.
        let total = self.itens().len();
        let n = self.filtrados().len();
        let resumo = if n == total { format!("{total} itens") } else { format!("{n} de {total}") };
        let (rw, _) = p.text_size(&resumo, 11);
        if ox - 12 - rw > x + 16 + chips.last().map(|a| a.x + a.w - x).unwrap_or(0) {
            p.texto(ox - 12, y + 21, &resumo, 11, DIM, Alinhamento::Direita);
        }
    }

    /// A grade de cartões, com rolagem e clip.
    fn desenhar_grade(&self, p: &mut Pintor, areas: &mut Vec<Area>, x: i32, topo: i32, util: i32) {
        let itens: Vec<&Item> = self.itens_da_grade();
        let visivel = self.altura_visivel();
        p.clip(Some((x, topo, util, visivel)));

        if itens.is_empty() {
            let (t, s) = match (self.aba, self.itens().is_empty()) {
                (Aba::Conta, _) => (
                    "Sua biblioteca está vazia",
                    "o jogo aparece aqui quando o servidor emitir a licença assinada",
                ),
                (_, true) => (
                    "Catálogo vazio",
                    "passe --catalogo <arquivo.json> — ou conecte uma loja externa",
                ),
                (_, false) => ("Nada com esse filtro", "limpe a busca ou troque o filtro"),
            };
            p.texto(x, topo + 24, t, 16, TEXT, Alinhamento::Esquerda);
            p.texto(x, topo + 50, s, 12, DIM, Alinhamento::Esquerda);
            p.clip(None);
            return;
        }

        let cols = pc::colunas(util, pc::CARD_MIN);
        let w = pc::largura_do_cartao(util, cols);
        let art = pc::arte_h(w);
        for area in pc::areas_da_grade(itens.len(), x, topo, util, visivel, self.rolagem) {
            let Alvo::Cartao(n) = area.alvo else { continue };
            let Some(item) = itens.get(n) else { continue };
            let selecionado = n == self.selecao;
            let hover = self.hover == Some(Alvo::Cartao(n));

            p.arredondado(area.x, area.y, area.w, pc::cartao_h(w), 10, CARD);
            p.contorno(area.x, area.y, area.w, pc::cartao_h(w), if selecionado { ACCENT } else { LINE });
            crate::capa::desenhar(
                p,
                crate::capa::Area { x: area.x + 1, y: area.y + 1, w: area.w - 2, h: art },
                &item.slug,
                &item.titulo,
                selecionado || hover,
            );

            p.texto_limitado(area.x + 12, area.y + art + 10, &item.titulo, 14, TEXT, area.w - 24);
            let ano = if item.ano == 0 { "—".into() } else { item.ano.to_string() };
            let estado = if self.instalado(&item.slug) { "no console" } else { "aarch64" };
            p.texto(
                area.x + 12,
                area.y + art + 30,
                &format!("{ano}  ·  {}  ·  {estado}", item.versao),
                11,
                if self.instalado(&item.slug) { OK } else { DIM },
                Alinhamento::Esquerda,
            );
            let cor = if item.preco.eh_gratis() { OK } else { TEXT };
            p.texto(area.x + 12, area.y + art + 50, &item.preco.to_string(), 13, cor, Alinhamento::Esquerda);
            p.texto(
                area.x + area.w - 12,
                area.y + art + 50,
                &pc::bytes_legiveis(item.tamanho_bytes),
                11,
                DIM,
                Alinhamento::Direita,
            );

            areas.push(area);
        }

        p.clip(None);
        self.desenhar_barra_de_rolagem(p, x, topo, util, visivel);
    }

    /// Indicador de rolagem: sem ele, a grade cortada no meio lê como lista
    /// completa.
    fn desenhar_barra_de_rolagem(&self, p: &mut Pintor, x: i32, topo: i32, util: i32, visivel: i32) {
        let conteudo = self.altura_do_conteudo();
        if conteudo <= visivel {
            return;
        }
        let bx = x + util - 6;
        let frac = visivel as f32 / conteudo as f32;
        let h = ((visivel as f32) * frac).max(24.0) as i32;
        let max = (conteudo - visivel) as f32;
        let y = topo + ((self.rolagem as f32 / max) * (visivel - h) as f32) as i32;
        p.arredondado(bx, topo, 4, visivel, 2, PANEL2);
        p.arredondado(bx, y.max(topo), 4, h, 2, LINE);
    }

    // -- seção Minha Conta -------------------------------------------

    fn desenhar_conta(&self, p: &mut Pintor, areas: &mut Vec<Area>) {
        let x = pc::x0(p.largura);
        let util = pc::largura_util(p.largura);
        let y = pc::BARRA_H + 20;

        // Painel do console: é o destino de tudo nesta loja.
        p.arredondado(x, y, util, pc::CONSOLE_H, 12, PANEL);
        p.contorno(x, y, util, pc::CONSOLE_H, LINE);
        self.icone(p, x + 18, y + 22, 44, "G", OK);
        p.texto(x + 76, y + 20, "CONSOLE GIOCHI", 10, OK, Alinhamento::Esquerda);
        p.texto_limitado(
            x + 76,
            y + 36,
            "aarch64 • /user/apps • 3 aparelhos suportados",
            13,
            TEXT,
            util - 460,
        );
        p.texto(x + 76, y + 58, "X55 · X35H · R35S", 11, DIM, Alinhamento::Esquerda);

        // Espaço do cartão.
        let (usado, total) = self.espaco;
        let sx = x + util - 400;
        p.arredondado(sx, y + 16, 236, 60, 10, BG);
        p.contorno(sx, y + 16, 236, 60, LINE);
        // O rótulo diz **onde** o número foi medido. Sem isso, apontar
        // `--cartao` para uma cópia faria a tela mostrar o disco do PC com o
        // nome do cartão do console — um número verdadeiro sobre outra coisa.
        let rotulo = match self.montagem.as_deref() {
            Some("/user") => "Cartão do console (/user)".to_string(),
            Some(ponto) => format!("Sistema de arquivos {ponto}"),
            None => "Cartão do console".to_string(),
        };
        let do_cartao = self.montagem.as_deref() == Some("/user");
        p.texto(sx + 14, y + 24, &rotulo, 10, if do_cartao { DIM } else { WARN }, Alinhamento::Esquerda);
        match (usado, total) {
            (Some(u), Some(t)) if t > 0 => {
                p.texto(sx + 14, y + 42, &format!("{} de {}", pc::bytes_legiveis(u), pc::bytes_legiveis(t)), 12, TEXT, Alinhamento::Esquerda);
                let frac = pc::fracao_de_espaco(usado, total).unwrap_or(0.0);
                p.arredondado(sx + 14, y + 60, 208, 6, 3, PANEL2);
                let w = (208.0 * frac) as i32;
                if w > 0 {
                    p.arredondado(sx + 14, y + 60, w.max(6), 6, 3, if frac > 0.9 { DANGER } else { OK });
                }
            }
            _ => {
                // Não medido ≠ vazio. "—" é a diferença entre "não sei" e
                // "está cheio"/"está vazio".
                p.texto(sx + 14, y + 44, "—", 14, DIM, Alinhamento::Esquerda);
                p.texto(sx + 40, y + 47, "não medido", 10, DIM, Alinhamento::Esquerda);
            }
        }

        // Sincronizar.
        let rotulo = "Sincronizar";
        let (bw, _) = p.text_size(rotulo, 13);
        let bw = bw + 40;
        let bx = x + util - 16 - bw;
        p.arredondado(bx, y + 30, bw, pc::BOTAO_H, 8, ACCENT);
        p.texto(bx + bw / 2, y + 38, rotulo, 13, BG, Alinhamento::Centro);
        areas.push(Area::nova(Alvo::Acao(Acao::Sincronizar), bx, y + 30, bw, pc::BOTAO_H));

        // Sub-abas + "ocultar incompatíveis".
        let y2 = y + pc::CONSOLE_H + pc::CALHA;
        p.arredondado(x, y2, util, pc::FAIXA_H, 10, PANEL);
        p.contorno(x, y2, util, pc::FAIXA_H, LINE);
        let rotulos: Vec<String> = SubAba::TODAS
            .iter()
            .map(|s| {
                let n = match s {
                    SubAba::Biblioteca => self.biblioteca.len(),
                    SubAba::Instalados => self.instalados.len(),
                    SubAba::Historico => self.biblioteca.len(),
                };
                format!("{} ({n})", s.rotulo())
            })
            .collect();
        let larguras: Vec<i32> = rotulos.iter().map(|r| p.text_size(r, 13).0).collect();
        let subs = pc::areas_das_subabas(x + 16, y2 + 10, &larguras);
        for (i, area) in subs.iter().enumerate() {
            self.pilula(p, *area, self.subaba == SubAba::TODAS[i], &rotulos[i], ACCENT);
            areas.push(*area);
        }

        // Caixa "ocultar o que não cabe". Só faz sentido com o espaço medido.
        let cx = x + util - 16 - 240;
        let marcado = self.incompat_oculto;
        p.arredondado(cx, y2 + 16, 14, 14, 3, if marcado { ACCENT } else { BG });
        p.contorno(cx, y2 + 16, 14, 14, if self.livre().is_some() { LINE } else { PANEL2 });
        if marcado {
            p.texto(cx + 4, y2 + 14, "✓", 11, BG, Alinhamento::Esquerda);
        }
        p.texto(
            cx + 22,
            y2 + 16,
            "Ocultar o que não cabe",
            11,
            if self.livre().is_some() { DIM } else { PANEL2 },
            Alinhamento::Esquerda,
        );
        areas.push(Area::nova(Alvo::Acao(Acao::AlternarIncompat), cx, y2 + 10, 230, 26));

        let topo = y2 + pc::FAIXA_H + pc::CALHA;
        match self.subaba {
            SubAba::Biblioteca => self.desenhar_grade(p, areas, x, topo, util),
            SubAba::Instalados => self.desenhar_instalados(p, areas, x, topo, util),
            SubAba::Historico => self.desenhar_historico(p, areas, x, topo, util),
        }

        if !self.mensagem.is_empty() {
            p.texto_limitado(x, p.altura - pc::RODAPE_H - 20, &self.mensagem, 11, WARN, util);
        }
    }

    fn desenhar_instalados(&self, p: &mut Pintor, areas: &mut Vec<Area>, x: i32, topo: i32, util: i32) {
        let visivel = self.altura_visivel();
        if self.instalados.is_empty() {
            p.texto(x, topo + 20, "Nenhum app do catálogo no console", 14, TEXT, Alinhamento::Esquerda);
            p.texto(
                x,
                topo + 44,
                "monte o cartão e abra a loja com --cartao <dir> para ver o que está lá",
                12,
                DIM,
                Alinhamento::Esquerda,
            );
            return;
        }
        self.desenhar_cabecalho_tabela(p, x, topo, util, &["APP", "NO CONSOLE", "PREÇO", "TAMANHO"]);
        p.clip(Some((x, topo + 24, util, visivel)));
        for area in pc::areas_das_linhas(self.instalados.len(), x, topo + 26, util, self.rolagem, visivel) {
            let Alvo::Linha(i) = area.alvo else { continue };
            let Some(slug) = self.instalados.get(i) else { continue };
            let sel = i == self.selecao_linha;
            p.arredondado(area.x, area.y, area.w, pc::LINHA_H, 8, if sel { PANEL2 } else { CARD });
            p.texto_limitado(area.x + 14, area.y + 11, slug, 13, TEXT, area.w / 2);
            p.texto(area.x + area.w / 2, area.y + 12, "instalado", 11, OK, Alinhamento::Esquerda);
            let item = self.itens().iter().find(|it| &it.slug == slug);
            let preco = item.map(|i| i.preco.to_string()).unwrap_or_else(|| "—".into());
            p.texto(area.x + area.w - 240, area.y + 12, &preco, 11, DIM, Alinhamento::Esquerda);
            let tam = item.map(|i| pc::bytes_legiveis(i.tamanho_bytes)).unwrap_or_else(|| "—".into());
            p.texto(area.x + area.w - 16, area.y + 12, &tam, 11, DIM, Alinhamento::Direita);
            areas.push(area);
        }
        p.clip(None);
    }

    fn desenhar_historico(&self, p: &mut Pintor, areas: &mut Vec<Area>, x: i32, topo: i32, util: i32) {
        let visivel = self.altura_visivel();
        if self.biblioteca.is_empty() {
            p.texto(x, topo + 20, "Nenhuma licença na conta", 14, TEXT, Alinhamento::Esquerda);
            p.texto(
                x,
                topo + 44,
                "a licença é assinada pelo servidor e vinculada a este console",
                12,
                DIM,
                Alinhamento::Esquerda,
            );
            return;
        }
        self.desenhar_cabecalho_tabela(p, x, topo, util, &["PACOTE", "ESTADO", "ORIGEM", "AÇÃO"]);
        p.clip(Some((x, topo + 24, util, visivel)));
        for area in pc::areas_das_linhas(self.biblioteca.len(), x, topo + 26, util, self.rolagem, visivel) {
            let Alvo::Linha(i) = area.alvo else { continue };
            let Some((slug, estado)) = self.biblioteca.get(i) else { continue };
            let sel = i == self.selecao_linha;
            p.arredondado(area.x, area.y, area.w, pc::LINHA_H, 8, if sel { PANEL2 } else { CARD });
            p.texto_limitado(area.x + 14, area.y + 11, slug, 13, TEXT, area.w / 2);
            p.texto(area.x + area.w / 2, area.y + 12, estado, 11, OK, Alinhamento::Esquerda);
            p.texto(area.x + area.w - 220, area.y + 12, "Giochi", 11, DIM, Alinhamento::Esquerda);
            p.texto(area.x + area.w - 16, area.y + 12, "instalar no console", 11, ACCENT, Alinhamento::Direita);
            areas.push(area);
        }
        p.clip(None);
    }

    fn desenhar_cabecalho_tabela(&self, p: &mut Pintor, x: i32, topo: i32, util: i32, cols: &[&str]) {
        if let Some(pri) = cols.first() {
            p.texto(x + 14, topo, pri, 10, DIM, Alinhamento::Esquerda);
        }
        if cols.len() >= 2 {
            p.texto(x + util / 2, topo, cols[1], 10, DIM, Alinhamento::Esquerda);
        }
        if cols.len() >= 3 {
            p.texto(x + util - 240, topo, cols[2], 10, DIM, Alinhamento::Esquerda);
        }
        if cols.len() >= 4 {
            p.texto(x + util - 16, topo, cols[3], 10, DIM, Alinhamento::Direita);
        }
        p.linha(x, topo + 18, x + util, topo + 18, LINE);
    }

    // -- seção Lojas Externas ----------------------------------------

    fn desenhar_externas(&self, p: &mut Pintor, _areas: &mut Vec<Area>) {
        let x = pc::x0(p.largura);
        let util = pc::largura_util(p.largura);
        let y = pc::BARRA_H + 20;

        p.arredondado(x, y, util, 92, 12, PANEL);
        p.contorno(x, y, util, 92, LINE);
        p.texto(x + 24, y + 18, "Conectores de lojas externas", 18, TEXT, Alinhamento::Esquerda);
        let texto = "Vincule sua conta e a loja filtra os builds Linux ARM64 (aarch64), \
                     assina o pacote e entrega em /user/apps. O que vem de fora entra como \
                     sideload: a chave .sig significa «veio do Giochi» e não é emitida para \
                     conteúdo de terceiro.";
        let mut ty = y + 46;
        for linha in quebrar(texto, (util / 7).max(40) as usize).into_iter().take(2) {
            p.texto_limitado(x + 24, ty, &linha, 12, DIM, util - 48);
            ty += 18;
        }

        let y2 = y + 92 + pc::CALHA;
        let cols = pc::colunas(util, pc::CARD_MIN);
        let w = pc::largura_do_cartao(util, cols);
        let h = 198;
        let conectores: [(&str, &str, &str, &str, crate::desenho::Color); 3] = [
            (
                "it",
                "itch.io",
                "não conectado",
                "Importa a sua coleção, escolhe o build Linux ARM64 e empacota. A chave de API \
                 fica no painel do PC (giochi-painel); esta loja não pede credencial.",
                ROSA,
            ),
            (
                "PM",
                "Repositório comunitário",
                "declarado",
                "Índices JSON compatíveis com o contrato do Giochi OS — ports do PortMaster e \
                 jogos da comunidade, sempre como sideload, com a procedência à mostra.",
                WARN,
            ),
            (
                "STM",
                "Steam",
                "sem binário ARM64",
                "Não há jogo de PC aqui: o console é aarch64. O caminho é streaming, e ele não \
                 instala nada em /user/apps.",
                DIM,
            ),
        ];
        for (i, (sigla, titulo, estado, texto, cor)) in conectores.into_iter().enumerate() {
            let cx = x + i as i32 * (w + pc::CALHA);
            p.arredondado(cx, y2, w, h, 12, PANEL);
            p.contorno(cx, y2, w, h, LINE);
            self.icone(p, cx + 18, y2 + 18, 38, sigla, cor);
            p.texto(cx + 68, y2 + 20, titulo, 14, TEXT, Alinhamento::Esquerda);
            p.texto(cx + 68, y2 + 40, estado, 10, cor, Alinhamento::Esquerda);
            let mut ly = y2 + 70;
            for linha in quebrar(texto, (w / 7).max(24) as usize).into_iter().take(6) {
                p.texto_limitado(cx + 18, ly, &linha, 11, DIM, w - 36);
                ly += 16;
            }
            // O botão diz o que **não** acontece, em vez de prometer.
            p.arredondado(cx + 18, y2 + h - 46, w - 36, pc::BOTAO_H, 8, PANEL2);
            p.contorno(cx + 18, y2 + h - 46, w - 36, pc::BOTAO_H, LINE);
            let rotulo = match i {
                0 => "Conectar pelo painel",
                1 => "Adicionar índice",
                _ => "Ver como streaming",
            };
            let (rw, _) = p.text_size(rotulo, 12);
            p.texto(cx + 18 + (w - 36 - rw) / 2, y2 + h - 46 + 9, rotulo, 12, DIM, Alinhamento::Esquerda);
        }
    }

    // -- modal -------------------------------------------------------

    /// Ficha e pagamento, como modal sobre a seção.
    ///
    /// Modal, e não tela cheia: no PC o usuário quer o contexto atrás. A cortina
    /// também é o que impede o clique de atravessar.
    fn desenhar_modal(&self, p: &mut Pintor, areas: &mut Vec<Area>) {
        p.retangulo_alfa(0, 0, p.largura, p.altura, Pintor::com_alfa(BG, 214));

        let w = 720.min(p.largura - 80);
        let h = 430.min(p.altura - 60);
        let x = (p.largura - w) / 2;
        let y = (p.altura - h) / 2;

        // O véu é o primeiro alvo: clique fora do painel fecha.
        areas.push(Area::nova(Alvo::Acao(Acao::Fechar), 0, 0, p.largura, p.altura));

        p.arredondado(x, y, w, h, 14, PANEL);
        p.contorno(x, y, w, h, LINE);

        p.texto(x + w - 20, y + 8, "×", 20, DIM, Alinhamento::Direita);
        areas.push(Area::nova(Alvo::Acao(Acao::Fechar), x + w - 46, y + 6, 38, 32));

        if self.modal == Modal::Pagamento {
            self.desenhar_pagamento(p, areas, (x, y, w, h));
            return;
        }

        let Some(item) = self.item_da_grade() else { return };
        let (px, py) = (x + 24, y + 24);
        let art_w = 260;
        crate::capa::desenhar(
            p,
            crate::capa::Area { x: px, y: py, w: art_w, h: pc::arte_h(art_w) },
            &item.slug,
            &item.titulo,
            true,
        );

        let tx = px + art_w + 24;
        let largura = x + w - 24 - tx;
        p.texto_limitado(tx, py, &item.titulo, 20, TEXT, largura);
        let ano = if item.ano == 0 { "—".to_string() } else { item.ano.to_string() };
        p.texto(tx, py + 30, &format!("{ano}  ·  versão {}", item.versao), 12, DIM, Alinhamento::Esquerda);
        // O que o item é: jogo de **console**. Escrever "PC" aqui seria a
        // mentira que este layout existe para evitar.
        p.texto(
            tx,
            py + 50,
            &format!("Console Giochi · aarch64 · {} · {}", pc::bytes_legiveis(item.tamanho_bytes), item.preco),
            12,
            if item.preco.eh_gratis() { OK } else { DIM },
            Alinhamento::Esquerda,
        );
        let mut ly = py + 78;
        for linha in quebrar(&item.descricao, (largura / 7).max(24) as usize).into_iter().take(4) {
            p.texto_limitado(tx, ly, &linha, 12, TEXT, largura);
            ly += 18;
        }

        // Estado no console, quando medido.
        let cabe = self.cabe_no_console(item);
        let estado = if self.instalado(&item.slug) {
            ("Já está no console", OK)
        } else {
            match cabe {
                Some(true) => ("Cabe no cartão do console", OK),
                Some(false) => ("Não cabe: falta espaço no cartão", DANGER),
                None => ("Espaço do console não medido", DIM),
            }
        };
        p.texto(tx, py + 166, estado.0, 11, estado.1, Alinhamento::Esquerda);

        // Ação.
        let rotulo = if item.preco.eh_gratis() {
            "Baixar".to_string()
        } else {
            format!("Adquirir · {}", item.preco)
        };
        let (bw, _) = p.text_size(&rotulo, 13);
        let bw = bw + 40;
        let by = y + h - pc::BOTAO_H - 56;
        p.arredondado(tx, by, bw, pc::BOTAO_H, 8, ACCENT);
        p.texto(tx + bw / 2, by + 8, &rotulo, 13, BG, Alinhamento::Centro);
        areas.push(Area::nova(Alvo::Acao(Acao::Adquirir), tx, by, bw, pc::BOTAO_H));

        if !self.mensagem.is_empty() {
            p.texto_limitado(tx + bw + 12, by + 9, &self.mensagem, 11, WARN, largura - bw - 12);
        }

        let cy = y + h - 36;
        p.linha(x + 24, cy - 12, x + w - 24, cy - 12, LINE);
        p.texto(x + 24, cy, "Entrega", 10, DIM, Alinhamento::Esquerda);
        p.texto(x + 90, cy, "o console extrai o .giochi em /user/apps — copiar o arquivo não instala", 10, DIM, Alinhamento::Esquerda);
        p.texto(x + w - 24, cy, "assinatura Ed25519", 10, DIM, Alinhamento::Direita);
    }

    fn desenhar_pagamento(&self, p: &mut Pintor, areas: &mut Vec<Area>, r: (i32, i32, i32, i32)) {
        let (x, y, w, h) = r;
        let px = x + 24;
        p.texto(px, y + 22, "Pagamento", 20, TEXT, Alinhamento::Esquerda);
        let Some(pedido) = &self.pedido else {
            p.texto(px, y + 70, "sem pedido", 13, DIM, Alinhamento::Esquerda);
            return;
        };
        p.texto(px, y + 50, &format!("pedido {}", pedido.id), 11, DIM, Alinhamento::Esquerda);

        if let EstadoPedido::Aguardando { pix: Some(pix), .. } = pedido.estado() {
            p.texto(x + w - 24, y + 22, &pix.valor.to_string(), 20, TEXT, Alinhamento::Direita);

            let by = y + 78;
            p.arredondado(px, by, w - 48, 96, 10, PANEL2);
            p.texto(px + 16, by + 12, "PIX copia e cola", 11, DIM, Alinhamento::Esquerda);
            for (i, linha) in quebrar(&pix.copia_e_cola, 76).into_iter().take(2).enumerate() {
                p.texto(px + 16, by + 34 + i as i32 * 18, &linha, 11, TEXT, Alinhamento::Esquerda);
            }
            p.texto(
                px + 16,
                by + 74,
                &format!("{} caracteres · recebedor: {}", pix.copia_e_cola.len(), pix.recebedor),
                10,
                DIM,
                Alinhamento::Esquerda,
            );

            if self.demo {
                p.texto_limitado(
                    px,
                    by + 104,
                    "CÓDIGO DE TESTE: não é pagável. Em produção vem do provedor de pagamento.",
                    11,
                    DANGER,
                    w - 48,
                );
            }
        }

        let rotulo = "Já paguei";
        let (rw, _) = p.text_size(rotulo, 13);
        let bw = rw + 40;
        let by = y + h - pc::BOTAO_H - 24;
        p.arredondado(px, by, bw, pc::BOTAO_H, 8, PANEL2);
        p.contorno(px, by, bw, pc::BOTAO_H, LINE);
        p.texto(px + bw / 2, by + 8, rotulo, 13, TEXT, Alinhamento::Centro);
        areas.push(Area::nova(Alvo::Acao(Acao::JaPaguei), px, by, bw, pc::BOTAO_H));

        if !self.mensagem.is_empty() {
            p.texto_limitado(px + bw + 14, by + 9, &self.mensagem, 11, WARN, w - 48 - bw - 28);
        }
    }

    fn desenhar_rodape(&self, p: &mut Pintor) {
        let y = p.altura - pc::RODAPE_H;
        p.retangulo(0, y, p.largura, pc::RODAPE_H, PANEL);
        p.linha(0, y, p.largura, y, LINE);
        let dica = if self.busca_ativa {
            "digite para filtrar   ·   Backspace apaga   ·   Esc sai do campo"
        } else {
            match self.aba {
                Aba::Loja => "clique ou setas para escolher   ·   Tab busca   ·   roda do mouse rola   ·   Q sai",
                Aba::Conta => "abas acima trocam a lista   ·   clique numa linha   ·   Esc volta à loja",
                Aba::Externas => "Esc volta à loja",
            }
        };
        p.texto(pc::x0(p.largura), y + 7, dica, 11, DIM, Alinhamento::Esquerda);
        p.texto(
            p.largura - pc::MARGEM,
            y + 7,
            "Giochi OS no PC — o console é o destino",
            11,
            DIM,
            Alinhamento::Direita,
        );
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
    use giochi_loja_core::catalogo::VERSAO as CATALOGO_V;
    use giochi_loja_core::pagamento::Estado as EstadoPedido;
    use giochi_loja_core::preco::{Moeda, Preco};

    fn item(slug: &str, centavos: u32, bytes: u64) -> Item {
        Item {
            slug: slug.into(),
            titulo: slug.into(),
            ano: 2000,
            descricao: "d".into(),
            preco: Preco::new(centavos, Moeda::BRL),
            versao: "1.0.0".into(),
            tamanho_bytes: bytes,
            sha256: String::new(),
            url: format!("https://x/{slug}.giochi"),
            assinatura: String::new(),
            chave_pacote: String::new(),
        }
    }

    fn catalogo_de(itens: Vec<Item>) -> Catalogo {
        Catalogo { versao: CATALOGO_V, gerado_em: 0, invalida_antes: None, itens }
    }

    fn estado() -> Estado {
        let c = catalogo_de(vec![
            item("alfa", 0, 1_000),
            item("beta", 1990, 2_000),
            item("gama", 990, 3_000),
        ]);
        Estado::novo(1180, 760).com_catalogo(c)
    }

    fn estado_demo() -> Estado {
        let c = catalogo_de(vec![
            item("alfa", 0, 1_000),
            item("beta", 1990, 2_000),
            item("gama", 990, 3_000),
        ]);
        Estado::novo(1180, 760).com_catalogo(c).demo()
    }

    /// As áreas como o desenho publicaria numa janela 1180×760.
    fn areas_do_quadro() -> Vec<Area> {
        let util = pc::largura_util(1180);
        let x = pc::x0(1180);
        let mut v = pc::areas_das_abas(x + 214, 16, &[30, 80, 100]);
        let y_faixa = pc::BARRA_H + 20 + pc::HERO_H + pc::CALHA;
        v.extend(pc::areas_dos_filtros(
            x + 16,
            y_faixa + 11,
            &[40, 60, 40, 70],
        ));
        let topo = y_faixa + pc::FAIXA_H + pc::CALHA;
        v.extend(pc::areas_da_grade(3, x, topo, util, 380, 0));
        // O seletor de ordem fica à direita da faixa.
        v.push(Area::nova(Alvo::Ordem, x + util - 340, y_faixa + 10, 120, 32));
        v
    }

    fn centro(a: &Area) -> (i32, i32) {
        (a.x + a.w / 2, a.y + a.h / 2)
    }

    fn clicar(e: &mut Estado, alvo: Alvo) {
        let areas = areas_do_quadro();
        let a = areas.iter().find(|a| a.alvo == alvo).unwrap_or_else(|| panic!("sem área {alvo:?}"));
        let (x, y) = centro(a);
        e.publicar_areas(areas);
        e.clique(x, y);
    }

    #[test]
    fn setas_nao_saem_da_grade() {
        let mut e = estado();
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
        // A conferência é contra a **mesma** função que o desenho usa, e não
        // contra um número mágico — um teste que fixa "3 colunas" reprova (ou,
        // pior, passa) quando o layout muda de propósito.
        let mut e = estado();
        assert_eq!(e.grade.colunas, pc::colunas(pc::largura_util(1180), pc::CARD_MIN));
        e.tecla(Tecla::Direita);
        assert_eq!(e.selecao, 1, "→ deveria andar um item");
    }

    #[test]
    fn enter_abre_a_ficha_do_item_selecionado() {
        let mut e = estado();
        e.tecla(Tecla::Direita);
        e.tecla(Tecla::Confirmar);
        assert_eq!(e.modal, Modal::Ficha);
        assert_eq!(e.item_da_grade().unwrap().slug, "beta");
    }

    #[test]
    fn esc_fecha_o_campo_antes_do_modal_e_o_modal_antes_da_secao() {
        let mut e = estado();
        e.tecla(Tecla::Confirmar); // abre a ficha
        assert_eq!(e.modal, Modal::Ficha);
        e.tecla(Tecla::Busca);
        assert!(e.busca_ativa());
        e.tecla(Tecla::Voltar);
        assert!(!e.busca_ativa(), "Esc não tirou o foco do campo");
        assert_eq!(e.modal, Modal::Ficha, "Esc fechou o modal junto com o campo");
        e.tecla(Tecla::Voltar);
        assert_eq!(e.modal, Modal::Nenhum);
        assert!(e.tecla(Tecla::Voltar), "Esc na loja encerrou o app");
        assert_eq!(e.aba, Aba::Loja, "Esc na loja trocou de seção");
    }

    #[test]
    fn q_sai() {
        let mut e = estado();
        assert!(!e.tecla(Tecla::Sair));
    }

    #[test]
    fn comprar_sem_provedor_nao_cria_pedido_e_avisa() {
        // A regra mais importante da tela: não inventar código PIX.
        let mut e = estado();
        e.tecla(Tecla::Confirmar); // ficha
        e.tecla(Tecla::Confirmar); // adquirir
        assert_eq!(e.modal, Modal::Ficha, "abriu o pagamento sem provedor");
        assert!(e.pedido.is_none(), "criou pedido sem provedor");
        assert!(e.mensagem.contains("provedor"), "{}", e.mensagem);
    }

    #[test]
    fn em_demo_o_pedido_existe_e_fica_aguardando() {
        let mut e = estado_demo();
        e.tecla(Tecla::Confirmar);
        e.tecla(Tecla::Confirmar);
        assert_eq!(e.modal, Modal::Pagamento);
        let p = e.pedido.as_ref().unwrap();
        assert!(matches!(p.estado(), EstadoPedido::Aguardando { pix: Some(_), .. }), "{:?}", p.estado());
    }

    #[test]
    fn a_tela_de_pagamento_nao_se_declara_paga() {
        // O botão "Já paguei" não pode virar `Pago`: só o servidor faz isso.
        let mut e = estado_demo();
        e.tecla(Tecla::Confirmar);
        e.tecla(Tecla::Confirmar);
        for _ in 0..10 {
            e.tecla(Tecla::Confirmar);
        }
        let p = e.pedido.as_ref().unwrap();
        assert!(!matches!(p.estado(), EstadoPedido::Pago { .. }), "cliente se declarou pago");
        assert!(p.licenca().is_none());
        assert!(e.mensagem.contains("servidor"), "{}", e.mensagem);
    }

    #[test]
    fn catalogo_vazio_nao_quebra_nem_seleciona() {
        let mut e = Estado::novo(1180, 760).com_catalogo(catalogo_de(vec![]));
        e.tecla(Tecla::Baixo);
        e.tecla(Tecla::Confirmar);
        assert_eq!(e.selecao, 0);
        assert_eq!(e.modal, Modal::Nenhum, "abriu ficha de catálogo vazio");
        assert!(e.item_da_grade().is_none());
    }

    // ---- interação de PC: clique, texto e rolagem ----

    #[test]
    fn clique_na_aba_leva_para_a_secao_certa() {
        let mut e = estado();
        clicar(&mut e, Alvo::Aba(Aba::Conta));
        assert_eq!(e.aba, Aba::Conta);
        clicar(&mut e, Alvo::Aba(Aba::Externas));
        assert_eq!(e.aba, Aba::Externas);
        clicar(&mut e, Alvo::Aba(Aba::Loja));
        assert_eq!(e.aba, Aba::Loja);
    }

    #[test]
    fn clique_no_cartao_abre_a_ficha_do_item_certo() {
        // Clicar no terceiro cartão tem de abrir o terceiro — não o primeiro.
        let mut e = estado();
        clicar(&mut e, Alvo::Cartao(2));
        assert_eq!(e.selecao, 2);
        assert_eq!(e.modal, Modal::Ficha);
        assert_eq!(e.item_da_grade().unwrap().slug, "gama");
    }

    #[test]
    fn clique_no_filtro_de_gratuitos_reduz_a_grade() {
        let mut e = estado();
        clicar(&mut e, Alvo::Filtro(Filtro::Gratis));
        assert_eq!(e.filtro, Filtro::Gratis);
        assert_eq!(e.filtrados().len(), 1, "só o item de preço zero é grátis");
        assert_eq!(e.item_da_grade().unwrap().slug, "alfa");
    }

    #[test]
    fn clique_no_filtro_no_console_usa_o_disco() {
        // "No console" não é um campo do catálogo: é o que está no cartão.
        let mut e = estado().com_instalados(vec!["gama".into()]);
        clicar(&mut e, Alvo::Filtro(Filtro::NoConsole));
        assert_eq!(e.filtrados().len(), 1);
        assert_eq!(e.item_da_grade().unwrap().slug, "gama");
    }

    #[test]
    fn digitar_no_campo_filtra_e_o_backspace_devolve() {
        let mut e = estado();
        e.tecla(Tecla::Busca);
        assert!(e.busca_ativa());
        e.digitar('b');
        assert_eq!(e.busca, "b");
        assert_eq!(e.cursor(), 1);
        assert_eq!(e.filtrados().len(), 1);
        assert_eq!(e.item_da_grade().unwrap().slug, "beta");
        e.apagar();
        assert_eq!(e.busca, "");
        assert_eq!(e.filtrados().len(), 3);
    }

    #[test]
    fn digitar_sem_foco_nao_escreve() {
        // Sem foco, uma tecla é atalho — não texto.
        let mut e = estado();
        e.digitar('b');
        assert_eq!(e.busca, "");
        assert_eq!(e.filtrados().len(), 3);
    }

    #[test]
    fn a_roda_nao_passa_do_fim_do_catalogo() {
        let mut e = estado();
        e.roda(50);
        assert_eq!(e.rolagem, 0, "rolou uma grade que cabe inteira");
        e.roda(-50);
        assert_eq!(e.rolagem, 0);
    }

    #[test]
    fn com_muitos_itens_a_roda_rola_e_para_no_limite() {
        let itens: Vec<_> = (0..60).map(|i| item(&format!("app{i:02}"), 100, 1_000)).collect();
        let mut e = Estado::novo(1180, 760).com_catalogo(catalogo_de(itens));
        e.roda(3);
        assert!(e.rolagem > 0, "não rolou com 60 itens");
        for _ in 0..40 {
            e.roda(3);
        }
        let max = pc::limitar_rolagem(i32::MAX, e.altura_do_conteudo(), e.altura_visivel());
        assert_eq!(e.rolagem, max);
        assert!(max > 0);
    }

    #[test]
    fn o_clique_fora_de_tudo_tira_o_foco_do_campo() {
        let mut e = estado();
        e.tecla(Tecla::Busca);
        e.publicar_areas(areas_do_quadro());
        e.clique(5, 750); // rodapé, longe de qualquer área
        assert!(!e.busca_ativa());
    }

    #[test]
    fn o_veu_do_modal_impede_o_clique_de_atravessar() {
        let mut e = estado();
        let mut areas = areas_do_quadro();
        areas.push(Area::nova(Alvo::Acao(Acao::Fechar), 0, 0, 1180, 760));
        e.publicar_areas(areas);
        let y_faixa = pc::BARRA_H + 20 + pc::HERO_H + pc::CALHA;
        e.clique(pc::MARGEM + 10, y_faixa + pc::FAIXA_H + 40);
        assert_eq!(e.modal, Modal::Nenhum, "o clique atravessou o véu");
        assert_eq!(e.selecao, 0, "selecionou o cartão atrás do modal");
    }

    #[test]
    fn ocultar_incompativel_so_age_com_o_espaco_medido() {
        // 1 GB usado de 2 GB: 1 GB livre. "beta" (2 KB) cabe; nada é escondido.
        // "enorme" (4 GB) não cabe.
        let c = catalogo_de(vec![
            item("beta", 0, 2_000),
            item("enorme", 0, 4 * 1024 * 1024 * 1024),
        ]);
        let mut e = Estado::novo(1180, 760)
            .com_catalogo(c)
            .com_espaco(Some(1024 * 1024 * 1024), Some(2 * 1024 * 1024 * 1024));
        assert_eq!(e.filtrados().len(), 2);
        e.acao(Acao::AlternarIncompat);
        assert!(e.incompat_oculto);
        assert_eq!(e.filtrados().len(), 1, "o que não cabe continuou na lista");
        assert_eq!(e.item_da_grade().unwrap().slug, "beta");
    }

    #[test]
    fn sem_espaco_medido_ocultar_nao_esconde_e_avisa() {
        // Não medido ≠ incompatível: esconder por falta de dado é inventar.
        let mut e = estado();
        e.acao(Acao::AlternarIncompat);
        assert!(!e.incompat_oculto);
        assert_eq!(e.filtrados().len(), 3);
        assert!(e.mensagem.contains("espaço"), "{}", e.mensagem);
    }

    #[test]
    fn o_seletor_de_ordem_cicla_e_reordena() {
        // Ordem por nome: "alfa", "beta", "gama". Por preço: alfa (0),
        // gama (990), beta (1990) — o segundo muda.
        let mut e = estado();
        assert_eq!(e.item_da_grade().unwrap().slug, "alfa");
        clicar(&mut e, Alvo::Ordem);
        assert_eq!(e.ordem, Ordem::Preco);
        assert_eq!(e.filtrados()[1], 2, "o segundo por preço deveria ser gama (índice 2)");
        clicar(&mut e, Alvo::Ordem);
        assert_eq!(e.ordem, Ordem::Tamanho);
        clicar(&mut e, Alvo::Ordem);
        assert_eq!(e.ordem, Ordem::Nome);
    }

    #[test]
    fn a_conta_mostra_so_o_que_tem_licenca() {
        let mut e = estado();
        e.biblioteca = vec![("gama".into(), "ativa".into())];
        e.trocar_aba(Aba::Conta);
        assert_eq!(e.itens_da_biblioteca().len(), 1);
        assert_eq!(e.item_da_grade().unwrap().slug, "gama");
    }

    #[test]
    fn sincronizar_nao_finge_que_copiou() {
        // Com o console medido, a mensagem manda usar quem copia de verdade.
        let mut e = estado().com_espaco(Some(1), Some(10));
        e.acao(Acao::Sincronizar);
        assert!(e.mensagem.contains("giochi-store"), "{}", e.mensagem);
        // Sem console medido, ela diz o que falta — não uma sincronização falsa.
        let mut sem = estado();
        sem.acao(Acao::Sincronizar);
        assert!(sem.mensagem.contains("cartão"), "{}", sem.mensagem);
    }
}
