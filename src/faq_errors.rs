use crate::models::FaqEntry;

pub const FAQ_ITEMS: &[FaqEntry] = &[
    // =========================================================================
    // CATEGORIA 1: PRIMEIROS PASSOS
    // =========================================================================
    FaqEntry {
        id: "faq-nunca-programei-por-que-rust",
        category: "Primeiros Passos",
        error_code: "",
        question: "Nunca programei: por que aprender Rust primeiro é uma boa ideia?",
        answer_html: r#"<p>Muitas pessoas acham que Rust é apenas para veteranos de C++, mas aprender Rust desde o início traz uma vantagem enorme: <strong>você cria o modelo mental correto de como o computador funciona sem adquirir vícios perigosos</strong>.</p>
<ul>
  <li><strong>Um professor particular gratuito:</strong> O compilador do Rust (<code>rustc</code>) tem as mensagens de erro mais didáticas da indústria. Em vez de travar misteriosamente em produção, ele aponta a linha exata, explica o motivo e sugere a correção.</li>
  <li><strong>Ferramental unificado desde o dia 1:</strong> Com um único comando (<code>cargo</code>), você cria projetos, baixa bibliotecas, roda testes, formata o código e compila para qualquer plataforma — sem brigas com ambientes virtuais ou Makefiles complexos.</li>
  <li><strong>Versatilidade real:</strong> Com a mesma linguagem, você constrói ferramentas CLI, servidores Web, aplicativos Desktop com GUI, jogos, WebAssembly e software embarcado.</li>
</ul>"#,
        bad_example: r#"// Em muitas linguagens, um erro silencioso só explode na mão do usuário:
// (Pseudocódigo sem garantias em compilação)
// usuario = buscar_usuario(id)
// imprimir(usuario.nome) // 💥 NullPointerException / TypeError às 3h da manhã!"#,
        good_example: r#"// Em Rust, casos de ausência são explícitos e verificados antes do programa existir:
fn buscar_usuario(id: u32) -> Option<&'static str> {
    if id == 1 { Some("Marina") } else { None }
}

fn main() {
    match buscar_usuario(99) {
        Some(nome) => println!("Bem-vinda, {}!", nome),
        None => println!("Usuário não encontrado (tratado com segurança!)."),
    }
}"#,
    },
    FaqEntry {
        id: "faq-cargo-rustc-rustup-diferencas",
        category: "Primeiros Passos",
        error_code: "",
        question: "Qual a diferença entre rustup, rustc, cargo, crate e módulo?",
        answer_html: r#"<p>Pense no ecossistema Rust como uma oficina bem organizada:</p>
<ul>
  <li><strong><code>rustup</code> (Instalador de Versões):</strong> Mantém o Rust atualizado na sua máquina (<code>rustup update</code>) e instala alvos extras (como WebAssembly ou Windows/Linux).</li>
  <li><strong><code>rustc</code> (O Compilador):</strong> É o motor que traduz arquivos <code>.rs</code> em código de máquina nativo. No dia a dia, raramente o chamamos direto porque o Cargo faz isso por nós.</li>
  <li><strong><code>cargo</code> (Gerenciador de Projetos):</strong> Cria projetos (<code>cargo new</code>), baixa dependências, compila e executa (<code>cargo run</code>) e roda testes (<code>cargo test</code>).</li>
  <li><strong>Crate (Pacote/Unidade de Compilação):</strong> É um projeto completo — pode ser um binário executável (com <code>main.rs</code>) ou uma biblioteca reutilizável (com <code>lib.rs</code>, como <code>serde</code> ou <code>tokio</code>).</li>
  <li><strong>Módulo (<code>mod</code>):</strong> É a divisão interna em pastas e arquivos dentro de uma mesma crate para manter seu código organizado.</li>
</ul>"#,
        bad_example: r#"// Tentar compilar manualmente um projeto grande arquivo por arquivo na mão:
// $ rustc main.rs --extern serde=... --extern tokio=... (trabalhoso e frágil!)"#,
        good_example: r#"// Fluxo padrão profissional com Cargo:
// $ cargo new meu_app
// $ cd meu_app
// $ cargo add serde --features derive
// $ cargo run        (modo rápido de desenvolvimento)
// $ cargo build --release (binário super otimizado para entrega!)"#,
    },

    // =========================================================================
    // CATEGORIA 2: MEMÓRIA & OWNERSHIP
    // =========================================================================
    FaqEntry {
        id: "faq-string-vs-str",
        category: "Memória & Ownership",
        error_code: "",
        question: "Qual a diferença prática entre String e &str?",
        answer_html: r#"<p>Essa é a dúvida número 1 de quem começa em Rust, e uma analogia simples resolve de vez:</p>
<ul>
  <li><strong><code>String</code> (Dona do Texto na Heap):</strong> É como um <em>caderno seu</em>. Você pode escrever mais frases no fim (<code>push_str</code>), apagar texto e passar a posse dele adiante. Quando o dono sai de escopo, a memória é liberada.</li>
  <li><strong><code>&amp;str</code> (Fatia / Visão Emprestada de Texto):</strong> É como <em>apontar o dedo para um parágrafo</em> (seja dentro de uma <code>String</code>, seja um texto fixo embutido no binário como <code>"Olá"</code>). É leve (apenas ponteiro + tamanho), não copia os caracteres e não é dona da memória.</li>
</ul>
<p><strong>Regra de ouro para assinaturas de funções:</strong> Se sua função só precisa <em>ler</em> o texto, receba <code>&amp;str</code>! Assim ela aceita tanto <code>&amp;minha_string</code> quanto literais <code>"texto fixo"</code> sem alocar nada.</p>"#,
        bad_example: r#"// ❌ Exige `&String` ou `String` sem necessidade:
// obriga quem tem um literal `"Rust"` a alocar memória na Heap à toa!
fn imprimir_boas_vindas(nome: String) {
    println!("Olá, {}!", nome);
}

fn main() {
    imprimir_boas_vindas(String::from("visitante"));
}"#,
        good_example: r#"// ✅ Recebendo `&str`: funciona tanto com literais quanto com `&String`!
fn imprimir_boas_vindas(nome: &str) {
    println!("Olá, {}!", nome);
}

fn main() {
    imprimir_boas_vindas("visitante"); // literal &str direto!

    let dinamico = format!("Usuária #{}", 42); // String alocada na Heap
    imprimir_boas_vindas(&dinamico); // coerção automática &String -> &str!
}"#,
    },
    FaqEntry {
        id: "faq-box-rc-arc",
        category: "Memória & Ownership",
        error_code: "",
        question: "Quando devo usar Box<T>, Rc<T> ou Arc<T>?",
        answer_html: r#"<p>Os três são <strong>Smart Pointers</strong> (ponteiros inteligentes) que guardam dados na Heap e liberam a memória sozinhos sem Garbage Collector, mas mudam <em>quantos donos</em> o dado pode ter:</p>
<ul>
  <li><strong><code>Box&lt;T&gt;</code> (1 único dono):</strong> Aloca um valor na Heap com custo mínimo. Use para tipos recursivos (árvores, listas ligadas), structs gigantes que você não quer copiar na Stack ou trait objects (<code>Box&lt;dyn Error&gt;</code>).</li>
  <li><strong><code>Rc&lt;T&gt;</code> (Vários donos na MESMA thread):</strong> <em>Reference Counted</em>. Mantém um contador de quantos clones do ponteiro apontam para o mesmo dado. Quando o último dono sai de escopo, o dado é liberado. Não pode cruzar threads.</li>
  <li><strong><code>Arc&lt;T&gt;</code> (Vários donos ENTRE VÁRIAS threads):</strong> <em>Atomic Reference Counted</em>. Igual ao <code>Rc</code>, mas usa instruções atômicas da CPU para atualizar o contador com segurança em programas paralelos ou servidores assíncronos (<code>tokio</code> / <code>axum</code>).</li>
</ul>"#,
        bad_example: r#"use std::rc::Rc;
use std::thread;

fn main() {
    let config = Rc::new(String::from("modo=producao"));
    let copia = Rc::clone(&config);

    // ❌ ERRO: `Rc` não é `Send`! Duas threads atualizando o contador não-atômico
    // ao mesmo tempo causariam corrupção de memória.
    thread::spawn(move || {
        println!("{}", copia);
    });
}"#,
        good_example: r#"use std::sync::Arc;
use std::thread;

fn main() {
    let config = Arc::new(String::from("modo=producao"));
    let copia = Arc::clone(&config); // copia apenas o ponteiro atômico, não a String!

    // ✅ `Arc` atravessa threads com segurança total:
    let handle = thread::spawn(move || {
        println!("Thread leu: {}", copia);
    });
    println!("Main também leu: {}", config);
    handle.join().unwrap();
}"#,
    },
    FaqEntry {
        id: "faq-refcell-vs-mutex",
        category: "Memória & Ownership",
        error_code: "",
        question: "Qual a diferença entre RefCell<T> e Mutex<T> (Mutabilidade Interna)?",
        answer_html: r#"<p>Normalmente, quando um dado é compartilhado entre vários donos (com <code>Rc&lt;T&gt;</code> ou <code>Arc&lt;T&gt;</code>), o Rust só entrega referências imutáveis (<code>&amp;T</code>). Para <strong>modificar</strong> esse dado compartilhado com segurança, usamos tipos de <em>Interior Mutability</em> que fiscalizam as regras em tempo de execução:</p>
<ul>
  <li><strong><code>RefCell&lt;T&gt;</code> (Single-thread, junto com <code>Rc</code>):</strong> Verifica a regra <em>"vários leitores OU um único escritor"</em> em runtime (<code>.borrow()</code> e <code>.borrow_mut()</code>). Se você violar a regra mantendo dois <code>borrow_mut()</code> vivos ao mesmo tempo na mesma thread, o programa entra em <code>panic!</code> imediatamente em vez de corromper memória.</li>
  <li><strong><code>Mutex&lt;T&gt;</code> / <code>RwLock&lt;T&gt;</code> (Multi-thread, junto com <code>Arc</code>):</strong> <em>Mutual Exclusion</em>. Se a Thread B pedir <code>.lock()</code> enquanto a Thread A está alterando o dado, a Thread B <strong>aguarda na fila</strong> até a trava ser liberada automaticamente ao fim do escopo!</li>
</ul>"#,
        bad_example: r#"use std::cell::RefCell;

fn main() {
    let saldo = RefCell::new(100);
    let mut e1 = saldo.borrow_mut();
    // ❌ Viola a regra em runtime: `e1` ainda está vivo quando pedimos o segundo `borrow_mut`!
    let mut e2 = saldo.borrow_mut(); // 💥 panic: already borrowed: BorrowMutError
    *e1 += 10;
    *e2 += 20;
}"#,
        good_example: r#"use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let contador = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..4 {
        let c = Arc::clone(&contador);
        handles.push(thread::spawn(move || {
            // ✅ Cada thread adquire a trava, soma 1 e libera a trava ao sair do bloco!
            let mut num = c.lock().unwrap();
            *num += 1;
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
    println!("Total exato e sem corrida de dados: {}", *contador.lock().unwrap());
}"#,
    },
    FaqEntry {
        id: "faq-quando-usar-clone",
        category: "Memória & Ownership",
        error_code: "",
        question: "Quando usar .clone() é aceitável e quando devo evitar?",
        answer_html: r#"<p>Muitos iniciantes ouvem que <code>.clone()</code> é "proibido" e travam tentando resolver lifetimes complexos na primeira hora. A realidade profissional em Rust é muito mais pragmática:</p>
<ul>
  <li><strong>Quando <code>.clone()</code> é totalmente bem-vindo:</strong> Enquanto você está prototipando, em configurações lidas na inicialização, em eventos de interface gráfica (GUI), em <code>Arc::clone(&amp;x)</code> (que é super barato e só incrementa um inteiro!) ou quando você realmente precisa de duas cópias independentes dos dados.</li>
  <li><strong>Quando substituir por referências (<code>&amp;T</code>):</strong> Dentro de loops quentes (executados milhões de vezes por segundo) ou ao passar vetores/strings grandes para funções que só precisam <em>inspecionar</em> os dados.</li>
</ul>
<p>Em Rust, o mérito do <code>.clone()</code> é tornar toda cópia profunda <strong>visível a olho nu</strong> (diferente de C++, onde construtores de cópia rodam escondidos)!</p>"#,
        bad_example: r#"// ❌ Clonando um vetor gigante inteiro a cada iteração só para ler seu tamanho:
fn processar(itens: &Vec<String>) {
    for _ in 0..1000 {
        let copia_cara = itens.clone(); // Aloca e copia todas as Strings 1000 vezes!
        println!("Total: {}", copia_cara.len());
    }
}"#,
        good_example: r#"// ✅ Empreste uma fatia `&[String]` para leitura sem custo,
// e clone apenas o item específico que realmente precisa virar independente:
fn pegar_primeiro_proprio(itens: &[String]) -> Option<String> {
    println!("Inspecionando {} itens com zero alocação", itens.len());
    itens.first().cloned() // clona apenas 1 String se existir!
}"#,
    },

    // =========================================================================
    // CATEGORIA 3: TIPOS & TRAITS
    // =========================================================================
    FaqEntry {
        id: "faq-sem-null-nem-excecoes",
        category: "Tipos & Traits",
        error_code: "",
        question: "Por que o Rust não tem null nem try/catch (exceções)?",
        answer_html: r#"<p>Tony Hoare, criador da referência nula em 1965, chamou o <code>null</code> de seu <em>"erro de um bilhão de dólares"</em>, porque em linguagens com <code>null</code> qualquer variável pode secretamente não apontar para nada. E exceções (<code>try/catch</code>) criam caminhos invisíveis de saída: olhando para a assinatura de uma função, você não sabe se ela pode explodir.</p>
<p>Em Rust, ambos os casos fazem parte do <strong>sistema de tipos</strong>:</p>
<ul>
  <li><strong><code>Option&lt;T&gt;</code> substitui o <code>null</code>:</strong> Ou há um valor (<code>Some(T)</code>), ou não há (<code>None</code>). Se uma função recebe <code>Usuario</code> (e não <code>Option&lt;Usuario&gt;</code>), é matematicamente impossível ela receber "nulo"!</li>
  <li><strong><code>Result&lt;T, E&gt;</code> substitui exceções:</strong> Operações que podem falhar (abrir arquivo, rede, parsear número) retornam <code>Ok(valor)</code> ou <code>Err(erro)</code>. E o operador <code>?</code> propaga erros de forma ainda mais enxuta que um bloco <code>try/catch</code>!</li>
</ul>"#,
        bad_example: r#"// ❌ Abordagem frágil: usar `.unwrap()` cegamente em entrada digitada pelo usuário
// transforma um erro esperado e recuperável em um crash (`panic!`):
fn converter_idade(texto: &str) -> u8 {
    texto.parse::<u8>().unwrap() // 💥 Crasha se o usuário digitar "abc"!
}"#,
        good_example: r#"// ✅ Abordagem idiomática com `Result` e o operador `?`:
use std::num::ParseIntError;

fn dobrar_idade(texto: &str) -> Result<u8, ParseIntError> {
    let idade: u8 = texto.trim().parse()?; // se falhar, retorna `Err(...)` na hora!
    Ok(idade.saturating_mul(2))
}

fn main() {
    match dobrar_idade("vinte") {
        Ok(n) => println!("Resultado: {}", n),
        Err(e) => println!("Entrada inválida tratada sem crash: {}", e),
    }
}"#,
    },
    FaqEntry {
        id: "faq-traits-vs-heranca",
        category: "Tipos & Traits",
        error_code: "",
        question: "O que são Traits e como elas substituem a herança de classes (OOP)?",
        answer_html: r#"<p>Rust não usa herança clássica de implementação (<code>class Cachorro extends Animal</code>), pois hierarquias profundas de herança costumam acoplar dados e comportamentos de forma rígida. Em vez disso, Rust usa <strong>Composição de Structs + Traits</strong>:</p>
<ul>
  <li>Uma <strong><code>trait</code></strong> define um <em>contrato de comportamento</em> (semelhante a interfaces em Go/TypeScript ou Typeclasses em Haskell), podendo inclusive fornecer métodos com implementação padrão.</li>
  <li>Qualquer tipo (<code>struct</code> ou <code>enum</code>) pode implementar quantas traits quiser — e você pode até implementar uma trait sua para tipos existentes da biblioteca padrão!</li>
  <li>Com <strong>Generics</strong> (<code>fn enviar&lt;T: Notificavel&gt;(x: &amp;T)</code>), o compilador gera código especializado de velocidade máxima (monomorfização, sem custo de tabela virtual).</li>
</ul>"#,
        bad_example: r#"// ❌ Tentando imitar herança colocando flags booleanas confusas numa única struct gigante:
struct NotificadorTudoEmUm {
    eh_email: bool,
    eh_sms: bool,
    destino: String,
}"#,
        good_example: r#"// ✅ Polimorfismo limpo com Traits:
trait Notificavel {
    fn enviar(&self, mensagem: &str);
}

struct Email { endereco: String }
struct Sms { telefone: String }

impl Notificavel for Email {
    fn enviar(&self, mensagem: &str) {
        println!("📧 Email para {}: {}", self.endereco, mensagem);
    }
}

impl Notificavel for Sms {
    fn enviar(&self, mensagem: &str) {
        println!("📱 SMS para {}: {}", self.telefone, mensagem);
    }
}

fn alertar(canal: &impl Notificavel) {
    canal.enviar("Deploy concluído com sucesso!");
}

fn main() {
    alertar(&Email { endereco: "dev@rust.org".into() });
    alertar(&Sms { telefone: "+55-11-99999-0000".into() });
}"#,
    },

    // =========================================================================
    // CATEGORIA 4: ERROS DO COMPILADOR (DICIONÁRIO PRÁTICO)
    // =========================================================================
    FaqEntry {
        id: "err-e0382-moved-value",
        category: "Erros do Compilador",
        error_code: "E0382",
        question: "E0382: borrow/use of moved value (Uso de valor após transferência de posse)",
        answer_html: r#"<p><strong>O que aconteceu:</strong> Tipos que gerenciam memória na Heap (como <code>String</code>, <code>Vec&lt;T&gt;</code>, <code>Box&lt;T&gt;</code> ou structs que os contenham) têm <strong>um único dono por vez</strong>. Quando você atribui <code>let b = a;</code> ou passa <code>a</code> por valor para uma função <code>consumir(a)</code>, a posse é <strong>movida</strong> para o novo dono e a variável original <code>a</code> deixa de ser válida (para evitar liberar a mesma memória duas vezes!).</p>
<p><strong>Como resolver:</strong></p>
<ul>
  <li>Se a função só precisa ler (ou alterar) o dado sem tomar posse definitiva dele, passe uma <strong>referência</strong> (<code>&amp;a</code> ou <code>&amp;mut a</code>).</li>
  <li>Se você genuinamente precisa de duas cópias independentes, chame <code>a.clone()</code>.</li>
</ul>"#,
        bad_example: r#"fn exibir_relatorio(titulo: String) {
    println!("Relatório: {}", titulo);
} // `titulo` é destruído aqui!

fn main() {
    let nome = String::from("Vendas Q3");
    exibir_relatorio(nome); // a posse de `nome` foi MOVIDA para a função

    // ❌ ERRO E0382: borrow of moved value: `nome`
    println!("Arquivo salvo: {}.pdf", nome);
}"#,
        good_example: r#"// ✅ A função recebe um empréstimo `&str` em vez de tomar posse da `String`:
fn exibir_relatorio(titulo: &str) {
    println!("Relatório: {}", titulo);
}

fn main() {
    let nome = String::from("Vendas Q3");
    exibir_relatorio(&nome); // apenas empresta!

    // Continua 100% válido usar `nome` depois:
    println!("Arquivo salvo: {}.pdf", nome);
}"#,
    },
    FaqEntry {
        id: "err-e0384-immutable-assign",
        category: "Erros do Compilador",
        error_code: "E0384",
        question: "E0384: cannot assign twice to immutable variable (Variável imutável por padrão)",
        answer_html: r#"<p><strong>O que aconteceu:</strong> Em Rust, toda variável declarada com <code>let x = ...;</code> é <strong>imutável por padrão</strong>. Isso facilita demais ler código grande: se você vê <code>let taxa = 10;</code>, você tem certeza absoluta de que nenhuma linha abaixo alterou <code>taxa</code> por acidente.</p>
<p><strong>Como resolver:</strong> Adicione a palavra-chave <code>mut</code> na declaração (<code>let mut x = ...;</code>) quando a variável realmente precisar mudar de valor ao longo do tempo, ou use <em>shadowing</em> (um novo <code>let x = ...;</code>) se estiver apenas transformando um valor em outro.</p>"#,
        bad_example: r#"fn main() {
    let pontuacao = 10;
    // ❌ ERRO E0384: cannot assign twice to immutable variable `pontuacao`
    pontuacao += 5;
    println!("{}", pontuacao);
}"#,
        good_example: r#"fn main() {
    // ✅ Declarando explicitamente a intenção de mutação com `let mut`:
    let mut pontuacao = 10;
    pontuacao += 5;
    println!("Pontuação atualizada: {}", pontuacao);
}"#,
    },
    FaqEntry {
        id: "err-e0502-mutable-and-immutable-borrow",
        category: "Erros do Compilador",
        error_code: "E0502",
        question: "E0502: cannot borrow as mutable because it is also borrowed as immutable",
        answer_html: r#"<p><strong>O que aconteceu:</strong> Você tentou modificar uma variável (<code>&amp;mut</code>) enquanto ainda existe uma referência de leitura (<code>&amp;</code>) apontando para ela que será usada mais adiante! Imagine o perigo se o Rust permitisse isso: você pega uma referência <code>&amp;vetor[0]</code> para o primeiro elemento e, na linha seguinte, faz <code>vetor.push(novo)</code>. Se o vetor precisar realocar para um bloco maior de memória na Heap, a referência antiga ficaria apontando para lixo (um clássico bug de segurança em C++)!</p>
<p><strong>Como resolver:</strong> Termine de usar a referência imutável <em>antes</em> de fazer a alteração mutável (o compilador usa <em>Non-Lexical Lifetimes</em> e encerra o empréstimo automaticamente após o último uso de leitura!).</p>"#,
        bad_example: r#"fn main() {
    let mut fila = vec![String::from("Ana"), String::from("Bruno")];

    let primeiro = &fila[0]; // empréstimo IMUTÁVEL começa aqui
    fila.push(String::from("Carlos")); // ❌ ERRO E0502: empréstimo MUTÁVEL enquanto `primeiro` ainda será lido abaixo!
    println!("Primeiro da fila: {}", primeiro); // último uso de `primeiro`
}"#,
        good_example: r#"fn main() {
    let mut fila = vec![String::from("Ana"), String::from("Bruno")];

    // ✅ Usamos a leitura ANTES de mutar o vetor:
    let primeiro = &fila[0];
    println!("Primeiro da fila: {}", primeiro); // empréstimo imutável termina aqui!

    // Agora o vetor está livre para ser modificado com segurança:
    fila.push(String::from("Carlos"));
    println!("Total na fila: {}", fila.len());
}"#,
    },
    FaqEntry {
        id: "err-e0499-two-mutable-borrows",
        category: "Erros do Compilador",
        error_code: "E0499",
        question: "E0499: cannot borrow as mutable more than once at a time (Dois &mut simultâneos)",
        answer_html: r#"<p><strong>O que aconteceu:</strong> A regra central do Borrow Checker diz que, em um dado instante, você pode ter <strong>quantas referências de leitura (<code>&amp;T</code>) quiser, OU exatamente uma referência exclusiva de escrita (<code>&amp;mut T</code>)</strong>. Ter duas referências mutáveis vivas para o mesmo dado permitiria <em>aliasing mutável</em> (duas partes do código alterando a mesma memória sem saber uma da outra).</p>
<p><strong>Como resolver:</strong> Faça uma mutação de cada vez (em sequência ou em sub-escopos <code>{ ... }</code>). Se precisar de referências mutáveis para duas metades diferentes de um mesmo slice/vetor, use métodos seguros da biblioteca padrão como <code>slice.split_at_mut(indice)</code>!</p>"#,
        bad_example: r#"fn main() {
    let mut texto = String::from("Rust");

    let r1 = &mut texto;
    let r2 = &mut texto; // ❌ ERRO E0499: segundo empréstimo mutável enquanto `r1` ainda está ativo!

    r1.push_str(" é ");
    r2.push_str("rápido!");
}"#,
        good_example: r#"fn main() {
    let mut texto = String::from("Rust");

    // ✅ Primeiro empréstimo mutável faz seu trabalho e encerra:
    let r1 = &mut texto;
    r1.push_str(" é ");

    // Como `r1` não é mais usado abaixo, `r2` pode assumir com segurança:
    let r2 = &mut texto;
    r2.push_str("rápido!");

    println!("{}", texto);
}"#,
    },
    FaqEntry {
        id: "err-e0597-does-not-live-long-enough",
        category: "Erros do Compilador",
        error_code: "E0597",
        question: "E0597: borrowed value does not live long enough (Referência para valor já destruído)",
        answer_html: r#"<p><strong>O que aconteceu:</strong> Você criou um dado dentro de um bloco interno (ou função) e tentou guardar uma referência (<code>&amp;</code>) para ele do lado de fora. Quando o bloco interno termina (no <code>}</code>), o dado local é destruído — se a referência continuasse existindo, ela seria um <em>dangling pointer</em> (ponteiro pendurado apontando para memória inválida).</p>
<p><strong>Como resolver:</strong> Declare a variável dona do dado no escopo externo (para que ela viva pelo menos tanto quanto a referência), ou retorne o valor próprio (ex: <code>String</code> em vez de <code>&amp;str</code>) transferindo a posse para fora!</p>"#,
        bad_example: r#"fn main() {
    let saudacao: &str;
    {
        let temporaria = String::from("Olá do bloco interno!");
        saudacao = &temporaria; // ❌ ERRO E0597: `temporaria` morre na próxima linha!
    }
    println!("{}", saudacao);
}"#,
        good_example: r#"fn main() {
    // ✅ Opção 1: O dono (`mensagem`) vive no mesmo escopo ou em escopo mais externo:
    let mensagem = String::from("Olá com tempo de vida seguro!");
    let saudacao: &str = &mensagem;
    println!("{}", saudacao);
}"#,
    },
    FaqEntry {
        id: "err-e0106-missing-lifetime",
        category: "Erros do Compilador",
        error_code: "E0106",
        question: "E0106: missing lifetime specifier (Falta anotar o tempo de vida 'a)",
        answer_html: r#"<p><strong>O que aconteceu:</strong> Na maioria das funções, o Rust deduz os tempos de vida sozinho (<em>Lifetime Elision</em>). Porém, em dois casos ele pede que você seja explícito:</p>
<ol>
  <li><strong>Uma função recebe DUAS referências e retorna UMA referência:</strong> O compilador precisa saber de qual das entradas a referência retornada veio (ex: <code>&lt;'a&gt;</code> ligando as entradas à saída).</li>
  <li><strong>Uma <code>struct</code> guarda uma referência (ex: <code>&amp;str</code>):</strong> Você precisa declarar <code>struct Resumo&lt;'a&gt; { texto: &amp;'a str }</code> para garantir que a struct nunca sobreviva ao texto original, <em>ou</em> simplesmente guardar <code>String</code> própria na struct (muito mais simples na maioria dos casos!).</li>
</ol>"#,
        bad_example: r#"// ❌ ERRO E0106: a referência retornada vem de `a` ou de `b`?
fn maior_palavra(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}"#,
        good_example: r#"// ✅ `'a` informa ao compilador: o retorno vive enquanto AMBOS `a` e `b` estiverem vivos!
fn maior_palavra<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("Maior: {}", maior_palavra("ferrugem", "rust"));
}"#,
    },
    FaqEntry {
        id: "err-e0308-mismatched-types",
        category: "Erros do Compilador",
        error_code: "E0308",
        question: "E0308: mismatched types (Tipos incompatíveis ou ponto-e-vírgula a mais!)",
        answer_html: r#"<p><strong>O que aconteceu:</strong> O compilador esperava um tipo, mas recebeu outro. Em Rust não há conversões numéricas implícitas que possam truncar dados silenciosamente (como somar <code>i32</code> com <code>usize</code> ou <code>f64</code>).</p>
<p><strong>As 3 causas mais comuns de E0308:</strong></p>
<ul>
  <li><strong>Ponto-e-vírgula sobrando na última linha da função:</strong> Em Rust, <code>x + 1</code> (sem <code>;</code>) retorna o valor da expressão, enquanto <code>x + 1;</code> (com <code>;</code>) descarta o valor e retorna o tipo vazio <code>()</code>!</li>
  <li><strong><code>&amp;str</code> onde se esperava <code>String</code>:</strong> Converta com <code>.to_string()</code> ou <code>String::from(...)</code>.</li>
  <li><strong>Tipos numéricos diferentes:</strong> Converta explicitamente com <code>as usize</code> ou <code>u64::from(valor)</code>.</li>
</ul>"#,
        bad_example: r#"// ❌ ERRO E0308: expected `i32`, found `()`
// O `;` no final transformou a expressão de retorno em uma instrução vazia `()`!
fn quadrado(n: i32) -> i32 {
    n * n;
}"#,
        good_example: r#"// ✅ Sem o `;` na última expressão (ou usando `return n * n;`):
fn quadrado(n: i32) -> i32 {
    n * n
}

fn main() {
    println!("7² = {}", quadrado(7));
}"#,
    },
    FaqEntry {
        id: "err-e0277-trait-bound-not-satisfied",
        category: "Erros do Compilador",
        error_code: "E0277",
        question: "E0277: the trait bound is not satisfied (Falta implementar Debug, Display ou retorno Result para `?`)",
        answer_html: r#"<p><strong>O que aconteceu:</strong> Você tentou usar uma operação que exige uma <code>trait</code> que o seu tipo ainda não implementa.</p>
<p><strong>Os 2 casos campeões no dia a dia:</strong></p>
<ul>
  <li><strong>Imprimir uma <code>struct</code> com <code>println!("{}", s)</code> ou <code>println!("{:?}", s)</code>:</strong> Structs novas não implementam <code>Display</code> (para <code>{}</code>) nem <code>Debug</code> (para <code>{:?}</code>) sozinhas. Basta colocar <code>#[derive(Debug)]</code> acima da struct e imprimir com <code>{:?}</code>!</li>
  <li><strong>Usar o operador <code>?</code> dentro de uma função que retorna <code>()</code>:</strong> O operador <code>?</code> retorna cedo em caso de erro/ausência, portanto a função onde ele está <em>precisa</em> retornar <code>Result&lt;...&gt;</code> ou <code>Option&lt;...&gt;</code> (inclusive a função <code>main()</code> pode retornar <code>Result&lt;(), Box&lt;dyn std::error::Error&gt;&gt;</code>!).</li>
</ul>"#,
        bad_example: r#"struct Coordenada {
    x: i32,
    y: i32,
}

fn main() {
    let p = Coordenada { x: 10, y: 20 };
    // ❌ ERRO E0277: `Coordenada` doesn't implement `Debug`
    println!("{:?}", p);
}"#,
        good_example: r#"#[derive(Debug)] // ✅ Gera automaticamente a implementação da trait Debug!
struct Coordenada {
    x: i32,
    y: i32,
}

fn main() {
    let p = Coordenada { x: 10, y: 20 };
    println!("Ponto: {:?} (x={}, y={})", p, p.x, p.y);
}"#,
    },
    FaqEntry {
        id: "err-e0425-cannot-find-value",
        category: "Erros do Compilador",
        error_code: "E0425",
        question: "E0425: cannot find value in this scope (Variável fora de escopo ou erro de digitação)",
        answer_html: r#"<p><strong>O que aconteceu:</strong> Você referenciou um nome de variável ou função que não existe no bloco atual.</p>
<ul>
  <li>Verifique se há um pequeno erro de digitação (o próprio <code>rustc</code> costuma sugerir <em>"help: a local variable with a similar name exists"</em>!).</li>
  <li>Lembre-se de que variáveis criadas dentro de um <code>if { ... }</code>, <code>for { ... }</code> ou bloco interno <code>{ ... }</code> só existem dentro daquelas chaves. Em Rust, <code>if</code> é uma <strong>expressão</strong>: você pode retornar o valor diretamente dele para uma variável externa!</li>
  <li>Se for um item de outro módulo ou crate, importe-o com <code>use ...;</code>.</li>
</ul>"#,
        bad_example: r#"fn main() {
    let nota = 85;
    if nota >= 70 {
        let status = "Aprovado";
    }
    // ❌ ERRO E0425: `status` só existia dentro das chaves do `if`!
    println!("Resultado: {}", status);
}"#,
        good_example: r#"fn main() {
    let nota = 85;
    // ✅ `if/else` em Rust é uma expressão que retorna um valor diretamente:
    let status = if nota >= 70 { "Aprovado" } else { "Em recuperação" };
    println!("Resultado: {}", status);
}"#,
    },
    FaqEntry {
        id: "err-e0061-wrong-number-of-arguments",
        category: "Erros do Compilador",
        error_code: "E0061",
        question: "E0061: this function takes N arguments but M were supplied (Quantidade de argumentos)",
        answer_html: r#"<p><strong>O que aconteceu:</strong> Em Rust, funções têm número fixo e explícito de argumentos (não existem argumentos posicionais opcionais nem sobrecarga de funções com o mesmo nome e quantidades diferentes de parâmetros).</p>
<p><strong>Como Rust resolve parâmetros opcionais de forma idiomática:</strong></p>
<ul>
  <li>Passando <code>Option&lt;T&gt;</code> (ex: <code>Some(8080)</code> ou <code>None</code>).</li>
  <li>Usando o <strong>Padrão Builder</strong> ou uma struct de configuração com <code>#[derive(Default)]</code> e sintaxe <code>..Default::default()</code>!</li>
</ul>"#,
        bad_example: r#"fn conectar(host: &str, porta: u16) {
    println!("Conectando em {}:{}", host, porta);
}

fn main() {
    // ❌ ERRO E0061: this function takes 2 arguments but 1 argument was supplied
    conectar("localhost");
}"#,
        good_example: r#"fn conectar(host: &str, porta: Option<u16>) {
    let porta_real = porta.unwrap_or(5432); // valor padrão claro!
    println!("Conectando em {}:{}", host, porta_real);
}

fn main() {
    conectar("localhost", None);
    conectar("db.interno", Some(6432));
}"#,
    },
    FaqEntry {
        id: "err-e0507-cannot-move-out-of-shared-ref",
        category: "Erros do Compilador",
        error_code: "E0507",
        question: "E0507: cannot move out of a shared reference (Tentativa de roubar posse de dado emprestado)",
        answer_html: r#"<p><strong>O que aconteceu:</strong> Você recebeu apenas um empréstimo (<code>&amp;Usuario</code> ou <code>&amp;Vec&lt;String&gt;</code>) e tentou extrair um campo não-<code>Copy</code> (como uma <code>String</code>) tomando posse dele. Se o Rust deixasse você "arrancar" o campo <code>usuario.nome</code> de dentro de uma referência emprestada, a struct original do dono ficaria com um buraco inválido na memória!</p>
<p><strong>Como resolver:</strong></p>
<ul>
  <li>Empreste o campo em vez de movê-lo (ex: <code>&amp;usuario.nome</code> ou em um <code>match</code> sobre <code>&amp;opcao</code>).</li>
  <li>Clone o campo se precisar de uma cópia própria (<code>usuario.nome.clone()</code>).</li>
  <li>Se você tem <code>&amp;mut</code> e quer retirar o valor deixando um valor vazio no lugar, use <code>std::mem::take(&amp;mut usuario.nome)</code> ou <code>opcao.take()</code>!</li>
</ul>"#,
        bad_example: r#"struct Perfil {
    apelido: String,
}

fn extrair_apelido(p: &Perfil) -> String {
    // ❌ ERRO E0507: `p` é apenas emprestado (`&Perfil`), não podemos mover `p.apelido`!
    p.apelido
}"#,
        good_example: r#"struct Perfil {
    apelido: String,
}

// ✅ Opção A (zero custo): retorna uma fatia emprestada `&str`
fn ler_apelido(p: &Perfil) -> &str {
    &p.apelido
}

// ✅ Opção B (quando precisa de uma String nova independente):
fn copiar_apelido(p: &Perfil) -> String {
    p.apelido.clone()
}

fn main() {
    let perfil = Perfil { apelido: String::from("ferris_br") };
    println!("{} | {}", ler_apelido(&perfil), copiar_apelido(&perfil));
}"#,
    },
    FaqEntry {
        id: "err-e0004-non-exhaustive-patterns",
        category: "Erros do Compilador",
        error_code: "E0004",
        question: "E0004: non-exhaustive patterns (O match esqueceu de tratar um caso possível!)",
        answer_html: r#"<p><strong>O que aconteceu:</strong> Em Rust, todo bloco <code>match</code> é <strong>exaustivo por lei</strong>: você é obrigado a cobrir 100% das variantes possíveis de um <code>enum</code>, número ou <code>Option</code>/<code>Result</code>. Essa é uma das maiores maravilhas da manutenção em Rust: quando você adiciona uma nova variante em um <code>enum</code> meses depois, o compilador mostra todos os lugares do sistema que precisam aprender a lidar com ela!</p>
<p><strong>Como resolver:</strong> Trate explicitamente as variantes faltantes, use o curinga <code>_ =&gt; ...</code> para os demais casos, ou use <code>if let Some(x) = valor { ... }</code> quando só um único caso importar.</p>"#,
        bad_example: r#"enum StatusPagamento {
    Pendente,
    Aprovado,
    Estornado,
}

fn descrever(s: StatusPagamento) -> &'static str {
    // ❌ ERRO E0004: pattern `StatusPagamento::Estornado` not covered!
    match s {
        StatusPagamento::Pendente => "Aguardando confirmação",
        StatusPagamento::Aprovado => "Liberado para envio",
    }
}"#,
        good_example: r#"enum StatusPagamento {
    Pendente,
    Aprovado,
    Estornado,
}

fn descrever(s: StatusPagamento) -> &'static str {
    // ✅ Todos os cenários possíveis estão cobertos e documentados:
    match s {
        StatusPagamento::Pendente => "Aguardando confirmação",
        StatusPagamento::Aprovado => "Liberado para envio",
        StatusPagamento::Estornado => "Valor devolvido ao cliente",
    }
}

fn main() {
    println!("{}", descrever(StatusPagamento::Estornado));
}"#,
    },

    // =========================================================================
    // CATEGORIA 5: CRATES & GUI
    // =========================================================================
    FaqEntry {
        id: "faq-qual-gui-escolher-rust",
        category: "Crates & GUI",
        error_code: "",
        question: "Qual biblioteca de interface gráfica (GUI) escolher em Rust: egui, iced, Tauri ou Slint?",
        answer_html: r#"<p>O ecossistema Rust hoje tem excelentes opções para aplicativos gráficos Desktop, e a escolha ideal depende do estilo do seu projeto:</p>
<ul>
  <li><strong><code>eframe</code> / <code>egui</code> (Modo Imediato, 100% Rust):</strong> A maneira mais rápida e divertida de colocar uma janela nativa no ar! Sem boilerplate, excelente para ferramentas de produtividade, utilitários técnicos, dashboards com gráficos ao vivo, debuggers e apps multiplataforma (roda igual no Desktop e no navegador via WebAssembly).</li>
  <li><strong><code>iced</code> (Modo Retido Reativo — Arquitetura Elm, 100% Rust):</strong> Separa Estado, Mensagem, <code>update</code> e <code>view</code>. Escala maravilhosamente bem para aplicativos desktop complexos (é o motor oficial do ambiente desktop <em>COSMIC</em> da System76!).</li>
  <li><strong><code>Tauri</code> (Frontend Web + Backend Rust):</strong> Escolha imbatível se você (ou sua equipe) já domina HTML/CSS/React/Svelte/Vue e quer criar um app Desktop/Mobile moderno com visual Web customizado, mas 10x mais leve e seguro que Electron.</li>
  <li><strong><code>Slint</code> (UI Declarativa Nativa &amp; Embarcados):</strong> Ideal quando você quer separar o design visual (arquivos <code>.slint</code>) da lógica Rust ou rodar interfaces fluidas em hardware modesto/embarcado (Raspberry Pi, painéis industriais, microcontroladores).</li>
  <li><strong>Bônus Terminal — <code>ratatui</code>:</strong> Se a sua ferramenta vive junto ao terminal ou servidores SSH, uma TUI rica costuma ser ainda mais prática que uma janela!</li>
</ul>
<p><em>Dica: na aba <strong>Crates &amp; Projetos Cargo</strong> deste curso, você pode exportar projetos completos de <code>eframe/egui</code>, <code>iced</code> e <code>ratatui</code> prontos para rodar!</em></p>"#,
        bad_example: r#"// ❌ Tentar manipular janelas Win32, X11/Wayland e Cocoa manualmente via FFI em C:
// exige milhares de linhas específicas por sistema operacional e código `unsafe`."#,
        good_example: r#"// ✅ Com `eframe` (ou `iced`), o mesmo código Rust puro abre janela nativa
// em Linux, Windows e macOS sem uma única linha de `unsafe`:
// Veja e exporte os templates "gui-eframe-tarefas" e "gui-iced-financas"
// na seção Crates & Projetos Cargo!"#,
    },
    FaqEntry {
        id: "faq-como-escolher-boas-crates",
        category: "Crates & GUI",
        error_code: "",
        question: "Como avaliar e escolher boas bibliotecas (crates) sem inflar meu projeto?",
        answer_html: r#"<p>Como a biblioteca padrão (<code>std</code>) do Rust é propositalmente enxuta e estável, usamos crates externas para tarefas específicas (HTTP, JSON, GUI, SQL). Antes de rodar <code>cargo add</code>, confira este checklist rápido:</p>
<ul>
  <li><strong>Documentação automática em <code>docs.rs</code>:</strong> Toda crate publicada no <code>crates.io</code> ganha documentação padronizada com exemplos compilados em <code>https://docs.rs/nome_da_crate</code>.</li>
  <li><strong>Ative apenas as <code>features</code> necessárias:</strong> Muitas crates grandes permitem ligar só o que você usa (ex: em vez de habilitar tudo sem precisar, escolha apenas <code>features = ["derive"]</code>).</li>
  <li><strong>Prefira os padrões consolidados da comunidade:</strong> <code>serde</code> (dados), <code>tokio</code> (async), <code>clap</code> (CLI), <code>axum</code>/<code>reqwest</code> (HTTP), <code>anyhow</code>/<code>thiserror</code> (erros), <code>rayon</code> (paralelismo), <code>tracing</code> (logs) e <code>sqlx</code> (banco).</li>
  <li><strong>Auditoria e licenças:</strong> Ferramentas como <code>cargo tree</code> mostram sua árvore de dependências e <code>cargo audit</code> verifica vulnerabilidades conhecidas.</li>
</ul>"#,
        bad_example: r#"# ❌ No Cargo.toml: adicionar dezenas de crates sobrepostas para tarefas que a `std` já faz bem
# (ex: instalar uma crate inteira só para inverter uma string ou ler um arquivo de texto!)"#,
        good_example: r#"// ✅ A biblioteca padrão `std` já é super poderosa para arquivos, coleções, threads e iteradores:
use std::fs;

fn contar_linhas_nao_vazias(caminho: &str) -> std::io::Result<usize> {
    let conteudo = fs::read_to_string(caminho)?;
    Ok(conteudo.lines().filter(|l| !l.trim().is_empty()).count())
}"#,
    },

    // =========================================================================
    // CATEGORIA 6: CARREIRA & BOAS PRÁTICAS
    // =========================================================================
    FaqEntry {
        id: "faq-zero-cost-abstractions",
        category: "Carreira & Boas Práticas",
        error_code: "",
        question: "O que significa Zero-Cost Abstractions (Abstrações de Custo Zero) em Rust?",
        answer_html: r#"<p>Cunhado por Bjarne Stroustrup e levado a sério em cada detalhe do Rust, o princípio de <strong>Abstrações de Custo Zero</strong> significa duas coisas:</p>
<ol>
  <li><em>O que você não usa, você não paga.</em></li>
  <li><em>O que você usa em alto nível compila para código de máquina tão rápido quanto se você tivesse escrito o loop baixo nível manualmente!</em></li>
</ol>
<p>O melhor exemplo são os <strong>Iteradores e Closures</strong>: encadear <code>.iter().filter(...).map(...).sum()</code> parece código funcional de altíssimo nível (como Python ou JavaScript), mas como iteradores em Rust são preguiçosos (<em>lazy</em>) e monomorfizados em compilação, o otimizador LLVM funde tudo em um único loop em registradores da CPU — frequentemente eliminando até checagens redundantes de limites de array e aplicando instruções vetoriais SIMD!</p>"#,
        bad_example: r#"// ❌ Criar vetores intermediários desnecessários a cada etapa aloca memória na Heap à toa:
fn soma_pares_dobrados_lento(nums: &[i64]) -> i64 {
    let pares: Vec<i64> = nums.iter().copied().filter(|n| n % 2 == 0).collect();
    let dobrados: Vec<i64> = pares.iter().map(|n| n * 2).collect();
    dobrados.iter().sum()
}"#,
        good_example: r#"// ✅ Zero alocações na Heap! O compilador funde tudo em um único loop nativo ultrarrápido:
fn soma_pares_dobrados_rapido(nums: &[i64]) -> i64 {
    nums.iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .map(|n| n * 2)
        .sum()
}

fn main() {
    let dados = [1, 2, 3, 4, 5, 6];
    println!("Soma: {}", soma_pares_dobrados_rapido(&dados));
}"#,
    },
    FaqEntry {
        id: "faq-clippy-rustfmt-estrutura-projeto",
        category: "Carreira & Boas Práticas",
        error_code: "",
        question: "Como escrever código Rust idiomático como um profissional (clippy, fmt, testes e módulos)?",
        answer_html: r#"<p>Um dos segredos para evoluir rápido em Rust é usar as três ferramentas oficiais que já vêm instaladas com a linguagem:</p>
<ul>
  <li><strong><code>cargo fmt</code>:</strong> Formata automaticamente todo o código do projeto seguindo o guia de estilo oficial da comunidade Rust (fim das discussões sobre indentação em revisões de código!).</li>
  <li><strong><code>cargo clippy</code>:</strong> É um mentor sênior embutido! Ele analisa seu código e ensina centenas de melhorias idiomáticas, simplificações e otimizações de performance com explicações claras.</li>
  <li><strong><code>cargo test</code>:</strong> Permite escrever testes unitários no próprio arquivo (dentro de um bloco <code>#[cfg(test)] mod tests</code>) que só são compilados durante os testes e têm zero peso no binário final!</li>
</ul>
<p>Para organizar projetos maiores: comece simples em <code>src/main.rs</code>; quando passar de ~300 linhas, extraia responsabilidades claras para módulos (ex: <code>src/models.rs</code>, <code>src/db.rs</code>, <code>src/ui.rs</code>) declarados com <code>mod</code>.</p>"#,
        bad_example: r#"// Código que funciona, mas que o `cargo clippy` gentilmente ensina a simplificar:
fn eh_vazio(lista: &Vec<i32>) -> bool {
    if lista.len() == 0 {
        return true;
    } else {
        return false;
    }
}"#,
        good_example: r#"// ✅ Idiomático, limpo, aprovado pelo `cargo clippy` e com teste integrado:
pub fn eh_vazio(lista: &[i32]) -> bool {
    lista.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecta_fatia_vazia() {
        assert!(eh_vazio(&[]));
        assert!(!eh_vazio(&[10, 20]));
    }
}"#,
    },
];
