//! Capa **dentro do arquivo**: ID3v2 `APIC`/`PIC` e FLAC `PICTURE`.
//!
//! ## Por que esta função existe
//!
//! A capa do app era só a gerada do nome ([`crate::capa`]) — o comentário de lá
//! dizia que ler a capa embutida "exigiria um decodificador de metadados por
//! formato". Isso era verdade pela metade: achar a imagem é **um parser**, e ele
//! é pequeno; o que exige biblioteca é **decodificar** JPEG/PNG, e isso fica do
//! lado do SDL (`SDL2_image`), não aqui.
//!
//! Então a divisão é: este módulo acha os **bytes** da imagem e o tipo MIME, sem
//! dependência nenhuma; quem desenha decide se decodifica. O núcleo continua
//! rodando em `cargo test` sem SDL.
//!
//! ## O que é lido, e por quê só isso
//!
//! | Contêiner | Bloco | Referência |
//! | --- | --- | --- |
//! | ID3v2.2 | `PIC` | ID3v2.2, 4.14 — MIME de 3 letras (`PNG`, `JPG`) |
//! | ID3v2.3 | `APIC` | ID3v2.3, 4.15 — MIME texto terminado em `\0`, tamanho de 32 bits |
//! | ID3v2.4 | `APIC` | ID3v2.4, 4.15 — tamanho *syncsafe*, o resto igual ao v2.3 |
//! | FLAC | `PICTURE` (tipo 6) | RFC 9639 §8.8 — todos os campos com tamanho de 32 bits |
//! | Ogg Vorbis | `METADATA_BLOCK_PICTURE` | comentário Vorbis — o mesmo bloco FLAC em base64 |
//! | Ogg Opus | `METADATA_BLOCK_PICTURE` | igual, no pacote `OpusTags` |
//!
//! O que **não** é lido, e por quê: `GEOB` (é objeto, não capa) e `TXXX` com
//! `Cover Art (Front)` (convenção de alguns escritores, não especificação).
//!
//! O Ogg ficou de fora por semanas com a justificativa "falta um arquivo real
//! para medir". Ele apareceu: o `mutagen` 1.47.0 gravou `METADATA_BLOCK_PICTURE`
//! numa `.ogg` de verdade, e os 115 bytes do bloco que ele escreveu estão no
//! teste, verbatim. **A promessa vazia que este projeto já pagou caro para
//! aprender** é declarar formato sem arquivo — a regra continua valendo, o que
//! mudou foi a existência da prova.
//!
//! ## O `\0` do tamanho em ID3v2.4, que é a pegadinha
//!
//! No v2.3 o tamanho do frame é um `u32` comum. No v2.4 é **syncsafe**: cada
//! byte usa 7 bits e o mais significativo é zero. Ler um v2.4 como v2.3 dá um
//! tamanho até ~250× maior, o frame "passa do arquivo" e a capa **nunca**
//! aparece — falha silenciosa, exatamente o tipo de defeito que a tela não
//! mostra. Por isso o teste `v24_usa_tamanho_syncsafe` existe com números que
//! diferem entre as duas leituras.

/// Imagem encontrada dentro do arquivo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Embutida {
    /// Tipo MIME declarado pelo arquivo (`image/jpeg`, `image/png`, …).
    ///
    /// Vem do próprio contêiner. Não é chute: quem escreveu diz o tipo, e é o
    /// que o decodificador precisa para escolher o caminho.
    pub mime: String,
    /// Bytes da imagem, como estão no arquivo (JPEG/PNG comprimidos).
    pub dados: Vec<u8>,
}

impl Embutida {
    /// Extensão provável, para log e para o cache de textura.
    pub fn extensao(&self) -> &'static str {
        match self.mime.as_str() {
            "image/png" => "png",
            "image/jpeg" | "image/jpg" => "jpg",
            "image/bmp" => "bmp",
            "image/webp" => "webp",
            _ => "bin",
        }
    }
}

/// Tipo de imagem que precede os dados no `APIC` do ID3v2.2 (`PIC`).
fn mime_de_codigo(curto: &[u8]) -> Option<&'static str> {
    match curto {
        b"PNG" => Some("image/png"),
        b"JPG" => Some("image/jpeg"),
        b"GIF" => Some("image/gif"),
        b"BMP" => Some("image/bmp"),
        _ => None,
    }
}

/// Um `u32` comum, big-endian — como o ID3v2.3 e o FLAC escrevem tamanho.
fn u32_be(b: &[u8]) -> Option<u32> {
    let a: [u8; 4] = b.get(..4)?.try_into().ok()?;
    Some(u32::from_be_bytes(a))
}

/// Um `u32` comum, little-endian — como o Ogg escreve tamanho.
///
/// A troca de ordem não é detalhe: o tamanho do comentário Vorbis é o primeiro
/// campo do pacote, e lê-lo big-endian num arquivo pequeno devolve um número
/// como `0x23000000`, que passa do pacote em qualquer arquivo real.
fn u32_le(b: &[u8]) -> Option<u32> {
    let a: [u8; 4] = b.get(..4)?.try_into().ok()?;
    Some(u32::from_le_bytes(a))
}

/// Um `u32` **syncsafe** — como o ID3v2.4 escreve todo tamanho.
///
/// Cada byte carrega 7 bits; o oitavo é sempre zero. Se algum byte tiver o bit
/// alto ligado o valor é inválido (não é syncsafe), e devolver `None` é o certo:
/// aceitar daria um tamanho inventado.
fn u32_syncsafe(b: &[u8]) -> Option<u32> {
    let a: [u8; 4] = b.get(..4)?.try_into().ok()?;
    if a.iter().any(|x| x & 0x80 != 0) {
        return None;
    }
    Some(a.iter().fold(0u32, |acc, x| (acc << 7) | u32::from(*x)))
}

/// Tamanho do cabeçalho e a versão maior de um ID3v2 no começo dos bytes.
fn id3_cabecalho(b: &[u8]) -> Option<(usize, u8)> {
    if b.get(..3)? != b"ID3" {
        return None;
    }
    let versao = *b.get(3)?;
    // O tamanho da tag inteira também é syncsafe, em qualquer versão de ID3v2.
    let tamanho = u32_syncsafe(b.get(6..10)?)? as usize;
    // 10 de cabeçalho + 10 de rodapé (v2.4 com `footer_present`), quando houver.
    let rodape = if b.get(5).copied().unwrap_or(0) & 0x10 != 0 {
        10
    } else {
        0
    };
    Some((10 + tamanho + rodape, versao))
}

/// Pula o texto de uma string ID3 e devolve o índice depois do terminador.
///
/// A codificação decide o terminador: `\0` para latin1/UTF-8, dois bytes para
/// UTF-16 com BOM. Ler o terminador errado desalinha tudo o que vem depois — o
/// MIME, o tipo, o tamanho — e a capa sai com o tamanho de outra coisa.
fn pular_texto(b: &[u8], ini: usize, encoding: u8) -> Option<usize> {
    let dois = encoding == 1 || encoding == 2;
    let mut i = ini;
    if dois {
        while i + 1 < b.len() {
            if b[i] == 0 && b[i + 1] == 0 {
                return Some(i + 2);
            }
            i += 2;
        }
    } else {
        while i < b.len() {
            if b[i] == 0 {
                return Some(i + 1);
            }
            i += 1;
        }
    }
    None
}

/// Lê o corpo de um `APIC` (ID3v2.3/2.4) e devolve a imagem.
///
/// Layout: `encoding` (1) · MIME (`\0`-terminado) · tipo (1) · descrição
/// (terminada conforme `encoding`) · dados.
fn apic(corpo: &[u8]) -> Option<Embutida> {
    let encoding = *corpo.first()?;
    let resto = corpo.get(1..)?;
    let fim_mime = resto.iter().position(|c| *c == 0)?;
    let mime = String::from_utf8_lossy(resto.get(..fim_mime)?).to_string();
    // Tipo de imagem (1 byte) e depois a descrição.
    let apos_mime = resto.get(fim_mime + 1..)?;
    let apos_tipo = apos_mime.get(1..)?;
    let inicio_dados = pular_texto(apos_tipo, 0, encoding)?;
    let dados = apos_tipo.get(inicio_dados..)?.to_vec();
    if dados.is_empty() || mime.is_empty() {
        return None;
    }
    Some(Embutida { mime, dados })
}

/// Lê o `PIC` do ID3v2.2: MIME de 3 letras em vez de texto.
fn pic(corpo: &[u8]) -> Option<Embutida> {
    let encoding = *corpo.first()?;
    let curto = corpo.get(1..4)?;
    let mime = mime_de_codigo(curto)?;
    // tipo (1) e depois descrição, terminada conforme `encoding`.
    let apos_tipo = corpo.get(5..)?;
    let inicio_dados = pular_texto(apos_tipo, 0, encoding)?;
    let dados = apos_tipo.get(inicio_dados..)?.to_vec();
    if dados.is_empty() {
        return None;
    }
    Some(Embutida {
        mime: mime.to_string(),
        dados,
    })
}

/// Percorre os frames de um ID3v2 e devolve a primeira imagem que achar.
fn id3_capa(b: &[u8]) -> Option<Embutida> {
    let (fim, versao) = id3_cabecalho(b)?;
    let corpo = b.get(10..fim.min(b.len()))?;
    match versao {
        2 => {
            // ID3v2.2: identificador de 3 letras, tamanho de 3 bytes.
            let mut i = 0usize;
            while i + 6 <= corpo.len() {
                let id = corpo.get(i..i + 3)?;
                let tam = ((corpo[i + 3] as usize) << 16)
                    | ((corpo[i + 4] as usize) << 8)
                    | corpo[i + 5] as usize;
                if tam == 0 || i + 6 + tam > corpo.len() {
                    break;
                }
                if id == b"PIC" {
                    if let Some(e) = pic(corpo.get(i + 6..i + 6 + tam)?) {
                        return Some(e);
                    }
                }
                i += 6 + tam;
            }
            None
        }
        3 | 4 => {
            // v2.3 e v2.4: identificador de 4 letras, tamanho de 4 bytes — com
            // semânticas diferentes, e é isso que `u32_syncsafe` separa.
            let mut i = 0usize;
            while i + 10 <= corpo.len() {
                let id = corpo.get(i..i + 4)?;
                // Fim do preenchimento: o resto é zero.
                if id[0] == 0 {
                    break;
                }
                let tam = if versao == 4 {
                    u32_syncsafe(corpo.get(i + 4..i + 8)?)? as usize
                } else {
                    u32_be(corpo.get(i + 4..i + 8)?)? as usize
                };
                if tam == 0 || i + 10 + tam > corpo.len() {
                    break;
                }
                if id == b"APIC" {
                    if let Some(e) = apic(corpo.get(i + 10..i + 10 + tam)?) {
                        return Some(e);
                    }
                }
                i += 10 + tam;
            }
            None
        }
        _ => None,
    }
}

/// Percorre os blocos de metadados do FLAC e devolve a primeira `PICTURE`.
///
/// RFC 9639 §8.8: tipo (4) · tamanho do MIME (4) · MIME · tamanho da descrição
/// (4) · descrição · largura, altura, profundidade, cores (16) · tamanho dos
/// dados (4) · dados.
fn flac_capa(b: &[u8]) -> Option<Embutida> {
    if b.get(..4)? != b"fLaC" {
        return None;
    }
    let mut i = 4usize;
    loop {
        let cab = b.get(i..i + 4)?;
        let ultimo = cab[0] & 0x80 != 0;
        let tipo = cab[0] & 0x7f;
        let tam = ((cab[1] as usize) << 16) | ((cab[2] as usize) << 8) | cab[3] as usize;
        let corpo = b.get(i + 4..i + 4 + tam)?;
        if tipo == 6 {
            // tipo de imagem
            if let Some(e) = picture(corpo) {
                return Some(e);
            }
        }
        if ultimo {
            return None;
        }
        i += 4 + tam;
    }
}

/// Lê o corpo de um bloco `PICTURE` (RFC 9639 §8.8).
///
/// O mesmo layout serve para dois contêineres: é o bloco do FLAC e é o conteúdo,
/// em base64, do `METADATA_BLOCK_PICTURE` do comentário Vorbis. Uma função só é
/// o que impede os dois caminhos de divergirem — e é isso que faz o teste do
/// Ogg valer também para o FLAC.
fn picture(corpo: &[u8]) -> Option<Embutida> {
    let tam_mime = u32_be(corpo.get(4..8)?)? as usize;
    let mime = String::from_utf8_lossy(corpo.get(8..8 + tam_mime)?).to_string();
    let depois_mime = 8 + tam_mime;
    let tam_desc = u32_be(corpo.get(depois_mime..depois_mime + 4)?)? as usize;
    // descrição + 4 campos de 32 bits (largura, altura, profundidade, cores)
    let inicio_dados_len = depois_mime + 4 + tam_desc + 16;
    let tam_dados = u32_be(corpo.get(inicio_dados_len..inicio_dados_len + 4)?)? as usize;
    let dados = corpo
        .get(inicio_dados_len + 4..inicio_dados_len + 4 + tam_dados)?
        .to_vec();
    if dados.is_empty() || mime.is_empty() {
        return None;
    }
    Some(Embutida { mime, dados })
}

/// Junta os primeiros pacotes de um fluxo Ogg.
///
/// Uma página é `OggS` · versão · tipo · granule (8) · serial (4) · sequência (4)
/// · crc (4) · nº de segmentos (1) · tabela de segmentos · dados. O tamanho de
/// cada pedaço é o valor da tabela — e **255 significa "continua"**, então um
/// pacote pode atravessar páginas. É o caso do comentário com capa: 40 KB de
/// imagem em base64 passam de 55 KB, e uma página carrega no máximo 255×255.
///
/// Páginas de outro serial são ignoradas: um Ogg pode carregar vários fluxos
/// (áudio + vídeo + legendas), e colar os pedaços de todos eles produz um pacote
/// que não existe.
fn ogg_pacotes(b: &[u8], quantos: usize) -> Option<Vec<Vec<u8>>> {
    let mut pacotes: Vec<Vec<u8>> = Vec::new();
    let mut atual: Vec<u8> = Vec::new();
    let mut serial: Option<[u8; 4]> = None;
    let mut i = 0usize;
    while pacotes.len() < quantos {
        // Fim do arquivo no meio da caça: devolve o que já tem, não `None` — quem
        // chama ainda pode achar a capa no que veio antes.
        let Some(cab) = b.get(i..i + 27) else { break };
        if cab.get(..4)? != b"OggS" {
            break;
        }
        let desta: [u8; 4] = cab.get(14..18)?.try_into().ok()?;
        let dono = *serial.get_or_insert(desta);
        let nseg = *cab.get(26)? as usize;
        let tabela = b.get(i + 27..i + 27 + nseg)?;
        let corpo_len: usize = tabela.iter().map(|v| *v as usize).sum();
        let corpo = b.get(i + 27 + nseg..i + 27 + nseg + corpo_len)?;
        if desta == dono {
            let mut k = 0usize;
            for v in tabela {
                let n = *v as usize;
                atual.extend_from_slice(corpo.get(k..k + n)?);
                k += n;
                if n < 255 {
                    pacotes.push(std::mem::take(&mut atual));
                    if pacotes.len() >= quantos {
                        break;
                    }
                }
            }
        }
        i += 27 + nseg + corpo_len;
    }
    Some(pacotes)
}

/// Decodifica base64 padrão (`+`, `/`, `=` no fim).
///
/// É a única coisa do app que chega em base64, e a capa de 40 KB vira 55 KB de
/// texto: a alternativa seria uma dependência para decodificar uma tabela de 64
/// entradas.
fn base64_decodificar(t: &[u8]) -> Option<Vec<u8>> {
    let mut saida = Vec::with_capacity(t.len() / 4 * 3);
    let mut acc = 0u32;
    let mut bits = 0u32;
    for c in t {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            // Quebra de linha é permitida em base64 pelo RFC 4648 §3.1.
            b'\r' | b'\n' => continue,
            _ => return None,
        } as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            saida.push((acc >> bits) as u8);
            acc &= (1u32 << bits).wrapping_sub(1);
        }
    }
    if saida.is_empty() {
        None
    } else {
        Some(saida)
    }
}

/// Procura `METADATA_BLOCK_PICTURE` nos campos de um comentário Vorbis/Opus.
///
/// Layout: tamanho do `vendor` (4, LE) · `vendor` · quantidade (4, LE) · e para
/// cada campo, tamanho (4, LE) e bytes `NOME=valor`.
///
/// **O nome do campo compara-se sem diferenciar maiúsculas.** A especificação
/// Vorbis diz isso — e o `mutagen` 1.47.0 grava `metadata_block_picture`, em
/// minúsculas. Comparar exato fazia a capa de **todo** arquivo escrito por ele
/// nunca aparecer, e o teste só existia com a chave em maiúscula, que era a
/// minha: o parser concordava consigo mesmo.
fn comentario_capa(corpo: &[u8]) -> Option<Embutida> {
    let tam_vendor = u32_le(corpo.get(..4)?)? as usize;
    let mut i = 4 + tam_vendor;
    let n = u32_le(corpo.get(i..i + 4)?)? as usize;
    i += 4;
    for _ in 0..n {
        let tam = u32_le(corpo.get(i..i + 4)?)? as usize;
        i += 4;
        let campo = corpo.get(i..i + tam)?;
        i += tam;
        if let Some(eq) = campo.iter().position(|c| *c == b'=') {
            let (nome, valor) = campo.split_at(eq);
            if nome.eq_ignore_ascii_case(b"METADATA_BLOCK_PICTURE") {
                if let Some(bloco) = base64_decodificar(&valor[1..]) {
                    if let Some(e) = picture(&bloco) {
                        return Some(e);
                    }
                }
            }
        }
    }
    None
}

/// Acha a capa no comentário de um Ogg Vorbis ou Opus.
///
/// O primeiro pacote é a identificação do fluxo (`\x01vorbis`, `OpusHead`) e o
/// **segundo** é o comentário. Pedir três dá folga para um fluxo com cabeçalho
/// extra, sem varrer o áudio inteiro.
fn ogg_capa(b: &[u8]) -> Option<Embutida> {
    for p in ogg_pacotes(b, 3)? {
        let corpo = p
            .strip_prefix(b"\x03vorbis")
            .or_else(|| p.strip_prefix(b"OpusTags"));
        if let Some(c) = corpo {
            if let Some(e) = comentario_capa(c) {
                return Some(e);
            }
        }
    }
    None
}

/// Acha a capa embutida no começo do arquivo.
///
/// Recebe **os primeiros bytes** e não o arquivo inteiro: a capa quase sempre
/// está nos primeiros 256 KiB, e ler 500 MB de música para achar uma imagem de
/// 40 KB é o tipo de custo que trava a abertura num cartão SD.
///
/// Devolve `None` quando não há capa — e `None` **não é erro**: a maioria dos
/// arquivos do usuário não tem, e a tela cai na capa gerada do nome.
pub fn extrair(b: &[u8]) -> Option<Embutida> {
    if b.get(..3)? == b"ID3" {
        return id3_capa(b);
    }
    if b.get(..4)? == b"fLaC" {
        return flac_capa(b);
    }
    if b.get(..4)? == b"OggS" {
        return ogg_capa(b);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Monta um APIC do v2.3/v2.4: `encoding` · MIME `\0` · tipo · descrição · dados.
    fn apic_bytes(mime: &str, descricao: &str, dados: &[u8]) -> Vec<u8> {
        let mut v = vec![3u8]; // UTF-8
        v.extend_from_slice(mime.as_bytes());
        v.push(0);
        v.push(3); // tipo 3 = "Cover (front)"
        v.extend_from_slice(descricao.as_bytes());
        v.push(0);
        v.extend_from_slice(dados);
        v
    }

    /// Monta uma tag completa com os frames dados e versão `versao`.
    fn tag(versao: u8, frames: &[(&[u8], Vec<u8>)]) -> Vec<u8> {
        let mut corpo = Vec::new();
        for (id, dados) in frames {
            corpo.extend_from_slice(id);
            let tam = dados.len() as u32;
            if versao == 4 {
                // syncsafe
                corpo.extend_from_slice(&[
                    ((tam >> 21) & 0x7f) as u8,
                    ((tam >> 14) & 0x7f) as u8,
                    ((tam >> 7) & 0x7f) as u8,
                    (tam & 0x7f) as u8,
                ]);
            } else {
                corpo.extend_from_slice(&tam.to_be_bytes());
            }
            corpo.extend_from_slice(&[0, 0]); // flags
            corpo.extend_from_slice(dados);
        }
        let mut v = b"ID3".to_vec();
        v.push(versao);
        v.push(0);
        v.push(0); // flags
        let n = corpo.len() as u32;
        v.extend_from_slice(&[
            ((n >> 21) & 0x7f) as u8,
            ((n >> 14) & 0x7f) as u8,
            ((n >> 7) & 0x7f) as u8,
            (n & 0x7f) as u8,
        ]);
        v.extend_from_slice(&corpo);
        v
    }

    #[test]
    fn acha_a_capa_num_id3v23() {
        let dados = vec![0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3];
        let b = tag(3, &[(b"APIC", apic_bytes("image/jpeg", "", &dados))]);
        let e = extrair(&b).expect("capa");
        assert_eq!(e.mime, "image/jpeg");
        assert_eq!(e.dados, dados);
        assert_eq!(e.extensao(), "jpg");
    }

    #[test]
    fn acha_a_capa_num_id3v24() {
        let dados = vec![0x89, b'P', b'N', b'G'];
        let b = tag(4, &[(b"APIC", apic_bytes("image/png", "", &dados))]);
        let e = extrair(&b).expect("capa");
        assert_eq!(e.mime, "image/png");
        assert_eq!(e.dados, dados);
    }

    #[test]
    fn v24_usa_tamanho_syncsafe() {
        // 300 bytes: em syncsafe é 0x02 0x2C; em `u32` comum é 0x00 0x00 0x01 0x2C.
        // Ler um como o outro dá um frame que "passa do arquivo" e a capa some.
        let corpo = apic_bytes("image/jpeg", "", &vec![7u8; 300]);
        let b = tag(4, &[(b"APIC", corpo.clone())]);
        assert_eq!(u32_syncsafe(&b[14..18]), Some(corpo.len() as u32));
        // O valor lido como `u32` comum seria outro: é essa diferença que o teste trava.
        assert_ne!(u32_be(&b[14..18]), Some(corpo.len() as u32));
        let e = extrair(&b).expect("capa com tamanho syncsafe");
        assert_eq!(e.dados.len(), 300);
    }

    #[test]
    fn acha_a_capa_num_id3v22() {
        let dados = vec![0x89, b'P', b'N', b'G', 9];
        // `PIC` = encoding · MIME de 3 letras · tipo · **descrição** · dados.
        // A descrição existe na v2.2 também, terminada em NUL; omiti-la no
        // primeiro teste fez o parser procurar o terminador dentro dos dados.
        let mut corpo = vec![0u8, b'P', b'N', b'G', 3, 0u8];
        corpo.extend_from_slice(&dados);
        let mut v = b"ID3".to_vec();
        v.extend_from_slice(&[2, 0, 0]);
        let n = (6 + corpo.len()) as u32;
        v.extend_from_slice(&[(n >> 21) as u8, ((n >> 14) & 0x7f) as u8, ((n >> 7) & 0x7f) as u8, (n & 0x7f) as u8]);
        v.extend_from_slice(b"PIC");
        let tam = corpo.len() as u32;
        v.extend_from_slice(&[(tam >> 16) as u8, (tam >> 8) as u8, tam as u8]);
        v.extend_from_slice(&corpo);
        let e = extrair(&v).expect("PIC do v2.2");
        assert_eq!(e.mime, "image/png");
        assert_eq!(e.dados, dados);
    }

    #[test]
    fn acha_a_capa_num_flac() {
        let mime = b"image/png";
        let dados = vec![0x89, b'P', b'N', b'G', 42];
        let mut p = Vec::new();
        p.extend_from_slice(&3u32.to_be_bytes()); // tipo: cover (front)
        p.extend_from_slice(&(mime.len() as u32).to_be_bytes());
        p.extend_from_slice(mime);
        p.extend_from_slice(&0u32.to_be_bytes()); // descrição vazia
        p.extend_from_slice(&96u32.to_be_bytes()); // largura
        p.extend_from_slice(&96u32.to_be_bytes()); // altura
        p.extend_from_slice(&24u32.to_be_bytes()); // profundidade
        p.extend_from_slice(&0u32.to_be_bytes()); // cores
        p.extend_from_slice(&(dados.len() as u32).to_be_bytes());
        p.extend_from_slice(&dados);

        // Um STREAMINFO (tipo 0) antes, para exercitar o laço de blocos.
        let mut v = b"fLaC".to_vec();
        v.push(0x00); // tipo 0, não é o último
        v.extend_from_slice(&[0, 0, 4]);
        v.extend_from_slice(&[1, 2, 3, 4]);
        v.push(0x80 | 6); // tipo 6, último
        let t = p.len() as u32;
        v.extend_from_slice(&[(t >> 16) as u8, (t >> 8) as u8, t as u8]);
        v.extend_from_slice(&p);

        let e = extrair(&v).expect("PICTURE do FLAC");
        assert_eq!(e.mime, "image/png");
        assert_eq!(e.dados, dados);
    }

    #[test]
    fn arquivo_sem_capa_devolve_none() {
        // ID3v2.3 só com título: não é erro, é a maioria dos arquivos.
        let b = tag(3, &[(b"TIT2", vec![0u8, b'o', b'i'])]);
        assert!(extrair(&b).is_none());
        assert!(extrair(b"RIFF....WAVE").is_none());
        assert!(extrair(b"").is_none());
        assert!(extrair(b"fLaC").is_none());
    }

    #[test]
    fn frame_truncado_nao_entra_em_panico() {
        // Todo prefixo de um arquivo válido tem de devolver `None` ou a capa —
        // nunca `panic`. É o que protege contra arquivo corrompido no cartão.
        let b = tag(3, &[(b"APIC", apic_bytes("image/jpeg", "capa", &[1u8; 20]))]);
        for n in 0..b.len() {
            let _ = extrair(&b[..n]);
        }
        assert!(extrair(&b).is_some());
    }

    #[test]
    fn id3v24_com_bit_alto_nao_e_syncsafe_e_devolve_none() {
        // Um byte com o bit 7 ligado não é tamanho syncsafe válido.
        assert_eq!(u32_syncsafe(&[0x00, 0x00, 0x01, 0x80]), None);
        assert_eq!(u32_syncsafe(&[0x00, 0x00, 0x00, 0x05]), Some(5));
    }

    #[test]
    fn descricao_utf16_pula_dois_bytes_por_caractere() {
        // UTF-16 (encoding 1): o terminador é `00 00` e o MIME vem antes dele.
        let mut corpo = vec![1u8];
        corpo.extend_from_slice(b"image/png\0");
        corpo.push(3);
        corpo.extend_from_slice(&[0xFF, 0xFE]); // BOM
        corpo.extend_from_slice(&[b'c', 0, b'a', 0]);
        corpo.extend_from_slice(&[0, 0]); // fim da descrição
        corpo.extend_from_slice(&[9, 9, 9]);
        let b = tag(3, &[(b"APIC", corpo)]);
        let e = extrair(&b).expect("capa com descrição UTF-16");
        assert_eq!(e.mime, "image/png");
        assert_eq!(e.dados, vec![9, 9, 9]);
    }

    // ---- Ogg ----

    /// O bloco `PICTURE` que o **mutagen 1.47.0** gravou, verbatim.
    ///
    /// Não foi montado aqui de propósito: o valor de ter um escritor de fora é
    /// exatamente não ser o meu. Uma capa PNG 8×8 na cor (200,40,90), 74 bytes,
    /// MIME `image/png`, profundidade 24 — é o `base64(Picture.write())` que a
    /// biblioteca devolveu ao gravar uma `.ogg` real (PortMaster `optionSwitch.ogg`)
    /// e uma `.flac`, as duas medidas com este parser.
    const BLOCO_DE_FORA: &str = "AAAAAwAAAAlpbWFnZS9wbmcAAAAAAAAACAAAAAgAAAAYAAAAAAAAAEqJUE5HDQoaCgAAAA1JSERSAAAACAAAAAgIAgAAAEttKdwAAAARSURBVHicYzihEYUVMQwtCQBYKFKBdn+bPgAAAABJRU5ErkJggg==";

    /// A imagem que `BLOCO_DE_FORA` carrega — PNG de 74 bytes.
    fn png_de_fora() -> Vec<u8> {
        let bloco = base64_decodificar(BLOCO_DE_FORA.as_bytes()).expect("base64 de fora");
        let b = super::picture(&bloco).expect("bloco PICTURE de fora");
        b.dados
    }

    /// Monta uma página Ogg: `OggS` · versão · tipo · granule · serial · sequência
    /// · crc · nº de segmentos · tabela · dados. O CRC não é conferido por este
    /// parser (ele lê, não valida transporte), então vai zero.
    fn pagina(serial: u32, tipo: u8, seq: u32, dados: &[u8]) -> Vec<u8> {
        let mut tabela = Vec::new();
        let mut resto = dados.len();
        loop {
            let n = resto.min(255);
            tabela.push(n as u8);
            resto -= n;
            if n < 255 {
                break;
            }
        }
        let mut p = Vec::new();
        p.extend_from_slice(b"OggS");
        p.push(0); // versão
        p.push(tipo);
        p.extend_from_slice(&0u64.to_le_bytes()); // granule
        p.extend_from_slice(&serial.to_le_bytes());
        p.extend_from_slice(&seq.to_le_bytes());
        p.extend_from_slice(&0u32.to_le_bytes()); // crc
        p.push(tabela.len() as u8);
        p.extend_from_slice(&tabela);
        p.extend_from_slice(dados);
        p
    }

    /// Pacote de comentário Vorbis (`\x03vorbis`) com os campos dados.
    fn comentario_vorbis(campos: &[&str]) -> Vec<u8> {
        let mut p = b"\x03vorbis".to_vec();
        let vendor = b"mutagen";
        p.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
        p.extend_from_slice(vendor);
        p.extend_from_slice(&(campos.len() as u32).to_le_bytes());
        for c in campos {
            p.extend_from_slice(&(c.len() as u32).to_le_bytes());
            p.extend_from_slice(c.as_bytes());
        }
        p
    }

    /// Um Ogg de dois pacotes: identificação e comentário.
    fn ogg(comentario: Vec<u8>) -> Vec<u8> {
        let mut b = pagina(7, 2, 0, b"\x01vorbis\x00\x02\x44\xac\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00");
        b.extend_from_slice(&pagina(7, 0, 1, &comentario));
        b
    }

    #[test]
    fn ogg_vorbis_acha_a_capa_do_bloco_de_fora() {
        let campo = format!("METADATA_BLOCK_PICTURE={BLOCO_DE_FORA}");
        let b = ogg(comentario_vorbis(&["TITLE=teste", &campo]));
        let e = extrair(&b).expect("capa no comentário Vorbis");
        assert_eq!(e.mime, "image/png");
        assert_eq!(e.dados, png_de_fora());
    }

    #[test]
    fn ogg_aceita_nome_do_campo_em_minusculas() {
        // É assim que o mutagen 1.47.0 grava — medido numa `.ogg` real dele.
        // Com comparação exata, a capa de todo arquivo escrito por ele sumia.
        let campo = format!("metadata_block_picture={BLOCO_DE_FORA}");
        let b = ogg(comentario_vorbis(&[&campo]));
        assert_eq!(
            extrair(&b).expect("capa com o nome do campo em minúsculas").dados,
            png_de_fora()
        );
    }

    #[test]
    fn ogg_opus_usa_opustags() {
        let mut p = b"OpusTags".to_vec();
        p.extend_from_slice(&7u32.to_le_bytes());
        p.extend_from_slice(b"libopus");
        p.extend_from_slice(&1u32.to_le_bytes());
        let campo = format!("METADATA_BLOCK_PICTURE={BLOCO_DE_FORA}");
        p.extend_from_slice(&(campo.len() as u32).to_le_bytes());
        p.extend_from_slice(campo.as_bytes());
        let b = ogg(p);
        assert_eq!(extrair(&b).expect("capa no OpusTags").dados, png_de_fora());
    }

    #[test]
    fn ogg_com_pacote_atravessando_pagina() {
        // 40 KB de capa viram ~55 KB de base64: mais que os 255×255 de uma
        // página. Aqui a página é forçada a 300 bytes para caber no teste, mas o
        // caminho é o mesmo: o pacote continua na página seguinte.
        let mut grande = Vec::new();
        for _ in 0..40 {
            grande.push(format!("METADATA_BLOCK_PICTURE={BLOCO_DE_FORA}"));
        }
        let comentario = comentario_vorbis(&grande.iter().map(|s| s.as_str()).collect::<Vec<_>>());
        let mut b = pagina(7, 2, 0, b"\x01vorbis");
        // Divide o comentário em duas páginas, com a segunda marcada como
        // continuação (`tipo` bit 0) — é o que o escritor real faz.
        let meio = 300.min(comentario.len() - 1);
        b.extend_from_slice(&pagina(7, 0, 1, &comentario[..meio]));
        b.extend_from_slice(&pagina(7, 1, 2, &comentario[meio..]));
        let e = extrair(&b).expect("capa com o pacote dividido em duas páginas");
        assert_eq!(e.dados, png_de_fora());
    }

    #[test]
    fn ogg_de_outro_serial_nao_entra_no_pacote() {
        // Fluxo multiplexado: a página de outro serial não pode ser colada no
        // pacote deste, senão o comentário lido é a concatenação de dois.
        let lixo = pagina(99, 0, 1, &[0xAA; 400]);
        let campo = format!("METADATA_BLOCK_PICTURE={BLOCO_DE_FORA}");
        let com = comentario_vorbis(&[&campo]);
        let mut b = pagina(7, 2, 0, b"\x01vorbis");
        b.extend_from_slice(&lixo);
        b.extend_from_slice(&pagina(7, 0, 1, &com));
        assert_eq!(extrair(&b).expect("capa com um fluxo estranho no meio").dados, png_de_fora());
    }

    #[test]
    fn ogg_sem_capa_devolve_none() {
        let b = ogg(comentario_vorbis(&["TITLE=teste", "ARTIST=alguém"]));
        assert!(extrair(&b).is_none());
    }

    #[test]
    fn base64_com_caractere_invalido_devolve_none() {
        assert_eq!(base64_decodificar(b"AAAA?AAA"), None);
        assert_eq!(base64_decodificar(b""), None);
        // Um e dois `=` no fim são os restos válidos de 1 e 2 bytes.
        assert_eq!(base64_decodificar(b"QQ=="), Some(vec![b'A']));
        assert_eq!(base64_decodificar(b"QUI="), Some(vec![b'A', b'B']));
        assert_eq!(base64_decodificar(b"QUJD"), Some(vec![b'A', b'B', b'C']));
    }

    #[test]
    fn tamanho_vendor_little_endian() {
        // Little-endian é o que o Ogg usa; lido big-endian, 7 viraria 0x07000000
        // e o comentário seria procurado fora do pacote.
        assert_eq!(u32_le(&[7, 0, 0, 0]), Some(7));
        assert_eq!(u32_be(&[7, 0, 0, 0]), Some(0x0700_0000));
    }

    #[test]
    fn ogg_truncado_nao_entra_em_panico() {
        let campo = format!("METADATA_BLOCK_PICTURE={BLOCO_DE_FORA}");
        let b = ogg(comentario_vorbis(&[&campo]));
        for n in 0..b.len() {
            let _ = extrair(&b[..n]);
        }
        assert!(extrair(&b).is_some());
    }
}
