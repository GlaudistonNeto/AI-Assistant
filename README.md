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
2. Configure the indexing folders in the `config.json` file.
3. Run the application to start searching your local documents.
