use crate::models::{json_escape, json_str_array, Lesson, ProjectTemplate};
use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug)]
pub struct ToolchainStatus {
    pub has_rustc: bool,
    pub rustc_version: String,
    pub has_cargo: bool,
    pub cargo_version: String,
}

impl ToolchainStatus {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"has_rustc\":{},\"rustc_version\":{},\"has_cargo\":{},\"cargo_version\":{}}}",
            self.has_rustc,
            json_escape(&self.rustc_version),
            self.has_cargo,
            json_escape(&self.cargo_version)
        )
    }
}

pub fn detect_toolchain() -> ToolchainStatus {
    let rustc_out = Command::new("rustc").arg("--version").output();
    let (has_rustc, rustc_version) = match rustc_out {
        Ok(o) if o.status.success() => (
            true,
            String::from_utf8_lossy(&o.stdout).trim().to_string(),
        ),
        _ => (false, String::from("Não detectado (Modo Simulador Portátil ativo)")),
    };

    let cargo_out = Command::new("cargo").arg("--version").output();
    let (has_cargo, cargo_version) = match cargo_out {
        Ok(o) if o.status.success() => (
            true,
            String::from_utf8_lossy(&o.stdout).trim().to_string(),
        ),
        _ => (false, String::from("Não detectado")),
    };

    ToolchainStatus {
        has_rustc,
        rustc_version,
        has_cargo,
        cargo_version,
    }
}

struct TempSandbox {
    dir: PathBuf,
}

impl TempSandbox {
    fn new() -> Result<Self, String> {
        let id = RUN_COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = env::temp_dir().join(format!(
            "academia_rust_{}_{}_{}",
            std::process::id(),
            nanos,
            id
        ));
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Falha ao criar diretório temporário de compilação: {e}"))?;
        Ok(Self { dir })
    }
}

impl Drop for TempSandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[derive(Clone, Debug)]
pub struct ExecutionResult {
    pub success: bool,
    pub compiled: bool,
    pub timed_out: bool,
    pub simulated: bool,
    pub stdout: String,
    pub stderr: String,
    pub pt_hints: Vec<String>,
    pub duration_ms: u128,
}

impl ExecutionResult {
    pub fn to_json(&self) -> String {
        let hints_refs: Vec<&str> = self.pt_hints.iter().map(|s| s.as_str()).collect();
        format!(
            "{{\"success\":{},\"compiled\":{},\"timed_out\":{},\"simulated\":{},\"stdout\":{},\"stderr\":{},\"pt_hints\":{},\"duration_ms\":{}}}",
            self.success,
            self.compiled,
            self.timed_out,
            self.simulated,
            json_escape(&self.stdout),
            json_escape(&self.stderr),
            json_str_array(&hints_refs),
            self.duration_ms
        )
    }
}

#[derive(Clone, Debug)]
pub struct VerificationResult {
    pub passed: bool,
    pub simulated: bool,
    pub feedback: String,
    pub stdout: String,
    pub stderr: String,
    pub test_output: String,
    pub pt_hints: Vec<String>,
}

impl VerificationResult {
    pub fn to_json(&self) -> String {
        let hints_refs: Vec<&str> = self.pt_hints.iter().map(|s| s.as_str()).collect();
        format!(
            "{{\"passed\":{},\"simulated\":{},\"feedback\":{},\"stdout\":{},\"stderr\":{},\"test_output\":{},\"pt_hints\":{}}}",
            self.passed,
            self.simulated,
            json_escape(&self.feedback),
            json_escape(&self.stdout),
            json_escape(&self.stderr),
            json_escape(&self.test_output),
            json_str_array(&hints_refs)
        )
    }
}

fn read_capped<R: Read + Send + 'static>(mut reader: R, max_bytes: usize) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut buf = Vec::with_capacity(4096);
        let mut chunk = [0u8; 4096];
        loop {
            match reader.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    let remaining = max_bytes.saturating_sub(buf.len());
                    let take = n.min(remaining);
                    buf.extend_from_slice(&chunk[..take]);
                    if buf.len() >= max_bytes {
                        // Drena o restante para não bloquear o processo filho
                        while let Ok(k) = reader.read(&mut chunk) {
                            if k == 0 {
                                break;
                            }
                        }
                        let mut s = String::from_utf8_lossy(&buf).into_owned();
                        s.push_str("\n... [saída truncada pelo limite de segurança de 48 KB]");
                        return s;
                    }
                }
                Err(_) => break,
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    })
}

fn run_binary_with_timeout(bin_path: &Path, args: &[&str], timeout: Duration) -> Result<(bool, bool, String, String), String> {
    let mut cmd = Command::new(bin_path);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Falha ao iniciar o programa compilado: {e}"))?;

    let stdout_pipe = child.stdout.take().ok_or("Falha ao capturar stdout")?;
    let stderr_pipe = child.stderr.take().ok_or("Falha ao capturar stderr")?;

    let out_handle = read_capped(stdout_pipe, 49152);
    let err_handle = read_capped(stderr_pipe, 49152);

    let start = Instant::now();
    let mut timed_out = false;
    let mut ok_exit = false;

    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                ok_exit = status.success();
                break;
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    timed_out = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(e) => return Err(format!("Erro aguardando execução: {e}")),
        }
    }

    let stdout = out_handle.join().unwrap_or_default();
    let mut stderr = err_handle.join().unwrap_or_default();
    if timed_out {
        if !stderr.is_empty() {
            stderr.push('\n');
        }
        stderr.push_str(
            "⏱️ Tempo limite excedido (4 segundos)! Seu código provavelmente entrou em um laço infinito (loop/while sem condição de parada ou sem atualizar o contador).",
        );
    }

    Ok((ok_exit && !timed_out, timed_out, stdout, stderr))
}

fn bin_filename(base: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

pub fn run_code(code: &str) -> ExecutionResult {
    let start = Instant::now();
    let tc = detect_toolchain();
    if !tc.has_rustc {
        return simulate_offline_execution(code, start.elapsed().as_millis());
    }

    let sandbox = match TempSandbox::new() {
        Ok(s) => s,
        Err(e) => {
            return ExecutionResult {
                success: false,
                compiled: false,
                timed_out: false,
                simulated: false,
                stdout: String::new(),
                stderr: e,
                pt_hints: vec![],
                duration_ms: start.elapsed().as_millis(),
            }
        }
    };

    let src_path = sandbox.dir.join("main.rs");
    let bin_path = sandbox.dir.join(bin_filename("programa"));

    if let Err(e) = fs::write(&src_path, code) {
        return ExecutionResult {
            success: false,
            compiled: false,
            timed_out: false,
            simulated: false,
            stdout: String::new(),
            stderr: format!("Erro ao gravar código-fonte temporário: {e}"),
            pt_hints: vec![],
            duration_ms: start.elapsed().as_millis(),
        };
    }

    let compile_out = Command::new("rustc")
        .arg("--edition")
        .arg("2021")
        .arg("--color")
        .arg("never")
        .arg(&src_path)
        .arg("-o")
        .arg(&bin_path)
        .output();

    match compile_out {
        Err(e) => ExecutionResult {
            success: false,
            compiled: false,
            timed_out: false,
            simulated: false,
            stdout: String::new(),
            stderr: format!("Erro ao invocar rustc: {e}"),
            pt_hints: vec![],
            duration_ms: start.elapsed().as_millis(),
        },
        Ok(out) if !out.status.success() => {
            let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
            let pt_hints = translate_compiler_errors(&stderr, code);
            ExecutionResult {
                success: false,
                compiled: false,
                timed_out: false,
                simulated: false,
                stdout: String::new(),
                stderr,
                pt_hints,
                duration_ms: start.elapsed().as_millis(),
            }
        }
        Ok(compile_ok) => {
            let compile_warnings = String::from_utf8_lossy(&compile_ok.stderr).into_owned();
            match run_binary_with_timeout(&bin_path, &[], Duration::from_secs(4)) {
                Ok((ok_exit, timed_out, stdout, run_stderr)) => {
                    let combined_stderr = if compile_warnings.trim().is_empty() {
                        run_stderr
                    } else if run_stderr.trim().is_empty() {
                        compile_warnings
                    } else {
                        format!("{compile_warnings}\n{run_stderr}")
                    };
                    let mut pt_hints = translate_compiler_errors(&combined_stderr, code);
                    if !ok_exit && combined_stderr.contains("panicked at") {
                        pt_hints.push("💥 Seu programa compilou, mas sofreu um 'panic!' durante a execução (ex: divisão por zero, índice fora dos limites de um vetor, ou .unwrap() em um valor None/Err). Leia a linha indicada em 'panicked at' acima!".to_string());
                    }
                    ExecutionResult {
                        success: ok_exit,
                        compiled: true,
                        timed_out,
                        simulated: false,
                        stdout,
                        stderr: combined_stderr,
                        pt_hints,
                        duration_ms: start.elapsed().as_millis(),
                    }
                }
                Err(e) => ExecutionResult {
                    success: false,
                    compiled: true,
                    timed_out: false,
                    simulated: false,
                    stdout: String::new(),
                    stderr: e,
                    pt_hints: vec![],
                    duration_ms: start.elapsed().as_millis(),
                },
            }
        }
    }
}

fn normalize_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn contains_pattern_flexible(code: &str, pat: &str) -> bool {
    if code.contains(pat) {
        return true;
    }
    let norm_code = normalize_ws(code);
    let norm_pat = normalize_ws(pat);
    norm_code.contains(&norm_pat)
}

/// Remove comentários de linha (`// ...`) para não acusar falso positivo em `forbidden_patterns`.
fn strip_comments(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    for line in code.lines() {
        if let Some(idx) = line.find("//") {
            out.push_str(&line[..idx]);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

pub fn verify_exercise(lesson: &Lesson, code: &str) -> VerificationResult {
    if code.trim().is_empty() {
        return VerificationResult {
            passed: false,
            simulated: false,
            feedback: "O editor está vazio! Escreva sua solução antes de verificar.".to_string(),
            stdout: String::new(),
            stderr: String::new(),
            test_output: String::new(),
            pt_hints: vec![],
        };
    }

    let code_no_comments = strip_comments(code);

    for &forbidden in lesson.forbidden_patterns {
        if !forbidden.is_empty() && code_no_comments.contains(forbidden) {
            return VerificationResult {
                passed: false,
                simulated: false,
                feedback: format!(
                    "Quase lá! Seu código ainda contém `{forbidden}`, que precisa ser substituído pela implementação completa da atividade."
                ),
                stdout: String::new(),
                stderr: String::new(),
                test_output: String::new(),
                pt_hints: vec![format!(
                    "Procure por `{forbidden}` no seu código e substitua pela lógica pedida no enunciado."
                )],
            };
        }
    }

    for &req in lesson.required_patterns {
        let target_src = if req.contains("//") {
            code
        } else {
            &code_no_comments
        };
        if !req.is_empty() && !contains_pattern_flexible(target_src, req) {
            return VerificationResult {
                passed: false,
                simulated: false,
                feedback: format!(
                    "Esta aula pratica especificamente o recurso `{req}`, mas ele ainda não foi encontrado no seu código."
                ),
                stdout: String::new(),
                stderr: String::new(),
                test_output: String::new(),
                pt_hints: vec![format!(
                    "Certifique-se de utilizar `{req}` conforme ensinado na explicação da aula (use o botão '💡 Pedir Dica' se precisar de orientação!)."
                )],
            };
        }
    }

    let tc = detect_toolchain();
    if !tc.has_rustc {
        return verify_exercise_offline(lesson, code);
    }

    // 1. Compila e executa o código principal do aluno
    let exec = run_code(code);
    if !exec.compiled {
        return VerificationResult {
            passed: false,
            simulated: false,
            feedback: "O compilador Rust encontrou um erro no seu código. Veja a mensagem e a tradução do Professor Rust abaixo!".to_string(),
            stdout: exec.stdout,
            stderr: exec.stderr,
            test_output: String::new(),
            pt_hints: exec.pt_hints,
        };
    }

    if !exec.success {
        return VerificationResult {
            passed: false,
            simulated: false,
            feedback: if exec.timed_out {
                "Seu código compilou, mas entrou em um laço infinito e excedeu o limite de tempo.".to_string()
            } else {
                "Seu código compilou, mas encerrou com erro durante a execução (panic).".to_string()
            },
            stdout: exec.stdout,
            stderr: exec.stderr,
            test_output: String::new(),
            pt_hints: exec.pt_hints,
        };
    }

    // 2. Verifica saídas esperadas no stdout
    for &expected in lesson.expected_stdout {
        if !expected.is_empty() && !exec.stdout.contains(expected) {
            return VerificationResult {
                passed: false,
                simulated: false,
                feedback: format!(
                    "Seu código compilou e rodou, mas a saída impressa no console ainda não contém `{expected}`."
                ),
                stdout: exec.stdout,
                stderr: exec.stderr,
                test_output: String::new(),
                pt_hints: vec![format!(
                    "Verifique o texto ou valor impresso pelo `println!`. Esperávamos encontrar: `{expected}`."
                )],
            };
        }
    }

    // 3. Se houver bateria de testes automatizados (test_harness), compila e roda com `rustc --test`
    let mut test_output = String::new();
    if !lesson.test_harness.trim().is_empty() {
        let sandbox = match TempSandbox::new() {
            Ok(s) => s,
            Err(e) => {
                return VerificationResult {
                    passed: false,
                    simulated: false,
                    feedback: e,
                    stdout: exec.stdout,
                    stderr: exec.stderr,
                    test_output: String::new(),
                    pt_hints: vec![],
                }
            }
        };

        let combined_source = format!(
            "#![allow(dead_code, unused_imports, unused_variables)]\n{}\n\n{}\n",
            code, lesson.test_harness
        );
        let test_src = sandbox.dir.join("test_suite.rs");
        let test_bin = sandbox.dir.join(bin_filename("test_runner"));

        if let Err(e) = fs::write(&test_src, &combined_source) {
            return VerificationResult {
                passed: false,
                simulated: false,
                feedback: format!("Erro interno ao preparar suíte de testes: {e}"),
                stdout: exec.stdout,
                stderr: exec.stderr,
                test_output: String::new(),
                pt_hints: vec![],
            };
        }

        let compile_tests = Command::new("rustc")
            .arg("--edition")
            .arg("2021")
            .arg("--test")
            .arg("--color")
            .arg("never")
            .arg(&test_src)
            .arg("-o")
            .arg(&test_bin)
            .output();

        match compile_tests {
            Err(e) => {
                return VerificationResult {
                    passed: false,
                    simulated: false,
                    feedback: format!("Falha ao invocar rustc para os testes: {e}"),
                    stdout: exec.stdout,
                    stderr: exec.stderr,
                    test_output: String::new(),
                    pt_hints: vec![],
                }
            }
            Ok(out) if !out.status.success() => {
                let err_txt = String::from_utf8_lossy(&out.stderr).into_owned();
                let mut hints = translate_compiler_errors(&err_txt, code);
                hints.push("🔍 Dica dos Testes: Verifique se o nome, os parâmetros e o tipo de retorno da sua função/struct estão exatamente como pedidos no enunciado!".to_string());
                return VerificationResult {
                    passed: false,
                    simulated: false,
                    feedback: "Seu `main()` compilou, mas a assinatura de alguma função, struct ou método não bateu com o esperado pelos testes automatizados.".to_string(),
                    stdout: exec.stdout,
                    stderr: err_txt,
                    test_output: String::new(),
                    pt_hints: hints,
                };
            }
            Ok(_) => {
                match run_binary_with_timeout(&test_bin, &["--color", "never"], Duration::from_secs(4)) {
                    Ok((tests_ok, _timed_out, t_out, t_err)) => {
                        test_output = if t_err.trim().is_empty() {
                            t_out
                        } else {
                            format!("{t_out}\n{t_err}")
                        };
                        if !tests_ok {
                            return VerificationResult {
                                passed: false,
                                simulated: false,
                                feedback: "Seu código compilou, mas pelo menos um teste automatizado falhou! Veja abaixo qual caso de teste não passou.".to_string(),
                                stdout: exec.stdout,
                                stderr: exec.stderr,
                                test_output,
                                pt_hints: vec![
                                    "🧪 Leia a linha `assertion `left == right` failed` na saída dos testes: `left` foi o valor retornado pelo seu código e `right` era o valor esperado.".to_string()
                                ],
                            };
                        }
                    }
                    Err(e) => {
                        return VerificationResult {
                            passed: false,
                            simulated: false,
                            feedback: e,
                            stdout: exec.stdout,
                            stderr: exec.stderr,
                            test_output: String::new(),
                            pt_hints: vec![],
                        }
                    }
                }
            }
        }
    }

    VerificationResult {
        passed: true,
        simulated: false,
        feedback: format!(
            "🎉 Parabéns! Exercício da Aula {:02} ({}) concluído com 100% de sucesso! Todos os testes e verificações do compilador passaram.",
            lesson.number, lesson.title
        ),
        stdout: exec.stdout,
        stderr: exec.stderr,
        test_output,
        pt_hints: vec![],
    }
}

fn check_balanced_delimiters(code: &str) -> Result<(), String> {
    let mut stack: Vec<(char, usize)> = Vec::new();
    let mut in_str = false;
    let mut escaped = false;
    let mut line_num = 1usize;

    for line in code.lines() {
        let clean = if let Some(idx) = line.find("//") {
            &line[..idx]
        } else {
            line
        };
        for ch in clean.chars() {
            if in_str {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_str = false;
                }
                continue;
            }
            match ch {
                '"' => in_str = true,
                '{' | '(' | '[' => stack.push((ch, line_num)),
                '}' | ')' | ']' => {
                    let expected_open = match ch {
                        '}' => '{',
                        ')' => '(',
                        ']' => '[',
                        _ => unreachable!(),
                    };
                    match stack.pop() {
                        Some((open, _)) if open == expected_open => {}
                        Some((open, open_line)) => {
                            return Err(format!(
                                "Delimitador desbalanceado na linha {line_num}: encontrou `{ch}`, mas `{open}` aberto na linha {open_line} ainda não foi fechado."
                            ));
                        }
                        None => {
                            return Err(format!(
                                "Delimitador `{ch}` sobrando na linha {line_num} sem abertura correspondente."
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
        line_num += 1;
    }

    if let Some((open, open_line)) = stack.pop() {
        return Err(format!(
            "Faltou fechar `{open}` aberto na linha {open_line}."
        ));
    }
    Ok(())
}

fn simulate_offline_execution(code: &str, elapsed_ms: u128) -> ExecutionResult {
    if let Err(delim_err) = check_balanced_delimiters(code) {
        return ExecutionResult {
            success: false,
            compiled: false,
            timed_out: false,
            simulated: true,
            stdout: String::new(),
            stderr: format!("[Modo Simulador Portátil] Erro de sintaxe: {delim_err}"),
            pt_hints: vec![
                "Em Rust, todo `{`, `(` e `[` precisa ser fechado na ordem correta.".to_string(),
            ],
            duration_ms: elapsed_ms,
        };
    }

    if !code.contains("fn main") {
        return ExecutionResult {
            success: false,
            compiled: false,
            timed_out: false,
            simulated: true,
            stdout: String::new(),
            stderr: "[Modo Simulador Portátil] Erro: função `fn main()` não encontrada.".to_string(),
            pt_hints: vec![
                "Todo programa executável em Rust precisa ter uma função principal `fn main() { ... }`.".to_string(),
            ],
            duration_ms: elapsed_ms,
        };
    }

    // Extrai strings de println! para dar feedback visual amigável mesmo em um PC sem rustc instalado
    let mut simulated_lines = Vec::new();
    for line in code.lines() {
        let trimmed = line.trim();
        if let Some(pos) = trimmed.find("println!(\"") {
            let rest = &trimmed[pos + 10..];
            if let Some(end_q) = rest.find('"') {
                simulated_lines.push(rest[..end_q].to_string());
            }
        }
    }

    let stdout = if simulated_lines.is_empty() {
        String::from("[Simulador Portátil] Estrutura sintática validada com sucesso! (Instale o `rustup` conforme a Aula 01 para compilação nativa real com `rustc`).")
    } else {
        format!(
            "{}\n\n[Nota: Saída estimada pelo Simulador Portátil — instale o `rustup` da Aula 01 para execução nativa completa]",
            simulated_lines.join("\n")
        )
    };

    ExecutionResult {
        success: true,
        compiled: true,
        timed_out: false,
        simulated: true,
        stdout,
        stderr: String::new(),
        pt_hints: vec![],
        duration_ms: elapsed_ms,
    }
}

fn verify_exercise_offline(lesson: &Lesson, code: &str) -> VerificationResult {
    let sim = simulate_offline_execution(code, 0);
    if !sim.compiled {
        return VerificationResult {
            passed: false,
            simulated: true,
            feedback: "Erro estrutural detectado pelo verificador portátil.".to_string(),
            stdout: sim.stdout,
            stderr: sim.stderr,
            test_output: String::new(),
            pt_hints: sim.pt_hints,
        };
    }

    if code.trim() == lesson.starter_code.trim() {
        return VerificationResult {
            passed: false,
            simulated: true,
            feedback: "Você ainda não modificou o código inicial do exercício! Complete a atividade proposta antes de verificar.".to_string(),
            stdout: sim.stdout,
            stderr: String::new(),
            test_output: String::new(),
            pt_hints: vec!["Clique em '💡 Pedir Dica' se não souber por onde começar.".to_string()],
        };
    }

    VerificationResult {
        passed: true,
        simulated: true,
        feedback: format!(
            "✅ Estrutura da Aula {:02} validada no Modo Simulador Portátil! (Dica: quando instalar o `rustup` na sua máquina, o estúdio passará a rodar automaticamente o compilador oficial `rustc` e os testes binários reais!).",
            lesson.number
        ),
        stdout: sim.stdout,
        stderr: String::new(),
        test_output: String::new(),
        pt_hints: vec![],
    }
}

/// Traduz os erros mais frequentes do compilador `rustc` (em inglês) para explicações didáticas em Português!
pub fn translate_compiler_errors(stderr: &str, user_code: &str) -> Vec<String> {
    let mut tips = Vec::new();
    if stderr.trim().is_empty() {
        return tips;
    }

    if stderr.contains("E0384") || stderr.contains("cannot assign twice to immutable variable") {
        tips.push("🔒 Erro de Imutabilidade (E0384): Em Rust, variáveis criadas com `let x = ...` são IMUTÁVEIS por padrão. Para permitir alterar o valor depois, declare com `let mut x = ...`!".to_string());
    }
    if stderr.contains("E0382") || stderr.contains("borrow of moved value") || stderr.contains("use of moved value") {
        tips.push("📦 Valor Movido / Ownership (E0382): Você tentou usar uma variável depois que a posse (ownership) dela já foi transferida (movida) para outra variável ou função! Soluções: passe uma referência emprestada (`&variavel`) em vez de mover o valor, ou use `.clone()` se realmente precisar de uma cópia independente.".to_string());
    }
    if stderr.contains("E0502") {
        tips.push("⚖️ Regra do Empréstimo (E0502): Você tentou criar uma referência mutável (`&mut`) enquanto já existe uma referência imutável (`&`) ativa para o mesmo dado. Em Rust: ou você tem VÁRIOS leitores (`&`), OU UM ÚNICO escritor (`&mut`) por vez!".to_string());
    }
    if stderr.contains("E0499") {
        tips.push("✍️ Duplo Empréstimo Mutável (E0499): Não é permitido ter duas referências mutáveis (`&mut`) ativas para o mesmo valor ao mesmo tempo. Termine de usar a primeira antes de criar a segunda.".to_string());
    }
    if stderr.contains("E0596") || stderr.contains("cannot borrow") && stderr.contains("as mutable, as it is not declared as mutable") {
        tips.push("🔧 Empréstimo Mutável sem `mut` (E0596): Para emprestar algo como `&mut x` ou chamar um método que modifica o valor, a variável original precisa ter sido declarada com `let mut x = ...`.".to_string());
    }
    if stderr.contains("E0597") || stderr.contains("does not live long enough") {
        tips.push("⏳ Tempo de Vida Curto (E0597): Uma referência está tentando apontar para uma variável que será destruída ao sair do bloco `{ ... }` antes da referência deixar de ser usada. Retorne o valor próprio (ex: `String` em vez de `&str`) ou aumente o escopo da variável original.".to_string());
    }
    if stderr.contains("E0106") || stderr.contains("missing lifetime specifier") {
        tips.push("🏷️ Falta Anotação de Lifetime (E0106): O compilador precisa saber de qual parâmetro emprestado vem a referência retornada (ou guardada na struct). Use um parâmetro de tempo de vida explícito, como `fn exemplo<'a>(x: &'a str, y: &'a str) -> &'a str`.".to_string());
    }
    if stderr.contains("E0308") || stderr.contains("mismatched types") {
        tips.push("🧩 Tipos Incompatíveis (E0308): O compilador esperava um tipo, mas recebeu outro! Causas muito comuns:\n  • Você colocou um `;` sem querer na última linha de uma função (transformando o retorno em `()` vazio)!\n  • Misturou inteiro (`i32`) com decimal (`f64`) sem converter com `as f64`.\n  • Misturou `&str` (fatia de texto literal `\"oi\"`) com `String` (use `.to_string()` ou `String::from(...)`).".to_string());
    }
    if stderr.contains("E0425") || stderr.contains("cannot find value") || stderr.contains("cannot find function") {
        if user_code.contains("println(") || stderr.contains("cannot find function `println`") {
            tips.push("❗ Esqueceu a Exclamação da Macro! Em Rust, `println!` é uma MACRO, não uma função comum — por isso precisa obrigatoriamente do `!`: escreva `println!(\"...\")` em vez de `println(\"...\")`!".to_string());
        } else {
            tips.push("🔎 Nome Não Encontrado (E0425): O compilador não encontrou essa variável ou função neste escopo. Confira se há erro de digitação (maiúsculas/minúsculas importam!) ou se a variável foi criada dentro de outro bloco `{ ... }`.".to_string());
        }
    }
    if stderr.contains("E0277") || stderr.contains("the trait bound") {
        tips.push("📜 Trait Não Implementada (E0277): O tipo usado não implementa uma capacidade exigida. Por exemplo: para imprimir uma struct com `{:?}`, adicione `#[derive(Debug)]` acima da `struct`; para somar ou comparar tipos genéricos `T`, adicione limites como `T: PartialOrd` ou `std::fmt::Display`.".to_string());
    }
    if stderr.contains("E0004") || stderr.contains("non-exhaustive patterns") {
        tips.push("🛡️ `match` Incompleto (E0004): Em Rust, o `match` é exaustivo — você precisa cobrir TODAS as variantes possíveis (ex: `Some(...)` e `None`, ou adicionar um braço coringa `_ => ...` no final).".to_string());
    }
    if stderr.contains("E0061") {
        tips.push("🔢 Quantidade de Argumentos (E0061): A função foi chamada com um número de argumentos diferente do que ela declara receber.".to_string());
    }
    if stderr.contains("expected `;`") {
        tips.push("✏️ Ponto-e-vírgula Faltando: O compilador esperava um `;` ao final de uma instrução na linha apontada acima.".to_string());
    }

    if tips.is_empty() && stderr.contains("error") {
        tips.push("💡 Dica de Leitura do `rustc`: Olhe para a seta `--> main.rs:LINHA:COLUNA` e para a sugestão `help:` logo abaixo do erro — o compilador do Rust quase sempre mostra exatamente o que ajustar!".to_string());
    }

    tips
}

pub fn export_project_template(template: &ProjectTemplate, base_dir: &Path) -> Result<PathBuf, String> {
    let target_dir = base_dir.join("projetos_praticos").join(template.id);
    fs::create_dir_all(&target_dir)
        .map_err(|e| format!("Não foi possível criar a pasta {}: {e}", target_dir.display()))?;

    for file in template.files {
        let full_path = target_dir.join(file.relative_path);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Falha ao criar subpasta {}: {e}", parent.display()))?;
        }
        fs::write(&full_path, file.content)
            .map_err(|e| format!("Falha ao gravar arquivo {}: {e}", full_path.display()))?;
    }

    let readme_content = format!(
        "# {}\n\n**Categoria:** {} | **Nível:** {}\n\n**Crates utilizadas:** `{}`\n\n## Sobre este Projeto Prático\n{}\n\n## Como Baixar as Crates e Executar\nAbra um terminal nesta pasta (`cd {}`) com conexão à internet (na primeira vez o Cargo baixará e compilará as crates do `crates.io` automaticamente) e execute:\n\n```bash\n{}\n```\n",
        template.title,
        template.category,
        template.difficulty,
        template.crates_used.join("`, `"),
        template.description,
        target_dir.display(),
        template.how_to_run
    );
    let _ = fs::write(target_dir.join("COMO_RODAR.md"), readme_content);

    Ok(target_dir)
}
