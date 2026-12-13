use crate::models::{Lesson, QaItem, Quiz, SyntaxItem};

pub const LESSONS: &[Lesson] = &[
    // =========================================================================
    // AULA 36 — Interfaces Gráficas Desktop Parte 1: Immediate Mode com eframe & egui
    // =========================================================================
    Lesson {
        id: "36-gui-eframe-egui",
        number: 36,
        track_number: 10,
        track_title: "Trilha 10: Criação de Interface Gráfica (GUI) em Rust e Projeto Final",
        title: "Interfaces Gráficas Desktop Parte 1: Immediate Mode com eframe e egui",
        subtitle: "Immediate vs Retained Mode, ciclo update(), painéis, widgets interativos, estilização e app real",
        level: "Especialista",
        estimated_minutes: 55,
        theory_html: r#"
<h2>Por Que Fazer GUI em Rust Exige Repensar Arquiteturas Clássicas?</h2>
<p>Frameworks GUI tradicionais de C++/Java (Qt, GTK, Swing) usam o paradigma <strong>Retained Mode (Modo Retido)</strong>: você instancia objetos de botão e caixa de texto na memória, pendura ponteiros bidirecionais (pai &harr; filho) e registra callbacks que mutam o estado da aplicação de qualquer lugar. Em Rust, grafos cíclicos de referências mutáveis batem de frente com o <em>Borrow Checker</em>, exigindo dezenas de <code>Rc&lt;RefCell&lt;...&gt;&gt;</code>.</p>

<p>É por isso que o <strong><code>egui</code></strong> (junto com seu shell nativo/WebAssembly <strong><code>eframe</code></strong>) conquistou a comunidade Rust com o paradigma <strong>Immediate Mode GUI (Modo Imediato)</strong>:</p>

<table>
  <thead>
    <tr>
      <th>Aspecto</th>
      <th>Retained Mode (DOM, GTK, Qt)</th>
      <th>Immediate Mode (<code>egui</code> / <code>eframe</code>)</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong>Onde vive o estado?</strong></td>
      <td>Duplicado entre sua struct e os widgets da tela.</td>
      <td><strong>Fonte única da verdade</strong>: apenas na sua <code>struct MeuApp</code>!</td>
    </tr>
    <tr>
      <td><strong>Como um botão funciona?</strong></td>
      <td><code>btn.on_click(callback_complexo)</code></td>
      <td><code>if ui.button("Salvar").clicked() { self.salvar(); }</code></td>
    </tr>
    <tr>
      <td><strong>Harmonia com Rust</strong></td>
      <td>Exige handles, IDs ou <code>Rc&lt;RefCell&gt;</code>.</td>
      <td>100% natural com <code>&amp;mut self</code> a cada frame — zero callbacks!</td>
    </tr>
  </tbody>
</table>

<h2>Configurando um Projeto Desktop Real com <code>eframe</code></h2>
<pre><code>cargo new meu_app_gui
cd meu_app_gui
cargo add eframe</code></pre>

<pre><code># Cargo.toml
[package]
name = "meu_app_gui"
version = "0.1.0"
edition = "2021"

[dependencies]
eframe = "0.31"</code></pre>

<h2>O Ciclo <code>eframe::App::update</code> e os Widgets Principais</h2>
<p>No <code>eframe</code>, você cria uma struct comum com os dados da sua aplicação e implementa a trait <code>eframe::App</code>. A cada interação do usuário (ou repintura solicitada), o motor chama <code>update(&amp;mut self, ctx: &amp;egui::Context, _frame: &amp;mut eframe::Frame)</code>, onde você descreve a tela inteira de cima para baixo:</p>

<pre><code>use eframe::egui;

#[derive(Default)]
struct TarefasApp {
    novo_titulo: String,
    apenas_pendentes: bool,
    tarefas: Vec&lt;(String, bool)&gt;,
}

impl eframe::App for TarefasApp {
    fn update(&amp;mut self, ctx: &amp;egui::Context, _frame: &amp;mut eframe::Frame) {
        // Estilização global (Tema Escuro + escala nítida):
        ctx.set_visuals(egui::Visuals::dark());

        // Painel lateral esquerdo (`SidePanel`):
        egui::SidePanel::left("painel_filtros").show(ctx, |ui| {
            ui.heading("Filtros");
            ui.checkbox(&amp;mut self.apenas_pendentes, "Apenas pendentes");
            ui.separator();
            ui.label(format!("Total: {}", self.tarefas.len()));
        });

        // Painel principal (`CentralPanel`):
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading(egui::RichText::new("Minhas Tarefas").size(22.0).strong());

            // Layout em linha horizontal:
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&amp;mut self.novo_titulo);
                if ui.button("Adicionar").clicked() &amp;&amp; !self.novo_titulo.trim().is_empty() {
                    self.tarefas.push((self.novo_titulo.trim().to_string(), false));
                    self.novo_titulo.clear();
                }
            });

            ui.separator();

            for (titulo, concluida) in &amp;mut self.tarefas {
                if !self.apenas_pendentes || !*concluida {
                    ui.checkbox(concluida, titulo.as_str());
                }
            }
        });
    }
}

fn main() -&gt; eframe::Result {
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([720.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Gerenciador Rust + egui",
        opcoes,
        Box::new(|_cc| Ok(Box::new(TarefasApp::default()))),
    )
}</code></pre>

<blockquote>
  <strong>Performance Inteligente:</strong> Apesar de redesenhar a interface via GPU (OpenGL / wgpu) a 60 FPS durante animações, em aplicativos desktop o <code>eframe</code> é <em>reativo a eventos</em>: se o mouse estiver parado e não houver animações, o <code>update()</code> fica em repouso consumindo <strong>0% de CPU</strong>! Para animações ou cronômetros (como um Pomodoro!), basta chamar <code>ctx.request_repaint_after(Duration::from_secs(1))</code>.
</blockquote>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: "impl eframe::App for MeuApp { fn update(&mut self, ctx, frame) }",
                meaning: "Ponto central do ciclo Immediate Mode: recebe `&mut self` para ler/mutar o estado e construir a UI do frame.",
            },
            SyntaxItem {
                token: "egui::CentralPanel::default().show(ctx, |ui| { ... })",
                meaning: "Ocupa o espaço restante da janela principal e injeta um construtor `&mut egui::Ui` na closure.",
            },
            SyntaxItem {
                token: "ui.text_edit_singleline(&mut self.texto)",
                meaning: "Data-binding direto por referência mutável: a caixa de texto lê e edita a `String` da sua struct na hora!",
            },
            SyntaxItem {
                token: "if ui.button(\"Criar\").clicked() { ... }",
                meaning: "Todo widget em egui retorna um `egui::Response` imediato informando `.clicked()`, `.hovered()` ou `.changed()`.",
            },
        ],
        tips: &[
            "Como `update()` pode rodar até 60 vezes por segundo enquanto o usuário move o mouse, NUNCA faça consultas SQL lentas ou requisições HTTP bloqueantes dentro do `update()`! Dispare tarefas em uma thread/canal `mpsc` e apenas leia `rx.try_recv()` no `update()`.",
            "Para listas grandes com milhares de itens no `egui`, envolva o laço em `egui::ScrollArea::vertical().show_rows(...)`: ele virtualiza a rolagem desenhando apenas as linhas visíveis na janela!",
            "Quer ver essa janela gráfica nativa abrir de verdade na sua tela agora? Exporte o template completo `gui-eframe-tarefas` vinculado a esta aula e rode `cargo run`!",
        ],
        qa: &[
            QaItem {
                question: "Um app escrito com `eframe` e `egui` roda no Windows, Linux, macOS e também no Navegador Web?",
                answer: "Sim! O mesmo código `impl eframe::App` compila nativamente para Windows/Linux/macOS (usando `wgpu` ou `glow`) e também para WebAssembly (`wasm32-unknown-unknown` via `trunk`) rodando dentro de um `<canvas>` WebGL/WebGPU no navegador!",
            },
            QaItem {
                question: "Como personalizar cores, arredondamento de bordas e fontes no `egui`?",
                answer: "No construtor do app (`CreationContext`), você altera `let mut style = (*cc.egui_ctx.style()).clone();`, ajustando `style.visuals.widgets`, `corner_radius`, espaçamentos `style.spacing.item_spacing` e registrando arquivos `.ttf` em `egui::FontDefinitions`.",
            },
        ],
        quiz: Quiz {
            question: "Por que o paradigma Immediate Mode do `egui` se adapta de forma tão ergonômica às regras de Ownership e Borrowing do Rust?",
            options: &[
                "Porque ele usa blocos `unsafe` para compartilhar ponteiros globais entre todos os botões.",
                "Porque não há callbacks de longa duração segurando referências ao estado: a cada frame `update(&mut self)` empresta cada campo brevemente ao widget (`&mut self.campo`) e a referência termina na mesma linha!",
                "Porque o `egui` clona todo o estado da aplicação para um banco SQLite a cada clique.",
                "Porque em Immediate Mode os campos da struct precisam ser todos imutáveis.",
            ],
            correct_index: 1,
            explanation: "Em `ui.text_edit_singleline(&mut self.nome)` seguido de `if ui.button(\"Salvar\").clicked() { self.salvar(); }`, o empréstimo mutável de `self.nome` dura apenas a chamada da função do widget, deixando `self` totalmente livre na linha seguinte sem precisar de `Rc<RefCell<T>>`!",
        },
        exercise_prompt_html: r#"
<p>No editor interativo, fornecemos um motor <code>Ui</code> headless que espelha fielmente a API do <strong><code>egui</code></strong> (<code>ui.heading</code>, <code>ui.horizontal</code>, <code>ui.text_edit_singleline</code>, <code>ui.button(...).clicked()</code>, <code>ui.checkbox</code>), permitindo testar cliques e inspecionar a árvore de widgets instantaneamente offline!</p>
<ol>
  <li>Complete o método <code>PomodoroTarefasApp::update(&amp;mut self, ui: &amp;mut Ui)</code>:
    <ul>
      <li>Renderize o título principal com <code>ui.heading("Tarefas &amp; Pomodoro");</code>.</li>
      <li>Dentro de um bloco <code>ui.horizontal(|ui| { ... });</code>:
        <ul>
          <li>Renderize <code>ui.text_edit_singleline("nova_tarefa", &amp;mut self.entrada_titulo);</code>.</li>
          <li>Se <code>ui.button("Adicionar").clicked()</code> for verdadeiro e <code>!self.entrada_titulo.trim().is_empty()</code>, adicione uma nova <code>Tarefa { titulo: self.entrada_titulo.trim().to_string(), concluida: false }</code> em <code>self.tarefas</code> e limpe <code>self.entrada_titulo.clear()</code>.</li>
        </ul>
      </li>
      <li>Renderize um filtro <code>ui.checkbox("filtro_pendentes", &amp;mut self.ocultar_concluidas, "Ocultar concluidas");</code>.</li>
      <li>Dentro de outro <code>ui.horizontal(|ui| { ... });</code>, exiba <code>ui.label(&amp;format!("Pomodoro: {} min", self.minutos_pomodoro));</code>, um botão <code>"+5m"</code> que soma <code>5</code> aos minutos quando clicado, e um botão <code>"Reset 25m"</code> que redefine <code>self.minutos_pomodoro = 25</code> quando clicado.</li>
      <li>Percorra <code>self.tarefas</code> com índice (<code>enumerate</code>): para cada tarefa visível (se <code>!self.ocultar_concluidas || !tarefa.concluida</code>), renderize <code>ui.checkbox(&amp;format!("tarefa_{}", idx), &amp;mut tarefa.concluida, &amp;tarefa.titulo.clone());</code>.</li>
      <li>Ao final, exiba um rodapé <code>ui.label(&amp;format!("Pendentes: {}", pendentes));</code> contando quantas tarefas têm <code>!t.concluida</code>.</li>
    </ul>
  </li>
  <li>O <code>main()</code> simula 3 frames de interação do usuário (digitar e clicar em Adicionar, marcar uma tarefa + somar +5m no Pomodoro, e ativar o filtro) e imprime o snapshot visual!</li>
</ol>
"#,
        starter_code: r#"use std::collections::HashSet;

/// Resposta imediata de um widget, idêntica em conceito a `egui::Response`
pub struct Response {
    clicked: bool,
}

impl Response {
    pub fn clicked(&self) -> bool {
        self.clicked
    }
}

/// Simulador headless fiel da API Immediate Mode do `egui::Ui`
pub struct Ui {
    cliques_ativos: HashSet<String>,
    edicoes_texto: Vec<(String, String)>,
    toggles_checkbox: HashSet<String>,
    pub arvore_renderizada: Vec<String>,
}

impl Ui {
    pub fn novo_frame() -> Self {
        Self {
            cliques_ativos: HashSet::new(),
            edicoes_texto: Vec::new(),
            toggles_checkbox: HashSet::new(),
            arvore_renderizada: Vec::new(),
        }
    }

    pub fn simular_digitacao(&mut self, id: &str, novo_texto: &str) {
        self.edicoes_texto
            .push((id.to_string(), novo_texto.to_string()));
    }

    pub fn simular_clique_botao(&mut self, rotulo: &str) {
        self.cliques_ativos.insert(rotulo.to_string());
    }

    pub fn simular_toggle_checkbox(&mut self, id: &str) {
        self.toggles_checkbox.insert(id.to_string());
    }

    pub fn heading(&mut self, texto: &str) {
        self.arvore_renderizada.push(format!("Heading({})", texto));
    }

    pub fn label(&mut self, texto: &str) {
        self.arvore_renderizada.push(format!("Label({})", texto));
    }

    pub fn horizontal<F: FnOnce(&mut Ui)>(&mut self, conteudo: F) {
        self.arvore_renderizada.push(String::from("HorizontalStart"));
        conteudo(self);
        self.arvore_renderizada.push(String::from("HorizontalEnd"));
    }

    pub fn text_edit_singleline(&mut self, id: &str, buffer: &mut String) -> Response {
        for (alvo, texto) in &self.edicoes_texto {
            if alvo == id {
                *buffer = texto.clone();
            }
        }
        self.arvore_renderizada
            .push(format!("TextEdit({}={:?})", id, buffer));
        Response { clicked: false }
    }

    pub fn button(&mut self, rotulo: &str) -> Response {
        let foi_clicado = self.cliques_ativos.contains(rotulo);
        self.arvore_renderizada.push(format!("Button({})", rotulo));
        Response {
            clicked: foi_clicado,
        }
    }

    pub fn checkbox(&mut self, id: &str, marcado: &mut bool, rotulo: &str) -> Response {
        let clicado = self.toggles_checkbox.contains(id);
        if clicado {
            *marcado = !*marcado;
        }
        self.arvore_renderizada
            .push(format!("Checkbox({}[{}]={})", id, marcado, rotulo));
        Response { clicked: clicado }
    }
}

pub struct Tarefa {
    pub titulo: String,
    pub concluida: bool,
}

pub struct PomodoroTarefasApp {
    pub entrada_titulo: String,
    pub ocultar_concluidas: bool,
    pub minutos_pomodoro: u32,
    pub tarefas: Vec<Tarefa>,
}

impl PomodoroTarefasApp {
    pub fn novo() -> Self {
        Self {
            entrada_titulo: String::new(),
            ocultar_concluidas: false,
            minutos_pomodoro: 25,
            tarefas: vec![Tarefa {
                titulo: String::from("Configurar eframe"),
                concluida: false,
            }],
        }
    }

    pub fn update(&mut self, ui: &mut Ui) {
        // Construa toda a interface Immediate Mode seguindo os passos do enunciado!
        todo!()
    }
}

fn main() {
    let mut app = PomodoroTarefasApp::novo();

    // Frame 1: usuário digita "Criar UI egui" e clica em "Adicionar"
    let mut f1 = Ui::novo_frame();
    f1.simular_digitacao("nova_tarefa", "  Criar UI egui  ");
    f1.simular_clique_botao("Adicionar");
    app.update(&mut f1);

    // Frame 2: usuário conclui tarefa_0, clica em "+5m" e ativa "filtro_pendentes"
    let mut f2 = Ui::novo_frame();
    f2.simular_toggle_checkbox("tarefa_0");
    f2.simular_clique_botao("+5m");
    f2.simular_toggle_checkbox("filtro_pendentes");
    app.update(&mut f2);

    // Frame 3: renderização limpa para inspecionar o estado final visível
    let mut f3 = Ui::novo_frame();
    app.update(&mut f3);

    for nodo in &f3.arvore_renderizada {
        println!("{}", nodo);
    }
}
"#,
        test_harness: r#"
#[cfg(test)]
mod __avaliador_aula36 {
    use super::*;

    #[test]
    fn testa_ciclo_immediate_mode_completo() {
        let mut app = PomodoroTarefasApp::novo();

        // Clique em Adicionar com campo vazio não deve criar tarefa em branco:
        let mut f0 = Ui::novo_frame();
        f0.simular_digitacao("nova_tarefa", "   ");
        f0.simular_clique_botao("Adicionar");
        app.update(&mut f0);
        assert_eq!(app.tarefas.len(), 1);

        // Adiciona segunda tarefa e ajusta Pomodoro:
        let mut f1 = Ui::novo_frame();
        f1.simular_digitacao("nova_tarefa", "Publicar App");
        f1.simular_clique_botao("Adicionar");
        f1.simular_clique_botao("+5m");
        app.update(&mut f1);

        assert_eq!(app.tarefas.len(), 2);
        assert_eq!(app.entrada_titulo, "");
        assert_eq!(app.minutos_pomodoro, 30);

        // Testa Reset 25m e conclusão:
        let mut f2 = Ui::novo_frame();
        f2.simular_clique_botao("Reset 25m");
        f2.simular_toggle_checkbox("tarefa_0");
        f2.simular_toggle_checkbox("filtro_pendentes");
        app.update(&mut f2);

        assert_eq!(app.minutos_pomodoro, 25);
        assert!(app.tarefas[0].concluida);
        assert!(app.ocultar_concluidas);

        // No próximo frame, apenas tarefa_1 deve aparecer:
        let mut f3 = Ui::novo_frame();
        app.update(&mut f3);
        assert!(!f3.arvore_renderizada.iter().any(|n| n.contains("tarefa_0")));
        assert!(f3.arvore_renderizada.iter().any(|n| n.contains("tarefa_1")));
        assert!(f3.arvore_renderizada.contains(&String::from("Label(Pendentes: 1)")));
    }
}
"#,
        expected_stdout: &[
            "Heading(Tarefas & Pomodoro)",
            "Label(Pomodoro: 30 min)",
            "Checkbox(tarefa_1[false]=Criar UI egui)",
            "Label(Pendentes: 1)",
        ],
        required_patterns: &[
            "ui.heading(",
            "ui.horizontal(",
            "ui.text_edit_singleline(",
            ".clicked()",
            "ui.checkbox(",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "No primeiro `ui.horizontal(|ui| { ui.text_edit_singleline(\"nova_tarefa\", &mut self.entrada_titulo); if ui.button(\"Adicionar\").clicked() && !self.entrada_titulo.trim().is_empty() { ... } });`, lembre-se de chamar `self.entrada_titulo.clear()` após o `push`!",
            "No bloco do Pomodoro: `ui.horizontal(|ui| { ui.label(&format!(\"Pomodoro: {} min\", self.minutos_pomodoro)); if ui.button(\"+5m\").clicked() { self.minutos_pomodoro += 5; } if ui.button(\"Reset 25m\").clicked() { self.minutos_pomodoro = 25; } });`.",
            "Para listar as tarefas: `for (idx, tarefa) in self.tarefas.iter_mut().enumerate() { if !self.ocultar_concluidas || !tarefa.concluida { let titulo = tarefa.titulo.clone(); ui.checkbox(&format!(\"tarefa_{}\", idx), &mut tarefa.concluida, &titulo); } }` e finalize com `let pendentes = self.tarefas.iter().filter(|t| !t.concluida).count(); ui.label(&format!(\"Pendentes: {}\", pendentes));`.",
        ],
        solution_code: r#"use std::collections::HashSet;

pub struct Response {
    clicked: bool,
}

impl Response {
    pub fn clicked(&self) -> bool {
        self.clicked
    }
}

pub struct Ui {
    cliques_ativos: HashSet<String>,
    edicoes_texto: Vec<(String, String)>,
    toggles_checkbox: HashSet<String>,
    pub arvore_renderizada: Vec<String>,
}

impl Ui {
    pub fn novo_frame() -> Self {
        Self {
            cliques_ativos: HashSet::new(),
            edicoes_texto: Vec::new(),
            toggles_checkbox: HashSet::new(),
            arvore_renderizada: Vec::new(),
        }
    }

    pub fn simular_digitacao(&mut self, id: &str, novo_texto: &str) {
        self.edicoes_texto
            .push((id.to_string(), novo_texto.to_string()));
    }

    pub fn simular_clique_botao(&mut self, rotulo: &str) {
        self.cliques_ativos.insert(rotulo.to_string());
    }

    pub fn simular_toggle_checkbox(&mut self, id: &str) {
        self.toggles_checkbox.insert(id.to_string());
    }

    pub fn heading(&mut self, texto: &str) {
        self.arvore_renderizada.push(format!("Heading({})", texto));
    }

    pub fn label(&mut self, texto: &str) {
        self.arvore_renderizada.push(format!("Label({})", texto));
    }

    pub fn horizontal<F: FnOnce(&mut Ui)>(&mut self, conteudo: F) {
        self.arvore_renderizada.push(String::from("HorizontalStart"));
        conteudo(self);
        self.arvore_renderizada.push(String::from("HorizontalEnd"));
    }

    pub fn text_edit_singleline(&mut self, id: &str, buffer: &mut String) -> Response {
        for (alvo, texto) in &self.edicoes_texto {
            if alvo == id {
                *buffer = texto.clone();
            }
        }
        self.arvore_renderizada
            .push(format!("TextEdit({}={:?})", id, buffer));
        Response { clicked: false }
    }

    pub fn button(&mut self, rotulo: &str) -> Response {
        let foi_clicado = self.cliques_ativos.contains(rotulo);
        self.arvore_renderizada.push(format!("Button({})", rotulo));
        Response {
            clicked: foi_clicado,
        }
    }

    pub fn checkbox(&mut self, id: &str, marcado: &mut bool, rotulo: &str) -> Response {
        let clicado = self.toggles_checkbox.contains(id);
        if clicado {
            *marcado = !*marcado;
        }
        self.arvore_renderizada
            .push(format!("Checkbox({}[{}]={})", id, marcado, rotulo));
        Response { clicked: clicado }
    }
}

pub struct Tarefa {
    pub titulo: String,
    pub concluida: bool,
}

pub struct PomodoroTarefasApp {
    pub entrada_titulo: String,
    pub ocultar_concluidas: bool,
    pub minutos_pomodoro: u32,
    pub tarefas: Vec<Tarefa>,
}

impl PomodoroTarefasApp {
    pub fn novo() -> Self {
        Self {
            entrada_titulo: String::new(),
            ocultar_concluidas: false,
            minutos_pomodoro: 25,
            tarefas: vec![Tarefa {
                titulo: String::from("Configurar eframe"),
                concluida: false,
            }],
        }
    }

    pub fn update(&mut self, ui: &mut Ui) {
        ui.heading("Tarefas & Pomodoro");

        ui.horizontal(|ui| {
            ui.text_edit_singleline("nova_tarefa", &mut self.entrada_titulo);
            if ui.button("Adicionar").clicked() && !self.entrada_titulo.trim().is_empty() {
                self.tarefas.push(Tarefa {
                    titulo: self.entrada_titulo.trim().to_string(),
                    concluida: false,
                });
                self.entrada_titulo.clear();
            }
        });

        ui.checkbox(
            "filtro_pendentes",
            &mut self.ocultar_concluidas,
            "Ocultar concluidas",
        );

        ui.horizontal(|ui| {
            ui.label(&format!("Pomodoro: {} min", self.minutos_pomodoro));
            if ui.button("+5m").clicked() {
                self.minutos_pomodoro += 5;
            }
            if ui.button("Reset 25m").clicked() {
                self.minutos_pomodoro = 25;
            }
        });

        for (idx, tarefa) in self.tarefas.iter_mut().enumerate() {
            if !self.ocultar_concluidas || !tarefa.concluida {
                let titulo = tarefa.titulo.clone();
                ui.checkbox(
                    &format!("tarefa_{}", idx),
                    &mut tarefa.concluida,
                    &titulo,
                );
            }
        }

        let pendentes = self.tarefas.iter().filter(|t| !t.concluida).count();
        ui.label(&format!("Pendentes: {}", pendentes));
    }
}

fn main() {
    let mut app = PomodoroTarefasApp::novo();

    let mut f1 = Ui::novo_frame();
    f1.simular_digitacao("nova_tarefa", "  Criar UI egui  ");
    f1.simular_clique_botao("Adicionar");
    app.update(&mut f1);

    let mut f2 = Ui::novo_frame();
    f2.simular_toggle_checkbox("tarefa_0");
    f2.simular_clique_botao("+5m");
    f2.simular_toggle_checkbox("filtro_pendentes");
    app.update(&mut f2);

    let mut f3 = Ui::novo_frame();
    app.update(&mut f3);

    for nodo in &f3.arvore_renderizada {
        println!("{}", nodo);
    }
}
"#,
        solution_explanation: "Veja como o código dentro de `update()` é idêntico ao que você escreve em um app `eframe`/`egui` real: sem callbacks separados, sem IDs globais sincronizados manualmente e com mutação direta controlada pelo Borrow Checker! Exporte o template `gui-eframe-tarefas` para abrir a janela nativa real com GPU!",
        related_project_id: Some("gui-eframe-tarefas"),
    },

    // =========================================================================
    // AULA 37 — Interfaces Gráficas Desktop Parte 2: Iced (Arquitetura Elm) e Tauri
    // =========================================================================
    Lesson {
        id: "37-gui-iced-tauri",
        number: 37,
        track_number: 10,
        track_title: "Trilha 10: Criação de Interface Gráfica (GUI) em Rust e Projeto Final",
        title: "Interfaces Gráficas Desktop Parte 2: Iced (Arquitetura Elm) e Tauri",
        subtitle: "Fluxo unidirecional State + Message + update + view no Iced, apps híbridos Tauri e guia de escolha",
        level: "Especialista",
        estimated_minutes: 55,
        theory_html: r#"
<h2>Arquitetura Reativa Elm em Rust Nativo com <code>iced</code></h2>
<p>Enquanto o <code>egui</code> une desenho e lógica no mesmo método <code>update(&amp;mut self, ui)</code>, aplicativos grandes (como o novo ambiente desktop Linux <strong>System76 COSMIC</strong>, escrito inteiramente em Rust!) muitas vezes preferem <strong>separar estritamente a lógica de negócio da camada visual</strong>. É exatamente isso que a crate <strong><code>iced</code></strong> faz adotando a famosa <strong>Arquitetura Elm</strong> em 4 peças puras:</p>

<ol>
  <li><strong>State (Estado)</strong>: a <code>struct</code> com todos os dados do seu aplicativo.</li>
  <li><strong>Message (Mensagens)</strong>: um <code>enum</code> tipado listando cada evento ou intenção possível do usuário (ex: <code>DescricaoAlterada(String)</code>, <code>AdicionarReceita</code>, <code>RemoverItem(usize)</code>).</li>
  <li><strong>Update (Transição de Estado)</strong>: <code>fn update(&amp;mut self, message: Message)</code> — recebe <code>&amp;mut self</code> e uma <code>Message</code>, alterando o estado sem saber nada de pixels ou widgets!</li>
  <li><strong>View (Projeção Visual Imutável)</strong>: <code>fn view(&amp;self) -&gt; Element&lt;'_, Message&gt;</code> — recebe <strong><code>&amp;self</code> imutável</strong>! É impossível mutar o estado por acidente durante a renderização; widgets apenas emitem variantes de <code>Message</code>!</li>
</ol>

<pre><code># Cargo.toml para um projeto Iced 0.13+
[dependencies]
iced = "0.13"</code></pre>

<pre><code>use iced::widget::{button, column, row, text, text_input};
use iced::Element;

#[derive(Default)]
struct CarteiraIced {
    saldo_centavos: i64,
    campo_valor: String,
}

#[derive(Debug, Clone)]
enum Message {
    ValorDigitado(String),
    Depositar,
    Sacar,
}

impl CarteiraIced {
    fn update(&amp;mut self, msg: Message) {
        match msg {
            Message::ValorDigitado(v) =&gt; self.campo_valor = v,
            Message::Depositar =&gt; {
                if let Ok(v) = self.campo_valor.parse::&lt;i64&gt;() {
                    if v &gt; 0 { self.saldo_centavos += v; self.campo_valor.clear(); }
                }
            }
            Message::Sacar =&gt; {
                if let Ok(v) = self.campo_valor.parse::&lt;i64&gt;() {
                    if v &gt; 0 &amp;&amp; self.saldo_centavos &gt;= v {
                        self.saldo_centavos -= v;
                        self.campo_valor.clear();
                    }
                }
            }
        }
    }

    fn view(&amp;self) -&gt; Element&lt;'_, Message&gt; {
        column![
            text(format!("Saldo: R$ {:.2}", self.saldo_centavos as f64 / 100.0)).size(24),
            text_input("Valor em centavos...", &amp;self.campo_valor)
                .on_input(Message::ValorDigitado),
            row![
                button("Depositar").on_press(Message::Depositar),
                button("Sacar").on_press(Message::Sacar),
            ].spacing(10),
        ]
        .padding(20)
        .spacing(12)
        .into()
    }
}

fn main() -&gt; iced::Result {
    iced::run("Finanças Iced", CarteiraIced::update, CarteiraIced::view)
}</code></pre>

<h2>Apps Desktop Híbridos Ultraleves com <code>Tauri</code></h2>
<p>E se sua equipe já domina React, Vue, Svelte ou HTML/CSS puro, mas odeia o Electron por gerar instaladores de 180 MB que consomem 600 MB de RAM? O <strong>Tauri 2.0</strong> usa a WebView nativa do próprio Sistema Operacional (WebView2 no Windows, WebKitGTK no Linux, WKWebView no macOS/iOS) conectada por IPC tipado a um <strong>backend 100% Rust</strong> — gerando instaladores de <strong>~4 a 8 MB</strong>!</p>

<pre><code>// src-tauri/src/lib.rs — Comandos Rust chamados pelo Frontend via `invoke("calcular_ir", ...)`
#[tauri::command]
fn calcular_ir(renda_centavos: u64) -&gt; Result&lt;u64, String&gt; {
    Ok(renda_centavos * 15 / 100)
}</code></pre>

<h2>Guia Definitivo: Qual Framework GUI Escolher em Rust?</h2>
<table>
  <thead>
    <tr>
      <th>Framework</th>
      <th>Paradigma</th>
      <th>Pontos Fortes &amp; Quando Escolher</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong><code>egui</code> / <code>eframe</code></strong></td>
      <td>Immediate Mode (100% Rust GPU)</td>
      <td>Prototipação ultrarrápida, ferramentas técnicas, inspetores, gráficos em tempo real, overlays de jogos/motores e WebAssembly imediato.</td>
    </tr>
    <tr>
      <td><strong><code>iced</code></strong></td>
      <td>Arquitetura Reativa Elm (100% Rust GPU)</td>
      <td>Apps desktop nativos de médio/grande porte com estado complexo, fluxo unidirecional fácil de testar unitariamente e layouts responsivos limpos.</td>
    </tr>
    <tr>
      <td><strong><code>Slint</code></strong></td>
      <td>DSL Declarativa Compilada + Rust</td>
      <td>Sistemas embarcados (microcontroladores/Linux industrial) e desktops onde designers editam arquivos declarativos <code>.slint</code> separados do Rust.</td>
    </tr>
    <tr>
      <td><strong><code>Tauri</code></strong></td>
      <td>Backend Rust + Frontend Web (HTML/CSS/TS)</td>
      <td>Produtos comerciais ricos em CSS/ecossistema web (design systems web, editores rich-text) com binários minúsculos e performance/segurança de Rust no core!</td>
    </tr>
  </tbody>
</table>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: "#[derive(Debug, Clone)] enum Message",
                meaning: "Contrato explícito de todas as ações possíveis na UI da Arquitetura Elm: torna cada transição rastreável e testável!",
            },
            SyntaxItem {
                token: "fn update(&mut self, msg: Message)",
                meaning: "Único lugar autorizado a modificar o estado da aplicação; 100% testável sem precisar abrir janela gráfica!",
            },
            SyntaxItem {
                token: "fn view(&self) -> Element<'_, Message>",
                meaning: "Função pura sobre `&self` imutável que projeta o estado atual em uma árvore declarativa de elementos visuais.",
            },
            SyntaxItem {
                token: "#[tauri::command]",
                meaning: "Macro do Tauri que expõe uma função Rust (síncrona ou async) com serialização Serde automática para o frontend Web.",
            },
        ],
        tips: &[
            "Uma das maiores vantagens do `iced` é a testabilidade: como `update(&mut self, msg)` recebe apenas um `enum Message` puro sem depender de contexto OpenGL ou mouse físico, você pode testar 100% dos fluxos de usuário do seu app em microssegundos com `cargo test`!",
            "No `iced`, operações assíncronas (como salvar arquivo ou chamar HTTP com `reqwest`) não travam o `update`: o `update` retorna uma `iced::Task<Message>` que roda no background e injeta uma nova `Message::DadosCarregados(Ok(...))` quando terminar!",
            "Exporte o template completo `gui-iced-financas` desta aula para compilar e abrir o aplicativo gráfico real em `iced`!",
        ],
        qa: &[
            QaItem {
                question: "Por que `view(&self)` receber `&self` imutável no `iced` é considerado uma vantagem arquitetural?",
                answer: "Porque elimina uma classe inteira de bugs sutis de interface (onde desenhar um componente altera um contador ou estado que já foi lido pela metade superior da tela no mesmo frame). No `iced`, `view` é sempre um retrato fiel e determinístico do estado atual.",
            },
            QaItem {
                question: "O Tauri 2.0 funciona apenas para Desktop ou também para Mobile?",
                answer: "O Tauri 2.0 suporta Windows, Linux, macOS, Android e iOS a partir da mesma base de código Rust + WebView nativa!",
            },
        ],
        quiz: Quiz {
            question: "Na Arquitetura Elm utilizada pelo framework `iced`, como um botão altera um dado dentro da struct de estado do aplicativo quando o usuário clica nele?",
            options: &[
                "O botão recebe um ponteiro `*mut Estado` dentro de `view(&self)` e escreve diretamente na memória.",
                "Em `view(&self)`, o botão é configurado com `.on_press(Message::MinhaAcao)`; quando clicado, o runtime entrega essa variante `Message` para `update(&mut self, msg)`, que executa a mutação de estado.",
                "O `view(&mut self)` verifica `.clicked()` exatamente como no Immediate Mode do `egui`.",
                "Através de reflexão em strings JSON passadas por IPC para uma WebView.",
            ],
            correct_index: 1,
            explanation: "Esse é o fluxo unidirecional da Arquitetura Elm: `Estado --(view)--> Árvore Visual --(evento do usuário)--> Message --(update)--> Novo Estado`!",
        },
        exercise_prompt_html: r#"
<p>Construa um <strong>Controle Financeiro Pessoal</strong> completo seguindo rigorosamente a <strong>Arquitetura Elm do <code>iced</code></strong> (<code>FinApp</code> + <code>enum Message</code> + <code>update(&amp;mut self, msg)</code> + <code>view(&amp;self) -&gt; Element&lt;Message&gt;</code>)!</p>
<ol>
  <li>Implemente <code>FinApp::update(&amp;mut self, msg: Message)</code> tratando todas as variantes de <code>Message</code>:
    <ul>
      <li><code>Message::DescricaoAlterada(texto)</code>: atualiza <code>self.input_descricao = texto</code> e limpa <code>self.erro_atual = None</code>.</li>
      <li><code>Message::ValorAlterado(texto)</code>: atualiza <code>self.input_valor = texto</code> e limpa <code>self.erro_atual = None</code>.</li>
      <li><code>Message::RegistrarReceita</code>:
        <ul>
          <li>Valide que <code>!self.input_descricao.trim().is_empty()</code> (senão defina <code>self.erro_atual = Some("Descricao vazia".into())</code>) e que <code>self.input_valor.trim().parse::&lt;i64&gt;()</code> retorne um valor <code>v &gt; 0</code> (senão defina <code>self.erro_atual = Some("Valor invalido".into())</code>).</li>
          <li>Se válido, some <code>v</code> em <code>self.saldo_centavos</code>, empurre <code>format!("+{} ({})", v, self.input_descricao.trim())</code> em <code>self.lancamentos</code>, limpe os dois inputs e garanta <code>self.erro_atual = None</code>.</li>
        </ul>
      </li>
      <li><code>Message::RegistrarDespesa</code>:
        <ul>
          <li>Mesmas validações de descrição e valor <code>v &gt; 0</code> acima; além disso, se <code>v &gt; self.saldo_centavos</code>, não altere o saldo e defina <code>self.erro_atual = Some("Saldo insuficiente".into())</code>!</li>
          <li>Se houver saldo suficiente, subtraia <code>v</code> de <code>self.saldo_centavos</code>, empurre <code>format!("-{} ({})", v, self.input_descricao.trim())</code> em <code>self.lancamentos</code>, limpe os inputs e zere <code>self.erro_atual = None</code>.</li>
        </ul>
      </li>
      <li><code>Message::LimparHistorico</code>: esvazia <code>self.lancamentos.clear()</code> e limpa <code>self.erro_atual = None</code> (mantendo o saldo atual).</li>
    </ul>
  </li>
  <li>Implemente <code>FinApp::view(&amp;self) -&gt; Element&lt;Message&gt;</code> usando os construtores declarativos estilo <code>iced::widget</code> fornecidos (<code>column</code>, <code>row</code>, <code>text</code>, <code>text_input</code>, <code>button</code>):
    <ul>
      <li>Retorne uma <code>column(vec![ ... ])</code> contendo na ordem:
        <ol>
          <li><code>text(format!("Saldo: {} centavos", self.saldo_centavos))</code></li>
          <li><code>text_input("Descricao...", &amp;self.input_descricao)</code></li>
          <li><code>text_input("Valor...", &amp;self.input_valor)</code></li>
          <li><code>row(vec![ button("Receita", Message::RegistrarReceita), button("Despesa", Message::RegistrarDespesa), button("Limpar", Message::LimparHistorico) ])</code></li>
          <li>Se <code>let Some(erro) = &amp;self.erro_atual</code>, adicione <code>text(format!("Erro: {}", erro))</code>.</li>
          <li><code>text(format!("Historico: {}", self.lancamentos.join(", ")))</code></li>
        </ol>
      </li>
    </ul>
  </li>
  <li>O <code>main()</code> despacha uma sequência real de mensagens <code>Message</code> e imprime a árvore declarativa gerada por <code>app.view().renderizar_debug()</code>!</li>
</ol>
"#,
        starter_code: r#"/// Mini-camada declarativa espelhando `iced::Element` e `iced::widget`
#[derive(Debug, PartialEq)]
pub enum Element<M> {
    Text(String),
    TextInput { placeholder: String, value: String },
    Button { label: String, on_press: M },
    Row(Vec<Element<M>>),
    Column(Vec<Element<M>>),
}

impl<M> Element<M> {
    pub fn renderizar_debug(&self) -> String {
        match self {
            Element::Text(t) => format!("Text({:?})", t),
            Element::TextInput { value, .. } => format!("Input({:?})", value),
            Element::Button { label, .. } => format!("Btn({:?})", label),
            Element::Row(filhos) => {
                let s: Vec<String> = filhos.iter().map(|f| f.renderizar_debug()).collect();
                format!("Row[{}]", s.join(", "))
            }
            Element::Column(filhos) => {
                let s: Vec<String> = filhos.iter().map(|f| f.renderizar_debug()).collect();
                format!("Column[\n  {}\n]", s.join(",\n  "))
            }
        }
    }
}

pub fn text<M>(conteudo: impl Into<String>) -> Element<M> {
    Element::Text(conteudo.into())
}

pub fn text_input<M>(placeholder: &str, value: &str) -> Element<M> {
    Element::TextInput {
        placeholder: placeholder.to_string(),
        value: value.to_string(),
    }
}

pub fn button<M>(label: &str, on_press: M) -> Element<M> {
    Element::Button {
        label: label.to_string(),
        on_press,
    }
}

pub fn row<M>(filhos: Vec<Element<M>>) -> Element<M> {
    Element::Row(filhos)
}

pub fn column<M>(filhos: Vec<Element<M>>) -> Element<M> {
    Element::Column(filhos)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    DescricaoAlterada(String),
    ValorAlterado(String),
    RegistrarReceita,
    RegistrarDespesa,
    LimparHistorico,
}

#[derive(Default)]
pub struct FinApp {
    pub saldo_centavos: i64,
    pub input_descricao: String,
    pub input_valor: String,
    pub lancamentos: Vec<String>,
    pub erro_atual: Option<String>,
}

impl FinApp {
    pub fn novo() -> Self {
        Self::default()
    }

    pub fn update(&mut self, msg: Message) {
        // Implemente a máquina de transição de estado pura da Arquitetura Elm!
        todo!()
    }

    pub fn view(&self) -> Element<Message> {
        // Construa a árvore visual imutável a partir de `&self`!
        todo!()
    }
}

fn main() {
    let mut app = FinApp::novo();

    let fluxo = vec![
        Message::DescricaoAlterada(String::from("Freela Rust")),
        Message::ValorAlterado(String::from("50000")),
        Message::RegistrarReceita,
        Message::DescricaoAlterada(String::from("Cafe")),
        Message::ValorAlterado(String::from("1200")),
        Message::RegistrarDespesa,
    ];

    for msg in fluxo {
        app.update(msg);
    }

    println!("{}", app.view().renderizar_debug());
}
"#,
        test_harness: r#"
#[cfg(test)]
mod __avaliador_aula37 {
    use super::*;

    #[test]
    fn testa_arquitetura_elm_transicoes_e_erros() {
        let mut app = FinApp::novo();

        // Tentar receita sem descrição:
        app.update(Message::DescricaoAlterada(String::from("   ")));
        app.update(Message::ValorAlterado(String::from("1000")));
        app.update(Message::RegistrarReceita);
        assert_eq!(app.erro_atual.as_deref(), Some("Descricao vazia"));
        assert_eq!(app.saldo_centavos, 0);

        // Receita válida:
        app.update(Message::DescricaoAlterada(String::from("Salario")));
        app.update(Message::ValorAlterado(String::from("10000")));
        app.update(Message::RegistrarReceita);
        assert_eq!(app.erro_atual, None);
        assert_eq!(app.saldo_centavos, 10000);
        assert!(app.input_descricao.is_empty());
        assert!(app.input_valor.is_empty());

        // Despesa maior que saldo:
        app.update(Message::DescricaoAlterada(String::from("Notebook")));
        app.update(Message::ValorAlterado(String::from("25000")));
        app.update(Message::RegistrarDespesa);
        assert_eq!(app.erro_atual.as_deref(), Some("Saldo insuficiente"));
        assert_eq!(app.saldo_centavos, 10000);

        // View reflete o erro atual sem mutar nada:
        let arvore = app.view().renderizar_debug();
        assert!(arvore.contains("Saldo: 10000 centavos"));
        assert!(arvore.contains("Erro: Saldo insuficiente"));

        // Limpar histórico preserva saldo e limpa erro:
        app.update(Message::LimparHistorico);
        assert!(app.lancamentos.is_empty());
        assert_eq!(app.saldo_centavos, 10000);
        assert_eq!(app.erro_atual, None);
    }
}
"#,
        expected_stdout: &[
            "Text(\"Saldo: 48800 centavos\")",
            "Row[Btn(\"Receita\"), Btn(\"Despesa\"), Btn(\"Limpar\")]",
            "Text(\"Historico: +50000 (Freela Rust), -1200 (Cafe)\")",
        ],
        required_patterns: &[
            "match msg",
            "Message::RegistrarReceita",
            "Message::RegistrarDespesa",
            "fn view(&self) -> Element<Message>",
            "column(",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Crie um método auxiliar privado `fn validar_entrada(&self) -> Result<(String, i64), String>` que valida `self.input_descricao.trim()` não vazio (`\"Descricao vazia\"`) e `self.input_valor.trim().parse::<i64>()` positivo (`\"Valor invalido\"`) — assim `RegistrarReceita` e `RegistrarDespesa` ficam super enxutos!",
            "Em `RegistrarDespesa`, após obter `(desc, valor)` válidos, cheque `if valor > self.saldo_centavos { self.erro_atual = Some(String::from(\"Saldo insuficiente\")); return; }`.",
            "Em `view(&self)`, monte `let mut itens = vec![ text(...), text_input(...), text_input(...), row(vec![...]) ]; if let Some(e) = &self.erro_atual { itens.push(text(format!(\"Erro: {}\", e))); } itens.push(text(format!(\"Historico: {}\", self.lancamentos.join(\", \")))); column(itens)`.",
        ],
        solution_code: r#"#[derive(Debug, PartialEq)]
pub enum Element<M> {
    Text(String),
    TextInput { placeholder: String, value: String },
    Button { label: String, on_press: M },
    Row(Vec<Element<M>>),
    Column(Vec<Element<M>>),
}

impl<M> Element<M> {
    pub fn renderizar_debug(&self) -> String {
        match self {
            Element::Text(t) => format!("Text({:?})", t),
            Element::TextInput { value, .. } => format!("Input({:?})", value),
            Element::Button { label, .. } => format!("Btn({:?})", label),
            Element::Row(filhos) => {
                let s: Vec<String> = filhos.iter().map(|f| f.renderizar_debug()).collect();
                format!("Row[{}]", s.join(", "))
            }
            Element::Column(filhos) => {
                let s: Vec<String> = filhos.iter().map(|f| f.renderizar_debug()).collect();
                format!("Column[\n  {}\n]", s.join(",\n  "))
            }
        }
    }
}

pub fn text<M>(conteudo: impl Into<String>) -> Element<M> {
    Element::Text(conteudo.into())
}

pub fn text_input<M>(placeholder: &str, value: &str) -> Element<M> {
    Element::TextInput {
        placeholder: placeholder.to_string(),
        value: value.to_string(),
    }
}

pub fn button<M>(label: &str, on_press: M) -> Element<M> {
    Element::Button {
        label: label.to_string(),
        on_press,
    }
}

pub fn row<M>(filhos: Vec<Element<M>>) -> Element<M> {
    Element::Row(filhos)
}

pub fn column<M>(filhos: Vec<Element<M>>) -> Element<M> {
    Element::Column(filhos)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    DescricaoAlterada(String),
    ValorAlterado(String),
    RegistrarReceita,
    RegistrarDespesa,
    LimparHistorico,
}

#[derive(Default)]
pub struct FinApp {
    pub saldo_centavos: i64,
    pub input_descricao: String,
    pub input_valor: String,
    pub lancamentos: Vec<String>,
    pub erro_atual: Option<String>,
}

impl FinApp {
    pub fn novo() -> Self {
        Self::default()
    }

    fn validar_entrada(&self) -> Result<(String, i64), String> {
        let desc = self.input_descricao.trim();
        if desc.is_empty() {
            return Err(String::from("Descricao vazia"));
        }
        let valor = self
            .input_valor
            .trim()
            .parse::<i64>()
            .map_err(|_| String::from("Valor invalido"))?;
        if valor <= 0 {
            return Err(String::from("Valor invalido"));
        }
        Ok((desc.to_string(), valor))
    }

    pub fn update(&mut self, msg: Message) {
        match msg {
            Message::DescricaoAlterada(texto) => {
                self.input_descricao = texto;
                self.erro_atual = None;
            }
            Message::ValorAlterado(texto) => {
                self.input_valor = texto;
                self.erro_atual = None;
            }
            Message::RegistrarReceita => match self.validar_entrada() {
                Ok((desc, valor)) => {
                    self.saldo_centavos += valor;
                    self.lancamentos.push(format!("+{} ({})", valor, desc));
                    self.input_descricao.clear();
                    self.input_valor.clear();
                    self.erro_atual = None;
                }
                Err(e) => self.erro_atual = Some(e),
            },
            Message::RegistrarDespesa => match self.validar_entrada() {
                Ok((desc, valor)) => {
                    if valor > self.saldo_centavos {
                        self.erro_atual = Some(String::from("Saldo insuficiente"));
                    } else {
                        self.saldo_centavos -= valor;
                        self.lancamentos.push(format!("-{} ({})", valor, desc));
                        self.input_descricao.clear();
                        self.input_valor.clear();
                        self.erro_atual = None;
                    }
                }
                Err(e) => self.erro_atual = Some(e),
            },
            Message::LimparHistorico => {
                self.lancamentos.clear();
                self.erro_atual = None;
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        let mut filhos = vec![
            text(format!("Saldo: {} centavos", self.saldo_centavos)),
            text_input("Descricao...", &self.input_descricao),
            text_input("Valor...", &self.input_valor),
            row(vec![
                button("Receita", Message::RegistrarReceita),
                button("Despesa", Message::RegistrarDespesa),
                button("Limpar", Message::LimparHistorico),
            ]),
        ];

        if let Some(erro) = &self.erro_atual {
            filhos.push(text(format!("Erro: {}", erro)));
        }

        filhos.push(text(format!(
            "Historico: {}",
            self.lancamentos.join(", ")
        )));

        column(filhos)
    }
}

fn main() {
    let mut app = FinApp::novo();

    let fluxo = vec![
        Message::DescricaoAlterada(String::from("Freela Rust")),
        Message::ValorAlterado(String::from("50000")),
        Message::RegistrarReceita,
        Message::DescricaoAlterada(String::from("Cafe")),
        Message::ValorAlterado(String::from("1200")),
        Message::RegistrarDespesa,
    ];

    for msg in fluxo {
        app.update(msg);
    }

    println!("{}", app.view().renderizar_debug());
}
"#,
        solution_explanation: "Repare na elegância da Arquitetura Elm do `iced`: toda regra de negócio mora em `update(&mut self, msg)` com cobertura total de `match`, enquanto `view(&self)` apenas mapeia o estado imutável para uma árvore de widgets! Exporte o template `gui-iced-financas` para compilar e abrir essa interface nativa com `iced`!",
        related_project_id: Some("gui-iced-financas"),
    },

    // =========================================================================
    // AULA 38 — Projeto Final (Capstone): Motor em Memória & Analisador Financeiro
    // =========================================================================
    Lesson {
        id: "38-projeto-capstone",
        number: 38,
        track_number: 10,
        track_title: "Trilha 10: Criação de Interface Gráfica (GUI) em Rust e Projeto Final",
        title: "Projeto Final (Capstone): Motor de Banco em Memória & Analisador Financeiro",
        subtitle: "Integrando Structs, Enums, Generics, Traits, Lifetimes, HashMap, Iteradores, Erros Tipados e Testes",
        level: "Especialista",
        estimated_minutes: 60,
        theory_html: r#"
<h2>Parabéns por Chegar ao Capstone do Curso de Rust!</h2>
<p>Ao longo das 37 aulas anteriores, você atravessou toda a jornada do Rust moderno — desde variáveis imutáveis, Ownership, Borrowing e Lifetimes, passando por Structs, Enums, Pattern Matching, Generics, Traits, Coleções, Tratamento de Erros, Iteradores Zero-Cost, Arquitetura Modular, Testes, Smart Pointers, Concorrência Multi-Thread, <code>async/.await</code>, Macros, até as principais Crates do mundo real e Interfaces Gráficas Desktop!</p>

<h2>Arquitetura do Projeto Final: <code>LedgerEngine</code></h2>
<p>Neste desafio integrador, você vai projetar e implementar o coração de um <strong>Motor de Banco de Dados Contábil em Memória &amp; Analisador Financeiro</strong> que poderia alimentar diretamente uma API <code>axum</code>, uma CLI <code>clap</code>/<code>ratatui</code> ou uma GUI <code>eframe</code>/<code>iced</code>:</p>

<ul>
  <li><strong>Modelagem de Domínio Rica com Structs &amp; Enums</strong>:
    <ul>
      <li><code>TipoOperacao</code> (<code>Credito</code> vs <code>Debito</code>) eliminando números mágicos ou booleanos ambíguos.</li>
      <li><code>Transacao</code> imutável após registro, com valores monetários exatos em centavos (<code>i64</code>).</li>
    </ul>
  </li>
  <li><strong>Erros Customizados Idiomáticos (<code>Result&lt;T, ErroLedger&gt;</code>)</strong>:
    <ul>
      <li>Implementação completa de <code>Display</code> e <code>std::error::Error</code> cobrindo conta duplicada, conta inexistente, valor inválido e saldo insuficiente — garantindo atomicidade (nenhuma transferência parcial corrompe saldos se a ponta de origem falhar!).</li>
    </ul>
  </li>
  <li><strong>Generics &amp; Traits (<code>Exportavel</code> + <code>RepositorioChave&lt;T&gt;</code>)</strong>:
    <ul>
      <li>Contrato polimórfico que permite serializar relatórios de qualquer entidade contábil com despacho estático.</li>
    </ul>
  </li>
  <li><strong>Lifetimes Explícitos &amp; Zero-Copy Slices</strong>:
    <ul>
      <li>Consultas analíticas que retornam referências emprestadas diretamente do armazenamento em memória (<code>Vec&lt;&amp;'a Transacao&gt;</code>) sem clonar strings!</li>
    </ul>
  </li>
  <li><strong>Iteradores Funcionais &amp; <code>HashMap</code></strong>:
    <ul>
      <li>Agregação de volume por categoria, balanço líquido e filtragem declarativa com <code>filter</code>, <code>fold</code> e <code>collect</code>.</li>
    </ul>
  </li>
  <li><strong>Qualidade Verificada por Testes Unitários (<code>#[cfg(test)]</code>)</strong>:
    <ul>
      <li>Você mesmo escreverá testes validando transferências atômicas e rollback em falhas!</li>
    </ul>
  </li>
</ul>

<blockquote>
  <strong>Dica de Engenharia Real:</strong> Observe como em uma transferência entre duas contas dentro de um mesmo <code>HashMap&lt;String, Conta&gt;</code>, você não pode pegar duas referências mutáveis simultâneas com dois <code>map.get_mut(...)</code> seguidos. A técnica limpa e atômica em Rust é: validar existência de destino e saldo de origem primeiro, debitar a origem num escopo curto, e em seguida creditar o destino — garantindo que após as validações nenhuma etapa subsequente possa falhar!
</blockquote>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: "pub fn buscar_por_categoria<'a>(&'a self, cat: &str) -> Vec<&'a Transacao>",
                meaning: "Lifetime `'a` amarra as referências retornadas apenas ao tempo de vida do banco `&'a self`, permitindo que `cat` tenha qualquer lifetime temporário!",
            },
            SyntaxItem {
                token: "pub fn exportar_lote<T: Exportavel>(itens: &[T]) -> Vec<String>",
                meaning: "Função genérica com monomorfização (despacho estático de custo zero) operando sobre qualquer tipo que implemente `Exportavel`.",
            },
            SyntaxItem {
                token: "*totais.entry(t.categoria.clone()).or_insert(0) += valor;",
                meaning: "Entry API do `HashMap`: atualiza ou inicializa um acumulador em uma única busca de hash.",
            },
            SyntaxItem {
                token: "Result<(), ErroLedger>",
                meaning: "Contrato explícito de falha recuperável no domínio financeiro, impossibilitando ignorar erros silenciosamente.",
            },
        ],
        tips: &[
            "Preste atenção especial aos lifetimes em `buscar_por_categoria<'a>(&'a self, categoria: &str) -> Vec<&'a Transacao>`: NÃO coloque `'a` em `categoria: &str`! Assim o chamador pode passar uma `String` temporária recém-criada para filtrar e ainda guardar as referências `&'a Transacao` pelo tempo de vida do `Ledger`!",
            "Para manter resultados de relatórios determinísticos ao converter ou exibir dados vindos de um `HashMap`, ordene o vetor resultante ou acumule em `BTreeMap`.",
            "Depois de concluir esta aula 38, explore todos os templates práticos do curso (`cli-clap-serde`, `tui-ratatui-dashboard`, `web-axum-tokio`, `gui-eframe-tarefas`, `gui-iced-financas`) e conecte seu `LedgerEngine` a uma interface real!",
        ],
        qa: &[
            QaItem {
                question: "Por que sistemas financeiros profissionais usam `i64` (centavos) ou tipos Decimal de ponto fixo em vez de `f64`?",
                answer: "Em IEEE-754 binário (`f64`), `0.1 + 0.2 == 0.30000000000000004`! Representar valores na menor unidade inteira da moeda (centavos em `i64` ou crates como `rust_decimal`) garante aritmética exata, associativa e determinística.",
            },
            QaItem {
                question: "Qual é o próximo passo ideal para continuar evoluindo como desenvolvedor(a) Rust após este curso?",
                answer: "Construa projetos próprios combinando as crates que você dominou! Uma excelente progressão é: 1) uma CLI com `clap` + `serde`, 2) uma API REST com `axum` + `tokio` + `sqlx`, e 3) um cliente Desktop em `eframe`/`egui` ou `iced` consumindo seu próprio motor de domínio!",
            },
        ],
        quiz: Quiz {
            question: "Na assinatura `pub fn filtrar<'a>(&'a self, termo: &str) -> Vec<&'a Transacao>`, por que `termo` NÃO deve receber o lifetime `'a` (`termo: &'a str`)?",
            options: &[
                "Porque Rust proíbe mais de um parâmetro com o mesmo lifetime em métodos.",
                "Porque as referências `&'a Transacao` retornadas apontam apenas para dados dentro de `self`; exigir `'a` em `termo` obrigaria desnecessariamente a string de busca a viver tanto quanto os resultados retornados!",
                "Porque `&str` sempre tem lifetime `'static` automaticamente.",
                "Porque `Vec<&'a Transacao>` copia todas as transações para o heap, ignorando `'a`.",
            ],
            correct_index: 1,
            explanation: "Desacoplar o lifetime do filtro (`&str` anônimo usado apenas durante a comparação) do lifetime dos dados retornados (`&'a self` -> `Vec<&'a Transacao>`) permite chamar `ledger.filtrar(&format!(...))` com uma string temporária sem prender o resultado!",
        },
        exercise_prompt_html: r#"
<p>Chegou a hora do seu <strong>Projeto Final (Capstone)</strong>! Complete o motor <code>Ledger</code> integrando todos os pilares de Rust:</p>
<ol>
  <li>Implemente a trait <code>Exportavel</code> para <code>Conta</code> retornando <code>format!("CONTA[{}]={}", self.id, self.saldo_centavos)</code>, e a função genérica <code>pub fn exportar_relatorio&lt;T: Exportavel&gt;(itens: &amp;[T]) -&gt; Vec&lt;String&gt;</code> usando iteradores.</li>
  <li>Implemente os métodos de <code>Ledger</code>:
    <ul>
      <li><code>pub fn criar_conta(&amp;mut self, id: &amp;str) -&gt; Result&lt;(), ErroLedger&gt;</code>: se <code>id.trim().is_empty()</code> retorne <code>Err(ErroLedger::ValorInvalido)</code>; se já existir em <code>self.contas</code> retorne <code>Err(ErroLedger::ContaJaExiste(id.to_string()))</code>; caso contrário insira uma <code>Conta</code> com saldo <code>0</code>.</li>
      <li><code>pub fn lancar(&amp;mut self, conta_id: &amp;str, tipo: TipoOperacao, valor_centavos: i64, categoria: &amp;str) -&gt; Result&lt;i64, ErroLedger&gt;</code>:
        <ul>
          <li>Se <code>valor_centavos &lt;= 0</code>, retorne <code>Err(ErroLedger::ValorInvalido)</code>.</li>
          <li>Busque a conta com <code>get_mut(conta_id)</code> (ou retorne <code>Err(ErroLedger::ContaNaoEncontrada(conta_id.to_string()))</code>).</li>
          <li>Se for <code>TipoOperacao::Debito</code> e <code>conta.saldo_centavos &lt; valor_centavos</code>, retorne <code>Err(ErroLedger::SaldoInsuficiente)</code> sem alterar nada!</li>
          <li>Atualize o saldo (<code>+=</code> para <code>Credito</code>, <code>-=</code> para <code>Debito</code>), registre a <code>Transacao</code> em <code>self.historico</code> e retorne <code>Ok(novo_saldo)</code>.</li>
        </ul>
      </li>
      <li><code>pub fn transferir(&amp;mut self, origem: &amp;str, destino: &amp;str, valor_centavos: i64, categoria: &amp;str) -&gt; Result&lt;(), ErroLedger&gt;</code>:
        <ul>
          <li>Operação <strong>atômica</strong>: valide <code>valor_centavos &gt; 0</code>, que <code>origem != destino</code> (se iguais, retorne <code>Err(ErroLedger::ValorInvalido)</code>), que ambas as contas existem (retornando <code>ContaNaoEncontrada</code> com o ID faltante) e que <code>origem</code> possui saldo suficiente antes de executar o <code>Debito</code> na origem e o <code>Credito</code> no destino!</li>
        </ul>
      </li>
      <li><code>pub fn buscar_por_categoria&lt;'a&gt;(&amp;'a self, categoria: &amp;str) -&gt; Vec&lt;&amp;'a Transacao&gt;</code>: retorne fatias/referências com lifetime <code>'a</code> filtradas por <code>t.categoria == categoria</code> usando iteradores (zero clone!).</li>
      <li><code>pub fn resumo_liquido_por_categoria(&amp;self) -&gt; HashMap&lt;String, i64&gt;</code>: some <code>+valor</code> para <code>Credito</code> e <code>-valor</code> para <code>Debito</code> agrupando por <code>categoria</code> em um <code>HashMap</code> (dica: use <code>iter().fold(...)</code>!).</li>
    </ul>
  </li>
  <li>Adicione pelo menos um <code>#[test]</code> dentro de <code>#[cfg(test)] mod tests</code> verificando que uma transferência sem saldo suficiente retorna <code>Err(ErroLedger::SaldoInsuficiente)</code> e mantém os saldos intactos!</li>
</ol>
"#,
        starter_code: r#"use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoOperacao {
    Credito,
    Debito,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErroLedger {
    ContaJaExiste(String),
    ContaNaoEncontrada(String),
    ValorInvalido,
    SaldoInsuficiente,
}

impl fmt::Display for ErroLedger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroLedger::ContaJaExiste(id) => write!(f, "Conta '{}' ja existe", id),
            ErroLedger::ContaNaoEncontrada(id) => write!(f, "Conta '{}' nao encontrada", id),
            ErroLedger::ValorInvalido => write!(f, "Valor ou parametro invalido"),
            ErroLedger::SaldoInsuficiente => write!(f, "Saldo insuficiente"),
        }
    }
}

impl std::error::Error for ErroLedger {}

pub trait Exportavel {
    fn exportar_linha(&self) -> String;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conta {
    pub id: String,
    pub saldo_centavos: i64,
}

impl Exportavel for Conta {
    fn exportar_linha(&self) -> String {
        // Retorne format!("CONTA[{}]={}", self.id, self.saldo_centavos)
        todo!()
    }
}

pub fn exportar_relatorio<T: Exportavel>(itens: &[T]) -> Vec<String> {
    todo!()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transacao {
    pub conta_id: String,
    pub tipo: TipoOperacao,
    pub valor_centavos: i64,
    pub categoria: String,
}

#[derive(Default)]
pub struct Ledger {
    contas: HashMap<String, Conta>,
    historico: Vec<Transacao>,
}

impl Ledger {
    pub fn novo() -> Self {
        Self::default()
    }

    pub fn saldo(&self, id: &str) -> Result<i64, ErroLedger> {
        self.contas
            .get(id)
            .map(|c| c.saldo_centavos)
            .ok_or_else(|| ErroLedger::ContaNaoEncontrada(id.to_string()))
    }

    pub fn contas_ordenadas(&self) -> Vec<Conta> {
        let mut lista: Vec<Conta> = self.contas.values().cloned().collect();
        lista.sort_by(|a, b| a.id.cmp(&b.id));
        lista
    }

    pub fn criar_conta(&mut self, id: &str) -> Result<(), ErroLedger> {
        todo!()
    }

    pub fn lancar(
        &mut self,
        conta_id: &str,
        tipo: TipoOperacao,
        valor_centavos: i64,
        categoria: &str,
    ) -> Result<i64, ErroLedger> {
        todo!()
    }

    pub fn transferir(
        &mut self,
        origem: &str,
        destino: &str,
        valor_centavos: i64,
        categoria: &str,
    ) -> Result<(), ErroLedger> {
        todo!()
    }

    pub fn buscar_por_categoria<'a>(&'a self, categoria: &str) -> Vec<&'a Transacao> {
        todo!()
    }

    pub fn resumo_liquido_por_categoria(&self) -> HashMap<String, i64> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Escreva seu #[test] validando atomicidade de transferência com saldo insuficiente!
}

fn main() {
    let mut db = Ledger::novo();
    db.criar_conta("alice").unwrap();
    db.criar_conta("bob").unwrap();

    db.lancar("alice", TipoOperacao::Credito, 100_00, "vendas")
        .unwrap();
    db.transferir("alice", "bob", 35_00, "pix").unwrap();
    db.lancar("bob", TipoOperacao::Debito, 10_00, "infra")
        .unwrap();

    let relatorio = exportar_relatorio(&db.contas_ordenadas());
    let qtd_pix = db.buscar_por_categoria("pix").len();
    let resumo = db.resumo_liquido_por_categoria();

    println!("Contas: {:?}", relatorio);
    println!(
        "Movs PIX: {} | Liquido vendas: {} | Liquido infra: {}",
        qtd_pix,
        resumo.get("vendas").copied().unwrap_or(0),
        resumo.get("infra").copied().unwrap_or(0)
    );
}
"#,
        test_harness: r#"
#[cfg(test)]
mod __avaliador_aula38 {
    use super::*;

    #[test]
    fn testa_capstone_fluxo_completo_e_atomicidade() {
        let mut db = Ledger::novo();
        assert_eq!(db.criar_conta("  "), Err(ErroLedger::ValorInvalido));
        db.criar_conta("c1").unwrap();
        db.criar_conta("c2").unwrap();
        assert_eq!(
            db.criar_conta("c1"),
            Err(ErroLedger::ContaJaExiste(String::from("c1")))
        );

        assert_eq!(
            db.lancar("c1", TipoOperacao::Credito, 0, "x"),
            Err(ErroLedger::ValorInvalido)
        );
        assert_eq!(
            db.lancar("inexistente", TipoOperacao::Credito, 100, "x"),
            Err(ErroLedger::ContaNaoEncontrada(String::from("inexistente")))
        );

        assert_eq!(db.lancar("c1", TipoOperacao::Credito, 5000, "receita"), Ok(5000));

        // Falha atômica para destino inexistente (c1 não pode perder dinheiro!):
        assert_eq!(
            db.transferir("c1", "fantasma", 1000, "pix"),
            Err(ErroLedger::ContaNaoEncontrada(String::from("fantasma")))
        );
        assert_eq!(db.saldo("c1"), Ok(5000));

        // Falha atômica por saldo insuficiente:
        assert_eq!(
            db.transferir("c1", "c2", 9999, "pix"),
            Err(ErroLedger::SaldoInsuficiente)
        );
        assert_eq!(db.saldo("c1"), Ok(5000));
        assert_eq!(db.saldo("c2"), Ok(0));

        // Transferência válida:
        db.transferir("c1", "c2", 2000, "pix").unwrap();
        assert_eq!(db.saldo("c1"), Ok(3000));
        assert_eq!(db.saldo("c2"), Ok(2000));

        // Lifetimes: filtro com String temporária que morre antes de `achados` ser lido!
        let achados = {
            let cat_temp = String::from("pix");
            db.buscar_por_categoria(&cat_temp)
        };
        assert_eq!(achados.len(), 2);

        // Resumo líquido: pix teve -2000 e +2000 => 0; receita => +5000
        let resumo = db.resumo_liquido_por_categoria();
        assert_eq!(resumo.get("pix"), Some(&0));
        assert_eq!(resumo.get("receita"), Some(&5000));

        let linhas = exportar_relatorio(&db.contas_ordenadas());
        assert_eq!(linhas, vec!["CONTA[c1]=3000", "CONTA[c2]=2000"]);
    }
}
"#,
        expected_stdout: &[
            "Contas: [\"CONTA[alice]=6500\", \"CONTA[bob]=2500\"]",
            "Movs PIX: 2 | Liquido vendas: 10000 | Liquido infra: -1000",
        ],
        required_patterns: &[
            "impl Exportavel for Conta",
            "buscar_por_categoria<'a>",
            ".fold(",
            "#[test]",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Em `transferir`, valide primeiro: `if valor_centavos <= 0 || origem == destino { return Err(ErroLedger::ValorInvalido); }`, verifique `let saldo_orig = self.saldo(origem)?; let _ = self.saldo(destino)?; if saldo_orig < valor_centavos { return Err(ErroLedger::SaldoInsuficiente); }` e só então chame `self.lancar(origem, TipoOperacao::Debito, ...)?; self.lancar(destino, TipoOperacao::Credito, ...)?;`!",
            "Em `buscar_por_categoria`, use `self.historico.iter().filter(|t| t.categoria == categoria).collect()`.",
            "Em `resumo_liquido_por_categoria`, use `self.historico.iter().fold(HashMap::new(), |mut mapa, t| { let delta = match t.tipo { TipoOperacao::Credito => t.valor_centavos, TipoOperacao::Debito => -t.valor_centavos }; *mapa.entry(t.categoria.clone()).or_insert(0) += delta; mapa })`.",
        ],
        solution_code: r#"use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoOperacao {
    Credito,
    Debito,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErroLedger {
    ContaJaExiste(String),
    ContaNaoEncontrada(String),
    ValorInvalido,
    SaldoInsuficiente,
}

impl fmt::Display for ErroLedger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroLedger::ContaJaExiste(id) => write!(f, "Conta '{}' ja existe", id),
            ErroLedger::ContaNaoEncontrada(id) => write!(f, "Conta '{}' nao encontrada", id),
            ErroLedger::ValorInvalido => write!(f, "Valor ou parametro invalido"),
            ErroLedger::SaldoInsuficiente => write!(f, "Saldo insuficiente"),
        }
    }
}

impl std::error::Error for ErroLedger {}

pub trait Exportavel {
    fn exportar_linha(&self) -> String;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conta {
    pub id: String,
    pub saldo_centavos: i64,
}

impl Exportavel for Conta {
    fn exportar_linha(&self) -> String {
        format!("CONTA[{}]={}", self.id, self.saldo_centavos)
    }
}

pub fn exportar_relatorio<T: Exportavel>(itens: &[T]) -> Vec<String> {
    itens.iter().map(|item| item.exportar_linha()).collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transacao {
    pub conta_id: String,
    pub tipo: TipoOperacao,
    pub valor_centavos: i64,
    pub categoria: String,
}

#[derive(Default)]
pub struct Ledger {
    contas: HashMap<String, Conta>,
    historico: Vec<Transacao>,
}

impl Ledger {
    pub fn novo() -> Self {
        Self::default()
    }

    pub fn saldo(&self, id: &str) -> Result<i64, ErroLedger> {
        self.contas
            .get(id)
            .map(|c| c.saldo_centavos)
            .ok_or_else(|| ErroLedger::ContaNaoEncontrada(id.to_string()))
    }

    pub fn contas_ordenadas(&self) -> Vec<Conta> {
        let mut lista: Vec<Conta> = self.contas.values().cloned().collect();
        lista.sort_by(|a, b| a.id.cmp(&b.id));
        lista
    }

    pub fn criar_conta(&mut self, id: &str) -> Result<(), ErroLedger> {
        if id.trim().is_empty() {
            return Err(ErroLedger::ValorInvalido);
        }
        if self.contas.contains_key(id) {
            return Err(ErroLedger::ContaJaExiste(id.to_string()));
        }
        self.contas.insert(
            id.to_string(),
            Conta {
                id: id.to_string(),
                saldo_centavos: 0,
            },
        );
        Ok(())
    }

    pub fn lancar(
        &mut self,
        conta_id: &str,
        tipo: TipoOperacao,
        valor_centavos: i64,
        categoria: &str,
    ) -> Result<i64, ErroLedger> {
        if valor_centavos <= 0 {
            return Err(ErroLedger::ValorInvalido);
        }
        let conta = self
            .contas
            .get_mut(conta_id)
            .ok_or_else(|| ErroLedger::ContaNaoEncontrada(conta_id.to_string()))?;

        match tipo {
            TipoOperacao::Credito => {
                conta.saldo_centavos += valor_centavos;
            }
            TipoOperacao::Debito => {
                if conta.saldo_centavos < valor_centavos {
                    return Err(ErroLedger::SaldoInsuficiente);
                }
                conta.saldo_centavos -= valor_centavos;
            }
        }

        let novo_saldo = conta.saldo_centavos;
        self.historico.push(Transacao {
            conta_id: conta_id.to_string(),
            tipo,
            valor_centavos,
            categoria: categoria.to_string(),
        });
        Ok(novo_saldo)
    }

    pub fn transferir(
        &mut self,
        origem: &str,
        destino: &str,
        valor_centavos: i64,
        categoria: &str,
    ) -> Result<(), ErroLedger> {
        if valor_centavos <= 0 || origem == destino {
            return Err(ErroLedger::ValorInvalido);
        }
        let saldo_origem = self.saldo(origem)?;
        let _ = self.saldo(destino)?;
        if saldo_origem < valor_centavos {
            return Err(ErroLedger::SaldoInsuficiente);
        }

        self.lancar(origem, TipoOperacao::Debito, valor_centavos, categoria)?;
        self.lancar(destino, TipoOperacao::Credito, valor_centavos, categoria)?;
        Ok(())
    }

    pub fn buscar_por_categoria<'a>(&'a self, categoria: &str) -> Vec<&'a Transacao> {
        self.historico
            .iter()
            .filter(|t| t.categoria == categoria)
            .collect()
    }

    pub fn resumo_liquido_por_categoria(&self) -> HashMap<String, i64> {
        self.historico
            .iter()
            .fold(HashMap::new(), |mut acc, transacao| {
                let delta = match transacao.tipo {
                    TipoOperacao::Credito => transacao.valor_centavos,
                    TipoOperacao::Debito => -transacao.valor_centavos,
                };
                *acc.entry(transacao.categoria.clone()).or_insert(0) += delta;
                acc
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transferencia_sem_saldo_mantem_atomicidade() {
        let mut db = Ledger::novo();
        db.criar_conta("a").unwrap();
        db.criar_conta("b").unwrap();
        db.lancar("a", TipoOperacao::Credito, 500, "deposito")
            .unwrap();

        let res = db.transferir("a", "b", 800, "pix");
        assert_eq!(res, Err(ErroLedger::SaldoInsuficiente));
        assert_eq!(db.saldo("a"), Ok(500));
        assert_eq!(db.saldo("b"), Ok(0));
    }
}

fn main() {
    let mut db = Ledger::novo();
    db.criar_conta("alice").unwrap();
    db.criar_conta("bob").unwrap();

    db.lancar("alice", TipoOperacao::Credito, 100_00, "vendas")
        .unwrap();
    db.transferir("alice", "bob", 35_00, "pix").unwrap();
    db.lancar("bob", TipoOperacao::Debito, 10_00, "infra")
        .unwrap();

    let relatorio = exportar_relatorio(&db.contas_ordenadas());
    let qtd_pix = db.buscar_por_categoria("pix").len();
    let resumo = db.resumo_liquido_por_categoria();

    println!("Contas: {:?}", relatorio);
    println!(
        "Movs PIX: {} | Liquido vendas: {} | Liquido infra: {}",
        qtd_pix,
        resumo.get("vendas").copied().unwrap_or(0),
        resumo.get("infra").copied().unwrap_or(0)
    );
}
"#,
        solution_explanation: "Missão cumprida! Seu `Ledger` combina tipos algébricos seguros, pré-validação atômica para evitar estado parcialmente mutado, lifetimes desacoplados em `buscar_por_categoria<'a>`, despacho estático com `T: Exportavel`, agregação funcional com `fold` + `HashMap::entry` e testes automatizados!",
        related_project_id: Some("gui-eframe-tarefas"),
    },
];
