# Relatório de Alinhamento: Arquitetura da Loja (`GIOCHI-APP`)

**Objetivo:** Esclarecer a diferença entre a arquitetura real já documentada e testada no projeto (`docs/loja.md`), a sua visão prática de uso (console apenas como videogame, PC fazendo o trabalho pesado) e o texto da issue do *Frontend Web*, apontando exatamente o que gera confusão e como corrigir o rumo.

---

## 1. Resumo Executivo: Você Não Entendeu Mal

A sua visão original — **o dispositivo portátil servir exclusivamente como console de jogos, enquanto o PC baixa, prepara/empacota e envia os arquivos prontos para a pasta certa** — **está 100% alinhada com a arquitetura central do projeto** descrita em `docs/loja.md`.

O conflito surgiu porque a issue do *Frontend Web* foi escrita descrevendo uma arquitetura paralela (uma SPA rodando no navegador + servidor HTTP REST local + conectores externos + split de pagamento), entrando em choque direto com as decisões técnicas que já haviam sido tomadas e testadas no repositório.

---

## 2. Diagnóstico Comparativo (Onde está o conflito)

| Aspecto | Sua Visão & `docs/loja.md` (Arquitetura Real) | Issue do Frontend Web (Conflitante) | Impacto do Conflito |
| :--- | :--- | :--- | :--- |
| **Papel do Console** | Reprodutor leve: extrai e executa pacotes prontos em `/user/apps/<slug>`. Não compila e não baixa nada. | Mesmo conceito na teoria, mas acoplado a sincronização via API REST e gestão de dispositivo pelo navegador. | Complexidade desnecessária no fluxo de entrega. |
| **Onde a Loja Roda** | No **PC** (`distribution: host`), como aplicação nativa em **Rust + SDL2** (`app/pc/loja`). | No **PC**, como **SPA Web no navegador** consumindo um servidor local (`http://localhost:8080`). | Cria duas interfaces diferentes para o mesmo fim (uma em Rust/SDL2 já escrita e outra Web a criar). |
| **Ferramentas Auxiliares** | CLIs em Python/Node (`app/pc/store`, `app/pc/forge`, `empacotar.mjs`, `aparelho.sh`) para scripts e CI. | Backend HTTP genérico com endpoints REST (`/api/store`, `/api/device/sideload`, etc.). | Duplica lógica que já existe nos scripts e no núcleo em Rust (`97 testes`). |
| **Formato de Pacote** | Pacote `.giochi` assinado com **Ed25519** (`.sig` + `.manifest.json`), gerado por `empacotar.mjs`. | Upload de `.tar.gz`, `.zip` ou binários avulsos com `chmod +x` no backend. | Quebra a cadeia de verificação de assinatura e integridade já validada no aparelho. |
| **Download e Lojas Externas** | `curl` com retomada (`-C -`) no CDN da Giochi. Sem `butlerd` e sem OAuth/API do itch.io (usado só como referência visual). | Conector itch.io com API Key, feeds JSON comunitários e ponte Moonlight/Steam integrados na UI. | Promete integrações que o próprio `loja.md` já provou não resolverem vínculo de aparelho nem builds ARM64. |
| **Pagamentos** | Checkout externo (PIX/hospedado) ou chave de licença (Lemon Squeezy / Paddle), sem backend próprio complexo. | Fluxo de split de pagamento, subcontas de criadores e webhooks no backend local. | Infla o escopo antes mesmo de o fluxo básico de entrega ao console estar redondo. |

---

## 3. O que Já Existe e Funciona Hoje (Não Precisa Ser Refeito)

Antes de abrir ou executar qualquer nova tarefa para a loja, vale considerar o que já está implementado e testado no projeto:

1. **Pipeline de Empacotamento e Catálogo Assinado:**
   * `scripts/empacotar.mjs` gera o `.giochi` + `.sig` (Ed25519) + `.manifest.json`.
   * `scripts/gerar-catalogo-loja.mjs` monta o `catalogo.json` assinado por uma segunda chave.
2. **Núcleo da Loja (`app/pc/loja/crates/core`):**
   * Lógica de catálogo, chaves, licença amarrada ao hardware (incluindo proteção para consoles sem relógio/RTC como o R35S), verificação de pacote, grade de navegação e baixador via `curl` com retomada — com **97 testes unitários**.
3. **Interface Nativa PC (`app/pc/loja/crates/ui-sdl`):**
   * Interface gráfica em Rust + SDL2 já estruturada com 4 telas, capas procedurais e **16 testes + prova de quadro** no CI (Linux, macOS e Windows).
4. **Instalação no Console:**
   * `aparelho.sh instalar-pacote` já envia e instala o pacote validado no aparelho (medido no X55).

---

## 4. Plano de Correção Recomendado

Para eliminar a confusão entre IA, documentação e código, recomenda-se **descartar ou arquivar a issue do Frontend Web** e seguir um plano enxuto em 3 etapas:

### Etapa 1: Consolidar o Fluxo "PC Baixa/Prepara -> Envia para Pasta Certa do Console"
* Manter **`app/pc/loja` (Rust + SDL2)** como a interface oficial no PC e **`app/pc/store` / `app/pc/forge` / `scripts/`** como ferramentas de linha de comando.
* Focar no único elo operacional que ainda está parcial no fluxo local: **facilitar a detecção do cartão SD / dispositivo conectado** para enviar o `.giochi` assinado direto para `/user/apps/<slug>` sem depender apenas de comando manual no terminal.
* Permitir importar um jogo/homebrew local (sideload) convertendo-o para o padrão `.giochi` + `manifest.json` antes de enviar ao console, mantendo um único formato no aparelho.

### Etapa 2: Validar Licença no Aparelho (Sem Exigir Internet no Console)
* Concluir o verificador de licença no aparelho (reaproveitando o mesmo padrão do `verificador-ed25519`) para que o `launcher` verifique a licença offline antes de abrir apps comerciais, usando o carimbo de tempo do catálogo assinado como piso confiável.
* Adicionar na UI da `app/pc/loja` (PC) o campo para inserir/ativar a chave de licença (hoje feito apenas via `--ativar <chave>` no terminal).

### Etapa 3: Adiar Monetização Completa e Conectores Externos
* Deixar integração com gateways de pagamento, split de comissão e conectores de terceiros fora do escopo imediato até que o ciclo **catálogo -> download -> envio automático para o cartão/console -> execução no launcher** esteja fluido no uso diário.

---

## 5. Checklist de Decisão para o Dono do Projeto

* [ ] **Confirmar stack única da loja no PC:** Manter `app/pc/loja` (Rust + SDL2) e encerrar a proposta de Frontend Web (`localhost:8080`).
* [ ] **Padronizar entrega no console:** Todo app instalado pelo PC deve chegar ao console no formato `.giochi` dentro de `/user/apps/<slug>`.
* [ ] **Priorizar detecção de cartão SD / USB:** Tornar o envio do PC para a pasta certa do console uma ação direta (1 clique na loja ou 1 comando no CLI).
* [ ] **Congelar escopo de pagamentos:** Tratar apenas apps gratuitos/locais e ativação simples por chave até a entrega no hardware estar 100% estável.
