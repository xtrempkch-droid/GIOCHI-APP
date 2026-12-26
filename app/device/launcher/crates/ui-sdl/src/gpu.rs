//! Driver de GPU: Mesa/panfrost × libmali (experimental).
//!
//! ## O driver é escolhido no build do sistema
//!
//! O Giochi System entrega dois stacks que **não convivem** no mesmo kernel,
//! porque disputam o mesmo nó `gpu@…` do device tree
//! (`config/libmali-kernel.fragment` desliga `CONFIG_DRM_PANFROST`):
//!
//! | imagem | driver | marcas |
//! | --- | --- | --- |
//! | padrão | Mesa/panfrost | `/dev/dri/renderD128` com driver `panfrost` |
//! | `GIOCHI_WITH_LIBMALI=1` | libmali (blob da ARM, GLES 3.2) | `/etc/giochi/gpu-libmali`, `/usr/lib/libmali.so.1`, `/dev/mali0` |
//!
//! Na imagem libmali o `libmali-install.sh` do sistema troca
//! `/usr/lib/libEGL.so.1`, `libGLESv2.so.2`, `libGLESv1_CM.so.1` e
//! `libgbm.so.1` por links para `libmali.so.1` (o Mesa fica guardado em
//! `/usr/lib/mesa-compat`), instala o `mali_kbase.ko` em
//! `/lib/modules/<release>/extra/`, o post-build grava o marcador
//! `/etc/giochi/gpu-libmali` e o `S16mali` carrega o módulo com `insmod`.
//!
//! ## O que o launcher faz — e o que não faz
//!
//! Não reescreve o sysfs nem os links: isso é do sistema. O launcher:
//!
//! 1. detecta o driver da imagem ([`driver_da_imagem`]) pelo marcador do
//!    libmali ou pelo driver do nó de render;
//! 2. no boot ([`preparar_inicial`]), no modo libmali, garante o `mali_kbase`
//!    carregado chamando `/etc/init.d/S16mali start` quando `/dev/mali0` ainda
//!    não existe (o script é idempotente) e registra versão/GL no log;
//! 3. recusa a escolha do driver que a imagem não tem ([`pode_selecionar`]),
//!    em vez de gravar uma preferência que o próximo boot ignoraria — quem
//!    troca o driver é o build do sistema.
//!
//! No PC sem GPU panfrost/libmali (ou com outro driver, como o `amdgpu` do PC
//! de desenvolvimento), [`driver_da_imagem`] devolve `None` e a preferência
//! continua livre — é o que permite fotografar as telas sem aparelho.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use giochi_launcher_core::state::DriverVideo;

/// Marcador gravado pelo post-build do sistema no modo `GIOCHI_WITH_LIBMALI=1`.
pub const MARCADOR_LIBMALI: &str = "/etc/giochi/gpu-libmali";
/// Blob da ARM — a presença dele separa uma imagem libmali completa de uma quebrada.
pub const BIBLIOTECA_LIBMALI: &str = "/usr/lib/libmali.so.1";
/// Nó criado pelo `mali_kbase` quando o módulo carrega.
pub const DEV_MALI: &str = "/dev/mali0";
/// Script de inicialização do sistema que carrega o `mali_kbase` (insmod).
pub const INIT_SCRIPT_MALI: &str = "/etc/init.d/S16mali";

struct Ambiente {
    marcador: PathBuf,
    biblioteca: PathBuf,
    dev_mali: PathBuf,
    initscript: PathBuf,
    sys: PathBuf,
}

impl Ambiente {
    fn real() -> Self {
        Self {
            marcador: PathBuf::from(MARCADOR_LIBMALI),
            biblioteca: PathBuf::from(BIBLIOTECA_LIBMALI),
            dev_mali: PathBuf::from(DEV_MALI),
            initscript: PathBuf::from(INIT_SCRIPT_MALI),
            sys: PathBuf::from("/sys"),
        }
    }
}

/// Conteúdo do marcador `/etc/giochi/gpu-libmali` (chave=valor por linha).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InfoLibMali {
    pub versao: String,
    pub gl: String,
    pub gpu: String,
    pub familia: String,
    pub soc: String,
    pub blob: String,
}

impl InfoLibMali {
    fn parse(texto: &str) -> Self {
        let mut info = Self::default();
        for linha in texto.lines() {
            let Some((chave, valor)) = linha.split_once('=') else {
                continue;
            };
            let valor = valor.trim().to_string();
            match chave.trim() {
                "versao" => info.versao = valor,
                "gl" => info.gl = valor,
                "gpu" => info.gpu = valor,
                "familia" => info.familia = valor,
                "soc" => info.soc = valor,
                "blob" => info.blob = valor,
                _ => {}
            }
        }
        info
    }

    /// Texto curto para o log: `g29p1-12eac0, OpenGL ES 3.2, bifrost-g52/g52/rk3566`.
    fn resumo(&self) -> String {
        let hardware = [self.familia.as_str(), self.gpu.as_str(), self.soc.as_str()]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join("/");
        [self.versao.as_str(), self.gl.as_str(), hardware.as_str()]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn marcador_em(env: &Ambiente) -> Option<InfoLibMali> {
    let texto = fs::read_to_string(&env.marcador).ok()?;
    Some(InfoLibMali::parse(&texto))
}

/// `true` quando o driver do nó de render é o `panfrost`.
///
/// A pergunta é o driver que atende o render node (como o `giochi-selftest` do
/// sistema faz); `/sys/bus/platform/drivers/panfrost` cobre o caso em que o nó
/// ainda não apareceu.
fn panfrost_em(env: &Ambiente) -> bool {
    if env.sys.join("bus/platform/drivers/panfrost").is_dir() {
        return true;
    }
    let drv = env.sys.join("class/drm/renderD128/device/driver");
    let alvo = fs::read_link(&drv).or_else(|_| fs::canonicalize(&drv));
    match alvo {
        Ok(p) => p
            .file_name()
            .map(|n| n == "panfrost")
            .unwrap_or(false),
        Err(_) => false,
    }
}

fn driver_da_imagem_em(env: &Ambiente) -> Option<DriverVideo> {
    if env.marcador.is_file() {
        return Some(DriverVideo::LibMali);
    }
    if panfrost_em(env) {
        return Some(DriverVideo::Panfrost);
    }
    None
}

fn rodar(programa: &Path, args: &[&str]) -> Result<String, String> {
    let chamada = format!("`{} {}`", programa.display(), args.join(" "));
    let saida = Command::new(programa)
        .args(args)
        .output()
        .map_err(|e| format!("não consegui executar {chamada}: {e}"))?;
    let stdout = String::from_utf8_lossy(&saida.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&saida.stderr).trim().to_string();
    if !saida.status.success() {
        let detalhe = [stderr, stdout]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        return Err(if detalhe.is_empty() {
            format!("{chamada} saiu com {}", saida.status)
        } else {
            format!("{chamada} saiu com {}: {detalhe}", saida.status)
        });
    }
    Ok(stdout)
}

/// Garante o `mali_kbase` carregado no modo libmali.
///
/// O `S16mali` já roda no boot e é idempotente ("já carregado"); chamar
/// `start` de novo só faz efeito quando o carregamento do boot falhou (ou
/// quando o launcher foi iniciado à mão sem o init).
fn garantir_mali_kbase(env: &Ambiente) {
    if env.dev_mali.exists() {
        return;
    }
    if !env.initscript.exists() {
        crate::log::registrar!(
            "aviso: imagem libmali mas /dev/mali0 ausente e {} não existe — o 3D cairá em software",
            env.initscript.display()
        );
        return;
    }
    crate::log::registrar!(
        "libmali: /dev/mali0 ausente — chamando {} start",
        env.initscript.display()
    );
    match rodar(&env.initscript, &["start"]) {
        Ok(_) if env.dev_mali.exists() => {
            crate::log::registrar!("libmali: mali_kbase carregado (/dev/mali0 presente)");
        }
        Ok(saida) => {
            let detalhe = if saida.is_empty() {
                String::new()
            } else {
                format!(": {saida}")
            };
            crate::log::registrar!(
                "aviso: S16mali start terminou sem /dev/mali0{detalhe} — o 3D cairá em software"
            );
        }
        Err(e) => crate::log::registrar!("aviso: S16mali start falhou: {e}"),
    }
}

/// Aplica o driver no boot antes da janela e devolve o driver efetivo.
///
/// `salvo` é o conteúdo de `/user/.config/giochi/video_driver` (`None` quando
/// ninguém escolheu ainda). Na imagem libmali o launcher garante o
/// `mali_kbase`; na imagem padrão (panfrost) não há nada a carregar — o
/// panfrost é embutido no kernel. Se a preferência salva for o driver que a
/// imagem não tem, o log diz e o driver da imagem prevalece.
pub fn preparar_inicial(salvo: Option<DriverVideo>) -> DriverVideo {
    let efetivo = preparar_inicial_em(salvo, &Ambiente::real());
    // A imagem manda: se a preferência salva apontava para o driver que esta
    // imagem não tem, alinha o arquivo com o driver efetivo — o próximo boot
    // não repete o aviso, e Config › Sistema e arquivo concordam.
    if let Some(anterior) = salvo {
        if anterior != efetivo {
            if let Err(e) = crate::preferencias::salvar_driver(efetivo) {
                crate::log::registrar!("aviso: driver efetivo não gravado ({e})");
            }
        }
    }
    efetivo
}

fn preparar_inicial_em(salvo: Option<DriverVideo>, env: &Ambiente) -> DriverVideo {
    match driver_da_imagem_em(env) {
        Some(DriverVideo::LibMali) => {
            if salvo == Some(DriverVideo::Panfrost) {
                crate::log::registrar!(
                    "aviso: driver de vídeo salvo panfrost, mas esta imagem é libmali (experimental) \
                     — o kernel não tem panfrost; usando libmali"
                );
            }
            if !env.biblioteca.exists() {
                crate::log::registrar!(
                    "aviso: {} existe mas {} não — imagem libmali incompleta (EGL/GLES cairão no Mesa/software)",
                    env.marcador.display(),
                    env.biblioteca.display()
                );
            }
            garantir_mali_kbase(env);
            let resumo = marcador_em(env).unwrap_or_default().resumo();
            crate::log::registrar!(
                "driver de vídeo: libmali (experimental){} (imagem GIOCHI_WITH_LIBMALI=1)",
                if resumo.is_empty() {
                    String::new()
                } else {
                    format!(" — {resumo}")
                }
            );
            DriverVideo::LibMali
        }
        Some(DriverVideo::Panfrost) => {
            if salvo == Some(DriverVideo::LibMali) {
                crate::log::registrar!(
                    "aviso: driver de vídeo salvo libmali (experimental), mas esta imagem não tem o \
                     libmali (compilada sem GIOCHI_WITH_LIBMALI=1) — usando panfrost"
                );
            }
            crate::log::registrar!("driver de vídeo: panfrost (panfrost atual)");
            DriverVideo::Panfrost
        }
        None => {
            let d = salvo.unwrap_or_default();
            crate::log::registrar!(
                "driver de vídeo: {} (preferência; sem GPU panfrost/libmali detectada nesta máquina)",
                d.id()
            );
            d
        }
    }
}

/// O driver pode ser escolhido nesta imagem?
///
/// `true` quando é o driver que a imagem tem — ou quando não há GPU
/// panfrost/libmali detectável (PC de desenvolvimento: a preferência é livre).
/// `false` significa que a imagem não tem o driver: trocar exige uma imagem
/// compilada de outro jeito (`GIOCHI_WITH_LIBMALI=1`).
pub fn pode_selecionar(driver: DriverVideo) -> bool {
    pode_selecionar_em(driver, &Ambiente::real())
}

fn pode_selecionar_em(driver: DriverVideo, env: &Ambiente) -> bool {
    match driver_da_imagem_em(env) {
        Some(atual) => atual == driver,
        None => true,
    }
}

/// Driver de GPU que a imagem tem; `None` no PC ou com GPU não reconhecida.
pub fn driver_da_imagem() -> Option<DriverVideo> {
    driver_da_imagem_em(&Ambiente::real())
}

/// Serializa, nos testes, a escrita de scripts falsos e a execução deles.
///
/// `fs::write` aberto numa thread enquanto outra faz `fork`/`exec` entrega ao
/// filho o descritor de escrita; o `exec` do mesmo arquivo responde `ETXTBSY`
/// ("Text file busy"). O lock é compartilhado com `usb.rs`, o outro módulo que
/// cria e executa scripts falsos nos testes.
#[cfg(test)]
pub(crate) static TESTE_SPAWN_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
pub(crate) fn travar_spawn() -> std::sync::MutexGuard<'static, ()> {
    TESTE_SPAWN_LOCK.lock().unwrap_or_else(|p| p.into_inner())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Cenario {
        base: PathBuf,
        chamadas: PathBuf,
        env: Ambiente,
    }

    fn temp(nome: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "giochi-gpu-{nome}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp");
        dir
    }

    fn escrever_script(caminho: &Path, corpo: &str) {
        fs::write(caminho, corpo).expect("script");
        let mut perms = fs::metadata(caminho).expect("meta").permissions();
        perms.set_mode(0o755);
        fs::set_permissions(caminho, perms).expect("+x");
    }

    fn cenario(nome: &str) -> Cenario {
        let base = temp(nome);
        let sys = base.join("sys");
        let initscript = base.join("S16mali");
        let chamadas = base.join("chamadas.log");
        fs::create_dir_all(&sys).expect("sys");
        let log = chamadas.display().to_string().replace('\'', "'\\''");
        escrever_script(
            &initscript,
            &format!("#!/bin/sh\necho \"S16mali $*\" >> '{log}'\nexit 0\n"),
        );
        let env = Ambiente {
            marcador: base.join("gpu-libmali"),
            biblioteca: base.join("libmali.so.1"),
            dev_mali: base.join("mali0"),
            initscript,
            sys,
        };
        Cenario {
            base,
            chamadas,
            env,
        }
    }

    impl Cenario {
        fn chamadas(&self) -> Vec<String> {
            fs::read_to_string(&self.chamadas)
                .unwrap_or_default()
                .lines()
                .map(|l| l.to_string())
                .collect()
        }

        fn plantar_panfrost(&self) {
            fs::create_dir_all(self.env.sys.join("bus/platform/drivers/panfrost"))
                .expect("panfrost");
        }

        fn plantar_libmali(&self) {
            fs::write(
                &self.env.marcador,
                "driver=libmali\nfamilia=bifrost-g52\ngpu=g52\nsoc=rk3566\n\
                 versao=g29p1-12eac0\ngl=OpenGL ES 3.2\nblob=libmali-bifrost-g52-g29p1.so\n",
            )
            .expect("marcador");
            fs::write(&self.env.biblioteca, "blob").expect("libmali");
        }
    }

    impl Drop for Cenario {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.base);
        }
    }

    #[test]
    fn detecta_o_driver_da_imagem() {
        let _trava = super::travar_spawn();
        let c = cenario("detectar");
        assert_eq!(driver_da_imagem_em(&c.env), None, "PC sem GPU conhecida");

        c.plantar_panfrost();
        assert_eq!(driver_da_imagem_em(&c.env), Some(DriverVideo::Panfrost));

        // O marcador do libmali vence: no build experimental o panfrost sai do
        // kernel, e se os dois aparecerem a imagem é a libmali.
        c.plantar_libmali();
        assert_eq!(driver_da_imagem_em(&c.env), Some(DriverVideo::LibMali));
    }

    #[test]
    fn detecta_panfrost_pelo_no_de_render() {
        let _trava = super::travar_spawn();
        let c = cenario("render");
        // O alvo do symlink fica fora de `env.sys`, para exercitar só o
        // caminho do nó de render (o nome final é que importa).
        let alvo = c.base.join("alvo/panfrost");
        fs::create_dir_all(&alvo).expect("alvo");
        let device = c.env.sys.join("class/drm/renderD128/device");
        fs::create_dir_all(&device).expect("device");
        std::os::unix::fs::symlink(&alvo, device.join("driver")).expect("symlink");
        assert!(panfrost_em(&c.env));
        assert_eq!(driver_da_imagem_em(&c.env), Some(DriverVideo::Panfrost));
    }

    #[test]
    fn marcador_libmali_e_lido() {
        let _trava = super::travar_spawn();
        let c = cenario("marcador");
        c.plantar_libmali();
        let info = marcador_em(&c.env).expect("marcador");
        assert_eq!(info.versao, "g29p1-12eac0");
        assert_eq!(info.gl, "OpenGL ES 3.2");
        assert_eq!(info.familia, "bifrost-g52");
        assert_eq!(info.gpu, "g52");
        assert_eq!(info.soc, "rk3566");
        assert_eq!(info.blob, "libmali-bifrost-g52-g29p1.so");
        assert_eq!(
            info.resumo(),
            "g29p1-12eac0, OpenGL ES 3.2, bifrost-g52/g52/rk3566"
        );
    }

    #[test]
    fn boot_em_imagem_libmali_carrega_o_modulo_uma_vez() {
        let _trava = super::travar_spawn();
        let c = cenario("boot-libmali");
        c.plantar_libmali();
        assert_eq!(
            preparar_inicial_em(Some(DriverVideo::Panfrost), &c.env),
            DriverVideo::LibMali,
            "a imagem é libmali; a preferência panfrost não existe no kernel dela"
        );
        assert_eq!(c.chamadas(), vec!["S16mali start"]);

        // Com /dev/mali0 presente (S16mali já rodou no boot), não chama de novo.
        fs::write(&c.env.dev_mali, "").expect("mali0");
        let _ = fs::remove_file(&c.chamadas);
        assert_eq!(preparar_inicial_em(None, &c.env), DriverVideo::LibMali);
        assert!(c.chamadas().is_empty(), "chamou: {:?}", c.chamadas());
    }

    #[test]
    fn boot_em_imagem_panfrost_nao_chama_script() {
        let _trava = super::travar_spawn();
        let c = cenario("boot-panfrost");
        c.plantar_panfrost();
        assert_eq!(
            preparar_inicial_em(Some(DriverVideo::LibMali), &c.env),
            DriverVideo::Panfrost
        );
        assert_eq!(preparar_inicial_em(None, &c.env), DriverVideo::Panfrost);
        assert!(c.chamadas().is_empty());
    }

    #[test]
    fn boot_no_pc_respeita_a_preferencia() {
        let _trava = super::travar_spawn();
        let c = cenario("boot-pc");
        assert_eq!(preparar_inicial_em(None, &c.env), DriverVideo::Panfrost);
        assert_eq!(
            preparar_inicial_em(Some(DriverVideo::LibMali), &c.env),
            DriverVideo::LibMali
        );
        assert!(c.chamadas().is_empty());
    }

    #[test]
    fn s16mali_que_falha_nao_impede_o_boot() {
        let _trava = super::travar_spawn();
        let c = cenario("s16mali-falha");
        c.plantar_libmali();
        escrever_script(&c.env.initscript, "#!/bin/sh\necho 'ERRO do kbase' >&2\nexit 1\n");
        assert_eq!(
            preparar_inicial_em(None, &c.env),
            DriverVideo::LibMali,
            "continua sendo a imagem; o log registra o erro"
        );
        assert!(!c.env.dev_mali.exists());
    }

    #[test]
    fn pode_selecionar_so_o_driver_da_imagem() {
        let _trava = super::travar_spawn();
        let c = cenario("selecionar");
        assert!(pode_selecionar_em(DriverVideo::Panfrost, &c.env), "PC: livre");
        assert!(pode_selecionar_em(DriverVideo::LibMali, &c.env), "PC: livre");

        c.plantar_panfrost();
        assert!(pode_selecionar_em(DriverVideo::Panfrost, &c.env));
        assert!(!pode_selecionar_em(DriverVideo::LibMali, &c.env));

        c.plantar_libmali();
        assert!(pode_selecionar_em(DriverVideo::LibMali, &c.env));
        assert!(!pode_selecionar_em(DriverVideo::Panfrost, &c.env));
    }
}
