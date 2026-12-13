use crate::models::{Lesson, QaItem, Quiz, SyntaxItem};

pub const LESSONS: &[Lesson] = &[
    // =========================================================================
    // AULA 21 — TIPOS GENÉRICOS E MONOMORFIZAÇÃO
    // =========================================================================
    Lesson {
        id: "21-generics",
        number: 21,
        track_number: 6,
        track_title: "Trilha 6: Abstração de Custo Zero — Generics, Traits e Lifetimes",
        title: "Tipos Genéricos (<T>) e o Segredo da Monomorfização",
        subtitle: "Escrevendo Funções, Structs, Enums e Blocos impl Reutilizáveis sem Pagar 1 Nanossegundo em Runtime",
        level: "Avançado",
        estimated_minutes: 35,
        theory_html: r###"
<h3>Reutilização Máxima, Velocidade de Código Escrito à Mão</h3>
<p>Você já vem usando <strong>Generics</strong> desde as aulas anteriores: <code>Option&lt;T&gt;</code>, <code>Result&lt;T, E&gt;</code>, <code>Vec&lt;T&gt;</code> e <code>HashMap&lt;K, V&gt;</code> são todos tipos parametrizados! Em vez de duplicar a mesma struct ou função para <code>i32</code>, <code>f64</code> e <code>String</code>, declaramos <strong>parâmetros de tipo</strong> entre sinais de menor e maior (<code>&lt;T&gt;</code>, <code>&lt;T, U&gt;</code>).</p>

<h3>1. Generics em Funções, Structs e Enums</h3>
<p>Para introduzir um parâmetro genérico, sempre o declaramos primeiro logo após o nome da função, struct ou enum:</p>

<pre><code>// 1. Função Genérica (exigindo que `T` possa ser comparado com `&gt;` via `PartialOrd`):
fn maior_de_dois&lt;T: PartialOrd&gt;(a: T, b: T) -&gt; T {
    if a &gt; b { a } else { b }
}

// 2. Struct Genérica com DOIS parâmetros independentes `T` e `U`:
#[derive(Debug, Clone, PartialEq)]
struct Par&lt;T, U&gt; {
    primeiro: T,
    segundo: U,
}

// 3. Enum Genérico (exatamente como `Option&lt;T&gt;` e `Result&lt;T, E&gt;` são feitos!):
enum RespostaApi&lt;D&gt; {
    Carregando,
    Dados(D),
    Falha(String),
}</code></pre>

<h3>2. Generics em Blocos <code>impl</code> (Gerais vs Especializados!)</h3>
<p>Ao implementar métodos para <code>Par&lt;T, U&gt;</code>, escrevemos <code>impl&lt;T, U&gt; Par&lt;T, U&gt;</code>: o primeiro <code>&lt;T, U&gt;</code> após <code>impl</code> avisa ao compilador <em>"T e U são parâmetros genéricos, e não structs concretas chamadas T e U"</em>!</p>
<p>E o mais incrível: você também pode criar um bloco <code>impl</code> <strong>exclusivo para um tipo concreto específico</strong> (como <code>impl Par&lt;f64, f64&gt;</code>) e até misturar parâmetros genéricos novos no próprio método!</p>

<pre><code>impl&lt;T, U&gt; Par&lt;T, U&gt; {
    pub fn novo(primeiro: T, segundo: U) -&gt; Self {
        Self { primeiro, segundo }
    }

    // Método com seu próprio genérico extra `&lt;V&gt;`!
    pub fn trocar_segundo&lt;V&gt;(self, novo_segundo: V) -&gt; Par&lt;T, V&gt; {
        Par {
            primeiro: self.primeiro,
            segundo: novo_segundo,
        }
    }
}

// Métodos que SÓ existem quando ambos os campos são `f64`!
impl Par&lt;f64, f64&gt; {
    pub fn distancia_origem(&amp;self) -&gt; f64 {
        (self.primeiro.powi(2) + self.segundo.powi(2)).sqrt()
    }
}</code></pre>

<div class="callout info">
<strong>A Sintaxe Turbofish (<code>::&lt;Tipo&gt;</code>):</strong> Na maioria das vezes o compilador infere <code>T</code> sozinho pelos argumentos. Quando o tipo genérico aparece apenas no retorno (como em <code>.parse()</code> ou <code>.collect()</code>) e não há anotação na variável, você pode especificá-lo explicitamente com o famoso operador <em>Turbofish</em>: <code>"42".parse::&lt;i32&gt;()</code> ou <code>iter.collect::&lt;Vec&lt;_&gt;&gt;()</code>!
</div>

<h3>3. Como Rust Torna Generics Tão Rápidos Quanto C? Monomorfização!</h3>
<p>Em Java ou C#/Go (em vários cenários) ou linguagens dinâmicas, valores genéricos muitas vezes sofrem <em>boxing</em> (alocação indireta no Heap via ponteiros) ou despacho virtual em tempo de execução.</p>
<p>O Rust usa <strong>Monomorfização</strong> em tempo de compilação: o compilador analisa todos os tipos concretos com os quais você realmente chamou sua função/struct genérica e gera versões nativas especializadas e otimizadas para cada um!</p>

<div class="mem-diagram"><pre>
 Seu Código-Fonte:                     Binário Gerado pelo `rustc` (Zero Custo!):
 ┌───────────────────────────┐         ┌────────────────────────────────────────┐
 │ fn identidade&lt;T&gt;(x: T)-&gt;T │         │ fn identidade_i32(x: i32) -&gt; i32       │
 │                           │ ──────&gt; │   (registrador puro na CPU, inline!)   │
 │ identidade(10_i32);       │         │ fn identidade_f64(x: f64) -&gt; f64       │
 │ identidade(3.14_f64);     │         │   (registrador XMM puro, sem Heap!)    │
 └───────────────────────────┘         └────────────────────────────────────────┘
</pre></div>

<div class="callout tip">
<strong>Abstração de Custo Zero (Zero-Cost Abstraction):</strong> Bjarne Stroustrup cunhou o princípio que guia o Rust: <em>"O que você não usa, você não paga. E o que você usa, você não conseguiria escrever mais rápido à mão em código de baixo nível!"</em> Usar <code>Option&lt;i32&gt;</code> ou <code>Par&lt;u64, bool&gt;</code> gera exatamente o mesmo código de máquina que structs escritas manualmente para esses tipos!
</div>

<table>
    <thead>
        <tr>
            <th>Onde</th>
            <th>Sintaxe</th>
            <th>Observação</th>
        </tr>
    </thead>
    <tbody>
        <tr>
            <td>Função</td>
            <td><code>fn embrulhar&lt;T&gt;(v: T) -&gt; Caixa&lt;T&gt;</code></td>
            <td>Inferido nos argumentos ou passado via Turbofish <code>embrulhar::&lt;u8&gt;(5)</code>.</td>
        </tr>
        <tr>
            <td>Struct / Enum</td>
            <td><code>struct Caixa&lt;T&gt; { item: T }</code></td>
            <td>Cada combinação concreta (<code>Caixa&lt;i32&gt;</code>, <code>Caixa&lt;String&gt;</code>) tem seu layout exato.</td>
        </tr>
        <tr>
            <td>Impl Geral</td>
            <td><code>impl&lt;T&gt; Caixa&lt;T&gt; { ... }</code></td>
            <td>Vale para qualquer tipo <code>T</code> sem restrições.</td>
        </tr>
        <tr>
            <td>Impl Especializado</td>
            <td><code>impl Caixa&lt;String&gt; { ... }</code></td>
            <td>Sem <code>&lt;T&gt;</code> após <code>impl</code>, pois <code>String</code> é um tipo concreto!</td>
        </tr>
    </tbody>
</table>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "struct Pilha<T>",
                meaning: "Declara uma struct parametrizada pelo tipo genérico `T` (decidido em cada uso).",
            },
            SyntaxItem {
                token: "impl<T> Pilha<T>",
                meaning: "O primeiro `<T>` declara o parâmetro genérico no escopo do bloco `impl`; o segundo aplica-o a `Pilha`.",
            },
            SyntaxItem {
                token: "impl Pilha<i32>",
                meaning: "Implementa métodos exclusivos para quando `Pilha` contém especificamente `i32`.",
            },
            SyntaxItem {
                token: "funcao::<u64>(arg)",
                meaning: "Sintaxe Turbofish (`::<Tipo>`): informa explicitamente ao compilador qual tipo concreto substituir em `T`.",
            },
            SyntaxItem {
                token: "Vec<_>",
                meaning: "Placeholder `_` em tipos: pede ao compilador para inferir o tipo interno enquanto você fixa o container `Vec`.",
            },
        ],
        tips: &[
            "Diferente de C++ (onde erros em templates só explodem quando alguém instancia o template com um tipo incompatível, gerando páginas de erros crípticos), o Rust verifica o corpo da função genérica ANTES da monomorfização! Você só pode usar operações em `T` que os Trait Bounds na assinatura garantirem.",
            "Qual é o único trade-off da Monomorfização? Se você instanciar uma struct/função gigante com 50 tipos diferentes, o compilador gera 50 cópias especializadas do código de máquina (aumentando um pouco o tempo de compilação e o tamanho do executável em troca de velocidade máxima em runtime).",
            "Por convenção em Rust, parâmetros genéricos usam letras maiúsculas curtas ou PascalCase descritivo: `T` (Type), `E` (Error), `K`/`V` (Key/Value), `R` (Reader), `W` (Writer).",
            "Você também pode usar Const Generics para parametrizar tipos por valores constantes em tempo de compilação, como `struct Matriz<T, const N: usize> { dados: [T; N] }`!",
        ],
        qa: &[
            QaItem {
                question: "Por que `fn somar<T>(a: T, b: T) -> T { a + b }` não compila sem adicionar nada ao `<T>`?",
                answer: "Porque `T` sozinho significa literalmente QUALQUER tipo do universo (inclusive uma struct `ConexaoBanco` que não sabe o que é `+`!). Em Rust, toda capacidade usada sobre `T` precisa estar declarada no contrato da assinatura (ex: `T: std::ops::Add<Output = T>`), como aprofundaremos na próxima aula!",
            },
            QaItem {
                question: "Por que escrevemos `texto.parse::<i32>()` com `::` antes do `<i32>` (Turbofish) em vez de `texto.parse<i32>()`?",
                answer: "Porque em expressões do Rust, `<` sem `::` seria ambíguo para o parser gramatical com o operador de comparação 'menor que' (`a.parse < i32 > (b)`)! Os dois-pontos duplos `::<...>` eliminam 100% da ambiguidade sintática.",
            },
            QaItem {
                question: "`Par<i32, i32>` e `Par<i32, String>` são o mesmo tipo em tempo de execução?",
                answer: "Não! Após a monomorfização, são dois tipos completamente distintos com tamanhos em bytes diferentes na Stack (`8 bytes` para dois `i32` vs `32 bytes` para `i32` + `String` + alinhamento).",
            },
        ],
        quiz: Quiz {
            question: "O que é 'Monomorfização' no compilador Rust?",
            options: &[
                "Converter todos os tipos genéricos em ponteiros `void*` alocados no Heap em tempo de execução.",
                "O processo em tempo de compilação que substitui tipos genéricos pelos tipos concretos efetivamente usados, gerando código de máquina especializado com zero overhead de runtime.",
                "Uma restrição que impede structs em Rust de terem mais de um parâmetro genérico `<T>`.",
                "Um coletor de lixo (Garbage Collector) exclusivo para estruturas genéricas.",
            ],
            correct_index: 1,
            explanation: "Na monomorfização, o `rustc` gera em tempo de compilação funções e layouts concretos dedicados para cada tipo utilizado (ex.: uma versão para `i32` e outra para `String`), eliminando qualquer indireção ou custo em tempo de execução!",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Pilha Genérica (<code>Pilha&lt;T&gt;</code>) com Especialização Numérica</h4>
<p>Vamos implementar uma estrutura de dados clássica 100% genérica na memória contígua de um <code>Vec&lt;T&gt;</code>, além de um método especializado exclusivo para <code>Pilha&lt;i64&gt;</code>:</p>
<ol>
    <li>Crie a struct genérica <code>Pilha&lt;T&gt;</code> (com <code>#[derive(Debug, Clone, PartialEq)]</code>) contendo um campo privado <code>itens: Vec&lt;T&gt;</code>.</li>
    <li>Em um bloco <code>impl&lt;T&gt; Pilha&lt;T&gt;</code>, implemente:
        <ul>
            <li><code>pub fn nova() -&gt; Self</code> (inicia com vetor vazio)</li>
            <li><code>pub fn empilhar(&amp;mut self, valor: T)</code></li>
            <li><code>pub fn desempilhar(&amp;mut self) -&gt; Option&lt;T&gt;</code> (remove e retorna o topo)</li>
            <li><code>pub fn topo(&amp;self) -&gt; Option&lt;&amp;T&gt;</code> (apenas espia o último elemento com <code>self.itens.last()</code>)</li>
            <li><code>pub fn tamanho(&amp;self) -&gt; usize</code></li>
            <li><code>pub fn mapear&lt;U, F: FnMut(T) -&gt; U&gt;(self, f: F) -&gt; Pilha&lt;U&gt;</code>: consome a pilha atual, transforma cada elemento com <code>self.itens.into_iter().map(f).collect()</code> e devolve uma nova <code>Pilha&lt;U&gt;</code>!</li>
        </ul>
    </li>
    <li>Em um segundo bloco <strong>especializado</strong> <code>impl Pilha&lt;i64&gt;</code>, implemente <code>pub fn soma_total(&amp;self) -&gt; i64</code> que retorna a soma de todos os números da pilha (<code>self.itens.iter().sum()</code>).</li>
    <li>No <code>main</code>, teste uma <code>Pilha&lt;&amp;str&gt;</code> e uma <code>Pilha&lt;i64&gt;</code> conforme o código base!</li>
</ol>
"###,
        starter_code: r###"#[derive(Debug, Clone, PartialEq)]
pub struct Pilha<T> {
    itens: Vec<T>,
}

impl<T> Pilha<T> {
    pub fn nova() -> Self {
        todo!()
    }

    pub fn empilhar(&mut self, valor: T) {
        todo!()
    }

    pub fn desempilhar(&mut self) -> Option<T> {
        todo!()
    }

    pub fn topo(&self) -> Option<&T> {
        todo!()
    }

    pub fn tamanho(&self) -> usize {
        todo!()
    }

    pub fn mapear<U, F: FnMut(T) -> U>(self, f: F) -> Pilha<U> {
        todo!()
    }
}

impl Pilha<i64> {
    pub fn soma_total(&self) -> i64 {
        todo!()
    }
}

fn main() {
    let mut textos = Pilha::nova();
    textos.empilhar("Rust");
    textos.empilhar("Generics");
    println!("Topo texto: {:?} (tam={})", textos.topo(), textos.tamanho());

    let mut nums = Pilha::nova();
    nums.empilhar(10_i64);
    nums.empilhar(20_i64);
    nums.empilhar(12_i64);
    println!("Soma i64: {}", nums.soma_total());

    let dobrados = nums.mapear(|n| n * 2);
    println!("Soma dobrada: {}", dobrados.soma_total());
}
"###,
        test_harness: r###"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_operacoes_lifo_genericas() {
        let mut p = Pilha::nova();
        assert_eq!(p.tamanho(), 0);
        assert_eq!(p.topo(), None);

        p.empilhar(String::from("A"));
        p.empilhar(String::from("B"));
        assert_eq!(p.tamanho(), 2);
        assert_eq!(p.topo(), Some(&String::from("B")));
        assert_eq!(p.desempilhar(), Some(String::from("B")));
        assert_eq!(p.desempilhar(), Some(String::from("A")));
        assert_eq!(p.desempilhar(), None);
    }

    #[test]
    fn testa_mapear_e_especializacao_i64() {
        let mut p = Pilha::nova();
        p.empilhar(3_i64);
        p.empilhar(7_i64);
        assert_eq!(p.soma_total(), 10);

        let em_texto: Pilha<String> = p.mapear(|x| format!("#{}", x));
        assert_eq!(em_texto.topo(), Some(&String::from("#7")));
    }
}
"###,
        expected_stdout: &[
            "Topo texto: Some(\"Generics\") (tam=2)",
            "Soma i64: 42",
            "Soma dobrada: 84",
        ],
        required_patterns: &["struct Pilha<T>", "impl<T> Pilha<T>", "impl Pilha<i64>"],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Os métodos de `Vec<T>` encaixam como uma luva em uma pilha LIFO: `Vec::new()`, `self.itens.push(valor)`, `self.itens.pop()`, `self.itens.last()` e `self.itens.len()`.",
            "Em `mapear`, construa `Pilha { itens: self.itens.into_iter().map(f).collect() }`.",
            "Em `impl Pilha<i64>`, `soma_total` basta retornar `self.itens.iter().sum()`!",
        ],
        solution_code: r###"#[derive(Debug, Clone, PartialEq)]
pub struct Pilha<T> {
    itens: Vec<T>,
}

impl<T> Pilha<T> {
    pub fn nova() -> Self {
        Self { itens: Vec::new() }
    }

    pub fn empilhar(&mut self, valor: T) {
        self.itens.push(valor);
    }

    pub fn desempilhar(&mut self) -> Option<T> {
        self.itens.pop()
    }

    pub fn topo(&self) -> Option<&T> {
        self.itens.last()
    }

    pub fn tamanho(&self) -> usize {
        self.itens.len()
    }

    pub fn mapear<U, F: FnMut(T) -> U>(self, f: F) -> Pilha<U> {
        Pilha {
            itens: self.itens.into_iter().map(f).collect(),
        }
    }
}

impl Pilha<i64> {
    pub fn soma_total(&self) -> i64 {
        self.itens.iter().sum()
    }
}

fn main() {
    let mut textos = Pilha::nova();
    textos.empilhar("Rust");
    textos.empilhar("Generics");
    println!("Topo texto: {:?} (tam={})", textos.topo(), textos.tamanho());

    let mut nums = Pilha::nova();
    nums.empilhar(10_i64);
    nums.empilhar(20_i64);
    nums.empilhar(12_i64);
    println!("Soma i64: {}", nums.soma_total());

    let dobrados = nums.mapear(|n| n * 2);
    println!("Soma dobrada: {}", dobrados.soma_total());
}
"###,
        solution_explanation: "Criamos `Pilha<T>` capaz de guardar qualquer tipo `T` com segurança estática e performance de vetor contíguo! O bloco `impl<T> Pilha<T>` define o comportamento universal (inclusive `mapear`, que transita de `Pilha<T>` para `Pilha<U>`!), enquanto `impl Pilha<i64>` disponibiliza `.soma_total()` exclusivamente para pilhas de inteiros de 64 bits.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 22 — TRAITS: DEFININDO CONTRATOS E TRAIT BOUNDS
    // =========================================================================
    Lesson {
        id: "22-traits-contratos",
        number: 22,
        track_number: 6,
        track_title: "Trilha 6: Abstração de Custo Zero — Generics, Traits e Lifetimes",
        title: "Traits: Contratos, Implementações Padrão, Trait Bounds e Orphan Rule",
        subtitle: "A espinha dorsal da composição em Rust: onde Interfaces encontram Typeclasses de Haskell",
        level: "Avançado",
        estimated_minutes: 40,
        theory_html: r###"
<h3>O Que É um <code>trait</code> em Rust?</h3>
<p>Um <strong><code>trait</code></strong> define um <strong>contrato de comportamento compartilhado</strong>. Se você conhece <em>interfaces</em> (Java/TypeScript/Go) ou <em>typeclasses</em> (Haskell), vai se sentir em casa — mas em Rust os traits vão muito além: eles governam desde operadores matemáticos (<code>+</code> é <code>std::ops::Add</code>!) e formatação (<code>Display</code>) até envio seguro entre threads (<code>Send</code> e <code>Sync</code>)!</p>

<h3>1. Declarando Traits e Métodos com Implementação Padrão</h3>
<p>Um trait pode exigir métodos obrigatórios (apenas a assinatura terminada em <code>;</code>) e também fornecer <strong>métodos com corpo padrão</strong> que reutilizam os métodos obrigatórios!</p>

<pre><code>pub trait Tributavel {
    // Método obrigatório: cada tipo DEVE implementar o seu
    fn valor_base_centavos(&amp;self) -&gt; u64;

    // Método com implementação padrão (o tipo pode aceitar ou sobrescrever!):
    fn aliquota_percentual(&amp;self) -&gt; u64 {
        10 // 10% por padrão
    }

    // Método padrão construído em cima dos anteriores:
    fn imposto_centavos(&amp;self) -&gt; u64 {
        (self.valor_base_centavos() * self.aliquota_percentual()) / 100
    }
}

struct ServicoConsultoria {
    horas: u64,
    valor_hora: u64,
}

impl Tributavel for ServicoConsultoria {
    fn valor_base_centavos(&amp;self) -&gt; u64 {
        self.horas * self.valor_hora
    }
    // Ganha `aliquota_percentual()` (10%) e `imposto_centavos()` automaticamente!
}</code></pre>

<h3>2. Restringindo Generics: Trait Bounds (<code>T: Trait</code>) e Cláusula <code>where</code></h3>
<p>Na aula anterior vimos que uma função genérica <code>fn f&lt;T&gt;(x: T)</code> não pode chamar métodos em <code>x</code> a menos que declare quais contratos <code>T</code> cumpre. Fazemos isso com <strong>Trait Bounds</strong>, combináveis com o sinal <code>+</code>:</p>

<pre><code>use std::fmt::Display;

// Sintaxe curta inline com múltiplos bounds (`+`):
fn imprimir_relatorio&lt;T: Tributavel + Display&gt;(item: &amp;T) {
    println!("Item: {} | Imposto: {} centavos", item, item.imposto_centavos());
}

// Quando há múltiplos genéricos e vários bounds, a cláusula `where` deixa a assinatura limpa!
fn comparar_impostos&lt;A, B&gt;(primeiro: &amp;A, segundo: &amp;B) -&gt; u64
where
    A: Tributavel + Clone,
    B: Tributavel + Display,
{
    primeiro.imposto_centavos().max(segundo.imposto_centavos())
}</code></pre>

<h3>3. Implementações Condicionais (<em>Blanket Implementations</em>)</h3>
<p>Em Rust, você pode implementar métodos (ou até um trait inteiro!) <strong>apenas para os tipos <code>T</code> que satisfizerem determinados traits</strong>! É exatamente assim que a biblioteca padrão dá <code>.to_string()</code> para qualquer tipo do universo que implemente <code>Display</code>:</p>

<pre><code>// Na biblioteca padrão do Rust existe literalmente isto:
// impl&lt;T: fmt::Display&gt; ToString for T { ... }

struct Envelope&lt;T&gt; {
    conteudo: T,
}

// Este bloco `impl` SÓ existe se `T` implementar `Clone` E `PartialEq`!
impl&lt;T: Clone + PartialEq&gt; Envelope&lt;T&gt; {
    fn duplicar_se_igual(&amp;self, amostra: &amp;T) -&gt; Option&lt;T&gt; {
        if &amp;self.conteudo == amostra {
            Some(self.conteudo.clone())
        } else {
            None
        }
    }
}</code></pre>

<h3>4. Supertraits e a Regra do Órfão (<em>Orphan Rule</em>)</h3>
<ul>
    <li><strong>Supertraits (<code>trait Auditavel: Tributavel + fmt::Debug</code>):</strong> Diz que para um tipo implementar <code>Auditavel</code>, ele <strong>precisa obrigatoriamente</strong> implementar também <code>Tributavel</code> e <code>Debug</code>!</li>
    <li><strong>Regra do Órfão (Coerência):</strong> Você pode implementar um trait externo (ex: <code>Display</code> da std) para uma struct <strong>sua</strong>, OU implementar um trait <strong>seu</strong> até mesmo para tipos externos (ex: <code>impl Tributavel for u64</code>!!). Porém, você <strong>NÃO pode implementar um trait externo para um tipo externo</strong> (ex: implementar <code>Display</code> para <code>Vec&lt;i32&gt;</code>)!</li>
</ul>

<div class="mem-diagram"><pre>
 Regra do Órfão (Pelo menos UM dos dois precisa morar na SUA crate!):
 ┌─────────────────────┬─────────────────────┬────────────────────────────┐
 │ Trait               │ Tipo                │ Permitido pelo Compilador? │
 ├─────────────────────┼─────────────────────┼────────────────────────────┤
 │ Seu Trait           │ Seu Tipo            │ SIM                        │
 │ Trait Externo (std) │ Seu Tipo            │ SIM (ex: Display pro User) │
 │ Seu Trait           │ Tipo Externo (std)  │ SIM (Extension Trait!)     │
 │ Trait Externo (std) │ Tipo Externo (std)  │ NÃO! (Use Newtype Wrapper) │
 └─────────────────────┴─────────────────────┴────────────────────────────┘
</pre></div>

<div class="callout tip">
<strong>Como contornar a Regra do Órfão legalmente?</strong> Com o <strong>Padrão Newtype</strong> da Aula 13! Basta envolver o tipo externo numa Tuple Struct local: <code>struct MeuVetor(Vec&lt;i32&gt;);</code>. Como <code>MeuVetor</code> pertence à sua crate, você pode implementar <code>Display</code> para ele livremente!
</div>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "pub trait Resumivel { ... }",
                meaning: "Define um contrato público de métodos que qualquer struct, enum ou tipo primitivo pode implementar.",
            },
            SyntaxItem {
                token: "impl Resumivel for Artigo",
                meaning: "Conecta concretamente o contrato `Resumivel` ao tipo `Artigo`.",
            },
            SyntaxItem {
                token: "<T: Clone + Display>",
                meaning: "Trait Bound múltiplo: restringe `T` apenas a tipos que implementam tanto `Clone` quanto `Display`.",
            },
            SyntaxItem {
                token: "where T: Debug, U: Clone",
                meaning: "Cláusula `where`: move restrições de tipos genéricos para depois da lista de parâmetros, melhorando a legibilidade.",
            },
            SyntaxItem {
                token: "trait SubTrait: SuperTrait",
                meaning: "Supertrait: exige que todo tipo que implemente `SubTrait` também implemente `SuperTrait`.",
            },
        ],
        tips: &[
            "Para chamar um método de um trait (ex: `meu_item.resumir()`), o trait PRECISA estar importado no escopo atual (`use meu_modulo::Resumivel;`)! É por isso que às vezes precisamos de `use std::io::Write;` para chamar `.write_all(...)` num arquivo.",
            "Extension Traits: graças à Orphan Rule permitir 'Seu Trait em Tipo Externo', você pode adicionar métodos novos a `str` ou `i32` dentro da sua crate! Ex: `trait MoedaExt { fn em_reais(self) -> String; } impl MoedaExt for i64 { ... }` permite escrever `1500_i64.em_reais()`!",
            "Traits também podem ter Tipos Associados (`type Item;` como em `Iterator`) e Constantes Associadas (`const ID_TIPO: u8;`), deixando contratos extremamente expressivos.",
            "Quando uma função genérica tem Trait Bounds como `fn processar<T: Tributavel>(x: &T)`, ela continua usando Monomorfização (despacho estático de custo zero)!",
        ],
        qa: &[
            QaItem {
                question: "Por que a Regra do Órfão (Orphan Rule) existe em Rust?",
                answer: "Para garantir Coerência Global! Imagine se a crate A e a crate B implementassem `Hash` de formas diferentes para um tipo da crate C, e seu projeto importasse A e B: qual `Hash` o `HashMap` usaria? Seria o caos! A Regra do Órfão garante matematicamente que nunca existirão duas implementações conflitantes do mesmo trait para o mesmo tipo no ecossistema inteiro.",
            },
            QaItem {
                question: "Se um trait tem um método com implementação padrão, o tipo que o implementa é obrigado a reescrevê-lo?",
                answer: "Não! Ele ganha o método padrão de graça, mas tem total liberdade para sobrescrevê-lo caso exista uma implementação mais específica ou otimizada para aquele tipo.",
            },
            QaItem {
                question: "`trait Admin: Usuario` significa que `Admin` herda os campos de `Usuario`?",
                answer: "Não! Traits nunca contêm campos de memória, apenas comportamentos. `trait Admin: Usuario` significa uma restrição lógica: 'todo tipo concreto que quiser implementar `Admin` deve primeiro implementar o contrato `Usuario`', permitindo chamar métodos de `Usuario` dentro dos métodos padrão de `Admin`.",
            },
        ],
        quiz: Quiz {
            question: "De acordo com a Regra do Órfão (Orphan Rule) do Rust, qual das implementações abaixo é PROIBIDA pelo compilador dentro da sua crate?",
            options: &[
                "Implementar o trait `std::fmt::Display` para uma `struct Cliente` criada na sua crate.",
                "Implementar um `trait Formatavel` criado na sua crate para o tipo `String` da biblioteca padrão.",
                "Implementar o trait `std::fmt::Display` diretamente para `Vec<String>` (ambos da biblioteca padrão).",
                "Implementar um `trait Formatavel` criado na sua crate para uma `struct Cliente` da sua crate.",
            ],
            correct_index: 2,
            explanation: "Nem `std::fmt::Display` nem `Vec<String>` foram definidos na sua crate! Para evitar conflitos entre bibliotecas (quebra de coerência), o Rust exige que pelo menos o trait OU o tipo alvo seja local à crate atual.",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Sistema de Métricas com Traits, Implementação Padrão e <code>where</code></h4>
<p>Vamos criar um contrato <code>Pontuavel</code> para ranquear diferentes entidades de uma plataforma gamificada (Cursos e Desafios) usando implementações padrão e <em>Trait Bounds</em>:</p>
<ol>
    <li>Defina o trait público <code>Pontuavel</code> com:
        <ul>
            <li>Método obrigatório: <code>fn nome(&amp;self) -&gt; &amp;str;</code></li>
            <li>Método obrigatório: <code>fn pontos_base(&amp;self) -&gt; u32;</code></li>
            <li>Método com <strong>implementação padrão</strong>: <code>fn multiplicador(&amp;self) -&gt; u32 { 1 }</code></li>
            <li>Método com <strong>implementação padrão</strong>: <code>fn pontuacao_final(&amp;self) -&gt; u32 { self.pontos_base() * self.multiplicador() }</code></li>
        </ul>
    </li>
    <li>Implemente <code>Pontuavel</code> para <code>AulaConcluida { titulo: String, minutos: u32 }</code>:
        <ul>
            <li><code>nome</code> retorna <code>&amp;self.titulo</code>; <code>pontos_base</code> retorna <code>self.minutos * 2</code>; mantém o <code>multiplicador</code> padrão (<code>1</code>).</li>
        </ul>
    </li>
    <li>Implemente <code>Pontuavel</code> para <code>ProjetoPratico { titulo: String, nota: u32, destaque: bool }</code>:
        <ul>
            <li><code>nome</code> retorna <code>&amp;self.titulo</code>; <code>pontos_base</code> retorna <code>self.nota * 10</code>; e <strong>sobrescreve</strong> <code>multiplicador</code> para retornar <code>2</code> se <code>self.destaque</code> for <code>true</code>, ou <code>1</code> caso contrário!</li>
        </ul>
    </li>
    <li>Implemente a função genérica <code>melhor_entre&lt;'a, T&gt;(itens: &amp;'a [T]) -&gt; Option&lt;&amp;'a T&gt; where T: Pontuavel</code> que devolve uma referência ao item com maior <code>pontuacao_final()</code> (retornando <code>None</code> se a fatia for vazia).</li>
    <li>No <code>main</code>, execute o código base imprimindo a pontuação do projeto em destaque e o melhor projeto da lista!</li>
</ol>
"###,
        starter_code: r###"pub trait Pontuavel {
    fn nome(&self) -> &str;
    fn pontos_base(&self) -> u32;

    fn multiplicador(&self) -> u32 {
        1
    }

    fn pontuacao_final(&self) -> u32 {
        self.pontos_base() * self.multiplicador()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AulaConcluida {
    pub titulo: String,
    pub minutos: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProjetoPratico {
    pub titulo: String,
    pub nota: u32,
    pub destaque: bool,
}

// 1. Implemente `Pontuavel` para `AulaConcluida`

// 2. Implemente `Pontuavel` para `ProjetoPratico` (sobrescrevendo `multiplicador`)

pub fn melhor_entre<'a, T>(itens: &'a [T]) -> Option<&'a T>
where
    T: Pontuavel,
{
    todo!()
}

fn main() {
    let aula = AulaConcluida {
        titulo: String::from("Traits em Rust"),
        minutos: 40,
    };
    let projetos = vec![
        ProjetoPratico {
            titulo: String::from("CLI Grep"),
            nota: 9,
            destaque: false,
        },
        ProjetoPratico {
            titulo: String::from("Servidor HTTP"),
            nota: 8,
            destaque: true,
        },
    ];

    println!("Aula '{}': {} pts", aula.nome(), aula.pontuacao_final());
    if let Some(campeao) = melhor_entre(&projetos) {
        println!(
            "Melhor projeto: '{}' com {} pts",
            campeao.nome(),
            campeao.pontuacao_final()
        );
    }
}
"###,
        test_harness: r###"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_implementacao_padrao_e_sobrescrita() {
        let a = AulaConcluida {
            titulo: String::from("Generics"),
            minutos: 25,
        };
        assert_eq!(a.pontuacao_final(), 50);

        let p_normal = ProjetoPratico {
            titulo: String::from("Calc"),
            nota: 10,
            destaque: false,
        };
        let p_destaque = ProjetoPratico {
            titulo: String::from("Compiler"),
            nota: 10,
            destaque: true,
        };
        assert_eq!(p_normal.pontuacao_final(), 100);
        assert_eq!(p_destaque.pontuacao_final(), 200);
    }

    #[test]
    fn testa_melhor_entre_generico() {
        let vazio: [AulaConcluida; 0] = [];
        assert_eq!(melhor_entre(&vazio), None);

        let aulas = [
            AulaConcluida { titulo: String::from("A1"), minutos: 15 },
            AulaConcluida { titulo: String::from("A2"), minutos: 45 },
            AulaConcluida { titulo: String::from("A3"), minutos: 30 },
        ];
        assert_eq!(melhor_entre(&aulas).map(|a| a.nome()), Some("A2"));
    }
}
"###,
        expected_stdout: &[
            "Aula 'Traits em Rust': 80 pts",
            "Melhor projeto: 'Servidor HTTP' com 160 pts",
        ],
        required_patterns: &[
            "trait Pontuavel",
            "impl Pontuavel for AulaConcluida",
            "impl Pontuavel for ProjetoPratico",
            "where",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Em `impl Pontuavel for AulaConcluida`, implemente apenas `nome(&self) -> &str` e `pontos_base(&self) -> u32 { self.minutos * 2 }`. Não precisa repetir `multiplicador` nem `pontuacao_final`!",
            "Em `impl Pontuavel for ProjetoPratico`, além de `nome` e `pontos_base` (`self.nota * 10`), adicione `fn multiplicador(&self) -> u32 { if self.destaque { 2 } else { 1 } }`.",
            "Em `melhor_entre`, você pode usar `itens.iter().max_by_key(|item| item.pontuacao_final())` (uma única linha super expressiva da std!) ou um loop comparando o melhor até o momento.",
        ],
        solution_code: r###"pub trait Pontuavel {
    fn nome(&self) -> &str;
    fn pontos_base(&self) -> u32;

    fn multiplicador(&self) -> u32 {
        1
    }

    fn pontuacao_final(&self) -> u32 {
        self.pontos_base() * self.multiplicador()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AulaConcluida {
    pub titulo: String,
    pub minutos: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProjetoPratico {
    pub titulo: String,
    pub nota: u32,
    pub destaque: bool,
}

impl Pontuavel for AulaConcluida {
    fn nome(&self) -> &str {
        &self.titulo
    }

    fn pontos_base(&self) -> u32 {
        self.minutos * 2
    }
}

impl Pontuavel for ProjetoPratico {
    fn nome(&self) -> &str {
        &self.titulo
    }

    fn pontos_base(&self) -> u32 {
        self.nota * 10
    }

    fn multiplicador(&self) -> u32 {
        if self.destaque {
            2
        } else {
            1
        }
    }
}

pub fn melhor_entre<'a, T>(itens: &'a [T]) -> Option<&'a T>
where
    T: Pontuavel,
{
    itens.iter().max_by_key(|item| item.pontuacao_final())
}

fn main() {
    let aula = AulaConcluida {
        titulo: String::from("Traits em Rust"),
        minutos: 40,
    };
    let projetos = vec![
        ProjetoPratico {
            titulo: String::from("CLI Grep"),
            nota: 9,
            destaque: false,
        },
        ProjetoPratico {
            titulo: String::from("Servidor HTTP"),
            nota: 8,
            destaque: true,
        },
    ];

    println!("Aula '{}': {} pts", aula.nome(), aula.pontuacao_final());
    if let Some(campeao) = melhor_entre(&projetos) {
        println!(
            "Melhor projeto: '{}' com {} pts",
            campeao.nome(),
            campeao.pontuacao_final()
        );
    }
}
"###,
        solution_explanation: "Observe como `Pontuavel` concentra a regra `pontuacao_final` num único lugar: `AulaConcluida` implementa apenas 2 métodos e ganha o restante gratuitamente, enquanto `ProjetoPratico` personaliza `multiplicador` sem reescrever a fórmula final. E em `melhor_entre`, a cláusula `where T: Pontuavel` combinada com `.iter().max_by_key(...)` funciona para qualquer coleção de itens pontuáveis com custo zero de abstração!",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 23 — POLIMORFISMO ESTÁTICO VS DINÂMICO (DYN TRAIT) E STD TRAITS
    // =========================================================================
    Lesson {
        id: "23-polimorfismo-dyn-std-traits",
        number: 23,
        track_number: 6,
        track_title: "Trilha 6: Abstração de Custo Zero — Generics, Traits e Lifetimes",
        title: "Polimorfismo Estático (impl Trait) vs Dinâmico (dyn Trait) e Traits da Std",
        subtitle: "Despacho por vtable, Coleções Heterogêneas com Box<dyn Trait> e o Top 5 Traits da Biblioteca Padrão",
        level: "Avançado",
        estimated_minutes: 40,
        theory_html: r###"
<h3>Duas Formas de Polimorfismo: Você Escolhe o Trade-off!</h3>
<p>Na maioria das linguagens orientadas a objetos, toda chamada através de uma interface usa despacho dinâmico em tempo de execução. Em Rust, <strong>você escolhe explicitamente</strong> entre velocidade estática máxima e flexibilidade dinâmica em tempo de execução!</p>

<h3>1. Polimorfismo Estático com <code>impl Trait</code></h3>
<p>A sintaxe <code>impl Trait</code> pode ser usada em duas posições:</p>
<ul>
    <li><strong>Em parâmetros (<code>fn enviar(n: &amp;impl Notificador)</code>):</strong> Açúcar sintático limpo para <code>fn enviar&lt;T: Notificador&gt;(n: &amp;T)</code>. Usa monomorfização (custo zero!).</li>
    <li><strong>No retorno (<code>fn criar_filtro() -&gt; impl Iterator&lt;Item = i32&gt;</code>):</strong> Diz ao chamador <em>"eu retorno UM tipo concreto específico que implementa este trait, mas não preciso expor o nome gigante dele!"</em> (indispensável para retornar closures e iteradores encadeados!).</li>
</ul>

<div class="callout warn">
<strong>Limitação de <code>-&gt; impl Trait</code> no retorno:</strong> Mesmo escondendo o nome, a função ainda precisa retornar <strong>um único tipo concreto</strong> em todos os ramos <code>if / else</code>! Se o ramo <code>if</code> quiser retornar <code>EmailSender</code> e o <code>else</code> quiser retornar <code>SmsSender</code> (decidido em runtime!), ou se você quiser um <code>Vec</code> misturando ambos na mesma lista, precisamos de <strong>Trait Objects (<code>dyn Trait</code>)</strong>!
</div>

<h3>2. Polimorfismo Dinâmico: Trait Objects (<code>&amp;dyn Trait</code> e <code>Box&lt;dyn Trait&gt;</code>)</h3>
<p>Como <code>EmailSender</code> pode ter 48 bytes e <code>SmsSender</code> pode ter 16 bytes, o compilador não conhece o tamanho de um <code>dyn Notificador</code> puro em tempo de compilação. Por isso, sempre manipulamos um Trait Object atrás de um ponteiro — como <code>&amp;dyn Notificador</code> ou <code>Box&lt;dyn Notificador&gt;</code> (ponteiro dono no Heap)!</p>

<div class="mem-diagram"><pre>
 Um `&amp;dyn Notificador` ou `Box&lt;dyn Notificador&gt;` é um FAT POINTER (16 bytes!):
 ┌─────────────────┬─────────────────┐
 │ data_ptr (8 B)  │ vtable_ptr (8 B)│
 └────────┬────────┴────────┬────────┘
          │                 │
          ▼                 ▼ Tabela Virtual Estática (vtable) do tipo real:
   Instância concreta       ┌─────────────────────────┐
   no Heap/Stack            │ tamanho e alinhamento   │
   (ex: EmailSender)        │ fn drop(...)            │
                            │ fn enviar(...)  ────────┼──&gt; Código de EmailSender::enviar
                            └─────────────────────────┘
</pre></div>

<pre><code>trait Notificador {
    fn enviar(&amp;self, msg: &amp;str) -&gt; String;
}

struct Email { endereco: String }
struct Sms { telefone: String }

impl Notificador for Email {
    fn enviar(&amp;self, msg: &amp;str) -&gt; String {
        format!("[EMAIL p/ {}] {}", self.endereco, msg)
    }
}

impl Notificador for Sms {
    fn enviar(&amp;self, msg: &amp;str) -&gt; String {
        format!("[SMS p/ {}] {}", self.telefone, msg)
    }
}

fn main() {
    // Um único `Vec` guardando tipos concretos DIFERENTES lado a lado!
    let canais: Vec&lt;Box&lt;dyn Notificador&gt;&gt; = vec![
        Box::new(Email { endereco: String::from("dev@rust.org") }),
        Box::new(Sms { telefone: String::from("+55-11-99999") }),
    ];

    for canal in &amp;canais {
        // Despacho dinâmico via vtable em tempo de execução!
        println!("{}", canal.enviar("Deploy concluído!"));
    }
}</code></pre>

<div class="callout info">
<strong>Compatibilidade com <code>dyn</code> (Object Safety / Dyn Compatibility):</strong> Nem todo trait pode virar <code>dyn Trait</code>! Para o compilador conseguir montar a <em>vtable</em>, os métodos do trait não podem retornar <code>Self</code> por valor (como <code>Clone::clone(&amp;self) -&gt; Self</code>, pois o tamanho de <code>Self</code> é desconhecido!) nem ter parâmetros genéricos próprios <code>fn metodo&lt;T&gt;(&amp;self, x: T)</code>.
</div>

<h3>3. Os 5 Traits Mais Importantes da Biblioteca Padrão</h3>
<table>
    <thead>
        <tr>
            <th>Trait da <code>std</code></th>
            <th>O Que Faz e Como Deixa Seu Código Idiomático</th>
        </tr>
    </thead>
    <tbody>
        <tr>
            <td><strong><code>Default</code></strong></td>
            <td>Define um valor padrão canônico via <code>Tipo::default()</code> (derivável com <code>#[derive(Default)]</code> — zera números, cria <code>String</code>/<code>Vec</code> vazios e <code>false</code> para <code>bool</code>!).</td>
        </tr>
        <tr>
            <td><strong><code>From&lt;T&gt;</code> / <code>Into&lt;U&gt;</code></strong></td>
            <td>Conversão de tipos sem falha. Implemente sempre <code>From</code>; você ganha <code>.into()</code> grátis! Ex: <code>fn saudar(nome: impl Into&lt;String&gt;)</code> aceita tanto <code>&amp;str</code> quanto <code>String</code>!</td>
        </tr>
        <tr>
            <td><strong><code>Display</code></strong></td>
            <td>Formatação voltada ao usuário final em <code>println!("{}", x)</code> e <code>.to_string()</code>.</td>
        </tr>
        <tr>
            <td><strong><code>Deref</code></strong></td>
            <td>Permite que smart pointers (<code>Box&lt;T&gt;</code>, <code>String</code>, <code>Vec&lt;T&gt;</code>) ajam transparentemente como referências ao dado interno (<em>Deref Coercion</em>: <code>&amp;String</code> vira <code>&amp;str</code> e <code>&amp;Vec&lt;T&gt;</code> vira <code>&amp;[T]</code>!).</td>
        </tr>
        <tr>
            <td><strong><code>AsRef&lt;U&gt;</code></strong></td>
            <td>Conversão barata de referência para referência. Ex: <code>fn abrir(caminho: impl AsRef&lt;Path&gt;)</code> aceita <code>&amp;str</code>, <code>String</code>, <code>Path</code> e <code>PathBuf</code>!</td>
        </tr>
    </tbody>
</table>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "fn processar(x: &impl MeuTrait)",
                meaning: "Polimorfismo estático: gera uma função especializada para cada tipo concreto passado (monomorfização).",
            },
            SyntaxItem {
                token: "-> impl Iterator<Item = u32>",
                meaning: "Retorna um tipo concreto opaco que implementa `Iterator`, sem expor sua assinatura interna complexa.",
            },
            SyntaxItem {
                token: "&dyn MeuTrait",
                meaning: "Referência a um Trait Object (Fat Pointer de 16 bytes: endereço do dado + endereço da vtable).",
            },
            SyntaxItem {
                token: "Vec<Box<dyn MeuTrait>>",
                meaning: "Vetor heterogêneo: armazena ponteiros no Heap para instâncias de tipos diferentes que compartilham `MeuTrait`.",
            },
            SyntaxItem {
                token: "#[derive(Default)]",
                meaning: "Gera automaticamente `Tipo::default()` preenchendo cada campo com o `Default::default()` do seu respectivo tipo.",
            },
        ],
        tips: &[
            "Regra prática de escolha: prefira Generics / `impl Trait` por padrão (mais rápido, permite inlining pelo LLVM). Use `Box<dyn Trait>` / `&dyn Trait` quando precisar guardar tipos diferentes na mesma coleção (`Vec`), retornar tipos distintos em `if/else` decididos em runtime, ou reduzir tamanho binário de funções gigantes.",
            "Sempre implemente `From<A> for B` em vez de `Into<B> for A`: o Rust gera `Into` automaticamente a partir de `From`, mas o inverso não acontece!",
            "Combinação matadora em structs de configuração com 10 campos: derive `#[derive(Default)]` e deixe o usuário preencher só o que quiser mudar com `let cfg = Config { porta: 9000, ..Default::default() };`!",
            "Nunca implemente `Deref` apenas para simular herança de classes entre structs de negócio! `Deref` é reservado exclusivamente para tipos que funcionam como ponteiros inteligentes ou wrappers transparentes.",
        ],
        qa: &[
            QaItem {
                question: "Por que a palavra-chave `dyn` é obrigatória em `Box<dyn Trait>` no Rust moderno?",
                answer: "Nas primeiras versões do Rust (Edição 2015), escrevia-se apenas `Box<Trait>`, o que confundia muita gente porque parecia um tipo concreto comum sem custo. A partir da Edição 2018/2021, `dyn` tornou-se obrigatório para deixar visualmente explícito onde ocorre despacho dinâmico via vtable!",
            },
            QaItem {
                question: "Qual o custo real de uma chamada em `&dyn Trait` comparada a `impl Trait`?",
                answer: "A chamada via vtable em si adiciona apenas uma leitura de ponteiro (poucos ciclos de CPU). O impacto maior só aparece em loops apertadíssimos de milhões de iterações por segundo, porque a chamada indireta impede o compilador de fazer 'inlining' do método dentro do loop.",
            },
            QaItem {
                question: "Por que `Vec<Box<dyn Clone>>` dá erro de compilação dizendo que `Clone` não é 'dyn compatible' (object-safe)?",
                answer: "Porque a assinatura de `Clone` é `fn clone(&self) -> Self`. Quando você tem apenas um ponteiro `dyn Clone`, o código chamador não sabe quantos bytes reservar na Stack para receber o `Self` retornado (4 bytes? 200 bytes?)!",
            },
        ],
        quiz: Quiz {
            question: "Qual estrutura você deve usar em Rust para armazenar, dentro do MESMO `Vec`, plugins de tipos concretos diferentes (ex: `PluginAudio`, `PluginVideo`, `PluginRede`) carregados dinamicamente que implementam `trait Plugin`?",
            options: &[
                "Vec<impl Plugin>",
                "Vec<Plugin>",
                "Vec<Box<dyn Plugin>>",
                "Não é possível armazenar structs diferentes que implementam um trait aberto dentro de um `Vec` em Rust.",
            ],
            correct_index: 2,
            explanation: "Um `Vec<T>` exige que todos os elementos tenham o mesmo tamanho conhecido em compilação. `Box<dyn Plugin>` tem tamanho fixo de 16 bytes (fat pointer: ponteiro para a struct no Heap + ponteiro para a vtable do seu tipo), permitindo coleções heterogêneas abertas!",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Pipeline Heterogêneo de Processadores de Texto + <code>Default</code> e <code>From</code></h4>
<p>Vamos combinar polimorfismo dinâmico (<code>Vec&lt;Box&lt;dyn EtapaTexto&gt;&gt;</code>) com os traits idiomáticos <code>Default</code> e <code>From</code> da biblioteca padrão:</p>
<ol>
    <li>Temos o trait <code>EtapaTexto</code> com <code>fn transformar(&amp;self, entrada: &amp;str) -&gt; String;</code>.</li>
    <li>Crie e implemente duas structs concretas distintas para <code>EtapaTexto</code>:
        <ul>
            <li><code>ApararEspacos</code> (unit struct): retorna <code>entrada.trim().to_string()</code>.</li>
            <li><code>Prefixar { pub prefixo: String }</code>: implemente <strong><code>From&lt;&amp;str&gt; for Prefixar</code></strong> (para criá-la facilmente com <code>Prefixar::from("[LOG] ")</code>!) e implemente <code>EtapaTexto</code> retornando <code>format!("{}{}", self.prefixo, entrada)</code>.</li>
        </ul>
    </li>
    <li>Crie a struct <code>Pipeline</code> com <code>#[derive(Default)]</code> contendo <code>etapas: Vec&lt;Box&lt;dyn EtapaTexto&gt;&gt;</code> e implemente:
        <ul>
            <li><code>pub fn adicionar(&amp;mut self, etapa: Box&lt;dyn EtapaTexto&gt;)</code></li>
            <li><code>pub fn executar(&amp;self, texto_inicial: &amp;str) -&gt; String</code>: passa o texto sequencialmente por todas as etapas da lista e devolve o resultado final!</li>
        </ul>
    </li>
    <li>No <code>main</code>, instancie <code>Pipeline::default()</code>, adicione <code>Box::new(ApararEspacos)</code> e <code>Box::new(Prefixar::from("[OK] "))</code>, execute sobre <code>"   sistema pronto   "</code> e imprima <code>Resultado: [OK] sistema pronto</code>!</li>
</ol>
"###,
        starter_code: r###"pub trait EtapaTexto {
    fn transformar(&self, entrada: &str) -> String;
}

pub struct ApararEspacos;

pub struct Prefixar {
    pub prefixo: String,
}

// 1. Implemente `EtapaTexto` para `ApararEspacos`

// 2. Implemente `From<&str>` e `EtapaTexto` para `Prefixar`

// 3. Derive `Default` em `Pipeline` e implemente `adicionar` e `executar`
pub struct Pipeline {
    etapas: Vec<Box<dyn EtapaTexto>>,
}

impl Pipeline {
    pub fn adicionar(&mut self, etapa: Box<dyn EtapaTexto>) {
        todo!()
    }

    pub fn executar(&self, texto_inicial: &str) -> String {
        todo!()
    }
}

fn main() {
    let mut pipe = Pipeline::default();
    pipe.adicionar(Box::new(ApararEspacos));
    pipe.adicionar(Box::new(Prefixar::from("[OK] ")));

    let saida = pipe.executar("   sistema pronto   ");
    println!("Resultado: {}", saida);
}
"###,
        test_harness: r###"
#[cfg(test)]
mod tests {
    use super::*;

    struct Gritar;
    impl EtapaTexto for Gritar {
        fn transformar(&self, entrada: &str) -> String {
            entrada.to_uppercase()
        }
    }

    #[test]
    fn testa_pipeline_heterogeneo_e_traits_std() {
        let mut pipe = Pipeline::default();
        assert_eq!(pipe.executar("oi"), "oi");

        pipe.adicionar(Box::new(ApararEspacos));
        pipe.adicionar(Box::new(Gritar));
        pipe.adicionar(Box::new(Prefixar::from(">> ")));

        assert_eq!(pipe.executar("  rust dyn  "), ">> RUST DYN");
    }
}
"###,
        expected_stdout: &["Resultado: [OK] sistema pronto"],
        required_patterns: &[
            "Box<dyn EtapaTexto>",
            "#[derive(Default)]",
            "From<&str> for Prefixar",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Coloque `#[derive(Default)]` exatamente acima de `pub struct Pipeline`: como `Vec<T>` implementa `Default` (criando um vetor vazio), `Pipeline::default()` funcionará na hora!",
            "Em `impl From<&str> for Prefixar`, implemente `fn from(s: &str) -> Self { Self { prefixo: s.to_string() } }`.",
            "Em `executar`, comece com `let mut atual = texto_inicial.to_string();`, faça `for etapa in &self.etapas { atual = etapa.transformar(&atual); }` e retorne `atual`.",
        ],
        solution_code: r###"pub trait EtapaTexto {
    fn transformar(&self, entrada: &str) -> String;
}

pub struct ApararEspacos;

impl EtapaTexto for ApararEspacos {
    fn transformar(&self, entrada: &str) -> String {
        entrada.trim().to_string()
    }
}

pub struct Prefixar {
    pub prefixo: String,
}

impl From<&str> for Prefixar {
    fn from(s: &str) -> Self {
        Self {
            prefixo: s.to_string(),
        }
    }
}

impl EtapaTexto for Prefixar {
    fn transformar(&self, entrada: &str) -> String {
        format!("{}{}", self.prefixo, entrada)
    }
}

#[derive(Default)]
pub struct Pipeline {
    etapas: Vec<Box<dyn EtapaTexto>>,
}

impl Pipeline {
    pub fn adicionar(&mut self, etapa: Box<dyn EtapaTexto>) {
        self.etapas.push(etapa);
    }

    pub fn executar(&self, texto_inicial: &str) -> String {
        let mut atual = texto_inicial.to_string();
        for etapa in &self.etapas {
            atual = etapa.transformar(&atual);
        }
        atual
    }
}

fn main() {
    let mut pipe = Pipeline::default();
    pipe.adicionar(Box::new(ApararEspacos));
    pipe.adicionar(Box::new(Prefixar::from("[OK] ")));

    let saida = pipe.executar("   sistema pronto   ");
    println!("Resultado: {}", saida);
}
"###,
        solution_explanation: "`Pipeline` guarda `Vec<Box<dyn EtapaTexto>>`, permitindo encadear em tempo de execução qualquer quantidade de structs distintas (`ApararEspacos` de 0 bytes, `Prefixar` de 24 bytes, ou até novos filtros criados depois nos testes!) dentro do mesmo vetor. Além disso, `#[derive(Default)]` gerou o construtor padrão sem boilerplate, e `From<&str>` tornou a criação de `Prefixar` limpa e idiomática.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 24 — LIFETIMES ('a E 'static) DESMISTIFICADOS
    // =========================================================================
    Lesson {
        id: "24-lifetimes",
        number: 24,
        track_number: 6,
        track_title: "Trilha 6: Abstração de Custo Zero — Generics, Traits e Lifetimes",
        title: "Lifetimes ('a e 'static) Desmistificados de Vez",
        subtitle: "Entendendo o contrato temporal das referências, Elision Rules e Structs Zero-Copy",
        level: "Avançado",
        estimated_minutes: 45,
        theory_html: r###"
<h3>A Verdade Libertadora sobre Lifetimes (<code>'a</code>)</h3>
<p>Respire fundo e grave esta frase em letras de ouro: <strong>Anotações de lifetime (como <code>'a</code>) NUNCA mudam quanto tempo um valor vive na memória!</strong> Elas não aumentam nem encurtam a vida de variável nenhuma e desaparecem completamente após a compilação (zero custo em runtime!).</p>
<p>Então para que servem? Um lifetime <code>'a</code> é apenas um <strong>parâmetro genérico de tempo de vida</strong> que descreve para o <em>Borrow Checker</em> como o tempo de vida das referências de <strong>saída</strong> se relaciona com o tempo de vida das referências de <strong>entrada</strong>, impedindo 100% dos ponteiros pendurados (<em>dangling references</em>)!</p>

<h3>1. O Problema que os Lifetimes Resolvem em Funções</h3>
<p>Imagine uma função que recebe duas fatias de texto <code>&amp;str</code> e devolve a mais longa das duas — sem clonar nada (<em>zero-copy</em>!):</p>

<pre><code>// Se escrevêssemos `fn mais_longa(x: &amp;str, y: &amp;str) -&gt; &amp;str`, o compilador perguntaria:
// "A referência retornada vem de `x` ou de `y`? Até quando posso confiar que ela é válida?"

// Com `&lt;'a&gt;`, firmamos um contrato matemático claro:
// "Para algum escopo 'a onde AMBOS `x` e `y` estejam vivos, o retorno também estará vivo em 'a!"
fn mais_longa&lt;'a&gt;(x: &amp;'a str, y: &amp;'a str) -&gt; &amp;'a str {
    if x.len() &gt;= y.len() { x } else { y }
}

fn main() {
    let s1 = String::from("Linguagem Rust");
    let resultado;
    {
        let s2 = String::from("C++");
        resultado = mais_longa(&amp;s1, &amp;s2);
        // DENTRO deste bloco, tanto `s1` quanto `s2` estão vivas -&gt; `resultado` é 100% válido!
        println!("Maior aqui dentro: {}", resultado);
    }
    // Se tentássemos usar `resultado` AQUI FORA (após `s2` morrer), o compilador barraria!
    // Porque `'a` é a INTERSEÇÃO (o menor escopo comum) entre a vida de `s1` e a vida de `s2`!
}</code></pre>

<div class="mem-diagram"><pre>
 Linha do Tempo na Stack:
 s1:        ├───────────────────────────────────────────┤ (vive o main inteiro)
 s2:                ├──────────────────────┤              (morre ao fechar `}`)
 'a (comum):        ├──────────────────────┤              (&lt;- validade máxima de `resultado`!)
</pre></div>

<div class="callout tip">
<strong>E se o retorno só puder vir do PRIMEIRO parâmetro?</strong> Então não amarre o segundo parâmetro a <code>'a</code>! Em <code>fn cortar_prefixo&lt;'a&gt;(texto: &amp;'a str, prefixo: &amp;str) -&gt; &amp;'a str</code>, o retorno continua vivo enquanto <code>texto</code> viver, mesmo que <code>prefixo</code> seja destruído logo após a chamada!
</div>

<h3>2. Por que Você Quase Não Escreve <code>'a</code> no Dia a Dia? As 3 Regras de Elisão!</h3>
<p>Toda referência em Rust possui um lifetime, mas em ~90% das funções o compilador preenche os <code>'a</code> invisivelmente usando 3 regras determinísticas chamadas <strong>Lifetime Elision Rules</strong>:</p>
<ol>
    <li><strong>Regra 1 (Entradas):</strong> Cada parâmetro que é referência ganha seu próprio lifetime distinto (<code>fn f(x: &amp;str, y: &amp;str)</code> vira <code>fn f&lt;'a, 'b&gt;(x: &amp;'a str, y: &amp;'b str)</code>).</li>
    <li><strong>Regra 2 (1 Única Entrada):</strong> Se há exatamente <strong>1</strong> lifetime de entrada, ele é atribuído a todas as referências de saída! (Por isso <code>fn primeira_palavra(s: &amp;str) -&gt; &amp;str</code> compila sem escrever <code>'a</code>!).</li>
    <li><strong>Regra 3 (Métodos com <code>&amp;self</code>):</strong> Se um dos parâmetros é <code>&amp;self</code> ou <code>&amp;mut self</code>, o lifetime de <code>self</code> é atribuído por padrão às referências de saída!</li>
</ol>
<p>Você só precisa anotar <code>'a</code> manualmente quando as 3 regras não eliminam a ambiguidade (como em <code>mais_longa(x, y)</code>, onde há 2 entradas e nenhum <code>&amp;self</code>) ou quando o retorno de um método vem de outro argumento e não de <code>&amp;self</code>!</p>

<h3>3. Structs Zero-Copy que Guardam Referências</h3>
<p>Até agora nossas structs eram donas dos seus dados (usavam <code>String</code>). Mas em parsers de altíssima performance (JSON, HTTP, compiladores), queremos criar structs leves que apenas <strong>apontam para fatias</strong> de um texto já carregado na memória, sem copiar nem alocar um único byte no Heap!</p>
<p>Para guardar uma referência dentro de uma <code>struct</code>, declaramos <code>&lt;'a&gt;</code> na struct:</p>

<pre><code>#[derive(Debug, PartialEq)]
struct CabecalhoHttp&lt;'a&gt; {
    nome: &amp;'a str,
    valor: &amp;'a str,
}

impl&lt;'a&gt; CabecalhoHttp&lt;'a&gt; {
    // Zero alocações no Heap! Apenas fatias apontando para o buffer `linha`!
    pub fn parse(linha: &amp;'a str) -&gt; Option&lt;Self&gt; {
        let (n, v) = linha.split_once(':')?;
        Some(Self {
            nome: n.trim(),
            valor: v.trim(),
        })
    }
}</code></pre>

<p>O significado de <code>struct CabecalhoHttp&lt;'a&gt;</code> é cristalino: <strong>"Nenhuma instância de <code>CabecalhoHttp</code> pode sobreviver por mais tempo que a string original <code>'a</code> da qual suas fatias foram recortadas!"</strong></p>

<h3>4. O Lifetime Especial <code>'static</code></h3>
<p><code>'static</code> significa que os dados apontados pela referência podem viver <strong>por toda a duração restante do programa</strong>. O exemplo mais comum são todos os literais de texto entre aspas no código:</p>
<pre><code>let saudacao: &amp;'static str = "Eu moro direto dentro do binário compilado!";</code></pre>

<div class="callout warn">
<strong>Mito Comum sobre <code>T: 'static</code> em Trait Bounds:</strong> Quando um erro de thread ou biblioteca pede <code>T: 'static</code>, isso <strong>NÃO</strong> significa que você só pode passar constantes globais! Significa apenas que o tipo <code>T</code> <em>não contém referências temporárias emprestadas</em> — portanto, tipos donos dos próprios dados como <code>String</code>, <code>Vec&lt;u8&gt;</code> e <code>i32</code> <strong>satisfazem <code>T: 'static</code> perfeitamente!</strong>
</div>

<table>
    <thead>
        <tr>
            <th>Construção</th>
            <th>O Que Garante ao Compilador</th>
        </tr>
    </thead>
    <tbody>
        <tr>
            <td><code>fn f&lt;'a&gt;(x: &amp;'a str, y: &amp;'a str) -&gt; &amp;'a str</code></td>
            <td>O retorno vive pelo menos na interseção em que tanto <code>x</code> quanto <code>y</code> estão vivos.</td>
        </tr>
        <tr>
            <td><code>struct Visao&lt;'a&gt; { fatia: &amp;'a str }</code></td>
            <td>A struct <code>Visao</code> jamais poderá ser usada depois que o dono de <code>fatia</code> sair de escopo.</td>
        </tr>
        <tr>
            <td><code>impl&lt;'a&gt; Visao&lt;'a&gt; { ... }</code></td>
            <td>Declara o lifetime <code>'a</code> da struct no bloco de implementação (igual a <code>impl&lt;T&gt;</code>).</td>
        </tr>
        <tr>
            <td><code>&amp;'static str</code></td>
            <td>Referência válida até o fim do processo (ex: literais de string embutidos no executável).</td>
        </tr>
    </tbody>
</table>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "<'a>",
                meaning: "Declara um parâmetro de lifetime genérico chamado `'a` (sempre começa com apóstrofo `'` e letra minúscula).",
            },
            SyntaxItem {
                token: "&'a str",
                meaning: "Fatia de string imutável cuja validade está atrelada ao escopo `'a`.",
            },
            SyntaxItem {
                token: "&'a mut T",
                meaning: "Referência mutável com lifetime explícito `'a` (o `'a` vem sempre entre `&` e `mut`!).",
            },
            SyntaxItem {
                token: "struct Recorte<'a>",
                meaning: "Struct que empresta dados externos e, por contrato estático, não pode viver além de `'a`.",
            },
            SyntaxItem {
                token: "&'static str",
                meaning: "Referência válida durante toda a execução do programa (como literais `\"texto\"` gravados no binário).",
            },
        ],
        tips: &[
            "Nunca tente 'consertar' um erro de lifetime retornando uma referência para uma variável local criada DENTRO da própria função (`fn ruim<'a>() -> &'a str { let s = String::from(\"oi\"); &s }`)! Nenhum `'a` no universo salva isso, porque `s` é destruída no fim da função! Nesse caso, retorne a `String` por valor (movendo a posse para fora)!",
            "Quando estiver implementando `fmt::Display`, você pode escrever `fmt::Formatter<'_>`: o lifetime anônimo `'_` diz explicitamente 'aqui existe um lifetime elidido que o compilador já sabe inferir'!",
            "Structs zero-copy com `<'a>` são o segredo pelo qual bibliotecas Rust como `serde_json` e `nom` conseguem processar gigabytes por segundo: elas recortam `&'a str` diretamente do buffer de entrada sem chamar o alocador do Heap!",
            "Você pode combinar lifetimes, tipos genéricos e trait bounds na mesma declaração! Ordem obrigatória dentro de `<...>`: lifetimes primeiro, tipos genéricos depois — ex: `fn anunciar<'a, T: Display>(x: &'a str, y: &'a str, aviso: T) -> &'a str`.",
        ],
        qa: &[
            QaItem {
                question: "Anotar `'a` deixa meu programa mais lento ou ocupa bytes na memória?",
                answer: "Zero bytes e zero nanossegundos! Lifetimes existem exclusivamente durante a análise estática do Borrow Checker. Uma vez que o compilador prova que nenhuma referência pode ficar pendurada, todos os lifetimes são apagados (erased) antes de gerar o código de máquina!",
            },
            QaItem {
                question: "Quando devo criar uma struct com `String` (owned) vs uma struct com `&'a str` (borrowed)?",
                answer: "Para 90% das entidades de domínio do dia a dia (modelos que trafegam entre camadas, são salvos, mutados ou enviados para threads), prefira `String` pela simplicidade e independência de escopo. Use `&'a str` em visões temporárias, iteradores customizados e parsers de alta performance onde evitar alocações faz diferença real!",
            },
            QaItem {
                question: "Posso ter DOIS lifetimes diferentes `'a` e `'b` na mesma função ou struct?",
                answer: "Sim! Se uma função recebe `contexto: &'a str` e `filtro: &'b str` e retorna uma fatia que vem exclusivamente de `contexto` (`-> &'a str`), usar dois lifetimes independentes diz ao compilador que `filtro` pode ser descartado imediatamente sem invalidar o retorno!",
            },
        ],
        quiz: Quiz {
            question: "Por que a função `fn gerar<'a>() -> &'a str { let texto = String::from(\"olá\"); texto.as_str() }` NÃO compila, mesmo anotando `<'a>`?",
            options: &[
                "Porque faltou escrever `'static` no lugar de `'a`.",
                "Porque `texto` pertence ao escopo local de `gerar` e é destruído ao final da função; retornar uma referência para ele criaria um ponteiro pendurado (dangling reference), e lifetimes nunca estendem a vida real de um valor!",
                "Porque `.as_str()` consome a `String` antes do retorno.",
                "Porque funções sem parâmetros não podem retornar `String` nem `&str`.",
            ],
            correct_index: 1,
            explanation: "`texto` vive na Stack/Heap da função `gerar` e sofre `Drop` assim que a função retorna. Lifetimes apenas descrevem relações válidas entre referências existentes — para devolver uma string recém-criada dentro da função, basta retornar `String` por valor (movendo o dono)!",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Parser Zero-Copy de Chave-Valor com Struct <code>&lt;'a&gt;</code> e Lifetimes</h4>
<p>Para coroar a Trilha 6, você vai construir um parser <strong>100% Zero-Copy</strong> (zero <code>String</code> alocada no Heap!) que recorta fatias <code>&amp;'a str</code> diretamente do texto de configuração original:</p>
<ol>
    <li>Defina a struct <code>EntradaConfig&lt;'a&gt;</code> (com <code>#[derive(Debug, Clone, Copy, PartialEq)]</code>) contendo:
        <ul>
            <li><code>pub secao: &amp;'a str</code></li>
            <li><code>pub chave: &amp;'a str</code></li>
            <li><code>pub valor: &amp;'a str</code></li>
        </ul>
    </li>
    <li>Em <code>impl&lt;'a&gt; EntradaConfig&lt;'a&gt;</code>, implemente:
        <ul>
            <li><code>pub fn parse(secao: &amp;'a str, linha: &amp;'a str) -&gt; Option&lt;Self&gt;</code>: ignora linhas vazias ou que começam com <code>'#'</code> após <code>.trim()</code> (retornando <code>None</code>); divide <code>linha</code> em <code>'='</code> com <code>split_once('=')?</code>; aplica <code>.trim()</code> na chave e no valor; se a chave ficar vazia, retorna <code>None</code>; caso contrário retorna <code>Some(Self { secao: secao.trim(), chave, valor })</code>.</li>
            <li><code>pub fn valor_ou_padrao(&amp;self, padrao: &amp;'a str) -&gt; &amp;'a str</code>: retorna <code>padrao</code> se <code>self.valor.is_empty()</code>, ou <code>self.valor</code> caso contrário.</li>
        </ul>
    </li>
    <li>Implemente a função livre <code>buscar_valor&lt;'a, 'b&gt;(entradas: &amp;'b [EntradaConfig&lt;'a&gt;], chave_alvo: &amp;str) -&gt; Option&lt;&amp;'a str&gt;</code>:
        <ul>
            <li>Repare na beleza dos dois lifetimes: mesmo que o vetor temporário <code>entradas</code> (<code>'b</code>) e a string de busca <code>chave_alvo</code> deixem de existir, o <code>&amp;'a str</code> retornado aponta direto para o buffer original <code>'a</code>!</li>
        </ul>
    </li>
    <li>No <code>main</code>, execute o parser zero-copy sobre o texto fornecido e imprima os resultados!</li>
</ol>
"###,
        starter_code: r###"#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntradaConfig<'a> {
    pub secao: &'a str,
    pub chave: &'a str,
    pub valor: &'a str,
}

impl<'a> EntradaConfig<'a> {
    pub fn parse(secao: &'a str, linha: &'a str) -> Option<Self> {
        // Ignore comentários '#' e separe em '=' sem alocar nenhuma String!
        todo!()
    }

    pub fn valor_ou_padrao(&self, padrao: &'a str) -> &'a str {
        todo!()
    }
}

pub fn buscar_valor<'a, 'b>(
    entradas: &'b [EntradaConfig<'a>],
    chave_alvo: &str,
) -> Option<&'a str> {
    todo!()
}

fn main() {
    let arquivo_bruto = String::from(
        "# Configuração do servidor\nhost = 127.0.0.1\nporta = 8080\ntoken =   ",
    );

    let mut entradas = Vec::new();
    for linha in arquivo_bruto.lines() {
        if let Some(item) = EntradaConfig::parse("rede", linha) {
            entradas.push(item);
        }
    }

    println!("Host: {:?}", buscar_valor(&entradas, "host"));
    println!(
        "Token c/ fallback: {}",
        entradas[2].valor_ou_padrao("anonimo")
    );
}
"###,
        test_harness: r###"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_parse_zero_copy_e_comentarios() {
        assert_eq!(EntradaConfig::parse("db", "   # comentario"), None);
        assert_eq!(EntradaConfig::parse("db", "sem_sinal_igual"), None);
        assert_eq!(EntradaConfig::parse("db", "   = valor_sem_chave"), None);

        let e = EntradaConfig::parse(" db ", " timeout = 30 ").unwrap();
        assert_eq!(
            e,
            EntradaConfig {
                secao: "db",
                chave: "timeout",
                valor: "30"
            }
        );
        assert_eq!(e.valor_ou_padrao("10"), "30");

        let vazia = EntradaConfig::parse("db", "senha =   ").unwrap();
        assert_eq!(vazia.valor_ou_padrao("padrao123"), "padrao123");
    }

    #[test]
    fn testa_lifetimes_independentes_em_buscar_valor() {
        let buffer_longo = String::from("modo = turbo\nthreads = 8");
        let resultado_sobrevivente: Option<&str>;
        {
            // `lista_curta` e `alvo_curto` morrem ao final deste bloco interno!
            let lista_curta: Vec<EntradaConfig<'_>> = buffer_longo
                .lines()
                .filter_map(|l| EntradaConfig::parse("app", l))
                .collect();
            let alvo_curto = String::from("modo");
            resultado_sobrevivente = buscar_valor(&lista_curta, &alvo_curto);
        }
        // Continua 100% válido aqui fora porque seu lifetime é `'a` (de `buffer_longo`)!
        assert_eq!(resultado_sobrevivente, Some("turbo"));
    }
}
"###,
        expected_stdout: &[
            "Host: Some(\"127.0.0.1\")",
            "Token c/ fallback: anonimo",
        ],
        required_patterns: &[
            "struct EntradaConfig<'a>",
            "impl<'a> EntradaConfig<'a>",
            "&'a str",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()", "to_string()"],
        hints: &[
            "Em `parse`: faça `let limpa = linha.trim(); if limpa.is_empty() || limpa.starts_with('#') { return None; }`, depois `let (k, v) = limpa.split_once('=')?;`.",
            "Ainda em `parse`, aplique `.trim()` em `k` e `v`: se `k.trim().is_empty()` retorne `None`, senão `Some(Self { secao: secao.trim(), chave: k.trim(), valor: v.trim() })`.",
            "Em `buscar_valor`, percorra `for item in entradas { if item.chave == chave_alvo { return Some(item.valor); } } None` — como `item.valor` já é `&'a str`, ele sobrevive ao escopo `'b` da fatia `entradas`!",
        ],
        solution_code: r###"#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntradaConfig<'a> {
    pub secao: &'a str,
    pub chave: &'a str,
    pub valor: &'a str,
}

impl<'a> EntradaConfig<'a> {
    pub fn parse(secao: &'a str, linha: &'a str) -> Option<Self> {
        let limpa = linha.trim();
        if limpa.is_empty() || limpa.starts_with('#') {
            return None;
        }
        let (k, v) = limpa.split_once('=')?;
        let chave = k.trim();
        if chave.is_empty() {
            return None;
        }
        Some(Self {
            secao: secao.trim(),
            chave,
            valor: v.trim(),
        })
    }

    pub fn valor_ou_padrao(&self, padrao: &'a str) -> &'a str {
        if self.valor.is_empty() {
            padrao
        } else {
            self.valor
        }
    }
}

pub fn buscar_valor<'a, 'b>(
    entradas: &'b [EntradaConfig<'a>],
    chave_alvo: &str,
) -> Option<&'a str> {
    for entrada in entradas {
        if entrada.chave == chave_alvo {
            return Some(entrada.valor);
        }
    }
    None
}

fn main() {
    let arquivo_bruto = String::from(
        "# Configuração do servidor\nhost = 127.0.0.1\nporta = 8080\ntoken =   ",
    );

    let mut entradas = Vec::new();
    for linha in arquivo_bruto.lines() {
        if let Some(item) = EntradaConfig::parse("rede", linha) {
            entradas.push(item);
        }
    }

    println!("Host: {:?}", buscar_valor(&entradas, "host"));
    println!(
        "Token c/ fallback: {}",
        entradas[2].valor_ou_padrao("anonimo")
    );
}
"###,
        solution_explanation: "Zero alocações de `String`! `EntradaConfig<'a>` é até mesmo `Copy` (apenas três fatias `&'a str` na Stack!). E olhe para o segundo teste unitário: separar `'a` (o buffer original do texto) de `'b` (a lista temporária de structs) e do lifetime anônimo de `chave_alvo` permitiu que o `&'a str` encontrado continuasse 100% válido mesmo depois que o `Vec` de busca e a chave pesquisada foram destruídos!",
        related_project_id: None,
    },
];
