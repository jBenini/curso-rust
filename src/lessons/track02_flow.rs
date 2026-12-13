use crate::models::{Lesson, QaItem, Quiz, SyntaxItem};

pub const LESSONS: &[Lesson] = &[
    // =========================================================================
    // AULA 05 — OPERADORES, LÓGICA BOOLEANA E CONVERSÕES DE TIPO
    // =========================================================================
    Lesson {
        id: "05-operadores-conversoes",
        number: 5,
        track_number: 2,
        track_title: "Trilha 2: Lógica, Controle de Fluxo e Funções",
        title: "Operadores, Lógica Booleana e Conversões Seguras",
        subtitle: "Aritmética, resto %, comparações, lógica booleana (&&, ||, !), overflow seguro e conversão com as",
        level: "Básico",
        estimated_minutes: 35,
        theory_html: r###"
<h3>Fazendo o Computador Calcular e Raciocinar</h3>
<p>Na Trilha 1 aprendemos a guardar informações em variáveis tipadas na memória RAM. Agora vamos dar vida a esses dados! Todo raciocínio lógico de um software nasce da combinação de <strong>cálculos matemáticos</strong>, <strong>comparações</strong> e <strong>conectivos lógicos</strong>.</p>

<h3>1. Operadores Aritméticos e a Armadilha da Divisão Inteira</h3>
<p>O Rust possui os cinco operadores matemáticos fundamentais: soma (<code>+</code>), subtração (<code>-</code>), multiplicação (<code>*</code>), divisão (<code>/</code>) e <strong>resto da divisão</strong> (<code>%</code>), além dos atalhos de atualização rápida (<code>+=</code>, <code>-=</code>, <code>*=</code>):</p>

<pre><code>fn main() {
    let mut moedas = 10;
    moedas += 5; // Atalho elegante para: moedas = moedas + 5; (fica 15)

    // ⚠️ ATENÇÃO À DIVISÃO INTEIRA vs. DECIMAL:
    let div_inteira = 7 / 2;       // Ambos são i32 -&gt; resultado é 3 (descarta o .5!)
    let div_decimal = 7.0 / 2.0;   // Ambos são f64 -&gt; resultado é 3.5!

    // O operador `%` (Resto / Módulo) devolve o que SOBRA de uma divisão inteira:
    let sobra = 7 % 2;             // 7 dividido por 2 dá 3 e SOBRA 1!
    let eh_par = 14 % 2 == 0;      // Se o resto por 2 é zero, o número é PAR! (true)

    println!("Inteira: {} | Decimal: {} | Resto: {} | Par: {}", div_inteira, div_decimal, sobra, eh_par);
}</code></pre>

<div class="callout info">
  <strong>Para que serve o Resto (<code>%</code>) no mundo real?</strong> Ele é um dos operadores mais úteis da programação! Serve para saber se um número é par (<code>n % 2 == 0</code>), para converter <code>135</code> segundos em <code>2</code> minutos (<code>135 / 60</code>) e <code>15</code> segundos (<code>135 % 60</code>), ou para fazer um relógio voltar a zero quando chega em 24 horas (<code>hora % 24</code>).
</div>

<h3>2. Operadores de Comparação: Fazendo Perguntas</h3>
<p>Sempre que comparamos dois valores do mesmo tipo, a resposta é um booleano (<code>true</code> ou <code>false</code>):</p>

<table>
  <thead>
    <tr>
      <th>Operador</th>
      <th>Significado</th>
      <th>Exemplo</th>
      <th>Resultado (<code>bool</code>)</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>==</code></td>
      <td>É igual a? <em>(Cuidado: dois sinais!)</em></td>
      <td><code>10 == 10</code></td>
      <td><code>true</code></td>
    </tr>
    <tr>
      <td><code>!=</code></td>
      <td>É diferente de?</td>
      <td><code>10 != 5</code></td>
      <td><code>true</code></td>
    </tr>
    <tr>
      <td><code>&gt;</code> e <code>&lt;</code></td>
      <td>Maior que / Menor que</td>
      <td><code>3 &gt; 8</code></td>
      <td><code>false</code></td>
    </tr>
    <tr>
      <td><code>&gt;=</code> e <code>&lt;=</code></td>
      <td>Maior ou igual / Menor ou igual</td>
      <td><code>18 &gt;= 18</code></td>
      <td><code>true</code></td>
    </tr>
  </tbody>
</table>

<h3>3. Lógica Booleana: Combinando Condições (<code>&amp;&amp;</code>, <code>||</code>, <code>!</code>)</h3>
<p>Para tomar decisões reais — como <em>"o usuário pode dirigir SE tiver idade maior ou igual a 18 <strong>E</strong> possuir carteira de habilitação"</em> — conectamos booleanos com três operadores:</p>
<ul>
  <li><strong><code>&amp;&amp;</code> (E lógico / AND):</strong> Só dá <code>true</code> se <strong>AMBOS</strong> os lados forem verdadeiros.</li>
  <li><strong><code>||</code> (OU lógico / OR):</strong> Dá <code>true</code> se <strong>PELO MENOS UM</strong> dos lados for verdadeiro.</li>
  <li><strong><code>!</code> (NÃO lógico / NOT):</strong> Inverte o valor! <code>!true</code> vira <code>false</code>, e <code>!false</code> vira <code>true</code>.</li>
</ul>

<pre><code>let idade = 20;
let tem_cnh = true;
let esta_bloqueado = false;

let pode_alugar_carro = idade &gt;= 18 &amp;&amp; tem_cnh &amp;&amp; !esta_bloqueado; // true!</code></pre>

<h3>4. Conversão Explícita de Tipos com <code>as</code></h3>
<p>Lembra que o Rust é fortemente tipado e proíbe misturar tipos numéricos diferentes por acidente? Se você tiver duas variáveis inteiras <code>i32</code> e quiser calcular uma média com casas decimais (<code>f64</code>), você converte explicitamente cada uma usando a palavra-chave <strong><code>as</code></strong> ("como"):</p>

<pre><code>fn main() {
    let total_pontos: i32 = 25;
    let partidas: i32 = 4;

    // ❌ `total_pontos / partidas` daria 6 (divisão inteira)!
    // ✅ Convertendo ambos para f64 antes de dividir:
    let media: f64 = (total_pontos as f64) / (partidas as f64);
    println!("Média precisa: {}", media); // 6.25
}</code></pre>

<h3>5. Overflow Seguro: O que Acontece Quando a Caixa Transborda?</h3>
<p>Imagine uma variável <code>u8</code>, cuja faixa vai de <code>0</code> até <code>255</code>. O que acontece se ela vale <code>255</code> e somamos <code>+ 1</code>? Isso se chama <strong>Integer Overflow</strong> (estouro de inteiro).</p>
<p>Em C/C++, o número dá a volta silenciosamente para <code>0</code> ou causa comportamento imprevisível (o que já derrubou foguetes reais e gerou falhas bancárias!). Em Rust:</p>
<ul>
  <li>Durante o desenvolvimento (modo Debug), o Rust <strong>detecta o estouro na hora</strong> e interrompe o programa com um aviso claro em vez de calcular valores falsos!</li>
  <li>E quando você quer controlar o estouro profissionalmente, o Rust oferece métodos explícitos cristalinos:
    <ul>
      <li><code>255_u8.saturating_add(10)</code> &rarr; Trava no teto máximo (devolve <code>255</code>, ótimo para volume de áudio ou brilho de tela!).</li>
      <li><code>255_u8.wrapping_add(1)</code> &rarr; Dá a volta intencionalmente para <code>0</code> (útil em criptografia).</li>
      <li><code>255_u8.checked_add(1)</code> &rarr; Avisa com segurança que a conta estourou (veremos <code>Option</code> mais adiante!).</li>
    </ul>
  </li>
</ul>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "%",
                meaning: "Operador de resto (módulo): retorna o que sobra de uma divisão inteira (ex.: 10 % 3 == 1).",
            },
            SyntaxItem {
                token: "==",
                meaning: "Comparação de igualdade (retorna true ou false). Não confunda com '=' de atribuição!",
            },
            SyntaxItem {
                token: "&& e ||",
                meaning: "Conectivos lógicos E (ambos verdadeiros) e OU (pelo menos um verdadeiro).",
            },
            SyntaxItem {
                token: "!valor",
                meaning: "Operador de negação lógica: inverte true para false e vice-versa.",
            },
            SyntaxItem {
                token: "x as f64",
                meaning: "Conversão explícita (cast) de um tipo primitivo numérico para outro.",
            },
        ],
        tips: &[
            "Avaliação em curto-circuito (short-circuit): em 'A && B', se A já for false, o Rust nem perde tempo calculando B! Em 'A || B', se A já for true, B também não é executado.",
            "Ao converter um decimal f64 para inteiro com 'as i32' (ex.: 9.9 as i32), o Rust TRUNCA (corta) a parte decimal, resultando em 9 — ele não arredonda para 10! Para arredondar, use '9.9_f64.round() as i32'.",
            "Use parênteses sempre que quiser deixar a ordem das contas 100% óbvia para quem lê: '(a + b) * c' é muito mais claro que depender da memória sobre precedência.",
        ],
        qa: &[
            QaItem {
                question: "Por que o Rust não converte i32 para f64 automaticamente como outras linguagens?",
                answer: "Porque conversões implícitas escondem armadilhas graves! Por exemplo, um inteiro grande de 64 bits (i64) convertido silenciosamente para f64 pode perder precisão nos últimos dígitos sem você perceber. Exigindo 'as f64', o Rust garante que toda conversão foi uma escolha consciente sua.",
            },
            QaItem {
                question: "Qual a diferença entre '=' e '=='?",
                answer: "Um único '=' guarda um valor em uma variável (let x = 5;). Dois sinais '==' fazem uma pergunta comparativa ('x é igual a 5?'), devolvendo true ou false. Felizmente, se você digitar '=' dentro de uma condição em Rust, o compilador avisa imediatamente!",
            },
            QaItem {
                question: "O que acontece se eu dividir um número inteiro por zero (10 / 0)?",
                answer: "Se o zero for literal no código, o compilador nem deixa compilar! Se o zero vier de uma variável em tempo de execução, o Rust encerra o programa de forma controlada (panic: attempt to divide by zero) em vez de travar o sistema operacional.",
            },
        ],
        quiz: Quiz {
            question: "Qual será o valor das variáveis `a` e `b` em: `let a = 9 / 2; let b = (9 as f64) / 2.0;`?",
            options: &[
                "`a` vale 4.5 e `b` vale 4.5",
                "`a` vale 4 e `b` vale 4.5",
                "`a` vale 5 (arredondado) e `b` vale 4.5",
                "O código não compila porque 9 não é divisível por 2.",
            ],
            correct_index: 1,
            explanation: "`9 / 2` envolve dois inteiros (`i32`), realizando divisão inteira que descarta a fração e resulta em `4`. Já `(9 as f64) / 2.0` opera sobre valores de ponto flutuante (`f64`), preservando as casas decimais (`4.5`).",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Calculadora de Média Precisa e Aprovação</h4>
<p>Um sistema escolar somou <code>25</code> pontos de um aluno em <code>4</code> provas, além de um bônus extra de <code>6</code> pontos de participação. Complete os cálculos usando conversões e lógica booleana:</p>
<ol>
  <li>Calcule <code>media</code> (tipo <code>f64</code>) convertendo <code>soma_notas</code> e <code>provas</code> com <code>as f64</code> para obter <code>6.25</code> (e não <code>6</code>!).</li>
  <li>Calcule <code>bonus_eh_par</code> (tipo <code>bool</code>) verificando se o resto da divisão de <code>bonus</code> por <code>2</code> é igual a <code>0</code> (usando <code>%</code> e <code>==</code>).</li>
  <li>Calcule <code>aprovado</code> (tipo <code>bool</code>): o aluno é aprovado se <code>media &gt;= 7.0</code> <strong>OU</strong> (<code>||</code>) se <code>media &gt;= 6.0 &amp;&amp; bonus_eh_par</code>.</li>
  <li>Exiba as 3 linhas exatas no console:
    <ul>
      <li><code>Media exata: 6.25</code></li>
      <li><code>Bonus par: true</code></li>
      <li><code>Aprovado final: true</code></li>
    </ul>
  </li>
</ol>
"###,
        starter_code: r###"fn main() {
    let soma_notas: i32 = 25;
    let provas: i32 = 4;
    let bonus: i32 = 6;

    // 1. TODO: Converta `soma_notas` e `provas` para `f64` com `as f64` antes de dividir:
    let media: f64 = 0.0;

    // 2. TODO: Verifique se `bonus` é par usando `% 2 == 0`:
    let bonus_eh_par: bool = false;

    // 3. TODO: Aprovado se `media >= 7.0` OU (`media >= 6.0` E `bonus_eh_par`):
    let aprovado: bool = false;

    println!("Media exata: {}", media);
    println!("Bonus par: {}", bonus_eh_par);
    println!("Aprovado final: {}", aprovado);
}
"###,
        test_harness: r###"
#[test]
fn verifica_operadores_e_conversao() {
    main();
}
"###,
        expected_stdout: &[
            "Media exata: 6.25",
            "Bonus par: true",
            "Aprovado final: true",
        ],
        required_patterns: &["as f64", "%", "||", "&&"],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Para a média decimal: let media: f64 = (soma_notas as f64) / (provas as f64);",
            "Para verificar se o bônus é par: let bonus_eh_par: bool = bonus % 2 == 0;",
            "Para a regra de aprovação: let aprovado: bool = media >= 7.0 || (media >= 6.0 && bonus_eh_par);",
        ],
        solution_code: r###"fn main() {
    let soma_notas: i32 = 25;
    let provas: i32 = 4;
    let bonus: i32 = 6;

    let media: f64 = (soma_notas as f64) / (provas as f64);
    let bonus_eh_par: bool = bonus % 2 == 0;
    let aprovado: bool = media >= 7.0 || (media >= 6.0 && bonus_eh_par);

    println!("Media exata: {}", media);
    println!("Bonus par: {}", bonus_eh_par);
    println!("Aprovado final: {}", aprovado);
}
"###,
        solution_explanation: "Convertemos os dois inteiros i32 para f64 com 'as f64' antes da divisão para obter 6.25 em vez da divisão inteira 6. Em seguida, usamos o operador módulo '%' para testar paridade e combinamos '||' e '&&' para expressar a regra composta de aprovação.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 06 — CONDICIONAIS: IF, ELSE IF, ELSE COMO EXPRESSÃO
    // =========================================================================
    Lesson {
        id: "06-condicionais-if",
        number: 6,
        track_number: 2,
        track_title: "Trilha 2: Lógica, Controle de Fluxo e Funções",
        title: "Tomando Decisões com if, else if e else",
        subtitle: "Desvios condicionais seguros e o superpoder do if como expressão que retorna valor",
        level: "Básico",
        estimated_minutes: 30,
        theory_html: r###"
<h3>Ensinando o Programa a Escolher Caminhos</h3>
<p>Até agora, nossos programas seguiam uma estrada reta: executavam todas as linhas da primeira até a última. Mas na vida real um software precisa tomar decisões a todo instante: <em>"SE a senha estiver correta, libere o acesso; SENÃO, mostre um aviso de erro"</em>.</p>

<p>Para criar bifurcações no fluxo do programa, usamos as palavras-chave <strong><code>if</code></strong> ("se"), <strong><code>else if</code></strong> ("senão, se") e <strong><code>else</code></strong> ("senão"):</p>

<div class="mem-diagram"><pre>
               [ bateria &lt; 20 ? ]
                 /            \
           (true)              (false)
             /                    \
   "Modo Economia!"        [ bateria == 100 ? ]
                             /            \
                       (true)              (false)
                         /                    \
               "Carga Completa!"         "Uso Normal"
</pre></div>

<pre><code>fn main() {
    let bateria = 15;

    if bateria &lt; 20 {
        println!("Alerta: Modo de economia ativado!");
    } else if bateria == 100 {
        println!("Carga completa! Pode desconectar o carregador.");
    } else {
        println!("Bateria em uso normal ({}%).", bateria);
    }
}</code></pre>

<h3>Duas Regras de Ouro do <code>if</code> em Rust</h3>
<ol>
  <li><strong>Sem parênteses desnecessários, mas chaves obrigatórias:</strong> Diferente de C, Java ou JavaScript, em Rust <strong>não colocamos parênteses</strong> ao redor da condição (escrevemos <code>if bateria &lt; 20 {</code> em vez de <code>if (bateria &lt; 20)</code>). Em compensação, as chaves <code>{ ... }</code> são <strong>sempre obrigatórias</strong>, evitando bugs famosos de linhas soltas!</li>
  <li><strong>A condição PRECISA ser um <code>bool</code> verdadeiro:</strong> Em algumas linguagens, você pode escrever <code>if numero { ... }</code> e a linguagem tenta "adivinhar" se o número equivale a verdadeiro ou falso. O Rust proíbe essa ambiguidade! Você deve escrever explicitamente o que quer testar: <code>if numero != 0 { ... }</code>.</li>
</ol>

<h3>O Superpoder do Rust: <code>if</code> é uma Expressão!</h3>
<p>Na maioria das linguagens antigas, <code>if</code> serve apenas para executar ações. Em Rust, um bloco <code>if / else</code> <strong>produz um valor</strong>! Isso significa que você pode colocar um <code>if</code> diretamente do lado direito de um <code>let</code> para inicializar uma variável imutável com segurança e elegância:</p>

<pre><code>fn main() {
    let nota = 8.5;

    // Veja que coisa linda: `status` nasce imutável já com o valor escolhido pelo `if`!
    let status = if nota &gt;= 7.0 {
        "Aprovado"      // Repare: SEM ponto e vírgula aqui dentro!
    } else {
        "Recuperação"   // SEM ponto e vírgula aqui também!
    };                  // O ponto e vírgula fica aqui no final, fechando o `let`!

    println!("Resultado do aluno: {}", status);
}</code></pre>

<div class="callout warn">
  <strong>Regra fundamental do <code>if</code> como expressão:</strong> Quando você guarda o resultado de um <code>if / else</code> em uma variável, <strong>todos os caminhos (ramos) devem devolver exatamente o MESMO tipo de dado</strong>! Você não pode devolver um número <code>10</code> no bloco <code>if</code> e um texto <code>"dez"</code> no bloco <code>else</code>, porque toda variável em Rust precisa ter um único tipo bem definido em tempo de compilação.
</div>

<div class="callout tip">
  <strong>Por que não colocamos <code>;</code> após <code>"Aprovado"</code> dentro das chaves?</strong> Porque em Rust, deixar a última linha de um bloco <code>{ ... }</code> sem ponto e vírgula entrega aquele valor como o resultado do bloco! Se você colocar <code>;</code> dentro das chaves (<code>{ "Aprovado"; }</code>), o valor é descartado e o bloco devolve vazio <code>()</code>. Aprofundaremos essa regra genial na Aula 08!
</div>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "if condicao { ... }",
                meaning: "Executa o bloco entre chaves apenas se 'condicao' (do tipo bool) avaliar para true.",
            },
            SyntaxItem {
                token: "else if outra { ... }",
                meaning: "Testa uma condição alternativa somente se todas as condições anteriores deram false.",
            },
            SyntaxItem {
                token: "else { ... }",
                meaning: "Caminho padrão (fallback): executa quando nenhuma das condições anteriores foi atendida.",
            },
            SyntaxItem {
                token: "let x = if c { a } else { b };",
                meaning: "Usa o if como expressão para inicializar a variável imutável 'x' com 'a' ou 'b' (ambos do mesmo tipo).",
            },
        ],
        tips: &[
            "A ordem dos seus 'else if' importa muito! O Rust avalia de cima para baixo e entra APENAS no primeiro ramo cuja condição seja verdadeira, ignorando todos os demais.",
            "Sempre prefira 'let valor = if ... { ... } else { ... };' em vez de criar 'let mut valor = 0;' antes do if! Assim sua variável já nasce imutável e o compilador garante que você não esqueceu de tratar o caso 'else'.",
            "Se o seu 'if' expressão for curtinho, você pode escrevê-lo em uma única linha limpa: let paridade = if n % 2 == 0 { \"par\" } else { \"ímpar\" };",
        ],
        qa: &[
            QaItem {
                question: "Posso usar um 'if' como expressão para guardar um valor em 'let' SEM escrever a parte do 'else'?",
                answer: "Não! Pense bem: se a condição do 'if' der false e não houver um 'else', qual valor a variável receberia? Nenhum! Por isso, todo 'if' que entrega valor para uma variável precisa obrigatoriamente ter um bloco 'else' do mesmo tipo.",
            },
            QaItem {
                question: "O que acontece se eu colocar parênteses em volta da condição, como 'if (x > 5)'?",
                answer: "O programa até compila, mas o compilador emitirá um aviso educado ('warning: unnecessary parentheses around if condition') incentivando você a manter o estilo limpo padrão do Rust: 'if x > 5'.",
            },
            QaItem {
                question: "Quantos 'else if' posso encadear em sequência?",
                answer: "Quantos quiser! Porém, se você estiver comparando a mesma variável contra 5 ou 6 valores diferentes, o Rust tem uma ferramenta ainda mais poderosa e elegante chamada 'match', que você dominará na Trilha 4!",
            },
        ],
        quiz: Quiz {
            question: "Por que o trecho `let premio = if pontos > 100 { 50 } else { \"nenhum\" };` falha ao compilar em Rust?",
            options: &[
                "Porque não é permitido colocar um `if` depois do sinal `=` em Rust.",
                "Porque faltaram parênteses em volta de `pontos > 100`.",
                "Porque o ramo `if` retorna um inteiro (`i32`) enquanto o ramo `else` retorna um texto (`&str`), e ambos precisam ter o mesmo tipo.",
                "Porque faltou ponto e vírgula dentro das chaves logo após `50`.",
            ],
            correct_index: 2,
            explanation: "Em Rust, toda variável tem um único tipo estático. Quando `if/else` é usado como expressão, todos os ramos devem produzir valores exatamente do mesmo tipo (ambos `i32` ou ambos `&str`).",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Calculadora Inteligente de Frete com <code>if</code> Expressão</h4>
<p>Uma loja online calcula o valor do frete seguindo 3 regras de prioridade:</p>
<ol>
  <li>Se <code>valor_compra &gt;= 200</code>, o frete é grátis (<code>0</code>).</li>
  <li>Senão, se <code>valor_compra &gt;= 100 &amp;&amp; cliente_vip</code>, o frete promocional custa <code>10</code>.</li>
  <li>Caso contrário (<code>else</code>), o frete padrão custa <code>25</code>.</li>
</ol>
<p>No editor ao lado, implemente o cálculo da variável imutável <code>frete</code> usando <strong><code>let frete = if ...</code> como expressão</strong> (sem usar <code>let mut</code>!), some <code>total = valor_compra + frete</code> e imprima:</p>
<ul>
  <li><code>Valor da compra: 180</code></li>
  <li><code>Frete calculado: 10</code></li>
  <li><code>Total a pagar: 190</code></li>
</ul>
"###,
        starter_code: r###"fn main() {
    let valor_compra = 180;
    let cliente_vip = true;

    // TODO: Substitua o `0` abaixo por uma expressão `if / else if / else`
    // que retorne 0, 10 ou 25 conforme as regras do enunciado:
    let frete = 0;

    let total = valor_compra + frete;

    println!("Valor da compra: {}", valor_compra);
    println!("Frete calculado: {}", frete);
    println!("Total a pagar: {}", total);
}
"###,
        test_harness: r###"
#[test]
fn verifica_condicional_frete() {
    main();
}
"###,
        expected_stdout: &[
            "Valor da compra: 180",
            "Frete calculado: 10",
            "Total a pagar: 190",
        ],
        required_patterns: &["let frete = if", "else if", "else"],
        forbidden_patterns: &["todo!()", "unimplemented!()", "let mut frete"],
        hints: &[
            "Comece com: let frete = if valor_compra >= 200 { 0 } ...",
            "Adicione a condição intermediária: else if valor_compra >= 100 && cliente_vip { 10 }",
            "Feche com 'else { 25 };' — lembre-se: sem ponto e vírgula depois do 0, 10 e 25 dentro das chaves, apenas um ';' no final de tudo!",
        ],
        solution_code: r###"fn main() {
    let valor_compra = 180;
    let cliente_vip = true;

    let frete = if valor_compra >= 200 {
        0
    } else if valor_compra >= 100 && cliente_vip {
        10
    } else {
        25
    };

    let total = valor_compra + frete;

    println!("Valor da compra: {}", valor_compra);
    println!("Frete calculado: {}", frete);
    println!("Total a pagar: {}", total);
}
"###,
        solution_explanation: "Usamos 'let frete = if ... else if ... else ...;' como expressão para calcular o frete sem precisar de variável mutável. Como valor_compra é 180 (< 200, porém >= 100) e cliente_vip é true, o segundo ramo é escolhido, entregando o valor 10 e totalizando 190.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 07 — LAÇOS DE REPETIÇÃO: LOOP, WHILE E FOR
    // =========================================================================
    Lesson {
        id: "07-lacos-repeticao",
        number: 7,
        track_number: 2,
        track_title: "Trilha 2: Lógica, Controle de Fluxo e Funções",
        title: "Laços de Repetição: loop, while e for",
        subtitle: "Automatizando tarefas repetitivas com loop (break com valor e labels), while e for com intervalos",
        level: "Básico",
        estimated_minutes: 35,
        theory_html: r###"
<h3>O Maior Dom do Computador: Repetir sem Cansar</h3>
<p>Se humanos odeiam trabalho repetitivo, computadores nasceram para isso! Executar um bloco de código 10 vezes ou 10 milhões de vezes leva frações de segundo usando um <strong>laço de repetição</strong> (<em>loop</em>). O Rust oferece três estruturas de repetição sob medida para cada situação:</p>

<table>
  <thead>
    <tr>
      <th>Laço</th>
      <th>Quando escolher?</th>
      <th>Exemplo típico</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong><code>loop</code></strong></td>
      <td>Repetir indefinidamente até uma ordem explícita de parada (<code>break</code>), podendo devolver um valor calculado!</td>
      <td>Tentar reconectar a um servidor ou buscar o primeiro número que satisfaz uma meta.</td>
    </tr>
    <tr>
      <td><strong><code>while</code></strong></td>
      <td>Repetir <em>enquanto</em> uma condição booleana continuar verdadeira.</td>
      <td>Enquanto houver combustível no foguete, continue subindo.</td>
    </tr>
    <tr>
      <td><strong><code>for</code></strong></td>
      <td>Percorrer uma sequência conhecida (intervalo de números ou itens de uma lista). <strong>É o mais usado e seguro em Rust!</strong></td>
      <td>Somar os números de 1 a 100 ou processar cada nota de um array.</td>
    </tr>
  </tbody>
</table>

<h3>1. <code>loop</code>: Repetição Infinita Controlada e <code>break</code> com Valor!</h3>
<p>O comando <code>loop { ... }</code> repete seu bloco para sempre até encontrar a palavra <strong><code>break</code></strong> ("pare e saia do laço!"). Já a palavra <strong><code>continue</code></strong> pula o restante da volta atual e vai direto para a próxima volta.</p>

<p>Assim como o <code>if</code>, o <code>loop</code> em Rust também é uma <strong>expressão</strong>! Você pode entregar um resultado para fora do laço escrevendo <code>break resultado;</code>:</p>

<pre><code>fn main() {
    let mut tentativas = 0;

    // O laço roda até `tentativas` chegar a 3, e então DEVOLVE `tentativas * 10`!
    let pontuacao = loop {
        tentativas += 1;
        if tentativas == 3 {
            break tentativas * 10; // Sai do loop entregando o valor 30!
        }
    };

    println!("Pontuação obtida: {}", pontuacao);
}</code></pre>

<div class="callout info">
  <strong>Rótulos de Laço (Loop Labels <code>'nome:</code>):</strong> E se você tiver um laço dentro de outro laço (por exemplo, percorrendo linhas e colunas de um tabuleiro) e quiser parar o laço de <em>fora</em> de uma vez só? Em Rust você pode batizar o laço externo com uma aspa simples no início, como <code>'tabuleiro: loop { ... }</code>, e lá dentro chamar <code>break 'tabuleiro;</code>! Zero gambiarras com variáveis extras!
</div>

<pre><code>fn main() {
    let mut linha = 1;
    'externo: loop {
        let mut coluna = 1;
        loop {
            if linha == 2 &amp;&amp; coluna == 2 {
                println!("Alvo encontrado em ({}, {})! Encerrando tudo.", linha, coluna);
                break 'externo; // Sai dos DOIS laços instantaneamente!
            }
            coluna += 1;
            if coluna &gt; 3 { break; } // Sai apenas do laço interno
        }
        linha += 1;
    }
}</code></pre>

<h3>2. <code>while</code>: Repetindo Enquanto a Condição for Verdadeira</h3>
<p>Antes de cada volta, o <code>while</code> testa uma condição booleana. Se for <code>true</code>, executa o bloco; assim que virar <code>false</code>, encerra o laço:</p>

<pre><code>fn main() {
    let mut contagem = 3;
    while contagem &gt; 0 {
        println!("Lançamento em {}...", contagem);
        contagem -= 1;
    }
    println!("Decolar! 🚀");
}</code></pre>

<h3>3. <code>for</code> com Intervalos (Ranges) e Coleções: Segurança Total!</h3>
<p>Em linguagens antigas como C, para percorrer um array era comum controlar um índice manual em um <code>while</code> — e errar por 1 número causava bugs graves ou lentidão. Em Rust, o laço <strong><code>for</code></strong> percorre coleções e intervalos diretamente, de forma rápida e 100% à prova de erros de índice:</p>

<ul>
  <li><strong>Intervalo exclusivo <code>1..5</code>:</strong> Começa em <code>1</code> e para <em>antes</em> do <code>5</code> (gera: <code>1, 2, 3, 4</code>).</li>
  <li><strong>Intervalo inclusivo <code>1..=5</code> (com sinal de igual!):</strong> Começa em <code>1</code> e <em>inclui</em> o <code>5</code> (gera: <code>1, 2, 3, 4, 5</code>).</li>
  <li><strong>Ordem reversa <code>.rev()</code>:</strong> Inverte qualquer intervalo! <code>(1..=3).rev()</code> gera <code>3, 2, 1</code>.</li>
</ul>

<pre><code>fn main() {
    // 1. Contagem regressiva limpa com intervalo inclusivo invertido:
    for segundo in (1..=3).rev() {
        println!("T-menos {}", segundo);
    }

    // 2. Percorrendo todos os itens de um array sem precisar lidar com índices [i]:
    let temperaturas = [21.5, 23.0, 19.8];
    for temp in temperaturas {
        println!("Leitura registrada: {} °C", temp);
    }
}</code></pre>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "loop { ... }",
                meaning: "Inicia um laço infinito que repete até encontrar um comando 'break'.",
            },
            SyntaxItem {
                token: "break valor;",
                meaning: "Interrompe o 'loop' imediatamente e entrega 'valor' como resultado da expressão.",
            },
            SyntaxItem {
                token: "'rotulo: loop",
                meaning: "Dá um nome a um laço externo para que 'break 'rotulo;' possa encerrá-lo de dentro de laços aninhados.",
            },
            SyntaxItem {
                token: "0..5 vs 0..=5",
                meaning: "Intervalo exclusivo (0, 1, 2, 3, 4) versus intervalo inclusivo (0, 1, 2, 3, 4, 5).",
            },
            SyntaxItem {
                token: "(1..=5).rev()",
                meaning: "Inverte a direção do intervalo para percorrer de trás para frente (5, 4, 3, 2, 1).",
            },
        ],
        tips: &[
            "Cuidado clássico com 'while': garanta sempre que alguma variável da condição seja atualizada dentro do bloco! Se escrever 'while x > 0' e esquecer de diminuir 'x', o programa ficará preso em um laço infinito.",
            "Se você usar 'for' apenas para repetir uma ação N vezes e não precisar usar o número da volta, chame a variável de '_' (sublinhado): 'for _ in 0..5 { println!(\"Oi!\"); }'.",
            "Apenas o 'loop' puro suporta retornar valor com 'break valor;'. Em laços 'while' e 'for', 'break;' serve apenas para parar a repetição (pois o laço poderia terminar naturalmente com 0 voltas sem passar pelo break!).",
        ],
        qa: &[
            QaItem {
                question: "Por que '0..5' vai de 0 até 4 (5 elementos) e não até 5?",
                answer: "Porque em programação com índices baseados em zero, um array de tamanho 5 tem índices 0, 1, 2, 3 e 4! Assim, '0..tamanho' gera exatamente os N elementos válidos sem precisar escrever 'tamanho - 1'. Quando você quiser incluir a ponta final, basta usar '0..=5'.",
            },
            QaItem {
                question: "Qual a diferença entre 'break' e 'continue' dentro de um laço?",
                answer: "'break' encerra o laço por completo e pula para a primeira linha fora das chaves do laço. Já 'continue' encerra apenas a VOLTA atual, voltando imediatamente para o topo do laço para iniciar a próxima repetição.",
            },
            QaItem {
                question: "O laço 'for' em Rust é mais lento que um laço manual estilo C?",
                answer: "Pelo contrário: em Rust, o 'for' frequentemente é MAIS RÁPIDO! Como o compilador sabe de antemão os limites exatos do iterador, ele consegue eliminar verificações repetidas de limite (bounds checks) a cada volta, uma filosofia do Rust chamada 'Abstrações de Custo Zero'.",
            },
        ],
        quiz: Quiz {
            question: "Quantas vezes o texto será impresso em `for n in 1..=4 { println!(\"{}\", n); }` e quais números aparecerão?",
            options: &[
                "3 vezes: 1, 2, 3",
                "4 vezes: 1, 2, 3, 4",
                "4 vezes: 0, 1, 2, 3",
                "5 vezes: 0, 1, 2, 3, 4",
            ],
            correct_index: 1,
            explanation: "O operador `..=` cria um intervalo INCLUSIVO nas duas pontas: começa em `1` e inclui o `4`, produzindo exatamente os 4 números `1, 2, 3, 4`.",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Somador de Pares e Caçador de Potências</h4>
<p>Vamos praticar os dois laços mais idiomáticos do Rust no mesmo programa:</p>
<ol>
  <li>Use um laço <strong><code>for</code></strong> com o intervalo inclusivo <code>1..=10</code> para somar na variável <code>soma_pares</code> apenas os números pares desse intervalo (<code>2 + 4 + 6 + 8 + 10 = 30</code>).</li>
  <li>Use um <strong><code>loop</code></strong> como expressão (<code>let potencia = loop { ... };</code>) dobrando a variável <code>atual</code> a cada volta (<code>atual *= 2;</code>) e, assim que <code>atual &gt; 50</code>, saia do laço devolvendo o valor com <code>break atual;</code> (encontrando <code>64</code>).</li>
  <li>Imprima as duas linhas exatas:
    <ul>
      <li><code>Soma dos pares de 1 a 10: 30</code></li>
      <li><code>Primeira potencia maior que 50: 64</code></li>
    </ul>
  </li>
</ol>
"###,
        starter_code: r###"fn main() {
    let mut soma_pares = 0;

    // 1. TODO: Percorra de 1 até 10 (inclusivo, usando 1..=10) com `for`
    // e some em `soma_pares` apenas quando `n % 2 == 0`:

    let mut atual = 1;
    // 2. TODO: Use `let potencia = loop { ... };` dobrando `atual` (`atual *= 2;`)
    // até que `atual > 50`, retornando-o com `break atual;`:
    let potencia = 0;

    println!("Soma dos pares de 1 a 10: {}", soma_pares);
    println!("Primeira potencia maior que 50: {}", potencia);
}
"###,
        test_harness: r###"
#[test]
fn verifica_lacos_repeticao() {
    main();
}
"###,
        expected_stdout: &[
            "Soma dos pares de 1 a 10: 30",
            "Primeira potencia maior que 50: 64",
        ],
        required_patterns: &["for ", "1..=10", "loop", "break"],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Para o laço for: for n in 1..=10 { if n % 2 == 0 { soma_pares += n; } }",
            "Para o loop com retorno de valor: let potencia = loop { atual *= 2; if atual > 50 { break atual; } };",
            "Verifique: 1 -> 2 -> 4 -> 8 -> 16 -> 32 -> 64 (64 é maior que 50, então break atual devolve 64!).",
        ],
        solution_code: r###"fn main() {
    let mut soma_pares = 0;

    for n in 1..=10 {
        if n % 2 == 0 {
            soma_pares += n;
        }
    }

    let mut atual = 1;
    let potencia = loop {
        atual *= 2;
        if atual > 50 {
            break atual;
        }
    };

    println!("Soma dos pares de 1 a 10: {}", soma_pares);
    println!("Primeira potencia maior que 50: {}", potencia);
}
"###,
        solution_explanation: "O laço 'for n in 1..=10' percorre de 1 a 10 sem risco de errar limites, filtrando os pares com 'n % 2 == 0' (2+4+6+8+10 = 30). Já 'let potencia = loop { ... }' dobra 'atual' repetidamente e usa 'break atual;' para encerrar o laço entregando 64 diretamente para a variável imutável 'potencia'.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 08 — FUNÇÕES, ESCOPO E EXPRESSÕES VS. DECLARAÇÕES
    // =========================================================================
    Lesson {
        id: "08-funcoes-expressoes",
        number: 8,
        track_number: 2,
        track_title: "Trilha 2: Lógica, Controle de Fluxo e Funções",
        title: "Funções, Escopo e Expressões vs. Declarações",
        subtitle: "Criando blocos reutilizáveis com fn, parâmetros tipados, retorno sem ; e return antecipado",
        level: "Básico",
        estimated_minutes: 40,
        theory_html: r###"
<h3>O Que é uma Função? Sua Fábrica Particular de Soluções</h3>
<p>Imagine que você precisa calcular o imposto de um produto em 15 lugares diferentes do seu programa. Copiar e colar as mesmas 5 linhas de código 15 vezes seria um pesadelo: se a regra do imposto mudasse amanhã, você teria que caçar e atualizar todos os 15 lugares sem esquecer nenhum!</p>

<p>Uma <strong>função</strong> (declarada com <code>fn</code>) resolve isso empacotando uma lógica sob um nome próprio. Pense nela como uma <em>máquina de café expresso</em>: você fornece os ingredientes de entrada (<strong>parâmetros</strong>), a máquina executa o processo lá dentro e entrega a xícara pronta na saída (<strong>valor de retorno</strong>).</p>

<pre><code>// Definimos a função uma única vez (fora do main, antes ou depois dele!):
fn somar(a: i32, b: i32) -&gt; i32 {
    a + b
}

fn main() {
    // E podemos chamá-la quantas vezes quisermos com valores (argumentos) diferentes!
    let resultado1 = somar(10, 25);
    let resultado2 = somar(100, 400);
    println!("Resultados: {} e {}", resultado1, resultado2);
}</code></pre>

<h3>O Contrato da Assinatura: Parâmetros e Seta de Retorno (<code>-&gt;</code>)</h3>
<p>Olhe com carinho para a primeira linha da função: <code>fn somar(a: i32, b: i32) -&gt; i32</code>. Chamamos isso de <strong>assinatura da função</strong>:</p>
<ul>
  <li><strong>Parâmetros sempre tipados:</strong> Dentro do corpo de uma função o Rust infere tipos, mas nos <strong>parâmetros de entrada</strong> você <em>sempre</em> escreve o tipo (<code>a: i32, b: i32</code>).</li>
  <li><strong>Tipo de retorno (<code>-&gt; Tipo</code>):</strong> Se a função devolve uma resposta, indicamos o tipo após uma seta <code>-&gt;</code>. Se a função apenas executa uma ação (como exibir um banner) e não devolve nada, basta omitir a seta <code>-&gt;</code> (o que equivale a devolver o tipo unidade vazio <code>()</code>).</li>
</ul>

<div class="callout info">
  <strong>Por que o Rust exige tipos explícitos na assinatura?</strong> Porque a assinatura funciona como um <em>contrato público</em>! Qualquer programador que bater o olho apenas na primeira linha <code>fn calcular_frete(peso_kg: f64, expresso: bool) -&gt; f64</code> entende na hora o que precisa enviar e o que vai receber, sem precisar ler uma única linha do código interno!
</div>

<h3>A Virada de Chave em Rust: Declarações vs. Expressões!</h3>
<p>Rust é uma <strong>linguagem orientada a expressões</strong>. Entender a diferença entre uma <em>Declaração</em> e uma <em>Expressão</em> vai fazer você ler código Rust como um veterano:</p>

<ul>
  <li><strong>Declaração (<em>Statement</em> — termina com <code>;</code>):</strong> É uma ordem que realiza uma ação, mas <strong>não produz valor</strong>. Exemplo: <code>let x = 5;</code>.</li>
  <li><strong>Expressão (<em>Expression</em> — NÃO tem <code>;</code> no final!):</strong> É algo que calcula e <strong>se transforma em um valor</strong>! Exemplos: <code>5 + 3</code>, uma chamada <code>somar(2, 2)</code>, um bloco <code>if/else</code>, ou qualquer bloco entre chaves <code>{ ... }</code> cuja última linha não tenha ponto e vírgula!</li>
</ul>

<div class="mem-diagram"><pre>
  fn dobro(n: i32) -&gt; i32 {
      n * 2      // &lt;-- SEM ponto e vírgula! É uma EXPRESSÃO: devolve o i32 calculado! ✅
  }

  fn dobro_errado(n: i32) -&gt; i32 {
      n * 2;     // &lt;-- COM ponto e vírgula! Virou DECLARAÇÃO: descarta o número e devolve ()! ❌
  }              //     Erro do compilador: "expected `i32`, found `()` — help: remove this semicolon"
</pre></div>

<p>Isso funciona até em blocos comuns dentro do <code>main</code> para organizar cálculos intermediários sem poluir o resto da função:</p>

<pre><code>fn main() {
    let preco_final = {
        let base = 100;
        let taxa = 15;
        base + taxa // Sem `;` -&gt; este valor (115) sai do bloco direto para `preco_final`!
    };
    // Aqui fora, `base` e `taxa` já nem existem mais na memória (saíram de ESCOPO!).
    println!("Preço final: {}", preco_final);
}</code></pre>

<h3>Escopo de Variáveis e Retorno Antecipado com <code>return</code></h3>
<ul>
  <li><strong>Escopo (<em>Scope</em>):</strong> Uma variável só vive dentro do par de chaves <code>{ ... }</code> onde foi criada! Quando o bloco chega na chave de fechamento <code>}</code>, todas as variáveis locais daquela função deixam de existir imediatamente. Uma função não enxerga as variáveis locais de outra função — elas se comunicam de forma limpa através de parâmetros e retornos!</li>
  <li><strong>Quando usar a palavra <code>return</code>?</strong> Em Rust, deixamos a última linha da função sem <code>return</code> e sem <code>;</code> como retorno natural. Usamos a palavra-chave <strong><code>return valor;</code></strong> especificamente quando queremos <strong>sair mais cedo</strong> da função (por exemplo, em uma validação logo na entrada):</li>
</ul>

<pre><code>fn dividir_seguro(numerador: f64, denominador: f64) -&gt; f64 {
    if denominador == 0.0 {
        return 0.0; // Saída antecipada! Nem executa o resto da função.
    }

    numerador / denominador // Retorno final idiomático do Rust (sem `return` e sem `;`)!
}</code></pre>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "fn nome(p: Tipo) -> Retorno",
                meaning: "Declara uma função com parâmetro tipado 'p' e tipo de saída 'Retorno' após a seta '->'.",
            },
            SyntaxItem {
                token: "expressao_final",
                meaning: "Última linha de um bloco ou função SEM ponto e vírgula: entrega seu valor automaticamente como retorno.",
            },
            SyntaxItem {
                token: "return valor;",
                meaning: "Encerra a execução da função antecipadamente naquele exato ponto, devolvendo 'valor'.",
            },
            SyntaxItem {
                token: "nome(arg1, arg2)",
                meaning: "Chamada (invocação) da função passando os argumentos correspondentes aos parâmetros.",
            },
        ],
        tips: &[
            "Você pode definir funções auxiliares tanto ANTES quanto DEPOIS de 'fn main()' no arquivo — o compilador Rust enxerga todas sem exigir ordem específica!",
            "Se o compilador disser 'mismatched types: expected i32, found ()', 99% das vezes você colocou um ponto e vírgula ';' sem querer na última linha da função ou dentro dos ramos de um 'if' de retorno!",
            "Funções pequenas com nomes expressivos em snake_case (como 'calcular_desconto_vip' ou 'converter_celsius_fahrenheit') tornam seu código autoexplicativo, quase como ler um texto em português.",
        ],
        qa: &[
            QaItem {
                question: "Escrever 'return a + b;' na última linha da função é proibido?",
                answer: "Não é proibido — o código compila e funciona igual! Porém, a convenção universal da comunidade Rust (e da ferramenta oficial de boas práticas 'cargo clippy') é omitir 'return' e ';' na expressão final, reservando a palavra 'return' apenas para saídas antecipadas no meio da função.",
            },
            QaItem {
                question: "Posso ter duas funções com o mesmo nome recebendo tipos diferentes (sobrecarga)?",
                answer: "Não diretamente com 'fn' soltas! O Rust evita sobrecarga tradicional de nomes para que nunca haja dúvida sobre qual função está sendo chamada. Mais adiante você verá como Traits e Generics resolvem isso de forma muito mais segura e elegante.",
            },
            QaItem {
                question: "Uma função pode retornar mais de um valor ao mesmo tempo?",
                answer: "Sim! Basta retornar uma Tupla! Por exemplo: 'fn dividir_com_resto(a: i32, b: i32) -> (i32, i32) { (a / b, a % b) }'. Quem chama pode desempacotar na hora com 'let (quociente, resto) = dividir_com_resto(10, 3);'!",
            },
        ],
        quiz: Quiz {
            question: "O que acontece ao compilar a função `fn triplo(x: i32) -> i32 { x * 3; }` (repare no ponto e vírgula após `x * 3`)?",
            options: &[
                "Compila normalmente e retorna o triplo de x.",
                "Compila normalmente, mas retorna 0.",
                "Erro de compilação: a função prometeu retornar `i32`, mas o `;` transformou `x * 3` em uma declaração que retorna o tipo vazio `()`.",
                "Erro de compilação porque funções em Rust só podem ser declaradas dentro de `fn main()`.",
            ],
            correct_index: 2,
            explanation: "O ponto e vírgula ao final de `x * 3;` descarta o valor calculado, fazendo o bloco da função resultar no tipo unidade `()`. Como a assinatura promete `-> i32`, o compilador aponta incompatibilidade de tipos e sugere remover o `;`!",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Módulo de Conversão e Classificação Climática</h4>
<p>Agora você vai implementar suas próprias funções reutilizáveis! Complete as duas funções no editor (nossos testes automáticos vão chamar suas funções diretamente com vários valores diferentes!):</p>
<ol>
  <li><strong><code>fn celsius_para_fahrenheit(c: f64) -&gt; f64</code>:</strong> Deve retornar o resultado da fórmula <code>c * 1.8 + 32.0</code> usando retorno implícito de expressão (sem <code>;</code> na última linha!).</li>
  <li><strong><code>fn classificar_clima(temp_c: i32) -&gt; &amp;'static str</code>:</strong>
    <ul>
      <li>Se <code>temp_c &lt; 0</code>, retorne <code>"Congelante"</code>;</li>
      <li>Se <code>temp_c &lt;= 28</code> (entre 0 e 28), retorne <code>"Agradavel"</code>;</li>
      <li>Caso contrário (acima de 28), retorne <code>"Quente"</code>.</li>
    </ul>
  </li>
  <li>No <code>fn main()</code>, mantenha as chamadas que imprimem:
    <ul>
      <li><code>25C em Fahrenheit: 77</code></li>
      <li><code>Clima para 25C: Agradavel</code></li>
    </ul>
  </li>
</ol>
"###,
        starter_code: r###"fn celsius_para_fahrenheit(c: f64) -> f64 {
    // TODO: Retorne `c * 1.8 + 32.0` como expressão (sem ponto e vírgula no final!)
    0.0
}

fn classificar_clima(temp_c: i32) -> &'static str {
    // TODO: Retorne "Congelante" (< 0), "Agradavel" (<= 28) ou "Quente" (> 28)
    ""
}

fn main() {
    let temp_f = celsius_para_fahrenheit(25.0);
    let classe = classificar_clima(25);

    println!("25C em Fahrenheit: {}", temp_f);
    println!("Clima para 25C: {}", classe);
}
"###,
        test_harness: r###"
#[test]
fn testa_celsius_para_fahrenheit() {
    assert!((celsius_para_fahrenheit(0.0) - 32.0).abs() < 1e-6);
    assert!((celsius_para_fahrenheit(25.0) - 77.0).abs() < 1e-6);
    assert!((celsius_para_fahrenheit(100.0) - 212.0).abs() < 1e-6);
}

#[test]
fn testa_classificar_clima() {
    assert_eq!(classificar_clima(-5), "Congelante");
    assert_eq!(classificar_clima(0), "Agradavel");
    assert_eq!(classificar_clima(25), "Agradavel");
    assert_eq!(classificar_clima(28), "Agradavel");
    assert_eq!(classificar_clima(35), "Quente");
}
"###,
        expected_stdout: &[
            "25C em Fahrenheit: 77",
            "Clima para 25C: Agradavel",
        ],
        required_patterns: &[
            "fn celsius_para_fahrenheit",
            "fn classificar_clima",
            "->",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Em celsius_para_fahrenheit, substitua '0.0' apenas por: c * 1.8 + 32.0 (sem ponto e vírgula!).",
            "Em classificar_clima, lembre-se de que um bloco if / else if / else inteiro também é uma expressão! Se o último elemento de cada chave não tiver ';', ele já é retornado pela função.",
            "Estrutura de classificar_clima: if temp_c < 0 { \"Congelante\" } else if temp_c <= 28 { \"Agradavel\" } else { \"Quente\" }",
        ],
        solution_code: r###"fn celsius_para_fahrenheit(c: f64) -> f64 {
    c * 1.8 + 32.0
}

fn classificar_clima(temp_c: i32) -> &'static str {
    if temp_c < 0 {
        "Congelante"
    } else if temp_c <= 28 {
        "Agradavel"
    } else {
        "Quente"
    }
}

fn main() {
    let temp_f = celsius_para_fahrenheit(25.0);
    let classe = classificar_clima(25);

    println!("25C em Fahrenheit: {}", temp_f);
    println!("Clima para 25C: {}", classe);
}
"###,
        solution_explanation: "Ambas as funções tiram proveito de expressões sem ponto e vírgula final: 'c * 1.8 + 32.0' entrega o f64 calculado, e a expressão 'if / else if / else' entrega diretamente a fatia de texto estática correspondente à faixa de temperatura.",
        related_project_id: None,
    },
];
