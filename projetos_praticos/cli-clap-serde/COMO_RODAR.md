# Ferramenta CLI Profissional (clap + serde + serde_json + anyhow): Cofre de Notas & Tarefas em JSON

**Categoria:** Linha de Comando (CLI) | **Nível:** Iniciante / Intermediário

**Crates utilizadas:** `clap`, `serde`, `serde_json`, `anyhow`

## Sobre este Projeto Prático
Uma ferramenta de linha de comando digna de produção! Usa subcomandos tipados (`adicionar`, `listar`, `concluir`, `buscar`), gera `--help` automático em português, persiste todas as notas e tarefas em um arquivo `cofre_notas.json` formatado e trata erros de I/O com mensagens claras via `anyhow`.

## Como Baixar as Crates e Executar
Abra um terminal nesta pasta (`cd /home/joao/curso_rust/projetos_praticos/cli-clap-serde`) com conexão à internet (na primeira vez o Cargo baixará e compilará as crates do `crates.io` automaticamente) e execute:

```bash
Teste os subcomandos passando argumentos após `--`, por exemplo:
• `cargo run -- --help`
• `cargo run -- adicionar "Estudar traits em Rust" --tag rust`
• `cargo run -- listar`
• `cargo run -- buscar rust`
• `cargo run -- concluir 1`
```
