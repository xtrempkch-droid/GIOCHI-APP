//! Emuladores instalados em `/user` viram cartões na aba Apps.
//!
//! ## Por que isto existe
//!
//! O `giochi-store emuladores` / `aparelho.sh emulador` baixa RetroArch,
//! PPSSPP e os cores para `/user/retroarch` e `/user/ppsspp` — fora de
//! `/user/apps`, que é onde o launcher varre os cartões. Sem esta ponte o
//! emulador fica instalado, funciona por SSH, e **não aparece em lugar nenhum
//! na interface**: "não achei o ícone" e "não está instalado" viram o mesmo
//! sintoma.
//!
//! O padrão é o mesmo do [`crate::portmaster`]: o launcher materializa em
//! `/user/apps/<id>/` um cartão com `metadata.json` (`kind: app`,
//! `entrypoint: bin/<id>`), o executável, e aqui também a **capa** (`capa.png`,
//! 320×320) — o ícone que a aba Apps desenha veio daí.
//!
//! ## Créditos
//!
//! RetroArch, PPSSPP e os cores são de terceiros (GPL/MPL), não deste
//! repositório. Eles moram em `/user` justamente por isso: a imagem assinada
//! só aceita licença permissiva. O crédito vai no `metadata.json`
//! (`developer`/`license`/`licenseUrl`) e no comentário do script do cartão.
//! Os ícones em `assets/emuladores/` são desenho original do projeto
//! (`scripts/gerar-capas-emuladores.mjs`), não logos de terceiros.
//!
//! ## O que este módulo **não** faz
//!
//! - Não baixa nem instala emulador: quem instala é o programa de PC
//!   (`giochi-store emuladores`, `aparelho.sh emulador`, o painel).
//! - Não toca em diretório de `/user/apps` que não tenha a marca [`MARCA`].
//! - Não configura mapeamento de controle: isso é dos wrappers do sistema
//!   (`giochi-retro --controle`, `giochi-psp --controle`, `giochi-ds
//!   --instalar`), que o script do cartão chama antes de abrir.

use std::fs;
use std::path::{Path, PathBuf};

/// Onde o runtime do RetroArch mora (fora da imagem assinada).
pub const RAIZ_RETROARCH: &str = "/user/retroarch";
/// Onde o PPSSPP mora.
pub const RAIZ_PSP: &str = "/user/ppsspp";

/// Marca do diretório criado por este módulo. Só o que tem esta marca é podado.
const MARCA: &str = ".giochi-emulador";

/// Raiz do RetroArch, com sobreposição por ambiente (`GIOCHI_RETROARCH_DIR`).
pub fn raiz_retroarch() -> PathBuf {
    std::env::var_os("GIOCHI_RETROARCH_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(RAIZ_RETROARCH))
}

/// Raiz do PPSSPP, com sobreposição por ambiente (`GIOCHI_PSP_DIR`).
pub fn raiz_psp() -> PathBuf {
    std::env::var_os("GIOCHI_PSP_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(RAIZ_PSP))
}

/// O que fazer com o cartão (o "tipo" de emulador).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    /// Abre o menu do RetroArch (sem core).
    Retroarch,
    /// Abre o RetroArch com um core carregado.
    Core { arquivo: &'static str },
    /// Abre o menu do PPSSPP.
    Ppsspp,
}

/// Um emulador instalado (ou um core do RetroArch) que vira cartão.
#[derive(Debug, Clone, Copy)]
pub struct Emulador {
    pub id: &'static str,
    pub titulo: &'static str,
    pub developer: &'static str,
    pub version: &'static str,
    pub license: &'static str,
    pub license_url: &'static str,
    pub runtime: &'static str,
    pub tipo: Tipo,
    pub capa: &'static [u8],
}

impl Emulador {
    /// Caminho do arquivo do core em `/user/retroarch/cores`, quando é um core.
    pub fn arquivo_core(&self) -> Option<&'static str> {
        match self.tipo {
            Tipo::Core { arquivo } => Some(arquivo),
            _ => None,
        }
    }

    /// Onde o runtime deste emulador mora, para o comentário do script.
    fn raiz_hint(&self) -> &'static str {
        match self.tipo {
            Tipo::Ppsspp => RAIZ_PSP,
            _ => RAIZ_RETROARCH,
        }
    }
}

const RETROARCH: Emulador = Emulador {
    id: "retroarch",
    titulo: "RetroArch",
    developer: "libretro",
    version: "1.22.2-r5",
    license: "GPL-3.0-or-later",
    license_url: "https://github.com/libretro/RetroArch",
    runtime: "retroarch",
    tipo: Tipo::Retroarch,
    capa: include_bytes!("../assets/emuladores/retroarch.png"),
};

const PPSSPP: Emulador = Emulador {
    id: "ppsspp",
    titulo: "PPSSPP",
    developer: "hrydgard",
    version: "2.0.1",
    license: "GPL-2.0-or-later",
    license_url: "https://github.com/hrydgard/ppsspp",
    runtime: "native",
    tipo: Tipo::Ppsspp,
    capa: include_bytes!("../assets/emuladores/ppsspp.png"),
};

const CORES: &[Emulador] = &[
    Emulador {
        id: "n64",
        titulo: "Nintendo 64",
        developer: "libretro (parallel-n64)",
        version: "2026.12.20",
        license: "GPL-2.0-or-later",
        license_url: "https://github.com/libretro/parallel-n64",
        runtime: "retroarch",
        tipo: Tipo::Core {
            arquivo: "parallel_n64_gles_libretro.so",
        },
        capa: include_bytes!("../assets/emuladores/n64.png"),
    },
    Emulador {
        id: "nds",
        titulo: "Nintendo DS",
        developer: "libretro (melonDS)",
        version: "2026.12.20",
        license: "GPL-3.0-or-later",
        license_url: "https://github.com/libretro/melonDS",
        runtime: "retroarch",
        tipo: Tipo::Core {
            arquivo: "melonds_libretro.so",
        },
        capa: include_bytes!("../assets/emuladores/nds.png"),
    },
    Emulador {
        id: "nes",
        titulo: "NES",
        developer: "libretro (FCEUmm)",
        version: "2026.12.20",
        license: "GPL-2.0",
        license_url: "https://github.com/libretro/libretro-fceumm",
        runtime: "retroarch",
        tipo: Tipo::Core {
            arquivo: "fceumm_libretro.so",
        },
        capa: include_bytes!("../assets/emuladores/nes.png"),
    },
    Emulador {
        id: "gba",
        titulo: "Game Boy Advance",
        developer: "libretro (mGBA)",
        version: "2026.12.20",
        license: "MPL-2.0",
        license_url: "https://github.com/libretro/mgba",
        runtime: "retroarch",
        tipo: Tipo::Core {
            arquivo: "mgba_libretro.so",
        },
        capa: include_bytes!("../assets/emuladores/gba.png"),
    },
    Emulador {
        id: "megadrive",
        titulo: "Mega Drive",
        developer: "libretro (Genesis Plus GX)",
        version: "2026.12.20",
        license: "LicenseRef-Genesis-Plus-GX-noncommercial",
        license_url: "https://github.com/libretro/genesis-plus-gx/blob/master/LICENSE.txt",
        runtime: "retroarch",
        tipo: Tipo::Core {
            arquivo: "genesis_plus_gx_libretro.so",
        },
        capa: include_bytes!("../assets/emuladores/megadrive.png"),
    },
    Emulador {
        id: "dc",
        titulo: "Dreamcast",
        developer: "libretro (Flycast GLES3)",
        version: "r1",
        license: "GPL-2.0",
        license_url: "https://github.com/libretro/parallel-dc",
        runtime: "retroarch",
        tipo: Tipo::Core {
            arquivo: "flycast_gles_libretro.so",
        },
        capa: include_bytes!("../assets/emuladores/dc.png"),
    },
    Emulador {
        id: "scummvm",
        titulo: "ScummVM",
        developer: "libretro (ScummVM)",
        version: "2026.12.22",
        license: "GPL-3.0-or-later",
        license_url: "https://github.com/libretro/scummvm",
        runtime: "retroarch",
        tipo: Tipo::Core {
            arquivo: "scummvm_libretro.so",
        },
        capa: include_bytes!("../assets/emuladores/scummvm.png"),
    },
    Emulador {
        id: "ps2",
        titulo: "PlayStation 2",
        developer: "libretro (LRPS2/PCSX2)",
        version: "2026.12.22",
        license: "GPL-3.0-or-later",
        license_url: "https://github.com/libretro/pcsx2",
        runtime: "retroarch",
        tipo: Tipo::Core {
            arquivo: "pcsx2_libretro.so",
        },
        capa: include_bytes!("../assets/emuladores/ps2.png"),
    },
    Emulador {
        id: "3ds",
        titulo: "Nintendo 3DS",
        developer: "Azahar (build Giochi System)",
        version: "2128.0-alpha1",
        license: "GPL-3.0",
        license_url: "https://github.com/azahar-emu/azahar",
        runtime: "retroarch",
        tipo: Tipo::Core {
            arquivo: "azahar_libretro.so",
        },
        capa: include_bytes!("../assets/emuladores/3ds.png"),
    },
];

/// Os emuladores efetivamente instalados, na ordem do catálogo.
///
/// Um core só aparece se **o RetroArch e o core** existirem: o cartão do core
/// abre o RetroArch com `-L`, e um cartão que aponta para um runtime ausente
/// é o "cartão que aparece e não abre" que a detecção existe para evitar.
pub fn instalados(raiz_retroarch: &Path, raiz_psp: &Path) -> Vec<Emulador> {
    let mut v = Vec::new();
    let tem_retroarch = raiz_retroarch.join("bin").join("retroarch").is_file();
    if tem_retroarch {
        v.push(RETROARCH);
    }
    if raiz_psp.join("bin").join("PPSSPPSDL").is_file() {
        v.push(PPSSPP);
    }
    if tem_retroarch {
        for core in CORES {
            if let Some(arquivo) = core.arquivo_core() {
                if raiz_retroarch.join("cores").join(arquivo).is_file() {
                    v.push(*core);
                }
            }
        }
    }
    v
}

/// Raízes que a assinatura barata do catálogo precisa observar.
///
/// O launcher revisa o catálogo a cada 2 s comparando `mtime` + contagem de
/// entradas das raízes. Se o emulador for instalado ou removido com o launcher
/// aberto, tem de haver uma raiz observada cuja assinatura mude — senão o
/// cartão só apareceria no próximo boot.
pub fn raizes_de_origem() -> Vec<String> {
    let retroarch = raiz_retroarch();
    let psp = raiz_psp();
    let mut v = vec![
        retroarch.to_string_lossy().into_owned(),
        retroarch.join("bin").to_string_lossy().into_owned(),
        retroarch.join("cores").to_string_lossy().into_owned(),
        psp.to_string_lossy().into_owned(),
        psp.join("bin").to_string_lossy().into_owned(),
    ];
    v.dedup();
    v
}

/// O que a sincronização fez, para o log e para os testes.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Relatorio {
    pub raiz_retroarch: String,
    pub raiz_psp: String,
    /// `false` quando nenhuma das duas raízes de emulador existe.
    pub existe: bool,
    pub emuladores: usize,
    pub criados: usize,
    pub atualizados: usize,
    pub iguais: usize,
    pub removidos: usize,
    pub avisos: Vec<String>,
}

impl Relatorio {
    /// Uma linha para o log, ou `None` quando não há emulador nem o que dizer.
    pub fn resumo(&self) -> Option<String> {
        if self.emuladores == 0 && self.removidos == 0 {
            return None;
        }
        Some(format!(
            "emuladores: {} instalado(s) em {} e {} — {} cartão(ões) ({} novo(s), {} atualizado(s), {} igual(es), {} removido(s))",
            self.emuladores,
            self.raiz_retroarch,
            self.raiz_psp,
            self.emuladores,
            self.criados,
            self.atualizados,
            self.iguais,
            self.removidos
        ))
    }
}

/// Sincroniza `/user/retroarch` + `/user/ppsspp` → cartões em `/user/apps`.
///
/// Nunca falha a abertura: o pior caso é um emulador que não aparece, com um
/// `aviso:` dizendo por quê.
pub fn sincronizar(raiz_retroarch: &Path, raiz_psp: &Path, apps: &Path) -> Relatorio {
    let mut rel = Relatorio {
        raiz_retroarch: raiz_retroarch.display().to_string(),
        raiz_psp: raiz_psp.display().to_string(),
        existe: raiz_retroarch.is_dir() || raiz_psp.is_dir(),
        ..Relatorio::default()
    };

    let emuladores = instalados(raiz_retroarch, raiz_psp);
    rel.emuladores = emuladores.len();
    let mut vivos: Vec<String> = Vec::new();
    for emu in &emuladores {
        vivos.push(emu.id.to_string());
        sincronizar_cartao(apps, emu, &mut rel);
    }

    // Se os dois emuladores foram removidos de `/user`, os cartões antigos
    // também têm de sair — por isso a poda roda mesmo com `existe == false`.
    podar(apps, &vivos, &mut rel);
    rel
}

fn sincronizar_cartao(apps: &Path, emu: &Emulador, rel: &mut Relatorio) {
    let dir = apps.join(emu.id);
    let marca = dir.join(MARCA);
    if dir.exists() && !marca.exists() {
        rel.avisos.push(format!(
            "{} já existe e não veio dos emuladores; pulando {}",
            dir.display(),
            emu.id
        ));
        return;
    }
    if let Ok(anterior) = fs::read_to_string(&marca) {
        if anterior.trim() != emu.id {
            rel.avisos.push(format!(
                "{} pertence a {} (marca); pulando {}",
                dir.display(),
                anterior.trim(),
                emu.id
            ));
            return;
        }
    }

    let bin = dir.join("bin").join(emu.id);
    let metadados = dir.join("metadata.json");
    let capa = dir.join("capa.png");
    let existia = metadados.is_file();
    let mut mudou = false;

    match escrever(&bin, &script_de(emu)) {
        Ok(m) => mudou |= m,
        Err(e) => {
            rel.avisos
                .push(format!("não consegui escrever {}: {e}", bin.display()));
            return;
        }
    }
    if let Err(e) = dar_execucao(&bin) {
        rel.avisos
            .push(format!("não consegui dar +x em {}: {e}", bin.display()));
    }
    if let Some(cfg) = overlay_de(emu) {
        let caminho = dir.join("emulador.cfg");
        match escrever(&caminho, cfg) {
            Ok(m) => mudou |= m,
            Err(e) => {
                rel.avisos.push(format!(
                    "não consegui escrever {}: {e}",
                    caminho.display()
                ));
            }
        }
    }
    match escrever(&metadados, &metadata_de(emu)) {
        Ok(m) => mudou |= m,
        Err(e) => {
            rel.avisos
                .push(format!("não consegui escrever {}: {e}", metadados.display()));
            return;
        }
    }
    match escrever_bytes(&capa, emu.capa) {
        Ok(m) => mudou |= m,
        Err(e) => {
            rel.avisos
                .push(format!("não consegui escrever {}: {e}", capa.display()));
        }
    }
    // A marca vai por último: se algo falhar no meio, sobra um diretório sem
    // marca, que a poda nunca apaga e o launcher ignora se o metadata faltar.
    match escrever(&marca, &format!("{}\n", emu.id)) {
        Ok(m) => mudou |= m,
        Err(e) => {
            rel.avisos
                .push(format!("não consegui escrever {}: {e}", marca.display()));
            return;
        }
    }

    if mudou {
        if existia {
            rel.atualizados += 1;
        } else {
            rel.criados += 1;
        }
    } else {
        rel.iguais += 1;
    }
}

/// Script do cartão: abre o emulador **com a rotação e o controle do Giochi**.
///
/// RetroArch e cores usam `gl` + `gl_sdl` (overlay `emulador.cfg`): o pacote
/// vem com `video_driver = "glcore"`, que não passa pelo SDL2 e por isso não
/// herda o patch de rotação do KMSDRM desta imagem — no X55 o menu sai em
/// 720×540 retrato (medido em `GIOCHI-SYSTEM/docs/retroarch.md` §5-A). O
/// `--appendconfig` do RetroArch aceita vários arquivos separados por `|`, e o
/// dispatcher `/usr/bin/retroarch` injeta o cfg base antes dos nossos
/// argumentos; o último `--appendconfig` vence, então repetimos o base junto
/// com o overlay.
fn script_de(emu: &Emulador) -> String {
    match emu.tipo {
        Tipo::Retroarch => script_retroarch(emu, "--menu"),
        Tipo::Core { arquivo } => {
            script_retroarch(emu, &format!("-L \"$RAIZ/cores/{arquivo}\" --menu"))
        }
        Tipo::Ppsspp => script_ppsspp(emu),
    }
}

fn script_retroarch(emu: &Emulador, alvo: &str) -> String {
    let titulo = emu.titulo.replace(['\n', '\r'], " ");
    format!(
        r#"#!/bin/sh
# Gerado pelo launcher do Giochi — {titulo} (emulador de terceiros).
#
# CRÉDITOS: {titulo} é obra de {developer} ({license_url}), licença {license}.
# O runtime mora em {raiz_hint}; ele é GPL/MPL e por isso não vai na imagem
# assinada da Giochi. Este cartão só o chama.
#
# Não edite: este arquivo é reescrito quando a instalação muda.
RAIZ="${{GIOCHI_RETROARCH_DIR:-/user/retroarch}}"
CFG="${{GIOCHI_RETROARCH_CFG:-$RAIZ/bin/retroarch.cfg}}"
AQUI=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
APP_DIR=$(CDPATH= cd -- "$AQUI/.." && pwd)
OVERLAY="$APP_DIR/emulador.cfg"
export HOME="${{GIOCHI_RETROARCH_HOME:-$RAIZ}}"
if [ -z "${{SDL_GAMECONTROLLERCONFIG:-}}" ]; then
    DB="${{GIOCHI_GAMECONTROLLER_DB:-/etc/giochi/gamecontrollerdb.txt}}"
    if [ -f "$DB" ]; then
        SDL_GAMECONTROLLERCONFIG=$(grep -v '^[[:space:]]*#' "$DB" | grep -v '^[[:space:]]*$')
        export SDL_GAMECONTROLLERCONFIG
    fi
fi
CAIXA="${{GIOCHI_RETROARCH_ESTADO:-/user/.giochi}}"
mkdir -p "$CAIXA" 2>/dev/null || true
SHIM="${{GIOCHI_RETROARCH_SHIM:-/usr/bin/retroarch}}"
APPEND="$CFG"
[ -f "$OVERLAY" ] && APPEND="$CFG|$OVERLAY"
# Reaplica o mapa do controle no cfg antes de abrir (o índice do pad muda
# quando um controle é conectado; o wrapper do sistema sabe reescrever).
giochi-retro --controle >/dev/null 2>&1 || true
exec "$SHIM" --appendconfig "$APPEND" --verbose --log-file="$CAIXA/retroarch.log" {alvo}
"#,
        titulo = titulo,
        developer = emu.developer,
        license_url = emu.license_url,
        license = emu.license,
        raiz_hint = emu.raiz_hint(),
        alvo = alvo,
    )
}

fn script_ppsspp(emu: &Emulador) -> String {
    let titulo = emu.titulo.replace(['\n', '\r'], " ");
    format!(
        r#"#!/bin/sh
# Gerado pelo launcher do Giochi — {titulo} (emulador de terceiros).
#
# CRÉDITOS: {titulo} é obra de {developer} ({license_url}), licença {license}.
# O runtime mora em {raiz_hint}; ele é GPL e por isso não vai na imagem
# assinada da Giochi. Este cartão só o chama.
#
# Não edite: este arquivo é reescrito quando a instalação muda.
RAIZ="${{GIOCHI_PSP_DIR:-/user/ppsspp}}"
BIN="$RAIZ/bin/PPSSPPSDL"
CFG_DIR="$RAIZ/.config/ppsspp"
PSP_INI="$CFG_DIR/PSP/SYSTEM/ppsspp.ini"
ROTACAO_ARQ="${{GIOCHI_ROTACAO_ARQ:-/etc/giochi/rotacao}}"
SDL_DB="${{GIOCHI_GAMECONTROLLER_DB:-/etc/giochi/gamecontrollerdb.txt}}"
export HOME="$RAIZ"
# O PPSSPP resolve assets por caminho relativo (`assets/font_atlas.zim`):
# fora de `$RAIZ` ele abre o menu sem glifos.
cd "$RAIZ" || exit 1
if [ -d "$RAIZ/lib" ]; then
    LD_LIBRARY_PATH="$RAIZ/lib${{LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}}"
    export LD_LIBRARY_PATH
fi
if [ -z "${{SDL_GAMECONTROLLERCONFIG:-}}" ] && [ -f "$SDL_DB" ]; then
    SDL_GAMECONTROLLERCONFIG=$(grep -v '^[[:space:]]*#' "$SDL_DB" | grep -v '^[[:space:]]*$')
    export SDL_GAMECONTROLLERCONFIG
fi
# O PPSSPP apresenta por `eglSwapBuffers` direto (fora do patch de rotação do
# SDL3), então quem gira é `InternalScreenRotation`, lido do hardware em
# `/etc/giochi/rotacao` (`painel_graus`, não `graus`).
_graus=""
if [ -f "$ROTACAO_ARQ" ]; then
    _graus=$(sed -n 's/^painel_graus=//p' "$ROTACAO_ARQ" 2>/dev/null | head -n 1 | tr -d ' \r')
    [ -n "$_graus" ] || _graus=$(sed -n 's/^graus=//p' "$ROTACAO_ARQ" 2>/dev/null | head -n 1 | tr -d ' \r')
fi
if [ -n "$_graus" ]; then
    if [ "$_graus" = "0" ]; then
        _rot=1
    else
        case "$_graus" in
            90|270) _rot=2 ;;
            180)    _rot=3 ;;
            *)      _rot=2 ;;
        esac
    fi
    mkdir -p "$(dirname "$PSP_INI")" 2>/dev/null
    [ -f "$PSP_INI" ] || : > "$PSP_INI"
    for _sec in Landscape Portrait; do
        if ! grep -q "^\[DisplayLayout\.$_sec\]" "$PSP_INI" 2>/dev/null; then
            printf '\n[DisplayLayout.%s]\nInternalScreenRotation = %s\nDisplayOffsetX = 0.500000\nDisplayOffsetY = 0.500000\nDisplayStretch = False\nRotateControlsWithScreen = False\n' \
                "$_sec" "$_rot" >> "$PSP_INI"
        else
            sed -i "/^\[DisplayLayout\.$_sec\]/,/^\[/{{ 
                s/^InternalScreenRotation = .*/InternalScreenRotation = $_rot/
                s/^DisplayOffsetX = .*/DisplayOffsetX = 0.500000/
                s/^DisplayOffsetY = .*/DisplayOffsetY = 0.500000/
                s/^DisplayStretch = .*/DisplayStretch = False/
                s/^RotateControlsWithScreen = .*/RotateControlsWithScreen = False/
            }}" "$PSP_INI"
            for _kv in "InternalScreenRotation = $_rot" "DisplayOffsetX = 0.500000" \
                       "DisplayOffsetY = 0.500000" "DisplayStretch = False" \
                       "RotateControlsWithScreen = False"; do
                _k=${{_kv%% =*}}
                if ! sed -n "/^\[DisplayLayout\.$_sec\]/,/^\[/p" "$PSP_INI" | grep -q "^$_k ="; then
                    sed -i "/^\[DisplayLayout\.$_sec\]/a $_kv" "$PSP_INI"
                fi
            done
        fi
    done
fi
# O SDL3 giraria o buffer por fora do eglSwapBuffers e a tela fica preta.
SDL_VIDEO_KMSDRM_ROTATE=0
export SDL_VIDEO_KMSDRM_ROTATE
giochi-psp --controle >/dev/null 2>&1 || true
CAIXA="${{GIOCHI_PSP_ESTADO:-/user/.giochi}}"
LOG="$CAIXA/ppsspp.log"
if mkdir -p "$CAIXA" 2>/dev/null; then
    printf '\n=== %s launcher: abrindo o menu do PPSSPP ===\n' "$(date -u '+%Y-%m-%dT%H:%M:%SZ')" >>"$LOG" 2>/dev/null || true
    exec "$BIN" >>"$LOG" 2>&1
fi
exec "$BIN"
"#,
        titulo = titulo,
        developer = emu.developer,
        license_url = emu.license_url,
        license = emu.license,
        raiz_hint = emu.raiz_hint(),
    )
}

fn overlay_de(emu: &Emulador) -> Option<&'static str> {
    match emu.tipo {
        Tipo::Retroarch | Tipo::Core { .. } => Some(
            "# Overlay gerado pelo launcher do Giochi para o cartão do emulador.\n\
             #\n\
             # O cfg do pacote usa `glcore`, que não passa pelo SDL2 e por isso\n\
             # não herda o patch de rotação do KMSDRM desta imagem — no X55 o\n\
             # menu do RetroArch sai em 720x540 retrato. `gl` + `gl_sdl` usa o\n\
             # SDL2 e gira 270° (medido em GIOCHI-SYSTEM/docs/retroarch.md §5-A).\n\
             #\n\
             # O RetroArch aceita vários arquivos em `--appendconfig` separados\n\
             # por `|`; o script acrescenta este depois do cfg base.\n\
             video_driver = \"gl\"\n\
             video_context_driver = \"gl_sdl\"\n",
        ),
        Tipo::Ppsspp => None,
    }
}

fn metadata_de(emu: &Emulador) -> String {
    let json = serde_json::json!({
        "title": emu.titulo,
        "slug": emu.id,
        "developer": emu.developer,
        "version": emu.version,
        "arch": "aarch64",
        "runtime": emu.runtime,
        "entrypoint": format!("bin/{}", emu.id),
        "kind": "app",
        "category": "Emulador",
        "license": emu.license,
        "licenseUrl": emu.license_url,
    });
    let mut texto = serde_json::to_string_pretty(&json).unwrap_or_default();
    texto.push('\n');
    texto
}

fn escrever(caminho: &Path, conteudo: &str) -> Result<bool, String> {
    if let Ok(atual) = fs::read_to_string(caminho) {
        if atual == conteudo {
            return Ok(false);
        }
    }
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).map_err(|e| e.to_string())?;
    }
    fs::write(caminho, conteudo).map_err(|e| e.to_string())?;
    Ok(true)
}

fn escrever_bytes(caminho: &Path, conteudo: &[u8]) -> Result<bool, String> {
    if let Ok(atual) = fs::read(caminho) {
        if atual == conteudo {
            return Ok(false);
        }
    }
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).map_err(|e| e.to_string())?;
    }
    fs::write(caminho, conteudo).map_err(|e| e.to_string())?;
    Ok(true)
}

#[cfg(unix)]
fn dar_execucao(caminho: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let atual = fs::metadata(caminho).map_err(|e| e.to_string())?.permissions();
    let modo = atual.mode() & 0o777;
    if modo != 0o755 {
        fs::set_permissions(caminho, fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn podar(raiz_apps: &Path, vivos: &[String], rel: &mut Relatorio) {
    let Ok(entradas) = fs::read_dir(raiz_apps) else {
        return;
    };
    let mut itens: Vec<PathBuf> = entradas.flatten().map(|e| e.path()).collect();
    itens.sort();
    for dir in itens {
        if !dir.is_dir() {
            continue;
        }
        let Ok(marca) = fs::read_to_string(dir.join(MARCA)) else {
            continue;
        };
        let id = marca.trim();
        if vivos.iter().any(|v| v == id) {
            continue;
        }
        match fs::remove_dir_all(&dir) {
            Ok(()) => rel.removidos += 1,
            Err(e) => rel
                .avisos
                .push(format!("não consegui remover {}: {e}", dir.display())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(nome: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "giochi-emuladores-{nome}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp");
        dir
    }

    fn plantar_retroarch(raiz: &Path) {
        let bin = raiz.join("bin");
        fs::create_dir_all(&bin).expect("bin");
        fs::write(bin.join("retroarch"), "#!/bin/sh\n").expect("retroarch");
        fs::write(bin.join("retroarch.cfg"), "video_driver = \"glcore\"\n").expect("cfg");
    }

    fn plantar_core(raiz: &Path, arquivo: &str) {
        let cores = raiz.join("cores");
        fs::create_dir_all(&cores).expect("cores");
        fs::write(cores.join(arquivo), b"ELF").expect("core");
    }

    fn plantar_ppsspp(raiz: &Path) {
        let bin = raiz.join("bin");
        fs::create_dir_all(&bin).expect("bin");
        fs::write(bin.join("PPSSPPSDL"), "#!/bin/sh\n").expect("ppsspp");
        fs::create_dir_all(raiz.join("lib")).expect("lib");
        fs::create_dir_all(raiz.join("assets")).expect("assets");
        fs::write(raiz.join("assets/roboto.ttf"), b"f").expect("fonte");
    }

    #[test]
    fn so_aparece_o_que_esta_instalado_e_core_depende_do_retroarch() {
        let base = temp("instalados");
        let ra = base.join("retroarch");
        let psp = base.join("ppsspp");
        plantar_core(&ra, "mgba_libretro.so");
        assert_eq!(
            instalados(&ra, &psp)
                .iter()
                .map(|e| e.id)
                .collect::<Vec<_>>(),
            Vec::<&str>::new(),
            "core sem RetroArch não vira cartão: abriria o runtime ausente"
        );

        plantar_retroarch(&ra);
        plantar_ppsspp(&psp);
        plantar_core(&ra, "mgba_libretro.so");
        plantar_core(&ra, "parallel_n64_gles_libretro.so");

        let ids: Vec<&str> = instalados(&ra, &psp).iter().map(|e| e.id).collect();
        assert_eq!(ids, ["retroarch", "ppsspp", "n64", "gba"]);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn sincronizar_cria_cartoes_com_capa_metadata_e_execucao() {
        let base = temp("cria");
        let ra = base.join("retroarch");
        let psp = base.join("ppsspp");
        let apps = base.join("apps");
        plantar_retroarch(&ra);
        plantar_ppsspp(&psp);
        plantar_core(&ra, "fceumm_libretro.so");

        let rel = sincronizar(&ra, &psp, &apps);

        assert_eq!(rel.emuladores, 3, "{rel:?}");
        assert_eq!(rel.criados, 3, "{rel:?}");
        assert_eq!(rel.removidos, 0);
        assert!(rel.avisos.is_empty(), "{:?}", rel.avisos);

        for id in ["retroarch", "ppsspp", "nes"] {
            let dir = apps.join(id);
            let meta: serde_json::Value = serde_json::from_str(
                &fs::read_to_string(dir.join("metadata.json")).expect("metadata"),
            )
            .expect("json");
            assert_eq!(meta["kind"], "app");
            assert_eq!(meta["slug"], id);
            assert_eq!(meta["entrypoint"], format!("bin/{id}"));
            assert_eq!(meta["category"], "Emulador");
            assert!(!meta["license"].as_str().unwrap().is_empty());
            assert!(meta["licenseUrl"].as_str().unwrap().starts_with("https://"));
            let bin = dir.join("bin").join(id);
            let texto = fs::read_to_string(&bin).expect("script");
            assert!(texto.starts_with("#!/bin/sh\n"), "{texto}");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let modo = fs::metadata(&bin).expect("meta").permissions().mode() & 0o777;
                assert_eq!(modo, 0o755, "entrypoint sem +x não abre");
            }
            let png = fs::read(dir.join("capa.png")).expect("capa");
            assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
            assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), 320);
            assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()), 320);
            assert_eq!(fs::read_to_string(dir.join(MARCA)).unwrap().trim(), id);
        }
        let retro = fs::read_to_string(apps.join("retroarch/bin/retroarch")).unwrap();
        assert!(retro.contains("--menu"), "{retro}");
        assert!(retro.contains("--appendconfig"), "{retro}");
        let nes = fs::read_to_string(apps.join("nes/bin/nes")).unwrap();
        assert!(nes.contains("fceumm_libretro.so"), "{nes}");
        assert!(nes.contains("-L \"$RAIZ/cores/fceumm_libretro.so\""), "{nes}");
        let overlay = fs::read_to_string(apps.join("retroarch/emulador.cfg")).unwrap();
        assert!(overlay.contains("video_driver = \"gl\""), "{overlay}");
        assert!(overlay.contains("gl_sdl"), "{overlay}");

        // Segunda rodada: nada muda, nada é reescrito.
        let denovo = sincronizar(&ra, &psp, &apps);
        assert_eq!(denovo.criados, 0, "{denovo:?}");
        assert_eq!(denovo.atualizados, 0, "{denovo:?}");
        assert_eq!(denovo.iguais, 3, "{denovo:?}");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn poda_cartao_quando_o_emulador_some_e_nao_toca_no_alheio() {
        let base = temp("poda");
        let ra = base.join("retroarch");
        let psp = base.join("ppsspp");
        let apps = base.join("apps");
        plantar_retroarch(&ra);
        plantar_ppsspp(&psp);
        plantar_core(&ra, "mgba_libretro.so");
        sincronizar(&ra, &psp, &apps);

        // Pasta de outro dono com o mesmo nome de um possível slug: intocada.
        let alheia = apps.join("outro-app");
        fs::create_dir_all(&alheia).unwrap();
        fs::write(alheia.join("metadata.json"), "{}").unwrap();

        // Remover o PPSSPP e o core: os dois cartões saem.
        fs::remove_dir_all(&psp).unwrap();
        fs::remove_file(ra.join("cores/mgba_libretro.so")).unwrap();
        let rel = sincronizar(&ra, &psp, &apps);
        assert_eq!(rel.removidos, 2, "{rel:?}");
        assert!(!apps.join("ppsspp").exists());
        assert!(!apps.join("gba").exists());
        assert!(apps.join("retroarch").is_dir());
        assert!(alheia.is_dir(), "diretório sem marca nunca é podado");

        // Remover o RetroArch: o cartão dele sai mesmo sem raiz existente.
        fs::remove_dir_all(&ra).unwrap();
        let rel = sincronizar(&ra, &psp, &apps);
        assert_eq!(rel.removidos, 1, "{rel:?}");
        assert!(!apps.join("retroarch").exists());
        assert!(alheia.is_dir());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn nao_sobrescreve_pasta_que_nao_veio_dos_emuladores() {
        let base = temp("alheia");
        let ra = base.join("retroarch");
        let psp = base.join("ppsspp");
        let apps = base.join("apps");
        plantar_retroarch(&ra);
        let ocupada = apps.join("retroarch");
        fs::create_dir_all(&ocupada).unwrap();
        fs::write(ocupada.join("dono.txt"), "outro").unwrap();

        let rel = sincronizar(&ra, &psp, &apps);

        assert_eq!(rel.criados, 0);
        assert!(!rel.avisos.is_empty());
        assert!(ocupada.join("dono.txt").is_file());
        assert!(!ocupada.join("metadata.json").exists());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn script_do_ppsspp_aplica_rotacao_e_roda_sem_jogo() {
        let base = temp("ppsspp-script");
        let ra = base.join("retroarch");
        let psp = base.join("ppsspp");
        let apps = base.join("apps");
        plantar_ppsspp(&psp);
        // Falso binário: imprime o ambiente que o cartão montou e sai.
        fs::write(
            psp.join("bin/PPSSPPSDL"),
            "#!/bin/sh\necho \"HOME=$HOME\"\necho \"LD=$LD_LIBRARY_PATH\"\necho \"ROT=$SDL_VIDEO_KMSDRM_ROTATE\"\n",
        )
        .unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(psp.join("bin/PPSSPPSDL"), fs::Permissions::from_mode(0o755)).unwrap();
        }
        let rot = base.join("rotacao");
        fs::write(&rot, "graus=0\npainel_graus=270\n").unwrap();
        sincronizar(&ra, &psp, &apps);

        let estado = base.join("estado");
        let saida = std::process::Command::new(apps.join("ppsspp/bin/ppsspp"))
            .env("GIOCHI_PSP_DIR", &psp)
            .env("GIOCHI_ROTACAO_ARQ", &rot)
            .env("GIOCHI_PSP_ESTADO", &estado)
            .env("GIOCHI_GAMECONTROLLER_DB", base.join("sem-db"))
            .output()
            .expect("rodar script");
        assert!(
            saida.status.success(),
            "stdout={:?} stderr={:?}",
            String::from_utf8_lossy(&saida.stdout),
            String::from_utf8_lossy(&saida.stderr)
        );
        let texto = fs::read_to_string(estado.join("ppsspp.log")).expect("log do ppsspp");
        assert!(texto.contains(&format!("HOME={}", psp.display())), "{texto}");
        assert!(texto.contains(&format!("LD={}/lib", psp.display())), "{texto}");
        assert!(texto.contains("ROT=0"), "{texto}");
        assert!(texto.contains("launcher: abrindo o menu do PPSSPP"), "{texto}");
        let ini = fs::read_to_string(psp.join(".config/ppsspp/PSP/SYSTEM/ppsspp.ini")).unwrap();
        assert!(ini.contains("[DisplayLayout.Landscape]"), "{ini}");
        assert!(ini.contains("[DisplayLayout.Portrait]"), "{ini}");
        assert!(ini.contains("InternalScreenRotation = 2"), "{ini}");
        assert!(ini.contains("RotateControlsWithScreen = False"), "{ini}");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn script_do_retroarch_passa_o_overlay_no_appendconfig() {
        let base = temp("retro-script");
        let ra = base.join("retroarch");
        let psp = base.join("ppsspp");
        let apps = base.join("apps");
        plantar_retroarch(&ra);
        plantar_core(&ra, "genesis_plus_gx_libretro.so");
        // Falso dispatcher: só registra os argumentos recebidos.
        let falso = base.join("shim");
        fs::write(
            &falso,
            "#!/bin/sh\nfor a in \"$@\"; do echo \"ARG:$a\"; done\nexit 0\n",
        )
        .unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&falso, fs::Permissions::from_mode(0o755)).unwrap();
        }
        sincronizar(&ra, &psp, &apps);

        let saida = std::process::Command::new(apps.join("megadrive/bin/megadrive"))
            .env("GIOCHI_RETROARCH_DIR", &ra)
            .env("GIOCHI_RETROARCH_SHIM", &falso)
            .env("GIOCHI_RETROARCH_ESTADO", base.join("estado"))
            .env("GIOCHI_GAMECONTROLLER_DB", base.join("sem-db"))
            .output()
            .expect("rodar script");
        let texto = String::from_utf8_lossy(&saida.stdout);
        assert!(saida.status.success(), "{texto} / {:?}", saida.stderr);
        assert!(
            texto.contains("--appendconfig")
                && texto.contains(&format!(
                    "{}|{}",
                    ra.join("bin/retroarch.cfg").display(),
                    apps.join("megadrive/emulador.cfg").display()
                )),
            "{texto}"
        );
        assert!(texto.contains("ARG:-L"), "{texto}");
        assert!(
            texto.contains(&format!(
                "ARG:{}/cores/genesis_plus_gx_libretro.so",
                ra.display()
            )),
            "{texto}"
        );
        assert!(texto.contains("--menu"), "{texto}");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn cores_novos_viram_cartao_e_o_flycast_do_buildbot_nao() {
        let base = temp("cores-novos");
        let ra = base.join("retroarch");
        let psp = base.join("ppsspp");
        let apps = base.join("apps");
        plantar_retroarch(&ra);
        let novos = [
            ("dc", "flycast_gles_libretro.so", "GPL-2.0"),
            ("scummvm", "scummvm_libretro.so", "GPL-3.0-or-later"),
            ("ps2", "pcsx2_libretro.so", "GPL-3.0-or-later"),
            ("3ds", "azahar_libretro.so", "GPL-3.0"),
        ];
        for (_, arquivo, _) in novos {
            plantar_core(&ra, arquivo);
        }
        // O core do buildbot tem outro nome e não roda nesta imagem: não vira cartão.
        plantar_core(&ra, "flycast_libretro.so");

        let ids: Vec<&str> = instalados(&ra, &psp).iter().map(|e| e.id).collect();
        assert_eq!(ids, ["retroarch", "dc", "scummvm", "ps2", "3ds"]);

        let rel = sincronizar(&ra, &psp, &apps);
        assert_eq!(rel.emuladores, 5, "{rel:?}");
        assert_eq!(rel.criados, 5, "{rel:?}");
        assert!(!apps.join("flycast").exists());

        for (id, arquivo, licenca) in novos {
            let dir = apps.join(id);
            let script = fs::read_to_string(dir.join("bin").join(id)).expect("script");
            assert!(
                script.contains(&format!("-L \"$RAIZ/cores/{arquivo}\" --menu")),
                "{id}: {script}"
            );
            let meta: serde_json::Value = serde_json::from_str(
                &fs::read_to_string(dir.join("metadata.json")).expect("metadata"),
            )
            .expect("json");
            assert_eq!(meta["slug"], id);
            assert_eq!(meta["license"], licenca);
            let overlay = fs::read_to_string(dir.join("emulador.cfg")).expect("overlay");
            assert!(overlay.contains("gl_sdl"), "{id}: {overlay}");
            let emu = CORES
                .iter()
                .find(|e| e.arquivo_core() == Some(arquivo))
                .expect("core no catálogo do launcher");
            assert_eq!(fs::read(dir.join("capa.png")).unwrap(), emu.capa);
        }
        let _ = fs::remove_dir_all(&base);
    }
}
