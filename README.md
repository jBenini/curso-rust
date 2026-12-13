# 🦀 Academia Rust — Do Zero Absoluto à Maestria

Um curso completo, interativo e **100% portável** de programação em **Rust** — projetado para levar qualquer pessoa (mesmo quem nunca escreveu uma linha de código na vida) até o domínio avançado da linguagem, crates do ecossistema real e criação de interfaces gráficas (GUI).

---

## 🚀 Como Usar (Zero Instalação!)

Basta executar o binário portável `curso-rust` diretamente:

```bash
cd ~/curso_rust
./curso-rust
```

O programa iniciará instantaneamente um estúdio interativo local (`http://127.0.0.1:7878`) e abrirá seu navegador automaticamente — funcionando **100% offline**, sem precisar instalar nada.

### Portabilidade Total (Leve no Pen Drive!)
O arquivo executável `curso-rust` foi compilado de forma **100% estática (`static-pie`) e autossuficiente**:
- **Todas as 38 aulas, interface gráfica web, quizzes, dicas, FAQ, catálogo de crates e geradores de projetos estão embutidos dentro do único arquivo `curso-rust`.**
- Você pode copiar **apenas o arquivo `curso-rust`** para um pen drive e rodá-lo em qualquer computador Linux `x86_64` (Ubuntu, Debian, Fedora, Mint, Arch, Alpine, Pop!_OS, WSL etc.) sem depender de bibliotecas externas.
- Seu progresso (`progresso_academia_rust.json`) é salvo automaticamente na mesma pasta onde o binário estiver.
- Se o PC possuir o `rustc` instalado, o estúdio compila e roda seus códigos e testes unitários nativamente; se o PC ainda **não** tiver o Rust instalado, o **Simulador Portátil** entra em ação automaticamente para você estudar sem bloqueios!

---

## 🛠️ Opções de Linha de Comando

| Comando | O que faz |
|---|---|
| `./curso-rust` | Abre o Estúdio Web Interativo completo no navegador |
| `./curso-rust --port 8080` | Escolhe uma porta local específica |
| `./curso-rust --no-open` | Inicia o servidor sem abrir o navegador automaticamente |
| `./curso-rust --cli` | Modo **100% Terminal Interativo** (ótimo para servidores/SSH) |
| `./curso-rust --exportar` | Gera todos os **6 Projetos Cargo Reais** (incluindo apps GUI Desktop com `eframe/egui` e `iced`) na pasta `./projetos_praticos/` |

---

## 📚 O Que Está Incluso no Curso (10 Trilhas • 38 Aulas)

1. **Trilha 1 — Primeiros Passos (Zero Absoluto):** Como o computador pensa, `rustup`/`cargo`, `fn main()`, `println!`, variáveis, imutabilidade, constantes, *shadowing* e tipos primitivos.
2. **Trilha 2 — Lógica, Controle de Fluxo e Funções:** Operadores, `if` como expressão, `loop`/`while`/`for`, intervalos, escopo e *statements* vs *expressions*.
3. **Trilha 3 — Memória, Ownership e Borrowing:** *Stack* vs *Heap*, RAII, semântica de *Move* vs `Copy`, `.clone()`, empréstimos `&T` e `&mut T`, fatias `&str` e `&[T]`.
4. **Trilha 4 — Structs, Enums e Pattern Matching:** Modelagem de domínio, blocos `impl`, métodos, tipos algébricos (`enum`), fim do `null` com `Option<T>`, `match` exaustivo, `if let` e `let else`.
5. **Trilha 5 — Coleções e Tratamento Profissional de Erros:** `Vec<T>`, `String` UTF-8 real, `HashMap` + API `.entry()`, `panic!` vs `Result<T, E>`, operador `?` e design de erros customizados.
6. **Trilha 6 — Abstrações de Custo Zero:** Generics (`<T>`), monomorfização, `trait`, *trait bounds*, polimorfismo estático (`impl Trait`) vs dinâmico (`dyn Trait`) e *Lifetimes* (`'a`).
7. **Trilha 7 — Funcional, Arquitetura e Qualidade:** *Closures* (`Fn`, `FnMut`, `FnOnce`), iteradores *lazy*, módulos, *workspaces* Cargo e testes automatizados (`#[test]`, *doc-tests*).
8. **Trilha 8 — Recursos Avançados:** *Smart Pointers* (`Box`, `Rc`, `RefCell`), *Fearless Concurrency* (`thread`, `mpsc`, `Arc<Mutex<T>>`, `Send`/`Sync`), `async`/`.await`, macros (`macro_rules!`) e `unsafe`/FFI.
9. **Trilha 9 — Crates Interessantes do Mundo Real:** `serde`, `anyhow`, `thiserror`, `clap`, `rayon`, `ratatui`, `tokio`, `reqwest` e `axum`.
10. **Trilha 10 — Criação de Interface Gráfica (GUI) & Projeto Final:** Aplicações Desktop em *Immediate Mode* com `eframe`/`egui`, Arquitetura Reativa Elm com `iced`, comparativo com `Tauri`/`Slint` e Projeto *Capstone* completo!

---

## 💻 Compilando em Windows ou macOS (Opcional)

Como o código-fonte deste projeto utiliza **zero dependências externas** (apenas a biblioteca padrão `std` do Rust), você também pode gerar um `.exe` nativo no Windows ou binário no macOS copiando esta pasta e rodando apenas:

```bash
cargo build --release
```
