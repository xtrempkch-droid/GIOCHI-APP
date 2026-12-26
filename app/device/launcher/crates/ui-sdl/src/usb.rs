//! Modo da porta USB: fala com os scripts do Giochi System.
//!
//! ## Por que o launcher não escreve no sysfs
//!
//! Trocar o papel OTG ou remontar o gadget tem ordem, espera e guardas que já
//! moram em `/usr/bin/giochi-usb` e `/usr/bin/giochi-usbnet` (dono: Giochi
//! System). Duplicar `echo host > /sys/class/usb_role/.../role` aqui criaria
//! uma segunda implementação da mesma regra — e a primeira que esquecer o
//! `giochi-usbnet --stop` deixa o gadget pendurado no controlador.
//!
//! O que este módulo faz é **chamar** o script certo para o modo escolhido em
//! Config › Sistema e conferir o estado real pelo sysfs, que é interface do
//! kernel:
//!
//! | `ModoUsb` | comando |
//! | --- | --- |
//! | `RedeRndis` | `giochi-usb --device` (se veio de host) + `giochi-usbnet --rndis` |
//! | `RedeEcm` | `giochi-usb --device` (se veio de host) + `giochi-usbnet --ecm` |
//! | `Host` | `giochi-usb --host` (só em aparelho com `usb-role-switch`) |
//! | `Armazenamento` | `giochi-usbnet --ms <partição de /user>` |
//! | `Desligado` | `giochi-usbnet --stop` |
//!
//! ## Armazenamento em massa desmonta `/user`
//!
//! O script do sistema desmonta a partição antes de expô-la ao PC (é o que
//! evita cache sujo dos dois lados), então o log em
//! `/user/.giochi/launcher.log` precisa ser fechado antes — senão o `umount`
//! falha com `target is busy` e o único processo que segurava o arquivo era o
//! próprio launcher. Ao sair do modo, `giochi-usbnet --ms-stop` devolve a
//! partição e o `S20userdata` a monta de novo; só então o log reabre.
//!
//! Por isso o modo também **não é persistido**: reaplicá-lo no boot desmontaria
//! `/user` antes de o catálogo ser lido. O arquivo
//! `/user/.config/giochi/usb_mode` guarda só os modos que sobrevivem ao boot.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use giochi_launcher_core::state::ModoUsb;

/// Diretórios onde os utilitários do sistema podem morar.
const DIRS_SCRIPTS: [&str; 4] = ["/usr/bin", "/bin", "/usr/sbin", "/sbin"];
/// Diretório alternativo dos scripts — diagnóstico e testes sem aparelho.
pub const VAR_BIN_DIR: &str = "GIOCHI_USB_BIN_DIR";

struct Ambiente {
    bin_override: Option<PathBuf>,
    sys: PathBuf,
    proc_mounts: PathBuf,
    userdata: PathBuf,
    initscript: PathBuf,
}

impl Ambiente {
    fn real() -> Self {
        Self {
            bin_override: std::env::var_os(VAR_BIN_DIR).map(PathBuf::from),
            sys: PathBuf::from("/sys"),
            proc_mounts: PathBuf::from("/proc/mounts"),
            userdata: PathBuf::from("/run/giochi/userdata"),
            initscript: PathBuf::from("/etc/init.d/S20userdata"),
        }
    }

    fn script(&self, nome: &str) -> PathBuf {
        if let Some(dir) = &self.bin_override {
            return dir.join(nome);
        }
        for dir in DIRS_SCRIPTS {
            let caminho = Path::new(dir).join(nome);
            if caminho.exists() {
                return caminho;
            }
        }
        // Deixa o `Command` falhar com a mensagem do sistema operacional.
        PathBuf::from(nome)
    }
}

/// Executa um script e devolve o stdout; erro inclui stderr/stdout e o código.
fn rodar(programa: &Path, args: &[&str]) -> Result<String, String> {
    let chamada = if args.is_empty() {
        format!("`{}`", programa.display())
    } else {
        format!("`{} {}`", programa.display(), args.join(" "))
    };
    crate::log::registrar!("usb: executando {chamada}");
    let saida = Command::new(programa)
        .args(args)
        .output()
        .map_err(|e| format!("não consegui executar {chamada}: {e}"))?;
    let stdout = String::from_utf8_lossy(&saida.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&saida.stderr).trim().to_string();
    if !saida.status.success() {
        let codigo = saida
            .status
            .code()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "sinal".into());
        let detalhe = [stderr, stdout]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        return Err(if detalhe.is_empty() {
            format!("{chamada} saiu com {codigo}")
        } else {
            format!("{chamada} saiu com {codigo}: {detalhe}")
        });
    }
    Ok(stdout)
}

/// Conteúdo do `role` do `usb-role-switch`, quando o aparelho tem um.
fn papel_otg(env: &Ambiente) -> Option<String> {
    let dir = env.sys.join("class/usb_role");
    for entrada in fs::read_dir(dir).ok()?.flatten() {
        let arquivo = entrada.path().join("role");
        if let Ok(texto) = fs::read_to_string(&arquivo) {
            return Some(texto.trim().to_string());
        }
    }
    None
}

fn tem_udc(env: &Ambiente) -> bool {
    fs::read_dir(env.sys.join("class/udc"))
        .map(|mut d| d.next().is_some())
        .unwrap_or(false)
}

/// Modo USB detectado pelo sysfs; `None` quando não há USB de gadget (PC).
fn modo_atual_em(env: &Ambiente) -> Option<ModoUsb> {
    if papel_otg(env).as_deref() == Some("host") {
        return Some(ModoUsb::Host);
    }
    let gadget = env.sys.join("kernel/config/usb_gadget/giochi");
    if gadget.is_dir() {
        if let Ok(entradas) = fs::read_dir(gadget.join("configs/c.1")) {
            for entrada in entradas.flatten() {
                let nome = entrada.file_name().to_string_lossy().into_owned();
                if nome.starts_with("mass_storage") {
                    return Some(ModoUsb::Armazenamento);
                }
                if nome.starts_with("ecm") {
                    return Some(ModoUsb::RedeEcm);
                }
                if nome.starts_with("rndis") {
                    return Some(ModoUsb::RedeRndis);
                }
            }
        }
        return None;
    }
    // Sem o diretório do gadget, mas com controlador UDC: `giochi-usbnet
    // --stop` apagou o gadget e a porta está sem função.
    tem_udc(env).then_some(ModoUsb::Desligado)
}

/// Ponto de montagem presente em `/proc/mounts`?
fn montado_em(proc_mounts: &Path, ponto: &str) -> bool {
    let Ok(texto) = fs::read_to_string(proc_mounts) else {
        return false;
    };
    texto.lines().any(|linha| {
        let mut campos = linha.split_whitespace();
        let (Some(_dev), Some(mnt)) = (campos.next(), campos.next()) else {
            return false;
        };
        mnt == ponto
    })
}

/// Partição que sustenta `/user` — do arquivo do sistema, senão do mountinfo.
fn particao_de_dados(env: &Ambiente) -> Option<String> {
    if let Ok(texto) = fs::read_to_string(&env.userdata) {
        for linha in texto.lines() {
            if let Some(dev) = linha.trim().strip_prefix("device=") {
                let dev = dev.trim();
                if dev.starts_with("/dev/") {
                    return Some(dev.to_string());
                }
            }
        }
    }
    let texto = fs::read_to_string(&env.proc_mounts).ok()?;
    for linha in texto.lines() {
        let mut campos = linha.split_whitespace();
        let (Some(dev), Some(mnt)) = (campos.next(), campos.next()) else {
            continue;
        };
        if mnt == "/user" && dev.starts_with("/dev/") {
            return Some(dev.to_string());
        }
    }
    None
}

/// Se o papel atual é `host`, manda o sistema voltar para `device` antes de
/// subir o gadget. Aparelhos sem `usb-role-switch` (X55) já estão em device.
fn garantir_papel_device(env: &Ambiente) -> Result<(), String> {
    if papel_otg(env).as_deref() == Some("host") {
        rodar(&env.script("giochi-usb"), &["--device"])?;
    }
    Ok(())
}

fn aplicar_em(modo: ModoUsb, env: &Ambiente) -> Result<Vec<String>, String> {
    let atual = modo_atual_em(env);
    if atual == Some(modo) {
        return Ok(Vec::new());
    }
    let mut passos = Vec::new();

    if atual == Some(ModoUsb::Armazenamento) {
        rodar(&env.script("giochi-usbnet"), &["--ms-stop"])?;
        rodar(&env.initscript, &[])?;
        if !montado_em(&env.proc_mounts, "/user") {
            return Err(
                "saiu do armazenamento em massa, mas /user não voltou a ser montado".into(),
            );
        }
        passos.push("saiu do armazenamento em massa".into());
        // O `--ms-stop` do sistema já devolve o gadget em RNDIS (`start_gadget
        // rndis`); se foi isso que aconteceu, não reconstrói o gadget à toa
        // (o PC veria outra desconexão USB). Sem a confirmação pelo sysfs,
        // segue pelo caminho normal.
        if modo == ModoUsb::RedeRndis && modo_atual_em(env) == Some(ModoUsb::RedeRndis) {
            return Ok(passos);
        }
    }

    match modo {
        ModoUsb::RedeRndis => {
            garantir_papel_device(env)?;
            rodar(&env.script("giochi-usbnet"), &["--rndis"])?;
            passos.push("rede USB RNDIS".into());
        }
        ModoUsb::RedeEcm => {
            garantir_papel_device(env)?;
            rodar(&env.script("giochi-usbnet"), &["--ecm"])?;
            passos.push("rede USB ECM".into());
        }
        ModoUsb::Host => {
            if papel_otg(env).is_none() {
                return Err(
                    "este aparelho não alterna o papel USB (sem usb-role-switch) — Host não se aplica"
                        .into(),
                );
            }
            rodar(&env.script("giochi-usb"), &["--host"])?;
            passos.push("host OTG".into());
        }
        ModoUsb::Armazenamento => {
            let particao = particao_de_dados(env).ok_or_else(|| {
                "sem partição de dados em /user — não vou expor outro disco".to_string()
            })?;
            garantir_papel_device(env)?;
            rodar(&env.script("giochi-usbnet"), &["--ms", &particao])?;
            passos.push(format!("armazenamento em massa em {particao}"));
        }
        ModoUsb::Desligado => {
            rodar(&env.script("giochi-usbnet"), &["--stop"])?;
            passos.push("gadget USB desligado".into());
        }
    }
    Ok(passos)
}

fn aplicar_no_ambiente(modo: ModoUsb, env: &Ambiente) -> Result<(), String> {
    let atual = modo_atual_em(env);
    if atual == Some(modo) {
        return Ok(());
    }
    let entrando_massa = modo == ModoUsb::Armazenamento;
    if entrando_massa {
        crate::log::pausar_arquivo();
    }
    let resultado = aplicar_em(modo, env);
    if entrando_massa && resultado.is_err() {
        if !montado_em(&env.proc_mounts, "/user") {
            let _ = rodar(&env.initscript, &[]);
        }
        crate::log::retomar_arquivo();
    }
    if atual == Some(ModoUsb::Armazenamento)
        && montado_em(&env.proc_mounts, "/user")
        && !modo.desmonta_usuario()
    {
        crate::log::retomar_arquivo();
    }
    resultado.map(|_| ())
}

/// Aplica o modo escolhido em Config › Sistema usando os scripts do sistema.
pub fn aplicar(modo: ModoUsb) -> Result<(), String> {
    aplicar_no_ambiente(modo, &Ambiente::real())
}

/// Estado real da porta USB para a tela; `None` no PC, onde não há gadget.
pub fn modo_atual() -> Option<ModoUsb> {
    modo_atual_em(&Ambiente::real())
}

/// Modo inicial da sessão: lê a escolha salva, detecta o estado real e
/// reaplica no boot só quando os dois diferem.
///
/// `Armazenamento` nunca é reaplicado no boot: desmontaria `/user` antes de o
/// catálogo ser lido (e por isso também não é salvo).
pub fn preparar_inicial() -> ModoUsb {
    preparar_inicial_em(crate::preferencias::carregar_modo_usb(), &Ambiente::real())
}

fn preparar_inicial_em(salvo: Option<ModoUsb>, env: &Ambiente) -> ModoUsb {
    let atual = modo_atual_em(env);
    match salvo {
        Some(ModoUsb::Armazenamento) => {
            crate::log::registrar!(
                "usb: armazenamento em massa não é reaplicado no boot (desmonta /user); ficando em {}",
                atual.map(|m| m.id()).unwrap_or("modo padrão")
            );
            atual.unwrap_or_default()
        }
        Some(modo) if atual.is_some() && atual != Some(modo) => {
            match aplicar_no_ambiente(modo, env) {
                Ok(()) => {
                    crate::log::registrar!("usb: modo salvo {} aplicado no boot", modo.id());
                    modo
                }
                Err(e) => {
                    crate::log::registrar!(
                        "aviso: modo USB salvo {} não aplicado ({e})",
                        modo.id()
                    );
                    atual.unwrap_or_default()
                }
            }
        }
        Some(modo) => modo,
        None => atual.unwrap_or_default(),
    }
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
            "giochi-usb-{nome}-{}-{}",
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

    fn plantar_gadget(sys: &Path, funcao: &str) {
        let config = sys.join("kernel/config/usb_gadget/giochi/configs/c.1");
        fs::create_dir_all(&config).expect("configfs");
        fs::write(config.join(format!("{funcao}.usb0")), "").expect("função");
    }

    fn plantar_role(sys: &Path, papel: &str) {
        let dir = sys.join("class/usb_role/ff000000.usb-role-switch");
        fs::create_dir_all(&dir).expect("role dir");
        fs::write(dir.join("role"), format!("{papel}\n")).expect("role");
    }

    fn cenario(nome: &str) -> Cenario {
        let base = temp(nome);
        let bin = base.join("bin");
        let sys = base.join("sys");
        let mounts = base.join("mounts");
        let userdata = base.join("userdata");
        let initscript = base.join("S20userdata");
        let chamadas = base.join("chamadas.log");
        fs::create_dir_all(&bin).expect("bin");
        fs::create_dir_all(sys.join("class/udc/fcc00000.usb")).expect("udc");
        plantar_gadget(&sys, "rndis");
        fs::write(&mounts, "/dev/mmcblk1p3 /user exfat rw 0 0\n").expect("mounts");
        fs::write(&userdata, "device=/dev/mmcblk1p3\nmontado=1\n").expect("userdata");

        let log = chamadas.display().to_string().replace('\'', "'\\''");
        escrever_script(
            &bin.join("giochi-usb"),
            &format!("#!/bin/sh\necho \"giochi-usb $*\" >> '{log}'\nexit 0\n"),
        );
        escrever_script(
            &bin.join("giochi-usbnet"),
            &format!("#!/bin/sh\necho \"giochi-usbnet $*\" >> '{log}'\nexit 0\n"),
        );
        escrever_script(
            &initscript,
            &format!("#!/bin/sh\necho \"S20userdata\" >> '{log}'\nexit 0\n"),
        );

        let env = Ambiente {
            bin_override: Some(bin),
            sys,
            proc_mounts: mounts,
            userdata,
            initscript,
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

        fn limpar(&self) {
            let _ = fs::remove_file(&self.chamadas);
        }
    }

    impl Drop for Cenario {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.base);
        }
    }

    #[test]
    fn detecta_o_modo_pelo_sysfs() {
        let _trava = crate::gpu::travar_spawn();
        let c = cenario("detectar");
        assert_eq!(modo_atual_em(&c.env), Some(ModoUsb::RedeRndis));

        plantar_gadget(&c.env.sys, "ecm");
        let _ = fs::remove_file(c.env.sys.join(
            "kernel/config/usb_gadget/giochi/configs/c.1/rndis.usb0",
        ));
        assert_eq!(modo_atual_em(&c.env), Some(ModoUsb::RedeEcm));

        let config = c.env.sys.join("kernel/config/usb_gadget/giochi/configs/c.1");
        let _ = fs::remove_file(config.join("ecm.usb0"));
        plantar_gadget(&c.env.sys, "mass_storage");
        assert_eq!(modo_atual_em(&c.env), Some(ModoUsb::Armazenamento));

        plantar_role(&c.env.sys, "host");
        assert_eq!(modo_atual_em(&c.env), Some(ModoUsb::Host));

        fs::remove_dir_all(c.env.sys.join("kernel/config/usb_gadget")).expect("sem gadget");
        fs::remove_dir_all(c.env.sys.join("class/usb_role")).expect("sem role");
        assert_eq!(modo_atual_em(&c.env), Some(ModoUsb::Desligado));

        fs::remove_dir_all(c.env.sys.join("class/udc")).expect("sem udc");
        assert_eq!(modo_atual_em(&c.env), None, "PC sem UDC não tem modo USB");
    }

    #[test]
    fn modo_igual_ao_atual_nao_chama_script() {
        let _trava = crate::gpu::travar_spawn();
        let c = cenario("idempotente");
        aplicar_em(ModoUsb::RedeRndis, &c.env).expect("no-op");
        assert!(c.chamadas().is_empty(), "chamou: {:?}", c.chamadas());
    }

    #[test]
    fn comandos_de_cada_modo() {
        let _trava = crate::gpu::travar_spawn();
        let c = cenario("comandos");
        aplicar_em(ModoUsb::RedeEcm, &c.env).expect("ecm");
        assert_eq!(c.chamadas(), vec!["giochi-usbnet --ecm"]);

        c.limpar();
        aplicar_em(ModoUsb::Desligado, &c.env).expect("off");
        assert_eq!(c.chamadas(), vec!["giochi-usbnet --stop"]);

        c.limpar();
        aplicar_em(ModoUsb::Armazenamento, &c.env).expect("ms");
        assert_eq!(c.chamadas(), vec!["giochi-usbnet --ms /dev/mmcblk1p3"]);

        // Host precisa de role-switch; o X55 não tem — este cenário tem.
        let d = cenario("host");
        plantar_role(&d.env.sys, "device");
        aplicar_em(ModoUsb::Host, &d.env).expect("host");
        assert_eq!(d.chamadas(), vec!["giochi-usb --host"]);

        // Saindo do host, `--device` vem antes do gadget de rede.
        d.limpar();
        plantar_gadget(&d.env.sys, "rndis");
        plantar_role(&d.env.sys, "host");
        aplicar_em(ModoUsb::RedeRndis, &d.env).expect("volta rndis");
        assert_eq!(
            d.chamadas(),
            vec!["giochi-usb --device", "giochi-usbnet --rndis"]
        );
    }

    #[test]
    fn host_sem_role_switch_falha_com_mensagem() {
        let _trava = crate::gpu::travar_spawn();
        let c = cenario("sem-role");
        let err = aplicar_em(ModoUsb::Host, &c.env).expect_err("sem role switch não aplica");
        assert!(err.contains("usb-role-switch"), "veio: {err}");
        assert!(c.chamadas().is_empty(), "não podia chamar script: {:?}", c.chamadas());
    }

    #[test]
    fn sair_do_armazenamento_roda_ms_stop_e_remonta() {
        let _trava = crate::gpu::travar_spawn();
        let c = cenario("sair-ms");
        let config = c.env.sys.join("kernel/config/usb_gadget/giochi/configs/c.1");
        let _ = fs::remove_file(config.join("rndis.usb0"));
        plantar_gadget(&c.env.sys, "mass_storage");

        aplicar_em(ModoUsb::RedeRndis, &c.env).expect("volta rndis");
        assert_eq!(
            c.chamadas(),
            vec!["giochi-usbnet --ms-stop", "S20userdata", "giochi-usbnet --rndis"]
        );
    }

    #[test]
    fn sair_do_armazenamento_pulpa_o_rndis_que_ms_stop_ja_subiu() {
        let _trava = crate::gpu::travar_spawn();
        let c = cenario("sair-ms-ja-rndis");
        let config = c.env.sys.join("kernel/config/usb_gadget/giochi/configs/c.1");
        let _ = fs::remove_file(config.join("rndis.usb0"));
        plantar_gadget(&c.env.sys, "mass_storage");

        let log = c.chamadas.display().to_string().replace('\'', "'\\''");
        let ms = config.join("mass_storage.usb0").display().to_string();
        let rndis = config.join("rndis.usb0").display().to_string();
        escrever_script(
            &c.env.bin_override.as_ref().unwrap().join("giochi-usbnet"),
            &format!(
                "#!/bin/sh\necho \"giochi-usbnet $*\" >> '{log}'\n\
                 if [ \"$1\" = \"--ms-stop\" ]; then rm -f '{ms}'; : > '{rndis}'; fi\n\
                 exit 0\n"
            ),
        );

        aplicar_em(ModoUsb::RedeRndis, &c.env).expect("volta rndis");
        assert_eq!(
            c.chamadas(),
            vec!["giochi-usbnet --ms-stop", "S20userdata"],
            "o --ms-stop já subiu o RNDIS; não refaz o gadget"
        );
    }

    #[test]
    fn armazenamento_recusa_sem_particao_de_dados() {
        let _trava = crate::gpu::travar_spawn();
        let c = cenario("sem-particao");
        fs::remove_file(&c.env.userdata).expect("sem userdata");
        fs::write(&c.env.proc_mounts, "/dev/mmcblk1p2 / ext4 rw 0 0\n").expect("mounts");
        let err = aplicar_em(ModoUsb::Armazenamento, &c.env).expect_err("sem /user recusa");
        assert!(err.contains("partição"), "veio: {err}");
        assert!(c.chamadas().is_empty());
    }

    #[test]
    fn preparar_inicial_aplica_o_modo_salvo_quando_difere() {
        let _trava = crate::gpu::travar_spawn();
        let c = cenario("boot-difere");
        let modo = preparar_inicial_em(Some(ModoUsb::RedeEcm), &c.env);
        assert_eq!(modo, ModoUsb::RedeEcm);
        assert_eq!(c.chamadas(), vec!["giochi-usbnet --ecm"]);

        c.limpar();
        let igual = preparar_inicial_em(Some(ModoUsb::RedeRndis), &c.env);
        assert_eq!(igual, ModoUsb::RedeRndis);
        assert!(c.chamadas().is_empty(), "sem diferença não chama script");
    }

    #[test]
    fn preparar_inicial_nao_reaplica_mass_storage_nem_host_sem_role() {
        let _trava = crate::gpu::travar_spawn();
        let c = cenario("boot-especiais");
        assert_eq!(preparar_inicial_em(Some(ModoUsb::Armazenamento), &c.env), ModoUsb::RedeRndis);
        assert_eq!(preparar_inicial_em(Some(ModoUsb::Host), &c.env), ModoUsb::RedeRndis);
        assert!(c.chamadas().is_empty(), "chamou: {:?}", c.chamadas());
    }

    #[test]
    fn falha_do_script_traz_a_saida_do_sistema() {
        let _trava = crate::gpu::travar_spawn();
        let c = cenario("falha");
        escrever_script(
            &c.env.bin_override.as_ref().unwrap().join("giochi-usbnet"),
            "#!/bin/sh\necho 'ERRO do sistema' >&2\nexit 1\n",
        );
        let err = aplicar_em(ModoUsb::RedeEcm, &c.env).expect_err("script falhou");
        assert!(err.contains("ERRO do sistema"), "veio: {err}");
    }
}
