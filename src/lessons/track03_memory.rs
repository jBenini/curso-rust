use crate::models::{Lesson, QaItem, Quiz, SyntaxItem};

pub const LESSONS: &[Lesson] = &[
    // =========================================================================
    // AULA 09 — STACK VS. HEAP E GERENCIAMENTO DE MEMÓRIA SEM GC
    // =========================================================================
    Lesson {
        id: "09-stack-vs-heap",
        number: 9,
        track_number: 3,
        track_title: "Trilha 3: O Coração do Rust — Memória, Ownership e Borrowing",
        title: "Como a Memória RAM Funciona: Stack vs. Heap",
        subtitle: "Pilha ultrarrápida, alocação dinâmica na Heap, ponteiros e liberação determinística (Drop)",
        level: "Intermediário",
        estimated_minutes: 40,
        theory_html: r###"
<h3>Bem-vindo ao Coração do Rust!</h3>
<p>Chegamos ao capítulo mais famoso e transformador da sua jornada. A partir de agora você vai enxergar o que acontece <em>por baixo do capô</em> do computador de uma forma que muitos programadores passam anos sem entender. Dominar esta trilha não vai apenas tornar você fluente em Rust — vai transformar sua visão sobre como todo software funciona!</p>

<p>Nas aulas anteriores dissemos que variáveis são "caixas na Memória RAM". Agora vamos abrir a tampa da RAM: quando seu programa está rodando, a memória disponível para ele é dividida em duas regiões com personalidades completamente diferentes: a <strong>Stack</strong> (Pilha) e a <strong>Heap</strong> (Monte / Armazém).</p>

<h3>1. A Stack (Pilha): Organização Militar e Velocidade Extrema</h3>
<p>Imagine uma <strong>pilha de bandejas</strong> em um restaurante. Quando chega uma bandeja limpa, você a coloca <em>no topo</em> da pilha. Quando alguém precisa de uma bandeja, pega sempre a que está <em>no topo</em> (chamamos isso de <strong>LIFO</strong>: <em>Last In, First Out</em> — o último a entrar é o primeiro a sair).</p>

<p>A <strong>Stack</strong> funciona exatamente assim! Sempre que uma função é chamada, suas variáveis locais são empilhadas no topo; quando a função termina (<code>}</code>), tudo aquilo é desempilhado instantaneamente em um único movimento do processador. Mas há uma regra rígida: <strong>para morar na Stack, o dado PRECISA ter tamanho fixo e conhecido na hora da compilação!</strong></p>
<ul>
  <li>Quem mora 100% na Stack? Todos os tipos primitivos que já vimos: <code>i32</code> (4 bytes), <code>f64</code> (8 bytes), <code>bool</code> (1 byte), <code>char</code> (4 bytes), tuplas simples e arrays fixos como <code>[i32; 3]</code> (12 bytes).</li>
</ul>

<h3>2. A Heap (Armazém Dinâmico): Liberdade para Crescer!</h3>
<p>Agora pense: e o nome que o usuário digita em um formulário? Ou uma mensagem baixada da internet? Ou uma lista de compras onde o cliente pode adicionar 5 ou 5.000 itens enquanto o programa roda? <strong>O compilador não tem bola de cristal para saber esse tamanho antes do programa abrir!</strong></p>

<p>Dados que podem crescer, diminuir ou cujo tamanho só é descoberto em tempo de execução moram na <strong>Heap</strong>. Funciona como chegar à recepção de um grande restaurante: você diz ao <em>maître</em> (o alocador do sistema operacional): <em>"Preciso de uma mesa com espaço para 4 letras agora"</em>. Ele procura um espaço livre no salão, reserva para você e lhe entrega um <strong>cartãozinho com o número da mesa</strong>. Esse endereço de memória chama-se <strong>Ponteiro</strong> (<em>Pointer</em>)!</p>

<p>Para experimentar a Heap na prática, conheça o tipo <strong><code>String</code></strong> (criado com <code>String::from("...")</code>) — um texto dinâmico que pode crescer enquanto o programa roda!</p>

<div class="mem-diagram"><pre>
 Código:  let mut texto = String::from("Rust");

        STACK (Tamanho fixo: 24 bytes)              HEAP (Tamanho dinâmico)
      +---------------+---------------+            +-----+-----+-----+-----+
      | ptr (endereço)|  0x7ff0_1040  | ---------&gt; | 'R' | 'u' | 's' | 't' |
      +---------------+---------------+            +-----+-----+-----+-----+
      | len (usado)   |       4       |             índice: 0     1     2     3
      +---------------+---------------+
      | capacity (max)|       4       |
      +---------------+---------------+
        (variável `texto`)
</pre></div>

<p>Olhe que arquitetura elegante no diagrama acima! A variável <code>texto</code> guarda na <strong>Stack</strong> uma pequena ficha de controle fixa (o ponteiro <code>ptr</code> com o endereço da mesa, o tamanho atual <code>len</code> e a capacidade reservada <code>capacity</code>), enquanto as letras reais vivem lá na <strong>Heap</strong>! Se você chamar <code>texto.push_str(" é demais!");</code>, a Heap reserva mais espaço automaticamente!</p>

<table>
  <thead>
    <tr>
      <th>Característica</th>
      <th>Stack (Pilha)</th>
      <th>Heap (Armazém Dinâmico)</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong>Velocidade</strong></td>
      <td>Instantânea (basta mover o topo da pilha)</td>
      <td>Mais trabalhosa (precisa procurar espaço livre e seguir o ponteiro)</td>
    </tr>
    <tr>
      <td><strong>Tamanho dos dados</strong></td>
      <td>Fixo e conhecido na compilação</td>
      <td>Dinâmico: pode crescer e diminuir em execução</td>
    </tr>
    <tr>
      <td><strong>Exemplos em Rust</strong></td>
      <td><code>i32</code>, <code>f64</code>, <code>bool</code>, <code>char</code>, <code>[u8; 4]</code></td>
      <td><code>String</code>, <code>Vec&lt;T&gt;</code> (vetores dinâmicos), <code>Box&lt;T&gt;</code></td>
    </tr>
  </tbody>
</table>

<h3>3. Por Que o Rust Revolucionou a História da Memória?</h3>
<p>Reservar espaço na Heap é metade da história; a parte difícil sempre foi: <strong>quem limpa a mesa da Heap quando não precisamos mais dela?</strong> Até o surgimento do Rust, o mundo era dividido em dois extremos:</p>

<ol>
  <li><strong>C e C++ (Limpeza Manual):</strong> O programador tinha que lembrar de chamar <code>free()</code> manualmente para cada alocação. Se esquecesse, o programa engolia toda a RAM até travar (<em>Memory Leak</em>). Se liberasse cedo demais ou duas vezes (<em>Use-After-Free</em> / <em>Double Free</em>), abria brechas críticas de segurança (cerca de 70% das vulnerabilidades históricas de navegadores e sistemas operacionais vêm daí!).</li>
  <li><strong>Java, Python, Go, C#, JS (Garbage Collector / Coletor de Lixo):</strong> Um programa vigia fica rodando em segundo plano procurando memórias abandonadas e "pausa" sua aplicação periodicamente para varrer o lixo. É seguro, mas gasta muito mais memória RAM e causa engasgos imprevisíveis de performance.</li>
</ol>

<div class="callout info">
  <strong>A Terceira Via do Rust (RAII / <code>Drop</code> Determinístico):</strong> O Rust não tem Garbage Collector e você também não chama <code>free()</code> manual! Em vez disso, a memória na Heap está amarrada à variável dona dela: <strong>no exato instante em que a variável sai de escopo na chave <code>}</code>, o compilador insere automaticamente uma instrução chamada <code>drop</code> que devolve a memória da Heap na hora!</strong> Segurança de linguagem moderna com a velocidade bruta do C!
</div>

<pre><code>fn main() {
    {
        let mut saudacao = String::from("Olá"); // Aloca espaço na Heap
        saudacao.push_str(", Rust!");           // Cresce dinamicamente na Heap!
        println!("{} ({} bytes)", saudacao, saudacao.len());
    } // &lt;-- Chave fechou! O Rust chama `drop(saudacao)` AQUI e limpa a Heap imediatamente!
}</code></pre>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "String::from(\"texto\")",
                meaning: "Aloca um texto dinâmico e expansível na memória Heap a partir de um literal.",
            },
            SyntaxItem {
                token: "s.push_str(\"mais\")",
                meaning: "Acrescenta novos caracteres ao final de uma String mutável na Heap (realocando se necessário).",
            },
            SyntaxItem {
                token: "s.len()",
                meaning: "Retorna quantos bytes estão atualmente ocupados pela String.",
            },
            SyntaxItem {
                token: "}",
                meaning: "Fim do escopo: aciona automaticamente 'drop' nas variáveis donas de recursos na Heap.",
            },
        ],
        tips: &[
            "Pense sempre na Stack como sua mesa de trabalho imediata (pequena, organizada e instantânea) e na Heap como um galpão de estoque onde você acessa caixas grandes através de etiquetas de endereço (ponteiros).",
            "Se você já sabe de antemão que uma String vai crescer até cerca de 100 bytes, pode criá-la com 'String::with_capacity(100)' para reservar a mesa certa na Heap de primeira, evitando realocações!",
            "A capacidade (s.capacity()) é o espaço total reservado na Heap; o tamanho (s.len()) é quanto desse espaço está efetivamente preenchido com letras no momento.",
        ],
        qa: &[
            QaItem {
                question: "Se a Stack é tão mais rápida que a Heap, por que não guardamos tudo na Stack?",
                answer: "Por dois motivos: primeiro, a Stack tem espaço limitado (geralmente poucos megabytes por thread — colocar algo gigante lá causa 'Stack Overflow'); segundo, a arquitetura física da Stack exige que o compilador saiba o tamanho exato em bytes de cada item antes do programa rodar, o que é impossível para dados dinâmicos vindos do usuário, arquivos ou rede.",
            },
            QaItem {
                question: "Qual a diferença rápida entre um literal \"Olá\" e String::from(\"Olá\")?",
                answer: "O literal \"Olá\" é fixo, imutável e já vem gravado dentro do próprio arquivo executável compilado. Já String::from(\"Olá\") aloca um buffer próprio na memória Heap durante a execução, permitindo modificar, juntar palavras com push_str e construir textos novos dinamicamente! Na Aula 12 dominaremos essa dupla por completo.",
            },
            QaItem {
                question: "Posso chamar drop(minha_variavel) antes do fim das chaves se quiser liberar a memória mais cedo?",
                answer: "Sim! Embora na imensa maioria das vezes o fechamento natural do bloco '}' já libere no momento ideal, a biblioteca padrão oferece a função 'drop(v);' para liberar um recurso pesado ou fechar um arquivo antecipadamente.",
            },
        ],
        quiz: Quiz {
            question: "Como o Rust libera a memória alocada na Heap por uma `String` sem usar Garbage Collector nem exigir `free()` manual?",
            options: &[
                "Ele nunca libera a memória até o computador ser reiniciado.",
                "Ele pausa o programa a cada 5 segundos para varrer toda a memória RAM.",
                "O compilador insere automaticamente a limpeza (`drop`) no ponto exato em que a variável dona da `String` sai de escopo (`}`).",
                "Ele guarda todas as `String`s dinâmicas exclusivamente dentro dos registradores da CPU.",
            ],
            correct_index: 2,
            explanation: "Em Rust, cada recurso na Heap pertence a uma variável. Quando essa variável atinge o fim do seu escopo (`}`), o compilador gera automaticamente a chamada `drop` em tempo de compilação — liberando a memória de forma determinística, instantânea e sem pausas.",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Construtor Dinâmico de Relatório na Heap</h4>
<p>Vamos colocar a mão na massa alocando e expandindo dados dinamicamente na <strong>Heap</strong> com o tipo <code>String</code>!</p>
<p>Implemente a função <code>gerar_relatorio_sonda(codigo: i32, ativa: bool) -&gt; String</code> seguindo estes passos:</p>
<ol>
  <li>Crie uma variável mutável <code>relatorio</code> na Heap iniciando com <code>String::from("Sonda #")</code>.</li>
  <li>Adicione o número <code>codigo</code> convertido para texto usando <code>relatorio.push_str(&amp;codigo.to_string());</code>.</li>
  <li>Se <code>ativa</code> for <code>true</code>, adicione <code>" - Status: ONLINE"</code> usando <code>push_str</code>; caso contrário, adicione <code>" - Status: OFFLINE"</code>.</li>
  <li>Retorne a variável <code>relatorio</code> no final da função (sem <code>;</code>)!</li>
</ol>
<p>O <code>main()</code> já está pronto para imprimir o texto construído e a quantidade de bytes (<code>.len()</code>) usados na Heap!</p>
"###,
        starter_code: r###"fn gerar_relatorio_sonda(codigo: i32, ativa: bool) -> String {
    let mut relatorio = String::from("Sonda #");
    relatorio.push_str(&codigo.to_string());

    // TODO: Se `ativa` for true, use `relatorio.push_str(" - Status: ONLINE");`
    // Caso contrário (else), adicione `" - Status: OFFLINE"`:

    // Retorne `relatorio` como expressão final:
    relatorio
}

fn main() {
    let msg = gerar_relatorio_sonda(42, true);
    println!("Mensagem: {}", msg);
    println!("Bytes na Heap: {}", msg.len());
}
"###,
        test_harness: r###"
#[test]
fn testa_relatorio_online_e_offline() {
    assert_eq!(gerar_relatorio_sonda(42, true), "Sonda #42 - Status: ONLINE");
    assert_eq!(gerar_relatorio_sonda(7, false), "Sonda #7 - Status: OFFLINE");
}
"###,
        expected_stdout: &[
            "Mensagem: Sonda #42 - Status: ONLINE",
            "Bytes na Heap: 26",
        ],
        required_patterns: &["String::from", "push_str"],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Use um bloco if / else testando a variável booleana 'ativa': if ativa { ... } else { ... }",
            "Dentro do if, chame: relatorio.push_str(\" - Status: ONLINE\"); (atenção aos espaços antes e depois do traço!).",
            "Dentro do else, chame: relatorio.push_str(\" - Status: OFFLINE\");",
        ],
        solution_code: r###"fn gerar_relatorio_sonda(codigo: i32, ativa: bool) -> String {
    let mut relatorio = String::from("Sonda #");
    relatorio.push_str(&codigo.to_string());

    if ativa {
        relatorio.push_str(" - Status: ONLINE");
    } else {
        relatorio.push_str(" - Status: OFFLINE");
    }

    relatorio
}

fn main() {
    let msg = gerar_relatorio_sonda(42, true);
    println!("Mensagem: {}", msg);
    println!("Bytes na Heap: {}", msg.len());
}
"###,
        solution_explanation: "Alocamos a String inicial na Heap com String::from, anexamos novos trechos dinamicamente usando push_str conforme a condição booleana e retornamos a String pronta para fn main(), que será automaticamente liberada (drop) ao final de main().",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 10 — AS 3 REGRAS DO OWNERSHIP: MOVE, COPY E CLONE
    // =========================================================================
    Lesson {
        id: "10-ownership-move-clone",
        number: 10,
        track_number: 3,
        track_title: "Trilha 3: O Coração do Rust — Memória, Ownership e Borrowing",
        title: "As 3 Regras de Ouro do Ownership: Move, Copy e Clone",
        subtitle: "Entenda a posse única de memória, transferência (Move), cópia na Stack (Copy) e .clone()",
        level: "Intermediário",
        estimated_minutes: 45,
        theory_html: r###"
<h3>As 3 Regras de Ouro do Ownership (Posse)</h3>
<p>Na aula anterior descobrimos que o Rust limpa a memória da Heap automaticamente quando a variável "dona" daquele dado sai de escopo. Todo esse mecanismo é governado por apenas <strong>três regras simples</strong>, verificadas 100% pelo compilador antes do seu programa rodar:</p>

<ol>
  <li>Cada valor em Rust possui uma variável que é sua <strong>dona</strong> (<em>owner</em>).</li>
  <li>Só pode existir <strong>UM único dono por vez</strong>.</li>
  <li>Quando o dono sai de escopo (<code>}</code>), o valor é descartado (<code>drop</code>) imediatamente.</li>
</ol>

<p>Guarde a Regra nº 2 no coração: <strong>"Só pode existir UM único dono por vez"</strong>. Vamos ver na prática por que essa regra existe e o que ela faz acontecer!</p>

<h3>1. Semântica de <em>Move</em> (Transferência de Posse na Heap)</h3>
<p>Veja estes dois pequenos trechos de código lado a lado:</p>

<pre><code>// Caso A — Números inteiros na Stack:
let x = 10;
let y = x;
println!("x = {}, y = {}", x, y); // ✅ Compila perfeitamente!

// Caso B — Textos dinâmicos na Heap:
let s1 = String::from("Tesouro");
let s2 = s1;
println!("s1 = {}", s1); // ❌ ERRO DE COMPILAÇÃO E0382: borrow of moved value: `s1`!</code></pre>

<p><strong>Espere aí! Por que <code>x</code> continuou funcionando no Caso A, mas <code>s1</code> deixou de existir após <code>let s2 = s1;</code> no Caso B?!</strong></p>

<p>Olhe para o diagrama de memória do que aconteceria se <code>s1</code> e <code>s2</code> continuassem ambos ativos apontando para a mesma mesa na Heap:</p>

<div class="mem-diagram"><pre>
 O PERIGO QUE O RUST EVITA:                 O QUE O RUST FAZ (MOVE):
 Se s1 e s2 fossem donos juntos,            `s1` transfere a posse para `s2`
 ambos tentariam limpar a MESMA Heap        e `s1` é INVALIDADO pelo compilador!
 no fim do bloco (Double Free Bug!):

   s1 (ativo) ---\                            s1 (INVALIDADO / movido)
                  +--&gt; [ "Tesouro" ]
   s2 (ativo) ---/       (na Heap)            s2 (ÚNICO DONO!) ---&gt; [ "Tesouro" ]
</pre></div>

<p>Pense na analogia da <strong>escritura de um carro</strong>: quando você transfere o documento do carro (<code>s1</code>) para o nome da Maria (<code>s2</code>), não surgiu um segundo carro mágico na garagem! O carro físico lá na Heap continua sendo um só — apenas o dono legal mudou de <code>s1</code> para <code>s2</code>. Se você tentar dirigir usando o documento antigo <code>s1</code>, o compilador barra na hora com o famoso erro <code>E0382</code>!</p>

<p>Essa operação chama-se <strong>Move</strong> (movimentação): é ultrarrápida porque o Rust copia apenas os 24 bytes da etiqueta da Stack e marca <code>s1</code> como encerrado, sem tocar nos dados pesados da Heap!</p>

<h3>2. Tipos <code>Copy</code>: Quando Duplicar na Stack é Instantâneo</h3>
<p>E por que <code>let x = 10; let y = x;</code> não invalidou <code>x</code>? Porque um <code>i32</code> ocupa apenas 4 bytes diretamente na Stack e <strong>não possui nenhum ponteiro para a Heap</strong>! Duplicar 4 bytes na Stack custa exatamente o mesmo tempo que mover. Por isso, tipos simples que vivem inteiramente na Stack possuem uma etiqueta especial do Rust chamada <strong><code>Copy</code></strong>:</p>
<ul>
  <li><strong>Quem é <code>Copy</code>?</strong> Inteiros (<code>i32</code>, <code>u64</code>, <code>usize</code>...), decimais (<code>f64</code>), booleanos (<code>bool</code>), caracteres (<code>char</code>), arrays fixos de tipos Copy (<code>[i32; 4]</code>) e tuplas compostas apenas por tipos Copy (como <code>(i32, bool)</code>).</li>
  <li><strong>Quem NÃO é <code>Copy</code> (sofre <em>Move</em>)?</strong> Qualquer tipo que gerencie memória na Heap ou recursos externos, como <code>String</code>, vetores dinâmicos <code>Vec&lt;T&gt;</code>, arquivos abertos, etc.</li>
</ul>

<h3>3. Clonagem Explícita (<code>.clone()</code>): Tirando Xerox da Heap</h3>
<p>E se você <em>realmente</em> precisar de duas <code>String</code>s independentes na Heap (para alterar uma sem afetar a outra, mantendo ambas válidas)? Basta pedir explicitamente com o método <strong><code>.clone()</code></strong>:</p>

<pre><code>fn main() {
    let original = String::from("Relatório Base");
    let copia = original.clone(); // Aloca uma NOVA mesa na Heap e copia letra por letra!

    // Agora existem dois blocos independentes na Heap, cada um com seu próprio dono!
    println!("Original: {} | Cópia: {}", original, copia); // ✅ Ambos válidos!
}</code></pre>

<div class="callout tip">
  <strong>Filosofia de transparência do Rust:</strong> O Rust nunca faz cópias pesadas de memória na Heap "escondido pelas suas costas". Se você vê <code>let b = a;</code>, você tem certeza absoluta de que essa linha custa quase zero de CPU. Se você vê <code>let b = a.clone();</code>, fica visível no código que houve uma duplicação real na Heap!
</div>

<h3>4. Ownership ao Chamar e Retornar de Funções</h3>
<p>Passar uma variável para uma função segue <strong>exatamente a mesma regra</strong> de atribuir com <code>let</code>!</p>
<ul>
  <li>Se você passa um <code>i32</code> (<code>Copy</code>) para uma função, o valor é copiado e sua variável no <code>main</code> continua viva.</li>
  <li>Se você passa uma <code>String</code> para <code>fn processar(texto: String)</code>, a posse é <strong>movida</strong> para o parâmetro <code>texto</code>! Quando <code>processar</code> termina, <code>texto</code> sofre <code>drop</code> — a menos que a função <strong>devolva a posse pelo retorno (<code>-&gt; String</code>)</strong>!</li>
</ul>

<pre><code>fn carimbar_aprovado(mut doc: String) -&gt; String {
    doc.push_str(" [APROVADO]");
    doc // Devolve a posse da String modificada para quem chamou!
}

fn main() {
    let contrato = String::from("Contrato #101");
    // Movemos `contrato` para dentro da função e recebemos a posse de volta em `contrato_final`!
    let contrato_final = carimbar_aprovado(contrato);
    println!("{}", contrato_final);
}</code></pre>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "let s2 = s1;",
                meaning: "Para tipos na Heap (como String), MOVE a posse de s1 para s2 e invalida s1 em tempo de compilação.",
            },
            SyntaxItem {
                token: "let n2 = n1;",
                meaning: "Para tipos primitivos na Stack (Copy, como i32), duplica os bits mantendo n1 e n2 válidos.",
            },
            SyntaxItem {
                token: "s1.clone()",
                meaning: "Cria explicitamente uma cópia profunda (deep copy) alocando novos bytes independentes na Heap.",
            },
            SyntaxItem {
                token: "fn f(s: String) -> String",
                meaning: "Função que recebe a posse de uma String por valor e transfere a posse de volta no retorno.",
            },
        ],
        tips: &[
            "Ao ver o erro 'borrow of moved value: x (E0382)', pergunte-se: 1) Eu realmente precisava entregar a posse na linha anterior? (Na próxima aula veremos como apenas EMPRESTAR com '&'!) 2) Se a função devolveu a String transformada, guarde o retorno dela! 3) Se você realmente precisa de duas cópias independentes, use '.clone()'.",
            "Não tenha medo de usar '.clone()' enquanto estiver aprendendo ou quando o dado for pequeno — mas na Aula 11 você aprenderá a técnica profissional (Borrowing) que evita 95% dos clones desnecessários!",
            "Reatribuir uma variável com Shadowing ('let documento = assinar(documento);') é um padrão muito limpo em Rust quando uma função consome um valor e devolve sua versão atualizada!",
        ],
        qa: &[
            QaItem {
                question: "Por que o erro do compilador se chama 'borrow of moved value' quando tento imprimir s1 depois de movê-lo?",
                answer: "Porque a macro 'println!(\"{}\", s1)' tenta pegar 's1' emprestado rapidamente só para ler o texto e exibi-lo na tela. Como a posse de 's1' já foi movida para 's2' na linha anterior, não sobrou nada válido em 's1' para ser lido!",
            },
            QaItem {
                question: "Uma tupla como (i32, String) é Copy ou sofre Move?",
                answer: "Sofre Move! Uma tupla só é Copy se TODOS os elementos dentro dela forem Copy. Como 'String' possui dados na Heap e não é Copy, a tupla inteira passa a seguir a regra de Move.",
            },
            QaItem {
                question: "O que acontece na memória quando faço 'let mut s = String::from(\"A\"); s = String::from(\"B\");'?",
                answer: "No exato momento em que 's' recebe a nova String \"B\", o texto antigo \"A\" perde seu único dono! O Rust percebe isso e chama 'drop' imediatamente na String \"A\" antes de guardar \"B\" em 's'. Zero vazamento de memória!",
            },
        ],
        quiz: Quiz {
            question: "Considere: `let a = String::from(\"Sol\"); let b = a; let n1 = 50; let n2 = n1;`. Quais variáveis continuam válidas para uso na linha seguinte?",
            options: &[
                "Todas as quatro: `a`, `b`, `n1` e `n2`.",
                "Apenas `b` e `n2` (tanto `a` quanto `n1` foram movidos e invalidados).",
                "Apenas `b`, `n1` e `n2` (`a` foi movida para `b` por ser `String`, enquanto `n1` foi copiado por ser `i32` `Copy`).",
                "Apenas `a` e `n1`.",
            ],
            correct_index: 2,
            explanation: "`String` gerencia memória na Heap e não implementa `Copy`, portanto `let b = a;` move a posse para `b` e invalida `a`. Já `i32` vive inteiramente na Stack e implementa `Copy`, portanto `let n2 = n1;` copia o número mantendo tanto `n1` quanto `n2` válidos.",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Cartório Digital — Clonagem de Backup e Transferência de Posse</h4>
<p>O código inicial abaixo não compila porque tenta usar a variável <code>rascunho</code> depois que a posse dela foi movida! Sua missão:</p>
<ol>
  <li>Complete a função <code>fn assinar_documento(mut doc: String) -&gt; String</code> para anexar <code>" [ASSINADO]"</code> ao final de <code>doc</code> (com <code>push_str</code>) e devolver a posse de <code>doc</code>.</li>
  <li>Dentro de <code>fn main()</code>, antes de enviar <code>rascunho</code> para <code>assinar_documento</code>, crie uma cópia independente chamada <code>backup</code> usando <strong><code>.clone()</code></strong>!</li>
  <li>Mova <code>rascunho</code> para <code>assinar_documento(rascunho)</code> guardando o retorno em <code>oficial</code>, para que o programa imprima:
    <ul>
      <li><code>Backup original: Contrato #01</code></li>
      <li><code>Documento oficial: Contrato #01 [ASSINADO]</code></li>
    </ul>
  </li>
</ol>
"###,
        starter_code: r###"fn assinar_documento(mut doc: String) -> String {
    // 1. TODO: Adicione " [ASSINADO]" ao final de `doc` e retorne `doc`:
    doc
}

fn main() {
    let rascunho = String::from("Contrato #01");

    // 2. TODO: Crie `backup` clonando `rascunho` com `.clone()` ANTES que `rascunho` seja movido!
    let oficial = assinar_documento(rascunho);

    // Conserte a linha abaixo usando `backup` (pois `rascunho` foi movido para `assinar_documento`!):
    println!("Backup original: {}", rascunho);
    println!("Documento oficial: {}", oficial);
}
"###,
        test_harness: r###"
#[test]
fn testa_assinatura_transferencia() {
    let entrada = String::from("Termo Rust");
    let saida = assinar_documento(entrada);
    assert_eq!(saida, "Termo Rust [ASSINADO]");
}
"###,
        expected_stdout: &[
            "Backup original: Contrato #01",
            "Documento oficial: Contrato #01 [ASSINADO]",
        ],
        required_patterns: &[".clone()", "push_str", "assinar_documento"],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Dentro de assinar_documento, adicione: doc.push_str(\" [ASSINADO]\"); logo acima do retorno 'doc'.",
            "Em main(), logo abaixo da criação de 'rascunho', escreva: let backup = rascunho.clone();",
            "No primeiro println!, troque 'rascunho' (que foi movido!) por 'backup': println!(\"Backup original: {}\", backup);",
        ],
        solution_code: r###"fn assinar_documento(mut doc: String) -> String {
    doc.push_str(" [ASSINADO]");
    doc
}

fn main() {
    let rascunho = String::from("Contrato #01");
    let backup = rascunho.clone();
    let oficial = assinar_documento(rascunho);

    println!("Backup original: {}", backup);
    println!("Documento oficial: {}", oficial);
}
"###,
        solution_explanation: "Criamos uma cópia independente na Heap com 'let backup = rascunho.clone();' antes de mover 'rascunho' para dentro de 'assinar_documento'. A função recebe a posse, modifica o buffer diretamente com push_str e devolve a posse para a variável 'oficial'.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 11 — REFERÊNCIAS E BORROWING (&T e &mut T)
    // =========================================================================
    Lesson {
        id: "11-referencias-borrowing",
        number: 11,
        track_number: 3,
        track_title: "Trilha 3: O Coração do Rust — Memória, Ownership e Borrowing",
        title: "Referências e Borrowing: Emprestando sem Perder a Posse",
        subtitle: "Referências imutáveis (&T), mutáveis (&mut T), proteção contra Data Races e NLL",
        level: "Intermediário",
        estimated_minutes: 45,
        theory_html: r###"
<h3>Emprestar é Melhor que Transferir ou Tirar Xerox!</h3>
<p>Na aula anterior vimos que mover uma <code>String</code> para dentro de uma função e precisar devolvê-la toda vez dá trabalho — e usar <code>.clone()</code> apenas para ler o tamanho de um texto desperdiçaria memória à toa. Pense na vida real: se um amigo pede para consultar uma receita no seu caderno, você não passa o caderno definitivamente para o nome dele (<em>Move</em>) nem tira xerox de 200 páginas (<em>Clone</em>). <strong>Você apenas EMPRESTA o caderno para ele ler, e depois você continua usando!</strong></p>

<p>Em Rust, esse empréstimo chama-se <strong>Borrowing</strong>, e é feito usando o símbolo <strong><code>&amp;</code></strong> para criar uma <strong>Referência</strong>!</p>

<h3>1. Referências Imutáveis (<code>&amp;T</code>): Empréstimo Somente Leitura</h3>
<p>Uma referência imutável (<code>&amp;String</code>) permite que uma função leia o valor <strong>sem tomar posse dele</strong>:</p>

<pre><code>// Recebe `&amp;String` (uma referência emprestada, NÃO a posse!):
fn contar_letras(texto: &amp;String) -&gt; usize {
    texto.chars().count()
} // `texto` sai de escopo aqui, mas como NÃO é dono, NÃO destrói a String na Heap!

fn main() {
    let livro = String::from("O Guia do Rustáceo");

    // Emprestamos com `&amp;livro`:
    let total = contar_letras(&amp;livro);

    // `livro` continua 100% vivo e nosso aqui no main!
    println!("O livro '{}' tem {} caracteres.", livro, total);
}</code></pre>

<div class="mem-diagram"><pre>
     STACK                                STACK                       HEAP
  +----------+                         +----------+              +------------+
  |  texto   | ----- aponta para ----&gt; |  livro   | ---- ptr --&gt; | "O Guia.." |
  | (&amp;String)|   (apenas emprestado)   | (DONO!)  |              +------------+
  +----------+                         +----------+
</pre></div>

<h3>2. Referências Mutáveis (<code>&amp;mut T</code>): Empréstimo com Permissão de Edição</h3>
<p>E se você quiser emprestar o caderno autorizando seu amigo a <em>escrever uma anotação nele</em>? Basta usar uma <strong>referência mutável (<code>&amp;mut</code>)</strong>! Para tudo ficar cristalino no código, os três pontos concordam explicitamente:</p>
<ol>
  <li>A variável original deve ter nascido mutável: <code>let mut mensagem = ...</code></li>
  <li>A função pede permissão de edição na assinatura: <code>fn editar(m: &amp;mut String)</code></li>
  <li>Quem chama autoriza o empréstimo mutável: <code>editar(&amp;mut mensagem);</code></li>
</ol>

<pre><code>fn adicionar_exclamacao(m: &amp;mut String) {
    m.push('!');
}

fn main() {
    let mut aviso = String::from("Atenção");
    adicionar_exclamacao(&amp;mut aviso); // Edita no lugar, sem clonar e sem perder a posse!
    println!("{}", aviso);            // Imprime: Atenção!
}</code></pre>

<h3>3. A Regra de Ouro do Borrow Checker: Leitores OU UM Único Escritor!</h3>
<p>Aqui está o segredo que torna o Rust imune a uma das piores pragas da computação (as <em>Data Races</em> / condições de corrida de memória). Para um mesmo dado, em um mesmo momento ativo:</p>

<div class="callout warn">
  <strong>A Lei Fundamental do Empréstimo em Rust:</strong><br>
  Você pode ter <strong>QUANTAS referências imutáveis (<code>&amp;T</code>) quiser</strong> ao mesmo tempo (vários leitores lendo em paz),<br>
  <strong>OU</strong><br>
  <strong>UMA ÚNICA referência mutável (<code>&amp;mut T</code>) exclusiva</strong> (um único escritor trabalhando sozinho, sem nenhum outro escritor e sem nenhum leitor olhando no meio da obra!).
</div>

<p><strong>Por que proibir um leitor enquanto há um escritor?!</strong> Imagine que <code>leitor</code> está apontando para o endereço <code>0x1000</code> da Heap onde mora uma <code>String</code>. Na linha seguinte, <code>escritor</code> adiciona um texto enorme nela: como não cabia mais no endereço <code>0x1000</code>, a Heap move o texto para um novo galpão maior no endereço <code>0x9000</code> e libera o antigo <code>0x1000</code>! Se <code>leitor</code> ainda estivesse ativo olhando para <code>0x1000</code>, ele leria memória destruída! Em C++ isso explode silenciosamente; em Rust, o <strong>Borrow Checker</strong> do compilador impede o bug antes do programa existir!</p>

<table>
  <thead>
    <tr>
      <th>Modo de Acesso</th>
      <th>Sintaxe</th>
      <th>Transfere Posse?</th>
      <th>Pode Modificar?</th>
      <th>Quantos Simultâneos?</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong>Posse (Move)</strong></td>
      <td><code>T</code></td>
      <td>Sim</td>
      <td>Sim (se <code>mut</code>)</td>
      <td>Apenas 1 dono</td>
    </tr>
    <tr>
      <td><strong>Empréstimo Imutável</strong></td>
      <td><code>&amp;T</code></td>
      <td>Não</td>
      <td>Não (só leitura)</td>
      <td>Ilimitados (desde que zero <code>&amp;mut T</code>)</td>
    </tr>
    <tr>
      <td><strong>Empréstimo Mutável</strong></td>
      <td><code>&amp;mut T</code></td>
      <td>Não</td>
      <td>Sim</td>
      <td>Exatamente 1 (exclusivo!)</td>
    </tr>
  </tbody>
</table>

<h3>4. Non-Lexical Lifetimes (NLL): Quando um Empréstimo Termina?</h3>
<p>Uma dúvida super importante: se eu criar uma referência de leitura <code>&amp;s</code> no começo do <code>main</code>, fico proibido de usar <code>&amp;mut s</code> até o fim do <code>main</code>? <strong>Não!</strong> Graças a um recurso inteligente do compilador chamado <strong>NLL (<em>Non-Lexical Lifetimes</em>)</strong>, um empréstimo termina imediatamente na <strong>última linha em que aquela referência é usada</strong>:</p>

<pre><code>fn main() {
    let mut texto = String::from("Rust");

    let r1 = &amp;texto;
    let r2 = &amp;texto;
    println!("Dois leitores simultâneos: {} e {}", r1, r2);
    // &lt;-- `r1` e `r2` NUNCA mais são usados daqui para baixo! O empréstimo deles ACABOU aqui!

    let escritor = &amp;mut texto; // ✅ 100% PERMITIDO! Nenhum leitor ativo neste ponto!
    escritor.push_str(" 2026");
    println!("Após edição exclusiva: {}", escritor);
}</code></pre>

<div class="callout info">
  <strong>Zero Referências Pendentes (<em>Dangling Pointers</em>):</strong> O Borrow Checker também garante que nenhuma referência jamais sobreviva mais tempo que o dado original. Se uma função tentar criar uma <code>String</code> local lá dentro e retornar <code>&amp;local</code>, o compilador bloqueia na hora (pois <code>local</code> morreria no <code>}</code> da função, deixando a referência apontando para o vazio!). Nesse caso, basta retornar a <code>String</code> própria movendo a posse!
</div>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "&variavel",
                meaning: "Cria uma referência imutável (empréstimo de leitura) sem transferir a posse.",
            },
            SyntaxItem {
                token: "&mut variavel",
                meaning: "Cria uma referência mutável exclusiva, permitindo alterar o valor original sem tomar posse.",
            },
            SyntaxItem {
                token: "param: &mut String",
                meaning: "Tipo de parâmetro que recebe um empréstimo mutável de uma String.",
            },
            SyntaxItem {
                token: "*ref_num += 1;",
                meaning: "Operador de desreferência (*): acessa/altera o valor primitivo apontado por uma referência mutável (ex.: &mut i32).",
            },
        ],
        tips: &[
            "Ao chamar métodos como 'texto.len()' ou 'texto.push_str(...)' em uma referência '&String' ou '&mut String', o Rust segue o ponteiro automaticamente (auto-deref) — você não precisa escrever '(*texto).len()'!",
            "Já quando você recebe uma referência mutável para um número primitivo, como 'fn incrementar(contador: &mut i32)', aí sim você usa o asterisco '*' para somar no valor apontado: '*contador += 1;'.",
            "Se o Borrow Checker reclamar de conflito entre '&' e '&mut', termine de usar (ou imprimir) sua referência de leitura ANTES da linha que cria a referência '&mut'!",
        ],
        qa: &[
            QaItem {
                question: "Referências (&T) têm algum custo extra de lentidão na execução?",
                answer: "Não! Internamente, uma referência '&T' é compilada para um simples endereço de memória (ponteiro puro de hardware), exatamente como em C. Toda a fiscalização do Borrow Checker acontece 100% durante a compilação e desaparece do binário final!",
            },
            QaItem {
                question: "Por que não posso criar duas referências mutáveis '&mut s' ao mesmo tempo mesmo em um programa de uma única thread?",
                answer: "Porque problemas de invalidação de memória (como iterar sobre uma lista enquanto um segundo ponteiro realoca ou apaga itens dessa mesma lista — 'iterator invalidation') acontecem mesmo em uma única thread! A exclusividade de '&mut' elimina toda essa classe de bugs de uma só vez.",
            },
            QaItem {
                question: "Posso pegar emprestado de algo que já é uma referência?",
                answer: "Sim! Você pode passar 'texto' (que já é '&String') para outra função que espera '&String'. Quantos leitores quiserem podem compartilhar o acesso imutável!",
            },
        ],
        quiz: Quiz {
            question: "Qual das combinações de referências ativas simultaneamente para a MESMA variável `dados` é PROIBIDA pelo Borrow Checker do Rust?",
            options: &[
                "Três referências imutáveis (`&dados`) sendo lidas na mesma linha.",
                "Uma única referência mutável (`&mut dados`) sendo modificada sozinha.",
                "Uma referência imutável (`&dados`) e uma referência mutável (`&mut dados`) ativas ao mesmo tempo.",
                "Usar `&dados`, encerrar seu uso e, nas linhas seguintes, criar `&mut dados` (NLL).",
            ],
            correct_index: 2,
            explanation: "A regra fundamental do Borrowing permite múltiplos leitores (`&T`) OU um único escritor exclusivo (`&mut T`), mas jamais um leitor e um escritor ativos simultaneamente para o mesmo dado.",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Inspetor e Normalizador de Alertas por Empréstimo</h4>
<p>Pratique empréstimos imutáveis (<code>&amp;String</code>) e mutáveis (<code>&amp;mut String</code>) sem clonar dados nem perder a posse da variável no <code>main</code>!</p>
<ol>
  <li>Implemente <strong><code>fn contar_caracteres(texto: &amp;String) -&gt; usize</code></strong> retornando <code>texto.chars().count()</code> (apenas leitura!).</li>
  <li>Implemente <strong><code>fn garantir_exclamacao(texto: &amp;mut String)</code></strong>: se <code>!texto.ends_with('!')</code>, adicione o caractere <code>'!'</code> ao final usando <code>texto.push('!');</code>. (Se já terminar com <code>'!'</code>, não faça nada!).</li>
  <li>No <code>fn main()</code>, complete as chamadas passando <code>&amp;alerta</code> e <code>&amp;mut alerta</code> para exibir:
    <ul>
      <li><code>Tamanho antes: 13</code></li>
      <li><code>Alerta normalizado: Sistema ativo!</code></li>
      <li><code>Tamanho depois: 14</code></li>
    </ul>
  </li>
</ol>
"###,
        starter_code: r###"fn contar_caracteres(texto: &String) -> usize {
    // 1. TODO: Retorne a contagem de caracteres Unicode de `texto`:
    0
}

fn garantir_exclamacao(texto: &mut String) {
    // 2. TODO: Se `!texto.ends_with('!')`, adicione '!' com `texto.push('!');`
}

fn main() {
    let mut alerta = String::from("Sistema ativo");

    // 3. TODO: Passe referências (&alerta e &mut alerta) sem mover `alerta`:
    let antes = contar_caracteres(&alerta);
    println!("Tamanho antes: {}", antes);

    // Chame `garantir_exclamacao` aqui emprestando `alerta` mutavelmente:

    let depois = contar_caracteres(&alerta);
    println!("Alerta normalizado: {}", alerta);
    println!("Tamanho depois: {}", depois);
}
"###,
        test_harness: r###"
#[test]
fn testa_emprestimo_leitura_e_edicao() {
    let mut s = String::from("Perigo");
    assert_eq!(contar_caracteres(&s), 6);

    garantir_exclamacao(&mut s);
    assert_eq!(s, "Perigo!");
    assert_eq!(contar_caracteres(&s), 7);

    // Chamar uma segunda vez não deve duplicar a exclamação!
    garantir_exclamacao(&mut s);
    assert_eq!(s, "Perigo!");
}
"###,
        expected_stdout: &[
            "Tamanho antes: 13",
            "Alerta normalizado: Sistema ativo!",
            "Tamanho depois: 14",
        ],
        required_patterns: &["&String", "&mut String", "&alerta", "&mut alerta"],
        forbidden_patterns: &["todo!()", "unimplemented!()", ".clone()"],
        hints: &[
            "Em contar_caracteres, substitua '0' por: texto.chars().count()",
            "Em garantir_exclamacao, escreva: if !texto.ends_with('!') { texto.push('!'); }",
            "No main(), logo após imprimir 'Tamanho antes', chame: garantir_exclamacao(&mut alerta);",
        ],
        solution_code: r###"fn contar_caracteres(texto: &String) -> usize {
    texto.chars().count()
}

fn garantir_exclamacao(texto: &mut String) {
    if !texto.ends_with('!') {
        texto.push('!');
    }
}

fn main() {
    let mut alerta = String::from("Sistema ativo");

    let antes = contar_caracteres(&alerta);
    println!("Tamanho antes: {}", antes);

    garantir_exclamacao(&mut alerta);

    let depois = contar_caracteres(&alerta);
    println!("Alerta normalizado: {}", alerta);
    println!("Tamanho depois: {}", depois);
}
"###,
        solution_explanation: "Emprestamos 'alerta' primeiro como '&alerta' para leitura; como esse empréstimo termina imediatamente (NLL), podemos logo abaixo emprestá-la exclusivamente como '&mut alerta' para modificá-la no lugar, e depois voltar a lê-la — sem nenhum clone e mantendo 'alerta' viva no main!",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 12 — SLICES (FATIAS): STRING VS. &STR E &[T]
    // =========================================================================
    Lesson {
        id: "12-slices-str",
        number: 12,
        track_number: 3,
        track_title: "Trilha 3: O Coração do Rust — Memória, Ownership e Borrowing",
        title: "Slices (Fatias): A Diferença Definitiva entre String e &str",
        subtitle: "Enxergando janelas contínuas de memória sem copiar dados com &str e &[T]",
        level: "Intermediário",
        estimated_minutes: 45,
        theory_html: r###"
<h3>O Que é uma Slice (Fatia)? Uma Janela sem Cópia!</h3>
<p>Imagine que você tem um texto grande na memória, como <code>"Rust é fantástico"</code>, e quer extrair apenas a primeira palavra (<code>"Rust"</code>). Em muitas linguagens, cortar um pedaço de texto aloca uma nova string na Heap e copia letra por letra. E se você estivesse processando um arquivo de log de 500 megabytes com milhões de palavras? Copiar cada palavra deixaria o programa lento e devoraria a memória!</p>

<p>O Rust resolve isso de forma brilhante com as <strong>Slices</strong> (Fatias). Uma <em>slice</em> é um tipo especial de referência (empréstimo sem posse!) que aponta para uma <strong>janela contínua</strong> dentro de dados que já existem na memória. Ela guarda na Stack apenas dois números (16 bytes em sistemas 64-bit): <strong>onde a janela começa (<code>ptr</code>) e qual é o comprimento dela (<code>len</code>)</strong>!</p>

<div class="mem-diagram"><pre>
 Código:
   let frase = String::from("Ola Rust");
   let p1: &amp;str = &amp;frase[0..3];   // Janela dos bytes 0, 1, 2 ("Ola")
   let p2: &amp;str = &amp;frase[4..8];   // Janela dos bytes 4, 5, 6, 7 ("Rust")

       STACK                                      HEAP (Zero cópias!)
  +-------------+                        +---+---+---+---+---+---+---+---+
  | p1 (ptr, 3) | ---------------------&gt; | O | l | a |   | R | u | s | t |
  +-------------+                        +---+---+---+---+---+---+---+---+
  | p2 (ptr, 4) | -------------------------------------&gt; ^               ^
  +-------------+                         0   1   2   3   4   5   6   7  8
</pre></div>

<p>Atalhos práticos de intervalos em slices:</p>
<ul>
  <li><code>&amp;frase[..3]</code> &rarr; Do início (0) até antes do 3 (igual a <code>&amp;frase[0..3]</code>).</li>
  <li><code>&amp;frase[4..]</code> &rarr; Do índice 4 até o final completo da string!</li>
  <li><code>&amp;frase[..]</code> &rarr; Uma fatia englobando a string inteira!</li>
</ul>

<div class="callout warn">
  <strong>Atenção com Acentos e UTF-8 em Fatias de Texto!</strong> Em Rust, textos são codificados em UTF-8: letras simples do inglês ocupam 1 byte, mas letras acentuadas (<code>'ã'</code>, <code>'é'</code>) ocupam 2 bytes e emojis (<code>'🦀'</code>) ocupam 4 bytes. Os índices <code>[inicio..fim]</code> de uma <code>&amp;str</code> medem <strong>bytes</strong>, e devem sempre cair na fronteira exata entre caracteres (nunca no meio dos bytes de um emoji!).
</div>

<h3>A Diferença Definitiva: <code>String</code> vs. <code>&amp;str</code>!</h3>
<p>Desde a Aula 02 você viu aparecer o tipo <code>&amp;str</code> nos literais de texto, e na Aula 09 conheceu o <code>String</code>. Agora todas as peças do quebra-cabeça se encaixam! <strong><code>&amp;str</code> significa literalmente "String Slice" (uma fatia emprestada de texto UTF-8)!</strong></p>

<table>
  <thead>
    <tr>
      <th>Característica</th>
      <th><code>String</code> (Dona / Owned)</th>
      <th><code>&amp;str</code> (Fatia Emprestada / String Slice)</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong>Tem posse dos dados?</strong></td>
      <td><strong>Sim!</strong> É dona do buffer e o libera no <code>}</code>.</td>
      <td><strong>Não!</strong> Apenas empresta uma janela de leitura.</td>
    </tr>
    <tr>
      <td><strong>Onde os bytes vivem?</strong></td>
      <td>Sempre na <strong>Heap</strong>.</td>
      <td>Em qualquer lugar! Na Heap (apontando para uma <code>String</code>) OU dentro do próprio binário compilado (literais <code>"Olá"</code>).</td>
    </tr>
    <tr>
      <td><strong>Pode crescer / editar?</strong></td>
      <td><strong>Sim</strong> (com <code>mut</code>, <code>push_str</code>, etc.).</td>
      <td><strong>Não</strong> (é uma visão imutável de tamanho fixo).</td>
    </tr>
    <tr>
      <td><strong>Quando usar?</strong></td>
      <td>Quando você precisa <em>construir</em>, modificar ou ser dono do texto por longo prazo.</td>
      <td>Quando uma função só precisa <strong>ler / inspecionar</strong> um texto!</td>
    </tr>
  </tbody>
</table>

<h3>Regra Profissional de Ouro: Receba <code>&amp;str</code> em vez de <code>&amp;String</code>!</h3>
<p>Na Aula 11 escrevemos uma função que recebia <code>texto: &amp;String</code>. Mas pense: se alguém tiver um literal <code>"Olá mundo"</code> (que é <code>&amp;str</code>) ou uma sub-fatia <code>&amp;frase[0..3]</code>, não conseguiria passá-los para uma função que exige <code>&amp;String</code>!</p>

<p>Em compensação, se você escrever sua função recebendo <strong><code>texto: &amp;str</code></strong>, o Rust converte <code>&amp;String</code> para <code>&amp;str</code> automaticamente (recurso chamado <em>Deref Coercion</em>)! Veja como sua função fica universal:</p>

<pre><code>// ✅ Padrão profissional em Rust: aceita `&amp;str`!
fn exibir_destaque(trecho: &amp;str) {
    println!("&gt;&gt;&gt; {} &lt;&lt;&lt;", trecho);
}

fn main() {
    let dinamica = String::from("Alocada na Heap");
    let literal = "Gravada no binário";

    exibir_destaque(&amp;dinamica);        // ✅ Funciona com &amp;String!
    exibir_destaque(&amp;dinamica[0..7]);  // ✅ Funciona com uma fatia parcial!
    exibir_destaque(literal);          // ✅ Funciona com literal &amp;str direto!
}</code></pre>

<h3>Slices de Arrays e Listas: <code>&amp;[T]</code></h3>
<p>O conceito de fatia não serve apenas para textos! Você pode fatiar arrays (e futuramente vetores <code>Vec&lt;T&gt;</code>) de números ou de qualquer outro tipo usando <strong><code>&amp;[T]</code></strong>:</p>

<pre><code>// Aceita fatias de inteiros de QUALQUER tamanho sem copiar nenhum número!
fn somar_elementos(fatia: &amp;[i32]) -&gt; i32 {
    let mut soma = 0;
    for numero in fatia {
        soma += numero;
    }
    soma
}

fn main() {
    let leituras: [i32; 5] = [10, 20, 30, 40, 50];

    // Passando apenas a janela central (índices 1, 2 e 3 -&gt; [20, 30, 40]):
    let soma_central = somar_elementos(&amp;leituras[1..4]);
    println!("Soma da janela central: {}", soma_central); // 90

    // Ou passando o array inteiro como fatia:
    println!("Soma total: {}", somar_elementos(&amp;leituras)); // 150
}</code></pre>

<div class="callout tip">
  <strong>Como o Borrow Checker protege suas Slices?</strong> Enquanto uma fatia <code>let p1 = &amp;frase[0..3];</code> estiver ativa sendo usada, o compilador <strong>bloqueia</strong> qualquer tentativa de chamar <code>frase.clear()</code> (esvaziar a string original)! Afinal, uma slice é um empréstimo imutável (<code>&amp;</code>): se <code>frase</code> fosse apagada, a janela <code>p1</code> ficaria olhando para memória vazia. Mais um bug clássico eliminado na compilação!
</div>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "&s[0..4]",
                meaning: "Cria uma fatia de string (&str) apontando para os bytes de índice 0, 1, 2 e 3 de 's'.",
            },
            SyntaxItem {
                token: "&str",
                meaning: "Tipo String Slice: referência emprestada (ponteiro + tamanho) para texto UTF-8 válido.",
            },
            SyntaxItem {
                token: "&[i32]",
                meaning: "Fatia genérica de elementos i32 contíguos na memória (funciona com arrays de qualquer tamanho e Vec).",
            },
            SyntaxItem {
                token: "&arr[1..4]",
                meaning: "Empresta uma janela de 3 elementos (índices 1, 2 e 3) do array 'arr' sem copiar dados.",
            },
        ],
        tips: &[
            "Regra de bolso para parâmetros de funções: precisa apenas LER um texto? Receba 'texto: &str'. Precisa apenas LER uma sequência de itens? Receba 'itens: &[Tipo]'.",
            "Literais de texto entre aspas duplas (\"Olá\") têm o tipo &'static str: é uma fatia '&str' que vive durante toda a execução do programa ('static) porque seus bytes estão embutidos no próprio executável!",
            "Para transformar um '&str' em uma 'String' própria na Heap quando necessário, basta chamar 'meu_str.to_string()' ou 'String::from(meu_str)'.",
        ],
        qa: &[
            QaItem {
                question: "Por que os literais de texto em Rust são '&str' e não 'String'?",
                answer: "Por performance e economia! Se todo texto fixo do código (como mensagens de println! ou nomes de colunas) obrigasse o computador a alocar memória na Heap ao rodar, o programa gastaria tempo e RAM à toa. Como o texto literal já está gravado dentro do binário compilado, apontar para ele com uma fatia '&str' custa ZERO alocações!",
            },
            QaItem {
                question: "O que acontece se eu tentar fatiar além do tamanho do array, como '&arr[0..99]'?",
                answer: "Assim como na indexação simples, o Rust jamais deixa seu programa ler memória proibida vizinha: ele faz a verificação de limites (bounds check) e encerra com uma mensagem clara de pânico indicando o tamanho real da coleção.",
            },
            QaItem {
                question: "Qual a diferença entre receber 'arr: [i32; 5]' e 'fatia: &[i32]' em uma função?",
                answer: "'arr: [i32; 5]' copia os 5 inteiros na Stack e SÓ aceita arrays de tamanho exato 5. Já 'fatia: &[i32]' não copia os elementos e aceita arrays de tamanho 3, 5, 1000, sub-fatias '&arr[1..3]' e até vetores dinâmicos '&meu_vec'!",
            },
        ],
        quiz: Quiz {
            question: "Por que declarar `fn analisar(texto: &str)` é mais flexível e idiomático em Rust do que `fn analisar(texto: &String)`?",
            options: &[
                "Porque `&str` permite modificar e aumentar o texto na Heap sem `mut`.",
                "Porque `&str` aceita tanto referências a `String` (`&minha_string`), quanto literais de texto (`\"oi\"`) e sub-fatias (`&s[0..2]`), sem alocar memória.",
                "Porque o tipo `String` não pode ser usado dentro de `fn main()`.",
                "Porque `&str` clona automaticamente toda a memória da Heap a cada chamada.",
            ],
            correct_index: 1,
            explanation: "Graças à coerção automática de desreferência (Deref Coercion), um parâmetro `&str` aceita `&String`, literais `&'static str` e fatias parciais `&s[a..b]` com zero alocação e zero cópia!",
        },
        exercise_prompt_html: r###"
<h4>Desafio Final da Trilha 3: Extrator Zero-Alocação com Slices</h4>
<p>Chegou a hora de coroar seu domínio sobre Memória, Ownership, Borrowing e Slices escrevendo duas funções universais que operam com <strong>zero alocação na Heap</strong>:</p>
<ol>
  <li><strong><code>fn primeira_palavra(frase: &amp;str) -&gt; &amp;str</code>:</strong>
    <ul>
      <li>Use <code>frase.as_bytes()</code> em um laço ou o método <code>frase.find(' ')</code> (ou percorra os bytes com índice) para encontrar a posição do primeiro espaço em branco <code>' '</code>.</li>
      <li>Dica simples sem precisar de tipos que ainda não vimos: percorra com <code>let bytes = frase.as_bytes();</code> e <code>for i in 0..bytes.len() { if bytes[i] == b' ' { return &amp;frase[..i]; } }</code>. Se terminar o laço sem achar espaço, retorne a fatia inteira <code>frase</code>!</li>
    </ul>
  </li>
  <li><strong><code>fn somar_fatia(valores: &amp;[i32]) -&gt; i32</code>:</strong> Percorra a fatia <code>valores</code> com <code>for</code> e retorne a soma de seus números.</li>
  <li>No <code>fn main()</code>, observe sua função <code>primeira_palavra</code> funcionando tanto com uma <code>&amp;String</code> quanto com um literal <code>&amp;str</code>, e <code>somar_fatia</code> somando apenas a janela <code>&amp;leituras[1..4]</code>! Saída esperada:
    <ul>
      <li><code>Palavra da String: Rust</code></li>
      <li><code>Palavra do literal: Memoria</code></li>
      <li><code>Soma da janela: 90</code></li>
    </ul>
  </li>
</ol>
"###,
        starter_code: r###"fn primeira_palavra(frase: &str) -> &str {
    let bytes = frase.as_bytes();

    // 1. TODO: Percorra `i` em `0..bytes.len()`. Se `bytes[i] == b' '`,
    // retorne antecipadamente a fatia `&frase[..i]`.
    // Se não houver espaço na frase, retorne `frase` inteira:
    frase
}

fn somar_fatia(valores: &[i32]) -> i32 {
    // 2. TODO: Some todos os elementos da fatia `valores` e retorne o total:
    0
}

fn main() {
    let texto_heap = String::from("Rust garante seguranca");
    let texto_literal = "Memoria sem coletor";
    let leituras = [10, 20, 30, 40, 50];

    println!("Palavra da String: {}", primeira_palavra(&texto_heap));
    println!("Palavra do literal: {}", primeira_palavra(texto_literal));
    println!("Soma da janela: {}", somar_fatia(&leituras[1..4]));
}
"###,
        test_harness: r###"
#[test]
fn testa_primeira_palavra_varios_casos() {
    let s = String::from("Cargo compila rapido");
    assert_eq!(primeira_palavra(&s), "Cargo");
    assert_eq!(primeira_palavra("Monolitico"), "Monolitico");
    assert_eq!(primeira_palavra(""), "");
}

#[test]
fn testa_somar_fatia_janelas() {
    let dados = [5, 10, 15, 20, 25];
    assert_eq!(somar_fatia(&dados), 75);
    assert_eq!(somar_fatia(&dados[1..4]), 45);
    assert_eq!(somar_fatia(&dados[0..0]), 0);
}
"###,
        expected_stdout: &[
            "Palavra da String: Rust",
            "Palavra do literal: Memoria",
            "Soma da janela: 90",
        ],
        required_patterns: &["&str", "&[i32]", "&frase["],
        forbidden_patterns: &["todo!()", "unimplemented!()", "String::from(\"Rust\")"],
        hints: &[
            "Dentro de primeira_palavra: for i in 0..bytes.len() { if bytes[i] == b' ' { return &frase[..i]; } } e deixe 'frase' na última linha caso não haja espaço!",
            "Repare no 'b' antes de ' ': b' ' representa o byte ASCII do caractere espaço (32), permitindo comparar diretamente com bytes[i] (que é um u8).",
            "Dentro de somar_fatia: let mut total = 0; for v in valores { total += v; } total",
        ],
        solution_code: r###"fn primeira_palavra(frase: &str) -> &str {
    let bytes = frase.as_bytes();

    for i in 0..bytes.len() {
        if bytes[i] == b' ' {
            return &frase[..i];
        }
    }

    frase
}

fn somar_fatia(valores: &[i32]) -> i32 {
    let mut total = 0;
    for v in valores {
        total += v;
    }
    total
}

fn main() {
    let texto_heap = String::from("Rust garante seguranca");
    let texto_literal = "Memoria sem coletor";
    let leituras = [10, 20, 30, 40, 50];

    println!("Palavra da String: {}", primeira_palavra(&texto_heap));
    println!("Palavra do literal: {}", primeira_palavra(texto_literal));
    println!("Soma da janela: {}", somar_fatia(&leituras[1..4]));
}
"###,
        solution_explanation: "A função 'primeira_palavra' recebe '&str' e retorna uma fatia '&frase[..i]' apontando diretamente para os bytes originais sem alocar memória na Heap, aceitando tanto '&String' quanto literais '&str'. Já 'somar_fatia' recebe '&[i32]', permitindo somar qualquer janela contínua como '&leituras[1..4]' (20 + 30 + 40 = 90).",
        related_project_id: None,
    },
];
