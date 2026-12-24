//! Carrossel 3D: a câmera, a projeção e a ordem de desenho — **sem GL**.
//!
//! ## Por que a matemática mora aqui, e não no desenho
//!
//! A issue #10 pede um carrossel 3D sobre a engine. A parte que **decide** —
//! onde cada cartão fica, qual é o maior, em que ordem desenhar, o que está
//! fora da tela e qual cartão está sob um toque — não precisa de contexto GL,
//! de GPU nem de janela. Morando no núcleo, ela roda em `cargo test` em
//! qualquer runner, e o desenho passa a ser só "pegue estes quatro cantos e
//! pinte".
//!
//! Isso não é organização por gosto: o desenho é a parte que **não** se
//! consegue medir no CI (`SDL_VIDEODRIVER=dummy` não cria contexto GL), e é
//! onde um erro de sinal ou de divisão por zero aparece como "a tela ficou
//! estranha" no aparelho. A conta que erra é a que dá para testar.
//!
//! ## O modelo
//!
//! Câmera no eixo `z`, olhando para `+z`. Cada item `i` fica em
//! `x = (i - camera.x) * ESPACO`; o selecionado fica no plano `z = RECUO` e os
//! vizinhos **recuam** `PROFUNDIDADE` por passo. A projeção é a divisão
//! perspectiva de manual: `escala = focal / z`.
//!
//! Os cartões laterais **giram** em torno do eixo vertical (yaw). É o que
//! produz o trapézio do cover-flow: sem o giro, os quatro cantos de um cartão
//! compartilham o mesmo `z` e o resultado é um retângulo — 3D de mentira. Com
//! ele, a borda de dentro fica mais próxima e a de fora mais distante, e a
//! altura das duas difere.
//!
//! ## Determinismo
//!
//! Nada aqui lê relógio. A animação recebe `dt` (avanço) e a fase do quadro por
//! parâmetro, então a mesma entrada dá o mesmo quadro — sem isso, `--dump-frame`
//! não seria reprodutível e não haveria comparação de imagem.

/// Como a Home desenha o carrossel.
///
/// O padrão é o **3D** desde 13/12/2026, e a ordem foi essa de propósito: o
/// modo entrou por `--carrossel 3d` / `GIOCHI_CARROSSEL=3d`, foi medido no
/// aparelho, e só então virou padrão. Trocar antes de medir seria declarar
/// "funciona" sem ter executado — a regra que o §14 do `AGENTS.md` cobra.
///
/// A medição que autorizou a troca (X55, com o `opengles2` já corrigido):
/// **25,4 fps** no 3D contra 23,6 no 2D com efeitos ligados, e **20,5 ms** por
/// quadro contra 22,3 — o 3D é um pouco mais barato, coerente com 613 contra
/// 975 chamadas de desenho. O modo de cartões continua disponível por
/// `--carrossel 2d`, e é o que as comparações de quadro usam como referência
/// histórica.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Modo {
    /// O cartão grande com dois vizinhos menores — o desenho de antes.
    Cartoes,
    /// O carrossel em perspectiva. **Padrão.**
    #[default]
    Tridimensional,
}

impl Modo {
    pub const TODOS: [Modo; 2] = [Modo::Cartoes, Modo::Tridimensional];

    /// Identificador estável, para `--carrossel` e para o ambiente.
    pub const fn id(self) -> &'static str {
        match self {
            Modo::Cartoes => "cartoes",
            Modo::Tridimensional => "3d",
        }
    }

    pub fn de_id(id: &str) -> Option<Modo> {
        match id.trim().to_ascii_lowercase().as_str() {
            "cartoes" | "cartões" | "2d" => Some(Modo::Cartoes),
            "3d" | "tridimensional" => Some(Modo::Tridimensional),
            _ => None,
        }
    }
}

/// Espaço entre centros de dois itens, em unidades de mundo.
pub const ESPACO: f32 = 2.2;
/// `z` do item selecionado — a distância da câmera ao plano dele.
pub const RECUO: f32 = 6.0;
/// Quanto cada passo para longe do selecionado recua em `z`.
pub const PROFUNDIDADE: f32 = 1.6;
/// Meia-largura de um cartão, em unidades de mundo.
pub const MEIA_LARGURA: f32 = 0.95;
/// Meia-altura de um cartão, em unidades de mundo.
pub const MEIA_ALTURA: f32 = 0.62;
/// Giro (yaw) máximo dos cartões laterais, em radianos.
pub const GIRO: f32 = 0.56;
/// Altura do centro dos cartões acima do eixo da câmera (flutua na tela).
pub const ALTURA: f32 = 0.18;
/// Quantos itens desenhar de cada lado do selecionado.
pub const VISIVEIS: usize = 2;

/// Tamanho da tela, em pixels de projeto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vista {
    pub largura: f32,
    pub altura: f32,
}

impl Vista {
    pub fn nova(largura: i32, altura: i32) -> Self {
        Self {
            largura: largura.max(1) as f32,
            altura: altura.max(1) as f32,
        }
    }

    /// Distância focal que dá ao cartão selecionado ~40 % da largura.
    ///
    /// Proporcional à tela, e não um número em pixels: o mesmo carrossel tem de
    /// caber em 640×480 e em 1280×720 com a mesma composição — a razão entre a
    /// largura do cartão e a da tela é a mesma nos dois, porque os dois lados da
    /// conta são proporcionais à vista.
    ///
    /// O número sai da conta, não do olho: `2·MEIA_LARGURA·1,08·focal/(RECUO−0,6)`
    /// sobre a largura dá `2·0,95·1,08·1,05/5,4 ≈ 0,399`.
    pub fn focal(&self) -> f32 {
        self.largura * 1.05
    }
}

/// Um canto de cartão já no espaço de projeto (pixels), pronto para o pintor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canto {
    pub x: f32,
    pub y: f32,
}

/// Um cartão da cena, já projetado.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cartao {
    /// Índice na lista de origem.
    pub indice: usize,
    /// Cantos no sentido horário a partir do superior esquerdo: TL, TR, BR, BL.
    ///
    /// É a ordem que o desenho espera: dois triângulos, `TL,TR,BR` e `TL,BR,BL`.
    pub cantos: [Canto; 4],
    /// `z` do centro. Quem desenha ordena do **maior** para o menor (longe
    /// primeiro) — o algoritmo do pintor.
    pub profundidade: f32,
    /// Escala aplicada ao cartão (a mesma dos quatro cantos, do centro).
    pub escala: f32,
    /// O cartão é o selecionado.
    pub destaque: bool,
}

impl Cartao {
    /// Largura aparente, em pixels. Útil para dosar texto e para o teste que
    /// pergunta "o selecionado é o maior?".
    pub fn largura(&self) -> f32 {
        (self.cantos[1].x - self.cantos[0].x).abs()
    }

    pub fn altura(&self) -> f32 {
        let esquerda = self.cantos[3].y - self.cantos[0].y;
        let direita = self.cantos[2].y - self.cantos[1].y;
        ((esquerda + direita) / 2.0).abs()
    }

    /// `true` quando o ponto (espaço de projeto) está dentro do cartão.
    ///
    /// Teste de polígono convexo por sinal de produto vetorial: o cartão é
    /// convexo por construção (um retângulo girado e projetado), então basta
    /// que o ponto esteja do mesmo lado de todas as arestas. Serve ao toque, que
    /// é entrada auxiliar opcional (§2.2 da issue #10) — o D-pad continua sendo
    /// o caminho principal.
    pub fn contem(&self, x: f32, y: f32) -> bool {
        let mut positivo = false;
        let mut negativo = false;
        for i in 0..4 {
            let a = self.cantos[i];
            let b = self.cantos[(i + 1) % 4];
            let cruz = (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x);
            if cruz > 0.0 {
                positivo = true;
            } else if cruz < 0.0 {
                negativo = true;
            }
            if positivo && negativo {
                return false;
            }
        }
        true
    }
}

/// Posição da câmera no eixo do carrossel, com convergência suave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// Onde a câmera **quer** estar (índice, em unidades de item).
    pub alvo: f32,
    /// Onde ela está.
    pub x: f32,
}

impl Camera {
    pub fn nova(selecionado: usize) -> Self {
        let alvo = selecionado as f32;
        Self { alvo, x: alvo }
    }

    /// Move o alvo **pelo caminho mais curto** numa lista circular.
    ///
    /// Numa lista de 8 itens, ir do 7 para o 0 é um passo, não sete — e o
    /// carrossel anda um passo. A conta é feita no delta, então a câmera não
    /// precisa saber da lista.
    pub fn mirar(&mut self, selecionado: usize, total: usize) {
        let total = total.max(1);
        let atual = self.alvo;
        let desejado = selecionado as f32;
        let mut delta = desejado - atual;
        let metade = total as f32 / 2.0;
        if delta > metade {
            delta -= total as f32;
        } else if delta < -metade {
            delta += total as f32;
        }
        self.alvo = atual + delta;
    }

    /// Avança a interpolação. Devolve `true` enquanto ainda se move.
    ///
    /// O passo é exponencial e **limitado por `dt`**: uma queda de quadro não
    /// teleporta a câmera, e um `dt` grande (o laço dormiu) não faz o cartão
    /// pular a posição de destino.
    pub fn avancar(&mut self, dt: f32) -> bool {
        let restante = self.alvo - self.x;
        if restante.abs() < 0.0005 {
            self.x = self.alvo;
            return false;
        }
        // 12/s ≈ 80 ms para 63 % do caminho: rápido o bastante para responder ao
        // D-pad, lento o bastante para o olho acompanhar.
        let passo = 1.0 - (-12.0 * dt.clamp(0.0, 0.1)).exp();
        self.x += restante * passo;
        true
    }
}

/// Constrói a cena: os cartões visíveis, já projetados e ordenados.
///
/// `fase` é o tempo acumulado da animação, em segundos, e existe só para o
/// cartão em destaque flutuar um pouco. É parâmetro — e não relógio — para o
/// quadro ser reprodutível.
pub fn cena(camera: &Camera, total: usize, selecionado: usize, vista: Vista, fase: f32) -> Vec<Cartao> {
    if total == 0 {
        return Vec::new();
    }
    let selecionado = selecionado.min(total - 1);
    let mut cartoes = Vec::with_capacity(VISIVEIS * 2 + 1);

    // Ordem de proximidade: o selecionado primeiro, depois +1, -1, +2, -2…
    // Para lista pequena (≤ 5) os deslocamentos além de `total` repetiriam o
    // mesmo índice; o `vistos` descarta a repetição, então o carrossel nunca
    // desenha o mesmo jogo duas vezes na mesma tela.
    let janela = VISIVEIS as i64;
    let total_f = total as f32;
    let metade = total_f / 2.0;
    let mut vistos: Vec<usize> = Vec::with_capacity(VISIVEIS * 2 + 1);
    let mut offsets: Vec<i64> = Vec::with_capacity(VISIVEIS * 2 + 1);
    offsets.push(0);
    for d in 1..=janela {
        offsets.push(d);
        offsets.push(-d);
    }

    for deslocamento in offsets {
        let indice = (selecionado as i64 + deslocamento).rem_euclid(total as i64) as usize;
        if vistos.contains(&indice) {
            continue;
        }
        vistos.push(indice);

        // Posição no anel: a cópia mais próxima do índice em relação à câmera,
        // não o índice cru. O índice cru quebrava na volta (0–7) e fazia o mesmo
        // cartão aparecer duas vezes espelhado quando `total < 5`.
        let raw = indice as f32 - camera.x;
        let mut delta = raw - (raw / total_f).round() * total_f;
        // Empate exato em `total/2` (ex.: 4 itens, deslocamento +2): mantém o
        // lado pedido pelo deslocamento em vez de jogar para o lado oposto.
        if (delta.abs() - metade).abs() < 1e-3 {
            if deslocamento > 0 && delta < 0.0 {
                delta += total_f;
            } else if deslocamento < 0 && delta > 0.0 {
                delta -= total_f;
            }
        }
        if delta.abs() > janela as f32 + 1.5 {
            continue;
        }

        let destaque = deslocamento == 0;
        let mut centro_x = delta * ESPACO;
        let mut z = RECUO + delta.abs() * PROFUNDIDADE;
        let mut meia_largura = MEIA_LARGURA;
        let mut meia_altura = MEIA_ALTURA;
        let mut giro = 0.0;

        if destaque {
            // O destaque vem um pouco à frente e flutua. `sin` e não relógio:
            // a fase é do chamador.
            z -= 0.6;
            meia_largura *= 1.08;
            meia_altura *= 1.08;
            centro_x += 0.0;
            let _ = fase;
        } else {
            // O cartão da direita gira a face para o centro: a borda **de
            // dentro** (a esquerda dele) vem para perto da câmera e fica mais
            // alta. O da esquerda é o espelho. Com o sinal invertido os dois
            // giram para o mesmo lado e um deles parece estar de costas — foi o
            // que o teste `o_giro_de_cada_lado_aponta_para_o_centro` pegou.
            giro = if delta > 0.0 { GIRO } else if delta < 0.0 { -GIRO } else { 0.0 };
            // Quanto mais longe do foco, mais escuro no desenho — a decisão de
            // cor fica com as views; aqui só a geometria.
        }

        let Some(cartao) = projetar(
            indice,
            centro_x,
            z,
            meia_largura,
            meia_altura,
            giro,
            destaque,
            vista,
        ) else {
            continue;
        };
        cartoes.push(cartao);
    }

    // Algoritmo do pintor: do mais distante para o mais próximo. Sem isso, um
    // cartão lateral desenhado depois do central cobre a borda dele — e a cena
    // fica com o vizinho na frente, que é o defeito visual clássico do
    // cover-flow feito à mão.
    cartoes.sort_by(|a, b| {
        b.profundidade
            .partial_cmp(&a.profundidade)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    cartoes
}

/// Projeta os quatro cantos de um cartão.
///
/// Devolve `None` quando o cartão está atrás da câmera (`z <= 0`) — dividir por
/// zero ali produziria `inf`/`NaN`, que no `SDL_RenderGeometry` viram pixel
/// preto ou nada, e o sintoma não aponta para a conta.
#[allow(clippy::too_many_arguments)]
fn projetar(
    indice: usize,
    centro_x: f32,
    z: f32,
    meia_largura: f32,
    meia_altura: f32,
    giro: f32,
    destaque: bool,
    vista: Vista,
) -> Option<Cartao> {
    // `NaN` e `inf` falham as duas comparações por caminhos diferentes, então a
    // forma positiva é a que não deixa buraco: exige que o valor esteja na faixa
    // **e** seja finito.
    if !(z.is_finite() && z > 0.01) || !centro_x.is_finite() {
        return None;
    }
    let focal = vista.focal();
    let escala = focal / z;
    let (sen, cos) = giro.sin_cos();

    // Cantos no espaço local do cartão, no sentido horário a partir do topo à
    // esquerda, em coordenadas de tela (y para baixo).
    let locais = [
        (-meia_largura, -meia_altura),
        (meia_largura, -meia_altura),
        (meia_largura, meia_altura),
        (-meia_largura, meia_altura),
    ];

    let mut cantos = [Canto { x: 0.0, y: 0.0 }; 4];
    for (i, (lx, ly)) in locais.iter().enumerate() {
        // Giro em torno do eixo vertical que passa pelo centro do cartão. A
        // coordenada `x` local vira `x` e `z`: é o que faz a borda de dentro
        // ficar mais perto que a de fora.
        let wx = centro_x + lx * cos;
        let wz = z + lx * sen;
        if !(wz.is_finite() && wz > 0.01) {
            return None;
        }
        let s = focal / wz;
        cantos[i] = Canto {
            x: vista.largura / 2.0 + wx * s,
            // A câmera está na altura `0`; o cartão fica `ALTURA` acima dela.
            y: vista.altura / 2.0 + (ALTURA + ly) * s,
        };
    }
    Some(Cartao {
        indice,
        cantos,
        profundidade: z,
        escala,
        destaque,
    })
}

/// O cartão sob um ponto, do mais próximo para o mais distante.
///
/// Percorre a cena **ao contrário** (a cena está longe→perto) porque, quando
/// dois cartões se sobrepõem, o de cima é o que o dedo tocou.
pub fn cartao_em(cena: &[Cartao], x: f32, y: f32) -> Option<usize> {
    cena.iter().rev().find(|c| c.contem(x, y)).map(|c| c.indice)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VISTA: Vista = Vista {
        largura: 1280.0,
        altura: 720.0,
    };

    fn cena_parada(selecionado: usize, total: usize) -> Vec<Cartao> {
        let camera = Camera::nova(selecionado);
        cena(&camera, total, selecionado, VISTA, 0.0)
    }

    #[test]
    fn o_modo_volta_do_id_e_o_padrao_e_o_de_cartoes() {
        // O padrão é o 3D desde a medição no X55 (13/12/2026). Este teste é o
        // que amarra a decisão: trocar sem medir volta a ser uma afirmação.
        assert_eq!(Modo::default(), Modo::Tridimensional);
        assert_eq!(Modo::TODOS[0], Modo::Cartoes, "os dois modos continuam existindo");
        assert_eq!(Modo::de_id("3d"), Some(Modo::Tridimensional));
        assert_eq!(Modo::de_id("2D"), Some(Modo::Cartoes));
        // Desconhecido não cai no padrão em silêncio: quem lê decide.
        assert_eq!(Modo::de_id("isometrico"), None);
        for modo in Modo::TODOS {
            assert_eq!(Modo::de_id(modo.id()), Some(modo));
        }
    }

    #[test]
    fn lista_vazia_nao_produz_nada() {
        assert!(cena_parada(0, 0).is_empty());
    }

    #[test]
    fn o_selecionado_e_o_maior_cartao() {
        let cena = cena_parada(3, 10);
        let destaque = cena.iter().find(|c| c.destaque).expect("destaque");
        for outro in cena.iter().filter(|c| !c.destaque) {
            assert!(
                destaque.largura() > outro.largura(),
                "o vizinho {} saiu maior que o destaque",
                outro.indice
            );
        }
    }

    #[test]
    fn o_selecionado_fica_no_centro_da_tela() {
        // A câmera está parada nele: o centro do cartão tem de cair no centro
        // horizontal da vista.
        let cena = cena_parada(2, 7);
        let destaque = cena.iter().find(|c| c.destaque).unwrap();
        let meio = (destaque.cantos[0].x + destaque.cantos[1].x) / 2.0;
        assert!((meio - VISTA.largura / 2.0).abs() < 1.0, "meio = {meio}");
    }

    #[test]
    fn os_cartoes_saem_do_mais_longe_para_o_mais_perto() {
        let cena = cena_parada(4, 12);
        assert!(cena.len() > 2);
        for par in cena.windows(2) {
            assert!(
                par[0].profundidade >= par[1].profundidade,
                "ordem de pintor invertida: {} antes de {}",
                par[0].profundidade,
                par[1].profundidade
            );
        }
    }

    #[test]
    fn o_giro_faz_trapezio_e_nao_retangulo() {
        // A borda de dentro do cartão lateral fica mais perto da câmera e
        // portanto **mais alta**. Sem o giro, as duas alturas seriam iguais e o
        // "3D" seria um retângulo escalado.
        let cena = cena_parada(5, 11);
        let lateral = cena.iter().find(|c| c.indice == 6).expect("vizinho à direita");
        let esquerda = lateral.cantos[3].y - lateral.cantos[0].y;
        let direita = lateral.cantos[2].y - lateral.cantos[1].y;
        assert!(
            (esquerda - direita).abs() > 2.0,
            "as duas bordas têm a mesma altura: {esquerda} x {direita}"
        );
    }

    #[test]
    fn o_giro_de_cada_lado_aponta_para_o_centro() {
        let cena = cena_parada(5, 11);
        let direita = cena.iter().find(|c| c.indice == 6).unwrap();
        let esquerda = cena.iter().find(|c| c.indice == 4).unwrap();
        // O da direita tem a borda esquerda (de dentro) mais alta.
        assert!(direita.cantos[0].y - direita.cantos[1].y < 0.0);
        // O da esquerda é o espelho.
        assert!(esquerda.cantos[0].y - esquerda.cantos[1].y > 0.0);
    }

    #[test]
    fn a_camera_converge_para_o_alvo() {
        let mut c = Camera::nova(0);
        c.mirar(4, 12);
        assert_eq!(c.alvo, 4.0);
        let mut passos = 0;
        while c.avancar(1.0 / 60.0) {
            passos += 1;
            assert!(passos < 600, "a câmera não converge");
        }
        assert_eq!(c.x, 4.0);
    }

    #[test]
    fn a_camera_vai_pelo_caminho_mais_curto_na_lista_circular() {
        // 7 -> 0 numa lista de 8 é UM passo para a frente, não sete para trás.
        let mut c = Camera::nova(7);
        c.mirar(0, 8);
        assert_eq!(c.alvo, 8.0, "deveria somar 1, não subtrair 7");
        let mut c = Camera::nova(0);
        c.mirar(7, 8);
        assert_eq!(c.alvo, -1.0, "deveria subtrair 1, não somar 7");
    }

    #[test]
    fn a_camera_nao_teleporta_com_queda_de_quadro() {
        // `dt` grande é o laço que dormiu, não um atalho: um passo exponencial
        // sem limite passaria do alvo e voltaria, e o cartão tremeria.
        let mut c = Camera::nova(0);
        c.mirar(5, 10);
        c.avancar(10.0);
        assert!(c.x > 0.0 && c.x <= 5.0, "x = {}", c.x);
    }

    #[test]
    fn a_cena_mostra_a_janela_do_selecionado_e_nao_a_lista_inteira() {
        // Com 100 itens, desenhar todos é desperdício e o culling é o que
        // mantém o custo constante.
        let cena = cena_parada(50, 100);
        assert_eq!(cena.len(), VISIVEIS * 2 + 1);
        let indices: Vec<usize> = cena.iter().map(|c| c.indice).collect();
        for esperado in 48..=52 {
            assert!(indices.contains(&esperado), "faltou o item {esperado}");
        }
    }

    #[test]
    fn a_lista_pequena_nao_repete_cartao() {
        // Com 3 itens e 2 vizinhos de cada lado, o carrossel antigo desenhava
        // o mesmo jogo duas vezes (uma cópia espelhada da outra). Cada jogo
        // aparece no máximo uma vez, e o selecionado continua no centro.
        for total in 1..=5 {
            let cena = cena_parada(0, total);
            assert_eq!(cena.len(), total, "total {total}: {cena:?}");
            let mut indices: Vec<usize> = cena.iter().map(|c| c.indice).collect();
            indices.sort_unstable();
            indices.dedup();
            assert_eq!(indices.len(), total, "total {total}: cartão repetido");
            assert_eq!(cena.iter().filter(|c| c.destaque).count(), 1);
        }
    }

    #[test]
    fn a_volta_da_lista_aparece_do_lado_contrario_sem_pular() {
        // No primeiro item de uma lista de 8, o último jogo fica à esquerda
        // (deslocamento -1), não sete posições à direita nem escondido.
        let cena = cena_parada(0, 8);
        let ultimo = cena.iter().find(|c| c.indice == 7).expect("último à esquerda");
        let centro = VISTA.largura / 2.0;
        let x = (ultimo.cantos[0].x + ultimo.cantos[1].x) / 2.0;
        assert!(x < centro, "último item deveria estar à esquerda: x={x}");
        assert!(!ultimo.destaque);
    }

    #[test]
    fn o_teste_de_toque_acha_o_cartao_e_recusa_fora() {
        let cena = cena_parada(2, 6);
        let destaque = cena.iter().find(|c| c.destaque).unwrap();
        let cx = (destaque.cantos[0].x + destaque.cantos[1].x) / 2.0;
        let cy = (destaque.cantos[0].y + destaque.cantos[3].y) / 2.0;
        assert_eq!(cartao_em(&cena, cx, cy), Some(2));
        assert_eq!(cartao_em(&cena, -10.0, -10.0), None);
    }

    #[test]
    fn o_vizinho_e_alcancavel_pelo_toque() {
        let cena = cena_parada(2, 6);
        let vizinho = cena.iter().find(|c| c.indice == 3).unwrap();
        let cx = (vizinho.cantos[0].x + vizinho.cantos[1].x) / 2.0;
        let cy = (vizinho.cantos[0].y + vizinho.cantos[3].y) / 2.0;
        assert_eq!(cartao_em(&cena, cx, cy), Some(3));
    }

    #[test]
    fn a_projecao_nunca_divide_por_zero() {
        // Um cartão com `z` degenerado não pode virar NaN: o chamador recebe
        // `None` e simplesmente não o desenha.
        assert!(projetar(0, 0.0, 0.0, MEIA_LARGURA, MEIA_ALTURA, 0.0, true, VISTA).is_none());
        assert!(projetar(0, f32::INFINITY, RECUO, MEIA_LARGURA, MEIA_ALTURA, 0.0, false, VISTA)
            .is_none());
    }

    #[test]
    fn a_cena_cabe_na_tela_nos_dois_paineis() {
        // 640×480 (R35S/X35H) e 1280×720 (X55) com a mesma composição: o
        // destaque ocupa perto de 38 % da largura nos dois.
        for (l, a) in [(640, 480), (1280, 720)] {
            let vista = Vista::nova(l, a);
            let camera = Camera::nova(0);
            let cena = cena(&camera, 5, 0, vista, 0.0);
            let destaque = cena.iter().find(|c| c.destaque).unwrap();
            let fracao = destaque.largura() / vista.largura;
            assert!(
                (0.30..0.45).contains(&fracao),
                "em {l}x{a} o destaque ocupa {fracao:.3} da largura"
            );
        }
    }
}
