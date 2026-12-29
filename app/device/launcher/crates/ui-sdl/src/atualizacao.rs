//! Atualização do sistema (OTA) pelo launcher: chama o `/usr/bin/giochi-update`.
//!
//! ## O contrato com o Giochi System
//!
//! O aplicador mora no sistema, não aqui (`GIOCHI-SYSTEM/docs/atualizacao.md`
//! e `GIOCHI-APP#16`):
//!
//! | comando | o que faz |
//! | --- | --- |
//! | `giochi-update --status --json` | estado local, **sem rede** |
//! | `giochi-update --check --json` | consulta o canal; uma linha JSON |
//! | `giochi-update --baixar` | baixa e confere a imagem do último `--check` |
//! | `giochi-update --instalar` | confere o sha256, grava a imagem e reinicia |
//!
//! O launcher **não** reimplementa download nem gravação: só mostra o estado,
//! pede confirmação e chama o aplicador por caminho absoluto. A política do
//! sistema é `--auto` (boot e gancho do `giochi-net`) verifica e baixa sozinho;
//! instalar só com confirmação do usuário — que é o overlay `Overlay::Atualizacao`.
//!
//! ## Por que uma thread
//!
//! `--check` fala HTTPS e `--baixar` baixa dezenas de MB: rodar isso no laço de
//! desenho congelaria a interface. O padrão é o mesmo do [`crate::semfio`]: a
//! UI pede por um canal e recebe `Cmd` de volta pelo outro.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

use giochi_launcher_core::state::{Atualizacao, FaseAtualizacao};
use giochi_launcher_core::Cmd;

/// Caminho absoluto do aplicador do Giochi System.
pub const CAMINHO: &str = "/usr/bin/giochi-update";

/// Variável que sobrepõe o caminho (testes no PC com script falso).
pub const VAR_CAMINHO: &str = "GIOCHI_UPDATE_BIN";

/// Caminho efetivo do `giochi-update`.
pub fn caminho() -> PathBuf {
    match std::env::var(VAR_CAMINHO) {
        Ok(v) if !v.trim().is_empty() => PathBuf::from(v),
        _ => PathBuf::from(CAMINHO),
    }
}

/// Pedido da UI para o trabalhador.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pedido {
    /// Leitura local (`--status --json`), sem rede: é o que abre a tela rápido.
    Status,
    /// `--check --json` e, se houver versão nova não baixada, `--baixar`.
    Verificar,
    /// `--instalar` (só depois da confirmação no overlay).
    Instalar,
}

pub struct Atualizador {
    pedidos: Sender<Pedido>,
    respostas: Receiver<Cmd>,
}

impl Atualizador {
    pub fn novo() -> Self {
        let (tx_pedido, rx_pedido) = channel::<Pedido>();
        let (tx_cmd, rx_cmd) = channel::<Cmd>();
        let caminho = caminho();
        thread::Builder::new()
            .name("giochi-atualizacao".into())
            .spawn(move || trabalhador(rx_pedido, tx_cmd, caminho))
            .ok();
        Self {
            pedidos: tx_pedido,
            respostas: rx_cmd,
        }
    }

    pub fn pedir(&self, pedido: Pedido) {
        if self.pedidos.send(pedido).is_err() {
            crate::log::registrar!("aviso: thread de atualização não está viva");
        }
    }

    /// Comandos que chegaram desde o último quadro.
    pub fn colher(&self) -> Vec<Cmd> {
        self.respostas.try_iter().collect()
    }
}

fn trabalhador(pedidos: Receiver<Pedido>, respostas: Sender<Cmd>, caminho: PathBuf) {
    while let Ok(pedido) = pedidos.recv() {
        match pedido {
            Pedido::Status => {
                let estado = ler_estado(&caminho, &["--status", "--json"]);
                if respostas
                    .send(Cmd::AtualizacaoEstado { estado, abrir: false })
                    .is_err()
                {
                    break;
                }
            }
            Pedido::Verificar => {
                let mut estado = ler_estado(&caminho, &["--check", "--json"]);
                if estado.erro.is_none() && estado.disponivel && !estado.baixado {
                    let _ = respostas.send(Cmd::AtualizacaoFase(Some(FaseAtualizacao::Baixando)));
                    match baixar(&caminho) {
                        Ok(()) => {
                            let mut baixado = ler_estado(&caminho, &["--status", "--json"]);
                            if baixado.versao.is_empty() {
                                baixado.versao = estado.versao.clone();
                            }
                            if baixado.tamanho_bytes == 0 {
                                baixado.tamanho_bytes = estado.tamanho_bytes;
                            }
                            baixado.consultada = true;
                            estado = baixado;
                        }
                        Err(msg) => {
                            estado.erro = Some(msg);
                            estado.baixado = false;
                        }
                    }
                }
                if respostas
                    .send(Cmd::AtualizacaoEstado { estado, abrir: true })
                    .is_err()
                {
                    break;
                }
            }
            Pedido::Instalar => {
                let r = instalar(&caminho);
                if respostas.send(Cmd::AtualizacaoInstalada(r)).is_err() {
                    break;
                }
            }
        }
    }
}

fn rodar(caminho: &Path, args: &[&str]) -> Result<(i32, String, String), String> {
    let saida = Command::new(caminho)
        .args(args)
        .output()
        .map_err(|e| format!("{}: {e}", caminho.display()))?;
    Ok((
        saida.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&saida.stdout).into_owned(),
        String::from_utf8_lossy(&saida.stderr).into_owned(),
    ))
}

/// Lê o estado do aplicador; nunca falha — devolve `ausente` ou `erro`.
pub fn ler_estado(caminho: &Path, args: &[&str]) -> Atualizacao {
    if !caminho.is_file() {
        return Atualizacao {
            lida: true,
            ausente: true,
            ..Atualizacao::default()
        };
    }
    let consulta = args.contains(&"--check");
    match rodar(caminho, args) {
        Ok((_, stdout, _)) => match estado_de_json(&stdout, consulta) {
            Ok(e) => e,
            Err(e) => Atualizacao {
                lida: true,
                erro: Some(format!("resposta inválida do giochi-update: {e}")),
                ..Atualizacao::default()
            },
        },
        Err(e) => Atualizacao {
            lida: true,
            erro: Some(e),
            ..Atualizacao::default()
        },
    }
}

/// Interpreta a linha JSON do `--status`/`--check`.
///
/// `consulta` = o comando foi `--check` (o canal acabou de ser consultado, mesmo
/// que o JSON não traga `ultima_verificacao`).
pub fn estado_de_json(texto: &str, consulta: bool) -> Result<Atualizacao, String> {
    let linha = texto
        .lines()
        .rev()
        .find(|l| l.trim_start().starts_with('{'))
        .ok_or("sem JSON na saída")?;
    let v: serde_json::Value = serde_json::from_str(linha).map_err(|e| e.to_string())?;
    let ok = v.get("ok").and_then(|x| x.as_bool()).unwrap_or(false);
    let disponivel = v
        .get("disponivel")
        .and_then(|x| x.as_bool())
        .unwrap_or(false);
    let versao = v
        .get("versao")
        .and_then(|x| x.as_str())
        .unwrap_or_default()
        .to_string();
    let instalada = v
        .get("instalada")
        .and_then(|x| x.as_str())
        .unwrap_or_default()
        .to_string();
    let baixado = v
        .get("baixado")
        .and_then(|x| x.as_bool())
        .unwrap_or(false);
    let tamanho_bytes = v
        .get("tamanho_bytes")
        .and_then(|x| x.as_u64())
        .unwrap_or(0);
    let ultima = v
        .get("ultima_verificacao")
        .and_then(|x| x.as_str())
        .unwrap_or_default();
    let erro = if ok {
        None
    } else {
        Some(
            v.get("erro")
                .and_then(|x| x.as_str())
                .unwrap_or("consulta")
                .to_string(),
        )
    };
    Ok(Atualizacao {
        lida: true,
        consultada: consulta || disponivel || !ultima.is_empty(),
        ausente: false,
        disponivel,
        baixado,
        versao,
        instalada,
        tamanho_bytes,
        fase: None,
        erro,
    })
}

/// `--baixar`: baixa a imagem do último `--check`.
pub fn baixar(caminho: &Path) -> Result<(), String> {
    match rodar(caminho, &["--baixar"]) {
        Ok((0, _, _)) => Ok(()),
        Ok((code, stdout, stderr)) => Err(mensagem_de_erro(code, &stdout, &stderr)),
        Err(e) => Err(e),
    }
}

/// `--instalar`: confere o sha256, grava a imagem e reinicia.
///
/// `Ok` = o aplicador gravou e está reiniciando (o aparelho sai em seguida);
/// `Err` = a mensagem do stderr, para o toast.
pub fn instalar(caminho: &Path) -> Result<String, String> {
    match rodar(caminho, &["--instalar"]) {
        Ok((0, stdout, _)) => Ok(stdout),
        Ok((code, stdout, stderr)) => Err(mensagem_de_erro(code, &stdout, &stderr)),
        Err(e) => Err(e),
    }
}

fn mensagem_de_erro(code: i32, stdout: &str, stderr: &str) -> String {
    let bruto = if !stderr.trim().is_empty() {
        stderr.trim()
    } else if !stdout.trim().is_empty() {
        stdout.trim()
    } else {
        return format!("giochi-update saiu com código {code}");
    };
    let mut msg: String = bruto.chars().take(180).collect();
    if msg.len() < bruto.len() {
        msg.push('…');
    }
    msg
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(nome: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "giochi-atualizacao-{nome}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp");
        dir
    }

    fn script(caminho: &Path, corpo: &str) -> PathBuf {
        std::fs::write(caminho, corpo).expect("script");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(caminho, std::fs::Permissions::from_mode(0o755))
                .expect("+x");
        }
        caminho.to_path_buf()
    }

    #[test]
    fn status_sem_consulta_ainda_nao_e_em_dia() {
        let e = estado_de_json(
            r#"{"ok":true,"canal":"giochi-os","instalada":"0.1.6","disponivel":false,"versao":"","baixado":false,"arquivo":"","ultima_verificacao":""}"#,
            false,
        )
        .unwrap();
        assert!(e.lida);
        assert!(!e.consultada);
        assert_eq!(
            e.resumo(giochi_launcher_core::idioma::Idioma::En),
            "Check for updates"
        );
    }

    #[test]
    fn check_com_atualizacao_disponivel_e_baixada() {
        let e = estado_de_json(
            r#"{"ok":true,"canal":"giochi-os","instalada":"0.1.6","disponivel":true,"versao":"0.1.7","commit":"","tamanho_bytes":72277372,"baixado":true,"arquivo":"/user/.giochi/update/x.img.xz"}"#,
            true,
        )
        .unwrap();
        assert!(e.consultada && e.disponivel && e.baixado);
        assert_eq!(e.versao, "0.1.7");
        assert_eq!(e.tamanho_bytes, 72277372);
        assert!(e.erro.is_none());
        assert_eq!(
            e.resumo(giochi_launcher_core::idioma::Idioma::Pt),
            "Atualizar para 0.1.7"
        );
    }

    #[test]
    fn check_sem_internet_traz_o_codigo_do_erro() {
        let e = estado_de_json(
            r#"{"ok":false,"erro":"sem-internet","disponivel":false}"#,
            true,
        )
        .unwrap();
        assert_eq!(e.erro.as_deref(), Some("sem-internet"));
        assert!(!e.disponivel);
        assert!(e
            .erro_traduzido(giochi_launcher_core::idioma::Idioma::En)
            .to_lowercase()
            .contains("internet"));
    }

    #[test]
    fn relogio_errado_e_nomeado() {
        let e = estado_de_json(
            r#"{"ok":false,"erro":"relogio","disponivel":false}"#,
            true,
        )
        .unwrap();
        let msg = e.erro_traduzido(giochi_launcher_core::idioma::Idioma::Pt);
        assert!(msg.to_lowercase().contains("relógio"), "{msg}");
    }

    #[test]
    fn binario_ausente_e_dito_como_ausente() {
        let dir = temp("ausente");
        let e = ler_estado(&dir.join("nao-existe"), &["--status", "--json"]);
        assert!(e.ausente);
        assert!(e.lida);
        assert_eq!(
            e.resumo(giochi_launcher_core::idioma::Idioma::En),
            "Not available on this image"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn status_com_script_falso_le_o_json() {
        let _trava = crate::gpu::travar_spawn();
        let dir = temp("status");
        let s = script(
            &dir.join("giochi-update"),
            "#!/bin/sh\nprintf '%s\\n' '{\"ok\":true,\"canal\":\"giochi-os\",\"instalada\":\"0.1.7\",\"disponivel\":true,\"versao\":\"0.1.8\",\"baixado\":true,\"arquivo\":\"/x\",\"ultima_verificacao\":\"2026-12-27T19:58:32Z\"}'\n",
        );
        let e = ler_estado(&s, &["--status", "--json"]);
        assert!(e.consultada && e.disponivel && e.baixado);
        assert_eq!(e.versao, "0.1.8");
        assert_eq!(e.instalada, "0.1.7");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn instalar_ok_e_erro_conferem_a_saida() {
        let _trava = crate::gpu::travar_spawn();
        let dir = temp("instalar");
        let ok = script(&dir.join("ok"), "#!/bin/sh\necho gravando\n");
        assert!(instalar(&ok).is_ok());

        let falha = script(
            &dir.join("falha"),
            "#!/bin/sh\necho 'sha256 não confere' >&2\nexit 1\n",
        );
        let r = instalar(&falha);
        assert!(r.unwrap_err().contains("sha256"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn baixar_e_status_refletem_o_marcador() {
        let _trava = crate::gpu::travar_spawn();
        let dir = temp("baixar");
        let log = dir.join("chamadas");
        let marcador = dir.join("baixado");
        let s = script(
            &dir.join("giochi-update"),
            &format!(
                r#"#!/bin/sh
echo "$1" >> '{log}'
case "$1" in
  --check) printf '%s\n' '{{"ok":true,"instalada":"0.1.6","disponivel":true,"versao":"0.1.7","tamanho_bytes":100,"baixado":false}}' ;;
  --baixar) echo 1 > '{marcador}' ;;
  --status)
    if [ -f '{marcador}' ]; then
      printf '%s\n' '{{"ok":true,"instalada":"0.1.6","disponivel":true,"versao":"0.1.7","baixado":true,"ultima_verificacao":"2026-12-28T00:00:00Z"}}'
    else
      printf '%s\n' '{{"ok":true,"instalada":"0.1.6","disponivel":true,"versao":"0.1.7","baixado":false}}'
    fi ;;
esac
"#,
                log = log.display(),
                marcador = marcador.display()
            ),
        );
        let e = ler_estado(&s, &["--check", "--json"]);
        assert!(e.disponivel && !e.baixado);
        baixar(&s).expect("baixa");
        let e2 = ler_estado(&s, &["--status", "--json"]);
        assert!(e2.baixado);
        let chamadas = std::fs::read_to_string(&log).unwrap_or_default();
        assert!(chamadas.contains("--baixar"), "{chamadas}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn worker_verificar_baixa_sozinho_e_avisa_para_abrir() {
        let _trava = crate::gpu::travar_spawn();
        let dir = temp("worker");
        let marcador = dir.join("baixado");
        let s = script(
            &dir.join("giochi-update"),
            &format!(
                r#"#!/bin/sh
case "$1" in
  --check) printf '%s\n' '{{"ok":true,"instalada":"0.1.6","disponivel":true,"versao":"0.1.7","tamanho_bytes":100,"baixado":false}}' ;;
  --baixar) echo 1 > '{marcador}' ;;
  --status)
    if [ -f '{marcador}' ]; then
      printf '%s\n' '{{"ok":true,"instalada":"0.1.6","disponivel":true,"versao":"0.1.7","baixado":true,"ultima_verificacao":"2026-12-28T00:00:00Z"}}'
    else
      printf '%s\n' '{{"ok":true,"instalada":"0.1.6","disponivel":true,"versao":"0.1.7","baixado":false}}'
    fi ;;
esac
"#,
                marcador = marcador.display()
            ),
        );
        let (tx_p, rx_p) = channel::<Pedido>();
        let (tx_c, rx_c) = channel::<Cmd>();
        let s2 = s.clone();
        thread::spawn(move || trabalhador(rx_p, tx_c, s2));
        tx_p.send(Pedido::Verificar).expect("pedido");
        let mut viu_baixando = false;
        let mut final_estado = None;
        for _ in 0..10 {
            match rx_c.recv_timeout(std::time::Duration::from_secs(5)) {
                Ok(Cmd::AtualizacaoFase(Some(FaseAtualizacao::Baixando))) => viu_baixando = true,
                Ok(Cmd::AtualizacaoEstado { estado, abrir }) => {
                    final_estado = Some((estado, abrir));
                    break;
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        assert!(viu_baixando, "a fase de download devia aparecer");
        let (estado, abrir) = final_estado.expect("resultado");
        assert!(abrir);
        assert!(estado.disponivel && estado.baixado);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
