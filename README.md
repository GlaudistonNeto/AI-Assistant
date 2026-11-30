# AI-Assistant

Um aplicativo desktop local para Windows projetado para busca de arquivos eficiente e Recuperação Aumentada por Geração (RAG).

## Funcionalidades
- **Busca Local:** Encontra arquivos por nome, metadados e conteúdo em pastas selecionadas pelo usuário.
- **Privacidade:** Todo o processamento é feito localmente. Nenhum dado é enviado para a nuvem.
- **Integração com Ollama:** Utiliza modelos locais para gerar embeddings e sintetizar respostas baseadas no conteúdo dos arquivos.
- **Fontes Verificáveis:** Retorna trechos e caminhos diretos para cada resultado encontrado.

## Arquitetura
- **Backend:** Desenvolvido em Rust para alta performance e segurança de memória.
- **Frontend:** Interface desktop nativa para Windows (Tauri).
- **Indexação:** Processa e fragmenta documentos (PDF, DOCX, TXT) para busca rápida.

## Como usar
1. Instale o [Ollama](https://ollama.com/) e baixe os modelos necessários (`nomic-embed-text` e `llama3`).
2. Configure as pastas de indexação no arquivo `config.json`.
3. Execute o aplicativo para começar a pesquisar seus documentos locais.
