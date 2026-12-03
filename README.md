# AI-Assistant

A local desktop application for Windows designed for efficient file search and Generation-Augmented Retrieval (RAG).

## Features
- **Local Search:** Finds files by name, metadata, and content in user-selected folders.
- **Privacy:** All processing is done locally. No data is sent to the cloud.
- **Ollama Integration:** Uses local models to generate embeddings and synthesize responses based on file content.
- **Verifiable Sources:** Returns excerpts and direct paths for each result found.

## Architecture
- **Backend:** Developed in Rust for high performance and memory safety.
- **Frontend:** Native desktop interface for Windows (Tauri).
- **Indexing:** Processes and fragments documents (PDF, DOCX, TXT) for fast searching.

## How to Use
1. Install [Ollama](https://ollama.com/) and download the necessary models (`nomic-embed-text` and `llama3`).
   - To run Ollama, ensure the service is active.
   - Run the following commands to pull the required models:
     ```bash
     ollama pull nomic-embed-text
     ollama pull llama3
     ```
2. Configure the indexing folders in the `config.json` file.
3. Run the application to start searching your local documents.

## Desktop development and Windows build

The desktop app is built with Tauri 2 and Vite. Install Node.js and Rust, then run:

```bash
npm ci
npm run tauri:dev
```

The current desktop UI lets you choose local folders and search filenames inside
them. Folder settings are stored in the operating system's per-user app-data
directory. Semantic search and Ollama responses are not yet exposed in the UI.

To create a Windows installer locally, run `npm ci` and `npm run tauri:build`
on Windows with the Microsoft C++ Build Tools, the Rust MSVC toolchain, and
WebView2 installed. This produces an NSIS installer under
`target/release/bundle/nsis/`. The manual or tagged GitHub Actions workflow
builds the installer on a Windows runner and uploads it as an artifact.

On Ubuntu, the standalone Windows executable can also be cross-compiled with
`cargo-xwin`:

```bash
sudo apt install clang lld llvm
rustup target add x86_64-pc-windows-msvc
cargo install --locked cargo-xwin
npm ci
npm run tauri:build -- --runner cargo-xwin --target x86_64-pc-windows-msvc --no-bundle --ci
```

The resulting `ai-assistant.exe` is written to
`target/x86_64-pc-windows-msvc/release/`. Windows needs the WebView2 Runtime to
launch the app.

---

# AI-Assistant (PT-BR)

Um aplicativo desktop local para Windows projetado para busca eficiente de arquivos e Geração-Aumentada de Recuperação (RAG).

## Recursos
- **Busca Local:** Encontra arquivos por nome, metadados e conteúdo em pastas selecionadas pelo usuário.
- **Privacidade:** Todo o processamento é feito localmente. Nenhum dado é enviado para a nuvem.
- **Integração com Ollama:** Usa modelos locais para gerar embeddings e sintetizar respostas baseadas no conteúdo dos arquivos.
- **Fontes Verificáveis:** Retorna trechos e caminhos diretos para cada resultado encontrado.

## Arquitetura
- **Backend:** Desenvolvido em Rust para alto desempenho e segurança de memória.
- **Frontend:** Interface desktop nativa para Windows (Tauri).
- **Indexação:** Processa e fragmenta documentos (PDF, DOCX, TXT) para busca rápida.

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