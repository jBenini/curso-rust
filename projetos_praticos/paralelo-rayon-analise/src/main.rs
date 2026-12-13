// ============================================================================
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
