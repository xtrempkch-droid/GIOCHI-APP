//! Log persistente do launcher.
//!
//! ## Por que existe
//!
//! No aparelho o launcher é iniciado pelo `giochi-init`; o `stderr` dele vai
//! para a serial/console, que ninguém vê com o handheld na mão. Quando a
//! interface "reinicia sozinha" (um jogo fechou, o catálogo mudou ou o processo
//! caiu e o supervisor subiu outro), não havia como distinguir os casos depois
//! do fato.
//!
//! Aqui cada linha que ia para o `stderr` também é acrescentada a
//! `/user/.giochi/launcher.log` (ou ao caminho de `GIOCHI_LOG`, útil no PC).
//! O supervisor registra o status de saída no `/user/.giochi/init.log` dele;
//! os dois juntos respondem "por que reiniciou?".
//!
//! ## Rotação
//!
//! Como o `init.log` do sistema: 64 KiB e um `.1` antigo. Um launcher em laço
//! não pode encher a partição de dados do usuário.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// Log padrão no aparelho.
pub const ARQUIVO_LOG: &str = "/user/.giochi/launcher.log";
/// Sobrepõe o caminho do log (diagnóstico no PC, testes).
pub const VAR_LOG: &str = "GIOCHI_LOG";
/// Tamanho máximo antes de rotacionar para `.1`.
pub const MAX_BYTES: u64 = 65_536;

struct EstadoLog {
    arquivo: Option<File>,
    caminho: Option<PathBuf>,
    bytes: u64,
}

static ESTADO: OnceLock<Mutex<EstadoLog>> = OnceLock::new();
static INICIO: OnceLock<Instant> = OnceLock::new();

fn agora() -> Instant {
    *INICIO.get_or_init(Instant::now)
}

fn marca_tempo() -> String {
    format!("{:9.3}", agora().elapsed().as_secs_f32())
}

fn abrir(caminho: &Path) -> (Option<File>, u64) {
    if let Some(dir) = caminho.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let mut bytes = fs::metadata(caminho).map(|m| m.len()).unwrap_or(0);
    if bytes >= MAX_BYTES {
        let mut anterior = caminho.as_os_str().to_os_string();
        anterior.push(".1");
        let anterior = PathBuf::from(anterior);
        let _ = fs::remove_file(&anterior);
        let _ = fs::rename(caminho, &anterior);
        bytes = 0;
    }
    let arquivo = OpenOptions::new()
        .create(true)
        .append(true)
        .open(caminho)
        .ok();
    (arquivo, bytes)
}

fn rotacionar(estado: &mut EstadoLog) {
    estado.arquivo = None;
    let Some(caminho) = estado.caminho.clone() else {
        return;
    };
    let mut anterior = caminho.as_os_str().to_os_string();
    anterior.push(".1");
    let anterior = PathBuf::from(anterior);
    let _ = fs::remove_file(&anterior);
    let _ = fs::rename(&caminho, &anterior);
    let (arquivo, bytes) = abrir(&caminho);
    estado.arquivo = arquivo;
    estado.bytes = bytes;
}

/// Fecha o arquivo de log sem encerrar o processo.
///
/// O modo de armazenamento em massa desmonta `/user`; um descritor aberto
/// nele faz o `umount` responder `target is busy`. O `stderr` continua
/// recebendo as linhas enquanto o arquivo está fechado.
pub fn pausar_arquivo() {
    if let Some(m) = ESTADO.get() {
        if let Ok(mut estado) = m.lock() {
            estado.arquivo = None;
        }
    }
}

/// Reabre o arquivo de log depois que `/user` voltou a ser montado.
///
/// Idempotente: se o arquivo já está aberto, não mexe nele.
pub fn retomar_arquivo() {
    if let Some(m) = ESTADO.get() {
        if let Ok(mut estado) = m.lock() {
            if estado.arquivo.is_some() {
                return;
            }
            let Some(caminho) = estado.caminho.clone() else {
                return;
            };
            let (arquivo, bytes) = abrir(&caminho);
            estado.arquivo = arquivo;
            estado.bytes = bytes;
        }
    }
}

fn gravar_linha(linha: &str) {
    let Some(m) = ESTADO.get() else {
        return;
    };
    let Ok(mut estado) = m.lock() else {
        return;
    };
    if estado.arquivo.is_none() {
        return;
    }
    let precisa = estado.bytes + linha.len() as u64 + 1 > MAX_BYTES;
    if precisa {
        rotacionar(&mut estado);
    }
    if let Some(f) = estado.arquivo.as_mut() {
        if writeln!(f, "{linha}").is_ok() {
            estado.bytes += linha.len() as u64 + 1;
        }
    }
}

/// Caminho efetivo: `GIOCHI_LOG` vence; senão `/user/.giochi/launcher.log`
/// quando `/user` existe; senão só `stderr` (PC).
fn caminho_do_log() -> Option<PathBuf> {
    if let Ok(v) = std::env::var(VAR_LOG) {
        let v = v.trim();
        if !v.is_empty() {
            return Some(PathBuf::from(v));
        }
    }
    if Path::new("/user").is_dir() {
        Some(PathBuf::from(ARQUIVO_LOG))
    } else {
        None
    }
}

/// Inicia o log do processo e instala o hook de pânico.
///
/// Idempotente o suficiente: chamar duas vezes não reabre o arquivo (o
/// `OnceLock` guarda o estado), mas escreve outra linha de início.
pub fn iniciar(componente: &str) {
    let _ = agora();
    let caminho = caminho_do_log();
    let (arquivo, bytes) = match caminho.as_deref() {
        Some(c) => abrir(c),
        None => (None, 0),
    };
    let _ = ESTADO.set(Mutex::new(EstadoLog {
        arquivo,
        caminho,
        bytes,
    }));

    let anterior = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let linha = format!("[{}] PANICO: {info}", marca_tempo());
        gravar_linha(&linha);
        anterior(info);
    }));

    let args: Vec<String> = std::env::args().skip(1).collect();
    let destino = ESTADO
        .get()
        .and_then(|m| m.lock().ok())
        .and_then(|e| e.caminho.as_ref().map(|p| p.display().to_string()));
    escrever(format_args!(
        "=== {componente} iniciou (pid {}{}) args={args:?} ===",
        std::process::id(),
        destino
            .map(|p| format!(", log={p}"))
            .unwrap_or_default()
    ));
}

/// Escreve uma linha no `stderr` e, se o log foi iniciado, no arquivo.
pub fn escrever(args: std::fmt::Arguments) {
    let linha = format!("[{}] {args}", marca_tempo());
    let _ = writeln!(std::io::stderr(), "{linha}");
    gravar_linha(&linha);
}

macro_rules! registrar {
    ($($arg:tt)*) => {
        $crate::log::escrever(format_args!($($arg)*))
    };
}
pub(crate) use registrar;

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(nome: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "giochi-log-{nome}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp");
        dir
    }

    #[test]
    fn rotaciona_quando_passa_do_limite() {
        let dir = temp("rotacao");
        let caminho = dir.join("launcher.log");
        fs::write(&caminho, vec![b'x'; (MAX_BYTES - 4) as usize]).expect("antigo");
        let (mut arquivo, mut bytes) = abrir(&caminho);
        assert_eq!(bytes, MAX_BYTES - 4);
        let mut estado = EstadoLog {
            arquivo: arquivo.take(),
            caminho: Some(caminho.clone()),
            bytes,
        };
        // 10 bytes passam do limite: rotaciona para `.1` e começa vazio.
        let linha = "[0] 12345";
        if estado.bytes + linha.len() as u64 + 1 > MAX_BYTES {
            rotacionar(&mut estado);
        }
        if let Some(f) = estado.arquivo.as_mut() {
            writeln!(f, "{linha}").expect("linha");
            estado.bytes += linha.len() as u64 + 1;
        }
        bytes = estado.bytes;
        assert!(bytes < 100, "novo arquivo deveria começar quase vazio: {bytes}");
        assert!(dir.join("launcher.log.1").is_file(), "arquivo antigo não virou .1");
        let novo = fs::read_to_string(&caminho).expect("novo");
        assert!(novo.contains(linha));
        let _ = fs::remove_dir_all(&dir);
    }
}
