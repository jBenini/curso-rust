mod cli;
mod crates_catalog;
mod faq_errors;
mod lessons;
mod models;
mod runner;
mod server;

use crates_catalog::PROJECT_TEMPLATES;
use runner::export_project_template;
use server::{portable_data_dir, start_web_studio};
use std::env;

fn print_help() {
    println!("🦀 Academia Rust — Curso Interativo Completo (100% Portátil)");
    println!();
    println!("USO:");
    println!("  ./curso-rust                  Inicia o Estúdio Web Interativo e abre o navegador");
    println!("  ./curso-rust --port 8080      Inicia o Estúdio Web em uma porta específica");
    println!("  ./curso-rust --no-open        Inicia o servidor local sem abrir o navegador automaticamente");
    println!("  ./curso-rust --cli            Inicia o Modo Terminal Interativo (ideal para SSH/TTY)");
    println!("  ./curso-rust --exportar       Gera todos os 6 projetos Cargo reais (GUI/TUI/CLI/Web) em ./projetos_praticos/");
    println!("  ./curso-rust --ajuda          Exibe esta mensagem de ajuda");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut port: Option<u16> = None;
    let mut auto_open = true;
    let mut cli_mode = false;
    let mut export_only = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--cli" | "--terminal" | "-c" => cli_mode = true,
            "--no-open" => auto_open = false,
            "--exportar" | "--export-projects" => export_only = true,
            "--port" | "-p" => {
                if i + 1 < args.len() {
                    port = args[i + 1].parse::<u16>().ok();
                    i += 1;
                }
            }
            "--help" | "-h" | "--ajuda" => {
                print_help();
                return;
            }
            _ => {}
        }
        i += 1;
    }

    if export_only {
        let base = portable_data_dir();
        println!("📦 Exportando projetos práticos Cargo para {}/projetos_praticos/ ...", base.display());
        for tpl in PROJECT_TEMPLATES {
            match export_project_template(tpl, &base) {
                Ok(dir) => println!("  ✅ {} -> {}", tpl.title, dir.display()),
                Err(e) => eprintln!("  ❌ {}: {}", tpl.id, e),
            }
        }
        return;
    }

    if cli_mode {
        cli::run_cli_mode();
        return;
    }

    if let Err(e) = start_web_studio(port, auto_open) {
        eprintln!("❌ Erro ao iniciar o Estúdio Web: {e}");
        eprintln!("💡 Iniciando automaticamente o Modo Terminal Interativo (--cli)...");
        cli::run_cli_mode();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_curriculum_integrity_and_all_solutions() {
        let all = lessons::all_lessons();
        assert_eq!(all.len(), 38, "O curso deve ter exatamente 38 aulas completas");

        for (idx, lesson) in all.iter().enumerate() {
            assert_eq!(
                lesson.number,
                idx + 1,
                "Numeração sequencial incorreta na aula {}",
                lesson.id
            );
            assert!(!lesson.theory_html.trim().is_empty(), "Teoria vazia em {}", lesson.id);
            assert!(!lesson.syntax_xray.is_empty(), "Raio-X vazio em {}", lesson.id);
            assert!(!lesson.tips.is_empty(), "Dicas vazias em {}", lesson.id);
            assert!(!lesson.qa.is_empty(), "Q&A vazio em {}", lesson.id);
            assert!(
                lesson.quiz.options.len() >= 3 && lesson.quiz.correct_index < lesson.quiz.options.len(),
                "Quiz inválido em {}",
                lesson.id
            );
            assert!(!lesson.hints.is_empty(), "Hints vazios em {}", lesson.id);
            assert_ne!(
                lesson.starter_code.trim(),
                lesson.solution_code.trim(),
                "starter_code não pode ser idêntico ao solution_code na aula {}",
                lesson.id
            );

            if let Some(pid) = lesson.related_project_id {
                assert!(
                    PROJECT_TEMPLATES.iter().any(|p| p.id == pid),
                    "related_project_id '{}' na aula {} não existe em PROJECT_TEMPLATES",
                    pid,
                    lesson.id
                );
            }

            let starter_res = runner::verify_exercise(lesson, lesson.starter_code);
            assert!(
                !starter_res.passed,
                "O starter_code da Aula {:02} ({}) NÃO deveria passar sem o aluno resolver o exercício!",
                lesson.number,
                lesson.id
            );

            let res = runner::verify_exercise(lesson, lesson.solution_code);
            assert!(
                res.passed,
                "Falha na solução oficial da Aula {:02} ({}):\nFeedback: {}\nStdout: {}\nStderr: {}\nTest Output: {}",
                lesson.number,
                lesson.id,
                res.feedback,
                res.stdout,
                res.stderr,
                res.test_output
            );
        }
    }
}
