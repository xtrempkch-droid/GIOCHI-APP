//! Esqueleto da atualização pelo launcher — **ainda não implementada**.
//!
//! O pedido do dono (26/12/2026) foi deixar o suporte pré-pronto, porém
//! desativado por comentário: a linha de Config › Sistema (`("Atualizar
//! sistema", …)`, índice 4) e o ramo equivalente em `navegacao.rs` /
//! `confirmar.rs` estão comentados, e este módulo guarda o desenho de como a
//! implementação futura se encaixa no launcher.
//!
//! Quando houver um canal de atualização no Giochi System (um `giochi-update`
//! que baixe e aplique o pacote assinado, ou o `giochi-store` no próprio
//! aparelho), o fluxo previsto é:
//!
//! 1. `verificar()` consulta o canal e devolve `Option<Atualizacao>` com
//!    versão disponível, notas e tamanho.
//! 2. Config › Sistema mostra a linha (`index 4`), desabilitada quando não há
//!    atualização ou quando o aparelho não tem rede.
//! 3. `A` abre um overlay de confirmação (`Overlay::Atualizacao`) com o mesmo
//!    aviso de reinício do driver de vídeo (`Overlay::AvisoReinicio`), porque
//!    aplicar atualização reinicia o sistema.
//! 4. `iniciar()` chama o aplicador do sistema por caminho explícito —
//!    nunca baixa nem aplica nada sem confirmação do usuário — e grava o
//!    resultado em `/user/.giochi/launcher.log`, como as demais operações.
//!
//! Nada disto está ligado ao processo hoje: as chamadas existentes são apenas
//! comentários em `views/telas.rs`, `reduce/navegacao.rs`, `reduce/confirmar.rs`
//! e `state.rs`. Este módulo existe para que a implementação futura tenha um
//! lugar definido e para que o pedido não se perca no meio das telas.
//!
//! Desenho futuro (mantido em comentário de propósito):
//!
//! ```ignore
//! use std::path::Path;
//!
//! #[derive(Debug, Clone, PartialEq, Eq)]
//! pub struct Atualizacao {
//!     pub versao: String,
//!     pub tamanho_bytes: u64,
//!     pub notas: String,
//! }
//!
//! /// Pergunta ao canal se há versão mais nova; `None` quando está em dia,
//! /// sem rede ou sem canal configurado.
//! pub fn verificar() -> Option<Atualizacao> {
//!     // TODO: chamar o aplicador do sistema (ex.: `giochi-update --check`),
//!     // ler a resposta e devolver `Some` só quando houver algo a instalar.
//!     None
//! }
//!
//! /// Aplica a atualização já confirmada pelo usuário. Devolve `Err` com a
//! /// mensagem do sistema quando falhar, sem reiniciar o launcher.
//! pub fn aplicar(_atualizacao: &Atualizacao) -> Result<(), String> {
//!     // TODO: executar o aplicador com caminho absoluto e conferir assinatura;
//!     // a tela só deve oferecer reiniciar depois de `Ok(())`.
//!     Err("atualização pelo launcher ainda não foi implementada".into())
//! }
//!
//! /// Gatilho do botão em Config › Sistema (índice 4).
//! pub fn abrir_overlay(state: &mut giochi_launcher_core::State) {
//!     // TODO: empilhar `Overlay::Atualizacao` depois de `verificar()`.
//!     let _ = state;
//! }
//! ```
//!
//! Chaves de idioma a criar junto (`core/src/idioma.rs` + linha na tabela):
//! `SetUpdate`, `SetUpdateNotImplemented`, `ToastUpdateAvailable`,
//! `ToastUpdateNone` e `ToastUpdateError` — hoje **não existem** de propósito,
//! porque `Chave` é `#[repr(usize)]` e toda chave precisa de tradução nos dez
//! idiomas.
