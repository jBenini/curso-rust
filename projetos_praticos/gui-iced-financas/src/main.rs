// ============================================================================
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
