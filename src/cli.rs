use crate::crates_catalog::{CRATES, PROJECT_TEMPLATES};
use crate::faq_errors::FAQ_ITEMS;
use crate::lessons::all_lessons;
use crate::models::Lesson;
use crate::runner::{detect_toolchain, export_project_template, verify_exercise};
use crate::server::portable_data_dir;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

fn html_to_plain_text(html: &str) -> String {
    let mut text = html
        .replace("<h3>", "\n\x1b[1;36m=== ")
        .replace("</h3>", " ===\x1b[0m\n")
        .replace("<h4>", "\n\x1b[1;33m• ")
        .replace("</h4>", "\x1b[0m\n")
        .replace("<li>", "  - ")
        .replace("</li>", "\n")
        .replace("<p>", "")
        .replace("</p>", "\n\n")
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<pre><code>", "\n\x1b[32m────────────────────────────────────────\n")
        .replace("</code></pre>", "\n────────────────────────────────────────\x1b[0m\n")
        .replace("<code>", "\x1b[36m")
        .replace("</code>", "\x1b[0m")
        .replace("<strong>", "\x1b[1m")
        .replace("</strong>", "\x1b[0m");

    // Remove tags HTML restantes
    let mut out = String::with_capacity(text.len());
    let mut in_tag = false;
    for ch in text.chars() {
        if ch == '<' {
            in_tag = true;
        } else if ch == '>' && in_tag {
            in_tag = false;
        } else if !in_tag {
            out.push(ch);
        }
    }

    text = out
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");

    // Colapsa mais de 2 quebras de linha seguidas
    while text.contains("\n\n\n") {
        text = text.replace("\n\n\n", "\n\n");
    }
    text.trim().to_string()
}

fn prompt_line(label: &str) -> String {
    print!("{label}");
    let _ = io::stdout().flush();
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
    s.trim().to_string()
}

fn study_lesson_cli(lesson: &Lesson, base_dir: &Path) {
    let ex_dir = base_dir.join("exercicios_terminal");
    let _ = fs::create_dir_all(&ex_dir);
    let ex_file = ex_dir.join(format!("aula_{:02}_{}.rs", lesson.number, lesson.id));
    if !ex_file.exists() {
        let _ = fs::write(&ex_file, lesson.starter_code);
    }

    loop {
        println!("\n\x1b[1;35m╔══════════════════════════════════════════════════════════════════════╗\x1b[0m");
        println!(
            "\x1b[1;35m║\x1b[0m \x1b[1mAula {:02}: {}\x1b[0m ({})",
            lesson.number, lesson.title, lesson.level
        );
        println!("\x1b[1;35m║\x1b[0m {}", lesson.track_title);
        println!("\x1b[1;35m╚══════════════════════════════════════════════════════════════════════╝\x1b[0m");
        println!("  [1] 📖 Ler Explicação Teórica Completa & Raio-X da Sintaxe");
        println!("  [2] 💡 Ver Dicas de Ouro & Esclarecimento de Dúvidas da Aula");
        println!("  [3] 🧠 Fazer Quiz de Fixação");
        println!("  [4] 🛠️  Ver Enunciado Prático & Caminho do Arquivo .rs");
        println!("  [5] ✅ Verificar Minha Solução ({})", ex_file.display());
        println!("  [6] 🆘 Pedir Dicas Progressivas (1 a 3)");
        println!("  [7] 👁️  Ver Solução Comentada Oficial");
        println!("  [0] ⬅️  Voltar ao Menu de Aulas");

        match prompt_line("\nEscolha uma opção: ").as_str() {
            "1" => {
                println!("\n{}", html_to_plain_text(lesson.theory_html));
                println!("\n\x1b[1;36m=== Raio-X da Sintaxe ===\x1b[0m");
                for item in lesson.syntax_xray {
                    println!("  \x1b[1;33m{}\x1b[0m -> {}", item.token, item.meaning);
                }
                let _ = prompt_line("\n[Pressione ENTER para continuar]");
            }
            "2" => {
                println!("\n\x1b[1;32m=== Dicas de Ouro ===\x1b[0m");
                for (i, tip) in lesson.tips.iter().enumerate() {
                    println!("  {}. {}", i + 1, tip);
                }
                println!("\n\x1b[1;36m=== Dúvidas Frequentes desta Aula ===\x1b[0m");
                for qa in lesson.qa {
                    println!("\n  \x1b[1m❓ {}\x1b[0m\n  💬 {}", qa.question, qa.answer);
                }
                let _ = prompt_line("\n[Pressione ENTER para continuar]");
            }
            "3" => {
                println!("\n\x1b[1;33m🧠 QUIZ:\x1b[0m {}", lesson.quiz.question);
                for (idx, opt) in lesson.quiz.options.iter().enumerate() {
                    println!("  [{}] {}", idx + 1, opt);
                }
                let ans = prompt_line("\nSua resposta (1-4): ");
                if let Ok(n) = ans.parse::<usize>() {
                    if n >= 1 && n - 1 == lesson.quiz.correct_index {
                        println!("\n\x1b[1;32m✅ Correto!\x1b[0m {}", lesson.quiz.explanation);
                    } else {
                        println!(
                            "\n\x1b[1;31m❌ Não foi dessa vez.\x1b[0m A resposta correta é a opção [{}].\n💡 {}",
                            lesson.quiz.correct_index + 1,
                            lesson.quiz.explanation
                        );
                    }
                }
                let _ = prompt_line("\n[Pressione ENTER para continuar]");
            }
            "4" => {
                println!("\n\x1b[1;36m=== Atividade Prática ===\x1b[0m");
                println!("{}", html_to_plain_text(lesson.exercise_prompt_html));
                println!(
                    "\n📂 Edite o arquivo abaixo no seu editor favorito e depois escolha a opção [5]:\n   \x1b[1;32m{}\x1b[0m",
                    ex_file.display()
                );
                let _ = prompt_line("\n[Pressione ENTER para continuar]");
            }
            "5" => {
                match fs::read_to_string(&ex_file) {
                    Ok(code) => {
                        println!("\n⏳ Compilando e verificando seu exercício...");
                        let res = verify_exercise(lesson, &code);
                        if res.passed {
                            println!("\n\x1b[1;32m{}\x1b[0m", res.feedback);
                        } else {
                            println!("\n\x1b[1;31m❌ {}\x1b[0m", res.feedback);
                        }
                        if !res.stdout.trim().is_empty() {
                            println!("\n--- Saída do Programa (stdout) ---\n{}", res.stdout);
                        }
                        if !res.stderr.trim().is_empty() {
                            println!("\n--- Mensagem do Compilador ---\n{}", res.stderr);
                        }
                        if !res.test_output.trim().is_empty() {
                            println!("\n--- Resultado dos Testes ---\n{}", res.test_output);
                        }
                        for h in &res.pt_hints {
                            println!("\n\x1b[1;33m🇵🇹 Professor Rust:\x1b[0m {h}");
                        }
                    }
                    Err(e) => println!("Erro ao ler {}: {e}", ex_file.display()),
                }
                let _ = prompt_line("\n[Pressione ENTER para continuar]");
            }
            "6" => {
                for (i, h) in lesson.hints.iter().enumerate() {
                    println!("\n💡 \x1b[1mDica {}:\x1b[0m {}", i + 1, h);
                    if i + 1 < lesson.hints.len() {
                        let more = prompt_line("Deseja ver a próxima dica? (s/N): ");
                        if !more.eq_ignore_ascii_case("s") {
                            break;
                        }
                    }
                }
                let _ = prompt_line("\n[Pressione ENTER para continuar]");
            }
            "7" => {
                println!("\n\x1b[1;32m=== Solução Oficial Comentada ===\x1b[0m\n");
                println!("{}", lesson.solution_code);
                println!("\n\x1b[1mExplicação:\x1b[0m {}", lesson.solution_explanation);
                let _ = prompt_line("\n[Pressione ENTER para continuar]");
            }
            "0" | "" => break,
            _ => println!("Opção inválida."),
        }
    }
}

pub fn run_cli_mode() {
    let lessons = all_lessons();
    let base_dir = portable_data_dir();
    let tc = detect_toolchain();

    loop {
        println!("\n\x1b[1;33m╔══════════════════════════════════════════════════════════════════════╗\x1b[0m");
        println!("\x1b[1;33m║       🦀 ACADEMIA RUST — MODO TERMINAL INTERATIVO (--cli) 🦀         ║\x1b[0m");
        println!("\x1b[1;33m╚══════════════════════════════════════════════════════════════════════╝\x1b[0m");
        println!("  Compilador: {}", tc.rustc_version);
        println!("  Diretório:  {}\n", base_dir.display());
        println!("  [1] 📚 Listar as {} Aulas (10 Trilhas) e Estudar", lessons.len());
        println!("  [2] 📦 Catálogo de Crates Interessantes ({} Crates)", CRATES.len());
        println!(
            "  [3] 🖥️  Gerar Projetos Cargo Práticos no Disco (GUI egui, GUI iced, TUI, Web, CLI)"
        );
        println!("  [4] 🩺 Tira-Dúvidas & Dicionário de Erros do Compilador");
        println!("  [0] 🚪 Sair");

        match prompt_line("\nEscolha uma opção: ").as_str() {
            "1" => {
                let mut current_track = 0;
                for l in &lessons {
                    if l.track_number != current_track {
                        current_track = l.track_number;
                        println!("\n\x1b[1;36m{}\x1b[0m", l.track_title);
                    }
                    println!("  [{:02}] {} — \x1b[2m{}\x1b[0m", l.number, l.title, l.level);
                }
                let choice = prompt_line("\nDigite o número da aula (1-38) ou ENTER para voltar: ");
                if let Ok(num) = choice.parse::<usize>() {
                    if let Some(lesson) = lessons.iter().find(|l| l.number == num) {
                        study_lesson_cli(lesson, &base_dir);
                    } else {
                        println!("Aula não encontrada.");
                    }
                }
            }
            "2" => {
                println!("\n\x1b[1;36m=== Catálogo de Crates Essenciais do Ecossistema Rust ===\x1b[0m");
                for (i, c) in CRATES.iter().enumerate() {
                    println!(
                        "\n\x1b[1;33m{}. {} [{}]\x1b[0m — {}\n   Comando: \x1b[32m{}\x1b[0m\n   Por que usar: {}",
                        i + 1,
                        c.name,
                        c.category,
                        c.tagline,
                        c.cargo_add_cmd,
                        c.why_use_it
                    );
                }
                let _ = prompt_line("\n[Pressione ENTER para voltar]");
            }
            "3" => {
                println!("\n\x1b[1;36m=== Gerador de Projetos Cargo Reais (Crates & GUI Desktop) ===\x1b[0m");
                for (i, p) in PROJECT_TEMPLATES.iter().enumerate() {
                    println!(
                        "  [{}] \x1b[1m{}\x1b[0m ({}) — Crates: {}",
                        i + 1,
                        p.title,
                        p.category,
                        p.crates_used.join(", ")
                    );
                }
                println!("  [A] Exportar TODOS os {} projetos de uma vez", PROJECT_TEMPLATES.len());
                let sel = prompt_line("\nEscolha um número, 'A' para todos, ou ENTER para voltar: ");
                if sel.eq_ignore_ascii_case("a") {
                    for p in PROJECT_TEMPLATES {
                        match export_project_template(p, &base_dir) {
                            Ok(path) => println!("  ✅ Gerado: {}", path.display()),
                            Err(e) => println!("  ❌ Erro em {}: {}", p.id, e),
                        }
                    }
                } else if let Ok(idx) = sel.parse::<usize>() {
                    if idx >= 1 && idx <= PROJECT_TEMPLATES.len() {
                        let p = &PROJECT_TEMPLATES[idx - 1];
                        match export_project_template(p, &base_dir) {
                            Ok(path) => {
                                println!("\n✅ Projeto criado com sucesso em: \x1b[1;32m{}\x1b[0m", path.display());
                                println!("👉 Como rodar: cd {} && {}", path.display(), p.how_to_run);
                            }
                            Err(e) => println!("❌ Erro: {e}"),
                        }
                    }
                }
                let _ = prompt_line("\n[Pressione ENTER para voltar]");
            }
            "4" => {
                println!("\n\x1b[1;36m=== Tira-Dúvidas & Erros Comuns do Compilador ===\x1b[0m");
                for (i, f) in FAQ_ITEMS.iter().enumerate() {
                    let badge = if f.error_code.is_empty() {
                        f.category.to_string()
                    } else {
                        format!("{} | {}", f.error_code, f.category)
                    };
                    println!("  [{:02}] [{}] {}", i + 1, badge, f.question);
                }
                let sel = prompt_line("\nDigite o número da dúvida para ler a resposta ou ENTER: ");
                if let Ok(idx) = sel.parse::<usize>() {
                    if idx >= 1 && idx <= FAQ_ITEMS.len() {
                        let f = &FAQ_ITEMS[idx - 1];
                        println!("\n\x1b[1;33m❓ {}\x1b[0m\n", f.question);
                        println!("{}", html_to_plain_text(f.answer_html));
                        if !f.bad_example.is_empty() {
                            println!("\n\x1b[31m--- Exemplo com Problema ---\n{}\x1b[0m", f.bad_example);
                        }
                        if !f.good_example.is_empty() {
                            println!("\n\x1b[32m--- Exemplo Correto / Idiomático ---\n{}\x1b[0m", f.good_example);
                        }
                        let _ = prompt_line("\n[Pressione ENTER para continuar]");
                    }
                }
            }
            "0" => {
                println!("Bons estudos e excelente jornada em Rust! 🦀");
                break;
            }
            _ => {}
        }
    }
}
