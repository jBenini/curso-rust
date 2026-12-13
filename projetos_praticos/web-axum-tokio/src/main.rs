// ============================================================================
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
