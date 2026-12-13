# App Desktop Reativo (iced 0.13): Controle Financeiro Pessoal (Arquitetura Elm)

**Categoria:** GUI Desktop | **Nível:** Intermediário

**Crates utilizadas:** `iced`

## Sobre este Projeto Prático
Aplicativo Desktop construído com `iced` usando a famosa Arquitetura Elm (Estado -> Mensagem -> Update -> View). Permite lançar Receitas e Despesas com validação numérica amigável, calcula Total de Entradas, Saídas e Saldo Líquido com cores dinâmicas (verde/vermelho) e permite excluir lançamentos individualmente.

## Como Baixar as Crates e Executar
Abra um terminal nesta pasta (`cd /home/joao/curso_rust/projetos_praticos/gui-iced-financas`) com conexão à internet (na primeira vez o Cargo baixará e compilará as crates do `crates.io` automaticamente) e execute:

```bash
No diretório exportado, execute `cargo run`. A primeira compilação do `iced` prepara o motor gráfico (wgpu/tiny-skia) e em seguida abre a janela reativa nativa.
```
