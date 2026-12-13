use crate::models::{Lesson, QaItem, Quiz, SyntaxItem};

pub const LESSONS: &[Lesson] = &[
    // =========================================================================
    // AULA 33 — Crates Essenciais: Serde, serde_json, thiserror e anyhow
    // =========================================================================
    Lesson {
        id: "33-crates-serde-erros",
        number: 33,
        track_number: 9,
        track_title: "Trilha 9: Ecossistema Cargo e Crates Interessantes do Mundo Real",
        title: "Serialização com Serde e Erros Profissionais (thiserror & anyhow)",
        subtitle: "crates.io, cargo add, #[derive(Serialize, Deserialize)] e a regra de ouro thiserror vs anyhow",
        level: "Especialista",
        estimated_minutes: 45,
        theory_html: r#"
<h2>Explorando o Ecossistema <code>crates.io</code> com <code>cargo add</code></h2>
<p>A biblioteca padrão de Rust (<code>std</code>) é propositalmente enxuta e estável, enquanto funcionalidades como JSON, HTTP, CLIs e criptografia evoluem rapidamente em pacotes comunitários chamados <strong>Crates</strong> no registro oficial <code>crates.io</code>.</p>

<pre><code># Adicionando dependências reais com features habilitadas:
cargo add serde --features derive
cargo add serde_json
cargo add thiserror anyhow</code></pre>

<p>Isso gera um <code>Cargo.toml</code> limpo e declarativo:</p>
<pre><code>[package]
name = "catalogo_app"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
thiserror = "2.0"
anyhow = "1.0"</code></pre>

<h2>1. <code>serde</code> + <code>serde_json</code>: Serialização Zero-Overhead</h2>
<p>Em outras linguagens, converter objetos para JSON usa <em>reflexão em tempo de execução</em> (lenta e propensa a falhas). O <strong>Serde</strong> (<em>SERialize / DEserialize</em>) usa macros procedurais em tempo de compilação para gerar o código de serialização sob medida para sua struct — tão rápido quanto um parser escrito à mão, e independente de formato (JSON, TOML, YAML, MessagePack, Bincode)!</p>

<pre><code>use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Produto {
    pub id: u64,
    pub nome_exibicao: String,      // No JSON vira "nomeExibicao"!
    pub preco_centavos: u64,        // No JSON vira "precoCentavos"!
    #[serde(default)]               // Se faltar no JSON recebido, usa false
    pub destaque: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cupom: Option&lt;String&gt;,
}

fn exemplo_serde() -&gt; Result&lt;(), serde_json::Error&gt; {
    let p = Produto {
        id: 7,
        nome_exibicao: "Teclado Mecânico".into(),
        preco_centavos: 45900,
        destaque: true,
        cupom: None,
    };
    let json = serde_json::to_string_pretty(&amp;p)?;
    let recuperado: Produto = serde_json::from_str(&amp;json)?;
    println!("Recuperado: {:?}", recuperado);
    Ok(())
}</code></pre>

<h2>2. A Dupla Perfeita de Erros: <code>thiserror</code> vs. <code>anyhow</code></h2>
<p>No mundo real, a comunidade Rust segue uma regra arquitetural cristalina para tratamento de erros:</p>

<table>
  <thead>
    <tr>
      <th>Crate</th>
      <th>Onde usar?</th>
      <th>Por quê?</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong><code>thiserror</code></strong></td>
      <td><strong>Bibliotecas e Domínio (<code>lib.rs</code>)</strong></td>
      <td>Gera implementações limpas de <code>std::error::Error</code> e <code>Display</code> para seus <code>enum</code>s tipados, permitindo que quem chama sua lib faça <code>match</code> exato em cada falha!</td>
    </tr>
    <tr>
      <td><strong><code>anyhow</code></strong></td>
      <td><strong>Aplicações Finais (<code>main.rs</code>, CLIs, Handlers)</strong></td>
      <td>Fornece <code>anyhow::Result&lt;T&gt;</code> (que aceita qualquer erro com <code>?</code>) e o método <code>.context("Ao ler config.json")</code> para mensagens de diagnóstico humanas e ricas!</td>
    </tr>
  </tbody>
</table>

<pre><code>use anyhow::{Context, Result};
use thiserror::Error;

// Na camada de domínio/biblioteca (tipado com `thiserror`):
#[derive(Debug, Error)]
pub enum ErroCatalogo {
    #[error("Produto '{0}' não pode ter preço zero")]
    PrecoInvalido(String),
    #[error("Falha de I/O no arquivo de estoque")]
    Io(#[from] std::io::Error),
}

// Na camada de aplicação/CLI (ergonômico com `anyhow`):
fn carregar_sistema(caminho: &amp;str) -&gt; Result&lt;String&gt; {
    let bruto = std::fs::read_to_string(caminho)
        .with_context(|| format!("Não foi possível abrir '{}'", caminho))?;
    Ok(bruto)
}</code></pre>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: "#[derive(Serialize, Deserialize)]",
                meaning: "Macro procedural do Serde que gera em compilação o serializador e desserializador para todos os campos da struct/enum.",
            },
            SyntaxItem {
                token: "#[serde(rename_all = \"camelCase\")]",
                meaning: "Mantém campos snake_case idiomáticos em Rust convertendo-os automaticamente para camelCase no JSON externo.",
            },
            SyntaxItem {
                token: "#[error(\"Preço inválido para {nome}\")]",
                meaning: "Atributo do `thiserror` que implementa `Display` automaticamente para variantes de um enum de erro.",
            },
            SyntaxItem {
                token: ".with_context(|| format!(...))?",
                meaning: "Método da trait `anyhow::Context` que anexa contexto de alto nível à cadeia de causas do erro antes de propagar com `?`.",
            },
        ],
        tips: &[
            "Use `cargo tree` no terminal para visualizar toda a árvore de dependências da sua crate e verificar versões compartilhadas.",
            "Sempre prefira `.with_context(|| format!(...))` (com closure lazy) em vez de `.context(format!(...))` no `anyhow`: assim o `format!` só aloca memória se realmente acontecer um erro!",
            "Você pode exportar e rodar o projeto real completo desta aula com `clap` + `serde` + `serde_json` clicando no template relacionado `cli-clap-serde` no catálogo de projetos!",
        ],
        qa: &[
            QaItem {
                question: "Se eu usar `serde_json::Value` em vez de criar uma `struct` tipada, ainda funciona?",
                answer: "Sim! `serde_json::Value` é um enum recursivo (`Null`, `Bool`, `Number`, `String`, `Array`, `Object`) ótimo para payloads dinâmicos ou desconhecidos, além da macro `serde_json::json!({ \"ok\": true })`. Mas sempre que o esquema for conhecido, prefira structs com `#[derive(Deserialize)]` para validação estática e performance máxima.",
            },
            QaItem {
                question: "Devo expor `anyhow::Error` na assinatura pública de uma biblioteca publicada no crates.io?",
                answer: "Evite! Quando uma biblioteca retorna `anyhow::Error`, o consumidor perde a capacidade de inspecionar variantes específicas em tempo de compilação com `match`. Use um `enum` próprio com `thiserror` na biblioteca e deixe o `anyhow` para o binário da aplicação.",
            },
        ],
        quiz: Quiz {
            question: "Qual é a combinação recomendada pela comunidade Rust para modelar erros em uma biblioteca de domínio (`lib.rs`) consumida por um binário CLI (`main.rs`)?",
            options: &[
                "Usar `panic!` na biblioteca e `catch_unwind` no `main.rs`.",
                "Usar `anyhow::Result` na biblioteca para esconder os tipos e `thiserror` apenas no `main.rs`.",
                "Definir enums de erro fortemente tipados com `thiserror` na biblioteca e usar `anyhow::Result` com `.context(...)` na camada de aplicação (`main.rs`).",
                "Converter todos os erros imediatamente para `Result<T, String>` em todas as camadas.",
            ],
            correct_index: 2,
            explanation: "`thiserror` cria erros estruturados que preservam tipos e causas (`#[from]`) para quem consome a biblioteca, enquanto `anyhow` unifica erros heterogêneos com pilha de contexto legível na borda da aplicação.",
        },
        exercise_prompt_html: r#"
<p>No editor offline (que compila instantaneamente com <code>rustc</code> puro), fornecemos uma mini-camada <code>ToJson</code> inspirada nos internos do <strong>Serde</strong> + um erro tipado estilo <strong><code>thiserror</code></strong>! (E lembre-se: você pode abrir o template completo <code>cli-clap-serde</code> para rodar o Serde real com Cargo!)</p>
<ol>
  <li>Implemente <code>pub fn escapar_json_str(s: &amp;str) -&gt; String</code>:
    <ul>
      <li>Envolva o texto entre aspas duplas <code>"..."</code>, escapando barra invertida <code>\</code> como <code>\\</code>, aspas duplas <code>"</code> como <code>\"</code> e quebra de linha <code>\n</code> como <code>\n</code> literal (dois caracteres: <code>\</code> seguido de <code>n</code>).</li>
    </ul>
  </li>
  <li>Implemente a trait <code>ToJson</code> para <code>ItemCatalogo</code> usando convenção <strong>camelCase</strong> (como <code>#[serde(rename_all = "camelCase")]</code>):
    <ul>
      <li>Gere exatamente: <code>{"id":1,"nomeItem":"...","precoCentavos":100,"emEstoque":true}</code> (usando <code>escapar_json_str(&amp;self.nome_item)</code> para o campo <code>"nomeItem"</code>!).</li>
    </ul>
  </li>
  <li>Implemente <code>pub fn exportar_catalogo_validado(itens: &amp;[ItemCatalogo]) -&gt; Result&lt;String, ErroDominio&gt;</code>:
    <ul>
      <li>Valide cada item: se <code>item.nome_item.trim().is_empty()</code>, retorne <code>Err(ErroDominio::NomeVazio(item.id))</code>; se <code>item.preco_centavos == 0</code>, retorne <code>Err(ErroDominio::PrecoZero(item.nome_item.clone()))</code>.</li>
      <li>Se todos forem válidos, serialize a fatia como um array JSON <code>[item1,item2,...]</code> usando a implementação de <code>ToJson</code> para <code>[T]</code> já fornecida!</li>
    </ul>
  </li>
  <li>No <code>main()</code>, exporte os dois itens já configurados e imprima o JSON gerado!</li>
</ol>
"#,
        starter_code: r#"use std::fmt;

/// Mini-trait espelhando o papel de `serde::Serialize` + `serde_json::to_string`
pub trait ToJson {
    fn to_json(&self) -> String;
}

impl<T: ToJson> ToJson for [T] {
    fn to_json(&self) -> String {
        let partes: Vec<String> = self.iter().map(|item| item.to_json()).collect();
        format!("[{}]", partes.join(","))
    }
}

/// Enum de erro tipado no padrão gerado por `#[derive(thiserror::Error)]`
#[derive(Debug, PartialEq)]
pub enum ErroDominio {
    NomeVazio(u64),
    PrecoZero(String),
}

impl fmt::Display for ErroDominio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroDominio::NomeVazio(id) => write!(f, "Item #{} possui nome vazio", id),
            ErroDominio::PrecoZero(nome) => write!(f, "Item '{}' nao pode custar zero", nome),
        }
    }
}

impl std::error::Error for ErroDominio {}

pub struct ItemCatalogo {
    pub id: u64,
    pub nome_item: String,
    pub preco_centavos: u64,
    pub em_estoque: bool,
}

pub fn escapar_json_str(s: &str) -> String {
    // Envolva em "..." escapando `\`, `"` e `\n`
    todo!()
}

impl ToJson for ItemCatalogo {
    fn to_json(&self) -> String {
        // Gere {"id":...,"nomeItem":...,"precoCentavos":...,"emEstoque":...}
        todo!()
    }
}

pub fn exportar_catalogo_validado(itens: &[ItemCatalogo]) -> Result<String, ErroDominio> {
    todo!()
}

fn main() {
    let itens = vec![
        ItemCatalogo {
            id: 1,
            nome_item: String::from("Livro \"Rust\""),
            preco_centavos: 8990,
            em_estoque: true,
        },
        ItemCatalogo {
            id: 2,
            nome_item: String::from("Adesivo Ferris"),
            preco_centavos: 1500,
            em_estoque: false,
        },
    ];

    let json = exportar_catalogo_validado(&itens).expect("catalogo valido");
    println!("{}", json);
}
"#,
        test_harness: r#"
#[cfg(test)]
mod __avaliador_aula33 {
    use super::*;

    #[test]
    fn testa_escape_json_correto() {
        assert_eq!(escapar_json_str("Oi \"Rust\"\nC:\\dir"), "\"Oi \\\"Rust\\\"\\nC:\\\\dir\"");
    }

    #[test]
    fn testa_serializacao_camel_case() {
        let item = ItemCatalogo {
            id: 42,
            nome_item: String::from("Cafe"),
            preco_centavos: 2500,
            em_estoque: true,
        };
        assert_eq!(
            item.to_json(),
            "{\"id\":42,\"nomeItem\":\"Cafe\",\"precoCentavos\":2500,\"emEstoque\":true}"
        );
    }

    #[test]
    fn testa_erros_dominio_validados() {
        let invalido_nome = vec![ItemCatalogo {
            id: 9,
            nome_item: String::from("   "),
            preco_centavos: 100,
            em_estoque: true,
        }];
        assert_eq!(
            exportar_catalogo_validado(&invalido_nome),
            Err(ErroDominio::NomeVazio(9))
        );

        let invalido_preco = vec![ItemCatalogo {
            id: 10,
            nome_item: String::from("Brinde"),
            preco_centavos: 0,
            em_estoque: true,
        }];
        assert_eq!(
            exportar_catalogo_validado(&invalido_preco),
            Err(ErroDominio::PrecoZero(String::from("Brinde")))
        );
    }
}
"#,
        expected_stdout: &[
            "[{\"id\":1,\"nomeItem\":\"Livro \\\"Rust\\\"\",\"precoCentavos\":8990,\"emEstoque\":true},{\"id\":2,\"nomeItem\":\"Adesivo Ferris\",\"precoCentavos\":1500,\"emEstoque\":false}]",
        ],
        required_patterns: &[
            "impl ToJson for ItemCatalogo",
            "nomeItem",
            "precoCentavos",
            "ErroDominio::NomeVazio",
            "ErroDominio::PrecoZero",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Em `escapar_json_str`, crie `let mut out = String::from(\"\\\"\");`, percorra `for c in s.chars()` tratando `'\\\\' => out.push_str(\"\\\\\\\\\")`, `'\"' => out.push_str(\"\\\\\\\"\")`, `'\\n' => out.push_str(\"\\\\n\")` e `c => out.push(c)`, fechando com `out.push('\"');`.",
            "Em `impl ToJson for ItemCatalogo`, use `format!(\"{{\\\"id\\\":{},\\\"nomeItem\\\":{},\\\"precoCentavos\\\":{},\\\"emEstoque\\\":{}}}\", self.id, escapar_json_str(&self.nome_item), self.preco_centavos, self.em_estoque)`.",
            "Em `exportar_catalogo_validado`, valide todos os itens num `for item in itens` e no final retorne `Ok(itens.to_json())`!",
        ],
        solution_code: r#"use std::fmt;

pub trait ToJson {
    fn to_json(&self) -> String;
}

impl<T: ToJson> ToJson for [T] {
    fn to_json(&self) -> String {
        let partes: Vec<String> = self.iter().map(|item| item.to_json()).collect();
        format!("[{}]", partes.join(","))
    }
}

#[derive(Debug, PartialEq)]
pub enum ErroDominio {
    NomeVazio(u64),
    PrecoZero(String),
}

impl fmt::Display for ErroDominio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroDominio::NomeVazio(id) => write!(f, "Item #{} possui nome vazio", id),
            ErroDominio::PrecoZero(nome) => write!(f, "Item '{}' nao pode custar zero", nome),
        }
    }
}

impl std::error::Error for ErroDominio {}

pub struct ItemCatalogo {
    pub id: u64,
    pub nome_item: String,
    pub preco_centavos: u64,
    pub em_estoque: bool,
}

pub fn escapar_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            outro => out.push(outro),
        }
    }
    out.push('"');
    out
}

impl ToJson for ItemCatalogo {
    fn to_json(&self) -> String {
        format!(
            "{{\"id\":{},\"nomeItem\":{},\"precoCentavos\":{},\"emEstoque\":{}}}",
            self.id,
            escapar_json_str(&self.nome_item),
            self.preco_centavos,
            self.em_estoque
        )
    }
}

pub fn exportar_catalogo_validado(itens: &[ItemCatalogo]) -> Result<String, ErroDominio> {
    for item in itens {
        if item.nome_item.trim().is_empty() {
            return Err(ErroDominio::NomeVazio(item.id));
        }
        if item.preco_centavos == 0 {
            return Err(ErroDominio::PrecoZero(item.nome_item.clone()));
        }
    }
    Ok(itens.to_json())
}

fn main() {
    let itens = vec![
        ItemCatalogo {
            id: 1,
            nome_item: String::from("Livro \"Rust\""),
            preco_centavos: 8990,
            em_estoque: true,
        },
        ItemCatalogo {
            id: 2,
            nome_item: String::from("Adesivo Ferris"),
            preco_centavos: 1500,
            em_estoque: false,
        },
    ];

    let json = exportar_catalogo_validado(&itens).expect("catalogo valido");
    println!("{}", json);
}
"#,
        solution_explanation: "Você acabou de implementar manualmente exatamente o código que `#[derive(Serialize)]` com `#[serde(rename_all = \"camelCase\")]` gera em tempo de compilação, combinado com validação de domínio fortemente tipada no padrão `thiserror`!",
        related_project_id: Some("cli-clap-serde"),
    },

    // =========================================================================
    // AULA 34 — Terminal Turbo: Clap (CLI), Rayon (Multi-Core) e Ratatui (TUI)
    // =========================================================================
    Lesson {
        id: "34-crates-clap-rayon-ratatui",
        number: 34,
        track_number: 9,
        track_title: "Trilha 9: Ecossistema Cargo e Crates Interessantes do Mundo Real",
        title: "Ferramentas de Terminal Turbo: Clap, Rayon e Ratatui",
        subtitle: "CLIs declarativas com clap, paralelismo de 1 linha com rayon e dashboards TUI com ratatui",
        level: "Especialista",
        estimated_minutes: 45,
        theory_html: r#"
<h2>Por Que as Melhores Ferramentas de Terminal do Mundo São Escritas em Rust?</h2>
<p>Ferramentas modernas como <code>ripgrep</code>, <code>fd</code>, <code>bat</code>, <code>starship</code>, <code>zellij</code> e <code>bottom</code> escolheram Rust por iniciar em menos de 2 milissegundos (sem VM/GC), distribuir um único binário estático e saturar todos os núcleos da CPU com segurança. Três crates formam a espinha dorsal desse ecossistema:</p>

<pre><code>cargo add clap --features derive
cargo add rayon
cargo add ratatui crossterm</code></pre>

<pre><code># Cargo.toml
[dependencies]
clap = { version = "4.5", features = ["derive"] }
rayon = "1.10"
ratatui = "0.29"
crossterm = "0.28"</code></pre>

<h2>1. <code>clap</code>: Argumentos de Linha de Comando Fortemente Tipados</h2>
<p>Com a feature <code>derive</code>, você declara uma <code>struct</code> com comentários de documentação <code>///</code> e o <strong>Clap</strong> gera automaticamente o parser completo, validação de tipos, valores padrão, subcomandos e uma tela <code>--help</code> impecável!</p>

<pre><code>use clap::Parser;

/// Analisador paralelo de logs de alta velocidade
#[derive(Parser, Debug)]
#[command(version, about)]
struct CliArgs {
    /// Filtro de severidade (ex: ERROR, WARN)
    #[arg(short, long, default_value = "ERROR")]
    filtro: String,

    /// Número de threads trabalhadoras
    #[arg(short = 'j', long, default_value_t = 4)]
    workers: usize,
}

// No main(): let args = CliArgs::parse();</code></pre>

<h2>2. <code>rayon</code>: Paralelismo Multi-Core Troca <code>.iter()</code> por <code>.par_iter()</code>!</h2>
<p>O <strong>Rayon</strong> é uma obra-prima da concorrência sem medo de Rust: basta importar <code>use rayon::prelude::*;</code> e trocar <code>.iter()</code> por <strong><code>.par_iter()</code></strong>. O Rayon divide automaticamente a carga em uma pool de threads <em>work-stealing</em> (roubo de trabalho), mantendo a garantia do compilador contra Data Races!</p>

<pre><code>use rayon::prelude::*;

fn contar_erros_multicore(linhas: &amp;[String], filtro: &amp;str) -&gt; usize {
    linhas
        .par_iter() // &lt;-- Distribui automaticamente entre todos os cores da CPU!
        .filter(|linha| linha.contains(filtro))
        .count()
}</code></pre>

<h2>3. <code>ratatui</code> + <code>crossterm</code>: Dashboards Gráficos no Terminal (TUI)</h2>
<p>Para painéis interativos em tempo real no terminal (estilo <code>htop</code> ou <code>lazygit</code>), o <strong>Ratatui</strong> desenha layouts flexíveis, tabelas, abas, gráficos e barras de progresso usando <code>crossterm</code> para capturar teclado/mouse em modo raw:</p>

<pre><code>use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};

fn desenhar_painel(frame: &amp;mut Frame, progresso_pct: u16, status: &amp;str) {
    let areas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(1)])
        .split(frame.area());

    let barra = Gauge::default()
        .block(Block::bordered().title(" Processamento Rayon "))
        .percent(progresso_pct);
    frame.render_widget(barra, areas[0]);

    let resumo = Paragraph::new(status)
        .block(Block::default().borders(Borders::ALL).title(" Logs "));
    frame.render_widget(resumo, areas[1]);
}</code></pre>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: "#[derive(Parser)] / CliArgs::parse()",
                meaning: "Gera parser completo de flags curtas (-f), longas (--filtro), --help e validação de tipos com `clap`.",
            },
            SyntaxItem {
                token: "#[arg(short, long, default_value_t = 4)]",
                meaning: "Configura o campo da struct para aceitar `-w 8` ou `--workers 8`, assumindo `4` quando omitido.",
            },
            SyntaxItem {
                token: "colecao.par_iter().map(...).sum()",
                meaning: "Iterador paralelo do `rayon`: particiona o slice dinamicamente entre os núcleos da CPU com work-stealing.",
            },
            SyntaxItem {
                token: "frame.render_widget(widget, retangulo)",
                meaning: "Renderiza um componente visual (`Block`, `Table`, `Gauge`, `Chart`) em uma sub-área calculada pelo `Layout` do `ratatui`.",
            },
        ],
        tips: &[
            "O Rayon brilha quando cada item ou lote tem trabalho computacional relevante (hashing, parsing, compressão, matemática). Para vetores minúsculos de 20 inteiros, `.iter()` sequencial é mais rápido porque evita a sincronização entre threads.",
            "Em apps `ratatui`, SEMPRE restaure o terminal (saindo da Alternate Screen e desativando o Raw Mode) inclusive em caso de `panic!` — o `ratatui::init()` e `ratatui::restore()` modernos já instalam esse hook de segurança para você!",
            "Explore o template completo `tui-ratatui-dashboard` deste curso para compilar e abrir um dashboard TUI interativo de verdade no seu terminal!",
        ],
        qa: &[
            QaItem {
                question: "O que acontece se eu tentar mutar uma variável externa não-sincronizada dentro de `par_iter().for_each(|x| ...)` no Rayon?",
                answer: "O código simplesmente NÃO compila! Porque o Rayon exige closures `Sync + Send`, o próprio compilador Rust impede qualquer corrida de dados, forçando você a usar reduções funcionais (`map` + `reduce`/`sum`/`collect`) ou tipos atômicos/Mutex.",
            },
            QaItem {
                question: "Qual a diferença entre `clap` com Derive API vs Builder API?",
                answer: "A Derive API (`#[derive(Parser)]` em structs/enums) é declarativa, fortemente tipada e usada em 95% dos projetos modernos em Rust. A Builder API (`Command::new(...).arg(...)`) permite construir flags dinamicamente em tempo de execução (ex: plugins lidos de um arquivo de configuração).",
            },
        ],
        quiz: Quiz {
            question: "Por que trocar `.iter()` por `.par_iter()` da crate `rayon` é garantido como livre de Data Races em Rust?",
            options: &[
                "Porque o Rayon clona toda a memória do processo em subprocessos isolados via `fork()`.",
                "Porque os métodos paralelos do Rayon exigem os trait bounds `Send` e `Sync` nos elementos e nas closures, fazendo o compilador rejeitar acessos mutáveis compartilhados não sincronizados.",
                "Porque o Rayon roda todas as closures em uma única thread usando green threads cooperativas.",
                "Porque o Rayon insere automaticamente um `Mutex` global ao redor de cada iteração do loop.",
            ],
            correct_index: 1,
            explanation: "O Rayon se apoia diretamente no sistema de tipos do Rust (`Send` e `Sync`): se sua closure tentar capturar `&mut variavel` externa, ela não implementará `Sync`, e o compilador bloqueará o bug antes mesmo de gerar o executável!",
        },
        exercise_prompt_html: r#"
<p>Vamos praticar a arquitetura de uma ferramenta CLI de alta performance unindo um <strong>parser tipado estilo Clap</strong> com uma <strong>trait de extensão <code>ParMapExt</code> estilo Rayon</strong> construída sobre <code>std::thread::scope</code>!</p>
<ol>
  <li>Implemente <code>CliConfig::from_args(args: &amp;[&amp;str]) -&gt; Result&lt;Self, String&gt;</code>:
    <ul>
      <li>Valores padrão: <code>filtro = String::from("ERROR")</code> e <code>workers = 2usize</code>.</li>
      <li>Percorra os tokens: ao encontrar <code>"--filtro"</code>, leia o próximo argumento como <code>filtro</code> (se faltar valor, retorne <code>Err("Faltou valor para --filtro".into())</code>).</li>
      <li>Ao encontrar <code>"--workers"</code>, leia e faça parse do próximo argumento como <code>usize</code> (retornando <code>Err</code> se faltar valor, se falhar o parse ou se <code>workers == 0</code>).</li>
      <li>Se aparecer qualquer flag desconhecida, retorne <code>Err(format!("Flag desconhecida: {}", token))</code>.</li>
    </ul>
  </li>
  <li>Implemente a trait <code>ParMapExt&lt;T&gt;</code> para <code>[T]</code> (<code>pub fn par_map&lt;U, F&gt;(&amp;self, workers: usize, f: F) -&gt; Vec&lt;U&gt;</code> onde <code>T: Sync, U: Send, F: Fn(&amp;T) -&gt; U + Sync</code>):
    <ul>
      <li>Divida <code>self</code> em até <code>workers.max(1)</code> fatias equilibradas (<code>let tam_bloco = (self.len() + w - 1) / w;</code>; se <code>self.is_empty()</code>, retorne <code>Vec::new()</code>).</li>
      <li>Dentro de <code>std::thread::scope(|s| { ... })</code>, dispare uma thread para cada <code>bloco</code> em <code>self.chunks(tam_bloco)</code> mapeando <code>bloco.iter().map(f).collect::&lt;Vec&lt;U&gt;&gt;()</code>, colete os <code>JoinHandle</code>s na ordem e achate os resultados preservando a ordem exata dos elementos!</li>
    </ul>
  </li>
  <li>No <code>main()</code>, faça o parse de <code>&amp;["--filtro", "WARN", "--workers", "2"]</code>, aplique <code>par_map</code> nos logs para contar caracteres das linhas que contêm o filtro (ou <code>0</code> caso contrário) e imprima: <code>Filtro: {} | Workers: {} | Tamanhos: {:?}</code>.</li>
</ol>
"#,
        starter_code: r#"use std::thread;

#[derive(Debug, PartialEq)]
pub struct CliConfig {
    pub filtro: String,
    pub workers: usize,
}

impl CliConfig {
    pub fn from_args(args: &[&str]) -> Result<Self, String> {
        // Valores padrão: filtro = "ERROR", workers = 2
        // Suporte "--filtro <texto>" e "--workers <usize >= 1>"
        todo!()
    }
}

/// Trait de extensão inspirada no `rayon::prelude::ParallelIterator`!
pub trait ParMapExt<T: Sync> {
    fn par_map<U, F>(&self, workers: usize, f: F) -> Vec<U>
    where
        U: Send,
        F: Fn(&T) -> U + Sync;
}

impl<T: Sync> ParMapExt<T> for [T] {
    fn par_map<U, F>(&self, workers: usize, f: F) -> Vec<U>
    where
        U: Send,
        F: Fn(&T) -> U + Sync,
    {
        // Use thread::scope e self.chunks(...) preservando a ordem original dos itens!
        todo!()
    }
}

fn main() {
    let cfg = CliConfig::from_args(&["--filtro", "WARN", "--workers", "2"]).unwrap();
    let logs = [
        "INFO servidor iniciado",
        "WARN cache acima de 80%",
        "ERROR timeout banco",
        "WARN fila crescendo",
    ];

    let tamanhos = logs.par_map(cfg.workers, |linha| {
        if linha.contains(&cfg.filtro) {
            linha.len()
        } else {
            0
        }
    });

    println!(
        "Filtro: {} | Workers: {} | Tamanhos: {:?}",
        cfg.filtro, cfg.workers, tamanhos
    );
}
"#,
        test_harness: r#"
#[cfg(test)]
mod __avaliador_aula34 {
    use super::*;

    #[test]
    fn testa_cli_config_padroes_e_erros() {
        assert_eq!(
            CliConfig::from_args(&[]),
            Ok(CliConfig {
                filtro: String::from("ERROR"),
                workers: 2
            })
        );
        assert_eq!(
            CliConfig::from_args(&["--workers", "4", "--filtro", "CRITICAL"]),
            Ok(CliConfig {
                filtro: String::from("CRITICAL"),
                workers: 4
            })
        );
        assert!(CliConfig::from_args(&["--workers", "0"]).is_err());
        assert!(CliConfig::from_args(&["--workers", "abc"]).is_err());
        assert!(CliConfig::from_args(&["--filtro"]).is_err());
        assert!(CliConfig::from_args(&["--inexistente"]).is_err());
    }

    #[test]
    fn testa_par_map_preserva_ordem_em_paralelo() {
        let entrada: Vec<i64> = (1..=10).collect();
        let dobrados = entrada.par_map(3, |&x| x * 10);
        assert_eq!(dobrados, vec![10, 20, 30, 40, 50, 60, 70, 80, 90, 100]);

        let vazio: [i32; 0] = [];
        assert_eq!(vazio.par_map(4, |&x| x), Vec::<i32>::new());
    }
}
"#,
        expected_stdout: &[
            "Filtro: WARN | Workers: 2 | Tamanhos: [0, 23, 0, 19]",
        ],
        required_patterns: &[
            "impl CliConfig",
            "ParMapExt",
            "thread::scope",
            "chunks(",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Em `CliConfig::from_args`, use um índice `let mut i = 0; while i < args.len() { match args[i] { \"--filtro\" => { ...; i += 2; } \"--workers\" => { ...; i += 2; } outro => return Err(...) } }`.",
            "Em `par_map`, trate `if self.is_empty() { return Vec::new(); }`, calcule `let w = workers.max(1); let tam_bloco = (self.len() + w - 1) / w;` e referencie `let f_ref = &f;` antes de disparar os workers no `thread::scope`!",
            "Guarde cada `s.spawn(move || bloco.iter().map(f_ref).collect::<Vec<U>>())` em um `Vec` de handles, e ao final faça `for h in handles { saida.extend(h.join().unwrap()); }` — isso preserva 100% da ordem original!",
        ],
        solution_code: r#"use std::thread;

#[derive(Debug, PartialEq)]
pub struct CliConfig {
    pub filtro: String,
    pub workers: usize,
}

impl CliConfig {
    pub fn from_args(args: &[&str]) -> Result<Self, String> {
        let mut filtro = String::from("ERROR");
        let mut workers = 2usize;
        let mut i = 0;

        while i < args.len() {
            match args[i] {
                "--filtro" => {
                    let val = args
                        .get(i + 1)
                        .ok_or_else(|| String::from("Faltou valor para --filtro"))?;
                    filtro = (*val).to_string();
                    i += 2;
                }
                "--workers" => {
                    let val = args
                        .get(i + 1)
                        .ok_or_else(|| String::from("Faltou valor para --workers"))?;
                    let n = val
                        .parse::<usize>()
                        .map_err(|_| String::from("Numero invalido para --workers"))?;
                    if n == 0 {
                        return Err(String::from("Workers deve ser >= 1"));
                    }
                    workers = n;
                    i += 2;
                }
                outro => return Err(format!("Flag desconhecida: {}", outro)),
            }
        }

        Ok(Self { filtro, workers })
    }
}

pub trait ParMapExt<T: Sync> {
    fn par_map<U, F>(&self, workers: usize, f: F) -> Vec<U>
    where
        U: Send,
        F: Fn(&T) -> U + Sync;
}

impl<T: Sync> ParMapExt<T> for [T] {
    fn par_map<U, F>(&self, workers: usize, f: F) -> Vec<U>
    where
        U: Send,
        F: Fn(&T) -> U + Sync,
    {
        if self.is_empty() {
            return Vec::new();
        }
        let w = workers.max(1);
        let tam_bloco = (self.len() + w - 1) / w;
        let f_ref = &f;

        thread::scope(|s| {
            let mut handles = Vec::new();
            for bloco in self.chunks(tam_bloco) {
                handles.push(s.spawn(move || bloco.iter().map(f_ref).collect::<Vec<U>>()));
            }
            let mut resultado = Vec::with_capacity(self.len());
            for h in handles {
                resultado.extend(h.join().unwrap());
            }
            resultado
        })
    }
}

fn main() {
    let cfg = CliConfig::from_args(&["--filtro", "WARN", "--workers", "2"]).unwrap();
    let logs = [
        "INFO servidor iniciado",
        "WARN cache acima de 80%",
        "ERROR timeout banco",
        "WARN fila crescendo",
    ];

    let tamanhos = logs.par_map(cfg.workers, |linha| {
        if linha.contains(&cfg.filtro) {
            linha.len()
        } else {
            0
        }
    });

    println!(
        "Filtro: {} | Workers: {} | Tamanhos: {:?}",
        cfg.filtro, cfg.workers, tamanhos
    );
}
"#,
        solution_explanation: "Observe como os trait bounds `T: Sync`, `U: Send` e `F: Fn(&T) -> U + Sync` em `ParMapExt` são idênticos aos que o `rayon` usa! Isso permite compartilhar `&[T]` e `&f` entre múltiplas threads simultâneas sem nenhuma cópia nem Mutex na computação, juntando os blocos em ordem determinística.",
        related_project_id: Some("tui-ratatui-dashboard"),
    },

    // =========================================================================
    // AULA 35 — Rust na Web Assíncrona: Tokio, Reqwest e Axum
    // =========================================================================
    Lesson {
        id: "35-crates-tokio-reqwest-axum",
        number: 35,
        track_number: 9,
        track_title: "Trilha 9: Ecossistema Cargo e Crates Interessantes do Mundo Real",
        title: "Rust na Web e Redes Assíncronas: Tokio, Reqwest e Axum",
        subtitle: "Runtime multi-thread Tokio, cliente HTTP Reqwest e APIs REST ultrarrápidas com extractors do Axum",
        level: "Especialista",
        estimated_minutes: 50,
        theory_html: r#"
<h2>A Stack Padrão Ouro da Web em Rust</h2>
<p>Quando empresas como Discord, Cloudflare, AWS e Fly.io escrevem microsserviços de baixíssima latência e consumo mínimo de memória em Rust, três crates lideram com folga o ecossistema:</p>

<pre><code>cargo add tokio --features full
cargo add axum
cargo add reqwest --features json
cargo add serde --features derive
cargo add serde_json</code></pre>

<pre><code># Cargo.toml
[dependencies]
tokio = { version = "1.43", features = ["full"] }
axum = "0.8"
reqwest = { version = "0.12", features = ["json"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"</code></pre>

<h2>1. <code>tokio</code>: O Motor Assíncrono Multi-Thread</h2>
<p>Na Aula 31 construímos um mini-executor <code>block_on</code>. O <strong>Tokio</strong> é o executor industrial completo com agendador <em>work-stealing</em>, timers não-bloqueantes, sockets TCP/UDP assíncronos, canais e sincronização:</p>
<ul>
  <li><code>#[tokio::main]</code>: inicializa a pool de threads do runtime e executa seu <code>async fn main()</code>.</li>
  <li><code>tokio::spawn(async move { ... })</code>: agenda uma nova tarefa leve concorrente (como uma goroutine segura!).</li>
  <li><code>tokio::select!</code>: corre múltiplas operações assíncronas ao mesmo tempo e reage à primeira que completar (perfeito para timeouts e cancelamento limpo!).</li>
</ul>

<h2>2. <code>reqwest</code>: Cliente HTTP Ergonômico</h2>
<p>Precisa consumir uma API REST externa com TLS, pool de conexões automática e desserialização JSON direta para uma struct Serde?</p>
<pre><code>#[derive(serde::Deserialize, Debug)]
struct CotacaoApi {
    moeda: String,
    valor: f64,
}

async fn consultar_api(cliente: &amp;reqwest::Client) -&gt; Result&lt;CotacaoApi, reqwest::Error&gt; {
    let resp = cliente
        .get("https://api.exemplo.com/cotacao/USD")
        .timeout(std::time::Duration::from_secs(3))
        .send()
        .await?
        .json::&lt;CotacaoApi&gt;()
        .await?;
    Ok(resp)
}</code></pre>

<h2>3. <code>axum</code>: Servidores Web com <em>Extractors</em> Tipados</h2>
<p>Criado pela própria equipe oficial do Tokio, o <strong>Axum</strong> não usa macros mágicas nas rotas! Ele usa o próprio sistema de tipos e traits do Rust através de <strong>Extractors</strong> (<code>State</code>, <code>Path</code>, <code>Query</code>, <code>Json</code>): basta declarar os parâmetros na sua função handler e o Axum valida, extrai o JSON/parâmetro de rota ou responde HTTP 400/422 automaticamente!</p>

<pre><code>use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct AppState {
    visitas: Arc&lt;Mutex&lt;u64&gt;&gt;,
}

#[derive(Serialize, Deserialize)]
struct RespostaStatus {
    usuario: String,
    visitas_totais: u64,
}

// Handler Axum: os parâmetros `State` e `Path` são Extractors fortemente tipados!
async fn saudar_usuario(
    State(estado): State&lt;AppState&gt;,
    Path(nome): Path&lt;String&gt;,
) -&gt; Json&lt;RespostaStatus&gt; {
    let mut total = estado.visitas.lock().unwrap();
    *total += 1;
    Json(RespostaStatus {
        usuario: nome,
        visitas_totais: *total,
    })
}

#[tokio::main]
async fn main() {
    let estado = AppState { visitas: Arc::new(Mutex::new(0)) };
    let app = Router::new()
        .route("/usuarios/{nome}", get(saudar_usuario))
        .with_state(estado);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}</code></pre>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: "#[tokio::main] async fn main()",
                meaning: "Macro de atributo que cria o Runtime Tokio e executa a Future de `main` sobre sua pool de threads.",
            },
            SyntaxItem {
                token: "State(estado): State<AppState>",
                meaning: "Extractor do Axum por desestruturação de tuple-struct que injeta o estado compartilhado no handler.",
            },
            SyntaxItem {
                token: "Router::new().route(\"/itens\", post(criar)).with_state(s)",
                meaning: "Construtor fluente e imutável de tabela de rotas HTTP associada a um estado fortemente tipado.",
            },
            SyntaxItem {
                token: "tokio::select! { a = fut1 => ..., b = fut2 => ... }",
                meaning: "Multiplexa várias Futures concorrentes na mesma tarefa e cancela as demais assim que a primeira vence.",
            },
        ],
        tips: &[
            "Ao usar `reqwest`, crie um único `reqwest::Client::new()` na inicialização e compartilhe-o no `AppState` (ele usa `Arc` internamente): recriar o `Client` a cada requisição desperdiça o pool de conexões HTTP Keep-Alive e handshakes TLS!",
            "No Axum, a ordem dos Extractors nos parâmetros do handler importa para o último parâmetro: extractors que consomem o corpo HTTP (como `Json<T>` ou `String`) devem vir por ÚLTIMO na lista de parâmetros da função, depois de `State`, `Path` e `HeaderMap`!",
            "Abra o template completo `web-axum-tokio` deste curso para subir uma API REST real com Axum + Tokio na porta local e testar com `curl`!",
        ],
        qa: &[
            QaItem {
                question: "Como o cancelamento funciona no `tokio::select!` quando um ramo termina primeiro?",
                answer: "Em Rust assíncrono, cancelar uma tarefa significa simplesmente dar `drop()` na máquina de estado (`Future`) dos ramos perdedores no próximo ponto `.await`! Todos os destrutores (`Drop`) das variáveis locais daquelas futures rodam limpando sockets e buffers automaticamente.",
            },
            QaItem {
                question: "Por que o `AppState` no Axum normalmente envolve dados mutáveis em `Arc<Mutex<T>>` ou `Arc<RwLock<T>>`?",
                answer: "Porque o Tokio processa centenas de requisições HTTP simultaneamente em múltiplas threads trabalhadoras: o Axum clona o `AppState` (`Clone` barato via `Arc`) para cada requisição concorrente!",
            },
        ],
        quiz: Quiz {
            question: "Na arquitetura do framework web `axum`, como um handler HTTP declara que precisa receber o estado compartilhado da aplicação, um parâmetro da URL e um corpo JSON validado?",
            options: &[
                "Lendo variáveis globais `static mut` e fazendo parsing manual de bytes brutos em todos os handlers.",
                "Declarando Extractors tipados diretamente nos parâmetros da função handler (ex: `State(st): State<AppState>, Path(id): Path<u64>, Json(payload): Json<NovoItem>`).",
                "Herdando de uma classe base `BaseController` com anotações XML.",
                "Usando reflexão de tipos em tempo de execução para inspecionar nomes de variáveis locais.",
            ],
            correct_index: 1,
            explanation: "O Axum usa Extractors baseados nas traits `FromRequestParts` (para `State`, `Path`, `Headers`) e `FromRequest` (para o corpo `Json`), validando tudo pelo sistema de tipos antes mesmo de entrar no corpo do handler.",
        },
        exercise_prompt_html: r#"
<p>Vamos construir e usar um <strong>mini-roteador HTTP tipado no estilo exato do Axum</strong> (com <code>State&lt;S&gt;</code>, <code>Request</code>, <code>Response</code> e <code>Router&lt;S&gt;</code>) que roda 100% em memória no editor!</p>
<ol>
  <li>Complete o método <code>Router::handle(&amp;self, req: Request) -&gt; Response</code> na mini-camada Axum fornecida:
    <ul>
      <li>Procure na lista <code>self.rotas</code> uma rota cujo <code>metodo == req.metodo</code> e <code>caminho == req.caminho</code>.</li>
      <li>Se encontrar, chame <code>(rota.handler)(State(self.estado.clone()), req)</code> e retorne a <code>Response</code> produzida.</li>
      <li>Se não encontrar nenhuma rota correspondente, retorne <code>Response::json(404, "{\"erro\":\"nao_encontrado\"}")</code>.</li>
    </ul>
  </li>
  <li>Implemente dois handlers HTTP usando o extractor por desestruturação <code>State(estado): State&lt;EstadoApi&gt;</code>:
    <ul>
      <li><code>pub fn handler_saude(State(_estado): State&lt;EstadoApi&gt;, _req: Request) -&gt; Response</code>: retorna status <code>200</code> com JSON <code>"{\"status\":\"ok\"}"</code>.</li>
      <li><code>pub fn handler_criar_tarefa(State(estado): State&lt;EstadoApi&gt;, req: Request) -&gt; Response</code>:
        <ul>
          <li>Se <code>req.corpo.trim().is_empty()</code>, retorne status <code>400</code> com <code>"{\"erro\":\"corpo_vazio\"}"</code>.</li>
          <li>Caso contrário, dê lock em <code>estado.tarefas</code>, adicione <code>req.corpo.trim().to_string()</code>, obtenha o novo total de tarefas e retorne status <code>201</code> com <code>format!("{{\"criada\":true,\"total\":{}}}", total)</code>.</li>
        </ul>
      </li>
    </ul>
  </li>
  <li>Implemente <code>pub fn handler_listar_tarefas(State(estado): State&lt;EstadoApi&gt;, _req: Request) -&gt; Response</code> retornando status <code>200</code> com <code>format!("{{\"total\":{},\"itens\":{:?}}}", lista.len(), *lista)</code>.</li>
  <li>No <code>main()</code>, monte o <code>Router</code> registrando <code>("GET", "/saude")</code>, <code>("POST", "/tarefas")</code> e <code>("GET", "/tarefas")</code>, envie as requisições já configuradas e imprima os status e corpos!</li>
</ol>
"#,
        starter_code: r#"use std::sync::{Arc, Mutex};

/// Extractor inspirado em `axum::extract::State<S>`
pub struct State<S>(pub S);

pub struct Request {
    pub metodo: String,
    pub caminho: String,
    pub corpo: String,
}

impl Request {
    pub fn get(caminho: &str) -> Self {
        Self {
            metodo: String::from("GET"),
            caminho: caminho.to_string(),
            corpo: String::new(),
        }
    }

    pub fn post(caminho: &str, corpo: &str) -> Self {
        Self {
            metodo: String::from("POST"),
            caminho: caminho.to_string(),
            corpo: corpo.to_string(),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Response {
    pub status: u16,
    pub body: String,
}

impl Response {
    pub fn json(status: u16, body: impl Into<String>) -> Self {
        Self {
            status,
            body: body.into(),
        }
    }
}

type HandlerFn<S> = Box<dyn Fn(State<S>, Request) -> Response>;

struct Rota<S> {
    metodo: String,
    caminho: String,
    handler: HandlerFn<S>,
}

pub struct Router<S: Clone> {
    estado: S,
    rotas: Vec<Rota<S>>,
}

impl<S: Clone> Router<S> {
    pub fn with_state(estado: S) -> Self {
        Self {
            estado,
            rotas: Vec::new(),
        }
    }

    pub fn route<F>(mut self, metodo: &str, caminho: &str, handler: F) -> Self
    where
        F: Fn(State<S>, Request) -> Response + 'static,
    {
        self.rotas.push(Rota {
            metodo: metodo.to_string(),
            caminho: caminho.to_string(),
            handler: Box::new(handler),
        });
        self
    }

    pub fn handle(&self, req: Request) -> Response {
        // Despache para o handler da rota correspondente ou retorne 404 {"erro":"nao_encontrado"}
        todo!()
    }
}

#[derive(Clone)]
pub struct EstadoApi {
    pub tarefas: Arc<Mutex<Vec<String>>>,
}

pub fn handler_saude(State(_estado): State<EstadoApi>, _req: Request) -> Response {
    todo!()
}

pub fn handler_criar_tarefa(State(estado): State<EstadoApi>, req: Request) -> Response {
    todo!()
}

pub fn handler_listar_tarefas(State(estado): State<EstadoApi>, _req: Request) -> Response {
    todo!()
}

fn main() {
    let estado = EstadoApi {
        tarefas: Arc::new(Mutex::new(Vec::new())),
    };

    let app = Router::with_state(estado)
        .route("GET", "/saude", handler_saude)
        .route("POST", "/tarefas", handler_criar_tarefa)
        .route("GET", "/tarefas", handler_listar_tarefas);

    let r1 = app.handle(Request::get("/saude"));
    let r2 = app.handle(Request::post("/tarefas", "Estudar Axum"));
    let r3 = app.handle(Request::get("/tarefas"));

    println!("{} {}", r1.status, r1.body);
    println!("{} {}", r2.status, r2.body);
    println!("{} {}", r3.status, r3.body);
}
"#,
        test_harness: r#"
#[cfg(test)]
mod __avaliador_aula35 {
    use super::*;

    fn criar_app() -> Router<EstadoApi> {
        let estado = EstadoApi {
            tarefas: Arc::new(Mutex::new(Vec::new())),
        };
        Router::with_state(estado)
            .route("GET", "/saude", handler_saude)
            .route("POST", "/tarefas", handler_criar_tarefa)
            .route("GET", "/tarefas", handler_listar_tarefas)
    }

    #[test]
    fn testa_fluxo_rest_completo() {
        let app = criar_app();

        assert_eq!(
            app.handle(Request::get("/saude")),
            Response::json(200, "{\"status\":\"ok\"}")
        );

        assert_eq!(
            app.handle(Request::post("/tarefas", "   ")),
            Response::json(400, "{\"erro\":\"corpo_vazio\"}")
        );

        assert_eq!(
            app.handle(Request::post("/tarefas", "Deploy Rust")),
            Response::json(201, "{\"criada\":true,\"total\":1}")
        );

        assert_eq!(
            app.handle(Request::get("/tarefas")),
            Response::json(200, "{\"total\":1,\"itens\":[\"Deploy Rust\"]}")
        );
    }

    #[test]
    fn testa_rota_404() {
        let app = criar_app();
        assert_eq!(
            app.handle(Request::get("/inexistente")),
            Response::json(404, "{\"erro\":\"nao_encontrado\"}")
        );
    }
}
"#,
        expected_stdout: &[
            "200 {\"status\":\"ok\"}",
            "201 {\"criada\":true,\"total\":1}",
            "200 {\"total\":1,\"itens\":[\"Estudar Axum\"]}",
        ],
        required_patterns: &[
            "State(",
            "Response::json(404",
            "Response::json(201",
            "Arc<Mutex<Vec<String>>>",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Em `Router::handle`, percorra `for rota in &self.rotas { if rota.metodo == req.metodo && rota.caminho == req.caminho { return (rota.handler)(State(self.estado.clone()), req); } }` e, fora do laço, retorne `Response::json(404, \"{\\\"erro\\\":\\\"nao_encontrado\\\"}\")`.",
            "Em `handler_criar_tarefa`, verifique `let texto = req.corpo.trim(); if texto.is_empty() { return Response::json(400, \"{\\\"erro\\\":\\\"corpo_vazio\\\"}\"); }`, depois tranque `let mut lista = estado.tarefas.lock().unwrap(); lista.push(texto.to_string());`.",
            r#"Em `handler_listar_tarefas`, tranque `let lista = estado.tarefas.lock().unwrap();` e retorne `Response::json(200, format!("{{\"total\":{},\"itens\":{:?}}}", lista.len(), *lista))`."#,
        ],
        solution_code: r#"use std::sync::{Arc, Mutex};

pub struct State<S>(pub S);

pub struct Request {
    pub metodo: String,
    pub caminho: String,
    pub corpo: String,
}

impl Request {
    pub fn get(caminho: &str) -> Self {
        Self {
            metodo: String::from("GET"),
            caminho: caminho.to_string(),
            corpo: String::new(),
        }
    }

    pub fn post(caminho: &str, corpo: &str) -> Self {
        Self {
            metodo: String::from("POST"),
            caminho: caminho.to_string(),
            corpo: corpo.to_string(),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Response {
    pub status: u16,
    pub body: String,
}

impl Response {
    pub fn json(status: u16, body: impl Into<String>) -> Self {
        Self {
            status,
            body: body.into(),
        }
    }
}

type HandlerFn<S> = Box<dyn Fn(State<S>, Request) -> Response>;

struct Rota<S> {
    metodo: String,
    caminho: String,
    handler: HandlerFn<S>,
}

pub struct Router<S: Clone> {
    estado: S,
    rotas: Vec<Rota<S>>,
}

impl<S: Clone> Router<S> {
    pub fn with_state(estado: S) -> Self {
        Self {
            estado,
            rotas: Vec::new(),
        }
    }

    pub fn route<F>(mut self, metodo: &str, caminho: &str, handler: F) -> Self
    where
        F: Fn(State<S>, Request) -> Response + 'static,
    {
        self.rotas.push(Rota {
            metodo: metodo.to_string(),
            caminho: caminho.to_string(),
            handler: Box::new(handler),
        });
        self
    }

    pub fn handle(&self, req: Request) -> Response {
        for rota in &self.rotas {
            if rota.metodo == req.metodo && rota.caminho == req.caminho {
                return (rota.handler)(State(self.estado.clone()), req);
            }
        }
        Response::json(404, "{\"erro\":\"nao_encontrado\"}")
    }
}

#[derive(Clone)]
pub struct EstadoApi {
    pub tarefas: Arc<Mutex<Vec<String>>>,
}

pub fn handler_saude(State(_estado): State<EstadoApi>, _req: Request) -> Response {
    Response::json(200, "{\"status\":\"ok\"}")
}

pub fn handler_criar_tarefa(State(estado): State<EstadoApi>, req: Request) -> Response {
    let texto = req.corpo.trim();
    if texto.is_empty() {
        return Response::json(400, "{\"erro\":\"corpo_vazio\"}");
    }
    let mut lista = estado.tarefas.lock().unwrap();
    lista.push(texto.to_string());
    Response::json(201, format!("{{\"criada\":true,\"total\":{}}}", lista.len()))
}

pub fn handler_listar_tarefas(State(estado): State<EstadoApi>, _req: Request) -> Response {
    let lista = estado.tarefas.lock().unwrap();
    Response::json(
        200,
        format!("{{\"total\":{},\"itens\":{:?}}}", lista.len(), *lista),
    )
}

fn main() {
    let estado = EstadoApi {
        tarefas: Arc::new(Mutex::new(Vec::new())),
    };

    let app = Router::with_state(estado)
        .route("GET", "/saude", handler_saude)
        .route("POST", "/tarefas", handler_criar_tarefa)
        .route("GET", "/tarefas", handler_listar_tarefas);

    let r1 = app.handle(Request::get("/saude"));
    let r2 = app.handle(Request::post("/tarefas", "Estudar Axum"));
    let r3 = app.handle(Request::get("/tarefas"));

    println!("{} {}", r1.status, r1.body);
    println!("{} {}", r2.status, r2.body);
    println!("{} {}", r3.status, r3.body);
}
"#,
        solution_explanation: "Desvendamos a ergonomia do Axum por dentro: o extractor por desestruturação `State(estado): State<EstadoApi>` injeta um clone leve do `Arc<Mutex<...>>` em cada requisição, mantendo handlers puros, testáveis em memória sem subir socket TCP e prontos para concorrência multi-thread.",
        related_project_id: Some("web-axum-tokio"),
    },
];
