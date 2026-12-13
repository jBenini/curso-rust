# API Web REST Assíncrona (axum + tokio + serde): Servidor HTTP Moderno em Memória

**Categoria:** Web & Backend | **Nível:** Intermediário

**Crates utilizadas:** `axum`, `tokio`, `serde`, `serde_json`

## Sobre este Projeto Prático
Um servidor HTTP REST assíncrono completo usando `axum` e `tokio`! Demonstra compartilhamento seguro de estado concorrente entre múltiplas conexões simultâneas usando `Arc<RwLock<Vec<Item>>>`, validação de JSON de entrada, códigos de status HTTP corretos (`200 OK`, `201 Created`, `400 Bad Request`) e endpoints `GET /saude`, `GET /itens` e `POST /itens`.

## Como Baixar as Crates e Executar
Abra um terminal nesta pasta (`cd /home/joao/curso_rust/projetos_praticos/web-axum-tokio`) com conexão à internet (na primeira vez o Cargo baixará e compilará as crates do `crates.io` automaticamente) e execute:

```bash
Inicie o servidor com `cargo run` (ele escutará em `http://127.0.0.1:3000`). Em outro terminal, teste com `curl`:
• `curl http://127.0.0.1:3000/saude`
• `curl http://127.0.0.1:3000/itens`
• `curl -X POST http://127.0.0.1:3000/itens -H "Content-Type: application/json" -d '{"nome":"Livro de Rust","quantidade":3}'`
```
