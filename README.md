# 🦀 Academia Rust — Do Zero Absoluto à Maestria

Um curso completo, interativo e **100% portável** de programação em **Rust** — projetado para levar qualquer pessoa (mesmo quem nunca escreveu uma linha de código na vida) até o domínio avançado da linguagem, crates do ecossistema real e criação de interfaces gráficas (GUI).

---

## 🚀 Instalação e Como Usar

Este projeto utiliza **zero dependências externas** (apenas a biblioteca padrão `std` do Rust). Para evitar incompatibilidades de CPU (como `Instrução ilegal / core dumped` por diferenças de AVX-512) ou versões diferentes de `glibc`, basta rodar o **instalador nativo** incluso no repositório — ele detecta seu processador, compila o binário otimizado especificamente para a sua máquina em poucos segundos, valida o executável e limpa os arquivos temporários.

### Linux / macOS
```bash
git clone https://github.com/jBenini/curso-rust.git
cd curso-rust
./install.sh
./curso-rust
```
> Se o Rust (`cargo`/`rustc`) ainda não estiver instalado, o próprio `./install.sh` oferece instalá-lo automaticamente via `rustup`. Você também pode usar `./install.sh --run` para compilar e abrir o curso em um único comando.

### Windows (PowerShell)
```powershell
git clone https://github.com/jBenini/curso-rust.git
cd curso-rust
.\install.ps1
.\curso-rust.exe
```
> Caso ainda não tenha o Rust no Windows, instale pelo [rustup.rs](https://rustup.rs) (ou `winget install Rustlang.Rustup`) antes de rodar `.\install.ps1` (ou `.\install.ps1 -Run` para já abrir o curso).

O programa iniciará um estúdio interativo local (`http://127.0.0.1:7878`) e abrirá seu navegador automaticamente — funcionando **100% offline**.

> **Nota sobre seu progresso:** todas as 38 aulas, interface web, quizzes, dicas, FAQ, catálogo de crates e geradores de projetos ficam embutidos no executável `curso-rust`. O progresso (`progresso_academia_rust.json`) e os projetos gerados (`projetos_praticos/`) são salvos automaticamente na mesma pasta onde o binário é executado.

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

## 💾 Gerando um Binário Portável para Pen Drive (Opcional — Linux `x86_64`)

Se você quiser levar apenas o executável único em um pen drive para rodar em outros PCs Linux `x86_64` (mesmo sem Rust instalado — nesse caso, o **Simulador Portátil** entra em ação automaticamente), **não** use o binário padrão compilado com a `glibc` da sua distro ou otimizado para a sua CPU (como CPUs com AVX-512 / distros `x86-64-v4`).

Em vez disso, compile de forma estática com `musl` forçando a arquitetura base `x86-64`:

```bash
rustup target add x86_64-unknown-linux-musl
RUSTFLAGS="-C target-cpu=x86-64" cargo build --release --target x86_64-unknown-linux-musl
cp target/x86_64-unknown-linux-musl/release/curso-rust ./curso-rust
```

> **Dica para repositórios Git:** evite versionar o binário compilado (`curso-rust` / `curso-rust.exe`) e a pasta `target/` no Git para não distribuir executáveis presos a uma CPU ou sistema específico.
