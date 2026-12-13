// ============================================================================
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
