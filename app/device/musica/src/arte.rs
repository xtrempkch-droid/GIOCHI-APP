//! Arte gerada: a capa de cada faixa, em pixels RGBA.
//!
//! Não há PNG por faixa. A capa é pintada aqui a partir dos quatro números que
//! [`giochi_musica_core::capa`] derivou do nome — mesma cor para a mesma faixa,
//! sempre. Isso evita ler ID3/FLAC picture (um decodificador por formato) e
//! evita um asset por música no pacote.
//!
//! O desenho é **puro**: entra [`Capa`], sai `Vec<u8>` RGBA. Sem SDL, sem
//! arquivo, testável.
//!
//! ## E a capa que o arquivo **traz**?
//!
//! Se o MP3/FLAC tem imagem embutida, ela ganha da gerada — é a capa que o
//! artista publicou. Quem **acha** os bytes é o núcleo
//! ([`giochi_musica_core::capa_embutida`], sem dependência e com teste); quem
//! **decodifica** é este módulo, pelo `SDL2_image`, que já está na imagem e no
//! pacote. A divisão é a mesma do resto do app: o núcleo decide, o binário
//! desenha.
//!
//! O caminho é: ler os primeiros 256 KiB do arquivo → `extrair` → `decodificar`
//! → `reduzir` para [`LADO`]. A redução no CPU é de propósito: uma capa de
//! 1000×1000 é 4 MB de VRAM por textura, e o cache guarda **16**. Reduzida a
//! 96×96 ela ocupa 36 KB — o mesmo orçamento de antes, agora com a imagem certa.

use giochi_musica_core::capa::{rgb_de_matiz, rgb_hsl, Capa};

/// Lado da textura de capa, em pixels.
///
/// 96 px e não 256: a capa é desenhada com no máximo ~200 px na tela, e a
/// diferença visual acima de 96 px desaparece no painel de 640×480. Cada textura
/// ocupa 96×96×4 = 36 KB; 256 px ocuparia 256 KB — sete vezes mais memória de
/// vídeo por capa em cache.
pub const LADO: u32 = 96;

/// Pinta a capa e devolve RGBA com `LADO * LADO * 4` bytes.
pub fn pintar(capa: &Capa) -> Vec<u8> {
    let lado = LADO as i32;
    let mut px = vec![0u8; (lado * lado * 4) as usize];

    let base = rgb_de_matiz(capa.matiz);
    let detalhe = rgb_de_matiz(capa.matiz_detalhe);
    let claro = rgb_hsl(capa.matiz, 0.55, 0.62);

    // Mistura sobre o que já está pintado e mantém o alvo opaco. Escrever o
    // alfa da pincelada no pixel deixava a capa translúcida — o fundo do app
    // aparecia através dela, e o resultado parecia "desbotado", não sutil.
    let mut por = |x: i32, y: i32, cor: (u8, u8, u8), alfa: u8| {
        if x < 0 || y < 0 || x >= lado || y >= lado {
            return;
        }
        let i = ((y * lado + x) * 4) as usize;
        let a = u32::from(alfa);
        let inv = 255 - a;
        px[i] = ((u32::from(cor.0) * a + u32::from(px[i]) * inv) / 255) as u8;
        px[i + 1] = ((u32::from(cor.1) * a + u32::from(px[i + 1]) * inv) / 255) as u8;
        px[i + 2] = ((u32::from(cor.2) * a + u32::from(px[i + 2]) * inv) / 255) as u8;
        px[i + 3] = 255;
    };

    for y in 0..lado {
        for x in 0..lado {
            por(x, y, base, 255);
        }
    }

    // Faixa diagonal clara: dá um ponto de referência à capa sem texto.
    let inicio = (capa.faixa as i32 % 80) + 4;
    for y in 0..lado {
        let deslocamento = (lado - y) / 3;
        for x in 0..lado {
            let d = (x - deslocamento).rem_euclid(lado);
            if (inicio * lado / 100) <= d && d < (inicio * lado / 100) + 6 {
                por(x, y, claro, 150);
            }
        }
    }

    // Listras verticais na cor de detalhe, do lado direito.
    let passo = lado / (capa.listras as i32 + 2);
    for n in 0..capa.listras as i32 {
        let x = lado - 8 - n * passo;
        for y in lado / 8..lado - lado / 8 {
            por(x, y, detalhe, 190);
            por(x + 1, y, detalhe, 110);
        }
    }

    // Círculo central (o "disco"), contornado.
    let (cx, cy, r) = (lado / 2, lado / 2, lado / 4);
    for y in 0..lado {
        for x in 0..lado {
            let d2 = (x - cx) * (x - cx) + (y - cy) * (y - cy);
            let r2 = r * r;
            if (d2 - r2).abs() < r * 2 {
                por(x, y, detalhe, 220);
            } else if d2 < r2 / 9 {
                por(x, y, claro, 230);
            }
        }
    }

    // Moldura: separa a capa do fundo, mesmo quando a matiz é próxima.
    for x in 0..lado {
        por(x, 0, claro, 255);
        por(x, lado - 1, claro, 255);
    }
    for y in 0..lado {
        por(0, y, claro, 255);
        por(lado - 1, y, claro, 255);
    }

    px
}

/// Altura de uma barra do equalizador, em pixels.
///
/// Animado por **contagem de quadros**, nunca pelo relógio: o desenho é
/// determinístico, então um quadro capturado duas vezes sai idêntico — é o que
/// permite comparar aparelho e PC (`--dump-frame`). O mesmo vale para o Star
/// Dust, e pela mesma razão.
///
/// `quadro / 4` faz a barra mudar ~15 vezes por segundo a 60 Hz: rápido o
/// bastante para parecer som, devagar o bastante para não piscar.
pub fn altura_do_vu(quadro: u64, barra: usize, semente: u64, maximo: i32) -> i32 {
    if maximo <= 0 {
        return 0;
    }
    let mut h = semente
        .wrapping_add((quadro / 4).wrapping_mul(0x9e37_79b9_7f4a_7c15))
        .wrapping_add((barra as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9));
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 29;
    (h % (maximo as u64 + 1)) as i32
}

// ── capa embutida no arquivo ─────────────────────────────────

/// Quando a capa embutida é procurada, quantos bytes do arquivo são lidos.
///
/// 256 KiB cobre a prática: ID3v2 com capa de 500×500 JPEG (~80 KB) fica muito
/// abaixo disso, e o FLAC escreve `PICTURE` nos primeiros blocos de metadado.
/// Ler o arquivo inteiro para achar uma imagem de 40 KB é o tipo de custo que
/// trava a abertura num cartão SD — e a lista pode ter centenas de faixas.
pub const CABECALHO_CAPA: usize = 256 * 1024;

/// Converte um buffer `ABGR8888` em RGBA compacto, respeitando o *pitch*.
///
/// `ABGR8888` é o nome **do mais significativo para o menos**, então em memória
/// (little-endian) os bytes saem `R,G,B,A` — é exatamente o que a textura quer.
/// Trocar por amostragem "de 3 em 3" ou ignorar o `pitch` (que tem bytes de
/// sobra no fim da linha, por alinhamento) **enviesa a imagem**: a capa sai
/// deslocada na diagonal, que parece erro de compressão e não é.
///
/// Função **pura** e testada, porque é a única parte desta decodificação que dá
/// para provar sem GPU.
fn para_rgba(px: &[u8], largura: u32, altura: u32, pitch: usize) -> Option<Vec<u8>> {
    let (w, h) = (largura as usize, altura as usize);
    let mut saida = vec![0u8; w * h * 4];
    for y in 0..h {
        let linha = px.get(y * pitch..y * pitch + w * 4)?;
        saida[y * w * 4..(y + 1) * w * 4].copy_from_slice(linha);
    }
    Some(saida)
}

/// Decodifica JPEG/PNG para RGBA, no tamanho original.
///
/// `None` quando o `SDL_image` não abre os bytes — arquivo corrompido, formato
/// não suportado ou biblioteca ausente. **Não é erro fatal**: a tela cai na capa
/// gerada do nome, que é o comportamento de antes desta função existir.
pub fn decodificar(dados: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    use sdl2::image::{ImageRWops, InitFlag};
    use sdl2::rwops::RWops;

    // O nome do formato é do mais significativo para o menos; em memória a
    // ordem se inverte. Num alvo big-endian este arquivo estaria errado em
    // silêncio, com as cores trocadas — então ele não compila lá em vez de
    // mentir. Os dois alvos do projeto (aarch64 dos portáteis e x86-64 do PC)
    // são little-endian.
    #[cfg(target_endian = "big")]
    compile_error!("a decodificação da capa assume little-endian (ABGR8888 em memória = R,G,B,A)");

    // `IMG_Init` é global e idempotente; o contexto não pode ser largado, senão
    // o `Drop` chama `IMG_Quit` e a próxima capa falha. `mem::forget` é a forma
    // honesta de dizer "vive até o processo sair".
    static INICIADO: std::sync::Once = std::sync::Once::new();
    INICIADO.call_once(|| {
        if let Ok(ctx) = sdl2::image::init(InitFlag::PNG | InitFlag::JPG) {
            std::mem::forget(ctx);
        }
    });

    let rw = RWops::from_bytes(dados).ok()?;
    let superficie = rw.load().ok()?;
    let (largura, altura) = superficie.size();
    if largura == 0 || altura == 0 {
        return None;
    }

    // Converter **no SDL** em vez de interpretar o formato que veio: o
    // `SDL2_image` devolve o formato que o decodificador preferir (RGB24 para
    // JPEG, RGBA/RGB para PNG, às vezes paleta), e enumerar esses casos à mão é
    // a receita para uma capa com as cores trocadas em um deles.
    let bruto = unsafe {
        sdl2_sys::SDL_ConvertSurfaceFormat(
            superficie.raw(),
            sdl2_sys::SDL_PixelFormatEnum::SDL_PIXELFORMAT_ABGR8888 as u32,
            0,
        )
    };
    if bruto.is_null() {
        return None;
    }
    // A superfície convertida é nossa: `from_ll` toma a posse e o `Drop` a libera.
    let convertida = unsafe { sdl2::surface::Surface::from_ll(bruto) };
    let pitch = convertida.pitch() as usize;
    let rgba = convertida.with_lock(|px| para_rgba(px, largura, altura, pitch))?;
    Some((largura, altura, rgba))
}

/// Reduz por média de blocos (`box filter`) para um quadrado de `alvo` px.
///
/// Média e não "pegar um pixel a cada N": amostragem pontual perde detalhe fino
/// e produz serrilhado visível justo na capa, que é uma imagem parada olhada de
/// perto. Custa uma passada, e roda **uma vez por faixa** (o resultado fica no
/// cache de textura).
pub fn reduzir(rgba: &[u8], largura: u32, altura: u32, alvo: u32) -> Vec<u8> {
    let (w, h, a) = (largura as usize, altura as usize, alvo as usize);
    let mut saida = vec![0u8; a * a * 4];
    for y in 0..a {
        for x in 0..a {
            let (x0, x1) = (x * w / a, ((x + 1) * w / a).max(x * w / a + 1).min(w));
            let (y0, y1) = (y * h / a, ((y + 1) * h / a).max(y * h / a + 1).min(h));
            let mut soma = [0u32; 4];
            let mut n = 0u32;
            for sy in y0..y1 {
                for sx in x0..x1 {
                    let i = (sy * w + sx) * 4;
                    for (c, s) in soma.iter_mut().enumerate() {
                        *s += u32::from(rgba.get(i + c).copied().unwrap_or(0));
                    }
                    n += 1;
                }
            }
            let n = n.max(1);
            let o = (y * a + x) * 4;
            for (c, s) in soma.iter().enumerate() {
                saida[o + c] = (s / n) as u8;
            }
        }
    }
    saida
}

/// A capa embutida de um arquivo, já reduzida a [`LADO`], ou `None`.
///
/// Lê só [`CABECALHO_CAPA`] bytes. A faixa pode não ter capa — a maioria não
/// tem — e devolver `None` é a resposta certa, não um erro.
pub fn capa_do_arquivo(caminho: &str) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut arquivo = std::fs::File::open(caminho).ok()?;
    let mut cabecalho = vec![0u8; CABECALHO_CAPA];
    let lidos = arquivo.read(&mut cabecalho).ok()?;
    cabecalho.truncate(lidos);
    let embutida = giochi_musica_core::capa_embutida::extrair(&cabecalho)?;
    let (w, h, rgba) = decodificar(&embutida.dados)?;
    Some(reduzir(&rgba, w, h, LADO))
}

#[cfg(test)]
mod tests {
    use super::*;
    use giochi_musica_core::capa::capa_de;

    #[test]
    fn capa_tem_o_tamanho_rgba_esperado() {
        let px = pintar(&capa_de("Faixa 1.mp3"));
        assert_eq!(px.len(), (LADO * LADO * 4) as usize);
    }

    #[test]
    fn capa_e_opaca_em_todo_pixel() {
        // Pixel com alfa 0 vira buraco no desenho, e o fundo do app apareceria
        // dentro da capa.
        let px = pintar(&capa_de("Música.ogg"));
        for (i, valor) in px.iter().enumerate() {
            if i % 4 == 3 {
                assert_eq!(*valor, 255, "alfa do pixel {}", i / 4);
            }
        }
    }

    #[test]
    fn capas_de_faixas_diferentes_nao_sao_iguais() {
        let a = pintar(&capa_de("Faixa 1.mp3"));
        let b = pintar(&capa_de("Faixa 2.mp3"));
        assert_ne!(a, b);
    }

    #[test]
    fn a_mesma_faixa_desenha_a_mesma_capa() {
        assert_eq!(pintar(&capa_de("Faixa 1.mp3")), pintar(&capa_de("Faixa 1.mp3")));
    }

    #[test]
    fn equalizador_e_deterministico_e_limitado() {
        let a: Vec<i32> = (0..4).map(|b| altura_do_vu(120, b, 42, 8)).collect();
        let b: Vec<i32> = (0..4).map(|b| altura_do_vu(120, b, 42, 8)).collect();
        assert_eq!(a, b, "duas chamadas com a mesma entrada divergem");
        for q in 0..200u64 {
            for barra in 0..4 {
                let h = altura_do_vu(q, barra, 7, 8);
                assert!((0..=8).contains(&h), "altura {h} fora da faixa");
            }
        }
        assert_eq!(altura_do_vu(0, 0, 1, 0), 0);
    }

    #[test]
    fn equalizador_muda_com_o_tempo() {
        // Um equalizador parado não comunica som nenhum; se todas as alturas de
        // todos os quadros fossem iguais, este teste reprovaria.
        let mut alturas = std::collections::HashSet::new();
        for q in 0..40u64 {
            alturas.insert(altura_do_vu(q, 0, 3, 8));
        }
        assert!(alturas.len() > 2, "o equalizador praticamente não se move");
    }

    #[test]
    fn para_rgba_respeita_o_pitch_da_linha() {
        // Duas linhas de 2 px RGBA, com 4 bytes de sobra no fim de cada uma —
        // que é o que o SDL faz por alinhamento. Ignorar o `pitch` desloca a
        // segunda linha e a capa sai enviesada.
        let pitch = 2 * 4 + 4;
        let mut px = vec![0u8; pitch * 2];
        px[0..4].copy_from_slice(&[1, 2, 3, 255]);
        px[4..8].copy_from_slice(&[4, 5, 6, 255]);
        px[pitch..pitch + 4].copy_from_slice(&[7, 8, 9, 255]);
        px[pitch + 4..pitch + 8].copy_from_slice(&[10, 11, 12, 255]);
        let r = para_rgba(&px, 2, 2, pitch).expect("conversão");
        assert_eq!(r, vec![1, 2, 3, 255, 4, 5, 6, 255, 7, 8, 9, 255, 10, 11, 12, 255]);
    }

    #[test]
    fn para_rgba_recusa_buffer_menor_que_a_imagem() {
        // Buffer truncado é o caso do arquivo corrompido: `None`, nunca leitura
        // fora do limite.
        assert!(para_rgba(&[0u8; 8], 4, 4, 16).is_none());
    }

    #[test]
    fn reduzir_media_os_blocos_e_preserva_a_cor_media() {
        // 4×4 em quatro cores; cada quadrante de 2×2 vira um pixel de saída.
        let mut px = Vec::new();
        for y in 0..4 {
            for x in 0..4 {
                let cor = match (x < 2, y < 2) {
                    (true, true) => [255, 0, 0, 255],
                    (false, true) => [0, 255, 0, 255],
                    (true, false) => [0, 0, 255, 255],
                    (false, false) => [255, 255, 255, 255],
                };
                px.extend_from_slice(&cor);
            }
        }
        let r = reduzir(&px, 4, 4, 2);
        assert_eq!(r.len(), 2 * 2 * 4);
        assert_eq!(&r[0..4], &[255, 0, 0, 255]); // canto superior esquerdo
        assert_eq!(&r[4..8], &[0, 255, 0, 255]);
        assert_eq!(&r[8..12], &[0, 0, 255, 255]);
        assert_eq!(&r[12..16], &[255, 255, 255, 255]);
    }

    #[test]
    fn reduzir_de_um_pixel_so_replica() {
        let r = reduzir(&[10, 20, 30, 255], 1, 1, 3);
        assert_eq!(r.len(), 3 * 3 * 4);
        for p in r.chunks(4) {
            assert_eq!(p, [10, 20, 30, 255]);
        }
    }

    #[test]
    fn arquivo_sem_capa_nao_e_erro() {
        // A maioria dos arquivos do usuário não tem capa embutida: `None` é a
        // resposta certa, e a tela usa a gerada do nome.
        assert!(capa_do_arquivo("/caminho/que/nao/existe.mp3").is_none());
    }

    #[test]
    fn moldura_aparece_em_todas_as_bordas() {
        let px = pintar(&capa_de("x.wav"));
        let lado = LADO as usize;
        let pixel = |x: usize, y: usize| {
            let i = (y * lado + x) * 4;
            (px[i], px[i + 1], px[i + 2])
        };
        // A moldura é a mesma nos quatro cantos: é ela que separa a capa do fundo.
        let canto = pixel(0, 0);
        assert_eq!(pixel(lado - 1, 0), canto);
        assert_eq!(pixel(0, lado - 1), canto);
        assert_eq!(pixel(lado - 1, lado - 1), canto);
    }
}
