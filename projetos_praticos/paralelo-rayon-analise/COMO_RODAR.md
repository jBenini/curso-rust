# Processamento Paralelo Multi-Core (rayon): Benchmark Sequencial vs Paralelo em Milhões de Dados

**Categoria:** Paralelismo & Performance | **Nível:** Iniciante / Intermediário

**Crates utilizadas:** `rayon`

## Sobre este Projeto Prático
Veja todos os núcleos do seu processador trabalhando juntos com segurança total de memória! Este projeto gera milhões de registros numéricos, executa exatamente o mesmo pipeline pesado de análise com `.iter()` (1 núcleo) e com `.par_iter()` (todos os núcleos via `rayon`), verifica que os resultados matemáticos são idênticos e mede o ganho real de velocidade!

## Como Baixar as Crates e Executar
Abra um terminal nesta pasta (`cd /home/joao/curso_rust/projetos_praticos/paralelo-rayon-analise`) com conexão à internet (na primeira vez o Cargo baixará e compilará as crates do `crates.io` automaticamente) e execute:

```bash
Para medir a performance real do Rust com otimizações máximas do LLVM, execute:
`cargo run --release`
(Você também pode comparar com `cargo run` sem `--release` para ver a diferença impressionante do otimizador!)
```
