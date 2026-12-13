// ============================================================================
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
