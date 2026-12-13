// ============================================================================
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
