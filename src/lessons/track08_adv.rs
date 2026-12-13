use crate::models::{Lesson, QaItem, Quiz, SyntaxItem};

pub const LESSONS: &[Lesson] = &[
    // =========================================================================
    // AULA 29 — Smart Pointers: Box, Rc, RefCell e Cow
    // =========================================================================
    Lesson {
        id: "29-smart-pointers",
        number: 29,
        track_number: 8,
        track_title: "Trilha 8: Recursos Avançados — Smart Pointers, Concorrência, Async e Macros",
        title: "Ponteiros Inteligentes: Box, Rc, RefCell e Cow",
        subtitle: "Alocação recursiva no heap, contagem de referências, mutabilidade interior e Clone-on-Write",
        level: "Avançado",
        estimated_minutes: 45,
        theory_html: r#"
<h2>O Que Torna um Ponteiro "Inteligente"?</h2>
<p>Uma referência comum (<code>&amp;T</code>) apenas aponta para dados emprestados sem possuir metadados nem responsabilidades extras. Já os <strong>Smart Pointers</strong> são structs que normalmente possuem os dados apontados e implementam duas traits mágicas da linguagem:</p>
<ul>
  <li><code>Deref</code>: permite usar o operador <code>*ponteiro</code> e aciona a <em>Deref Coercion</em> (ex: <code>&amp;Box&lt;String&gt;</code> vira <code>&amp;str</code> automaticamente!).</li>
  <li><code>Drop</code>: executa limpeza determinística (liberar memória heap, decrementar contadores, fechar descritores) no exato instante em que o ponteiro sai de escopo.</li>
</ul>

<h2>1. <code>Box&lt;T&gt;</code>: Posse Única no Heap e Tipos Recursivos</h2>
<p><code>Box&lt;T&gt;</code> aloca um valor no heap deixando apenas um ponteiro de tamanho fixo (8 bytes em 64-bit) na stack. Ele é indispensável para <strong>tipos recursivos</strong> (como árvores e ASTs), cujo tamanho seria infinito sem indireção:</p>
<pre><code>pub enum Expressao {
    Numero(i64),
    Soma(Box&lt;Expressao&gt;, Box&lt;Expressao&gt;), // Tamanho conhecido em compilação!
}</code></pre>

<h2>2. <code>Rc&lt;T&gt;</code>: Posse Compartilhada (Single-Thread)</h2>
<p>Às vezes um mesmo nó de um grafo ou configuração pertence a vários donos ao mesmo tempo. <code>std::rc::Rc&lt;T&gt;</code> (<em>Reference Counting</em>) mantém um contador de donos ativos e só desaloca o dado quando o último <code>Rc</code> sai de escopo:</p>
<pre><code>use std::rc::Rc;

let config = Rc::new(String::from("modo=producao"));
let servico_a = Rc::clone(&amp;config); // Barato! Só incrementa o contador (não clona a String!)
let servico_b = Rc::clone(&amp;config);
println!("Donos ativos: {}", Rc::strong_count(&amp;config)); // 3</code></pre>

<h2>3. Mutabilidade Interior: <code>Cell&lt;T&gt;</code> e <code>RefCell&lt;T&gt;</code></h2>
<p>Como <code>Rc&lt;T&gt;</code> permite múltiplos donos, ele só entrega referências imutáveis (<code>&amp;T</code>). E se precisarmos mutar um estado compartilhado? Usamos o padrão de <strong>Mutabilidade Interior</strong>:</p>
<ul>
  <li><code>Cell&lt;T&gt;</code>: para tipos simples (idealmente <code>Copy</code>), substitui ou lê valores inteiros com <code>.get()</code> e <code>.set(novo)</code> sem nunca emprestar referências internas (zero risco de panic!).</li>
  <li><code>RefCell&lt;T&gt;</code>: move as regras do <em>Borrow Checker</em> da compilação para o <strong>tempo de execução (runtime)</strong>!
    <ul>
      <li><code>.borrow()</code> devolve um <code>Ref&lt;T&gt;</code> (permite vários leitores simultâneos).</li>
      <li><code>.borrow_mut()</code> devolve um <code>RefMut&lt;T&gt;</code> (exige exclusividade; se já houver outro empréstimo ativo naquele instante, dispara <code>panic!</code> para impedir corrupção de memória!).</li>
    </ul>
  </li>
</ul>
<p>Combinar <strong><code>Rc&lt;RefCell&lt;T&gt;&gt;</code></strong> é o idioma clássico de Rust single-thread para múltiplos donos que podem mutar o mesmo objeto!</p>

<h2>4. <code>Cow&lt;'a, B&gt;</code>: Clone-on-Write (Aloque Só Se Precisar!)</h2>
<p>Imagine uma função que limpa espaços de um texto, mas 95% das entradas já vêm limpas. Retornar <code>String</code> forçaria alocar memória em 100% das chamadas! <code>std::borrow::Cow&lt;'a, str&gt;</code> é um enum com duas variantes:</p>
<ul>
  <li><code>Cow::Borrowed(&amp;'a str)</code>: zero alocação no heap — apenas devolve a fatia original!</li>
  <li><code>Cow::Owned(String)</code>: aloca uma nova <code>String</code> apenas quando uma modificação foi realmente necessária!</li>
</ul>
<pre><code>use std::borrow::Cow;

fn garantir_sem_espacos&lt;'a&gt;(entrada: &amp;'a str) -&gt; Cow&lt;'a, str&gt; {
    if entrada.contains(' ') {
        Cow::Owned(entrada.replace(' ', "_")) // Aloca só no caso raro
    } else {
        Cow::Borrowed(entrada) // Zero alocação!
    }
}</code></pre>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: "Rc::clone(&recurso)",
                meaning: "Incrementa a contagem de referências fortes de um Rc<T> em O(1), sem copiar os dados profundos.",
            },
            SyntaxItem {
                token: "estado.borrow_mut().push(item);",
                meaning: "Solicita empréstimo mutável exclusivo em runtime a um RefCell<T>; o guard é liberado ao fim da instrução.",
            },
            SyntaxItem {
                token: "Cow::Borrowed(fatia) / Cow::Owned(novo)",
                meaning: "Abstrai de forma transparente um dado que pode ser apenas emprestado ou recém-alocado sob demanda.",
            },
            SyntaxItem {
                token: "Box::new(valor)",
                meaning: "Move `valor` da stack para uma alocação própria no heap com ponteiro único.",
            },
        ],
        tips: &[
            "Prefira escrever `Rc::clone(&x)` em vez de `x.clone()`: ambos fazem a mesma coisa, mas `Rc::clone` deixa visualmente óbvio na revisão de código que é apenas incremento de ponteiro e não uma cópia profunda cara.",
            "Cuidado ao guardar o retorno de `refcell.borrow()` em uma variável longa `let r = c.borrow();` e chamar `c.borrow_mut()` na linha seguinte no mesmo escopo — isso causará panic `already borrowed`! Use blocos `{ ... }` curtos ou solte o guard com `drop(r);`.",
            "`Rc<T>` e `RefCell<T>` NÃO podem cruzar threads (não implementam `Send`). Para concorrência multi-thread, seus equivalentes atômicos são `Arc<T>` e `Mutex<T>` / `RwLock<T>` (próxima aula!).",
        ],
        qa: &[
            QaItem {
                question: "É possível ocorrer vazamento de memória (memory leak) usando `Rc<RefCell<T>>` em Rust seguro?",
                answer: "Sim! Se o nó A guardar um `Rc` para B e B guardar um `Rc` de volta para A, o `strong_count` nunca chegará a zero. Para quebrar ciclos (ex: ponteiro de filho para pai numa árvore), use `Rc::downgrade(&pai)` que cria um `Weak<T>` (referência fraca que não impede a desalocação).",
            },
            QaItem {
                question: "Como quem recebe um `Cow<'a, str>` lê o texto sem precisar fazer `match` toda vez?",
                answer: "`Cow<'a, str>` implementa `Deref<Target = str>` e `AsRef<str>`! Você pode usá-lo diretamente como `&str` (ex: `println!(\"{}\", meu_cow)`, `meu_cow.len()`, `&*meu_cow`).",
            },
        ],
        quiz: Quiz {
            question: "O que acontece se um programa chamar `celula.borrow_mut()` em um `RefCell<Vec<i32>>` enquanto uma variável `let leitura = celula.borrow();` ainda estiver viva no mesmo escopo?",
            options: &[
                "O código não compila, pois o Borrow Checker detecta o conflito estaticamente.",
                "A thread atual bloqueia aguardando `leitura` sair de escopo.",
                "O programa entra em `panic!` em tempo de execução (`already borrowed: BorrowMutError`) para impedir aliasing mutável ilegal.",
                "`RefCell` clona automaticamente o vetor interno para permitir a escrita.",
            ],
            correct_index: 2,
            explanation: "`RefCell<T>` verifica as regras de empréstimo dinamicamente em tempo de execução (single-thread). Violar a regra de exclusividade de `&mut T` dispara `panic!` imediatamente (ou retorna `Err` se você usar `try_borrow_mut()`).",
        },
        exercise_prompt_html: r#"
<p>Hora de combinar <strong><code>Cow&lt;'a, str&gt;</code></strong> (otimização zero-copy) com <strong><code>Rc&lt;RefCell&lt;Vec&lt;String&gt;&gt;&gt;</code></strong> (auditoria compartilhada entre serviços)!</p>
<ol>
  <li>Implemente <code>pub fn normalizar_rota&lt;'a&gt;(rota: &amp;'a str) -&gt; std::borrow::Cow&lt;'a, str&gt;</code>:
    <ul>
      <li>Se <code>rota</code> já começar com <code>'/'</code> e <strong>não</strong> contiver letras maiúsculas (<code>!rota.chars().any(|c| c.is_uppercase())</code>), retorne <code>Cow::Borrowed(rota)</code> sem alocar nada!</li>
      <li>Caso contrário, construa uma <code>String</code> em minúsculas garantindo o prefixo <code>'/'</code> (se não começar com <code>'/'</code>, adicione-o no início) e retorne <code>Cow::Owned(...)</code>.</li>
    </ul>
  </li>
  <li>Crie uma struct <code>pub struct AuditorCompartilhado</code> contendo <code>historico: Rc&lt;RefCell&lt;Vec&lt;String&gt;&gt;&gt;</code>:
    <ul>
      <li><code>pub fn novo() -&gt; Self</code>: inicia com vetor vazio.</li>
      <li><code>pub fn clonar_handle(&amp;self) -&gt; Self</code>: usa <code>Rc::clone</code> para compartilhar o <strong>mesmo</strong> histórico subjacente.</li>
      <li><code>pub fn registrar_acesso(&amp;self, servico: &amp;str, rota_bruta: &amp;str)</code>: normaliza a rota com <code>normalizar_rota</code> e empurra no <code>RefCell</code> a string <code>format!("{}:{}", servico, rota_norm)</code> (note que o método recebe <code>&amp;self</code> imutável graças à mutabilidade interior!).</li>
      <li><code>pub fn total_eventos(&amp;self) -&gt; usize</code> e <code>pub fn exportar(&amp;self) -&gt; Vec&lt;String&gt;</code> (clona o vetor atual).</li>
    </ul>
  </li>
  <li>No <code>main()</code>, crie um <code>AuditorCompartilhado::novo()</code>, crie dois handles clonados (<code>api</code> e <code>auth</code>), registre <code>("api", "/clientes")</code> e <code>("auth", "Login/OAuth")</code>, e imprima: <code>Total: {} | Eventos: {:?}</code>.</li>
</ol>
"#,
        starter_code: r#"use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

pub fn normalizar_rota<'a>(rota: &'a str) -> Cow<'a, str> {
    todo!()
}

pub struct AuditorCompartilhado {
    historico: Rc<RefCell<Vec<String>>>,
}

impl AuditorCompartilhado {
    pub fn novo() -> Self {
        todo!()
    }

    pub fn clonar_handle(&self) -> Self {
        todo!()
    }

    pub fn registrar_acesso(&self, servico: &str, rota_bruta: &str) {
        todo!()
    }

    pub fn total_eventos(&self) -> usize {
        todo!()
    }

    pub fn exportar(&self) -> Vec<String> {
        todo!()
    }
}

fn main() {
    let base = AuditorCompartilhado::novo();
    let api = base.clonar_handle();
    let auth = base.clonar_handle();

    api.registrar_acesso("api", "/clientes");
    auth.registrar_acesso("auth", "Login/OAuth");

    println!(
        "Total: {} | Eventos: {:?}",
        base.total_eventos(),
        base.exportar()
    );
}
"#,
        test_harness: r#"
#[cfg(test)]
mod __avaliador_aula29 {
    use super::*;

    #[test]
    fn testa_cow_zero_copy_quando_ja_normalizado() {
        let limpa = normalizar_rota("/status/ok");
        assert!(matches!(limpa, Cow::Borrowed("/status/ok")));

        let sem_barra = normalizar_rota("status");
        assert!(matches!(sem_barra, Cow::Owned(_)));
        assert_eq!(&*sem_barra, "/status");

        let com_maiuscula = normalizar_rota("/Admin/Painel");
        assert!(matches!(com_maiuscula, Cow::Owned(_)));
        assert_eq!(&*com_maiuscula, "/admin/painel");
    }

    #[test]
    fn testa_compartilhamento_rc_refcell() {
        let raiz = AuditorCompartilhado::novo();
        let h1 = raiz.clonar_handle();
        let h2 = raiz.clonar_handle();

        h1.registrar_acesso("pagamentos", "Pix/Enviar");
        h2.registrar_acesso("relatorios", "/extrato");

        assert_eq!(raiz.total_eventos(), 2);
        assert_eq!(
            raiz.exportar(),
            vec!["pagamentos:/pix/enviar", "relatorios:/extrato"]
        );
    }
}
"#,
        expected_stdout: &[
            "Total: 2 | Eventos: [\"api:/clientes\", \"auth:/login/oauth\"]",
        ],
        required_patterns: &[
            "Cow::Borrowed",
            "Cow::Owned",
            "Rc::clone",
            "borrow_mut()",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Em `normalizar_rota`, verifique `if rota.starts_with('/') && !rota.chars().any(|c| c.is_uppercase()) { return Cow::Borrowed(rota); }`.",
            "Para o caso `Cow::Owned`, faça `let minuscula = rota.to_lowercase(); if minuscula.starts_with('/') { Cow::Owned(minuscula) } else { Cow::Owned(format!(\"/{}\", minuscula)) }`.",
            "Em `AuditorCompartilhado`, use `Rc::new(RefCell::new(Vec::new()))`, `Rc::clone(&self.historico)`, `self.historico.borrow_mut().push(...)` e `self.historico.borrow().clone()`.",
        ],
        solution_code: r#"use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

pub fn normalizar_rota<'a>(rota: &'a str) -> Cow<'a, str> {
    if rota.starts_with('/') && !rota.chars().any(|c| c.is_uppercase()) {
        Cow::Borrowed(rota)
    } else {
        let minuscula = rota.to_lowercase();
        if minuscula.starts_with('/') {
            Cow::Owned(minuscula)
        } else {
            Cow::Owned(format!("/{}", minuscula))
        }
    }
}

pub struct AuditorCompartilhado {
    historico: Rc<RefCell<Vec<String>>>,
}

impl AuditorCompartilhado {
    pub fn novo() -> Self {
        Self {
            historico: Rc::new(RefCell::new(Vec::new())),
        }
    }

    pub fn clonar_handle(&self) -> Self {
        Self {
            historico: Rc::clone(&self.historico),
        }
    }

    pub fn registrar_acesso(&self, servico: &str, rota_bruta: &str) {
        let rota_norm = normalizar_rota(rota_bruta);
        self.historico
            .borrow_mut()
            .push(format!("{}:{}", servico, rota_norm));
    }

    pub fn total_eventos(&self) -> usize {
        self.historico.borrow().len()
    }

    pub fn exportar(&self) -> Vec<String> {
        self.historico.borrow().clone()
    }
}

fn main() {
    let base = AuditorCompartilhado::novo();
    let api = base.clonar_handle();
    let auth = base.clonar_handle();

    api.registrar_acesso("api", "/clientes");
    auth.registrar_acesso("auth", "Login/OAuth");

    println!(
        "Total: {} | Eventos: {:?}",
        base.total_eventos(),
        base.exportar()
    );
}
"#,
        solution_explanation: "`normalizar_rota` devolve `Cow::Borrowed` sem nenhuma alocação quando a rota já atende ao formato canônico, alocando `Cow::Owned` apenas quando precisa inserir `'/'` ou converter maiúsculas. `AuditorCompartilhado` encapsula `Rc<RefCell<Vec<String>>>`, permitindo que múltiplos handles mutem a mesma lista com segurança através de métodos `&self`.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 30 — Fearless Concurrency: Threads, Canais e Arc<Mutex<T>>
    // =========================================================================
    Lesson {
        id: "30-concorrencia-fearless",
        number: 30,
        track_number: 8,
        track_title: "Trilha 8: Recursos Avançados — Smart Pointers, Concorrência, Async e Macros",
        title: "Fearless Concurrency: Threads, Canais e Estado Compartilhado",
        subtitle: "thread::spawn, thread::scope, canais mpsc, Arc<Mutex<T>> e as traits Send e Sync",
        level: "Avançado",
        estimated_minutes: 45,
        theory_html: r#"
<h2>Concorrência Sem Medo (<em>Fearless Concurrency</em>)</h2>
<p>Em C, C++ ou Go, esquecer um lock ao acessar um mapa em duas threads causa uma <strong>Data Race</strong> (corrida de dados) silenciosa que corrompe memória em produção. Em Rust, as mesmas regras de Ownership e Lifetimes se estendem às threads: <strong>corridas de dados são erros de compilação</strong>!</p>

<h2>1. <code>thread::spawn</code> vs. <code>thread::scope</code></h2>
<p><code>std::thread::spawn</code> cria uma thread nativa do Sistema Operacional que pode sobreviver à função chamadora; por isso, ela exige uma closure <code>'static</code> (normalmente com <code>move</code>) e retorna um <code>JoinHandle&lt;T&gt;</code>.</p>
<p>Já <strong><code>std::thread::scope</code></strong> (introduzido no Rust 1.63) garante que todas as threads criadas dentro do escopo terminem antes de <code>scope</code> retornar — permitindo <strong>emprestar fatias e variáveis locais da stack diretamente sem <code>Arc</code> nem clonagem</strong>!</p>

<pre><code>use std::thread;

let dados = vec![10, 20, 30, 40];
let (metade_esq, metade_dir) = dados.split_at(2);

let soma_total = thread::scope(|s| {
    // Emprestamos `metade_esq` e `metade_dir` direto da stack local!
    let t1 = s.spawn(|| metade_esq.iter().sum::&lt;i32&gt;());
    let t2 = s.spawn(|| metade_dir.iter().sum::&lt;i32&gt;());
    t1.join().unwrap() + t2.join().unwrap()
});</code></pre>

<h2>2. Troca de Mensagens com Canais (<code>std::sync::mpsc</code>)</h2>
<p><code>mpsc</code> significa <em>Multiple Producer, Single Consumer</em>: você pode clonar o transmissor (<code>tx.clone()</code>) para dezenas de threads trabalhadoras enviarem resultados a um único receptor (<code>rx</code>):</p>
<pre><code>use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();
for id in 0..3 {
    let tx_worker = tx.clone();
    thread::spawn(move || {
        tx_worker.send(format!("Worker {} pronto", id)).unwrap();
    });
}
drop(tx); // Fechamos o transmissor original para o loop `for msg in rx` saber quando parar!

for msg in rx {
    println!("Recebido: {}", msg);
}</code></pre>

<h2>3. Estado Compartilhado Seguro: <code>Arc&lt;Mutex&lt;T&gt;&gt;</code> e <code>RwLock&lt;T&gt;</code></h2>
<ul>
  <li><strong><code>Arc&lt;T&gt;</code></strong> (<em>Atomic Reference Counted</em>): versão thread-safe de <code>Rc&lt;T&gt;</code> que usa instruções atômicas de hardware para contar donos entre múltiplas CPUs.</li>
  <li><strong><code>Mutex&lt;T&gt;</code></strong>: diferente de outras linguagens onde o mutex fica separado do dado, em Rust <strong>o dado vive DENTRO do <code>Mutex&lt;T&gt;</code></strong>! É impossível tocar em <code>T</code> sem antes chamar <code>.lock().unwrap()</code>, que devolve um <code>MutexGuard&lt;T&gt;</code> e destrava o lock automaticamente no <code>Drop</code> ao sair de escopo!</li>
  <li><strong><code>RwLock&lt;T&gt;</code></strong>: permite múltiplos leitores simultâneos (<code>.read()</code>) ou um escritor exclusivo (<code>.write()</code>).</li>
</ul>

<h2>4. As Marker Traits Automáticas: <code>Send</code> e <code>Sync</code></h2>
<table>
  <thead>
    <tr>
      <th>Marker Trait</th>
      <th>Significado para o Compilador</th>
      <th>Exemplos</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>Send</code></td>
      <td>É seguro <strong>transferir a posse</strong> de <code>T</code> para outra thread.</td>
      <td>Quase todos os tipos (<code>String</code>, <code>Vec</code>, <code>Arc&lt;T&gt;</code>, <code>MutexGuard</code> não!). <code>Rc&lt;T&gt;</code> <strong>NÃO</strong> é <code>Send</code>!</td>
    </tr>
    <tr>
      <td><code>Sync</code></td>
      <td>É seguro compartilhar <code>&amp;T</code> entre várias threads ao mesmo tempo (ou seja, <code>&amp;T</code> é <code>Send</code>).</td>
      <td>Tipos imutáveis, <code>Mutex&lt;T&gt;</code>, <code>AtomicUsize</code>. <code>Cell&lt;T&gt;</code> e <code>RefCell&lt;T&gt;</code> <strong>NÃO</strong> são <code>Sync</code>!</td>
    </tr>
  </tbody>
</table>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: "thread::scope(|s| { s.spawn(|| ...); })",
                meaning: "Cria threads com escopo delimitado que podem emprestar referências locais não-'static com total segurança.",
            },
            SyntaxItem {
                token: "let (tx, rx) = mpsc::channel();",
                meaning: "Cria um canal tipado com múltiplos transmissores clonáveis (`tx`) e um único consumidor (`rx`).",
            },
            SyntaxItem {
                token: "Arc::clone(&contador)",
                meaning: "Incrementa atomicamente a contagem de referências para compartilhar posse entre threads do SO.",
            },
            SyntaxItem {
                token: "*mutex.lock().unwrap() += 1;",
                meaning: "Adquire o bloqueio exclusivo do Mutex, muta o valor protegido através do MutexGuard e destrava imediatamente no ponto-e-vírgula.",
            },
        ],
        tips: &[
            "Ao usar `mpsc::channel()` com um laço `for msg in rx`, lembre-se SEMPRE de descartar o `tx` original na thread principal (`drop(tx);`) após clonar os transmissores para as threads! Enquanto restar um único `Sender` vivo, `rx` continuará bloqueado esperando novas mensagens.",
            "Mantenha a seção crítica do `Mutex` o mais curta possível: nunca faça operações lentas de I/O segurando um `MutexGuard`. Copie ou extraia o que precisa num bloco `{ let mut g = m.lock().unwrap(); ... }` para soltar o lock na hora.",
            "Por que `.lock()` retorna um `Result`? Isso protege contra *Mutex Poisoning*: se outra thread entrou em `panic!` no meio de uma escrita deixando o dado inconsistente, o Mutex fica marcado como 'envenenado'.",
        ],
        qa: &[
            QaItem {
                question: "Por que não usamos `Arc<T>` em tudo no lugar de `Rc<T>`?",
                answer: "Operações atômicas de CPU exigem sincronização de cache entre núcleos de hardware, sendo ligeiramente mais caras que incrementos inteiros simples. Rust segue a filosofia de nunca cobrar por sincronização multi-thread em código single-thread — e o compilador avisa na hora se você tentar enviar um `Rc` para outra thread!",
            },
            QaItem {
                question: "Rust previne Deadlocks (impasse entre dois Mutexes) em tempo de compilação?",
                answer: "Rust garante ausência total de Data Races (acesso de memória não sincronizado), mas Deadlocks lógicos (Thread 1 trava A e espera B; Thread 2 trava B e espera A) ainda são possíveis. Para evitá-los, adquira locks sempre na mesma ordem ou prefira canais `mpsc`.",
            },
        ],
        quiz: Quiz {
            question: "Qual combinação permite que 4 threads do sistema operacional emprestem fatias (`&[i64]`) de um `Vec<i64>` local da função atual SEM precisar clonar o vetor nem embrulhá-lo em `Arc`?",
            options: &[
                "`std::thread::spawn` sem a palavra-chave `move`.",
                "`std::thread::scope(|s| { s.spawn(...); })`, pois o escopo garante o join de todas as threads antes do `Vec` local sair de escopo.",
                "Envolver a fatia em `Rc<RefCell<&[i64]>>`.",
                "Não é possível em Rust seguro; toda thread exige dados `'static` no heap.",
            ],
            correct_index: 1,
            explanation: "`std::thread::scope` amarra o tempo de vida das threads criadas com `s.spawn(...)` ao bloco do escopo, garantindo estaticamente que todas terminem antes de as variáveis locais emprestadas serem destruídas.",
        },
        exercise_prompt_html: r#"
<p>Vamos construir um <strong>processador paralelo Map-Reduce</strong> combinando <code>thread::scope</code>, canal <code>mpsc</code> e métricas compartilhadas com <code>Arc&lt;Mutex&lt;usize&gt;&gt;</code>!</p>
<ol>
  <li>Implemente <code>pub fn soma_quadrados_paralela(dados: &amp;[i64], tamanho_bloco: usize) -&gt; (i64, usize)</code>:
    <ul>
      <li>Se <code>dados.is_empty()</code> ou <code>tamanho_bloco == 0</code>, retorne <code>(0, 0)</code>.</li>
      <li>Crie um contador compartilhado <code>blocos_processados = Arc::new(Mutex::new(0usize))</code> e um canal <code>let (tx, rx) = mpsc::channel::&lt;i64&gt;();</code>.</li>
      <li>Dentro de <code>std::thread::scope(|s| { ... })</code>, divida <code>dados</code> usando <code>dados.chunks(tamanho_bloco)</code> e, para cada fatia <code>bloco</code>:
        <ul>
          <li>Clone <code>tx</code> e <code>Arc::clone(&amp;blocos_processados)</code>.</li>
          <li>Dispare <code>s.spawn(move || { ... })</code> calculando a soma dos quadrados daquele bloco (<code>bloco.iter().map(|&amp;x| x * x).sum::&lt;i64&gt;()</code>), enviando a soma parcial pelo canal e incrementando <code>*contador.lock().unwrap() += 1</code>.</li>
        </ul>
      </li>
      <li>Faça <code>drop(tx);</code> após disparar os workers, some todos os resultados parciais vindos de <code>rx</code> e retorne <code>(soma_total, total_blocos_do_mutex)</code>.</li>
    </ul>
  </li>
  <li>No <code>main()</code>, chame <code>soma_quadrados_paralela(&amp;[1, 2, 3, 4, 5, 6], 2)</code> e imprima: <code>Soma quadrados: {} | Workers: {}</code>.</li>
</ol>
"#,
        starter_code: r#"use std::sync::{mpsc, Arc, Mutex};
use std::thread;

pub fn soma_quadrados_paralela(dados: &[i64], tamanho_bloco: usize) -> (i64, usize) {
    // Divida `dados.chunks(tamanho_bloco)` em workers com `thread::scope`,
    // envie somas parciais via `mpsc::channel` e conte workers em `Arc<Mutex<usize>>`!
    todo!()
}

fn main() {
    let (soma, workers) = soma_quadrados_paralela(&[1, 2, 3, 4, 5, 6], 2);
    println!("Soma quadrados: {} | Workers: {}", soma, workers);
}
"#,
        test_harness: r#"
#[cfg(test)]
mod __avaliador_aula30 {
    use super::*;

    #[test]
    fn testa_paralelismo_exato() {
        // 1^2 + 2^2 + 3^2 + 4^2 + 5^2 + 6^2 = 1 + 4 + 9 + 16 + 25 + 36 = 91
        let (soma, workers) = soma_quadrados_paralela(&[1, 2, 3, 4, 5, 6], 2);
        assert_eq!(soma, 91);
        assert_eq!(workers, 3);
    }

    #[test]
    fn testa_blocos_irregulares_e_vazios() {
        let (soma, workers) = soma_quadrados_paralela(&[2, 3, 4, 5, 10], 2);
        // 4 + 9 + 16 + 25 + 100 = 154 em 3 chunks ([2,3], [4,5], [10])
        assert_eq!(soma, 154);
        assert_eq!(workers, 3);

        assert_eq!(soma_quadrados_paralela(&[], 4), (0, 0));
        assert_eq!(soma_quadrados_paralela(&[1, 2], 0), (0, 0));
    }
}
"#,
        expected_stdout: &["Soma quadrados: 91 | Workers: 3"],
        required_patterns: &[
            "thread::scope",
            "mpsc::channel",
            "Arc::new",
            "Mutex::new",
            ".lock()",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Comece com `if dados.is_empty() || tamanho_bloco == 0 { return (0, 0); }`.",
            "Dentro de `thread::scope(|s| { for bloco in dados.chunks(tamanho_bloco) { let tx_w = tx.clone(); let cont = Arc::clone(&blocos_processados); s.spawn(move || { ... }); } drop(tx); })`.",
            "Depois (ou no fim) do `scope`, some os valores do canal com `let soma_total: i64 = rx.iter().sum();` e leia `*blocos_processados.lock().unwrap()`.",
        ],
        solution_code: r#"use std::sync::{mpsc, Arc, Mutex};
use std::thread;

pub fn soma_quadrados_paralela(dados: &[i64], tamanho_bloco: usize) -> (i64, usize) {
    if dados.is_empty() || tamanho_bloco == 0 {
        return (0, 0);
    }

    let blocos_processados = Arc::new(Mutex::new(0usize));
    let (tx, rx) = mpsc::channel::<i64>();

    thread::scope(|s| {
        for bloco in dados.chunks(tamanho_bloco) {
            let tx_worker = tx.clone();
            let contador = Arc::clone(&blocos_processados);
            s.spawn(move || {
                let parcial: i64 = bloco.iter().map(|&x| x * x).sum();
                tx_worker.send(parcial).unwrap();
                *contador.lock().unwrap() += 1;
            });
        }
        drop(tx);
    });

    let soma_total: i64 = rx.iter().sum();
    let total_workers = *blocos_processados.lock().unwrap();
    (soma_total, total_workers)
}

fn main() {
    let (soma, workers) = soma_quadrados_paralela(&[1, 2, 3, 4, 5, 6], 2);
    println!("Soma quadrados: {} | Workers: {}", soma, workers);
}
"#,
        solution_explanation: "Graças a `thread::scope`, cada worker empresta sua sub-fatia `bloco: &[i64]` com zero cópia de memória. Os resultados fluem sem contenção pelo canal `mpsc::channel` (fechando o `tx` original com `drop(tx)` para encerrar o iterador `rx`), enquanto `Arc<Mutex<usize>>` sincroniza com segurança a contagem de workers concluídos.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 31 — Programação Assíncrona Profunda: async/await, Future, Pin e Executor
    // =========================================================================
    Lesson {
        id: "31-async-await-futures",
        number: 31,
        track_number: 8,
        track_title: "Trilha 8: Recursos Avançados — Smart Pointers, Concorrência, Async e Macros",
        title: "Programação Assíncrona Profunda: async/await, Future e Executores",
        subtitle: "Como async fn vira máquina de estado, Poll::Ready/Pending, Pin, Waker e construção de um executor real",
        level: "Avançado",
        estimated_minutes: 50,
        theory_html: r#"
<h2>Concorrência Assíncrona vs. Threads do Sistema Operacional</h2>
<p>Uma thread nativa do SO reserva ~2 MB de stack e exige trocas de contexto no kernel. Se um servidor web abrir 50.000 conexões simultâneas que passam 99% do tempo esperando pacotes de rede ou banco de dados, 50.000 threads esgotariam a RAM. Com <strong><code>async</code> / <code>.await</code></strong>, dezenas de milhares de tarefas cooperam sobre um punhado de threads reais usando apenas <strong>algumas dezenas de bytes por tarefa</strong>!</p>

<h2>O Segredo de Rust: <code>async fn</code> Vira uma Máquina de Estado Lazy!</h2>
<p>Diferente de JavaScript ou C#, em Rust:</p>
<ol>
  <li><strong>A biblioteca padrão define a trait <code>Future</code>, mas NÃO embute um runtime pesado</strong> — você escolhe o executor ideal (<code>tokio</code> para servidores, <code>embassy</code> para microcontroladores sem sistema operacional!).</li>
  <li><strong>Futures em Rust são 100% <em>lazy</em></strong>: chamar <code>let f = buscar_dados();</code> <strong>não executa nenhuma linha</strong> do corpo da função! Ela apenas retorna uma máquina de estado (<code>enum</code> gerada pelo compilador) esperando ser sondada (<em>polled</em>) por um executor ou <code>.await</code>.</li>
</ol>

<pre><code>pub trait Future {
    type Output;
    fn poll(self: Pin&lt;&amp;mut Self&gt;, cx: &amp;mut Context&lt;'_&gt;) -&gt; Poll&lt;Self::Output&gt;;
}

pub enum Poll&lt;T&gt; {
    Ready(T),   // Tarefa concluída com o valor final!
    Pending,    // Ainda aguardando I/O; o Waker dentro de `cx` avisará quando tentar de novo!
}</code></pre>

<h2>Por Que <code>Pin&lt;&amp;mut Self&gt;</code> e <code>Waker</code> Existem?</h2>
<ul>
  <li><strong>Por que <code>Pin</code>?</strong> Quando uma <code>async fn</code> cria uma variável local <code>let buf = [0u8; 64];</code> e faz uma referência <code>let fatia = &amp;buf[..];</code> que atravessa um ponto de pausa <code>.await</code>, a máquina de estado gerada pelo compilador guarda tanto <code>buf</code> quanto um ponteiro interno para <code>buf</code> (struct auto-referencial!). Se essa struct fosse movida de endereço na memória entre dois <code>poll</code>s, o ponteiro interno ficaria inválido. <code>Pin</code> é o contrato de tipos que garante que a Future <strong>não mudará mais de endereço na memória</strong> após começar a ser sondada!</li>
  <li><strong>Por que <code>Waker</code>?</strong> Para não desperdiçar 100% de CPU perguntando "já acabou?" num loop infinito! Quando uma Future retorna <code>Poll::Pending</code>, ela registra o <code>cx.waker().clone()</code> junto ao epoll/timer do SO; quando o dado chega, o evento chama <code>waker.wake()</code> para recolocar aquela tarefa na fila do executor!</li>
</ul>

<h2>Anatomia de um Mini-Executor <code>block_on</code> em <code>std</code> Pura</h2>
<p>Para desmistificar qualquer "mágica", veja que podemos construir um executor real para rodar qualquer <code>async fn</code> usando apenas a biblioteca padrão do Rust:</p>
<pre><code>use std::future::Future;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

fn criar_waker_simples() -&gt; Waker {
    fn noop(_: *const ()) {}
    fn clone(p: *const ()) -&gt; RawWaker { RawWaker::new(p, &amp;VTABLE) }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    // SAFETY: todas as funções da vtable são no-op puras sem estado nem desreferência de ponteiro.
    unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &amp;VTABLE)) }
}

pub fn block_on&lt;F: Future&gt;(fut: F) -&gt; F::Output {
    let waker = criar_waker_simples();
    let mut cx = Context::from_waker(&amp;waker);
    let mut fut_fixada = Box::pin(fut); // Fixa a máquina de estado no heap (Pin&lt;Box&lt;F&gt;&gt;)
    loop {
        match fut_fixada.as_mut().poll(&amp;mut cx) {
            Poll::Ready(resultado) =&gt; return resultado,
            Poll::Pending =&gt; std::thread::yield_now(),
        }
    }
}</code></pre>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: "async fn calcular(x: i64) -> i64",
                meaning: "Açúcar sintático para `fn calcular(x: i64) -> impl Future<Output = i64>` gerando uma máquina de estado.",
            },
            SyntaxItem {
                token: "let v = etapa().await;",
                meaning: "Sonda a sub-future; se retornar Pending, suspende a função atual cedendo controle ao executor até ficar Ready(v).",
            },
            SyntaxItem {
                token: "Pin<&mut Self>",
                meaning: "Garante em nível de tipos que o valor apontado permanece fixo no mesmo endereço de memória.",
            },
            SyntaxItem {
                token: "Poll::Pending / Poll::Ready(val)",
                meaning: "Resultado não-bloqueante de um passo da máquina de estado assíncrona.",
            },
        ],
        tips: &[
            "Nunca chame operações bloqueantes pesadas de thread (`std::thread::sleep`, leitura síncrona gigante de disco) dentro de uma tarefa `async` num servidor real: isso trava a thread trabalhadora do executor e congela todas as outras tarefas agendadas nela!",
            "Lembre-se: escrever `minha_funcao_async();` sem `.await` não faz nada! O compilador Rust emite um aviso amigável: `futures do nothing unless you .await or poll them`.",
            "Não segure um `std::sync::MutexGuard` através de um ponto `.await` (`let g = m.lock().unwrap(); algo().await;`): isso pode travar a própria thread do executor! Solte o guard antes do `.await` ou use o Mutex assíncrono do runtime.",
        ],
        qa: &[
            QaItem {
                question: "Por que Rust não incluiu um runtime async padrão dentro da `std` como Go ou JavaScript?",
                answer: "Porque um único runtime não serve para todos os domínios de sistemas! Um servidor HTTP de alta vazão quer work-stealing multi-thread com epoll/io_uring (`tokio`), enquanto um firmware embarcado num chip ARM de 32 KB de RAM precisa de um executor `no_std` baseado em interrupções de hardware (`embassy`), ambos usando a mesmíssima sintaxe `async/.await`!",
            },
            QaItem {
                question: "Toda `async fn` aloca memória no heap como uma Promise em JS?",
                answer: "Não! Uma `async fn` em Rust compila para um `enum` de tamanho fixo conhecido em compilação (igual a qualquer struct comum). Quando uma `async fn` aguarda outra com `.await`, a sub-future fica embutida diretamente dentro da máquina de estado pai, com zero alocações extras por `.await`!",
            },
        ],
        quiz: Quiz {
            question: "O que acontece imediatamente na linha `let tarefa = processar_pagamento(150);` onde `async fn processar_pagamento(valor: u64) -> bool`?",
            options: &[
                "Uma nova thread do sistema operacional é iniciada em segundo plano executando a função.",
                "O código até o primeiro `.await` dentro de `processar_pagamento` é executado imediatamente na thread atual.",
                "Nenhuma linha do corpo de `processar_pagamento` é executada ainda; apenas a máquina de estado `Future` é construída, aguardando `.await` ou `poll`.",
                "A thread atual bloqueia até `processar_pagamento` retornar `true` ou `false`.",
            ],
            correct_index: 2,
            explanation: "Em Rust, Futures são estritamente preguiçosas (lazy): diferente de JS (onde criar uma Promise já dispara o corpo até o primeiro `await`), em Rust nada dentro de uma `async fn` roda até que um executor sonde (`poll`) a Future.",
        },
        exercise_prompt_html: r#"
<p>Você vai implementar uma <code>Future</code> manual com suspensão cooperativa real (<code>Poll::Pending</code> &rarr; <code>Poll::Ready</code>), um mini-executor <code>block_on</code> em <code>std</code> pura e um pipeline de <code>async fn</code>!</p>
<ol>
  <li>Implemente a trait <code>Future</code> (com <code>type Output = ();</code>) para a struct <code>pub struct CederVez { ja_cedeu: bool }</code>:
    <ul>
      <li>Na primeira vez que <code>poll</code> for chamado (<code>!self.ja_cedeu</code>), marque <code>self.ja_cedeu = true</code>, notifique o waker com <code>cx.waker().wake_by_ref()</code> e retorne <code>Poll::Pending</code>!</li>
      <li>Na segunda chamada, retorne <code>Poll::Ready(())</code>.</li>
    </ul>
  </li>
  <li>Implemente o mini-executor <code>pub fn block_on&lt;F: Future&gt;(fut: F) -&gt; (F::Output, usize)</code> usando o helper <code>criar_waker_contador</code> já fornecido no código inicial:
    <ul>
      <li>Fixe a future com <code>let mut fut = Box::pin(fut);</code> e crie <code>let mut cx = Context::from_waker(&amp;waker);</code>.</li>
      <li>Em um <code>loop</code>, chame <code>fut.as_mut().poll(&amp;mut cx)</code>: quando retornar <code>Poll::Ready(valor)</code>, retorne a tupla <code>(valor, despertares.load(Ordering::SeqCst))</code>! Se retornar <code>Poll::Pending</code>, continue o laço.</li>
    </ul>
  </li>
  <li>Implemente duas funções assíncronas reais:
    <ul>
      <li><code>pub async fn buscar_cotacao(moeda: &amp;str) -&gt; i64</code>: aguarda <code>CederVez::nova().await</code> e retorna <code>500</code> se <code>moeda == "USD"</code>, <code>550</code> se <code>moeda == "EUR"</code>, ou <code>100</code> para qualquer outra.</li>
      <li><code>pub async fn converter_carteira(qtd_usd: i64, qtd_eur: i64) -&gt; i64</code>: busca as cotações de <code>"USD"</code> e <code>"EUR"</code> usando <code>.await</code> e retorna <code>qtd_usd * cot_usd + qtd_eur * cot_eur</code>.</li>
    </ul>
  </li>
  <li>No <code>main()</code>, execute <code>let (total, wakes) = block_on(converter_carteira(10, 4));</code> e imprima: <code>Total centavos: {} | Wakes: {}</code>.</li>
</ol>
"#,
        starter_code: r#"use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

/// Cria um Waker real que incrementa um contador atômico toda vez que `wake` ou `wake_by_ref` é chamado!
fn criar_waker_contador() -> (Waker, Arc<AtomicUsize>) {
    let contador = Arc::new(AtomicUsize::new(0));
    unsafe fn clone_raw(ptr: *const ()) -> RawWaker {
        Arc::increment_strong_count(ptr as *const AtomicUsize);
        RawWaker::new(ptr, &VTABLE)
    }
    unsafe fn wake_raw(ptr: *const ()) {
        let arc = Arc::from_raw(ptr as *const AtomicUsize);
        arc.fetch_add(1, Ordering::SeqCst);
    }
    unsafe fn wake_by_ref_raw(ptr: *const ()) {
        let arc = &*(ptr as *const AtomicUsize);
        arc.fetch_add(1, Ordering::SeqCst);
    }
    unsafe fn drop_raw(ptr: *const ()) {
        drop(Arc::from_raw(ptr as *const AtomicUsize));
    }
    static VTABLE: RawWakerVTable =
        RawWakerVTable::new(clone_raw, wake_raw, wake_by_ref_raw, drop_raw);

    let ptr = Arc::into_raw(Arc::clone(&contador)) as *const ();
    let waker = unsafe { Waker::from_raw(RawWaker::new(ptr, &VTABLE)) };
    (waker, contador)
}

pub struct CederVez {
    ja_cedeu: bool,
}

impl CederVez {
    pub fn nova() -> Self {
        Self { ja_cedeu: false }
    }
}

impl Future for CederVez {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // Na 1a vez: marque ja_cedeu = true, chame cx.waker().wake_by_ref() e retorne Poll::Pending.
        // Na 2a vez: retorne Poll::Ready(()).
        todo!()
    }
}

pub fn block_on<F: Future>(fut: F) -> (F::Output, usize) {
    let (waker, despertares) = criar_waker_contador();
    // Fixe `fut` com Box::pin, crie Context::from_waker e faça o loop de poll!
    todo!()
}

pub async fn buscar_cotacao(moeda: &str) -> i64 {
    todo!()
}

pub async fn converter_carteira(qtd_usd: i64, qtd_eur: i64) -> i64 {
    todo!()
}

fn main() {
    let (total, wakes) = block_on(converter_carteira(10, 4));
    println!("Total centavos: {} | Wakes: {}", total, wakes);
}
"#,
        test_harness: r#"
#[cfg(test)]
mod __avaliador_aula31 {
    use super::*;

    #[test]
    fn testa_ceder_vez_suspende_uma_vez() {
        let (res, wakes) = block_on(CederVez::nova());
        assert_eq!(res, ());
        assert_eq!(wakes, 1);
    }

    #[test]
    fn testa_pipeline_async_await_real() {
        // 10 * 500 + 4 * 550 = 5000 + 2200 = 7200, com 2 chamadas a CederVez (2 wakes)
        let (total, wakes) = block_on(converter_carteira(10, 4));
        assert_eq!(total, 7200);
        assert_eq!(wakes, 2);

        let (outra, wakes_outra) = block_on(buscar_cotacao("BRL"));
        assert_eq!(outra, 100);
        assert_eq!(wakes_outra, 1);
    }
}
"#,
        expected_stdout: &["Total centavos: 7200 | Wakes: 2"],
        required_patterns: &[
            "Poll::Pending",
            "Poll::Ready",
            "Box::pin",
            "async fn",
            ".await",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Em `Future for CederVez`: `if !self.ja_cedeu { self.ja_cedeu = true; cx.waker().wake_by_ref(); Poll::Pending } else { Poll::Ready(()) }`.",
            "Em `block_on`: `let mut cx = Context::from_waker(&waker); let mut fut = Box::pin(fut); loop { match fut.as_mut().poll(&mut cx) { Poll::Ready(val) => return (val, despertares.load(Ordering::SeqCst)), Poll::Pending => {} } }`.",
            "Em `buscar_cotacao`, chame `CederVez::nova().await;` e faça um `match moeda { \"USD\" => 500, \"EUR\" => 550, _ => 100 }`. Em `converter_carteira`, aguarde ambas com `.await`!",
        ],
        solution_code: r#"use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

fn criar_waker_contador() -> (Waker, Arc<AtomicUsize>) {
    let contador = Arc::new(AtomicUsize::new(0));
    unsafe fn clone_raw(ptr: *const ()) -> RawWaker {
        Arc::increment_strong_count(ptr as *const AtomicUsize);
        RawWaker::new(ptr, &VTABLE)
    }
    unsafe fn wake_raw(ptr: *const ()) {
        let arc = Arc::from_raw(ptr as *const AtomicUsize);
        arc.fetch_add(1, Ordering::SeqCst);
    }
    unsafe fn wake_by_ref_raw(ptr: *const ()) {
        let arc = &*(ptr as *const AtomicUsize);
        arc.fetch_add(1, Ordering::SeqCst);
    }
    unsafe fn drop_raw(ptr: *const ()) {
        drop(Arc::from_raw(ptr as *const AtomicUsize));
    }
    static VTABLE: RawWakerVTable =
        RawWakerVTable::new(clone_raw, wake_raw, wake_by_ref_raw, drop_raw);

    let ptr = Arc::into_raw(Arc::clone(&contador)) as *const ();
    let waker = unsafe { Waker::from_raw(RawWaker::new(ptr, &VTABLE)) };
    (waker, contador)
}

pub struct CederVez {
    ja_cedeu: bool,
}

impl CederVez {
    pub fn nova() -> Self {
        Self { ja_cedeu: false }
    }
}

impl Future for CederVez {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if !self.ja_cedeu {
            self.ja_cedeu = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    }
}

pub fn block_on<F: Future>(fut: F) -> (F::Output, usize) {
    let (waker, despertares) = criar_waker_contador();
    let mut cx = Context::from_waker(&waker);
    let mut fut = Box::pin(fut);

    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(saida) => return (saida, despertares.load(Ordering::SeqCst)),
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

pub async fn buscar_cotacao(moeda: &str) -> i64 {
    CederVez::nova().await;
    match moeda {
        "USD" => 500,
        "EUR" => 550,
        _ => 100,
    }
}

pub async fn converter_carteira(qtd_usd: i64, qtd_eur: i64) -> i64 {
    let usd = buscar_cotacao("USD").await;
    let eur = buscar_cotacao("EUR").await;
    qtd_usd * usd + qtd_eur * eur
}

fn main() {
    let (total, wakes) = block_on(converter_carteira(10, 4));
    println!("Total centavos: {} | Wakes: {}", total, wakes);
}
"#,
        solution_explanation: "Construímos todas as engrenagens do modelo assíncrono de Rust sem dependências externas: `CederVez` demonstra como uma folha de I/O suspende a máquina de estado retornando `Poll::Pending` e sinalizando o `Waker`, `Box::pin` garante o contrato de `Pin` para a máquina de estado gerada por `converter_carteira`, e `block_on` conduz a sondagem até `Poll::Ready`.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 32 — Metaprogramação com Macros, unsafe Responsável e FFI
    // =========================================================================
    Lesson {
        id: "32-macros-unsafe-ffi",
        number: 32,
        track_number: 8,
        track_title: "Trilha 8: Recursos Avançados — Smart Pointers, Concorrência, Async e Macros",
        title: "Metaprogramação com Macros, Unsafe Responsável e FFI",
        subtitle: "macro_rules!, visão geral de Procedural Macros, os 5 superpoderes do unsafe e extern \"C\"",
        level: "Avançado",
        estimated_minutes: 45,
        theory_html: r#"
<h2>Metaprogramação: Código que Escreve Código em Compilação</h2>
<p>Funções em Rust exigem número fixo de argumentos e tipos concretos ou genéricos homogêneos. Como então <code>vec![1, 2, 3]</code> ou <code>println!("Olá {} {}", nome, idade)</code> aceitam qualquer quantidade de argumentos e verificam tipos em tempo de compilação? Através de <strong>Macros</strong>!</p>

<h3>1. Macros Declarativas (<code>macro_rules!</code>)</h3>
<p>Funcionam como um <code>match</code> estrutural sobre a árvore sintática do código-fonte antes da checagem de tipos, usando <strong>designadores de fragmento</strong> (<code>$x:expr</code> para expressões, <code>$id:ident</code> para identificadores, <code>$t:ty</code> para tipos) e <strong>repetições</strong> (<code>$( ... ),*</code> para zero ou mais itens separados por vírgula):</p>

<pre><code>macro_rules! conjunto {
    // Braço 1: chamada vazia `conjunto![]`
    () =&gt; {
        ::std::collections::BTreeSet::new()
    };
    // Braço 2: um ou mais itens `conjunto![10, 20, 30]` (com vírgula final opcional `$(,)?`)
    ( $( $elem:expr ),+ $(,)? ) =&gt; {{
        let mut temp = ::std::collections::BTreeSet::new();
        $(
            temp.insert($elem);
        )+
        temp
    }};
}</code></pre>

<blockquote>
  <strong>Higiene de Macros:</strong> Diferente do perigoso <code>#define</code> do C (que faz mera colagem textual e captura variáveis por acidente), <code>macro_rules!</code> em Rust é <em>higiênica</em>: a variável interna <code>temp</code> acima jamais colide com uma variável <code>temp</code> que exista no código de quem chamou a macro!
</blockquote>

<h3>2. Procedural Macros (Visão Geral)</h3>
<p>Quando casamento de padrões não basta, Rust permite escrever plugins do compilador em crates dedicadas (<code>proc-macro = true</code>) que recebem um <code>TokenStream</code> e devolvem novo código Rust gerado:</p>
<ul>
  <li><strong>Derive Macros</strong>: <code>#[derive(Serialize, Deserialize, Parser)]</code> (usadas por Serde e Clap!).</li>
  <li><strong>Attribute Macros</strong>: <code>#[tokio::main]</code> ou <code>#[get("/usuarios")]</code>.</li>
  <li><strong>Function-like Macros</strong>: <code>sqlx::query!("SELECT id FROM users")</code> (valida seu SQL no banco em tempo de compilação!).</li>
</ul>

<h2>Os 5 Superpoderes do <code>unsafe</code> Responsável</h2>
<p>O compilador é conservador: existem operações de baixo nível (drivers de hardware, alocadores, chamadas ao SO, dividir um slice mutável em duas partes disjuntas) que são 100% seguras se certas invariantes forem respeitadas, mas que o analisador estático não consegue provar sozinho. Um bloco <code>unsafe { ... }</code> <strong>NÃO desliga o Borrow Checker</strong>! Ele apenas habilita exatamente 5 ações:</p>
<ol>
  <li>Desreferenciar um ponteiro bruto (<code>*const T</code> ou <code>*mut T</code>).</li>
  <li>Chamar uma função ou método <code>unsafe fn</code> (incluindo funções externas C).</li>
  <li>Acessar ou modificar uma variável <code>static mut</code>.</li>
  <li>Implementar uma <code>unsafe trait</code> (como <code>Send</code> ou <code>Sync</code> manualmente).</li>
  <li>Acessar campos de uma <code>union</code> estilo C.</li>
</ol>

<p><strong>A Regra de Ouro da Comunidade Rust:</strong> encapsule blocos <code>unsafe</code> minúsculos dentro de uma função pública <strong>segura</strong> que valide todas as pré-condições antes, e sempre escreva um comentário <code>// SAFETY: ...</code> explicando por que todas as invariantes de memória estão garantidas!</p>

<h2>FFI (<em>Foreign Function Interface</em>) com <code>extern "C"</code></h2>
<p>Rust fala a ABI nativa de C com zero overhead — permitindo tanto chamar bibliotecas C do sistema quanto exportar funções Rust para Python, Node.js, C# ou Swift:</p>
<pre><code>// 1. Chamando uma função da libc padrão:
extern "C" {
    fn abs(input: i32) -&gt; i32;
}

// 2. Exportando uma struct e função Rust com layout compatível com C:
#[repr(C)]
pub struct PontoC {
    pub x: f64,
    pub y: f64,
}

#[no_mangle]
pub extern "C" fn distancia_manhattan(p: PontoC) -&gt; f64 {
    p.x.abs() + p.y.abs()
}</code></pre>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: "$( $k:expr => $v:expr ),* $(,)?",
                meaning: "Padrão de repetição em macro_rules! casando zero ou mais pares `chave => valor` com vírgula final opcional.",
            },
            SyntaxItem {
                token: "*const T / *mut T",
                meaning: "Ponteiros brutos (raw pointers): criar um ponteiro bruto é seguro, mas desreferenciá-lo exige um bloco `unsafe`.",
            },
            SyntaxItem {
                token: "// SAFETY: i < len e j < len e i != j",
                meaning: "Convenção obrigatória documentando a prova humana das invariantes antes de cada bloco `unsafe`.",
            },
            SyntaxItem {
                token: "#[no_mangle] pub extern \"C\" fn ...",
                meaning: "Exporta função com a convenção de chamada C e preserva o nome exato do símbolo no binário compilado.",
            },
        ],
        tips: &[
            "Em macros que expandem para múltiplas instruções e retornam um valor, use chaves duplas `=> {{ let mut m = ...; m }};`: a chave externa delimita o braço da macro, e a chave interna cria uma expressão de bloco higiênica!",
            "Use a ferramenta `cargo expand` em projetos reais para inspecionar exatamente o código Rust que suas macros e `#[derive(...)]` estão gerando, e `cargo +nightly miri test` para detectar qualquer Undefined Behavior dentro de blocos `unsafe`!",
            "Nunca crie duas referências `&mut T` apontando para o mesmo endereço ao mesmo tempo, mesmo dentro de `unsafe` — isso é Undefined Behavior imediato. Ao manipular elementos no mesmo buffer em baixo nível, opere via ponteiros brutos (`as_mut_ptr()`, `std::ptr::swap`).",
        ],
        qa: &[
            QaItem {
                question: "Dentro de um bloco `unsafe { ... }`, posso emprestar uma variável comum como `&mut x` enquanto existe um `&x` vivo?",
                answer: "Não! `unsafe` NÃO desativa o Borrow Checker para referências normais (`&T` e `&mut T`). Todas as verificações normais de Rust continuam ativas; apenas os 5 superpoderes específicos (como operar em raw pointers `*mut T`) são liberados.",
            },
            QaItem {
                question: "Quando devo escrever uma macro `macro_rules!` em vez de uma função genérica?",
                answer: "Sempre prefira funções genéricas e traits quando possível (melhores mensagens de erro e documentação). Use `macro_rules!` quando precisar de aridade variável (0, 1, N argumentos como `vec![]` ou `mapa!{}`), DSLs declarativas (`chave => valor`) ou eliminação de código repetitivo entre tipos sem trait comum.",
            },
        ],
        quiz: Quiz {
            question: "Qual das operações abaixo NÃO exige um bloco `unsafe` em Rust?",
            options: &[
                "Criar um ponteiro bruto a partir de uma referência válida, como `let ptr: *const i32 = &valor;`.",
                "Desreferenciar um ponteiro bruto com `let lido = *ptr;`.",
                "Chamar uma função declarada dentro de um bloco `extern \"C\" { ... }`.",
                "Modificar uma variável global declarada como `static mut CONTADOR: u32 = 0;`.",
            ],
            correct_index: 0,
            explanation: "Criar ponteiros brutos (`*const T` ou `*mut T`) em Rust é 100% seguro, pois um ponteiro parado não viola nenhuma garantia de memória. Apenas *desreferenciar* o ponteiro bruto (ou passar para uma `unsafe fn` como `ptr::swap`) exige um bloco `unsafe`.",
        },
        exercise_prompt_html: r#"
<p>Vamos exercitar <strong>metaprogramação declarativa</strong> e uma <strong>abstração segura encapsulando <code>unsafe</code></strong>!</p>
<ol>
  <li>Escreva uma macro declarativa <code>macro_rules! mapa_str</code> que cria um <code>std::collections::BTreeMap&lt;String, String&gt;</code>:
    <ul>
      <li>Chamada vazia <code>mapa_str!()</code> (ou <code>mapa_str!{}</code>): retorna um <code>BTreeMap::new()</code> vazio.</li>
      <li>Chamada com pares <code>mapa_str!("host" =&gt; "localhost", "porta" =&gt; "8080")</code> (aceitando vírgula final opcional <code>$(,)?</code>): converte cada chave e valor com <code>String::from(...)</code> (ou <code>.to_string()</code>) e insere no <code>BTreeMap</code>.</li>
    </ul>
  </li>
  <li>Implemente a função pública segura <code>pub fn trocar_posicoes&lt;T&gt;(fatia: &amp;mut [T], i: usize, j: usize) -&gt; bool</code>:
    <ul>
      <li>Verifique os limites: se <code>i &gt;= fatia.len() || j &gt;= fatia.len()</code>, retorne <code>false</code> imediatamente (garantindo segurança total para qualquer entrada!).</li>
      <li>Se <code>i != j</code>, obtenha o ponteiro base <code>let ptr = fatia.as_mut_ptr();</code> e, dentro de um bloco <code>unsafe</code> precedido por um comentário <code>// SAFETY:</code>, use <code>std::ptr::swap(ptr.add(i), ptr.add(j))</code> para trocar os dois elementos diretamente em memória.</li>
      <li>Retorne <code>true</code>.</li>
    </ul>
  </li>
  <li>No <code>main()</code>:
    <ul>
      <li>Crie <code>let cfg = mapa_str!("modo" =&gt; "turbo", "regiao" =&gt; "br-sul",);</code></li>
      <li>Crie <code>let mut Ordem = vec!["C", "B", "A"];</code> (ou <code>let mut ordem = vec!["C", "B", "A"];</code>), chame <code>trocar_posicoes(&amp;mut ordem, 0, 2)</code> e imprima: <code>Cfg: {:?} | Ordem: {:?}</code>.</li>
    </ul>
  </li>
</ol>
"#,
        starter_code: r#"use std::collections::BTreeMap;

macro_rules! mapa_str {
    // Implemente o caso vazio () e o caso com repetição $( $k:expr => $v:expr ),+ $(,)?
}

pub fn trocar_posicoes<T>(fatia: &mut [T], i: usize, j: usize) -> bool {
    // Valide os índices `i` e `j`, documente `// SAFETY:` e use `unsafe { std::ptr::swap(...) }`
    todo!()
}

fn main() {
    let cfg: BTreeMap<String, String> = mapa_str!(
        "modo" => "turbo",
        "regiao" => "br-sul",
    );
    let mut ordem = vec!["C", "B", "A"];
    let ok = trocar_posicoes(&mut ordem, 0, 2);
    assert!(ok);
    println!("Cfg: {:?} | Ordem: {:?}", cfg, ordem);
}
"#,
        test_harness: r#"
#[cfg(test)]
mod __avaliador_aula32 {
    use super::*;

    #[test]
    fn testa_macro_mapa_str_vazia_e_populada() {
        let vazio: BTreeMap<String, String> = mapa_str!();
        assert!(vazio.is_empty());

        let m = mapa_str!("a" => "1", "b" => "2");
        assert_eq!(m.len(), 2);
        assert_eq!(m.get("a").map(String::as_str), Some("1"));
        assert_eq!(m.get("b").map(String::as_str), Some("2"));
    }

    #[test]
    fn testa_trocar_posicoes_seguro_e_limites() {
        let mut nums = vec![10, 20, 30, 40];
        assert!(trocar_posicoes(&mut nums, 1, 3));
        assert_eq!(nums, vec![10, 40, 30, 20]);

        // Mesmo índice não deve corromper nada:
        assert!(trocar_posicoes(&mut nums, 2, 2));
        assert_eq!(nums, vec![10, 40, 30, 20]);

        // Fora de faixa deve retornar false sem entrar no unsafe:
        assert!(!trocar_posicoes(&mut nums, 0, 99));
        assert!(!trocar_posicoes(&mut ([] as [i32; 0]), 0, 0));
    }
}
"#,
        expected_stdout: &[
            "Cfg: {\"modo\": \"turbo\", \"regiao\": \"br-sul\"} | Ordem: [\"A\", \"B\", \"C\"]",
        ],
        required_patterns: &[
            "macro_rules! mapa_str",
            "// SAFETY:",
            "unsafe",
            "ptr::swap",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Em `macro_rules! mapa_str`, o 1º braço é `() => { ::std::collections::BTreeMap::<String, String>::new() };` e o 2º braço é `( $( $k:expr => $v:expr ),+ $(,)? ) => {{ let mut m = ::std::collections::BTreeMap::new(); $( m.insert(($k).to_string(), ($v).to_string()); )+ m }};`.",
            "Em `trocar_posicoes`, valide primeiro `if i >= fatia.len() || j >= fatia.len() { return false; }`.",
            "Se `i != j`, escreva `let ptr = fatia.as_mut_ptr(); // SAFETY: i e j estao dentro dos limites validados de fatia e sao distintos.\n unsafe { std::ptr::swap(ptr.add(i), ptr.add(j)); }`.",
        ],
        solution_code: r#"use std::collections::BTreeMap;

macro_rules! mapa_str {
    () => {
        ::std::collections::BTreeMap::<String, String>::new()
    };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut mapa = ::std::collections::BTreeMap::<String, String>::new();
        $(
            mapa.insert(($k).to_string(), ($v).to_string());
        )+
        mapa
    }};
}

pub fn trocar_posicoes<T>(fatia: &mut [T], i: usize, j: usize) -> bool {
    if i >= fatia.len() || j >= fatia.len() {
        return false;
    }
    if i != j {
        let ptr = fatia.as_mut_ptr();
        // SAFETY: `i` e `j` foram verificados contra `fatia.len()`, portanto `ptr.add(i)` e
        // `ptr.add(j)` apontam para elementos válidos, alinhados e distintos dentro da mesma alocação.
        unsafe {
            std::ptr::swap(ptr.add(i), ptr.add(j));
        }
    }
    true
}

fn main() {
    let cfg: BTreeMap<String, String> = mapa_str!(
        "modo" => "turbo",
        "regiao" => "br-sul",
    );
    let mut ordem = vec!["C", "B", "A"];
    let ok = trocar_posicoes(&mut ordem, 0, 2);
    assert!(ok);
    println!("Cfg: {:?} | Ordem: {:?}", cfg, ordem);
}
"#,
        solution_explanation: "A macro `mapa_str!` usa repetição higiênica `$( $k:expr => $v:expr ),+ $(,)?` para oferecer uma DSL expressiva em tempo de compilação. Já `trocar_posicoes` ilustra o padrão ouro de Rust de sistemas: validar todas as invariantes na fronteira segura e isolar uma operação `unsafe` mínima e documentada com `// SAFETY:`.",
        related_project_id: None,
    },
];
