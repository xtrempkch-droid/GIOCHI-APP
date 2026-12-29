//! Estados de demonstração e de diagnóstico.
//!
//! Existem para poder olhar uma tela **sem o catálogo do aparelho**: `--tela`,
//! `--foco`, `--categoria`, `--teclas` e `--lancar` só provam layout se houver
//! conteúdo, e o catálogo do PC sai vazio (os sete apps do repositório são
//! `host` ou tema). O que isto mede é desenho; `--sem-demo` volta ao catálogo
//! real.

use giochi_launcher_core::state::{App as AppEntry, Game};
use giochi_launcher_core::State;

use crate::catalogo;

/// Leva o estado a uma tela nomeada, para `--tela` poder fotografá-la.
///
/// Os nomes são os das telas que existem, não invenção: cada valor precisa ter
/// um `match` em `app::render`. Um nome desconhecido falha com a lista, em vez
/// de desenhar a Home e fingir que atendeu.
pub(crate) fn abrir_tela(state: &mut State, nome: &str) -> Result<(), String> {
    use giochi_launcher_core::{Overlay, Screen, Tab};
    // Toda tela é fotografada em `Screen::Running`: é o único estado em que o
    // laço de `--dump-frame` grava.
    state.screen = Screen::Running;
    match nome {
        "home" => state.tab = Tab::Home,
        "biblioteca" | "library" => state.tab = Tab::Library,
        "apps" => state.tab = Tab::Apps,
        "ajustes" | "settings" => state.tab = Tab::Settings,
        "sistema" | "system" => {
            state.tab = Tab::Settings;
            state.settings_category = 4;
            state.focus = giochi_launcher_core::focus::Focus::at(
                giochi_launcher_core::Zone::SettingsContent,
                0,
            );
        }
        "aviso-driver" | "reinicio" => {
            state.tab = Tab::Settings;
            state.settings_category = 4;
            state.settings.driver_video =
                giochi_launcher_core::state::DriverVideo::LibMali;
            state.overlays.push(Overlay::AvisoReinicio);
        }
        "atualizacao" | "update" => {
            state.tab = Tab::Settings;
            state.settings_category = 4;
            state.atualizacao = giochi_launcher_core::state::Atualizacao {
                lida: true,
                consultada: true,
                disponivel: true,
                baixado: true,
                versao: "0.1.8".into(),
                instalada: "0.1.7".into(),
                tamanho_bytes: 72_277_372,
                ..Default::default()
            };
            state.overlays.push(Overlay::Atualizacao);
            state.focus = giochi_launcher_core::focus::Focus::at(
                giochi_launcher_core::Zone::AvisoAcao,
                0,
            );
        }
        "busca" | "search" => {
            state.tab = Tab::Home;
            state.search_query = "spa".into();
            state.overlays.push(Overlay::Search);
        }
        "rapido" | "quicksettings" => {
            state.tab = Tab::Home;
            state.overlays.push(Overlay::QuickSettings);
        }
        "detalhe" | "gamedetail" => {
            state.tab = Tab::Home;
            state.selected_game = Some(0);
            state.overlays.push(Overlay::GameDetail);
        }
        "energia" | "power" => {
            state.tab = Tab::Home;
            state.overlays.push(Overlay::PowerPopup);
        }
        "sono" | "sleeping" => state.screen = Screen::Sleeping,
        // Tela de escolha de idioma. Entra por aqui **e** por `--boas-vindas`:
        // a chave força a tela em qualquer estado, o nome permite fotografá-la
        // junto das outras com `--tela`.
        "idiomas" | "welcome" | "boas-vindas" => {
            state.idioma_definido = false;
            state.overlays.push(Overlay::BoasVindas);
            state.focus = giochi_launcher_core::focus::Focus::at(
                giochi_launcher_core::Zone::IdiomaLista,
                state.settings.idioma.indice(),
            );
        }
        // Telas de rede. Vêm com dados de exemplo porque a lista vazia esconde
        // justamente o que interessa conferir: truncamento de SSID longo,
        // muitas redes empilhadas, senha comprida demais para o campo.
        "wifi" => {
            state.tab = giochi_launcher_core::Tab::Settings;
            state.settings_category = 2;
            state.sem_fio = exemplo_redes();
            state.overlays.push(Overlay::WifiList);
        }
        "senha" | "wifisenha" => {
            state.tab = giochi_launcher_core::Tab::Settings;
            state.settings_category = 2;
            state.sem_fio = exemplo_redes();
            state.sem_fio.alvo = Some("Kill.exe".into());
            state.sem_fio.senha = "senha-de-exemplo".into();
            state.overlays.push(Overlay::WifiPassword);
        }
        "bluetooth" | "bt" => {
            state.tab = giochi_launcher_core::Tab::Settings;
            state.settings_category = 2;
            state.sem_fio = exemplo_redes();
            state.overlays.push(Overlay::BtList);
        }
        // Diagnóstico ao vivo. O quadro é o padrão (nada pressionado, eixos no
        // centro): o que se mede aqui é o layout, não a entrada — entrada tem
        // teste próprio no ui-sdl.
        "teste-controle" | "controle" => {
            state.tab = giochi_launcher_core::Tab::Settings;
            state.settings_category = 3;
            state.focus = giochi_launcher_core::focus::Focus::at(
                giochi_launcher_core::Zone::SettingsContent,
                7,
            );
            state.overlays.push(Overlay::TesteControle);
        }
        outro => {
            return Err(format!(
                "tela desconhecida: {outro}\n\
                 use: home, biblioteca, apps, ajustes, sistema, busca, rapido, detalhe, \
                 energia, sono, idiomas, wifi, senha, bluetooth, teste-controle, aviso-driver, \
                 atualizacao"
            ))
        }
    }
    Ok(())
}

/// Nome de zona aceito em `--foco`.
///
/// A lista é explícita, não um `Debug` parseado: renomear uma variante não deve
/// mudar em silêncio o que os scripts de verificação pedem.
pub(crate) fn zona_com_nome(nome: &str) -> Option<giochi_launcher_core::Zone> {
    use giochi_launcher_core::Zone;
    Some(match nome.to_ascii_lowercase().as_str() {
        "home" | "carrossel" => Zone::HomeCarousel,
        "filtros" => Zone::LibraryFilters,
        "biblioteca" | "grade" => Zone::LibraryGrid,
        "apps" => Zone::AppsGrid,
        "categorias" => Zone::SettingsSidebar,
        "ajustes" | "conteudo" => Zone::SettingsContent,
        "wifi" => Zone::WifiNetworks,
        "senha" => Zone::PasswordKeys,
        "bluetooth" | "bt" => Zone::BtDevices,
        "teclado" => Zone::SearchKeyboard,
        "resultados" => Zone::SearchResults,
        "rapido" => Zone::QuickSettings,
        "detalhe" => Zone::GameDetailActions,
        "energia" => Zone::PowerActions,
        "aviso" | "reinicio" => Zone::AvisoAcao,
        _ => return None,
    })
}

/// Redes e aparelhos de exemplo para fotografar as telas sem hardware.
///
/// Os nomes vêm de uma varredura real do X55 (06/11/2026) — inclusive um SSID
/// longo, que é o que testa o truncamento, e uma rede sem nome.
pub(crate) fn exemplo_redes() -> giochi_launcher_core::SemFio {
    use giochi_launcher_core::{DispositivoBt, Rede, SemFio};
    SemFio {
        redes: vec![
            Rede {
                ssid: "Kill.exe".into(),
                sinal: 100,
                protegida: true,
                salva: true,
            },
            Rede {
                ssid: "ISABELA_2.4GHz".into(),
                sinal: 74,
                protegida: true,
                salva: false,
            },
            Rede {
                ssid: "ORLEANS".into(),
                sinal: 60,
                protegida: true,
                salva: false,
            },
            Rede {
                ssid: "Cafe Aberto Sem Senha".into(),
                sinal: 48,
                protegida: false,
                salva: false,
            },
        ],
        conectado: Some("Kill.exe".into()),
        dispositivos: vec![
            DispositivoBt {
                mac: "AC:12:2F:34:56:78".into(),
                nome: "Controle Sem Fio".into(),
                pareado: true,
            },
            DispositivoBt {
                mac: "52:79:B8:05:84:F2".into(),
                nome: "aparelho sem nome".into(),
                pareado: false,
            },
        ],
        ..SemFio::default()
    }
}

/// Catálogo de demonstração.
///
/// São os quatro jogos que existem no projeto — o protótipo listava títulos
/// comerciais que não estão no catálogo. A leitura real virá de
/// `apps.json` + `/apps` no aparelho.
/// Traduz `--lancar <pedido>` num [`giochi_launcher_core::Pedido`] tipado.
///
/// Formatos aceitos:
///
/// | forma | significado |
/// | --- | --- |
/// | `jogo:3` / `app:0` | índice na lista daquele tipo |
/// | `3` | índice — **de jogo**, que é o uso que já existia |
/// | `volley` | slug, procurado nos dois tipos |
///
/// Separado de `principal` porque é a única parte do `--lancar` que decide, e
/// decidir em função de duas listas é o que erra quando os índices coincidem.
pub(crate) fn interpretar_pedido(
    pedido: &str,
    state: &State,
    catalogo: Option<&catalogo::Catalogo>,
) -> Result<giochi_launcher_core::Pedido, String> {
    use giochi_launcher_core::deteccao::Tipo;
    use giochi_launcher_core::Pedido;

    let (tipo, resto) = match pedido.split_once(':') {
        Some(("app", resto)) | Some(("apps", resto)) => (Some(Tipo::App), resto),
        Some(("jogo", resto)) | Some(("jogos", resto)) | Some(("game", resto)) => {
            (Some(Tipo::Jogo), resto)
        }
        Some((outro, _)) => {
            return Err(format!(
                "--lancar: tipo desconhecido `{outro}` (use jogo: ou app:)"
            ))
        }
        None => (None, pedido),
    };

    if let Ok(indice) = resto.parse::<u32>() {
        // Sem tipo explícito o índice é de jogo: era o único que existia quando
        // esta flag nasceu, e mudar o significado quebraria os scripts que já a
        // usam para testar o ciclo launcher → jogo → launcher.
        let tipo = tipo.unwrap_or(Tipo::Jogo);
        let total = match tipo {
            Tipo::Jogo => state.games.len(),
            Tipo::App => state.apps.len(),
        };
        if (indice as usize) < total {
            return Ok(Pedido { tipo, indice });
        }
        return Err(format!(
            "--lancar {pedido}: {} tem {total} item(ns)",
            tipo.nome()
        ));
    }

    let Some(c) = catalogo else {
        return Err(format!("--lancar {pedido}: sem catálogo para procurar o slug"));
    };
    let procura = |lista: &[catalogo::Alvo], tipo: Tipo| {
        lista
            .iter()
            .position(|a| a.slug == resto)
            .map(|p| Pedido {
                tipo,
                indice: p as u32,
            })
    };
    match tipo {
        Some(Tipo::App) => procura(&c.alvos_apps, Tipo::App),
        Some(Tipo::Jogo) => procura(&c.alvos, Tipo::Jogo),
        None => procura(&c.alvos, Tipo::Jogo).or_else(|| procura(&c.alvos_apps, Tipo::App)),
    }
    .ok_or_else(|| format!("--lancar: app desconhecido: {pedido}"))
}

pub(crate) fn demo_games() -> Vec<Game> {
    // Os anos são os do protótipo (`launcher.html`): eles existem como dado do
    // jogo, não como decoração — é o que aparece no cartão e na ficha.
    vec![
        Game::new(0, "Arcade Volleyball", "Esporte", 0.0, "nunca", true).com_ano(1988),
        Game::new(1, "Colossal Cave Adventure", "Aventura", 0.0, "nunca", false).com_ano(1976),
        Game::new(2, "Spacewar", "Ação", 0.0, "nunca", true).com_ano(1962),
        Game::new(3, "Shattered Pixel Dungeon", "Roguelike", 0.0, "nunca", false).com_ano(2014),
    ]
}

pub(crate) fn demo_apps() -> Vec<AppEntry> {
    vec![
        AppEntry::new("music", "Música", "music", "Mídia"),
        AppEntry::new("retro", "RetroArch", "retro", "Emulador"),
        AppEntry::new("files", "Arquivos", "files", "Sistema"),
        AppEntry::new("term", "Terminal", "term", "Avançado"),
        AppEntry::new("browse", "Navegador", "browse", "Internet"),
        AppEntry::new("shots", "Capturas", "camera", "Mídia"),
        AppEntry::new("store", "Loja", "cart", "Sistema"),
        AppEntry::new("sync", "Sincronizar", "sync", "Nuvem"),
    ]
}
