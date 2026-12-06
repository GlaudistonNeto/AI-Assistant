# AI-Assistant

A high-performance local desktop application designed for two primary modes of operation: **Cowork** (knowledge work) and **Code** (software engineering). It combines local Large Language Model (LLM) inference via Ollama with a sophisticated Retrieval-Augmented Generation (RAG) system and an autonomous agentic cycle.

## Core Capabilities

### 1. Agentic Cycle (Autonomous Problem Solving)
Unlike standard chat interfaces, AI-Assistant operates on an autonomous loop to handle multi-step tasks:
- **Goal**: You provide a high-level objective.
- **Plan**: The agent decomposes the goal into a series of actionable steps.
- **Tool**: The agent selects and executes tools (file system operations, terminal commands, MCP server tools).
- **Observation**: The agent analyzes the output of each step.
- **Response**: The agent synthesizes the final result or proceeds to the next plan step.

### 2. Dual-Purpose Engine
- **Cowork**: Optimized for research, analysis, and document creation. It can organize folders, compile reports, and summarize complex data.
- **Code**: Optimized for writing, debugging, and delivering software. It integrates with your local development environment.

### 3. Privacy & Local Execution
- **100% Local**: All data stays on your machine. Inference and RAG are performed locally via Ollama.
- **Verifiable Sources**: Every answer includes direct excerpts and file paths for transparency.

### 4. Observability & Security
- **Local Audit**: Every tool execution requires explicit permission (or matches a pre-approved policy). All actions are recorded in a local audit log.
- **Local Metrics**: Track agent performance, tool latency, and Ollama response times in real-time.

---

## Getting Started

### Prerequisites
1. **Install Ollama**: Download from [ollama.com](https://ollama.com/).
2. **Download Models**: Run the following commands in your terminal:
   ```bash
   ollama pull nomic-embed-text
   ollama pull llama3
   ```
3. **Runtime**: Ensure Ollama is running as a background service.

### Configuration
1. **Indexing**: Open `config.json` to define the folders you want the AI to "know" about.
2. **Environment**: Set the `AI_ASSISTANT_ROOT` variable in your configuration to your project's base path.

### Running the App
To start the development environment:
```bash
npm ci
npm run tauri:dev
```

---

## Optional MCP Integrations

The app supports the Model Context Protocol (MCP) for expanding its capabilities:

- **Context7**: Provides access to the latest documentation for libraries and frameworks. (Internet required).
- **Playwright**: Enables the agent to navigate, click, and interact with web browsers in an isolated profile.
- **Grafana**: Provides a local dashboard for monitoring application metrics.
- **mcp-server-o-mine**: A reference server for executing a wide range of tools.

*Note: MCP integrations are disabled by default for security and can be enabled via configuration.*

## Development & Builds

### Windows Build
To create a standalone Windows installer:
1. Ensure you have **Microsoft C++ Build Tools**, **Rust MSVC toolchain**, and **WebView2** installed.
2. Run:
   ```bash
   npm ci
   npm run tauri:build
   ```

### Linux Cross-Compilation
To build the Windows executable on Ubuntu:
```bash
sudo apt install clang lld llvm
rustup target add x86_64-pc-windows-msvc
cargo install --locked cargo-xwin
npm ci
npm run tauri:build -- --runner cargo-xwin --target x86_64-pc-windows-msvc --no-bundle --ci
```

---

# AI-Assistant (PT-BR)

Um aplicativo desktop local projetado tanto para trabalho de conhecimento profissional ("Cowork") quanto para engenharia de software ("Code"). Ele utiliza Recuperação Aumentada por Geração (RAG) e um ciclo de agente autônomo para executar tarefas multi-etapas.

## Recursos
- **Motor de Dupla Finalidade:** Otimizado tanto para trabalho de conhecimento quanto para engenharia de software.
- **Ciclo Agêntico Autônomo:** Opera em um loop de Objetivo $\rightarrow$ Plano $\rightarrow$ Ferramenta $\rightarrow$ Observação $\rightarrow$ Resposta.
- **Local e Privado:** Todo o processamento é feito localmente sem enviar dados para a nuvem.
- **Integração com Ollama:** Usa modelos locais para gerar embeddings e sintetizar respostas.
- **Auditoria Local:** Mantém um registro local de permissões e aprovações de ferramentas.
- **Fontes Verificáveis:** Retorna trechos e caminhos diretos para cada resultado encontrado.

## Arquitetura
- **Backend:** Desenvolvido em Rust para alto desempenho e segurança de memória.
- **Frontend:** Interface desktop nativa para Windows (Tauri) e capacidades integradas de terminal/IDE.
- **Framework Agêntico:** Construído sobre o Model Context Protocol (MCP) para fornecer uma interface de chamada de ferramentas padronizada para o agente.
- **Indexação:** Processamento e fragmentação avançada de documentos (PDF, DOCX, TXT) para recuperação de alta velocidade.

## Como Usar
1. Instale o [Ollama](https://ollama.com/) e baixe os modelos necessários (`nomic-embed-text` e `llama3`).
   - Para rodar o Ollama, certifique-se de que o serviço esteja ativo.
   - Execute os seguintes comandos para baixar os modelos necessários:
     ```bash
     ollama pull nomic-embed-text
     ollama pull llama3
     ```
2. Configure as pastas de indexação no arquivo `config.json`.
3. Execute o aplicativo para começar a pesquisar seus documentos locais.

## Integrações MCP opcionais

- **Context7:** desativado por padrão e ativado apenas com consentimento para
  tráfego externo. Consultas locais são sanitizadas e consultas com caminhos,
  nomes de arquivos ou conteúdo de documentos são bloqueadas.
- **Playwright:** use perfil isolado e configure `allowed_domains`; ações fora
  da lista exigem aprovação explícita.
- **Grafana:** somente `localhost`, `127.0.0.1` ou `::1`. Instâncias remotas são
  rejeitadas.
- **mcp-server-o-mine:** a referência usa `@glaudistonneto/mcp-server@latest`.
  Isso baixa código executável; em produção, use uma versão fixada. Configure
  `AI_ASSISTANT_ROOT` para a pasta autorizada do usuário.

Servidores MCP terceiros executam com as permissões do usuário atual. Ferramentas
desconhecidas exigem aprovação. Nenhum dado pessoal deve aparecer em logs,
métricas ou Grafana.