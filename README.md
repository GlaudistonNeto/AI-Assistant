# AI-Assistant

Welcome to **AI-Assistant**, your personal local workstation for high-performance knowledge work and software engineering.

**Get started today by following the setup instructions below to unlock a private, agentic workflow that works for you.**

Welcome to **AI-Assistant**, your personal local workstation for high-performance knowledge work and software engineering.

**Get started today by following the setup instructions below to unlock a private, agentic workflow that works for you.**

A local desktop application designed for both professional knowledge work ("Cowork") and software engineering ("Code"). It leverages Generation-Augmented Retrieval (RAG) and an autonomous agentic cycle to execute multi-step tasks.

## Features
- **Dual-Purpose Engine:** Optimized for both knowledge work (research, analysis, document creation) and software engineering (writing, debugging, and delivering code).
- **Autonomous Agentic Cycle:** Operates on a Goal -> Plan -> Tool -> Observation -> Response loop to handle complex, multi-step tasks autonomously.
- **Parallel & Scheduled Tasks:** Capable of breaking down large projects into components for simultaneous processing and executing scheduled tasks without supervision.
- **Local & Private:** All processing, including RAG and model inference, is done locally. No data is sent to the cloud.
- **Ollama Integration:** Uses local models to generate embeddings and synthesize responses based on file content.
- **Verifiable Sources:** Returns excerpts and direct paths for each result found.

## Architecture
- **Backend:** Developed in Rust, providing high-performance logic for RAG, agentic cycles, and local indexing.
- **Frontend:** A native desktop interface built with Tauri, providing a smooth user experience on Windows and Linux.
- **Agentic Framework:** Built on the Model Context Protocol (MCP) to provide a standardized tool-calling interface for the agent.
- **Indexing:** Advanced processing and fragmentation of documents (PDF, DOCX, TXT) for high-speed retrieval.

## How to Use

The AI-Assistant is designed for two primary modes of work: **Cowork** (Knowledge Work) and **Code** (Software Engineering).

### 1. Cowork (Knowledge Work)
Use this mode for complex, multi-step tasks that involve information processing, research, and document creation.
- **Input:** Provide a high-level goal (e.g., "Summarize all PDFs in this folder and create a report").
- **Process:** The assistant will automatically decompose your goal into a plan, execute the necessary steps (reading files, analyzing content), and provide a final synthesized response.
- **Capabilities:** It can organize folders, compile reports, and manage documents based on your specified workspace.

### 2. Code (Software Engineering)
Use this mode for tasks involving writing, debugging, and delivering source code.
- **Integration:** Works across your terminal, the desktop app, and your IDE (VS Code/JetBrains).
- **Process:** The agent identifies necessary changes, generates code, and can be prompted to execute commands or apply fixes directly.

### Core Workflow
1. **Define the Goal:** Clearly state what you want to achieve.
2. **Review the Plan:** The assistant will propose a step-by-step plan. You can review or suggest adjustments before it begins.
3. **Autonomous Execution:** The assistant executes the plan, using tools like file system access, RAG (retrieval), and scheduled task processing.
4. **Observation & Feedback:** Monitor the assistant's progress and provide feedback if it deviates from your intent.

### Advanced Features
- **Scheduled Tasks:** Set up recurring tasks that run automatically without supervision.
- **Parallel Processing:** For large-scale projects, the assistant can break tasks into components and process them simultaneously.
- **Local & Private:** All your data remains on your machine. No information is sent to the cloud.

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
npm install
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
npm run tauri:linux
```
The binary is produced at `target/release/ai-assistant` and the bundles are located in `target/release/bundle/`.

### Windows Executable (Cross-Compiled via cargo-xwin)
To build the Windows executable on Linux without requiring administrative privileges, use the `cargo-xwin` runner:
```bash
npm run tauri:windows
```
This command cross-compiles the application for the `x86_64-pc-windows-msvc` target. The resulting binary is located at `target/x86_64-pc-windows-msvc/release/ai-assistant.exe`.

### Native Windows Build (MSVC)
For native builds on a Windows machine with the MSVC toolchain:
1. Install **Microsoft C++ Build Tools**.
2. Add the MSVC target to Rust:
   ```bash
   rustup target add x86_64-pc-windows-msvc
   ```
3. Run the build:
   ```bash
   npm run tauri:windows
   ```
3. Build:
   ```bash
   cargo build --release --target x86_64-pc-windows-msvc
   ```
The resulting installer can be generated with Tauri bundling.

### Cross-Platform Build Scripts
Use the provided build scripts:
- **Linux**: `/home/spike/AI-Assistant/build.sh`
- **Windows**: `/home/spike/AI-Assistant/build.bat`

### Windows Build
To create a standalone Windows installer:
1. Ensure you have **Microsoft C++ Build Tools**, **Rust MSVC toolchain**, and **WebView2** installed.
2. Add the Windows target to Rust:
   ```bash
   rustup target add x86_64-pc-windows-msvc
   ```
3. Install npm dependencies and build:
   ```bash
   npm ci
   npm run tauri:windows
   ```

The resulting installer is written to `src-tauri/target/release/bundle/msi/` (`.msi` installer) or `target/x86_64-pc-windows-msvc/release/ai-assistant.exe`.

### Linux Build
To create a standalone Linux executable:
1. Ensure you have **Rust** and required dependencies installed:
   ```bash
   sudo apt install clang lld llvm build-essential libssl-dev
   rustup target add x86_64-unknown-linux-gnu
   ```
2. Install npm dependencies and build:
   ```bash
   npm ci
   npm run tauri:linux
   ```

The resulting executable is written to `src-tauri/target/x86_64-unknown-linux-gnu/release/ai-assistant`.

## Optional MCP integrations

MCP integrations are disabled by default:

- **Context7:** Enable only when internet access is explicitly allowed. Queries
  are restricted to generic technical text and automatically reject paths,
  filenames, document excerpts, and workspace identifiers.
- **Playwright:** Use an isolated browser profile and set `allowed_domains`
  before enabling browser access. Browser actions outside the allowlist require
  approval.
- **Grafana:** Grafana URLs are accepted only for `localhost`, `127.0.0.1`, or
  `::1`. Remote Grafana instances are rejected.
- **mcp-server-o-mine:** The reference configuration uses
  `@glaudistonneto/mcp-server@latest`, which executes downloaded code. A pinned
  package version is recommended for production. Set `AI_ASSISTANT_ROOT` to the
  user's authorized workspace path (never a hard-coded machine path).

All discovered MCP tools are classified and unknown tools require approval.
Third-party MCP servers run with the permissions of the current operating-system
user.

---

# AI-Assistant (PT-BR)

Um aplicativo desktop local projetado tanto para trabalho de conhecimento profissional ("Cowork") quanto para engenharia de software ("Code"). Ele utiliza Recuperação Aumentada por Geração (RAG) e um ciclo de agente autônomo para executar tarefas multi-etapas.

## Recursos
- **Motor de Dupla Finalidade:** Otimizado tanto para trabalho de conhecimento (pesquisa, análise, criação de documentos) quanto para engenharia de software (escrita, depuração e entrega de código).
- **Ciclo Agêntico Autônomo:** Opera em um loop de Objetivo -> Plano -> Ferramenta -> Observação -> Resposta para lidar com tarefas complexas e multi-etapas de forma autônoma.
- **Tarefas Paralelas e Agendadas:** Capaz de decompor grandes projetos em componentes para processamento simultâneo e executar tarefas agendadas sem supervisão.
- **Local e Privado:** Todo o processamento, incluindo RAG e inferência de modelos, é feito localmente. Nenhum dado é enviado para a nuvem.
- **Integração com Ollama:** Usa modelos locais para gerar embeddings e sintetizar respostas baseadas no conteúdo dos arquivos.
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
