# Interface Gráfica no Terminal (ratatui + crossterm): Monitor e Dashboard Interativo

**Categoria:** Terminal / TUI | **Nível:** Intermediário

**Crates utilizadas:** `ratatui`, `crossterm`

## Sobre este Projeto Prático
Um painel visual interativo direto no terminal (como `htop` ou `lazygit`)! Possui barra de abas superior (`Tab` ou `1`/`2`), medidores visuais (Gauges) de CPU e Memória em tempo real, lista de processos/serviços navegável pelas setas `↑`/`↓`, ativação/pausa de serviços com `Espaço` e restauração limpa do terminal ao sair com `q`.

## Como Baixar as Crates e Executar
Abra um terminal nesta pasta (`cd /home/joao/curso_rust/projetos_praticos/tui-ratatui-dashboard`) com conexão à internet (na primeira vez o Cargo baixará e compilará as crates do `crates.io` automaticamente) e execute:

```bash
Execute `cargo run` dentro de um terminal real (ex: GNOME Terminal, Konsole, Alacritty, Kitty, Windows Terminal ou iTerm2). Use `↑`/`↓` para navegar, `Espaço` para alternar um serviço, `Tab` para trocar de aba e `q` para sair.
```
