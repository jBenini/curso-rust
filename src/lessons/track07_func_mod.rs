use crate::models::{Lesson, QaItem, Quiz, SyntaxItem};

pub const LESSONS: &[Lesson] = &[
    // =========================================================================
    // AULA 25 — Closures, Captura de Ambiente e as Traits Fn
    // =========================================================================
    Lesson {
        id: "25-closures",
        number: 25,
        track_number: 7,
        track_title: "Trilha 7: Programação Funcional, Iteradores, Arquitetura e Testes",
        title: "Closures, Captura de Ambiente e as Traits Fn",
        subtitle: "Funções anônimas, inferência de tipos, Fn / FnMut / FnOnce e transferência de posse com move",
        level: "Avançado",
        estimated_minutes: 35,
        theory_html: r#"
<h2>O que são Closures em Rust?</h2>
<p>Uma <strong>closure</strong> (fechamento) é uma função anônima que você pode salvar em uma variável, passar como argumento para outras funções ou retornar como resultado. Diferente de funções comuns declaradas com <code>fn</code>, uma closure pode <strong>capturar variáveis do escopo onde foi definida</strong>.</p>

<pre><code>let taxa_iof = 0.038;
// Closure que captura `taxa_iof` do ambiente externo:
let converter_dolar = |valor_usd: f64, cotacao: f64| -&gt; f64 {
    valor_usd * cotacao * (1.0 + taxa_iof)
};

println!("Total em R$: {:.2}", converter_dolar(100.0, 5.10));</code></pre>

<h3>Inferência de Tipos e "Travamento" na Primeira Chamada</h3>
<p>Diferente de <code>fn</code>, closures não exigem anotações explícitas de tipo nos parâmetros nem no retorno — o compilador infere tudo pelo uso. Porém, uma closure não é polimórfica: <strong>na primeira chamada, os tipos concretos ficam fixados</strong>.</p>
<pre><code>let identidade = |x| x;
let texto = identidade(String::from("Rust")); // Fixou: |String| -&gt; String
// let numero = identidade(42); // ERRO DE COMPILAÇÃO! Esperava String, recebeu inteiro.</code></pre>

<h2>Os 3 Modos de Captura e as Traits <code>Fn</code>, <code>FnMut</code> e <code>FnOnce</code></h2>
<p>Nos bastidores, o compilador Rust transforma cada closure em uma <code>struct</code> anônima única contendo os dados capturados, e implementa automaticamente uma ou mais das três traits da biblioteca padrão, escolhendo sempre a forma <strong>menos restritiva possível</strong>:</p>

<table>
  <thead>
    <tr>
      <th>Trait</th>
      <th>Como captura o ambiente</th>
      <th>Assinatura conceitual</th>
      <th>Quantas vezes pode ser chamada?</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>FnOnce</code></td>
      <td>Por valor / posse (<code>T</code>) — consome algo capturado</td>
      <td><code>fn call_once(self, args)</code></td>
      <td>Apenas <strong>uma vez</strong> (consome <code>self</code>)</td>
    </tr>
    <tr>
      <td><code>FnMut</code></td>
      <td>Por referência mutável (<code>&amp;mut T</code>) — altera estado</td>
      <td><code>fn call_mut(&amp;mut self, args)</code></td>
      <td>Várias vezes (exige <code>let mut closure</code>)</td>
    </tr>
    <tr>
      <td><code>Fn</code></td>
      <td>Por referência imutável (<code>&amp;T</code>) ou nada captura</td>
      <td><code>fn call(&amp;self, args)</code></td>
      <td>Várias vezes, inclusive concorrentemente</td>
    </tr>
  </tbody>
</table>

<blockquote>
  <strong>Hierarquia de subtraits:</strong> Toda closure implementa <code>FnOnce</code> (afinal, qualquer função pode ser chamada ao menos uma vez!). Se ela não move nada para fora de si, também implementa <code>FnMut</code>. E se ela nem sequer muta variáveis capturadas, também implementa <code>Fn</code>. Portanto: <code>Fn: FnMut: FnOnce</code>.
</blockquote>

<pre><code>// 1. Fn: apenas lê `fator` (&amp;i32)
let fator = 10;
let multiplicar = |x: i32| x * fator;

// 2. FnMut: modifica `contador` (&amp;mut u32) — note o `let mut`!
let mut contador = 0;
let mut registrar = |evento: &amp;str| {
    contador += 1;
    println!("[#{}] {}", contador, evento);
};
registrar("Login");
registrar("Compra");

// 3. FnOnce: consome `dados` movendo-o para fora com `drop` ou retorno
let dados = vec![1, 2, 3];
let consumir = || {
    let posse_total = dados; // moveu `dados` para dentro e consumiu na chamada
    posse_total.len()
};
println!("Tamanho consumido: {}", consumir());
// consumir(); // ERRO: `consumir` só implementa FnOnce!</code></pre>

<h2>A Palavra-Chave <code>move</code>: Posse vs. Trait Implementada</h2>
<p>Um ponto que confunde até desenvolvedores experientes: <strong>usar <code>move</code> antes da closure força a captura por posse (ownership), mas NÃO transforma automaticamente a closure em apenas <code>FnOnce</code>!</strong></p>
<ul>
  <li><strong><code>move</code> controla COMO as variáveis entram na closure</strong> (movidas para dentro da struct anônima em vez de emprestadas). Isso é essencial quando a closure é retornada de uma função ou enviada para outra thread, pois referências à pilha local ficariam inválidas.</li>
  <li><strong>Qual trait (<code>Fn</code>, <code>FnMut</code>, <code>FnOnce</code>) a closure implementa depende do que o CORPO da closure faz com os dados capturados!</strong> Se uma closure <code>move</code> apenas lê a <code>String</code> que ela agora possui, ela continua implementando <code>Fn</code>! Se ela altera um contador próprio interno, ela implementa <code>FnMut</code>!</li>
</ul>

<pre><code>fn criar_saudador(saudacao: String) -&gt; impl Fn(&amp;str) -&gt; String {
    // `move` transfere a posse de `saudacao` para dentro da closure,
    // permitindo que ela sobreviva ao fim desta função!
    move |nome: &amp;str| format!("{}, {}!", saudacao, nome)
}</code></pre>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: "|a, b| a + b",
                meaning: "Sintaxe de closure com dois parâmetros inferidos e retorno da expressão a + b.",
            },
            SyntaxItem {
                token: "move |x| { ... }",
                meaning: "Força a closure a tomar posse (ownership) ou copiar por valor todas as variáveis capturadas do escopo externo.",
            },
            SyntaxItem {
                token: "where F: FnMut(i64) -> String",
                meaning: "Trait bound genérico aceitando qualquer closure ou função que receba i64, possa mutar seu estado interno e retorne String.",
            },
            SyntaxItem {
                token: "-> impl FnMut(i64) -> String",
                meaning: "Retorno por tipo opaco (RPIT): permite retornar uma closure sem precisar alocá-la no heap com Box<dyn FnMut...>.",
            },
        ],
        tips: &[
            "Ao escrever funções de alta ordem que recebem closures, prefira pedir a trait mais geral possível: `FnOnce` se chamar apenas 1 vez, `FnMut` se chamar em um loop sequencial, e `Fn` apenas se precisar chamar sem mutabilidade ou em paralelo.",
            "Funções normais (`fn`) que não capturam ambiente também implementam automaticamente `Fn`, `FnMut` e `FnOnce`! Você pode passar o nome de uma `fn` onde uma closure é esperada.",
            "Cada closure em Rust tem um tipo anônimo único gerado pelo compilador. Para guardar duas closures diferentes no mesmo `Vec`, use Trait Objects: `Vec<Box<dyn Fn(i32) -> i32>>`.",
            "Se uma closure implementa `FnMut`, a variável que a armazena precisa ser declarada como `let mut minha_closure = ...;` para poder ser invocada.",
        ],
        qa: &[
            QaItem {
                question: "Por que não posso retornar uma closure diretamente pelo tipo concreto dela, sem `impl Fn...` ou `Box<dyn Fn...>`?",
                answer: "Porque cada closure gera uma struct anônima interna sem nome visível no código-fonte. Como o tipo não tem nome escrevível, usamos `-> impl Fn(...)` (despacho estático sem custo de heap, quando há um único tipo de closure retornado) ou `-> Box<dyn Fn(...)>` (despacho dinâmico no heap, quando ramos de `if/match` retornam closures distintas).",
            },
            QaItem {
                question: "Se eu usar `move` com um `i32`, a variável original deixa de poder ser usada fora da closure?",
                answer: "Não! Como `i32` implementa a trait `Copy`, o `move` move uma cópia independente do inteiro para dentro da closure, mantendo a variável original válida. Já para tipos não-`Copy` como `String` ou `Vec<T>`, a posse é transferida e a variável original não pode mais ser usada fora.",
            },
        ],
        quiz: Quiz {
            question: "Uma closure usa `move` para capturar uma `String` chamada `prefixo` e um `i64` mutável `total`, incrementando `total += x` a cada chamada e retornando `format!(\"{}: {}\", prefixo, total)`. Quais traits da família Fn essa closure implementa?",
            options: &[
                "Apenas FnOnce, porque a palavra-chave `move` sempre restringe a closure a uma única chamada.",
                "FnOnce e FnMut (mas não Fn), porque ela altera `total` internamente sem destruir `prefixo`.",
                "Fn, FnMut e FnOnce, porque os dados já pertencem à própria closure.",
                "Apenas FnMut, pois closures mutáveis não implementam FnOnce.",
            ],
            correct_index: 1,
            explanation: "O `move` apenas transfere a posse de `prefixo` e `total` para dentro da struct da closure. Como o corpo modifica `total` (`&mut self.total`) mas não consome/destrói `prefixo`, ela pode ser chamada múltiplas vezes por referência mutável, implementando `FnMut` e sua supertrait `FnOnce`.",
        },
        exercise_prompt_html: r#"
<p>Vamos construir um motor de extrato financeiro baseado em <strong>closures com estado encapsulado</strong>!</p>
<ol>
  <li>Implemente <code>pub fn criar_acumulador(rotulo: String, mut saldo_inicial: i64) -&gt; impl FnMut(i64) -&gt; String</code>:
    <ul>
      <li>Use <code>move</code> para capturar <code>rotulo</code> e <code>saldo_inicial</code>.</li>
      <li>A cada chamada recebendo <code>delta: i64</code>, some <code>delta</code> ao <code>saldo_inicial</code> e retorne exatamente <code>format!("{}: {}", rotulo, saldo_inicial)</code>.</li>
    </ul>
  </li>
  <li>Implemente a função de alta ordem <code>pub fn processar_lancamentos&lt;F&gt;(lancamentos: &amp;[i64], mut operacao: F) -&gt; Vec&lt;String&gt; where F: FnMut(i64) -&gt; String</code> que aplica <code>operacao</code> a cada item de <code>lancamentos</code> na ordem e retorna o vetor com as strings geradas.</li>
  <li>No <code>main()</code>, crie um acumulador com rótulo <code>"Caixa"</code> e saldo inicial <code>100</code>, processe os lançamentos <code>&amp;[50, -30, 80]</code> e imprima cada linha resultante com <code>println!</code>.</li>
</ol>
"#,
        starter_code: r#"pub fn criar_acumulador(rotulo: String, mut saldo_inicial: i64) -> impl FnMut(i64) -> String {
    // Capture o ambiente com `move`, atualize `saldo_inicial` e retorne format!("{}: {}", rotulo, saldo_inicial)
    todo!()
}

pub fn processar_lancamentos<F>(lancamentos: &[i64], mut operacao: F) -> Vec<String>
where
    F: FnMut(i64) -> String,
{
    todo!()
}

fn main() {
    let acc = criar_acumulador(String::from("Caixa"), 100);
    let extrato = processar_lancamentos(&[50, -30, 80], acc);
    for linha in extrato {
        println!("{}", linha);
    }
}
"#,
        test_harness: r##"
#[cfg(test)]
mod __avaliador_aula25 {
    use super::*;

    #[test]
    fn testa_acumulador_mantem_estado() {
        let mut acc = criar_acumulador(String::from("Conta"), 10);
        assert_eq!(acc(5), "Conta: 15");
        assert_eq!(acc(-20), "Conta: -5");
        assert_eq!(acc(100), "Conta: 95");
    }

    #[test]
    fn testa_processar_lancamentos_com_closure_customizada() {
        let mut passo = 0;
        let res = processar_lancamentos(&[10, 20, 30], |v| {
            passo += 1;
            format!("#{}={}", passo, v * 2)
        });
        assert_eq!(res, vec!["#1=20", "#2=40", "#3=60"]);
    }

    #[test]
    fn testa_integracao_caixa() {
        let acc = criar_acumulador(String::from("Caixa"), 100);
        let extrato = processar_lancamentos(&[50, -30, 80], acc);
        assert_eq!(extrato, vec!["Caixa: 150", "Caixa: 120", "Caixa: 200"]);
    }
}
"##,
        expected_stdout: &["Caixa: 150", "Caixa: 120", "Caixa: 200"],
        required_patterns: &["move", "FnMut"],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Dentro de `criar_acumulador`, retorne `move |delta: i64| { saldo_inicial += delta; format!(\"{}: {}\", rotulo, saldo_inicial) }`.",
            "Como `rotulo` e `saldo_inicial` pertencem aos parâmetros da função `criar_acumulador`, o `move` transfere ambos com segurança para a closure retornada.",
            "Em `processar_lancamentos`, crie um `let mut saida = Vec::with_capacity(lancamentos.len());`, percorra `for &valor in lancamentos` e faça `saida.push(operacao(valor));`.",
        ],
        solution_code: r#"pub fn criar_acumulador(rotulo: String, mut saldo_inicial: i64) -> impl FnMut(i64) -> String {
    move |delta: i64| {
        saldo_inicial += delta;
        format!("{}: {}", rotulo, saldo_inicial)
    }
}

pub fn processar_lancamentos<F>(lancamentos: &[i64], mut operacao: F) -> Vec<String>
where
    F: FnMut(i64) -> String,
{
    let mut resultados = Vec::with_capacity(lancamentos.len());
    for &valor in lancamentos {
        resultados.push(operacao(valor));
    }
    resultados
}

fn main() {
    let acc = criar_acumulador(String::from("Caixa"), 100);
    let extrato = processar_lancamentos(&[50, -30, 80], acc);
    for linha in extrato {
        println!("{}", linha);
    }
}
"#,
        solution_explanation: "Usamos `move` em `criar_acumulador` para que a closure tome posse de `rotulo` e `saldo_inicial`, sobrevivendo ao retorno da função sem alocar no heap (`impl FnMut`). Em `processar_lancamentos`, declaramos `mut operacao: F` com bound `FnMut(i64) -> String`, permitindo invocá-la repetidamente enquanto ela muta seu saldo encapsulado.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 26 — Iteradores Lazy de Custo Zero
    // =========================================================================
    Lesson {
        id: "26-iteradores-zero-cost",
        number: 26,
        track_number: 7,
        track_title: "Trilha 7: Programação Funcional, Iteradores, Arquitetura e Testes",
        title: "Iteradores Lazy e Abstrações de Custo Zero",
        subtitle: "A trait Iterator, iter/iter_mut/into_iter, adaptadores funcionais e consumidores",
        level: "Avançado",
        estimated_minutes: 40,
        theory_html: r#"
<h2>Por Que Iteradores em Rust Têm Custo Zero?</h2>
<p>Em muitas linguagens, encadear <code>map().filter().take()</code> cria vários arrays intermediários na memória heap e chamadas virtuais caras. Em Rust, iteradores são uma <strong>Abstração de Custo Zero (Zero-Cost Abstraction)</strong>:</p>
<ul>
  <li>Cada adaptador apenas embrulha o iterador anterior em uma pequena <code>struct</code> na pilha (stack), <strong>sem executar nada ainda</strong> — iteradores são <em>lazy</em> (preguiçosos).</li>
  <li>Quando um consumidor final puxa os elementos, o otimizador LLVM faz <em>inlining</em> completo de toda a cadeia, gerando código de máquina idêntico (ou até mais rápido, por eliminar verificações redundantes de limites de array) ao de um laço <code>for</code> escrito à mão!</li>
</ul>

<pre><code>pub trait Iterator {
    type Item;
    fn next(&amp;mut self) -&gt; Option&lt;Self::Item&gt;;
    // + mais de 70 métodos padrão construídos sobre `next`!
}</code></pre>

<h2>As Três Portas de Entrada: <code>iter</code>, <code>iter_mut</code> e <code>into_iter</code></h2>
<table>
  <thead>
    <tr>
      <th>Método</th>
      <th>Tipo de <code>Item</code> produzido</th>
      <th>O que acontece com a coleção original?</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>colecao.iter()</code></td>
      <td><code>&amp;T</code> (referência imutável)</td>
      <td>Continua intacta e disponível após a iteração.</td>
    </tr>
    <tr>
      <td><code>colecao.iter_mut()</code></td>
      <td><code>&amp;mut T</code> (referência mutável)</td>
      <td>Permite alterar elementos no lugar (in-place).</td>
    </tr>
    <tr>
      <td><code>colecao.into_iter()</code></td>
      <td><code>T</code> (posse / valor movido)</td>
      <td>Consome a coleção e move cada elemento para o pipeline.</td>
    </tr>
  </tbody>
</table>

<h2>Adaptadores (Transformam Iteradores — Lazy)</h2>
<p>Adaptadores recebem um iterador e devolvem um <em>novo iterador</em> sem consumir dados imediatamente:</p>
<ul>
  <li><code>.map(|x| ...)</code>: transforma cada elemento <code>A</code> em <code>B</code>.</li>
  <li><code>.filter(|x| ...)</code>: mantém apenas elementos cujo predicado retorna <code>true</code> (atenção: a closure do <code>filter</code> recebe uma referência <code>&amp;Self::Item</code>!).</li>
  <li><code>.filter_map(|x| ...)</code>: combina <code>map</code> + <code>filter</code> em um único passo! Se a closure retornar <code>Some(v)</code>, emite <code>v</code>; se retornar <code>None</code>, descarta o item (perfeito com <code>.parse().ok()</code>).</li>
  <li><code>.enumerate()</code>: produz pares <code>(indice_usize, item)</code>.</li>
  <li><code>.zip(outro_iter)</code>: caminha em dois iteradores simultaneamente produzindo tuplas <code>(a, b)</code> até o menor acabar.</li>
  <li><code>.take(n)</code> / <code>.skip(n)</code>: limita aos primeiros <code>n</code> itens ou pula os primeiros <code>n</code>.</li>
  <li><code>.chain(outro_iter)</code>: concatena dois iteradores do mesmo tipo de item em sequência, sem alocar vetor extra.</li>
</ul>

<pre><code>let entradas_principais = ["100", "erro", "-50", "200"];
let entradas_extras = ["300", "400"];

let top_3_validos: Vec&lt;i64&gt; = entradas_principais
    .iter()
    .chain(entradas_extras.iter())
    .filter_map(|s| s.parse::&lt;i64&gt;().ok())
    .filter(|&amp;v| v &gt; 0)
    .take(3)
    .collect();
// Resultado: vec![100, 200, 300]</code></pre>

<h2>Consumidores (Executam o Pipeline)</h2>
<p>Nada acontece até você chamar um método consumidor:</p>
<ul>
  <li><code>.collect::&lt;C&gt;()</code>: agrupa os itens em qualquer coleção que implemente <code>FromIterator</code> (<code>Vec&lt;T&gt;</code>, <code>HashMap&lt;K, V&gt;</code>, <code>String</code>, e até <code>Result&lt;Vec&lt;T&gt;, E&gt;</code> — que para no primeiro <code>Err</code> automaticamente!).</li>
  <li><code>.sum()</code> / <code>.product()</code>: soma ou multiplica todos os itens numéricos.</li>
  <li><code>.fold(inicial, |acc, item| ...)</code>: reduz toda a sequência a um único acumulador de qualquer tipo.</li>
  <li><code>.any(|x| ...)</code> e <code>.all(|x| ...)</code>: avaliação em curto-circuito (para assim que a resposta estiver garantida!).</li>
</ul>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: ".filter_map(|s| s.parse::<i64>().ok())",
                meaning: "Converte cada item em Option<i64> e achata, descartando automaticamente os None e desembrulhando os Some(valor).",
            },
            SyntaxItem {
                token: "a.iter().zip(b.iter())",
                meaning: "Emparelha elementos correspondentes de dois iteradores em tuplas (item_a, item_b) sem copiar memória.",
            },
            SyntaxItem {
                token: ".fold(0, |acc, x| acc + x)",
                meaning: "Consumidor universal de redução: parte do estado inicial 0 e atualiza o acumulador `acc` a cada elemento.",
            },
            SyntaxItem {
                token: ".collect::<Vec<_>>()",
                meaning: "Consumidor polimórfico com sintaxe turbofish indicando que os itens devem ser materializados em um Vec.",
            },
        ],
        tips: &[
            "Se você escrever `v.iter().map(|x| println!(\"{}\", x));` sem um consumidor no final, o compilador emitirá um aviso `unused Map that must be used: iterators are lazy and do nothing unless consumed`! Para efeitos colaterais, use um laço `for` normal.",
            "No `.filter(|item| ...)`, como `filter` apenas inspeciona sem consumir o item, a closure recebe `&Item`. Se você está iterando com `.iter()` sobre `Vec<i32>`, `Item` já é `&i32`, então a closure recebe `&&i32` (use `|&&x| x > 0` ou desreferencie).",
            "Um dos truques mais elegantes de Rust: um iterador de `Result<T, E>` pode fazer `.collect::<Result<Vec<T>, E>>()`! Se todos forem `Ok`, você ganha `Ok(Vec<T>)`; se um falhar, a iteração para na hora e retorna `Err(e)`.",
        ],
        qa: &[
            QaItem {
                question: "Encadear 5 adaptadores (.chain, .filter_map, .filter, .map, .take) deixa meu programa mais lento do que um `for` com `if` e `break`?",
                answer: "Não! Em modo `--release` (e quase sempre até em debug), o compilador funde todos os adaptadores em um único loop de máquina sobre registradores (técnica chamada Loop Fusion), sem nenhuma alocação intermediária.",
            },
            QaItem {
                question: "Quando devo usar `.fold(...)` em vez de `.sum()`?",
                answer: "Use `.sum()` para somas numéricas diretas — é mais legível. Use `.fold(...)` quando o acumulador for uma struct, uma tupla (ex: calcular soma, contagem e máximo em uma única passada) ou exigir uma regra de combinação personalizada.",
            },
        ],
        quiz: Quiz {
            question: "O que acontece quando executamos `let it = numeros.iter().map(|x| x * 2).filter(|&x| x > 10);` sem chamar nenhum outro método em `it`?",
            options: &[
                "Um novo Vec com os números dobrados maiores que 10 é alocado imediatamente na memória.",
                "As closures dentro de `map` e `filter` são executadas uma vez para validar os dados, mas o resultado é descartado.",
                "Nenhuma multiplicação ou filtragem é executada ainda, pois adaptadores de iterador em Rust são lazy e só rodam quando consumidos.",
                "O código não compila porque `map` exige um `.collect()` obrigatório na mesma linha.",
            ],
            correct_index: 2,
            explanation: "Iteradores em Rust são preguiçosos (lazy): `map` e `filter` apenas constroem structs leves na stack descrevendo os passos. As closures só rodam quando um consumidor (`collect`, `sum`, `fold`, `for`, `next`, etc.) puxa os valores.",
        },
        exercise_prompt_html: r#"
<p>Construa um analisador funcional de telemetria de pedidos usando <strong>exclusivamente pipelines de iteradores</strong>!</p>
<ol>
  <li>Implemente <code>pub fn analisar_lotes(lote_a: &amp;[&amp;str], lote_b: &amp;[&amp;str], limite: usize) -&gt; (Vec&lt;i64&gt;, i64, bool)</code>:
    <ul>
      <li>Una os dois slices em sequência usando <code>.iter()</code> e <code>.chain(...)</code>.</li>
      <li>Use <code>.filter_map(...)</code> para converter cada texto em <code>i64</code> válido e manter apenas valores estritamente positivos (<code>&gt; 0</code>).</li>
      <li>Aplique <code>.take(limite)</code> e materialize os valores aprovados em um <code>Vec&lt;i64&gt;</code> com <code>.collect()</code>.</li>
      <li>A partir desse <code>Vec&lt;i64&gt;</code>, calcule a soma total com <code>.iter().sum()</code> (ou <code>.fold(...)</code>) e verifique com <code>.iter().all(...)</code> se todos os itens aprovados são múltiplos de 10 (<code>v % 10 == 0</code>).</li>
      <li>Retorne a tupla <code>(aprovados, soma_total, todos_multiplos_de_10)</code>.</li>
    </ul>
  </li>
  <li>No <code>main()</code>, chame <code>analisar_lotes(&amp;["120", "erro", "-40", "80"], &amp;["300", "50", "90"], 3)</code> e imprima: <code>Aprovados: {:?} | Soma: {} | Multiplos10: {}</code>.</li>
</ol>
"#,
        starter_code: r#"pub fn analisar_lotes(lote_a: &[&str], lote_b: &[&str], limite: usize) -> (Vec<i64>, i64, bool) {
    // Monte o pipeline com .iter(), .chain(), .filter_map(), .take() e .collect()
    todo!()
}

fn main() {
    let (aprovados, soma, mult10) =
        analisar_lotes(&["120", "erro", "-40", "80"], &["300", "50", "90"], 3);
    println!(
        "Aprovados: {:?} | Soma: {} | Multiplos10: {}",
        aprovados, soma, mult10
    );
}
"#,
        test_harness: r#"
#[cfg(test)]
mod __avaliador_aula26 {
    use super::*;

    #[test]
    fn testa_pipeline_completo() {
        let (aprovados, soma, mult10) =
            analisar_lotes(&["120", "erro", "-40", "80"], &["300", "50", "90"], 3);
        assert_eq!(aprovados, vec![120, 80, 300]);
        assert_eq!(soma, 500);
        assert!(mult10);
    }

    #[test]
    fn testa_nao_multiplo_de_dez_e_zeros() {
        let (aprovados, soma, mult10) =
            analisar_lotes(&["0", "-10", "25"], &["75", "100"], 5);
        assert_eq!(aprovados, vec![25, 75, 100]);
        assert_eq!(soma, 200);
        assert!(!mult10);
    }
}
"#,
        expected_stdout: &["Aprovados: [120, 80, 300] | Soma: 500 | Multiplos10: true"],
        required_patterns: &[".chain(", ".filter_map(", ".take(", ".collect", ".all("],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Comece com `let aprovados: Vec<i64> = lote_a.iter().chain(lote_b.iter())...`.",
            "Dentro do `.filter_map(|s| ...)`, você pode usar `s.parse::<i64>().ok().filter(|&v| v > 0)` — sim, `Option` também tem o método `.filter()`!",
            "Depois de coletar `aprovados`, calcule `let soma: i64 = aprovados.iter().sum();` e `let mult10 = aprovados.iter().all(|&v| v % 10 == 0);`.",
        ],
        solution_code: r#"pub fn analisar_lotes(lote_a: &[&str], lote_b: &[&str], limite: usize) -> (Vec<i64>, i64, bool) {
    let aprovados: Vec<i64> = lote_a
        .iter()
        .chain(lote_b.iter())
        .filter_map(|s| s.parse::<i64>().ok().filter(|&v| v > 0))
        .take(limite)
        .collect();

    let soma: i64 = aprovados.iter().sum();
    let todos_mult_10 = aprovados.iter().all(|&v| v % 10 == 0);

    (aprovados, soma, todos_mult_10)
}

fn main() {
    let (aprovados, soma, mult10) =
        analisar_lotes(&["120", "erro", "-40", "80"], &["300", "50", "90"], 3);
    println!(
        "Aprovados: {:?} | Soma: {} | Multiplos10: {}",
        aprovados, soma, mult10
    );
}
"#,
        solution_explanation: "Encadeamos `lote_a.iter().chain(lote_b.iter())` sem criar vetores intermediários, filtramos e convertemos de uma só vez com `filter_map` + `Option::filter`, limitamos a saída com `take(limite)` para parar cedo assim que 3 itens válidos forem encontrados, e calculamos `sum()` e `all()` de forma declarativa.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 27 — Arquitetura de Projetos: Módulos, Cargo e Workspaces
    // =========================================================================
    Lesson {
        id: "27-modulos-cargo-workspaces",
        number: 27,
        track_number: 7,
        track_title: "Trilha 7: Programação Funcional, Iteradores, Arquitetura e Testes",
        title: "Arquitetura de Projetos: Módulos, Visibilidade e Workspaces",
        subtitle: "Árvore de módulos, pub vs pub(crate), lib.rs + main.rs, Feature Flags e Cargo Workspaces",
        level: "Avançado",
        estimated_minutes: 35,
        theory_html: r#"
<h2>Crates vs. Módulos: Como o Compilador Enxerga seu Projeto</h2>
<p>Em Rust, a unidade de compilação não é um arquivo isolado, e sim uma <strong>Crate</strong>. Um pacote Cargo pode conter:</p>
<ul>
  <li><strong>Uma Library Crate</strong> (raiz em <code>src/lib.rs</code>): onde mora toda a lógica de domínio, algoritmos e tipos reutilizáveis.</li>
  <li><strong>Uma ou mais Binary Crates</strong> (raiz em <code>src/main.rs</code> ou arquivos em <code>src/bin/*.rs</code>): camadas finas que leem argumentos CLI/variáveis de ambiente e chamam a biblioteca!</li>
</ul>

<h3>Montando a Árvore de Módulos (<code>mod</code>)</h3>
<p>Um arquivo <code>src/pagamentos.rs</code> <strong>não é compilado automaticamente</strong> só por existir na pasta! Ele precisa ser declarado na árvore a partir da raiz (<code>lib.rs</code> ou <code>main.rs</code>) com <code>mod pagamentos;</code>:</p>
<pre><code>meu_banco/
├── Cargo.toml
└── src/
    ├── lib.rs              // declara: pub mod pagamentos; mod auditoria;
    ├── main.rs             // binário fino: usa `meu_banco::pagamentos::...`
    ├── auditoria.rs        // módulo privado interno à crate
    └── pagamentos/
        ├── mod.rs          // (ou pagamentos.rs ao lado da pasta pagamentos/)
        ├── pix.rs          // submódulo declarado com `pub mod pix;`
        └── boleto.rs</code></pre>

<h2>Controle Fino de Visibilidade</h2>
<p>Em Rust, <strong>tudo é privado por padrão</strong> para os módulos pais/externos, mas módulos filhos sempre enxergam itens privados de seus ancestrais! Você controla exatamente quem vê o quê:</p>

<table>
  <thead>
    <tr>
      <th>Modificador</th>
      <th>Quem pode acessar o item?</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><em>(sem pub)</em></td>
      <td>Apenas o próprio módulo atual e seus submódulos descendentes.</td>
    </tr>
    <tr>
      <td><code>pub(super)</code></td>
      <td>Visível para o módulo pai imediato (e seus filhos).</td>
    </tr>
    <tr>
      <td><code>pub(crate)</code></td>
      <td>Visível em <strong>qualquer lugar da mesma crate</strong>, mas oculto para usuários externos da biblioteca!</td>
    </tr>
    <tr>
      <td><code>pub</code></td>
      <td>Totalmente público (faz parte do contrato externo da API se a rota de módulos até ele também for <code>pub</code>).</td>
    </tr>
  </tbody>
</table>

<blockquote>
  <strong>Atenção em Structs vs Enums:</strong> Marcar <code>pub struct Conta</code> torna o tipo público, mas <strong>seus campos continuam privados</strong> a menos que você marque <code>pub saldo: i64</code> (excelente para proteger invariantes!). Já em <code>pub enum Status</code>, <strong>todas as variantes são públicas automaticamente</strong>.
</blockquote>

<h2>Caminhos (<code>crate::</code>, <code>super::</code>) e Fachadas com <code>pub use</code></h2>
<p>Sua estrutura interna de pastas pode ter 4 níveis de profundidade para organizar o código, mas seu usuário não quer digitar <code>banco::dominio::contas::corrente::ContaCorrente</code>. Com <code>pub use</code>, você <strong>reexporta</strong> tipos na fachada do módulo principal:</p>
<pre><code>pub mod dominio {
    mod validacao {
        pub(super) fn titular_valido(nome: &amp;str) -&gt; bool {
            !nome.trim().is_empty()
        }
    }

    pub mod modelos {
        pub struct Carteira {
            titular: String, // campo privado: só este módulo cria/altera!
        }
        impl Carteira {
            pub fn nova(titular: &amp;str) -&gt; Result&lt;Self, &amp;'static str&gt; {
                if !super::validacao::titular_valido(titular) {
                    return Err("Titular vazio");
                }
                Ok(Self { titular: titular.trim().to_string() })
            }
            pub fn titular(&amp;self) -&gt; &amp;str { &amp;self.titular }
        }
    }

    // Fachada limpa: quem usa `dominio::Carteira` não precisa saber de `modelos`!
    pub use self::modelos::Carteira;
}</code></pre>

<h2>Feature Flags e Cargo Workspaces</h2>
<p>Para projetos de grande porte, o Cargo oferece dois mecanismos poderosos no <code>Cargo.toml</code>:</p>
<ul>
  <li><strong>Feature Flags</strong>: compilação condicional sem custo para recursos opcionais.
<pre><code># Cargo.toml
[features]
default = ["json"]
json = []
metricas_prometheus = []

// No código Rust:
#[cfg(feature = "metricas_prometheus")]
pub fn registrar_latencia() { /* só compila se a feature estiver ativa! */ }</code></pre>
  </li>
  <li><strong>Cargo Workspaces</strong>: múltiplos pacotes (ex: <code>core</code>, <code>cli</code>, <code>api-web</code>, <code>gui</code>) no mesmo repositório compartilhando um único <code>Cargo.lock</code> e uma única pasta <code>target/</code> (evitando recompilar dependências duplicadas!):
<pre><code># Cargo.toml da raiz do monorepo
[workspace]
resolver = "2"
members = ["crates/core", "crates/cli", "crates/gui"]</code></pre>
  </li>
</ul>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: "pub(crate) fn validar_chave(...)",
                meaning: "Função acessível por qualquer módulo dentro desta crate, mas invisível fora da biblioteca.",
            },
            SyntaxItem {
                token: "super::regras::taxa_padrao()",
                meaning: "Caminho relativo subindo um nível na árvore de módulos (equivalente a `..` em diretórios).",
            },
            SyntaxItem {
                token: "crate::pagamentos::Recibo",
                meaning: "Caminho absoluto partindo sempre da raiz da crate atual (`lib.rs` ou `main.rs`).",
            },
            SyntaxItem {
                token: "pub use self::interno::Cliente;",
                meaning: "Reexporta `Cliente` na fachada pública do módulo atual, desacoplando a API externa da árvore interna.",
            },
        ],
        tips: &[
            "Mantenha `main.rs` com menos de 30 linhas e coloque todo o código real em `lib.rs`: além de deixar a arquitetura limpa, testes de integração na pasta `tests/` só conseguem importar itens de `lib.rs`!",
            "Prefira a convenção moderna de arquivos de módulos (Rust 2018+): em vez de `src/rede/mod.rs`, você pode criar `src/rede.rs` ao lado da pasta `src/rede/http.rs`, evitando ter dezenas de abas chamadas `mod.rs` abertas no editor.",
            "Feature flags no Cargo devem ser sempre ADITIVAS: ativar uma feature nunca deve remover ou quebrar funções existentes, pois o Cargo une as features pedidas por diferentes dependências.",
        ],
        qa: &[
            QaItem {
                question: "Se uma struct é `pub` mas tem um único campo privado, usuários externos ainda conseguem instanciá-la com `MinhaStruct { ... }`?",
                answer: "Não! Basta um único campo não-`pub` para impedir a construção literal e a desestruturação externa, obrigando o usuário a passar pelo seu construtor validado (como `MinhaStruct::nova(...)`). Isso é a base do encapsulamento seguro em Rust.",
            },
            QaItem {
                question: "Qual a vantagem de dividir um sistema grande em várias crates dentro de um Cargo Workspace em vez de uma única crate gigante com vários módulos?",
                answer: "O compilador Rust paraleliza a compilação no nível de crates! Se `core`, `db` e `http` são crates separadas num Workspace, alterar uma linha na camada `http` não recompila `core` nem `db`, reduzindo drasticamente o tempo de build incremental.",
            },
        ],
        quiz: Quiz {
            question: "Em uma biblioteca `src/lib.rs`, você cria uma função auxiliar `calcular_hash_interno` dentro de `mod cripto::utils` que precisa ser chamada também por `mod banco::sessao` da mesma crate, mas NUNCA deve aparecer na API pública para quem instalar sua crate. Qual visibilidade você deve usar?",
            options: &[
                "pub(super) fn calcular_hash_interno",
                "pub(crate) fn calcular_hash_interno",
                "pub fn calcular_hash_interno dentro de um módulo público",
                "Deixar sem `pub`, pois todos os módulos da mesma crate enxergam itens privados uns dos outros.",
            ],
            correct_index: 1,
            explanation: "`pub(crate)` expõe o item para toda a árvore da crate atual (permitindo que `banco::sessao` acesse `crate::cripto::utils::calcular_hash_interno`), desde que o caminho seja acessível internamente, sem jamais vazá-lo para consumidores externos da biblioteca.",
        },
        exercise_prompt_html: r#"
<p>Organize uma arquitetura modular encapsulada com <strong>validação interna, campos privados e fachada pública (<code>pub use</code>)</strong>!</p>
<ol>
  <li>Crie um módulo público <code>pub mod cofre</code> contendo:
    <ul>
      <li>Um submódulo privado <code>mod regras</code> com uma função <code>pub(crate) fn codigo_valido(cod: &amp;str) -&gt; bool</code> que retorna <code>true</code> somente se <code>cod.trim().len() &gt;= 3</code>.</li>
      <li>Um submódulo <code>pub mod entidades</code> com uma <code>pub struct ChaveAcesso</code> cujos campos <code>codigo: String</code> e <code>nivel: u8</code> sejam <strong>privados</strong>.</li>
      <li>Implemente em <code>ChaveAcesso</code>:
        <ul>
          <li><code>pub fn nova(codigo: &amp;str, nivel: u8) -&gt; Result&lt;Self, &amp;'static str&gt;</code>: usa <code>super::regras::codigo_valido(codigo)</code> (retornando <code>Err("Codigo curto")</code> se inválido) e verifica se <code>nivel &gt;= 1 &amp;&amp; nivel &lt;= 5</code> (retornando <code>Err("Nivel invalido")</code> caso contrário). Armazene <code>codigo.trim().to_uppercase()</code>.</li>
          <li><code>pub fn resumo(&amp;self) -&gt; String</code> retornando <code>format!("Chave[{}|N{}]", self.codigo, self.nivel)</code>.</li>
        </ul>
      </li>
      <li>Dentro de <code>cofre</code>, reexporte a struct na fachada usando <code>pub use self::entidades::ChaveAcesso;</code>.</li>
    </ul>
  </li>
  <li>No <code>main()</code>, importe via <code>use crate::cofre::ChaveAcesso;</code>, crie <code>ChaveAcesso::nova("  alfa-9 ", 4)</code> e imprima o <code>resumo()</code>!</li>
</ol>
"#,
        starter_code: r#"pub mod cofre {
    mod regras {
        // Implemente pub(crate) fn codigo_valido(cod: &str) -> bool
    }

    pub mod entidades {
        // Defina pub struct ChaveAcesso com campos privados `codigo` e `nivel`,
        // além de `nova(...)` usando `super::regras::codigo_valido` e `resumo(&self)`.
    }

    // Reexporte ChaveAcesso na fachada deste módulo com `pub use`:
}

fn main() {
    todo!()
}
"#,
        test_harness: r#"
#[cfg(test)]
mod __avaliador_aula27 {
    use crate::cofre::ChaveAcesso;

    #[test]
    fn testa_fachada_e_normalizacao() {
        let chave = ChaveAcesso::nova("  alfa-9 ", 4).expect("deveria ser valida");
        assert_eq!(chave.resumo(), "Chave[ALFA-9|N4]");
    }

    #[test]
    fn testa_regras_de_validacao() {
        assert_eq!(ChaveAcesso::nova("ab", 3).err(), Some("Codigo curto"));
        assert_eq!(ChaveAcesso::nova("   x  ", 3).err(), Some("Codigo curto"));
        assert_eq!(ChaveAcesso::nova("beta", 0).err(), Some("Nivel invalido"));
        assert_eq!(ChaveAcesso::nova("beta", 6).err(), Some("Nivel invalido"));
    }
}
"#,
        expected_stdout: &["Chave[ALFA-9|N4]"],
        required_patterns: &["pub(crate)", "super::regras::", "pub use", "crate::cofre::ChaveAcesso"],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Em `mod regras`, escreva `pub(crate) fn codigo_valido(cod: &str) -> bool { cod.trim().len() >= 3 }`.",
            "Em `ChaveAcesso::nova`, valide primeiro `!super::regras::codigo_valido(codigo)` retornando `Err(\"Codigo curto\")`, e depois `if !(1..=5).contains(&nivel)` retornando `Err(\"Nivel invalido\")`.",
            "No final de `pub mod cofre`, adicione `pub use self::entidades::ChaveAcesso;` e no `main()` use `use crate::cofre::ChaveAcesso;`.",
        ],
        solution_code: r#"pub mod cofre {
    mod regras {
        pub(crate) fn codigo_valido(cod: &str) -> bool {
            cod.trim().len() >= 3
        }
    }

    pub mod entidades {
        pub struct ChaveAcesso {
            codigo: String,
            nivel: u8,
        }

        impl ChaveAcesso {
            pub fn nova(codigo: &str, nivel: u8) -> Result<Self, &'static str> {
                if !super::regras::codigo_valido(codigo) {
                    return Err("Codigo curto");
                }
                if !(1..=5).contains(&nivel) {
                    return Err("Nivel invalido");
                }
                Ok(Self {
                    codigo: codigo.trim().to_uppercase(),
                    nivel,
                })
            }

            pub fn resumo(&self) -> String {
                format!("Chave[{}|N{}]", self.codigo, self.nivel)
            }
        }
    }

    pub use self::entidades::ChaveAcesso;
}

fn main() {
    use crate::cofre::ChaveAcesso;

    let chave = ChaveAcesso::nova("  alfa-9 ", 4).expect("chave valida");
    println!("{}", chave.resumo());
}
"#,
        solution_explanation: "Encapsulamos `regras` como submódulo privado com `pub(crate) fn codigo_valido`, mantivemos os campos de `ChaveAcesso` privados para garantir que nenhuma instância inválida exista em tempo de execução, navegamos na árvore com `super::regras::` e expusemos `crate::cofre::ChaveAcesso` via `pub use`.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 28 — Engenharia de Qualidade: Testes Automatizados
    // =========================================================================
    Lesson {
        id: "28-testes-automatizados",
        number: 28,
        track_number: 7,
        track_title: "Trilha 7: Programação Funcional, Iteradores, Arquitetura e Testes",
        title: "Engenharia de Qualidade: Testes Unitários, Integração e Doc-Tests",
        subtitle: "#[cfg(test)], macros assert!, #[should_panic], testes com Result, pasta tests/ e ///",
        level: "Avançado",
        estimated_minutes: 35,
        theory_html: r#"
<h2>Testes Nativos de Primeira Classe</h2>
<p>Em Rust, você não precisa instalar nenhum framework externo para ter uma suíte de testes paralela, rápida e completa. O comando <code>cargo test</code> compila seu código em modo de teste e executa automaticamente três camadas complementares de verificação!</p>

<h3>1. Testes Unitários (<code>#[cfg(test)]</code>)</h3>
<p>Vivem no mesmo arquivo do código que testam, dentro de um submódulo anotado com <code>#[cfg(test)]</code>:</p>
<ul>
  <li><strong>Zero peso em produção:</strong> <code>#[cfg(test)]</code> instrui o compilador a ignorar completamente aquele bloco durante <code>cargo build</code> ou <code>cargo run</code>.</li>
  <li><strong>Acesso a detalhes internos:</strong> Como <code>mod tests</code> é um módulo filho do arquivo atual, <code>use super::*;</code> permite testar inclusive funções auxiliares privadas!</li>
</ul>

<pre><code>fn arredondar_interno(v: i64) -&gt; i64 {
    (v + 5) / 10 * 10
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arredonda_para_dezena() {
        assert_eq!(arredondar_interno(16), 20);
        assert_ne!(arredondar_interno(12), 20, "12 deveria arredondar para 10");
        assert!(arredondar_interno(5) &gt;= 10);
    }
}</code></pre>

<h3>Testando Panics (<code>#[should_panic]</code>) e Testes com <code>Result</code></h3>
<p>Você pode verificar invariantes que devem abortar com pânico usando <code>#[should_panic(expected = "trecho da mensagem")]</code>, ou escrever testes super limpos retornando <code>Result&lt;(), E&gt;</code> — o que habilita o operador <code>?</code> dentro do teste sem precisar de <code>.unwrap()</code>!</p>

<pre><code>#[cfg(test)]
mod tests_avancados {
    use super::*;

    #[test]
    #[should_panic(expected = "Divisor zero")]
    fn rejeita_divisor_zero() {
        let _ = dividir_estrito(10, 0);
    }

    #[test]
    fn fluxo_completo_com_interrogacao() -&gt; Result&lt;(), String&gt; {
        let valor = "42".parse::&lt;i32&gt;().map_err(|e| e.to_string())?;
        assert_eq!(valor * 2, 84);
        Ok(())
    }
}</code></pre>

<h3>2. Testes de Integração (Pasta <code>tests/</code>)</h3>
<p>Cada arquivo <code>.rs</code> colocado na pasta <code>tests/</code> (na raiz do projeto, ao lado de <code>src/</code>) é compilado pelo Cargo como uma <strong>crate separada</strong> que importa sua biblioteca <code>src/lib.rs</code> exatamente como um consumidor real faria — sem acesso a nada privado ou <code>pub(crate)</code>!</p>

<h3>3. Doc-Tests Executáveis (<code>///</code>)</h3>
<p>Uma das joias da engenharia em Rust: todo bloco de código Markdown dentro de comentários de documentação <code>///</code> em uma Library Crate é <strong>compilado e executado pelo <code>cargo test</code></strong>! Em Rust, exemplos na documentação nunca apodrecem sem o CI avisar.</p>

<pre><code>/// Soma dois valores saturando no limite máximo de `u8`.
///
/// ```
/// let resultado = minha_crate::somar_saturado(250, 20);
/// assert_eq!(resultado, 255);
/// ```
pub fn somar_saturado(a: u8, b: u8) -&gt; u8 {
    a.saturating_add(b)
}</code></pre>
"#,
        syntax_xray: &[
            SyntaxItem {
                token: "#[cfg(test)]",
                meaning: "Atributo de compilação condicional: só compila o módulo quando `rustc --test` ou `cargo test` é executado.",
            },
            SyntaxItem {
                token: "#[should_panic(expected = \"limite\")]",
                meaning: "O teste só PASSA se ocorrer um panic cuja mensagem contenha a substring \"limite\".",
            },
            SyntaxItem {
                token: "fn meu_teste() -> Result<(), String>",
                meaning: "Permite usar `?` dentro do teste; retornar `Ok(())` aprova o teste e `Err(e)` falha exibindo o erro.",
            },
            SyntaxItem {
                token: "assert_eq!(obtido, esperado, \"contexto: {}\", id);",
                meaning: "Compara igualdade (exige PartialEq + Debug) e formata uma mensagem extra caso falhe.",
            },
        ],
        tips: &[
            "Por padrão, o `cargo test` executa todos os testes em paralelo usando múltiplas threads e captura o `println!` dos testes que passam. Para ver a saída no terminal, rode `cargo test -- --nocapture`.",
            "Sempre use `expected = \"...\"` dentro de `#[should_panic(expected = \"...\")]`! Sem o `expected`, qualquer panic acidental em outra linha (como um índice fora de faixa) faria o teste passar por engano.",
            "Para testes demorados (ex: benchmark pesado ou banco externo), adicione `#[ignore]` acima da função e rode-os sob demanda com `cargo test -- --ignored`.",
        ],
        qa: &[
            QaItem {
                question: "Por que `assert_eq!(a, b)` exige que o meu struct tenha `#[derive(Debug, PartialEq)]`?",
                answer: "`PartialEq` é necessário para comparar `a == b`, e `Debug` é necessário para que, quando o teste falhar, a macro consiga imprimir os valores exatos de `left` e `right` no terminal para você diagnosticar o bug imediatamente.",
            },
            QaItem {
                question: "Posso ter arquivos na pasta `tests/` testando um projeto que só tem `src/main.rs` (sem `src/lib.rs`)?",
                answer: "Testes de integração em `tests/` só conseguem importar Library Crates (`src/lib.rs`). Por isso a boa prática universal em Rust é colocar toda a lógica em `src/lib.rs` e deixar `src/main.rs` apenas chamando `minha_lib::run()`!",
            },
        ],
        quiz: Quiz {
            question: "O que acontece durante um `cargo test` se uma função marcada com `#[test]` e `#[should_panic(expected = \"Saldo insuficiente\")]` terminar normalmente SEM entrar em pânico?",
            options: &[
                "O teste passa com um aviso (warning) no compilador.",
                "O teste FALHA, pois o executor esperava um panic contendo \"Saldo insuficiente\" que não ocorreu.",
                "O teste é automaticamente marcado como `ignored`.",
                "O código não compila se a função puder retornar normalmente em algum caminho.",
            ],
            correct_index: 1,
            explanation: "Com `#[should_panic(expected = \"...\")]`, o contrato do teste se inverte: terminar sem panic (ou entrar em panic com uma mensagem que não contenha o texto esperado) faz o teste FALHAR.",
        },
        exercise_prompt_html: r#"
<p>Vamos praticar <strong>engenharia orientada a testes</strong> implementando um parcelador financeiro exato (em centavos, sem erros de ponto flutuante!) e sua própria suíte <code>#[cfg(test)]</code>!</p>
<ol>
  <li>Implemente <code>pub fn dividir_parcelas(total_centavos: u64, qtd_parcelas: u64) -&gt; Result&lt;Vec&lt;u64&gt;, String&gt;</code>:
    <ul>
      <li>Se <code>qtd_parcelas == 0</code>, retorne <code>Err(String::from("Quantidade de parcelas deve ser maior que zero"))</code>.</li>
      <li>Divida <code>total_centavos</code> em <code>qtd_parcelas</code> parcelas: o valor base é <code>total_centavos / qtd_parcelas</code>, e os <code>resto = total_centavos % qtd_parcelas</code> centavos restantes devem ser somados (+1 centavo cada) às <strong>primeiras <code>resto</code> parcelas</strong>! Exemplo: <code>100</code> em <code>3</code> parcelas gera <code>vec![34, 33, 33]</code> (soma exata = 100!).</li>
    </ul>
  </li>
  <li>Implemente <code>pub fn aplicar_desconto_estrito(valor: u64, percentual: u8) -&gt; u64</code>:
    <ul>
      <li>Se <code>percentual &gt; 100</code>, dispare <code>panic!("Percentual invalido: acima de 100")</code>.</li>
      <li>Caso contrário, retorne <code>valor - (valor * percentual as u64) / 100</code>.</li>
    </ul>
  </li>
  <li>Escreva um módulo <code>#[cfg(test)] mod tests</code> contendo pelo menos:
    <ul>
      <li>Um <code>#[test]</code> retornando <code>Result&lt;(), String&gt;</code> que usa <code>?</code> e <code>assert_eq!</code> para validar <code>dividir_parcelas(100, 3)?</code>.</li>
      <li>Um <code>#[test]</code> com <code>#[should_panic(expected = "acima de 100")]</code> chamando <code>aplicar_desconto_estrito(1000, 120)</code>.</li>
    </ul>
  </li>
  <li>No <code>main()</code>, calcule <code>dividir_parcelas(1000, 3).unwrap()</code> e <code>aplicar_desconto_estrito(1000, 15)</code>, imprimindo: <code>Parcelas: {:?} | Com desconto: {}</code>.</li>
</ol>
"#,
        starter_code: r#"pub fn dividir_parcelas(total_centavos: u64, qtd_parcelas: u64) -> Result<Vec<u64>, String> {
    todo!()
}

pub fn aplicar_desconto_estrito(valor: u64, percentual: u8) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Escreva seus testes aqui usando #[test], Result<(), String> com `?`,
    // assert_eq! e #[should_panic(expected = "acima de 100")]!
}

fn main() {
    let parcelas = dividir_parcelas(1000, 3).unwrap();
    let final_vista = aplicar_desconto_estrito(1000, 15);
    println!("Parcelas: {:?} | Com desconto: {}", parcelas, final_vista);
}
"#,
        test_harness: r#"
#[cfg(test)]
mod __avaliador_aula28 {
    use super::*;

    #[test]
    fn avalia_distribuicao_centavos() {
        assert_eq!(dividir_parcelas(100, 3), Ok(vec![34, 33, 33]));
        assert_eq!(dividir_parcelas(1000, 3), Ok(vec![334, 333, 333]));
        assert_eq!(dividir_parcelas(50, 5), Ok(vec![10, 10, 10, 10, 10]));
        assert!(dividir_parcelas(100, 0).is_err());
    }

    #[test]
    fn avalia_desconto_valido() {
        assert_eq!(aplicar_desconto_estrito(1000, 15), 850);
        assert_eq!(aplicar_desconto_estrito(500, 100), 0);
        assert_eq!(aplicar_desconto_estrito(500, 0), 500);
    }

    #[test]
    #[should_panic(expected = "acima de 100")]
    fn avalia_panic_desconto_invalido() {
        let _ = aplicar_desconto_estrito(500, 101);
    }
}
"#,
        expected_stdout: &["Parcelas: [334, 333, 333] | Com desconto: 850"],
        required_patterns: &["#[cfg(test)]", "#[test]", "#[should_panic", "assert_eq!"],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Em `dividir_parcelas`, calcule `let base = total_centavos / qtd_parcelas;` e `let resto = total_centavos % qtd_parcelas;`. Para cada índice `i` em `0..qtd_parcelas`, a parcela vale `base + if i < resto { 1 } else { 0 }`.",
            "Em `aplicar_desconto_estrito`, comece com `if percentual > 100 { panic!(\"Percentual invalido: acima de 100\"); }`.",
            "No módulo `tests`, crie `#[test] fn testa_parcelas() -> Result<(), String> { let p = dividir_parcelas(100, 3)?; assert_eq!(p, vec![34, 33, 33]); Ok(()) }` e outro teste com `#[should_panic(expected = \"acima de 100\")]`.",
        ],
        solution_code: r#"pub fn dividir_parcelas(total_centavos: u64, qtd_parcelas: u64) -> Result<Vec<u64>, String> {
    if qtd_parcelas == 0 {
        return Err(String::from(
            "Quantidade de parcelas deve ser maior que zero",
        ));
    }
    let base = total_centavos / qtd_parcelas;
    let resto = total_centavos % qtd_parcelas;
    let parcelas = (0..qtd_parcelas)
        .map(|i| base + if i < resto { 1 } else { 0 })
        .collect();
    Ok(parcelas)
}

pub fn aplicar_desconto_estrito(valor: u64, percentual: u8) -> u64 {
    if percentual > 100 {
        panic!("Percentual invalido: acima de 100");
    }
    valor - (valor * percentual as u64) / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_divisao_exata_com_result() -> Result<(), String> {
        let parcelas = dividir_parcelas(100, 3)?;
        assert_eq!(parcelas, vec![34, 33, 33]);
        assert_eq!(parcelas.iter().sum::<u64>(), 100);
        Ok(())
    }

    #[test]
    #[should_panic(expected = "acima de 100")]
    fn testa_rejeicao_percentual_acima_de_100() {
        let _ = aplicar_desconto_estrito(1000, 120);
    }
}

fn main() {
    let parcelas = dividir_parcelas(1000, 3).unwrap();
    let final_vista = aplicar_desconto_estrito(1000, 15);
    println!("Parcelas: {:?} | Com desconto: {}", parcelas, final_vista);
}
"#,
        solution_explanation: "Distribuímos os centavos restantes nas primeiras `resto` parcelas garantindo conservação financeira exata, validamos o contrato estrito com `panic!` para percentuais impossíveis e exercitamos os dois estilos idiomáticos de testes unitários em Rust: retorno `Result<(), String>` com `?` e `#[should_panic(expected = ...)]`.",
        related_project_id: None,
    },
];
