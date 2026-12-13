use crate::models::{CrateEntry, ProjectFile, ProjectTemplate};

pub const CRATES: &[CrateEntry] = &[
    CrateEntry {
        name: "serde + serde_json",
        category: "Serialização & Dados",
        tagline: "O padrão ouro de Rust para converter structs em JSON, TOML, YAML ou binário.",
        cargo_add_cmd: "cargo add serde --features derive && cargo add serde_json",
        why_use_it: "Quase todo programa real precisa salvar arquivos de configuração, conversar com APIs Web ou gravar dados em disco. Com `#[derive(Serialize, Deserialize)]`, o Serde gera código em tempo de compilação (sem reflexão lenta!) para transformar suas structs Rust em JSON e vice-versa com segurança total de tipos.",
        example_code: r#"use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Usuario {
    nome: String,
    nivel: u32,
    ativo: bool,
}

fn main() {
    let u = Usuario {
        nome: String::from("Ana"),
        nivel: 7,
        ativo: true,
    };

    // Struct -> Texto JSON
    let json = serde_json::to_string_pretty(&u).unwrap();
    println!("JSON gerado:\n{}", json);

    // Texto JSON -> Struct validada
    let recuperado: Usuario = serde_json::from_str(&json).unwrap();
    println!("Recuperado: {} (nível {})", recuperado.nome, recuperado.nivel);
}"#,
    },
    CrateEntry {
        name: "tokio",
        category: "Assíncrono & Concorrência",
        tagline: "O runtime assíncrono industrial para servidores, redes e milhares de tarefas simultâneas.",
        cargo_add_cmd: "cargo add tokio --features full",
        why_use_it: "Rust inclui a sintaxe `async`/`await` na linguagem, mas permite que você escolha o motor (runtime) que agenda as tarefas. O Tokio é o runtime mais usado na indústria (base de Axum, Reqwest, SQLx e serviços da AWS/Discord), capaz de lidar com dezenas de milhares de conexões de rede usando pouquíssima memória.",
        example_code: r#"use std::time::Duration;
use tokio::time::sleep;

async fn buscar_servico(nome: &str, atraso_ms: u64) -> String {
    sleep(Duration::from_millis(atraso_ms)).await;
    format!("Resposta de {}", nome)
}

#[tokio::main]
async fn main() {
    // Executa as duas tarefas ao mesmo tempo sem bloquear a thread!
    let (a, b) = tokio::join!(
        buscar_servico("Banco de Dados", 150),
        buscar_servico("Cache Redis", 80),
    );
    println!("{} | {}", a, b);
}"#,
    },
    CrateEntry {
        name: "clap",
        category: "Linha de Comando (CLI)",
        tagline: "Crie ferramentas de terminal profissionais com `--help` automático, flags e subcomandos.",
        cargo_add_cmd: "cargo add clap --features derive",
        why_use_it: "Ler `std::env::args()` manualmente fica trabalhoso assim que você precisa de flags opcionais (`--porta 8080`), validação de tipos ou subcomandos (`git commit`, `cargo run`). Com a feature `derive`, você descreve sua CLI como uma `struct` ou `enum` comentada com `///` e o Clap gera validação, mensagens de erro amigáveis e tela de ajuda automaticamente.",
        example_code: r#"use clap::Parser;

/// Conversor e saudador de linha de comando
#[derive(Parser, Debug)]
#[command(version, about)]
struct Argumentos {
    /// Nome da pessoa
    #[arg(short, long)]
    nome: String,

    /// Quantas vezes repetir a saudação
    #[arg(short, long, default_value_t = 1)]
    vezes: u8,
}

fn main() {
    let args = Argumentos::parse();
    for _ in 0..args.vezes {
        println!("Olá, {}! Bem-vindo ao Rust!", args.nome);
    }
}"#,
    },
    CrateEntry {
        name: "reqwest",
        category: "Rede & HTTP",
        tagline: "Cliente HTTP ergonômico para consumir APIs REST, GraphQL, webhooks e downloads.",
        cargo_add_cmd: "cargo add reqwest --features json,blocking",
        why_use_it: "Precisa buscar dados de uma API externa com `GET` ou enviar um payload JSON via `POST`? O Reqwest gerencia TLS/HTTPS, cabeçalhos, cookies, timeouts, redirecionamentos e desserialização direta com Serde, oferecendo tanto modo assíncrono (com Tokio) quanto modo `blocking` simples para scripts rápidos.",
        example_code: r#"use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct RespostaIp {
    origin: String,
}

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let resp: RespostaIp = reqwest::get("https://httpbin.org/ip")
        .await?
        .json()
        .await?;

    println!("Seu IP público visível pela API: {}", resp.origin);
    Ok(())
}"#,
    },
    CrateEntry {
        name: "axum",
        category: "Web & Backend",
        tagline: "Framework web moderno da equipe do Tokio: rápido, modular e sem macros mágicas.",
        cargo_add_cmd: "cargo add axum && cargo add tokio --features full",
        why_use_it: "No Axum, rotas HTTP são apenas funções Rust comuns cujos parâmetros (como `Json<T>`, `Path<u64>`, `State<AppState>`) extraem e validam automaticamente os dados da requisição. Se compilar, sua rota está tipada de ponta a ponta e integrada ao ecossistema de middlewares `tower`.",
        example_code: r#"use axum::{routing::get, Json, Router};
use serde::Serialize;

#[derive(Serialize)]
struct Status {
    online: bool,
    versao: &'static str,
}

async fn saude() -> Json<Status> {
    Json(Status { online: true, versao: "1.0.0" })
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/saude", get(saude));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Servidor rodando em http://127.0.0.1:3000/saude");
    axum::serve(listener, app).await.unwrap();
}"#,
    },
    CrateEntry {
        name: "eframe / egui",
        category: "GUI Desktop",
        tagline: "Interface gráfica Desktop e Web em modo imediato: simples, rápida e 100% puro Rust.",
        cargo_add_cmd: "cargo add eframe",
        why_use_it: "Quer criar um programa com janelas, botões, gráficos, sliders e campos de texto em poucos minutos sem lidar com callbacks complexos ou HTML/CSS? O `egui` (rodando nativamente no desktop via `eframe`) redesenha a UI a partir do estado da sua struct em cada evento. É ideal para utilitários desktop, ferramentas de engenharia, editores e painéis visuais.",
        example_code: r#"use eframe::egui;

#[derive(Default)]
struct MeuApp {
    nome: String,
    contador: i32,
}

impl eframe::App for MeuApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Minha Primeira Janela em Rust");
            ui.text_edit_singleline(&mut self.nome);
            if ui.button("Somar +1").clicked() {
                self.contador += 1;
            }
            ui.label(format!("Olá, {}! Cliques: {}", self.nome, self.contador));
        });
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "Demo egui",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(MeuApp::default()))),
    )
}"#,
    },
    CrateEntry {
        name: "iced",
        category: "GUI Desktop",
        tagline: "Framework GUI reativo inspirado na Arquitetura Elm (usado no novo desktop COSMIC Linux).",
        cargo_add_cmd: "cargo add iced",
        why_use_it: "O `iced` separa seu aplicativo desktop em três peças cristalinas: Estado (`struct`), Mensagens (`enum`) e duas funções puras (`update` e `view`). Essa arquitetura se encaixa como uma luva no sistema de Ownership do Rust, escalando muito bem para aplicativos desktop maiores e interfaces polidas.",
        example_code: r#"use iced::widget::{button, column, text};
use iced::Element;

#[derive(Default)]
struct Contador {
    valor: i64,
}

#[derive(Debug, Clone, Copy)]
enum Mensagem {
    Incrementar,
    Decrementar,
}

impl Contador {
    fn update(&mut self, msg: Mensagem) {
        match msg {
            Mensagem::Incrementar => self.valor += 1,
            Mensagem::Decrementar => self.valor -= 1,
        }
    }

    fn view(&self) -> Element<'_, Mensagem> {
        column![
            button("+").on_press(Mensagem::Incrementar),
            text(self.valor).size(40),
            button("-").on_press(Mensagem::Decrementar),
        ]
        .padding(20)
        .into()
    }
}

fn main() -> iced::Result {
    iced::application("Contador Iced", Contador::update, Contador::view).run()
}"#,
    },
    CrateEntry {
        name: "tauri",
        category: "GUI Desktop",
        tagline: "Apps Desktop e Mobile ultraleves: frontend Web (HTML/TS/React/Svelte) + backend nativo Rust.",
        cargo_add_cmd: "cargo install create-tauri-app && cargo create-tauri-app",
        why_use_it: "Ao contrário do Electron (que empacota um navegador Chromium inteiro de >100 MB), o Tauri usa a WebView nativa do sistema operacional e executa toda a regra de negócio, acesso a arquivos, banco de dados e segurança em Rust. O resultado são instaladores de poucos megabytes e baixíssimo uso de RAM.",
        example_code: r#"// No arquivo src-tauri/src/lib.rs de um projeto Tauri:
#[tauri::command]
fn saudar(nome: &str) -> String {
    format!("Olá, {}! Resposta vinda diretamente do backend Rust!", nome)
}

pub fn executar() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![saudar])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar aplicativo Tauri");
}"#,
    },
    CrateEntry {
        name: "slint",
        category: "GUI Desktop & Embarcados",
        tagline: "UI declarativa compilada para código nativo ultrarrápido em Desktop e Microcontroladores.",
        cargo_add_cmd: "cargo add slint",
        why_use_it: "O Slint oferece uma linguagem declarativa própria (`.slint`) para desenhar layouts, animações e componentes visuais com preview ao vivo no editor, compilando tudo para código nativo com uso mínimo de memória — funcionando desde Windows/Linux/macOS até sistemas embarcados como Raspberry Pi e ESP32.",
        example_code: r#"slint::slint! {
    import { Button, VerticalBox } from "std-widgets.slint";
    export component JanelaPrincipal inherits Window {
        in-out property <int> cliques: 0;
        VerticalBox {
            Text { text: "Cliques: " + root.cliques; font-size: 22px; }
            Button {
                text: "Clique aqui";
                clicked => { root.cliques += 1; }
            }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    JanelaPrincipal::new()?.run()
}"#,
    },
    CrateEntry {
        name: "ratatui",
        category: "Terminal (TUI)",
        tagline: "Construa dashboards ricos, gráficos, tabelas e painéis interativos direto no terminal.",
        cargo_add_cmd: "cargo add ratatui crossterm",
        why_use_it: "Ferramentas famosas como `lazygit`, `bottom` e `gitui` mostram como interfaces no terminal (TUI) são produtivas, leves e funcionam até via SSH! O `ratatui` fornece layouts responsivos, abas, gráficos de barras, gauges e listas navegáveis pelo teclado.",
        example_code: r#"use crossterm::event::{self, Event, KeyCode};
use ratatui::widgets::{Block, Borders, Paragraph};

fn main() -> std::io::Result<()> {
    let mut terminal = ratatui::init();
    loop {
        terminal.draw(|frame| {
            let bloco = Paragraph::new("Pressione 'q' para sair")
                .block(Block::default().title("Painel Rust").borders(Borders::ALL));
            frame.render_widget(bloco, frame.area());
        })?;
        if let Event::Key(k) = event::read()? {
            if k.code == KeyCode::Char('q') {
                break;
            }
        }
    }
    ratatui::restore();
    Ok(())
}"#,
    },
    CrateEntry {
        name: "rayon",
        category: "Paralelismo & Performance",
        tagline: "Transforme um iterador sequencial em processamento paralelo multi-core trocando uma palavra.",
        cargo_add_cmd: "cargo add rayon",
        why_use_it: "Paralelismo em C/C++ costuma ser fonte de bugs sutis de corrida de dados (*data races*). Graças às regras de Ownership e às traits `Send`/`Sync` do Rust, o Rayon permite trocar `.iter()` por `.par_iter()` para distribuir o trabalho entre todos os núcleos da CPU com garantia matemática de ausência de *data races*!",
        example_code: r#"use rayon::prelude::*;

fn main() {
    let numeros: Vec<u64> = (1..=1_000_000).collect();

    // Soma dos quadrados distribuída automaticamente entre todos os núcleos da CPU:
    let soma: u128 = numeros
        .par_iter()
        .map(|&n| (n as u128) * (n as u128))
        .sum();

    println!("Soma paralela concluída: {}", soma);
}"#,
    },
    CrateEntry {
        name: "anyhow",
        category: "Tratamento de Erros",
        tagline: "Tratamento ergonômico de erros para aplicativos, CLIs e servidores com contexto legível.",
        cargo_add_cmd: "cargo add anyhow",
        why_use_it: "Em binários (`main.rs`), uma função frequentemente chama várias bibliotecas que retornam tipos de erro diferentes (`io::Error`, `serde_json::Error`, `sqlx::Error`). O `anyhow::Result<T>` unifica qualquer erro que implemente `std::error::Error` e permite anexar explicações humanas com `.context(\"Falha ao ler config.toml\")?`.",
        example_code: r#"use anyhow::{Context, Result};
use std::fs;

fn carregar_porta(caminho: &str) -> Result<u16> {
    let texto = fs::read_to_string(caminho)
        .with_context(|| format!("Não foi possível abrir '{}'", caminho))?;

    let porta: u16 = texto
        .trim()
        .parse()
        .context("O arquivo não contém um número de porta válido (0..65535)")?;

    Ok(porta)
}

fn main() -> Result<()> {
    let porta = carregar_porta("porta.txt").unwrap_or(8080);
    println!("Usando porta {}", porta);
    Ok(())
}"#,
    },
    CrateEntry {
        name: "thiserror",
        category: "Tratamento de Erros",
        tagline: "Crie enums de erro tipados, limpos e idiomáticos para suas bibliotecas e módulos de domínio.",
        cargo_add_cmd: "cargo add thiserror",
        why_use_it: "Regra prática da comunidade Rust: use `anyhow` em aplicativos finais (onde você quer exibir/logar o erro) e `thiserror` em bibliotecas ou módulos internos (onde quem chama precisa fazer `match` em cada causa específica de falha). O `#[derive(Error)]` elimina todo o código repetitivo de implementar `Display` e `std::error::Error`.",
        example_code: r#"use thiserror::Error;

#[derive(Debug, Error)]
pub enum ErroSaque {
    #[error("Saldo insuficiente: disponível R$ {saldo:.2}, solicitado R$ {valor:.2}")]
    SaldoInsuficiente { saldo: f64, valor: f64 },

    #[error("O valor do saque deve ser positivo")]
    ValorInvalido,
}

fn sacar(saldo: f64, valor: f64) -> Result<f64, ErroSaque> {
    if valor <= 0.0 {
        return Err(ErroSaque::ValorInvalido);
    }
    if valor > saldo {
        return Err(ErroSaque::SaldoInsuficiente { saldo, valor });
    }
    Ok(saldo - valor)
}

fn main() {
    if let Err(e) = sacar(100.0, 250.0) {
        println!("Operação recusada: {}", e);
    }
}"#,
    },
    CrateEntry {
        name: "sqlx",
        category: "Banco de Dados",
        tagline: "SQL puro e assíncrono para Postgres, SQLite e MySQL com queries verificadas na compilação!",
        cargo_add_cmd: "cargo add sqlx --features runtime-tokio,sqlite",
        why_use_it: "Diferente de um ORM pesado que esconde o SQL, o SQLx permite escrever SQL real com segurança máxima: a macro `sqlx::query_as!` conecta ao banco de desenvolvimento durante o `cargo build` e recusa compilar se você errar o nome de uma coluna ou se o tipo da tabela não bater com sua struct Rust!",
        example_code: r#"use sqlx::{FromRow, SqlitePool};

#[derive(Debug, FromRow)]
struct Produto {
    id: i64,
    nome: String,
    preco: f64,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let pool = SqlitePool::connect("sqlite::memory:").await?;
    sqlx::query("CREATE TABLE produtos (id INTEGER PRIMARY KEY, nome TEXT, preco REAL)")
        .execute(&pool)
        .await?;

    sqlx::query("INSERT INTO produtos (nome, preco) VALUES (?, ?)")
        .bind("Teclado Mecânico")
        .bind(349.90_f64)
        .execute(&pool)
        .await?;

    let lista: Vec<Produto> = sqlx::query_as("SELECT id, nome, preco FROM produtos")
        .fetch_all(&pool)
        .await?;
    println!("Produtos no banco: {:?}", lista);
    Ok(())
}"#,
    },
    CrateEntry {
        name: "tracing",
        category: "Observabilidade & Logs",
        tagline: "Logs estruturados e rastreamento de spans de execução para sistemas concorrentes.",
        cargo_add_cmd: "cargo add tracing tracing-subscriber",
        why_use_it: "Em servidores assíncronos onde centenas de requisições rodam intercaladas na mesma thread, um `println!` comum vira uma bagunça impossível de rastrear. O `tracing` cria *spans* (contextos hierárquicos como `requisicao_id=42`) e emite eventos estruturados com níveis (`info!`, `warn!`, `error!`) e campos chave-valor.",
        example_code: r#"use tracing::{info, instrument};

#[instrument]
fn processar_pedido(pedido_id: u64, cliente: &str) {
    info!(status = "validado", "Iniciando separação no estoque");
}

fn main() {
    tracing_subscriber::fmt::init();
    processar_pedido(1042, "Carla");
}"#,
    },
    CrateEntry {
        name: "chrono",
        category: "Datas & Horas",
        tagline: "Manipulação completa de datas, fusos horários, durações e formatação ISO-8601.",
        cargo_add_cmd: "cargo add chrono --features serde",
        why_use_it: "A biblioteca padrão (`std::time`) foca apenas em relógios monotônicos e timestamps básicos do sistema. Quando você precisa somar dias úteis, formatar `15/08/2026 14:30`, converter UTC para horário local ou serializar datas em JSON, o `chrono` (ou seu irmão `jiff`/`time`) resolve tudo com segurança.",
        example_code: r#"use chrono::{Duration, Local, Utc};

fn main() {
    let agora_utc = Utc::now();
    let agora_local = Local::now();
    let prazo = agora_local + Duration::days(7);

    println!("UTC agora:   {}", agora_utc.to_rfc3339());
    println!("Local agora: {}", agora_local.format("%d/%m/%Y %H:%M:%S"));
    println!("Vencimento:  {}", prazo.format("%d/%m/%Y"));
}"#,
    },
    CrateEntry {
        name: "rand",
        category: "Utilitários & Matemática",
        tagline: "Geração rápida e criptograficamente segura de números aleatórios, sorteios e embaralhamento.",
        cargo_add_cmd: "cargo add rand",
        why_use_it: "Rust mantém a `std` enxuta para que algoritmos de geração aleatória possam evoluir sem travar versões do compilador. A crate oficial `rand` oferece geradores rápidos, seguros para criptografia, distribuição uniforme em intervalos (`1..=6`) e embaralhamento de vetores.",
        example_code: r#"use rand::seq::SliceRandom;
use rand::Rng;

fn main() {
    let mut rng = rand::rng();
    let dado: u8 = rng.random_range(1..=6);
    println!("Rolagem do dado D6: {}", dado);

    let mut cartas = vec!["Ás", "Rei", "Dama", "Valete"];
    cartas.shuffle(&mut rng);
    println!("Baralho embaralhado: {:?}", cartas);
}"#,
    },
    CrateEntry {
        name: "regex",
        category: "Texto & Busca",
        tagline: "Expressões regulares ultrarrápidas com garantia de tempo linear (imunes a ataques ReDoS).",
        cargo_add_cmd: "cargo add regex",
        why_use_it: "Muitas engines de regex usam *backtracking* que pode travar um servidor por minutos ao receber uma string maliciosa. A crate `regex` do Rust usa autômatos finitos otimizados com SIMD, garantindo busca em tempo linear `O(n)` proporcional ao tamanho do texto!",
        example_code: r#"use regex::Regex;

fn main() {
    let padrao = Regex::new(r"(\d{2})/(\d{2})/(\d{4})").unwrap();
    let texto = "Reunião marcada para 24/09/2026 e entrega em 10/10/2026.";

    for cap in padrao.captures_iter(texto) {
        println!("Data encontrada -> Dia: {}, Mês: {}, Ano: {}", &cap[1], &cap[2], &cap[3]);
    }
}"#,
    },
    CrateEntry {
        name: "bevy",
        category: "Jogos & Gráficos 2D/3D",
        tagline: "Game Engine moderna orientada a dados (ECS) escrita 100% em Rust.",
        cargo_add_cmd: "cargo add bevy",
        why_use_it: "O Bevy usa a arquitetura *Entity Component System* (ECS): entidades são IDs leves, componentes são structs comuns de dados, e sistemas são funções Rust comuns que o motor agenda em paralelo automaticamente! Excelente para jogos 2D/3D, simulações físicas e visualizações científicas.",
        example_code: r#"use bevy::prelude::*;

#[derive(Component)]
struct Jogador(String);

fn configurar(mut commands: Commands) {
    commands.spawn(Jogador("Explorador Espacial".into()));
}

fn saudar_jogadores(query: Query<&Jogador>) {
    for j in &query {
        println!("Entidade ativa no mundo ECS: {}", j.0);
    }
}

fn main() {
    App::new()
        .add_systems(Startup, configurar)
        .add_systems(Update, saudar_jogadores)
        .run();
}"#,
    },
    CrateEntry {
        name: "polars",
        category: "Ciência de Dados & Analytics",
        tagline: "Motor de DataFrames colunar vetorizado e multi-thread (alternativa turbo ao Pandas).",
        cargo_add_cmd: "cargo add polars --features lazy",
        why_use_it: "Baseado no formato de memória Apache Arrow, o Polars combina execução preguiçosa (*Lazy Evaluation*), otimizador de consultas estilo SQL, instruções SIMD e paralelismo em todos os núcleos. Ele processa gigabytes de CSV, Parquet e JSON ordens de grandeza mais rápido e com muito menos RAM que soluções tradicionais.",
        example_code: r#"use polars::prelude::*;

fn main() -> PolarsResult<()> {
    let df = df![
        "linguagem" => ["Rust", "Go", "Python", "Rust"],
        "requisicoes_por_seg" => [95_000, 72_000, 14_000, 102_000],
    ]?;

    let resumo = df
        .lazy()
        .group_by([col("linguagem")])
        .agg([col("requisicoes_por_seg").mean().alias("media_rps")])
        .collect()?;

    println!("{}", resumo);
    Ok(())
}"#,
    },
];

pub const PROJECT_TEMPLATES: &[ProjectTemplate] = &[
    // =========================================================================
    // 1. GUI DESKTOP COM EFRAME / EGUI
    // =========================================================================
    ProjectTemplate {
        id: "gui-eframe-tarefas",
        title: "App Desktop com Interface Gráfica (eframe / egui): Gerenciador de Tarefas & Pomodoro Visual",
        category: "GUI Desktop",
        difficulty: "Intermediário",
        crates_used: &["eframe", "egui"],
        description: "Um aplicativo Desktop nativo completo com janela gráfica real! Inclui barra superior com alternância entre tema escuro e claro, cadastro rápido de tarefas (botão ou tecla Enter), filtros interativos (Todas / Pendentes / Concluídas), barra de progresso animada, painel estatístico e um Timer Pomodoro visual integrado.",
        how_to_run: "No diretório exportado, execute `cargo run`. O Cargo baixará o `eframe` na primeira compilação e abrirá a janela gráfica nativa no seu sistema operacional (em Linux, requer bibliotecas gráficas padrão X11/Wayland e OpenGL).",
        files: &[
            ProjectFile {
                relative_path: "Cargo.toml",
                content: r#"[package]
name = "gui_eframe_tarefas"
version = "0.1.0"
edition = "2021"

# Dependência única para criar janelas gráficas nativas com egui!
[dependencies]
eframe = "0.31"
"#,
            },
            ProjectFile {
                relative_path: "src/main.rs",
                content: r#"// ============================================================================
// APP DESKTOP NATIVO EM RUST: GERENCIADOR DE TAREFAS & POMODORO (eframe/egui)
// ============================================================================
// Como o egui funciona (Modo Imediato):
// Em vez de criar botões com callbacks complicados e manter o estado duplicado
// entre a interface e o seu código, você guarda TUDO em uma struct Rust normal
// (`AppTarefas`). A cada interação, o método `update()` desenha a tela lendo
// e atualizando diretamente os campos dessa struct!

use eframe::egui;
use std::time::{Duration, Instant};

/// Representa uma única tarefa cadastrada pelo usuário.
struct Tarefa {
    id: usize,
    titulo: String,
    concluida: bool,
}

/// Opções de filtro exibidas na barra de seleção.
/// `PartialEq` e `Eq` permitem ao `selectable_value` comparar qual filtro está ativo.
#[derive(PartialEq, Eq, Clone, Copy)]
enum Filtro {
    Todas,
    Pendentes,
    Concluidas,
}

/// Estado completo da nossa aplicação Desktop.
struct AppTarefas {
    tarefas: Vec<Tarefa>,
    proximo_id: usize,
    texto_nova_tarefa: String,
    filtro_atual: Filtro,
    tema_escuro: bool,

    // Estado do Timer Pomodoro (padrão: 25 minutos = 1500 segundos)
    pomodoro_restante_seg: f32,
    pomodoro_duracao_total_seg: f32,
    pomodoro_rodando: bool,
    ultimo_instante: Option<Instant>,
    ciclos_concluidos: u32,
}

impl Default for AppTarefas {
    fn default() -> Self {
        Self {
            // Já iniciamos com algumas tarefas de exemplo para o aluno experimentar!
            tarefas: vec![
                Tarefa {
                    id: 1,
                    titulo: String::from("Entender Ownership e Borrowing em Rust"),
                    concluida: true,
                },
                Tarefa {
                    id: 2,
                    titulo: String::from("Testar esta janela gráfica nativa com eframe"),
                    concluida: false,
                },
                Tarefa {
                    id: 3,
                    titulo: String::from("Iniciar uma sessão de foco no Pomodoro abaixo"),
                    concluida: false,
                },
            ],
            proximo_id: 4,
            texto_nova_tarefa: String::new(),
            filtro_atual: Filtro::Todas,
            tema_escuro: true,
            pomodoro_restante_seg: 25.0 * 60.0,
            pomodoro_duracao_total_seg: 25.0 * 60.0,
            pomodoro_rodando: false,
            ultimo_instante: None,
            ciclos_concluidos: 0,
        }
    }
}

impl AppTarefas {
    /// Adiciona uma nova tarefa caso o texto digitado não esteja vazio.
    fn adicionar_tarefa(&mut self) {
        let limpo = self.texto_nova_tarefa.trim();
        if limpo.is_empty() {
            return;
        }
        self.tarefas.push(Tarefa {
            id: self.proximo_id,
            titulo: limpo.to_string(),
            concluida: false,
        });
        self.proximo_id += 1;
        self.texto_nova_tarefa.clear();
    }

    /// Atualiza o relógio do Pomodoro usando o tempo real decorrido entre frames.
    fn atualizar_relogio_pomodoro(&mut self, ctx: &egui::Context) {
        if !self.pomodoro_rodando {
            self.ultimo_instante = None;
            return;
        }

        let agora = Instant::now();
        if let Some(anterior) = self.ultimo_instante {
            let delta = agora.duration_since(anterior).as_secs_f32();
            self.pomodoro_restante_seg = (self.pomodoro_restante_seg - delta).max(0.0);

            // Se zerou o cronômetro, finaliza o ciclo automaticamente!
            if self.pomodoro_restante_seg <= 0.0 {
                self.pomodoro_rodando = false;
                self.ciclos_concluidos += 1;
                self.pomodoro_restante_seg = self.pomodoro_duracao_total_seg;
            }
        }
        self.ultimo_instante = Some(agora);

        // Solicita ao egui que redesenhe a janela a cada 200ms enquanto o timer estiver ativo.
        ctx.request_repaint_after(Duration::from_millis(200));
    }
}

impl eframe::App for AppTarefas {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1. Atualiza o tema visual escolhido pelo usuário
        if self.tema_escuro {
            ctx.set_visuals(egui::Visuals::dark());
        } else {
            ctx.set_visuals(egui::Visuals::light());
        }

        // 2. Avança o cronômetro Pomodoro caso esteja em execução
        self.atualizar_relogio_pomodoro(ctx);

        // 3. Barra Superior (Título + Botão de Tema Claro/Escuro)
        egui::TopBottomPanel::top("barra_superior").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.heading("🦀 Foco & Tarefas Desktop");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let rotulo_tema = if self.tema_escuro {
                        "☀ Modo Claro"
                    } else {
                        "🌙 Modo Escuro"
                    };
                    if ui.button(rotulo_tema).clicked() {
                        self.tema_escuro = !self.tema_escuro;
                    }
                });
            });
            ui.add_space(6.0);
        });

        // 4. Painel Inferior: Timer Pomodoro Interativo
        egui::TopBottomPanel::bottom("painel_pomodoro").show(ctx, |ui| {
            ui.add_space(8.0);
            let total_seg = self.pomodoro_restante_seg.ceil() as u32;
            let minutos = total_seg / 60;
            let segundos = total_seg % 60;

            ui.horizontal(|ui| {
                ui.strong(format!("⏱ Pomodoro: {:02}:{:02}", minutos, segundos));

                let texto_acao = if self.pomodoro_rodando {
                    "⏸ Pausar"
                } else {
                    "▶ Iniciar"
                };
                if ui.button(texto_acao).clicked() {
                    self.pomodoro_rodando = !self.pomodoro_rodando;
                    self.ultimo_instante = Some(Instant::now());
                }

                if ui.button("↺ Reiniciar 25m").clicked() {
                    self.pomodoro_rodando = false;
                    self.pomodoro_duracao_total_seg = 25.0 * 60.0;
                    self.pomodoro_restante_seg = self.pomodoro_duracao_total_seg;
                }

                if ui.button("☕ Pausa 5m").clicked() {
                    self.pomodoro_rodando = false;
                    self.pomodoro_duracao_total_seg = 5.0 * 60.0;
                    self.pomodoro_restante_seg = self.pomodoro_duracao_total_seg;
                }

                ui.separator();
                ui.label(format!("Ciclos concluídos: {}", self.ciclos_concluidos));
            });

            let fracao_tempo = if self.pomodoro_duracao_total_seg > 0.0 {
                1.0 - (self.pomodoro_restante_seg / self.pomodoro_duracao_total_seg)
            } else {
                0.0
            };
            ui.add_space(4.0);
            ui.add(
                egui::ProgressBar::new(fracao_tempo.clamp(0.0, 1.0))
                    .text(format!("{:02}:{:02} restantes", minutos, segundos)),
            );
            ui.add_space(8.0);
        });

        // 5. Painel Central: Cadastro, Estatísticas, Filtros e Lista de Tarefas
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(6.0);

            // Campo de entrada para nova tarefa
            ui.horizontal(|ui| {
                let resposta = ui.add(
                    egui::TextEdit::singleline(&mut self.texto_nova_tarefa)
                        .hint_text("Digite uma nova tarefa e pressione Enter...")
                        .desired_width(480.0),
                );

                // Se pressionou Enter dentro do campo ou clicou no botão "+ Adicionar"
                let pressionou_enter =
                    resposta.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if pressionou_enter || ui.button("➕ Adicionar").clicked() {
                    self.adicionar_tarefa();
                    // Devolve o foco para o campo para facilitar adicionar várias seguidas
                    resposta.request_focus();
                }
            });

            ui.add_space(10.0);

            // Cálculo das estatísticas em tempo real
            let total = self.tarefas.len();
            let concluidas = self.tarefas.iter().filter(|t| t.concluida).count();
            let pendentes = total.saturating_sub(concluidas);
            let progresso = if total > 0 {
                concluidas as f32 / total as f32
            } else {
                0.0
            };

            // Barra de progresso geral das tarefas
            ui.label(format!(
                "📊 Estatísticas: {} total | {} pendentes | {} concluídas",
                total, pendentes, concluidas
            ));
            ui.add(egui::ProgressBar::new(progresso).show_percentage());

            ui.add_space(10.0);

            // Barra de filtros + limpeza rápida de concluídas
            ui.horizontal(|ui| {
                ui.label("Filtrar:");
                ui.selectable_value(&mut self.filtro_atual, Filtro::Todas, "Todas");
                ui.selectable_value(&mut self.filtro_atual, Filtro::Pendentes, "Pendentes");
                ui.selectable_value(&mut self.filtro_atual, Filtro::Concluidas, "Concluídas");

                if concluidas > 0 {
                    ui.separator();
                    if ui.button("🧹 Limpar concluídas").clicked() {
                        self.tarefas.retain(|t| !t.concluida);
                    }
                }
            });

            ui.separator();

            // Lista rolável de tarefas
            let mut id_para_remover: Option<usize> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for tarefa in &mut self.tarefas {
                    let exibir = match self.filtro_atual {
                        Filtro::Todas => true,
                        Filtro::Pendentes => !tarefa.concluida,
                        Filtro::Concluidas => tarefa.concluida,
                    };
                    if !exibir {
                        continue;
                    }

                    ui.horizontal(|ui| {
                        // Checkbox altera `tarefa.concluida` diretamente via `&mut bool`!
                        let texto = if tarefa.concluida {
                            egui::RichText::new(&tarefa.titulo).strikethrough().weak()
                        } else {
                            egui::RichText::new(&tarefa.titulo)
                        };
                        ui.checkbox(&mut tarefa.concluida, texto);

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("🗑 Remover").clicked() {
                                id_para_remover = Some(tarefa.id);
                            }
                        });
                    });
                    ui.add_space(4.0);
                }
            });

            // Remove fora do loop de iteração para respeitar as regras de empréstimo do Rust!
            if let Some(id_alvo) = id_para_remover {
                self.tarefas.retain(|t| t.id != id_alvo);
            }
        });
    }
}

fn main() -> eframe::Result {
    // Configura o tamanho inicial da janela desktop nativa
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([720.0, 540.0])
            .with_min_inner_size([520.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Gerenciador de Tarefas & Pomodoro em Rust",
        opcoes,
        Box::new(|_cc| Ok(Box::new(AppTarefas::default()))),
    )
}
"#,
            },
        ],
    },

    // =========================================================================
    // 2. GUI DESKTOP REATIVA COM ICED (ARQUITETURA ELM)
    // =========================================================================
    ProjectTemplate {
        id: "gui-iced-financas",
        title: "App Desktop Reativo (iced 0.13): Controle Financeiro Pessoal (Arquitetura Elm)",
        category: "GUI Desktop",
        difficulty: "Intermediário",
        crates_used: &["iced"],
        description: "Aplicativo Desktop construído com `iced` usando a famosa Arquitetura Elm (Estado -> Mensagem -> Update -> View). Permite lançar Receitas e Despesas com validação numérica amigável, calcula Total de Entradas, Saídas e Saldo Líquido com cores dinâmicas (verde/vermelho) e permite excluir lançamentos individualmente.",
        how_to_run: "No diretório exportado, execute `cargo run`. A primeira compilação do `iced` prepara o motor gráfico (wgpu/tiny-skia) e em seguida abre a janela reativa nativa.",
        files: &[
            ProjectFile {
                relative_path: "Cargo.toml",
                content: r#"[package]
name = "gui_iced_financas"
version = "0.1.0"
edition = "2021"

[dependencies]
iced = "0.13"
"#,
            },
            ProjectFile {
                relative_path: "src/main.rs",
                content: r#"// ============================================================================
// APP DESKTOP REATIVO COM ICED 0.13: CONTROLE FINANCEIRO PESSOAL
// ============================================================================
// A Arquitetura Elm do `iced` divide toda interface gráfica em 4 partes claras:
// 1. Estado (`FinancasApp`): todos os dados que existem na aplicação.
// 2. Mensagens (`Mensagem`): um `enum` listando toda ação que o usuário pode fazer.
// 3. `update(&mut self, msg)`: o ÚNICO lugar onde o estado muda!
// 4. `view(&self)`: função pura que transforma o estado atual em widgets na tela.

use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Color, Element, Length, Size, Theme};

/// Distingue se um lançamento soma ou subtrai do saldo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TipoLancamento {
    Receita,
    Despesa,
}

/// Um registro individual no histórico financeiro.
#[derive(Debug, Clone)]
struct Transacao {
    id: usize,
    descricao: String,
    valor: f64,
    tipo: TipoLancamento,
}

/// Estado principal da aplicação.
struct FinancasApp {
    descricao_input: String,
    valor_input: String,
    tipo_selecionado: TipoLancamento,
    erro_validacao: Option<String>,
    transacoes: Vec<Transacao>,
    proximo_id: usize,
}

/// Implementamos `Default` para iniciar a tela com dados ilustrativos.
impl Default for FinancasApp {
    fn default() -> Self {
        Self {
            descricao_input: String::new(),
            valor_input: String::new(),
            tipo_selecionado: TipoLancamento::Receita,
            erro_validacao: None,
            transacoes: vec![
                Transacao {
                    id: 1,
                    descricao: String::from("Projeto Freelance em Rust"),
                    valor: 3200.00,
                    tipo: TipoLancamento::Receita,
                },
                Transacao {
                    id: 2,
                    descricao: String::from("Supermercado Semanal"),
                    valor: 485.50,
                    tipo: TipoLancamento::Despesa,
                },
                Transacao {
                    id: 3,
                    descricao: String::from("Internet Fibra & Energia"),
                    valor: 260.00,
                    tipo: TipoLancamento::Despesa,
                },
            ],
            proximo_id: 4,
        }
    }
}

/// Todas as interações possíveis do usuário na interface.
#[derive(Debug, Clone)]
enum Mensagem {
    DescricaoAlterada(String),
    ValorAlterado(String),
    SelecionarTipo(TipoLancamento),
    AdicionarTransacao,
    RemoverTransacao(usize),
}

impl FinancasApp {
    /// Define o tema visual da janela.
    fn theme(&self) -> Theme {
        Theme::TokyoNight
    }

    /// Reage a cada mensagem enviada pelos widgets da interface.
    fn update(&mut self, mensagem: Mensagem) {
        match mensagem {
            Mensagem::DescricaoAlterada(novo_texto) => {
                self.descricao_input = novo_texto;
                self.erro_validacao = None;
            }
            Mensagem::ValorAlterado(novo_valor) => {
                self.valor_input = novo_valor;
                self.erro_validacao = None;
            }
            Mensagem::SelecionarTipo(tipo) => {
                self.tipo_selecionado = tipo;
            }
            Mensagem::AdicionarTransacao => {
                let descricao = self.descricao_input.trim().to_string();
                if descricao.is_empty() {
                    self.erro_validacao =
                        Some(String::from("Informe uma descrição para o lançamento."));
                    return;
                }

                // Aceita tanto vírgula quanto ponto decimal (ex: "120,50" ou "120.50")
                let valor_normalizado = self.valor_input.trim().replace(',', ".");
                match valor_normalizado.parse::<f64>() {
                    Ok(v) if v > 0.0 => {
                        self.transacoes.push(Transacao {
                            id: self.proximo_id,
                            descricao,
                            valor: v,
                            tipo: self.tipo_selecionado,
                        });
                        self.proximo_id += 1;
                        self.descricao_input.clear();
                        self.valor_input.clear();
                        self.erro_validacao = None;
                    }
                    _ => {
                        self.erro_validacao = Some(String::from(
                            "Digite um valor numérico positivo (ex: 150,00).",
                        ));
                    }
                }
            }
            Mensagem::RemoverTransacao(id_alvo) => {
                self.transacoes.retain(|t| t.id != id_alvo);
            }
        }
    }

    /// Constrói a árvore declarativa de elementos visuais a partir do estado atual.
    fn view(&self) -> Element<'_, Mensagem> {
        // 1. Calcula o resumo financeiro
        let total_receitas: f64 = self
            .transacoes
            .iter()
            .filter(|t| t.tipo == TipoLancamento::Receita)
            .map(|t| t.valor)
            .sum();

        let total_despesas: f64 = self
            .transacoes
            .iter()
            .filter(|t| t.tipo == TipoLancamento::Despesa)
            .map(|t| t.valor)
            .sum();

        let saldo = total_receitas - total_despesas;
        let cor_verde = Color::from_rgb(0.25, 0.85, 0.48);
        let cor_vermelha = Color::from_rgb(0.95, 0.38, 0.38);
        let cor_saldo = if saldo >= 0.0 { cor_verde } else { cor_vermelha };

        // 2. Painel de Resumo Superior
        let resumo = row![
            container(
                column![
                    text("Entradas").size(14),
                    text(format!("+ R$ {:.2}", total_receitas))
                        .size(22)
                        .color(cor_verde),
                ]
                .spacing(4)
            )
            .padding(12)
            .width(Length::Fill),
            container(
                column![
                    text("Saídas").size(14),
                    text(format!("- R$ {:.2}", total_despesas))
                        .size(22)
                        .color(cor_vermelha),
                ]
                .spacing(4)
            )
            .padding(12)
            .width(Length::Fill),
            container(
                column![
                    text("Saldo Atual").size(14),
                    text(format!("R$ {:.2}", saldo)).size(24).color(cor_saldo),
                ]
                .spacing(4)
            )
            .padding(12)
            .width(Length::Fill),
        ]
        .spacing(12);

        // 3. Seletor de Tipo (Receita vs Despesa) + Campos de Entrada
        let rotulo_receita = if self.tipo_selecionado == TipoLancamento::Receita {
            "● Receita (+)"
        } else {
            "○ Receita (+)"
        };
        let rotulo_despesa = if self.tipo_selecionado == TipoLancamento::Despesa {
            "● Despesa (-)"
        } else {
            "○ Despesa (-)"
        };

        let seletor_tipo = row![
            button(text(rotulo_receita))
                .on_press(Mensagem::SelecionarTipo(TipoLancamento::Receita))
                .padding([8, 14]),
            button(text(rotulo_despesa))
                .on_press(Mensagem::SelecionarTipo(TipoLancamento::Despesa))
                .padding([8, 14]),
        ]
        .spacing(10);

        let formulario = row![
            text_input("Descrição (ex: Salário, Aluguel, Livro)", &self.descricao_input)
                .on_input(Mensagem::DescricaoAlterada)
                .on_submit(Mensagem::AdicionarTransacao)
                .padding(10)
                .width(Length::FillPortion(3)),
            text_input("Valor R$ (ex: 120,50)", &self.valor_input)
                .on_input(Mensagem::ValorAlterado)
                .on_submit(Mensagem::AdicionarTransacao)
                .padding(10)
                .width(Length::FillPortion(1)),
            button(text("Registrar").size(16))
                .on_press(Mensagem::AdicionarTransacao)
                .padding([10, 18]),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        // 4. Lista de Transações com botão individual de exclusão
        let mut lista_col = column![].spacing(8);

        if self.transacoes.is_empty() {
            lista_col = lista_col.push(
                text("Nenhuma transação registrada ainda. Adicione a primeira acima!")
                    .size(15),
            );
        } else {
            // Exibimos da mais recente para a mais antiga (.rev())
            for item in self.transacoes.iter().rev() {
                let (sinal, cor_item) = match item.tipo {
                    TipoLancamento::Receita => ("+", cor_verde),
                    TipoLancamento::Despesa => ("-", cor_vermelha),
                };

                let linha = row![
                    text(&item.descricao).size(16).width(Length::Fill),
                    text(format!("{} R$ {:.2}", sinal, item.valor))
                        .size(16)
                        .color(cor_item),
                    button(text("Excluir").size(13))
                        .on_press(Mensagem::RemoverTransacao(item.id))
                        .padding([4, 10]),
                ]
                .spacing(14)
                .align_y(Alignment::Center);

                lista_col = lista_col.push(container(linha).padding(8));
            }
        }

        // 5. Monta a coluna principal da janela
        let mut conteudo = column![
            text("Controle Financeiro Pessoal (Rust + Iced)").size(26),
            resumo,
            seletor_tipo,
            formulario,
        ]
        .spacing(14)
        .padding(22);

        if let Some(erro) = &self.erro_validacao {
            conteudo = conteudo.push(text(erro).size(14).color(cor_vermelha));
        }

        conteudo = conteudo.push(text("Histórico de Lançamentos").size(18));
        conteudo = conteudo.push(scrollable(lista_col).height(Length::Fill));

        container(conteudo)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

fn main() -> iced::Result {
    iced::application(
        "Controle Financeiro Pessoal - Rust Iced",
        FinancasApp::update,
        FinancasApp::view,
    )
    .theme(FinancasApp::theme)
    .window_size(Size::new(780.0, 580.0))
    .run()
}
"#,
            },
        ],
    },

    // =========================================================================
    // 3. INTERFACE GRÁFICA NO TERMINAL (RATATUI + CROSSTERM)
    // =========================================================================
    ProjectTemplate {
        id: "tui-ratatui-dashboard",
        title: "Interface Gráfica no Terminal (ratatui + crossterm): Monitor e Dashboard Interativo",
        category: "Terminal / TUI",
        difficulty: "Intermediário",
        crates_used: &["ratatui", "crossterm"],
        description: "Um painel visual interativo direto no terminal (como `htop` ou `lazygit`)! Possui barra de abas superior (`Tab` ou `1`/`2`), medidores visuais (Gauges) de CPU e Memória em tempo real, lista de processos/serviços navegável pelas setas `↑`/`↓`, ativação/pausa de serviços com `Espaço` e restauração limpa do terminal ao sair com `q`.",
        how_to_run: "Execute `cargo run` dentro de um terminal real (ex: GNOME Terminal, Konsole, Alacritty, Kitty, Windows Terminal ou iTerm2). Use `↑`/`↓` para navegar, `Espaço` para alternar um serviço, `Tab` para trocar de aba e `q` para sair.",
        files: &[
            ProjectFile {
                relative_path: "Cargo.toml",
                content: r#"[package]
name = "tui_ratatui_dashboard"
version = "0.1.0"
edition = "2021"

[dependencies]
ratatui = "0.29"
crossterm = "0.28"
"#,
            },
            ProjectFile {
                relative_path: "src/main.rs",
                content: r#"// ============================================================================
// DASHBOARD INTERATIVO NO TERMINAL COM RATATUI + CROSSTERM
// ============================================================================
// Interfaces TUI colocam o terminal em "Raw Mode" (modo bruto, onde cada tecla
// é lida instantaneamente sem esperar Enter) e desenham em uma "Alternate Screen"
// (tela alternativa que preserva o histórico anterior do seu terminal ao sair!).

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, List, ListItem, ListState, Paragraph, Tabs},
    Frame,
};
use std::io;
use std::time::{Duration, Instant};

struct Servico {
    nome: &'static str,
    porta: u16,
    uso_ram_mb: u32,
    ativo: bool,
}

struct DashboardApp {
    aba_atual: usize,
    uso_cpu: u16,
    uso_ram: u16,
    servicos: Vec<Servico>,
    estado_lista: ListState,
    tick_contador: u64,
    deve_sair: bool,
}

impl DashboardApp {
    fn novo() -> Self {
        let mut estado_lista = ListState::default();
        estado_lista.select(Some(0));

        Self {
            aba_atual: 0,
            uso_cpu: 34,
            uso_ram: 58,
            servicos: vec![
                Servico { nome: "api-pagamentos-axum", porta: 3000, uso_ram_mb: 42, ativo: true },
                Servico { nome: "worker-fila-tokio", porta: 9091, uso_ram_mb: 28, ativo: true },
                Servico { nome: "coletor-metricas-rayon", porta: 9100, uso_ram_mb: 64, ativo: true },
                Servico { nome: "indexador-busca", porta: 7700, uso_ram_mb: 115, ativo: false },
                Servico { nome: "agendador-backup", porta: 8089, uso_ram_mb: 19, ativo: true },
            ],
            estado_lista,
            tick_contador: 0,
            deve_sair: false,
        }
    }

    /// Simula pequenas oscilações suaves de telemetria a cada ciclo de atualização.
    fn atualizar_telemetria(&mut self) {
        self.tick_contador += 1;
        let servicos_ativos = self.servicos.iter().filter(|s| s.ativo).count() as u16;
        let oscilacao = ((self.tick_contador % 9) as u16).saturating_sub(4);
        self.uso_cpu = (12 + servicos_ativos * 11 + oscilacao).min(100);

        let ram_total_mb: u32 = self
            .servicos
            .iter()
            .filter(|s| s.ativo)
            .map(|s| s.uso_ram_mb)
            .sum();
        self.uso_ram = ((ram_total_mb * 100) / 400).min(100) as u16;
    }

    fn proximo_item(&mut self) {
        let total = self.servicos.len();
        if total == 0 {
            return;
        }
        let proximo = match self.estado_lista.selected() {
            Some(i) if i + 1 < total => i + 1,
            _ => 0,
        };
        self.estado_lista.select(Some(proximo));
    }

    fn item_anterior(&mut self) {
        let total = self.servicos.len();
        if total == 0 {
            return;
        }
        let anterior = match self.estado_lista.selected() {
            Some(i) if i > 0 => i - 1,
            _ => total - 1,
        };
        self.estado_lista.select(Some(anterior));
    }

    fn alternar_servico_selecionado(&mut self) {
        if let Some(idx) = self.estado_lista.selected() {
            if let Some(servico) = self.servicos.get_mut(idx) {
                servico.ativo = !servico.ativo;
                self.atualizar_telemetria();
            }
        }
    }
}

/// Desenha toda a interface do terminal dividindo a tela em áreas responsivas.
fn desenhar_interface(frame: &mut Frame, app: &mut DashboardApp) {
    // Divide verticalmente: Barra de Abas (3 linhas), Conteúdo Principal (resto), Rodapé (3 linhas)
    let blocos_verticais = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(frame.area());

    // 1. Barra de Abas no Topo
    let titulos_abas = vec![" [1] Painel de Serviços ", " [2] Guia & Atalhos "];
    let abas = Tabs::new(titulos_abas)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" 🦀 Rust TUI Monitor (Ratatui) "),
        )
        .select(app.aba_atual)
        .style(Style::default().fg(Color::Gray))
        .highlight_style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        );
    frame.render_widget(abas, blocos_verticais[0]);

    // 2. Área Central de acordo com a aba selecionada
    if app.aba_atual == 0 {
        let colunas = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
            .split(blocos_verticais[1]);

        // Coluna esquerda: Medidores (Gauges) de CPU e RAM + Resumo
        let medidores = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(4),
                Constraint::Length(4),
                Constraint::Min(4),
            ])
            .split(colunas[0]);

        let cor_cpu = if app.uso_cpu > 75 { Color::Red } else { Color::Green };
        let gauge_cpu = Gauge::default()
            .block(Block::default().title(" Uso de CPU ").borders(Borders::ALL))
            .gauge_style(Style::default().fg(cor_cpu))
            .percent(app.uso_cpu);
        frame.render_widget(gauge_cpu, medidores[0]);

        let cor_ram = if app.uso_ram > 80 { Color::Yellow } else { Color::Cyan };
        let gauge_ram = Gauge::default()
            .block(Block::default().title(" Memória Alocada (Pool 400 MB) ").borders(Borders::ALL))
            .gauge_style(Style::default().fg(cor_ram))
            .percent(app.uso_ram);
        frame.render_widget(gauge_ram, medidores[1]);

        let ativos = app.servicos.iter().filter(|s| s.ativo).count();
        let texto_resumo = vec![
            Line::from(format!("Serviços online: {}/{}", ativos, app.servicos.len())),
            Line::from(format!("Ciclos de telemetria: {}", app.tick_contador)),
            Line::from(""),
            Line::from(Span::styled(
                "Dica: pressione Espaço para ligar/desligar!",
                Style::default().fg(Color::Yellow),
            )),
        ];
        let painel_resumo = Paragraph::new(texto_resumo)
            .block(Block::default().title(" Status do Nó ").borders(Borders::ALL));
        frame.render_widget(painel_resumo, medidores[2]);

        // Coluna direita: Lista navegável de serviços
        let itens: Vec<ListItem> = app
            .servicos
            .iter()
            .map(|s| {
                let (icone, cor) = if s.ativo {
                    ("● ONLINE ", Color::Green)
                } else {
                    ("○ PARADO ", Color::Red)
                };
                let linha = Line::from(vec![
                    Span::styled(icone, Style::default().fg(cor).add_modifier(Modifier::BOLD)),
                    Span::raw(format!("{:<24} porta {:<5} ({:>3} MB)", s.nome, s.porta, s.uso_ram_mb)),
                ]);
                ListItem::new(linha)
            })
            .collect();

        let lista = List::new(itens)
            .block(
                Block::default()
                    .title(" Serviços Gerenciados (↑/↓ para mover) ")
                    .borders(Borders::ALL),
            )
            .highlight_style(
                Style::default()
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("▶ ");

        frame.render_stateful_widget(lista, colunas[1], &mut app.estado_lista);
    } else {
        // Aba 2: Documentação interativa dentro do próprio TUI
        let ajuda = Paragraph::new(vec![
            Line::from(Span::styled(
                "Como este painel funciona por dentro:",
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from("• Layout declarativo: `Layout::default()` recalcula tamanhos se você redimensionar a janela!"),
            Line::from("• Loop não-bloqueante: `event::poll(250ms)` escuta teclas e atualiza métricas suavemente."),
            Line::from("• Segurança de terminal: `ratatui::restore()` devolve o cursor normal ao sair."),
        ])
        .block(Block::default().title(" Arquitetura do Projeto ").borders(Borders::ALL));
        frame.render_widget(ajuda, blocos_verticais[1]);
    }

    // 3. Rodapé com atalhos de teclado
    let rodape = Paragraph::new(
        " [↑/↓] Navegar  |  [Espaço] Ligar/Pausar Serviço  |  [Tab] Trocar Aba  |  [q / Esc] Sair ",
    )
    .style(Style::default().fg(Color::Cyan))
    .block(Block::default().borders(Borders::ALL));
    frame.render_widget(rodape, blocos_verticais[2]);
}

fn executar_loop(app: &mut DashboardApp) -> io::Result<()> {
    let mut terminal = ratatui::init();
    let intervalo_tick = Duration::from_millis(400);
    let mut ultimo_tick = Instant::now();

    let resultado = loop {
        if let Err(e) = terminal.draw(|frame| desenhar_interface(frame, app)) {
            break Err(e);
        }

        let tempo_espera = intervalo_tick.saturating_sub(ultimo_tick.elapsed());
        if event::poll(tempo_espera)? {
            if let Event::Key(tecla) = event::read()? {
                // Filtra apenas o evento de pressionar (evita disparo duplo no Windows)
                if tecla.kind == KeyEventKind::Press {
                    match tecla.code {
                        KeyCode::Char('q') | KeyCode::Esc => app.deve_sair = true,
                        KeyCode::Tab => app.aba_atual = (app.aba_atual + 1) % 2,
                        KeyCode::Char('1') => app.aba_atual = 0,
                        KeyCode::Char('2') => app.aba_atual = 1,
                        KeyCode::Down | KeyCode::Char('j') => app.proximo_item(),
                        KeyCode::Up | KeyCode::Char('k') => app.item_anterior(),
                        KeyCode::Char(' ') | KeyCode::Enter => app.alternar_servico_selecionado(),
                        _ => {}
                    }
                }
            }
        }

        if ultimo_tick.elapsed() >= intervalo_tick {
            app.atualizar_telemetria();
            ultimo_tick = Instant::now();
        }

        if app.deve_sair {
            break Ok(());
        }
    };

    // SEMPRE restauramos o terminal antes de encerrar o processo!
    ratatui::restore();
    resultado
}

fn main() -> io::Result<()> {
    let mut app = DashboardApp::novo();
    executar_loop(&mut app)
}
"#,
            },
        ],
    },

    // =========================================================================
    // 4. FERRAMENTA CLI PROFISSIONAL (CLAP + SERDE + ANYHOW)
    // =========================================================================
    ProjectTemplate {
        id: "cli-clap-serde",
        title: "Ferramenta CLI Profissional (clap + serde + serde_json + anyhow): Cofre de Notas & Tarefas em JSON",
        category: "Linha de Comando (CLI)",
        difficulty: "Iniciante / Intermediário",
        crates_used: &["clap", "serde", "serde_json", "anyhow"],
        description: "Uma ferramenta de linha de comando digna de produção! Usa subcomandos tipados (`adicionar`, `listar`, `concluir`, `buscar`), gera `--help` automático em português, persiste todas as notas e tarefas em um arquivo `cofre_notas.json` formatado e trata erros de I/O com mensagens claras via `anyhow`.",
        how_to_run: "Teste os subcomandos passando argumentos após `--`, por exemplo:\n• `cargo run -- --help`\n• `cargo run -- adicionar \"Estudar traits em Rust\" --tag rust`\n• `cargo run -- listar`\n• `cargo run -- buscar rust`\n• `cargo run -- concluir 1`",
        files: &[
            ProjectFile {
                relative_path: "Cargo.toml",
                content: r#"[package]
name = "cli_cofre_notas"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4.5", features = ["derive"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
anyhow = "1.0"
"#,
            },
            ProjectFile {
                relative_path: "src/main.rs",
                content: r#"// ============================================================================
// CLI PROFISSIONAL EM RUST: COFRE DE NOTAS & TAREFAS PERSISTENTE EM JSON
// ============================================================================
// Este projeto combina o trio clássico de ferramentas CLI em Rust:
// 1. `clap`: analisa argumentos, flags e subcomandos sem esforço manual.
// 2. `serde` + `serde_json`: salva e lê structs direto de `cofre_notas.json`.
// 3. `anyhow`: adiciona contexto humano claro caso algum arquivo falhe.

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Cofre rápido de notas e tarefas salvo em arquivo JSON local.
#[derive(Parser, Debug)]
#[command(name = "cofre", version, about)]
struct Cli {
    /// Caminho do arquivo JSON onde os dados serão salvos
    #[arg(long, default_value = "cofre_notas.json")]
    arquivo: PathBuf,

    #[command(subcommand)]
    comando: Comandos,
}

#[derive(Subcommand, Debug)]
enum Comandos {
    /// Adiciona uma nova nota ou tarefa ao cofre
    Adicionar {
        /// Texto da nota ou tarefa
        texto: String,

        /// Etiqueta opcional para organizar (ex: rust, trabalho, ideia)
        #[arg(short, long, default_value = "geral")]
        tag: String,
    },

    /// Lista as notas cadastradas (use --apenas-pendentes para filtrar)
    Listar {
        /// Mostra apenas itens ainda não concluídos
        #[arg(short, long)]
        apenas_pendentes: bool,
    },

    /// Marca um item como concluído pelo seu número de ID
    Concluir {
        /// ID numérico exibido na listagem
        id: u64,
    },

    /// Busca notas pelo texto ou pela tag (sem diferenciar maiúsculas/minúsculas)
    Buscar {
        /// Termo a procurar
        termo: String,
    },
}

/// Modelo de dados que será serializado em JSON pelo Serde.
#[derive(Debug, Serialize, Deserialize)]
struct ItemCofre {
    id: u64,
    texto: String,
    tag: String,
    concluido: bool,
}

/// Carrega os itens do disco; se o arquivo ainda não existir, começa com lista vazia.
fn carregar_cofre(caminho: &Path) -> Result<Vec<ItemCofre>> {
    if !caminho.exists() {
        return Ok(Vec::new());
    }
    let conteudo = fs::read_to_string(caminho)
        .with_context(|| format!("Falha ao ler o arquivo '{}'", caminho.display()))?;

    let itens: Vec<ItemCofre> = serde_json::from_str(&conteudo)
        .with_context(|| format!("O arquivo '{}' não contém um JSON válido", caminho.display()))?;

    Ok(itens)
}

/// Grava a lista atualizada em JSON indentado (fácil de inspecionar em qualquer editor).
fn salvar_cofre(caminho: &Path, itens: &[ItemCofre]) -> Result<()> {
    let json = serde_json::to_string_pretty(itens)
        .context("Erro interno ao serializar notas para JSON")?;

    fs::write(caminho, json)
        .with_context(|| format!("Falha ao gravar no arquivo '{}'", caminho.display()))?;

    Ok(())
}

fn exibir_item(item: &ItemCofre) {
    let status = if item.concluido { "[✓]" } else { "[ ]" };
    println!("{} #{:<3} [{}] {}", status, item.id, item.tag, item.texto);
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut itens = carregar_cofre(&cli.arquivo)?;

    match cli.comando {
        Comandos::Adicionar { texto, tag } => {
            let texto_limpo = texto.trim();
            if texto_limpo.is_empty() {
                bail!("O texto da nota não pode estar vazio.");
            }

            let proximo_id = itens.iter().map(|i| i.id).max().unwrap_or(0) + 1;
            let novo = ItemCofre {
                id: proximo_id,
                texto: texto_limpo.to_string(),
                tag: tag.trim().to_lowercase(),
                concluido: false,
            };

            println!("Nota adicionada com sucesso:");
            exibir_item(&novo);
            itens.push(novo);
            salvar_cofre(&cli.arquivo, &itens)?;
        }

        Comandos::Listar { apenas_pendentes } => {
            if itens.is_empty() {
                println!(
                    "Seu cofre está vazio! Experimente:\n  cargo run -- adicionar \"Minha primeira nota\" --tag rust"
                );
                return Ok(());
            }

            println!("--- Cofre ({}) ---", cli.arquivo.display());
            let mut exibidos = 0;
            for item in &itens {
                if apenas_pendentes && item.concluido {
                    continue;
                }
                exibir_item(item);
                exibidos += 1;
            }
            println!("Total exibido: {} item(ns).", exibidos);
        }

        Comandos::Concluir { id } => {
            match itens.iter_mut().find(|i| i.id == id) {
                Some(item) => {
                    item.concluido = true;
                    println!("Item marcado como concluído:");
                    exibir_item(item);
                    salvar_cofre(&cli.arquivo, &itens)?;
                }
                None => bail!("Nenhum item com ID #{} foi encontrado no cofre.", id),
            }
        }

        Comandos::Buscar { termo } => {
            let alvo = termo.to_lowercase();
            let encontrados: Vec<&ItemCofre> = itens
                .iter()
                .filter(|i| {
                    i.texto.to_lowercase().contains(&alvo) || i.tag.to_lowercase().contains(&alvo)
                })
                .collect();

            if encontrados.is_empty() {
                println!("Nenhum resultado encontrado para '{}'.", termo);
            } else {
                println!("Resultados para '{}' ({}):", termo, encontrados.len());
                for item in encontrados {
                    exibir_item(item);
                }
            }
        }
    }

    Ok(())
}
"#,
            },
        ],
    },

    // =========================================================================
    // 5. API WEB REST ASSÍNCRONA (AXUM + TOKIO + SERDE)
    // =========================================================================
    ProjectTemplate {
        id: "web-axum-tokio",
        title: "API Web REST Assíncrona (axum + tokio + serde): Servidor HTTP Moderno em Memória",
        category: "Web & Backend",
        difficulty: "Intermediário",
        crates_used: &["axum", "tokio", "serde", "serde_json"],
        description: "Um servidor HTTP REST assíncrono completo usando `axum` e `tokio`! Demonstra compartilhamento seguro de estado concorrente entre múltiplas conexões simultâneas usando `Arc<RwLock<Vec<Item>>>`, validação de JSON de entrada, códigos de status HTTP corretos (`200 OK`, `201 Created`, `400 Bad Request`) e endpoints `GET /saude`, `GET /itens` e `POST /itens`.",
        how_to_run: "Inicie o servidor com `cargo run` (ele escutará em `http://127.0.0.1:3000`). Em outro terminal, teste com `curl`:\n• `curl http://127.0.0.1:3000/saude`\n• `curl http://127.0.0.1:3000/itens`\n• `curl -X POST http://127.0.0.1:3000/itens -H \"Content-Type: application/json\" -d '{\"nome\":\"Livro de Rust\",\"quantidade\":3}'`",
        files: &[
            ProjectFile {
                relative_path: "Cargo.toml",
                content: r#"[package]
name = "web_axum_servidor"
version = "0.1.0"
edition = "2021"

[dependencies]
axum = "0.8"
tokio = { version = "1.43", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
"#,
            },
            ProjectFile {
                relative_path: "src/main.rs",
                content: r#"// ============================================================================
// API WEB REST ASSÍNCRONA COM AXUM + TOKIO + SERDE
// ============================================================================
// Por que usamos `Arc<RwLock<Vec<Item>>>`?
// - `Arc` (Atomic Reference Counted): permite que dezenas de requisições
//   assíncronas compartilhem o ponteiro para o mesmo estado em threads diferentes.
// - `RwLock` (Read-Write Lock assíncrono do Tokio): permite que VÁRIOS clientes
//   façam `GET /itens` simultaneamente (leitura paralela!), bloqueando com
//   exclusividade apenas no instante em que alguém envia `POST /itens` (escrita).

use axum::{
    extract::State,
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Tipo apelido para deixar as assinaturas dos handlers limpas e legíveis.
type EstadoCompartilhado = Arc<RwLock<Vec<Item>>>;

/// Representa um item armazenado pela nossa API.
#[derive(Debug, Clone, Serialize)]
struct Item {
    id: u64,
    nome: String,
    quantidade: u32,
}

/// Payload JSON esperado quando o cliente envia um `POST /itens`.
#[derive(Debug, Deserialize)]
struct NovoItemInput {
    nome: String,
    quantidade: u32,
}

/// Resposta JSON do endpoint `GET /saude`.
#[derive(Serialize)]
struct RespostaSaude {
    status: &'static str,
    servico: &'static str,
    total_itens: usize,
}

/// Resposta padronizada para erros de validação.
#[derive(Serialize)]
struct ErroApi {
    erro: String,
}

/// Handler `GET /saude` -> verifica se o servidor está vivo e quantos itens há em memória.
async fn verificar_saude(State(estado): State<EstadoCompartilhado>) -> Json<RespostaSaude> {
    let itens = estado.read().await;
    Json(RespostaSaude {
        status: "ok",
        servico: "api-estoque-rust",
        total_itens: itens.len(),
    })
}

/// Handler `GET /itens` -> retorna a lista completa de itens serializada em JSON.
async fn listar_itens(State(estado): State<EstadoCompartilhado>) -> Json<Vec<Item>> {
    let itens = estado.read().await;
    Json(itens.clone())
}

/// Handler `POST /itens` -> valida os dados recebidos, cria o item e retorna `201 Created`.
async fn criar_item(
    State(estado): State<EstadoCompartilhado>,
    Json(entrada): Json<NovoItemInput>,
) -> Result<(StatusCode, Json<Item>), (StatusCode, Json<ErroApi>)> {
    let nome_limpo = entrada.nome.trim();
    if nome_limpo.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErroApi {
                erro: String::from("O campo 'nome' não pode estar vazio."),
            }),
        ));
    }

    // Adquire trava exclusiva de escrita apenas pelo microssegundo necessário
    let mut itens = estado.write().await;
    let novo_id = itens.iter().map(|i| i.id).max().unwrap_or(0) + 1;

    let criado = Item {
        id: novo_id,
        nome: nome_limpo.to_string(),
        quantidade: entrada.quantidade,
    };

    itens.push(criado.clone());
    println!("[POST /itens] Criado item #{}: {} (qtd: {})", criado.id, criado.nome, criado.quantidade);

    Ok((StatusCode::CREATED, Json(criado)))
}

#[tokio::main]
async fn main() {
    // 1. Inicializa o estado em memória com dados iniciais
    let estado_inicial: EstadoCompartilhado = Arc::new(RwLock::new(vec![
        Item {
            id: 1,
            nome: String::from("Servidor Raspberry Pi 5"),
            quantidade: 4,
        },
        Item {
            id: 2,
            nome: String::from("Cabo de Rede Cat6"),
            quantidade: 25,
        },
    ]));

    // 2. Registra as rotas HTTP e injeta o estado compartilhado
    let app = Router::new()
        .route("/saude", get(verificar_saude))
        .route("/itens", get(listar_itens).post(criar_item))
        .with_state(estado_inicial);

    // 3. Abre o socket TCP na porta 3000 e inicia o loop assíncrono do servidor
    let endereco = "127.0.0.1:3000";
    let listener = tokio::net::TcpListener::bind(endereco)
        .await
        .expect("Não foi possível abrir a porta 3000 (verifique se já está em uso)");

    println!("🚀 Servidor Axum rodando em http://{}", endereco);
    println!("   • GET  http://{}/saude", endereco);
    println!("   • GET  http://{}/itens", endereco);
    println!("   • POST http://{}/itens", endereco);
    println!("Pressione Ctrl+C para encerrar.");

    axum::serve(listener, app)
        .await
        .expect("Erro inesperado durante execução do servidor HTTP");
}
"#,
            },
        ],
    },

    // =========================================================================
    // 6. PROCESSAMENTO PARALELO MULTI-CORE (RAYON)
    // =========================================================================
    ProjectTemplate {
        id: "paralelo-rayon-analise",
        title: "Processamento Paralelo Multi-Core (rayon): Benchmark Sequencial vs Paralelo em Milhões de Dados",
        category: "Paralelismo & Performance",
        difficulty: "Iniciante / Intermediário",
        crates_used: &["rayon"],
        description: "Veja todos os núcleos do seu processador trabalhando juntos com segurança total de memória! Este projeto gera milhões de registros numéricos, executa exatamente o mesmo pipeline pesado de análise com `.iter()` (1 núcleo) e com `.par_iter()` (todos os núcleos via `rayon`), verifica que os resultados matemáticos são idênticos e mede o ganho real de velocidade!",
        how_to_run: "Para medir a performance real do Rust com otimizações máximas do LLVM, execute:\n`cargo run --release`\n(Você também pode comparar com `cargo run` sem `--release` para ver a diferença impressionante do otimizador!)",
        files: &[
            ProjectFile {
                relative_path: "Cargo.toml",
                content: r#"[package]
name = "paralelo_rayon_analise"
version = "0.1.0"
edition = "2021"

[dependencies]
rayon = "1.10"
"#,
            },
            ProjectFile {
                relative_path: "src/main.rs",
                content: r#"// ============================================================================
// BENCHMARK MULTI-CORE COM RAYON: .iter() vs .par_iter()
// ============================================================================
// Dica importante de Rust:
// Sempre rode benchmarks de CPU com `cargo run --release`!
// No modo debug padrão (`cargo run`), o compilador desativa otimizações para
// compilar mais rápido. No modo `--release`, o LLVM vetoriza e otimiza tudo!

use rayon::prelude::*;
use std::time::Instant;

/// Resultado consolidado da nossa análise matemática.
#[derive(Debug, PartialEq, Eq)]
struct RelatorioAnalise {
    quantidade_primos: usize,
    soma_pontuacoes: u128,
    maior_pontuacao: u64,
}

/// Simula um cálculo intensivo de CPU para cada elemento do conjunto:
/// 1. Verifica se `n` é um número primo por divisão até `sqrt(n)`.
/// 2. Calcula uma pontuação trigonométrica/inteira determinística (Collatz limitada).
fn analisar_numero(n: u64) -> (bool, u64) {
    let eh_primo = if n < 2 {
        false
    } else if n == 2 {
        true
    } else if n % 2 == 0 {
        false
    } else {
        let limite = (n as f64).sqrt() as u64;
        let mut divisor = 3;
        let mut primo = true;
        while divisor <= limite {
            if n % divisor == 0 {
                primo = false;
                break;
            }
            divisor += 2;
        }
        primo
    };

    // Passos da sequência de Collatz (limitado a 120 iterações) como carga extra de CPU
    let mut valor = n.max(1);
    let mut passos = 0_u64;
    while valor > 1 && passos < 120 {
        if valor % 2 == 0 {
            valor /= 2;
        } else {
            valor = valor.saturating_mul(3).saturating_add(1);
        }
        passos += 1;
    }

    (eh_primo, passos)
}

/// Versão SEQUENCIAL: usa apenas 1 thread da CPU com `.iter()` padrão.
fn executar_sequencial(dados: &[u64]) -> RelatorioAnalise {
    dados
        .iter()
        .map(|&n| analisar_numero(n))
        .fold(
            RelatorioAnalise {
                quantidade_primos: 0,
                soma_pontuacoes: 0,
                maior_pontuacao: 0,
            },
            |mut acc, (eh_primo, pontuacao)| {
                if eh_primo {
                    acc.quantidade_primos += 1;
                }
                acc.soma_pontuacoes += pontuacao as u128;
                acc.maior_pontuacao = acc.maior_pontuacao.max(pontuacao);
                acc
            },
        )
}

/// Versão PARALELA: distribui automaticamente entre todos os núcleos com `.par_iter()`!
fn executar_paralelo(dados: &[u64]) -> RelatorioAnalise {
    dados
        .par_iter()
        .map(|&n| analisar_numero(n))
        .fold(
            || RelatorioAnalise {
                quantidade_primos: 0,
                soma_pontuacoes: 0,
                maior_pontuacao: 0,
            },
            |mut acc, (eh_primo, pontuacao)| {
                if eh_primo {
                    acc.quantidade_primos += 1;
                }
                acc.soma_pontuacoes += pontuacao as u128;
                acc.maior_pontuacao = acc.maior_pontuacao.max(pontuacao);
                acc
            },
        )
        // Combina os sub-relatórios calculados por cada núcleo da CPU!
        .reduce(
            || RelatorioAnalise {
                quantidade_primos: 0,
                soma_pontuacoes: 0,
                maior_pontuacao: 0,
            },
            |a, b| RelatorioAnalise {
                quantidade_primos: a.quantidade_primos + b.quantidade_primos,
                soma_pontuacoes: a.soma_pontuacoes + b.soma_pontuacoes,
                maior_pontuacao: a.maior_pontuacao.max(b.maior_pontuacao),
            },
        )
}

fn main() {
    let total_elementos: u64 = 3_000_000;
    println!("==============================================================");
    println!("🦀 BENCHMARK DE PARALELISMO DE DADOS EM RUST (RAYON)");
    println!("==============================================================");
    println!("Threads no pool do Rayon : {}", rayon::current_num_threads());
    println!("Elementos processados    : {} números", total_elementos);
    println!("Dica: execute com `cargo run --release` para velocidade máxima!\n");

    let dados: Vec<u64> = (1..=total_elementos).collect();

    // 1. Medição Sequencial (1 núcleo)
    print!("⏳ Rodando pipeline SEQUENCIAL (.iter())... ");
    let inicio_seq = Instant::now();
    let relatorio_seq = executar_sequencial(&dados);
    let tempo_seq = inicio_seq.elapsed();
    println!("concluído em {:.3}s", tempo_seq.as_secs_f64());

    // 2. Medição Paralela (todos os núcleos via Rayon)
    print!("⚡ Rodando pipeline PARALELO   (.par_iter())... ");
    let inicio_par = Instant::now();
    let relatorio_par = executar_paralelo(&dados);
    let tempo_par = inicio_par.elapsed();
    println!("concluído em {:.3}s", tempo_par.as_secs_f64());

    // 3. Garante matematicamente que os dois modos produziram exatamente o mesmo resultado!
    assert_eq!(
        relatorio_seq, relatorio_par,
        "Os resultados sequencial e paralelo devem ser idênticos!"
    );

    let ganho = tempo_seq.as_secs_f64() / tempo_par.as_secs_f64().max(0.000_001);

    println!("\n--- Resultados Verificados ---");
    println!("Números primos encontrados : {}", relatorio_par.quantidade_primos);
    println!("Soma total de pontuações   : {}", relatorio_par.soma_pontuacoes);
    println!("Maior pontuação individual : {}", relatorio_par.maior_pontuacao);
    println!("\n🏆 Aceleração Multi-Core   : {:.2}x mais rápido com Rayon!", ganho);
}
"#,
            },
        ],
    },
];
