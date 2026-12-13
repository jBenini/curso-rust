use crate::crates_catalog::{CRATES, PROJECT_TEMPLATES};
use crate::faq_errors::FAQ_ITEMS;
use crate::lessons::all_lessons;
use crate::models::{
    extract_json_string, json_escape, json_str_array, CrateEntry, FaqEntry, Lesson, ProjectTemplate,
};
use crate::runner::{detect_toolchain, export_project_template, run_code, verify_exercise};
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

const FRONTEND_HTML: &str = include_str!("frontend.html");

pub fn portable_data_dir() -> PathBuf {
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            let probe = parent.join(".academia_write_test");
            if fs::write(&probe, b"ok").is_ok() {
                let _ = fs::remove_file(&probe);
                return parent.to_path_buf();
            }
        }
    }
    if let Ok(cwd) = env::current_dir() {
        let probe = cwd.join(".academia_write_test");
        if fs::write(&probe, b"ok").is_ok() {
            let _ = fs::remove_file(&probe);
            return cwd;
        }
    }
    env::temp_dir().join("academia_rust_dados")
}

fn progress_file_path(base_dir: &Path) -> PathBuf {
    base_dir.join("progresso_academia_rust.json")
}

fn load_progress_raw(base_dir: &Path) -> String {
    let p = progress_file_path(base_dir);
    match fs::read_to_string(&p) {
        Ok(s) if s.trim().starts_with('{') && s.trim().ends_with('}') => s,
        _ => String::from("{\"completed\":[],\"quizzes\":{},\"drafts\":{}}"),
    }
}

fn serialize_lesson(l: &Lesson) -> String {
    let mut xray_json = String::from("[");
    for (i, item) in l.syntax_xray.iter().enumerate() {
        if i > 0 {
            xray_json.push(',');
        }
        xray_json.push_str(&format!(
            "{{\"token\":{},\"meaning\":{}}}",
            json_escape(item.token),
            json_escape(item.meaning)
        ));
    }
    xray_json.push(']');

    let mut qa_json = String::from("[");
    for (i, item) in l.qa.iter().enumerate() {
        if i > 0 {
            qa_json.push(',');
        }
        qa_json.push_str(&format!(
            "{{\"question\":{},\"answer\":{}}}",
            json_escape(item.question),
            json_escape(item.answer)
        ));
    }
    qa_json.push(']');

    let quiz_json = format!(
        "{{\"question\":{},\"options\":{},\"correct_index\":{},\"explanation\":{}}}",
        json_escape(l.quiz.question),
        json_str_array(l.quiz.options),
        l.quiz.correct_index,
        json_escape(l.quiz.explanation)
    );

    let related_proj = match l.related_project_id {
        Some(pid) => json_escape(pid),
        None => String::from("null"),
    };

    format!(
        "{{\"id\":{},\"number\":{},\"track_number\":{},\"track_title\":{},\"title\":{},\"subtitle\":{},\"level\":{},\"estimated_minutes\":{},\"theory_html\":{},\"syntax_xray\":{},\"tips\":{},\"qa\":{},\"quiz\":{},\"exercise_prompt_html\":{},\"starter_code\":{},\"hints\":{},\"solution_code\":{},\"solution_explanation\":{},\"related_project_id\":{}}}",
        json_escape(l.id),
        l.number,
        l.track_number,
        json_escape(l.track_title),
        json_escape(l.title),
        json_escape(l.subtitle),
        json_escape(l.level),
        l.estimated_minutes,
        json_escape(l.theory_html),
        xray_json,
        json_str_array(l.tips),
        qa_json,
        quiz_json,
        json_escape(l.exercise_prompt_html),
        json_escape(l.starter_code),
        json_str_array(l.hints),
        json_escape(l.solution_code),
        json_escape(l.solution_explanation),
        related_proj
    )
}

fn serialize_crate(c: &CrateEntry) -> String {
    format!(
        "{{\"name\":{},\"category\":{},\"tagline\":{},\"cargo_add_cmd\":{},\"why_use_it\":{},\"example_code\":{}}}",
        json_escape(c.name),
        json_escape(c.category),
        json_escape(c.tagline),
        json_escape(c.cargo_add_cmd),
        json_escape(c.why_use_it),
        json_escape(c.example_code)
    )
}

fn serialize_project(p: &ProjectTemplate) -> String {
    let mut files_json = String::from("[");
    for (i, f) in p.files.iter().enumerate() {
        if i > 0 {
            files_json.push(',');
        }
        files_json.push_str(&format!(
            "{{\"relative_path\":{},\"content\":{}}}",
            json_escape(f.relative_path),
            json_escape(f.content)
        ));
    }
    files_json.push(']');

    format!(
        "{{\"id\":{},\"title\":{},\"category\":{},\"difficulty\":{},\"crates_used\":{},\"description\":{},\"how_to_run\":{},\"files\":{}}}",
        json_escape(p.id),
        json_escape(p.title),
        json_escape(p.category),
        json_escape(p.difficulty),
        json_str_array(p.crates_used),
        json_escape(p.description),
        json_escape(p.how_to_run),
        files_json
    )
}

fn serialize_faq(f: &FaqEntry) -> String {
    format!(
        "{{\"id\":{},\"category\":{},\"error_code\":{},\"question\":{},\"answer_html\":{},\"bad_example\":{},\"good_example\":{}}}",
        json_escape(f.id),
        json_escape(f.category),
        json_escape(f.error_code),
        json_escape(f.question),
        json_escape(f.answer_html),
        json_escape(f.bad_example),
        json_escape(f.good_example)
    )
}

fn build_bootstrap_static_payload(lessons: &[Lesson]) -> String {
    let mut lessons_json = String::from("[");
    for (i, l) in lessons.iter().enumerate() {
        if i > 0 {
            lessons_json.push(',');
        }
        lessons_json.push_str(&serialize_lesson(l));
    }
    lessons_json.push(']');

    let mut crates_json = String::from("[");
    for (i, c) in CRATES.iter().enumerate() {
        if i > 0 {
            crates_json.push(',');
        }
        crates_json.push_str(&serialize_crate(c));
    }
    crates_json.push(']');

    let mut projects_json = String::from("[");
    for (i, p) in PROJECT_TEMPLATES.iter().enumerate() {
        if i > 0 {
            projects_json.push(',');
        }
        projects_json.push_str(&serialize_project(p));
    }
    projects_json.push(']');

    let mut faq_json = String::from("[");
    for (i, f) in FAQ_ITEMS.iter().enumerate() {
        if i > 0 {
            faq_json.push(',');
        }
        faq_json.push_str(&serialize_faq(f));
    }
    faq_json.push(']');

    format!(
        "\"lessons\":{},\"crates\":{},\"projects\":{},\"faq\":{}",
        lessons_json, crates_json, projects_json, faq_json
    )
}

struct HttpRequest {
    method: String,
    path: String,
    body: String,
}

fn read_http_request(stream: &mut TcpStream) -> Option<HttpRequest> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut buf = Vec::with_capacity(8192);
    let mut chunk = [0u8; 4096];
    let header_end;

    loop {
        match stream.read(&mut chunk) {
            Ok(0) => return None,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    header_end = pos + 4;
                    break;
                }
                if buf.len() > 65536 {
                    return None;
                }
            }
            Err(_) => return None,
        }
    }

    let header_str = String::from_utf8_lossy(&buf[..header_end]);
    let mut lines = header_str.lines();
    let request_line = lines.next()?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_uppercase();
    let full_path = parts.next()?;
    let path = full_path.split('?').next().unwrap_or(full_path).to_string();

    let mut content_length = 0usize;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse::<usize>().unwrap_or(0);
            }
        }
    }

    if content_length > 2 * 1024 * 1024 {
        return None;
    }

    while buf.len() < header_end + content_length {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(_) => break,
        }
    }

    let end = (header_end + content_length).min(buf.len());
    let body = String::from_utf8_lossy(&buf[header_end..end]).into_owned();

    Some(HttpRequest { method, path, body })
}

fn send_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

struct SharedState {
    lessons: Vec<Lesson>,
    static_bootstrap_fragment: String,
    data_dir: PathBuf,
}

fn handle_client(mut stream: TcpStream, state: Arc<SharedState>) {
    let req = match read_http_request(&mut stream) {
        Some(r) => r,
        None => return,
    };

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") | ("GET", "/index.html") => {
            send_response(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                FRONTEND_HTML.as_bytes(),
            );
        }
        ("GET", "/api/bootstrap") => {
            let tc = detect_toolchain();
            let progress = load_progress_raw(&state.data_dir);
            let payload = format!(
                "{{\"toolchain\":{},\"workspace_dir\":{},\"progress\":{},{} }}",
                tc.to_json(),
                json_escape(&state.data_dir.display().to_string()),
                progress,
                state.static_bootstrap_fragment
            );
            send_response(
                &mut stream,
                "200 OK",
                "application/json; charset=utf-8",
                payload.as_bytes(),
            );
        }
        ("POST", "/api/run") => {
            let code = extract_json_string(&req.body, "code").unwrap_or_default();
            let res = run_code(&code);
            send_response(
                &mut stream,
                "200 OK",
                "application/json; charset=utf-8",
                res.to_json().as_bytes(),
            );
        }
        ("POST", "/api/verify") => {
            let lesson_id = extract_json_string(&req.body, "lesson_id").unwrap_or_default();
            let code = extract_json_string(&req.body, "code").unwrap_or_default();
            if let Some(lesson) = state.lessons.iter().find(|l| l.id == lesson_id) {
                let res = verify_exercise(lesson, &code);
                send_response(
                    &mut stream,
                    "200 OK",
                    "application/json; charset=utf-8",
                    res.to_json().as_bytes(),
                );
            } else {
                send_response(
                    &mut stream,
                    "404 Not Found",
                    "application/json; charset=utf-8",
                    b"{\"passed\":false,\"feedback\":\"Aula n\\u00e3o encontrada.\"}",
                );
            }
        }
        ("POST", "/api/progress") => {
            let trimmed = req.body.trim();
            if trimmed.starts_with('{') && trimmed.ends_with('}') {
                let _ = fs::create_dir_all(&state.data_dir);
                let p = progress_file_path(&state.data_dir);
                match fs::write(&p, trimmed) {
                    Ok(_) => send_response(
                        &mut stream,
                        "200 OK",
                        "application/json; charset=utf-8",
                        b"{\"ok\":true}",
                    ),
                    Err(e) => {
                        let msg = format!("{{\"ok\":false,\"error\":{}}}", json_escape(&e.to_string()));
                        send_response(
                            &mut stream,
                            "500 Internal Server Error",
                            "application/json; charset=utf-8",
                            msg.as_bytes(),
                        );
                    }
                }
            } else {
                send_response(
                    &mut stream,
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    b"{\"ok\":false,\"error\":\"JSON inv\\u00e1lido\"}",
                );
            }
        }
        ("POST", "/api/export-project") => {
            let project_id = extract_json_string(&req.body, "project_id").unwrap_or_default();
            if let Some(tpl) = PROJECT_TEMPLATES.iter().find(|p| p.id == project_id) {
                match export_project_template(tpl, &state.data_dir) {
                    Ok(dir) => {
                        let msg = format!(
                            "{{\"ok\":true,\"path\":{},\"how_to_run\":{}}}",
                            json_escape(&dir.display().to_string()),
                            json_escape(tpl.how_to_run)
                        );
                        send_response(
                            &mut stream,
                            "200 OK",
                            "application/json; charset=utf-8",
                            msg.as_bytes(),
                        );
                    }
                    Err(e) => {
                        let msg = format!("{{\"ok\":false,\"error\":{}}}", json_escape(&e));
                        send_response(
                            &mut stream,
                            "500 Internal Server Error",
                            "application/json; charset=utf-8",
                            msg.as_bytes(),
                        );
                    }
                }
            } else {
                send_response(
                    &mut stream,
                    "404 Not Found",
                    "application/json; charset=utf-8",
                    b"{\"ok\":false,\"error\":\"Template de projeto n\\u00e3o encontrado.\"}",
                );
            }
        }
        ("POST", "/api/export-all-projects") => {
            let mut exported = Vec::new();
            for tpl in PROJECT_TEMPLATES {
                if let Ok(dir) = export_project_template(tpl, &state.data_dir) {
                    exported.push(dir.display().to_string());
                }
            }
            let refs: Vec<&str> = exported.iter().map(|s| s.as_str()).collect();
            let msg = format!(
                "{{\"ok\":true,\"count\":{},\"paths\":{}}}",
                exported.len(),
                json_str_array(&refs)
            );
            send_response(
                &mut stream,
                "200 OK",
                "application/json; charset=utf-8",
                msg.as_bytes(),
            );
        }
        _ => {
            send_response(
                &mut stream,
                "404 Not Found",
                "text/plain; charset=utf-8",
                b"Rota nao encontrada",
            );
        }
    }
}

fn bind_preferred_port(requested_port: Option<u16>) -> Result<TcpListener, String> {
    if let Some(p) = requested_port {
        let addr = SocketAddr::from(([127, 0, 0, 1], p));
        return TcpListener::bind(addr)
            .map_err(|e| format!("Não foi possível abrir a porta {p}: {e}"));
    }

    for port in [7878u16, 7879, 7880, 8787, 0] {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        if let Ok(listener) = TcpListener::bind(addr) {
            return Ok(listener);
        }
    }
    Err("Não foi possível alocar nenhuma porta local (127.0.0.1).".to_string())
}

fn try_open_browser(url: &str) {
    #[cfg(target_os = "linux")]
    {
        if env::var("DISPLAY").is_ok() || env::var("WAYLAND_DISPLAY").is_ok() {
            let _ = Command::new("xdg-open")
                .arg(url)
                .stdout( std::process::Stdio::null() )
                .stderr( std::process::Stdio::null() )
                .spawn();
        }
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }
}

pub fn start_web_studio(requested_port: Option<u16>, auto_open: bool) -> Result<(), String> {
    let listener = bind_preferred_port(requested_port)?;
    let local_addr = listener
        .local_addr()
        .map_err(|e| format!("Erro ao obter endereço local: {e}"))?;
    let url = format!("http://{local_addr}");

    let lessons = all_lessons();
    let static_bootstrap_fragment = build_bootstrap_static_payload(&lessons);
    let data_dir = portable_data_dir();
    let tc = detect_toolchain();

    println!("╔══════════════════════════════════════════════════════════════════════╗");
    println!("║          🦀 ACADEMIA RUST — DO ZERO ABSOLUTO À MAESTRIA 🦀          ║");
    println!("║             Estúdio Interativo 100% Portátil & Offline              ║");
    println!("╠══════════════════════════════════════════════════════════════════════╣");
    println!("║  🌐 Acesse no navegador: {:<43} ║", url);
    println!(
        "║  🔧 Compilador Rust:     {:<43} ║",
        if tc.has_rustc {
            "Detectado (Execução Nativa Real)"
        } else {
            "Simulador Portátil (Sem rustc instalado)"
        }
    );
    println!("║  📚 Conteúdo Carregado:  {:<2} Aulas | {:<2} Crates | {:<1} Projetos Reais    ║",
        lessons.len(),
        CRATES.len(),
        PROJECT_TEMPLATES.len()
    );
    println!("╚══════════════════════════════════════════════════════════════════════╝");
    println!("  📁 Progresso e projetos salvos em: {}", data_dir.display());
    println!("  💡 Dica: Também disponível em modo 100% terminal com: ./curso-rust --cli");
    println!("  ⏹️  Pressione Ctrl+C para encerrar o servidor quando terminar de estudar.\n");

    if auto_open {
        try_open_browser(&url);
    }

    let state = Arc::new(SharedState {
        lessons,
        static_bootstrap_fragment,
        data_dir,
    });

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                let st = Arc::clone(&state);
                thread::spawn(move || {
                    handle_client(stream, st);
                });
            }
            Err(e) => {
                eprintln!("Aviso de conexão local: {e}");
            }
        }
    }

    Ok(())
}
