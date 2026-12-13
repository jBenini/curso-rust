use crate::models::{Lesson, QaItem, Quiz, SyntaxItem};

pub const LESSONS: &[Lesson] = &[
    // =========================================================================
    // AULA 13 — STRUCTS E MODELAGEM DE DADOS
    // =========================================================================
    Lesson {
        id: "13-structs-modelagem",
        number: 13,
        track_number: 4,
        track_title: "Trilha 4: Modelando o Mundo Real — Structs, Enums e Pattern Matching",
        title: "Structs: Criando Seus Próprios Tipos de Dados",
        subtitle: "Campos nomeados, Field Init Shorthand, Sintaxe de Atualização, Tuple Structs, Unit Structs e Traits Deriváveis",
        level: "Intermediário",
        estimated_minutes: 30,
        theory_html: r###"
<h3>Por que criar seus próprios tipos?</h3>
<p>Até agora trabalhamos com tipos primitivos (<code>i32</code>, <code>f64</code>, <code>bool</code>) e tuplas. Tuplas agrupam valores, mas acessar <code>pedido.0</code>, <code>pedido.1</code> e <code>pedido.2</code> rapidamente vira um pesadelo de manutenção: o que era <code>.1</code> mesmo? Preço ou quantidade?</p>
<p>Em Rust, a palavra-chave <code>struct</code> (estrutura) permite criar <strong>tipos compostos semânticos</strong> que modelam conceitos do domínio com segurança em tempo de compilação e <strong>zero custo de abstração</strong> na memória.</p>

<div class="mem-diagram"><pre>
 Memória de `Usuario` na Stack (sem ponteiros ocultos, campos contíguos!):
 +------------------------+------------------------+---------+-------+
 | nome: String (24 B)    | email: String (24 B)   | logado  | ativo |
 | [ptr | len | cap]      | [ptr | len | cap]      | (1 B)   | (1 B) |
 +------------------------+------------------------+---------+-------+
   │                        │
   ▼ Heap                   ▼ Heap
  "Ana"                    "ana@rust.dev"
</pre></div>

<h3>1. Structs Clássicas (Com Campos Nomeados)</h3>
<p>Cada campo possui um nome em <code>snake_case</code> e um tipo explícito, enquanto o nome da struct segue <code>PascalCase</code>. Ao instanciar uma struct, você <strong>obrigatoriamente</strong> inicializa todos os seus campos — em Rust não existe "campo esquecido com lixo de memória ou <code>null</code>".</p>

<pre><code>#[derive(Debug, Clone, PartialEq)]
struct ContaBancaria {
    titular: String,
    numero: u32,
    saldo_centavos: i64,
    ativa: bool,
}

fn main() {
    let mut conta = ContaBancaria {
        titular: String::from("Marina Silva"),
        numero: 4092,
        saldo_centavos: 150_00,
        ativa: true,
    };

    // Em Rust, a mutabilidade pertence à variável inteira (`let mut conta`),
    // e não a campos individuais!
    conta.saldo_centavos += 50_00;
    println!("Conta debug: {:?}", conta);
}</code></pre>

<div class="callout info">
<strong>Mutabilidade Tudo-ou-Nada:</strong> Rust não permite marcar apenas um campo da struct como <code>mut</code> na definição. Se a variável que guarda a instância for declarada com <code>let mut</code>, todos os campos podem ser alterados; se for <code>let</code>, toda a instância é imutável!
</div>

<h3>2. Field Init Shorthand e Sintaxe de Atualização (<code>..</code>)</h3>
<p>Rust oferece dois recursos ergonômicos que evitam repetição de código (<em>boilerplate</em>):</p>
<ul>
    <li><strong>Field Init Shorthand:</strong> Quando o nome de uma variável ou parâmetro é idêntico ao nome do campo da struct, basta escrever <code>titular,</code> em vez de <code>titular: titular,</code>.</li>
    <li><strong>Struct Update Syntax (<code>..base</code>):</strong> Cria uma nova instância mudando alguns campos e copiando/movendo o restante de outra instância.</li>
</ul>

<pre><code>fn criar_conta(titular: String, numero: u32) -&gt; ContaBancaria {
    ContaBancaria {
        titular, // Shorthand para `titular: titular`
        numero,  // Shorthand para `numero: numero`
        saldo_centavos: 0,
        ativa: true,
    }
}

fn exemplo_atualizacao() {
    let c1 = criar_conta(String::from("Carlos"), 1001);

    // ATENÇÃO AO OWNERSHIP na sintaxe `..c1`!
    // Como passamos um novo `titular`, apenas `numero`, `saldo_centavos` e `ativa`
    // (todos tipos `Copy`) foram copiados de `c1`. Logo, `c1` CONTINUA VÁLIDA!
    let c2 = ContaBancaria {
        titular: String::from("Carlos Poupança"),
        ..c1
    };

    // Porém, se fizéssemos `let c3 = ContaBancaria { numero: 2002, ..c1 };`,
    // o campo `titular` (`String`, não-Copy) seria MOVIDO de `c1` para `c3`,
    // invalidando `c1.titular`!
    println!("Original: {} | Nova: {}", c1.titular, c2.titular);
}</code></pre>

<div class="callout warn">
<strong>Armadilha de Ownership no <code>..outra</code>:</strong> A sintaxe de atualização <code>..base</code> usa atribuição comum (<code>=</code>) por baixo dos panos para cada campo restante. Se algum campo aproveitado de <code>base</code> não implementar <code>Copy</code> (como <code>String</code> ou <code>Vec&lt;T&gt;</code>), ele será <strong>movido</strong> para a nova struct! Além disso, <code>..base</code> deve ser sempre o <strong>último item</strong> dentro das chaves, sem vírgula depois.
</div>

<h3>3. Tuple Structs e o Padrão Newtype</h3>
<p>Às vezes queremos dar um nome forte a um conjunto de valores sem precisar nomear cada campo, ou criar dois tipos incompatíveis que por baixo usam o mesmo primitivo. Para isso existem as <strong>Tuple Structs</strong>:</p>

<pre><code>#[derive(Debug, Clone, Copy, PartialEq)]
struct CorRgb(u8, u8, u8);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Metros(f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Quilometros(f64);

fn calcular_frete(distancia: Quilometros) -&gt; f64 {
    distancia.0 * 2.5
}

fn main() {
    let vermelho = CorRgb(255, 0, 64);
    println!("Canal R = {}", vermelho.0);

    let d_metros = Metros(500.0);
    // calcular_frete(d_metros); // ERRO DE COMPILAÇÃO! Metros != Quilometros!
    let d_km = Quilometros(d_metros.0 / 1000.0);
    println!("Frete: R$ {:.2}", calcular_frete(d_km));
}</code></pre>

<div class="callout tip">
<strong>Padrão Newtype:</strong> Envolver um único tipo como <code>struct Cpf(String);</code> ou <code>struct Metros(f64);</code> é chamado de <em>Newtype Pattern</em>. Em tempo de execução, <code>Metros(f64)</code> ocupa exatamente os mesmos 8 bytes de um <code>f64</code> puro, mas impede bugs catastróficos de unidades trocadas (como o famoso acidente da sonda Mars Climate Orbiter da NASA!).
</div>

<h3>4. Unit-Like Structs e <code>#[derive(...)]</code></h3>
<p>Uma <strong>Unit Struct</strong> não tem nenhum campo e ocupa <strong>0 bytes</strong> na memória (<em>Zero-Sized Type</em> — ZST). Ela é usada como marcador de estado ou para implementar comportamentos (<em>traits</em>) sem carregar dados:</p>
<pre><code>#[derive(Debug, Clone, Copy, PartialEq)]
struct Autenticado;</code></pre>

<h4>Comparativo das 3 Formas de Struct e Traits Deriváveis</h4>
<table>
    <thead>
        <tr>
            <th>Variante / Atributo</th>
            <th>Sintaxe</th>
            <th>Para que serve na prática?</th>
        </tr>
    </thead>
    <tbody>
        <tr>
            <td><strong>Named-Field Struct</strong></td>
            <td><code>struct User { id: u64 }</code></td>
            <td>Entidades de domínio com múltiplos atributos claros.</td>
        </tr>
        <tr>
            <td><strong>Tuple Struct</strong></td>
            <td><code>struct Rgb(u8, u8, u8);</code></td>
            <td>Coordenadas, cores e padrão <em>Newtype</em> de segurança de tipos.</td>
        </tr>
        <tr>
            <td><strong>Unit Struct</strong></td>
            <td><code>struct Vazio;</code></td>
            <td>Tipos de tamanho zero (0 bytes) para marcadores e <em>Type State</em>.</td>
        </tr>
        <tr>
            <td><code>#[derive(Debug)]</code></td>
            <td>Atributo acima da struct</td>
            <td>Habilita inspeção com <code>{:?}</code> e <code>{:#?}</code> (pretty-print).</td>
        </tr>
        <tr>
            <td><code>#[derive(Clone, PartialEq)]</code></td>
            <td>Atributo acima da struct</td>
            <td>Gera método <code>.clone()</code> profundo e comparação com <code>==</code> / <code>!=</code>.</td>
        </tr>
    </tbody>
</table>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "#[derive(Debug, Clone, PartialEq)]",
                meaning: "Macro de atributo que gera automaticamente código para impressão de debug ({:?}), clonagem (.clone()) e igualdade (==).",
            },
            SyntaxItem {
                token: "struct Produto { ... }",
                meaning: "Declara um novo tipo composto com campos nomeados armazenados de forma contígua na memória.",
            },
            SyntaxItem {
                token: "Produto { nome, preco }",
                meaning: "Field Init Shorthand: evita escrever `nome: nome` quando a variável local tem o mesmo nome do campo.",
            },
            SyntaxItem {
                token: "..produto_base",
                meaning: "Struct Update Syntax: preenche os campos restantes movendo ou copiando-os de `produto_base` (deve vir por último).",
            },
            SyntaxItem {
                token: "struct Cor(u8, u8, u8);",
                meaning: "Tuple Struct: tipo nominal com campos posicionais acessados via `.0`, `.1`, `.2`.",
            },
            SyntaxItem {
                token: "struct Marcador;",
                meaning: "Unit-Like Struct: tipo de tamanho zero (0 bytes em runtime) usado como marcador semântico.",
            },
        ],
        tips: &[
            "Adicione `#[derive(Debug)]` em praticamente todas as structs do seu projeto; isso permite inspecioná-las instantaneamente com `dbg!(&minha_struct)` ou `println!(\"{:#?}\", minha_struct)`.",
            "Só derive `Copy` em structs pequenas cujos campos sejam todos `Copy` (ex.: coordenadas `Ponto { x: f64, y: f64 }` ou `CorRgb(u8, u8, u8)`). Se a struct tiver `String` ou `Vec`, ela não pode ser `Copy`, apenas `Clone`.",
            "O compilador Rust pode reordenar automaticamente os campos da sua struct na memória para minimizar bytes desperdiçados com alinhamento (padding)!",
            "Use o padrão Newtype (`struct ReaisCentavos(i64);`) para valores monetários e IDs (`struct UsuarioId(u64);`) para impedir que um ID de produto seja passado onde se espera um ID de usuário.",
        ],
        qa: &[
            QaItem {
                question: "Por que Rust não tem valores padrão automáticos (como `0` ou `null`) para campos omitidos na criação de uma struct?",
                answer: "Porque inicialização parcial silenciosa é uma das maiores fontes de bugs em produção. Em Rust, toda instância válida precisa ter todos os campos explicitamente inicializados. Nas próximas aulas veremos o trait `Default`, que permite escrever `MinhaStruct { campo: 10, ..Default::default() }` de forma explícita e segura!",
            },
            QaItem {
                question: "Qual a diferença entre uma tupla `(u8, u8, u8)` e uma Tuple Struct `struct Rgb(u8, u8, u8)`?",
                answer: "Uma tupla `(u8, u8, u8)` é estrutural e anônima: uma função que aceita `(u8, u8, u8)` aceitaria sem reclamar uma data `(dia, mes, ano)` com `(12, 10, 24)`. Já `struct Rgb(u8, u8, u8)` cria um tipo nominal distinto: o compilador jamais aceitará `Data(u8, u8, u8)` onde se espera `Rgb(u8, u8, u8)`.",
            },
            QaItem {
                question: "Como funciona `#[derive(PartialEq)]` em uma struct com vários campos?",
                answer: "O compilador gera uma implementação do operador `==` que compara campo por campo na ordem declarada. Duas instâncias só serão iguais (`a == b`) se TODOS os seus campos forem iguais entre si.",
            },
        ],
        quiz: Quiz {
            question: "Dada `struct Livro { titulo: String, paginas: u32 }` e uma variável `l1: Livro`, o que acontece ao executar `let l2 = Livro { paginas: 300, ..l1 };`?",
            options: &[
                "Erro de compilação, pois `..l1` só funciona se a struct implementar o trait `Copy`.",
                "O campo `l1.titulo` (`String`) é clonado automaticamente para `l2`, mantendo `l1` totalmente utilizável.",
                "O campo `l1.titulo` (`String`) é movido para `l2`, tornando `l1.titulo` inacessível, embora `l1.paginas` (`u32`, que é `Copy`) ainda possa ser lido.",
                "`..l1` precisa aparecer no início da struct antes de `paginas: 300`.",
            ],
            correct_index: 2,
            explanation: "A sintaxe `..l1` move os campos não-Copy que não foram sobrescritos. Como `titulo` é `String` (não-Copy) e não foi redefinido em `l2`, ele é movido parcialmente de `l1` para `l2`. Já `l1.paginas` é `u32` (`Copy`) e continua válido!",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Modelando Produtos e Cores de Etiqueta</h4>
<p>Vamos construir o modelo de catálogo de um sistema de estoque usando os recursos de <code>struct</code> do Rust:</p>
<ol>
    <li>Crie uma <em>Tuple Struct</em> chamada <code>CorRgb(pub u8, pub u8, pub u8)</code> com <code>#[derive(Debug, Clone, Copy, PartialEq)]</code>.</li>
    <li>Crie uma struct chamada <code>Produto</code> com <code>#[derive(Debug, Clone, PartialEq)]</code> e os campos:
        <ul>
            <li><code>nome: String</code></li>
            <li><code>preco_centavos: u64</code></li>
            <li><code>estoque: u32</code></li>
            <li><code>etiqueta: CorRgb</code></li>
        </ul>
    </li>
    <li>Implemente a função <code>novo_produto(nome: String, preco_centavos: u64, estoque: u32) -&gt; Produto</code> usando <strong>Field Init Shorthand</strong> e definindo a <code>etiqueta</code> padrão como <code>CorRgb(0, 128, 255)</code>.</li>
    <li>Implemente a função <code>criar_promocao(base: &amp;Produto, novo_preco_centavos: u64) -&gt; Produto</code> que clona <code>base</code> e retorna um novo <code>Produto</code> usando a <strong>sintaxe de atualização (<code>..</code>)</strong> com o novo preço e etiqueta vermelha <code>CorRgb(255, 50, 50)</code> (mantendo o mesmo nome e estoque).</li>
    <li>No <code>main</code>, crie um produto <code>"Teclado Mecânico"</code> por <code>35000</code> centavos e estoque <code>10</code>, gere sua promoção por <code>28000</code> centavos e imprima:<br>
    <code>Normal: Teclado Mecânico - 35000 (RGB 0,128,255)</code><br>
    <code>Promo: Teclado Mecânico - 28000 (RGB 255,50,50)</code></li>
</ol>
"###,
        starter_code: r###"// Derive Debug, Clone, Copy e PartialEq para CorRgb
pub struct CorRgb(pub u8, pub u8, pub u8);

// Derive Debug, Clone e PartialEq para Produto
pub struct Produto {
    pub nome: String,
    pub preco_centavos: u64,
    pub estoque: u32,
    pub etiqueta: CorRgb,
}

pub fn novo_produto(nome: String, preco_centavos: u64, estoque: u32) -> Produto {
    // Use Field Init Shorthand e etiqueta CorRgb(0, 128, 255)
    todo!()
}

pub fn criar_promocao(base: &Produto, novo_preco_centavos: u64) -> Produto {
    // Use base.clone() com sintaxe de atualização (..) para mudar preco_centavos e etiqueta
    todo!()
}

fn main() {
    let normal = novo_produto(String::from("Teclado Mecânico"), 35000, 10);
    let promo = criar_promocao(&normal, 28000);

    println!(
        "Normal: {} - {} (RGB {},{},{})",
        normal.nome, normal.preco_centavos, normal.etiqueta.0, normal.etiqueta.1, normal.etiqueta.2
    );
    println!(
        "Promo: {} - {} (RGB {},{},{})",
        promo.nome, promo.preco_centavos, promo.etiqueta.0, promo.etiqueta.1, promo.etiqueta.2
    );
}
"###,
        test_harness: r###"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_novo_produto_e_tuple_struct() {
        let p = novo_produto(String::from("Mouse"), 15000, 25);
        assert_eq!(p.nome, "Mouse");
        assert_eq!(p.preco_centavos, 15000);
        assert_eq!(p.estoque, 25);
        assert_eq!(p.etiqueta, CorRgb(0, 128, 255));
    }

    #[test]
    fn testa_criar_promocao_preserva_original() {
        let p1 = novo_produto(String::from("Monitor"), 120000, 4);
        let p2 = criar_promocao(&p1, 99900);
        assert_eq!(p2.nome, "Monitor");
        assert_eq!(p2.estoque, 4);
        assert_eq!(p2.preco_centavos, 99900);
        assert_eq!(p2.etiqueta, CorRgb(255, 50, 50));
        assert_ne!(p1, p2);
    }
}
"###,
        expected_stdout: &[
            "Normal: Teclado Mecânico - 35000 (RGB 0,128,255)",
            "Promo: Teclado Mecânico - 28000 (RGB 255,50,50)",
        ],
        required_patterns: &["#[derive(", "struct CorRgb", "struct Produto", ".."],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Adicione `#[derive(Debug, Clone, Copy, PartialEq)]` exatamente na linha acima de `pub struct CorRgb` e `#[derive(Debug, Clone, PartialEq)]` acima de `pub struct Produto`.",
            "Em `novo_produto`, retorne `Produto { nome, preco_centavos, estoque, etiqueta: CorRgb(0, 128, 255) }`.",
            "Em `criar_promocao`, faça `Produto { preco_centavos: novo_preco_centavos, etiqueta: CorRgb(255, 50, 50), ..base.clone() }`.",
        ],
        solution_code: r###"#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CorRgb(pub u8, pub u8, pub u8);

#[derive(Debug, Clone, PartialEq)]
pub struct Produto {
    pub nome: String,
    pub preco_centavos: u64,
    pub estoque: u32,
    pub etiqueta: CorRgb,
}

pub fn novo_produto(nome: String, preco_centavos: u64, estoque: u32) -> Produto {
    Produto {
        nome,
        preco_centavos,
        estoque,
        etiqueta: CorRgb(0, 128, 255),
    }
}

pub fn criar_promocao(base: &Produto, novo_preco_centavos: u64) -> Produto {
    Produto {
        preco_centavos: novo_preco_centavos,
        etiqueta: CorRgb(255, 50, 50),
        ..base.clone()
    }
}

fn main() {
    let normal = novo_produto(String::from("Teclado Mecânico"), 35000, 10);
    let promo = criar_promocao(&normal, 28000);

    println!(
        "Normal: {} - {} (RGB {},{},{})",
        normal.nome, normal.preco_centavos, normal.etiqueta.0, normal.etiqueta.1, normal.etiqueta.2
    );
    println!(
        "Promo: {} - {} (RGB {},{},{})",
        promo.nome, promo.preco_centavos, promo.etiqueta.0, promo.etiqueta.1, promo.etiqueta.2
    );
}
"###,
        solution_explanation: "Derivamos os traits essenciais em ambos os tipos (`CorRgb` também pode ser `Copy` porque possui apenas três `u8`). Em `novo_produto`, usamos o Field Init Shorthand para `nome`, `preco_centavos` e `estoque`. Em `criar_promocao`, como recebemos `&Produto` emprestado e `Produto` possui um campo `String`, clonamos `base` dentro da sintaxe `..base.clone()` para mover o `nome` clonado para a nova instância promocional sem invalidar o produto original.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 14 — BLOCOS IMPL, MÉTODOS E FUNÇÕES ASSOCIADAS
    // =========================================================================
    Lesson {
        id: "14-impl-metodos",
        number: 14,
        track_number: 4,
        track_title: "Trilha 4: Modelando o Mundo Real — Structs, Enums e Pattern Matching",
        title: "Dando Comportamento aos Tipos com impl",
        subtitle: "Métodos (&self, &mut self, self), Construtores Tipo::new() e Múltiplos Blocos impl",
        level: "Intermediário",
        estimated_minutes: 30,
        theory_html: r###"
<h3>Separação entre Dados e Comportamento</h3>
<p>Diferente de linguagens orientadas a objetos clássicas (Java, C#, Python), onde atributos e métodos ficam misturados dentro de uma <code>class</code>, o Rust separa claramente:</p>
<ul>
    <li><strong>O que o tipo É (layout de memória):</strong> declarado no bloco <code>struct</code> (ou <code>enum</code>).</li>
    <li><strong>O que o tipo FAZ (comportamento):</strong> declarado em um ou mais blocos <code>impl</code> (implementação).</li>
</ul>

<h3>1. Os Três Sabores de <code>self</code> nos Métodos</h3>
<p>Um método nada mais é que uma função dentro de <code>impl NomeDoTipo</code> cujo primeiro parâmetro é <code>self</code>. Em Rust, você escolhe explicitamente a regra de <strong>Ownership</strong> sobre a própria instância!</p>

<div class="mem-diagram"><pre>
  Escolha do receptor em `impl`:
  ┌──────────────┬───────────────────────────────┬─────────────────────────────┐
  │ &amp;self        │ Empréstimo imutável (&amp;Self)   │ Apenas leitura (90% casos)  │
  │ &amp;mut self    │ Empréstimo mutável (&amp;mut Self)│ Altera estado interno       │
  │ self         │ Toma posse (Self por valor)   │ Consome/transforma o objeto │
  └──────────────┴───────────────────────────────┴─────────────────────────────┘
</pre></div>

<pre><code>#[derive(Debug)]
struct Temporizador {
    rotulo: String,
    segundos_restantes: u32,
}

impl Temporizador {
    // 1. `&amp;self` (atalho para `self: &amp;Self`): apenas lê dados, não exige `mut`
    fn esta_zerado(&amp;self) -&gt; bool {
        self.segundos_restantes == 0
    }

    // 2. `&amp;mut self` (atalho para `self: &amp;mut Self`): modifica a instância no lugar
    fn tique(&amp;mut self) {
        if self.segundos_restantes &gt; 0 {
            self.segundos_restantes -= 1;
        }
    }

    // 3. `self` por valor: CONSOME o Temporizador e devolve o rótulo interno sem clonar!
    fn finalizar_e_extrair_rotulo(self) -&gt; String {
        println!("Temporizador '{}' encerrado!", self.rotulo);
        self.rotulo // Move a String para fora; `Temporizador` deixa de existir!
    }
}</code></pre>

<div class="callout info">
<strong>Referenciamento Automático (Auto-Ref / Auto-Deref):</strong> Em C ou C++, você precisa escolher entre <code>obj.metodo()</code> e <code>ptr-&gt;metodo()</code>. Em Rust, o operador <code>.</code> é inteligente: ao chamar <code>timer.tique()</code>, o compilador insere automaticamente <code>&amp;</code>, <code>&amp;mut</code> ou <code>*</code> conforme a assinatura do método exigir! Não existe operador <code>-&gt;</code> para chamadas de método em Rust.
</div>

<h3>2. Funções Associadas e Construtores (<code>Tipo::new</code>)</h3>
<p>Funções dentro de um bloco <code>impl</code> que <strong>NÃO recebem <code>self</code></strong> como primeiro parâmetro são chamadas de <strong>Funções Associadas</strong> (semelhantes a métodos estáticos em outras linguagens, mas muito mais flexíveis). Elas são invocadas com o operador de caminho <code>::</code>, como <code>String::from("oi")</code> ou <code>Vec::new()</code>.</p>
<p>Rust não tem palavra-chave <code>constructor</code> nem <code>new</code> na linguagem! Por convenção universal do ecossistema, criamos funções associadas chamadas <code>new</code> (ou construtores expressivos como <code>with_capacity</code>, <code>from_celsius</code>):</p>

<pre><code>struct Temperatura {
    kelvin: f64,
}

impl Temperatura {
    //Dentro de `impl`, `Self` (com S maiúsculo) é um apelido para o próprio tipo (`Temperatura`)!
    pub fn from_celsius(c: f64) -&gt; Self {
        Self { kelvin: c + 273.15 }
    }

    pub fn from_kelvin(k: f64) -&gt; Self {
        Self { kelvin: k }
    }

    pub fn em_celsius(&amp;self) -&gt; f64 {
        self.kelvin - 273.15
    }
}

fn main() {
    let t = Temperatura::from_celsius(25.0);
    println!("{:.2} °C", t.em_celsius());
}</code></pre>

<div class="callout tip">
<strong>Por que usar <code>Self</code> com S maiúsculo?</strong> Dentro de um bloco <code>impl MinhaStructComNomeGrande</code>, <code>Self</code> é um alias de tipo para <code>MinhaStructComNomeGrande</code>. Se amanhã você renomear a struct, todo o corpo do <code>impl</code> continua funcionando sem precisar caçar dezenas de nomes repetidos!
</div>

<h3>3. Múltiplos Blocos <code>impl</code> e o Padrão Builder/Encadeamento</h3>
<p>Rust permite abrir <strong>quantos blocos <code>impl</code> você quiser</strong> para o mesmo tipo! Isso é ótimo para organizar métodos de leitura em um bloco, mutações em outro, ou (como veremos na Trilha 6) implementar métodos que só existem para certos tipos genéricos.</p>

<pre><code>#[derive(Debug)]
struct ConsultaSql {
    tabela: String,
    limite: u32,
}

impl ConsultaSql {
    pub fn nova(tabela: &amp;str) -&gt; Self {
        Self {
            tabela: tabela.to_string(),
            limite: 100,
        }
    }
}

// Segundo bloco `impl` perfeitamente válido!
impl ConsultaSql {
    // Receber `mut self` e devolver `Self` permite encadear chamadas elegantes!
    pub fn com_limite(mut self, limite: u32) -&gt; Self {
        self.limite = limite;
        self
    }

    pub fn gerar(&amp;self) -&gt; String {
        format!("SELECT * FROM {} LIMIT {};", self.tabela, self.limite)
    }
}

fn main() {
    let sql = ConsultaSql::nova("usuarios").com_limite(10).gerar();
    println!("{}", sql);
}</code></pre>

<table>
    <thead>
        <tr>
            <th>Assinatura</th>
            <th>Como chamar</th>
            <th>Efeito no Chamador</th>
        </tr>
    </thead>
    <tbody>
        <tr>
            <td><code>fn new(...) -&gt; Self</code></td>
            <td><code>Tipo::new(...)</code></td>
            <td>Cria e devolve uma nova instância (dona dos seus dados).</td>
        </tr>
        <tr>
            <td><code>fn ler(&amp;self) -&gt; T</code></td>
            <td><code>instancia.ler()</code></td>
            <td>Empresta temporariamente sem exigir <code>let mut</code>.</td>
        </tr>
        <tr>
            <td><code>fn alterar(&amp;mut self)</code></td>
            <td><code>instancia.alterar()</code></td>
            <td>Exige <code>let mut instancia</code> e acesso exclusivo durante a chamada.</td>
        </tr>
        <tr>
            <td><code>fn consumir(self) -&gt; Outro</code></td>
            <td><code>instancia.consumir()</code></td>
            <td>Move <code>instancia</code>; usar <code>instancia</code> depois causa erro de compilação!</td>
        </tr>
    </tbody>
</table>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "impl Conta { ... }",
                meaning: "Abre um bloco de implementação que associa funções e métodos ao tipo `Conta`.",
            },
            SyntaxItem {
                token: "Self",
                meaning: "Com 'S' maiúsculo: apelido para o próprio tipo sendo implementado no bloco `impl`.",
            },
            SyntaxItem {
                token: "&self",
                meaning: "Açúcar sintático para `self: &Self`. Empresta a instância de forma imutável para leitura.",
            },
            SyntaxItem {
                token: "&mut self",
                meaning: "Açúcar sintático para `self: &mut Self`. Empresta a instância com permissão exclusiva de escrita.",
            },
            SyntaxItem {
                token: "self",
                meaning: "Açúcar sintático para `self: Self`. Toma posse (move) da instância, consumindo-a.",
            },
            SyntaxItem {
                token: "Conta::new()",
                meaning: "Operador `::` invoca uma função associada diretamente no namespace do tipo (sem instância prévia).",
            },
        ],
        tips: &[
            "Métodos que consomem `self` são uma arma secreta de segurança em Rust: imagine `conexao.fechar(self)` — como `self` é consumido por valor, é fisicamente impossível no código tentar enviar dados por uma conexão já fechada!",
            "Você pode ter um método com o mesmo nome de um campo! Por exemplo, um campo privado `saldo: i64` e um método público `pub fn saldo(&self) -> i64`. Rust diferencia `conta.saldo` (campo) de `conta.saldo()` (método com parênteses).",
            "Qualquer método `obj.metodo(arg)` pode também ser chamado com sintaxe de função qualificada: `Tipo::metodo(&obj, arg)`. Por baixo dos panos, são exatamente a mesma coisa!",
            "Prefira múltiplos construtores expressivos (`Retangulo::quadrado(lado)`, `Temperatura::from_celsius(c)`) em vez de tentar simular sobrecarga de construtores (que Rust intencionalmente não possui).",
        ],
        qa: &[
            QaItem {
                question: "Por que Rust não possui herança de classes (`extends`) nos blocos `impl`?",
                answer: "Herança acopla layout de memória e comportamento em hierarquias frágeis. Rust substitui herança por Composição (structs contendo outras structs) e Traits (contratos compartilhados que veremos na Trilha 6), evitando problemas clássicos como o 'Problema do Diamante' e chamadas virtuais desnecessárias.",
            },
            QaItem {
                question: "Quando devo usar `mut self -> Self` vs `&mut self` para métodos de configuração?",
                answer: "Use `&mut self` quando o objeto já existe e será modificado várias vezes ao longo do ciclo de vida (ex.: `carrinho.adicionar_item(...)`). Use `mut self -> Self` no padrão Builder na hora de construir/configurar um objeto em cadeia numa única expressão (`Config::new().porta(8080).timeout(30)`).",
            },
            QaItem {
                question: "Se uma struct implementa `Copy`, o que acontece ao chamar um método que recebe `self` por valor?",
                answer: "Se o tipo for `Copy` (como um pequeno `Ponto { x: f64, y: f64 }`), passar `self` por valor copia os bytes na stack e a variável original continua válida! Já para tipos não-Copy (que contêm `String`, `Vec`, etc.), `self` move e invalida a variável original.",
            },
        ],
        quiz: Quiz {
            question: "Você está projetando `struct TicketEmbarque` e quer garantir em tempo de compilação que um ticket usado no portão NUNCA possa ser reutilizado uma segunda vez. Qual assinatura o método `embarcar` deve ter?",
            options: &[
                "pub fn embarcar(&self) -> ReciboEmbarque",
                "pub fn embarcar(&mut self) -> ReciboEmbarque",
                "pub fn embarcar(self) -> ReciboEmbarque",
                "pub fn embarcar() -> Self",
            ],
            correct_index: 2,
            explanation: "Ao receber `self` por valor (assumindo que `TicketEmbarque` não implementa `Copy`), a chamada `ticket.embarcar()` move e consome o ticket. Qualquer tentativa subsequente de usar `ticket` no código será barrada pelo compilador com erro de 'use of moved value'!",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Cofre Digital com Construtores e Consumo Seguro</h4>
<p>Implemente os métodos de uma struct <code>Cofre</code> que acumula moedas e pode ser quebrado (consumido) para retirar o total:</p>
<ol>
    <li>A struct <code>Cofre</code> possui <code>dono: String</code> e <code>moedas: u32</code>.</li>
    <li>Crie a função associada <code>Cofre::novo(dono: &amp;str) -&gt; Self</code> que inicia <code>moedas</code> com <code>0</code>.</li>
    <li>Crie uma segunda função associada <code>Cofre::com_saldo_inicial(dono: &amp;str, moedas: u32) -&gt; Self</code>.</li>
    <li>Crie o método <code>depositar(&amp;mut self, qtd: u32)</code> que soma <code>qtd</code> ao saldo de moedas.</li>
    <li>Crie o método <code>saldo(&amp;self) -&gt; u32</code> que retorna a quantidade atual de moedas.</li>
    <li>Crie o método <strong>consumidor</strong> <code>quebrar(self) -&gt; (String, u32)</code> que consome o cofre por valor e devolve uma tupla <code>(self.dono, self.moedas)</code>.</li>
    <li>No <code>main</code>, crie um cofre de <code>"Lucas"</code> com saldo inicial <code>50</code>, deposite <code>30</code>, imprima <code>Saldo antes: 80</code>, quebre o cofre e imprima <code>Cofre de Lucas quebrado com 80 moedas!</code>.</li>
</ol>
"###,
        starter_code: r###"#[derive(Debug, PartialEq)]
pub struct Cofre {
    dono: String,
    moedas: u32,
}

impl Cofre {
    pub fn novo(dono: &str) -> Self {
        todo!()
    }

    pub fn com_saldo_inicial(dono: &str, moedas: u32) -> Self {
        todo!()
    }

    pub fn depositar(&mut self, qtd: u32) {
        todo!()
    }

    pub fn saldo(&self) -> u32 {
        todo!()
    }

    pub fn quebrar(self) -> (String, u32) {
        todo!()
    }
}

fn main() {
    let mut cofre = Cofre::com_saldo_inicial("Lucas", 50);
    cofre.depositar(30);
    println!("Saldo antes: {}", cofre.saldo());

    let (dono, total) = cofre.quebrar();
    println!("Cofre de {} quebrado com {} moedas!", dono, total);
}
"###,
        test_harness: r###"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_ciclo_de_vida_do_cofre() {
        let mut c = Cofre::novo("Ana");
        assert_eq!(c.saldo(), 0);
        c.depositar(15);
        c.depositar(25);
        assert_eq!(c.saldo(), 40);
        let (dono, total) = c.quebrar();
        assert_eq!(dono, "Ana");
        assert_eq!(total, 40);
    }

    #[test]
    fn testa_construtor_saldo_inicial() {
        let c = Cofre::com_saldo_inicial("Beto", 100);
        assert_eq!(c.saldo(), 100);
        assert_eq!(c.quebrar(), (String::from("Beto"), 100));
    }
}
"###,
        expected_stdout: &[
            "Saldo antes: 80",
            "Cofre de Lucas quebrado com 80 moedas!",
        ],
        required_patterns: &["impl Cofre", "&mut self", "&self", "quebrar(self)"],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Em `novo`, você pode até reutilizar `Self::com_saldo_inicial(dono, 0)` ou construir `Self { dono: dono.to_string(), moedas: 0 }`.",
            "Em `depositar(&mut self, qtd: u32)`, faça `self.moedas += qtd;`. Em `saldo(&self) -> u32`, retorne `self.moedas`.",
            "Em `quebrar(self) -> (String, u32)`, mova os campos diretamente retornando `(self.dono, self.moedas)` sem precisar de `.clone()`!",
        ],
        solution_code: r###"#[derive(Debug, PartialEq)]
pub struct Cofre {
    dono: String,
    moedas: u32,
}

impl Cofre {
    pub fn novo(dono: &str) -> Self {
        Self::com_saldo_inicial(dono, 0)
    }

    pub fn com_saldo_inicial(dono: &str, moedas: u32) -> Self {
        Self {
            dono: dono.to_string(),
            moedas,
        }
    }

    pub fn depositar(&mut self, qtd: u32) {
        self.moedas += qtd;
    }

    pub fn saldo(&self) -> u32 {
        self.moedas
    }

    pub fn quebrar(self) -> (String, u32) {
        (self.dono, self.moedas)
    }
}

fn main() {
    let mut cofre = Cofre::com_saldo_inicial("Lucas", 50);
    cofre.depositar(30);
    println!("Saldo antes: {}", cofre.saldo());

    let (dono, total) = cofre.quebrar();
    println!("Cofre de {} quebrado com {} moedas!", dono, total);
}
"###,
        solution_explanation: "Usamos funções associadas (`novo` e `com_saldo_inicial`) com `Self` para encapsular a construção de `Cofre`, `&mut self` para mutar o estado em `depositar`, `&self` para leitura sem efeitos colaterais em `saldo`, e finalmente `self` por valor em `quebrar`, garantindo estaticamente que um cofre quebrado nunca mais possa receber depósitos e extraindo `self.dono` sem nenhuma alocação extra!",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 15 — ENUMS E OPTION<T>
    // =========================================================================
    Lesson {
        id: "15-enums-option",
        number: 15,
        track_number: 4,
        track_title: "Trilha 4: Modelando o Mundo Real — Structs, Enums e Pattern Matching",
        title: "Enums Poderosos e o Fim do Null com Option<T>",
        subtitle: "Tipos Algébricos de Dados (Tagged Unions), Variantes com Dados e Segurança Total contra NullPointerException",
        level: "Intermediário",
        estimated_minutes: 35,
        theory_html: r###"
<h3>Muito Além de Números Inteiros: Tipos Algébricos de Dados</h3>
<p>Se você vem de C, Java, TypeScript ou Python, provavelmente pensa em <code>enum</code> como uma simples lista de constantes inteiras (<code>Norte = 0, Sul = 1</code>). <strong>Esqueça essa limitação!</strong></p>
<p>Em Rust, <code>enum</code> define um <strong>Tipo Soma</strong> (<em>Algebraic Data Type</em> / <em>Tagged Union</em>): enquanto uma <code>struct</code> diz <em>"um Produto tem nome <strong>E</strong> preço <strong>E</strong> estoque"</em>, um <code>enum</code> diz <em>"um Pagamento é Pix <strong>OU</strong> Cartão de Crédito <strong>OU</strong> Boleto"</em> — e <strong>cada variante pode carregar dados completamente diferentes!</strong></p>

<pre><code>#[derive(Debug, Clone, PartialEq)]
enum MetodoPagamento {
    Dinheiro, // Variante sem dados (como unit struct)
    Pix(String), // Variante estilo tupla (guarda a chave Pix)
    CartaoCredito {
        final_cartao: u16,
        parcelas: u8,
    }, // Variante estilo struct com campos nomeados!
}

impl MetodoPagamento {
    // Enums TAMBÉM podem ter blocos `impl` e métodos!
    fn resumo(&amp;self) -&gt; String {
        match self {
            Self::Dinheiro =&gt; String::from("Pagamento à vista em espécie"),
            Self::Pix(chave) =&gt; format!("Pix para a chave {}", chave),
            Self::CartaoCredito { final_cartao, parcelas } =&gt; {
                format!("Cartão final {} em {}x", final_cartao, parcelas)
            }
        }
    }
}</code></pre>

<div class="mem-diagram"><pre>
 Como um Enum fica na Memória (Tagged Union segura):
 Tamanho total = Discriminante (Tag) + Tamanho da MAIOR variante!

 Variante Pix:           [ Tag = 1 | ptr | len | cap (24 B) ]
 Variante CartaoCredito: [ Tag = 2 | u16 | u8 | padding...  ]
 Variante Dinheiro:      [ Tag = 0 | (bytes não usados)     ]
</pre></div>

<div class="callout tip">
<strong>Modelando Estados Impossíveis como Impossíveis:</strong> Em vez de criar uma struct cheia de campos opcionais e flags booleanas contraditórias (ex.: <code>is_cartao: bool</code>, <code>chave_pix: String</code> vazia quando for cartão), um <code>enum</code> garante pelo sistema de tipos que <code>parcelas</code> só existe quando o pagamento realmente é <code>CartaoCredito</code>!
</div>

<h3>O Erro de Um Bilhão de Dólares e a Solução <code>Option&lt;T&gt;</code></h3>
<p>Em 1965, Tony Hoare inventou a referência <code>null</code> e décadas depois pediu desculpas públicas, chamando-a de seu <em>"erro de um bilhão de dólares"</em>. Em linguagens com <code>null</code>/<code>nil</code>/<code>None</code> implícito, qualquer variável do tipo <code>Usuario</code> pode secretamente não ser um usuário, explodindo em produção com <code>NullPointerException</code> ou <code>TypeError: Cannot read properties of undefined</code>.</p>
<p><strong>Rust NÃO possui <code>null</code>!</strong> Se uma variável tem tipo <code>i32</code> ou <code>String</code>, ela <strong>100% de certeza</strong> contém um valor válido. Quando um valor pode estar ausente, nós codificamos essa possibilidade explicitamente usando o enum padrão <code>Option&lt;T&gt;</code>:</p>

<pre><code>// Definido na biblioteca padrão (já importado automaticamente no prelúdio!):
enum Option&lt;T&gt; {
    None,    // Ausência de valor
    Some(T), // Presença de um valor do tipo T
}</code></pre>

<h4>Por que <code>Option&lt;i32&gt;</code> é infinitamente mais seguro que <code>null</code>?</h4>
<p>Porque <code>i32</code> e <code>Option&lt;i32&gt;</code> são <strong>tipos diferentes</strong>! O compilador proíbe somar <code>5 + talvez_numero</code> sem antes verificar e extrair o valor de dentro do <code>Some</code>:</p>

<pre><code>fn buscar_desconto(cupom: &amp;str) -&gt; Option&lt;u32&gt; {
    match cupom {
        "RUST10" =&gt; Some(10),
        "FERRIS25" =&gt; Some(25),
        _ =&gt; None,
    }
}

fn main() {
    let d1 = buscar_desconto("RUST10");   // Some(10)
    let d2 = buscar_desconto("INVALIDO"); // None

    // Métodos ergonômicos de Option&lt;T&gt;:
    println!("Tem desconto? {}", d1.is_some()); // true
    println!("Aplicado d1: {}%", d1.unwrap_or(0)); // 10
    println!("Aplicado d2: {}%", d2.unwrap_or(0)); // 0 (valor padrão seguro!)

    // Transformando o valor interno sem abrir manualmente o Option:
    let dobrado = d1.map(|x| x * 2); // Some(20)
    println!("Dobrado: {:?}", dobrado);
}</code></pre>

<div class="callout warn">
<strong>Cuidado com <code>.unwrap()</code>!</strong> Chamar <code>.unwrap()</code> em um <code>Option::None</code> aborta o programa com <code>panic!</code> — é basicamente pedir um <code>NullPointerException</code> manual. Em código real, prefira <code>match</code>, <code>if let</code>, <code>.unwrap_or(padrao)</code>, <code>.unwrap_or_else(|| ...)</code> ou <code>.expect("motivo claro em testes")</code>.
</div>

<div class="callout info">
<strong>Otimização de Ponteiro Nulo (Null Pointer Optimization — NPO):</strong> Sabia que <code>Option&lt;&amp;T&gt;</code> e <code>Option&lt;Box&lt;T&gt;&gt;</code> ocupam <strong>exatamente os mesmos 8 bytes</strong> que <code>&amp;T</code> e <code>Box&lt;T&gt;</code>? Como referências em Rust nunca podem apontar para o endereço zero (<code>0x0</code>), o compilador usa <code>0x0</code> nos bastidores para representar <code>None</code>! Segurança total com custo de memória literalmente ZERO!
</div>

<table>
    <thead>
        <tr>
            <th>Método de <code>Option&lt;T&gt;</code></th>
            <th>O que faz</th>
            <th>Quando usar</th>
        </tr>
    </thead>
    <tbody>
        <tr>
            <td><code>opt.is_some()</code> / <code>opt.is_none()</code></td>
            <td>Retorna <code>bool</code> indicando presença ou ausência.</td>
            <td>Checagens rápidas de condição.</td>
        </tr>
        <tr>
            <td><code>opt.unwrap_or(padrao)</code></td>
            <td>Retorna o valor de <code>Some(v)</code> ou <code>padrao</code> se for <code>None</code>.</td>
            <td>Quando existe um fallback simples e barato (ex: <code>0</code>).</td>
        </tr>
        <tr>
            <td><code>opt.map(|v| f(v))</code></td>
            <td>Transforma <code>Some(v)</code> em <code>Some(f(v))</code>; mantém <code>None</code> como <code>None</code>.</td>
            <td>Encadeamento funcional limpo sem <code>if</code>s aninhados.</td>
        </tr>
        <tr>
            <td><code>opt.and_then(|v| outra_opt(v))</code></td>
            <td>Encadeia operações que também podem retornar <code>Option</code>.</td>
            <td>Evitar <code>Option&lt;Option&lt;U&gt;&gt;</code> (conhecido como <em>flatMap</em>).</td>
        </tr>
    </tbody>
</table>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "enum Status { Ativo, Pausa(u32) }",
                meaning: "Declara um Tipo Soma onde um valor é exatamente uma das variantes listadas, cada uma com seu próprio payload.",
            },
            SyntaxItem {
                token: "Option<T>",
                meaning: "Enum genérico padrão do Rust para representar presença (`Some(T)`) ou ausência (`None`) explícita de valor.",
            },
            SyntaxItem {
                token: "Some(valor)",
                meaning: "Construtor da variante de `Option<T>` que embrulha um valor presente.",
            },
            SyntaxItem {
                token: "None",
                meaning: "Variante de `Option<T>` que representa ausência segura de valor (substitui o `null`).",
            },
            SyntaxItem {
                token: "opt.unwrap_or(0)",
                meaning: "Desembrulha o valor dentro de `Some` ou devolve `0` caso seja `None`, sem risco de `panic!`.",
            },
        ],
        tips: &[
            "Você não precisa escrever `Option::Some(10)` nem `Option::None`: `Option`, `Some` e `None` fazem parte do Prelúdio da biblioteca padrão e estão disponíveis diretamente em todo arquivo `.rs`!",
            "Prefira `unwrap_or_else(|| calculo_pesado())` em vez de `unwrap_or(calculo_pesado())` quando o valor padrão exigir alocação (como `String::from(...)`) ou processamento: a closure só será executada se o `Option` realmente for `None`!",
            "Se você precisa pegar o valor de um campo `Option<T>` dentro de `&mut self` deixando `None` no lugar dele, use o método mágico `self.campo.take()`!",
            "Assim como structs, enums suportam `#[derive(Debug, Clone, PartialEq)]` e múltiplos blocos `impl`.",
        ],
        qa: &[
            QaItem {
                question: "Qual é o tamanho em memória de um enum cujas variantes têm tamanhos muito diferentes?",
                answer: "Um enum ocupa o tamanho da sua MAIOR variante (mais o discriminante/tag e alinhamento). Se uma variante raríssima tiver 1 KB e as outras tiverem 8 bytes, todas as instâncias terão ~1 KB; nesse caso, envolve-se os dados gigantes em `Box<DadosGrandes>` para reduzir a variante a apenas 8 bytes (um ponteiro para o heap)!",
            },
            QaItem {
                question: "Por que preciso anotar o tipo ao escrever `let x: Option<i32> = None;`, mas não em `let x = Some(42);`?",
                answer: "Em `Some(42)`, o compilador vê `42` e deduz `Option<i32>`. Já `None` sozinho não carrega nenhum dado interno, então se você nunca usar `x` em um contexto que revele `T`, o compilador precisa saber para qual tipo `T` aquele `Option<T>` foi criado.",
            },
            QaItem {
                question: "Posso definir números inteiros explícitos nas variantes de um enum para integrar com C ou protocolos binários?",
                answer: "Sim! Quando um enum não tem dados nas variantes (fieldless enum), você pode escrever `#[repr(u8)] enum Codigo { Ok = 200, NotFound = 404 }` e converter com `Codigo::Ok as u16`.",
            },
        ],
        quiz: Quiz {
            question: "Qual é o resultado da expressão `Some(10).map(|x| x + 5).and_then(|x| if x > 20 { Some(x) } else { None }).unwrap_or(99)`?",
            options: &[
                "15",
                "20",
                "99",
                "O código entra em panic! porque `and_then` retornou `None`.",
            ],
            correct_index: 2,
            explanation: "`Some(10).map(|x| x + 5)` produz `Some(15)`. Em seguida, `and_then` verifica `15 > 20` (falso) e retorna `None`. Por fim, `None.unwrap_or(99)` devolve com total segurança o valor padrão `99`!",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Calculadora Segura de Descontos com Enums e <code>Option&lt;T&gt;</code></h4>
<p>Em um e-commerce, um cupom de desconto pode ter formatos diferentes — e uma compra também pode não ter cupom algum ou resultar em divisão inválida:</p>
<ol>
    <li>Defina o enum <code>Desconto</code> (com <code>#[derive(Debug, Clone, PartialEq)]</code>) com três variantes:
        <ul>
            <li><code>SemDesconto</code></li>
            <li><code>ValorFixo(u64)</code> (desconto em centavos)</li>
            <li><code>Percentual { porcentagem: u8, teto_centavos: u64 }</code> (desconto percentual limitado a <code>teto_centavos</code>)</li>
        </ul>
    </li>
    <li>Implemente um método <code>aplicar(&amp;self, preco_centavos: u64) -&gt; u64</code> em <code>Desconto</code>:
        <ul>
            <li><code>SemDesconto</code>: mantém <code>preco_centavos</code>.</li>
            <li><code>ValorFixo(v)</code>: subtrai <code>v</code> sem deixar ficar negativo (dica: use <code>preco_centavos.saturating_sub(*v)</code>!).</li>
            <li><code>Percentual { porcentagem, teto_centavos }</code>: calcula <code>let abate = (preco_centavos * (*porcentagem as u64)) / 100;</code>, limita ao máximo <code>*teto_centavos</code> (dica: <code>abate.min(*teto_centavos)</code>) e subtrai com <code>saturating_sub</code>.</li>
        </ul>
    </li>
    <li>Implemente a função <code>preco_por_parcela(preco_centavos: u64, cupom: Option&lt;Desconto&gt;, parcelas: u64) -&gt; Option&lt;u64&gt;</code>:
        <ul>
            <li>Se <code>parcelas == 0</code>, retorne <code>None</code> (evitando divisão por zero!).</li>
            <li>Caso contrário, aplique o cupom (se for <code>None</code>, use <code>Desconto::SemDesconto</code> com <code>unwrap_or</code>) e retorne <code>Some(preco_final / parcelas)</code>.</li>
        </ul>
    </li>
    <li>No <code>main</code>, calcule e imprima:<br>
    <code>Parcela com cupom: Some(4250)</code> (para preço <code>10000</code>, cupom <code>Some(Desconto::Percentual { porcentagem: 20, teto_centavos: 1500 })</code> e <code>2</code> parcelas)<br>
    <code>Parcela zero: None</code> (para <code>0</code> parcelas).</li>
</ol>
"###,
        starter_code: r###"#[derive(Debug, Clone, PartialEq)]
pub enum Desconto {
    SemDesconto,
    ValorFixo(u64),
    Percentual { porcentagem: u8, teto_centavos: u64 },
}

impl Desconto {
    pub fn aplicar(&self, preco_centavos: u64) -> u64 {
        todo!()
    }
}

pub fn preco_por_parcela(
    preco_centavos: u64,
    cupom: Option<Desconto>,
    parcelas: u64,
) -> Option<u64> {
    todo!()
}

fn main() {
    let cupom = Desconto::Percentual {
        porcentagem: 20,
        teto_centavos: 1500,
    };
    let p1 = preco_por_parcela(10000, Some(cupom), 2);
    let p_invalida = preco_por_parcela(10000, None, 0);

    println!("Parcela com cupom: {:?}", p1);
    println!("Parcela zero: {:?}", p_invalida);
}
"###,
        test_harness: r###"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_variantes_de_desconto() {
        assert_eq!(Desconto::SemDesconto.aplicar(5000), 5000);
        assert_eq!(Desconto::ValorFixo(1200).aplicar(5000), 3800);
        assert_eq!(Desconto::ValorFixo(9999).aplicar(5000), 0);

        let perc = Desconto::Percentual {
            porcentagem: 50,
            teto_centavos: 2000,
        };
        assert_eq!(perc.aplicar(10000), 8000); // 50% seria 5000, limitado ao teto 2000
        assert_eq!(perc.aplicar(3000), 1500);  // 50% é 1500, abaixo do teto
    }

    #[test]
    fn testa_preco_por_parcela_com_option() {
        assert_eq!(preco_por_parcela(10000, None, 4), Some(2500));
        assert_eq!(
            preco_por_parcela(10000, Some(Desconto::ValorFixo(2000)), 4),
            Some(2000)
        );
        assert_eq!(preco_por_parcela(10000, None, 0), None);
    }
}
"###,
        expected_stdout: &[
            "Parcela com cupom: Some(4250)",
            "Parcela zero: None",
        ],
        required_patterns: &["enum Desconto", "Option<", "Some(", "None"],
        forbidden_patterns: &["todo!()", "unimplemented!()", ".unwrap()"],
        hints: &[
            "Dentro de `aplicar(&self, preco_centavos: u64)`, faça um `match self` cobrindo `Self::SemDesconto`, `Self::ValorFixo(valor)` e `Self::Percentual { porcentagem, teto_centavos }`.",
            "Para subtrair sem risco de underflow em `u64`, use `preco_centavos.saturating_sub(desconto_efetivo)`.",
            "Em `preco_por_parcela`, comece com `if parcelas == 0 { return None; }`. Depois obtenha `let desconto = cupom.unwrap_or(Desconto::SemDesconto);` e retorne `Some(desconto.aplicar(preco_centavos) / parcelas)`.",
        ],
        solution_code: r###"#[derive(Debug, Clone, PartialEq)]
pub enum Desconto {
    SemDesconto,
    ValorFixo(u64),
    Percentual { porcentagem: u8, teto_centavos: u64 },
}

impl Desconto {
    pub fn aplicar(&self, preco_centavos: u64) -> u64 {
        match self {
            Self::SemDesconto => preco_centavos,
            Self::ValorFixo(valor) => preco_centavos.saturating_sub(*valor),
            Self::Percentual {
                porcentagem,
                teto_centavos,
            } => {
                let bruto = (preco_centavos * (*porcentagem as u64)) / 100;
                let efetivo = bruto.min(*teto_centavos);
                preco_centavos.saturating_sub(efetivo)
            }
        }
    }
}

pub fn preco_por_parcela(
    preco_centavos: u64,
    cupom: Option<Desconto>,
    parcelas: u64,
) -> Option<u64> {
    if parcelas == 0 {
        return None;
    }
    let desconto = cupom.unwrap_or(Desconto::SemDesconto);
    let final_centavos = desconto.aplicar(preco_centavos);
    Some(final_centavos / parcelas)
}

fn main() {
    let cupom = Desconto::Percentual {
        porcentagem: 20,
        teto_centavos: 1500,
    };
    let p1 = preco_por_parcela(10000, Some(cupom), 2);
    let p_invalida = preco_por_parcela(10000, None, 0);

    println!("Parcela com cupom: {:?}", p1);
    println!("Parcela zero: {:?}", p_invalida);
}
"###,
        solution_explanation: "Modelamos as três regras de negócio distintas em um único `enum Desconto`, onde cada variante guarda apenas os dados que fazem sentido para ela. Em `preco_por_parcela`, usamos `Option<Desconto>` para representar a presença opcional de cupom (com `unwrap_or` seguro, sem `.unwrap()`) e `Option<u64>` no retorno para tornar impossível uma divisão por zero inesperada!",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 16 — PATTERN MATCHING EXAUSTIVO
    // =========================================================================
    Lesson {
        id: "16-pattern-matching",
        number: 16,
        track_number: 4,
        track_title: "Trilha 4: Modelando o Mundo Real — Structs, Enums e Pattern Matching",
        title: "Pattern Matching Exaustivo: match, Guards, @, if let e let-else",
        subtitle: "Destruturando dados complexos com elegância e verificação de exaustividade pelo compilador",
        level: "Intermediário",
        estimated_minutes: 35,
        theory_html: r###"
<h3><code>match</code>: A Central de Controle Mais Poderosa do Rust</h3>
<p>Se <code>struct</code> e <code>enum</code> são os tijolos de modelagem do Rust, o <em>Pattern Matching</em> (casamento de padrões) com <code>match</code> é o motor que inspeciona, valida e desmonta esses dados em uma única operação segura.</p>
<p>Diferente do <code>switch</code> de C/Java/JS, o <code>match</code> em Rust:</p>
<ol>
    <li><strong>É uma expressão:</strong> retorna um valor (todos os braços devem retornar o mesmo tipo).</li>
    <li><strong>Não tem <em>fallthrough</em> acidental:</strong> nunca precisa de <code>break;</code> ao final de cada braço!</li>
    <li><strong>É 100% Exaustivo:</strong> se você adicionar uma nova variante a um <code>enum</code> daqui a seis meses, o compilador apontará <strong>todos os <code>match</code> do sistema</strong> que esqueceram de tratá-la!</li>
</ol>

<h3>1. Destruturação Profunda, Intervalos, <code>|</code>, Guards e <code>@</code></h3>
<p>Dentro de cada braço <code>padrao =&gt; expressao</code>, podemos combinar padrões aninhados riquíssimos:</p>

<pre><code>#[derive(Debug)]
struct Ponto {
    x: i32,
    y: i32,
}

#[derive(Debug)]
enum EventoSensor {
    Batimento,
    Temperatura(i32),
    Movimento(Ponto),
}

fn analisar_evento(ev: &amp;EventoSensor) -&gt; String {
    match ev {
        EventoSensor::Batimento =&gt; String::from("OK"),

        // Binding com `@` + Intervalo inclusivo `..=`:
        // Testa se o valor está na faixa E captura o valor na variável `t`!
        EventoSensor::Temperatura(t @ 80..=120) =&gt; {
            format!("CRÍTICO: superaquecimento a {}°C!", t)
        }

        // Match Guard (`if condicao`): filtro booleano extra após o padrão!
        EventoSensor::Temperatura(t) if *t &lt; 0 =&gt; {
            format!("Congelamento: {}°C", t)
        }

        // Caso geral de Temperatura restante
        EventoSensor::Temperatura(t) =&gt; format!("Normal: {}°C", t),

        // Destruturação de struct aninhada + operador OU (`|`):
        EventoSensor::Movimento(Ponto { x: 0, y: 0 }) =&gt; {
            String::from("Na origem")
        }
        EventoSensor::Movimento(Ponto { x: -1 | 1, y }) =&gt; {
            format!("Passo lateral curto, y = {}", y)
        }
        // `..` dentro de padrão de struct ignora os campos restantes!
        EventoSensor::Movimento(Ponto { x, .. }) =&gt; {
            format!("Movimento horizontal em x = {}", x)
        }
    }
}</code></pre>

<div class="mem-diagram"><pre>
 Anatomia de um braço avançado de `match`:

   EventoSensor::Temperatura( t @ 80..=120 ) if modo_alerta  =&gt;  acao(t),
   └───────────┬────────────┘ └┬┘ └───┬───┘  └──────┬─────┘      └───┬──┘
       Variante do Enum        │    Faixa     Match Guard         Corpo
                         Binding `@`
</pre></div>

<div class="callout warn">
<strong>Cuidado com o Coringa <code>_</code> em Enums do Seu Domínio!</strong> O padrão curinga <code>_ =&gt; ...</code> casa com "qualquer outra coisa" (sem mover o valor!). Ele é indispensável para inteiros (<code>i32</code>) ou strings (<code>&amp;str</code>), que têm bilhões de valores possíveis. Porém, ao fazer <code>match</code> em um <code>enum</code> de negócio seu, <strong>evite <code>_</code> quando puder listar todas as variantes</strong>: listar explicitamente faz o compilador avisar você sempre que uma nova variante for criada no futuro!
</div>

<h3>2. Ergonomia para Um Único Caso: <code>if let</code> e <code>while let</code></h3>
<p>Às vezes só nos importamos com <strong>um padrão específico</strong> e queremos ignorar o resto. Escrever um <code>match</code> de 4 linhas com <code>_ =&gt; ()</code> seria verboso demais. Para isso existe o <code>if let</code> (e seu irmão de loop, <code>while let</code>):</p>

<pre><code>let config_porta: Option&lt;u16&gt; = Some(8080);

// Em vez de um `match` completo com `_ =&gt; ()`:
if let Some(porta) = config_porta {
    println!("Subindo servidor na porta {}", porta);
}

// `while let` continua rodando enquanto o padrão casar!
let mut pilha = vec![10, 20, 30];
while let Some(topo) = pilha.pop() {
    println!("Desempilhou: {}", topo);
}</code></pre>

<h3>3. Retorno Antecipado Limpo (Guard Clauses): <code>let ... else</code></h3>
<p>Introduzido no Rust 1.65, o <code>let PADRAO = EXPRESSAO else { ... };</code> é uma das construções mais amadas do Rust moderno! Ele tenta extrair variáveis de um padrão diretamente no escopo atual e, caso o padrão <strong>não case</strong>, obriga o bloco <code>else</code> a divergir (sair da função com <code>return</code>, ou de um loop com <code>break</code> / <code>continue</code>):</p>

<pre><code>fn extrair_codigo_vip(cabecalho: Option&lt;&amp;str&gt;) -&gt; Option&lt;u32&gt; {
    // Sem pirâmide de `if let` aninhados! `texto` fica disponível no escopo externo!
    let Some(texto) = cabecalho else {
        return None;
    };

    let Some(numero_str) = texto.strip_prefix("VIP-") else {
        return None;
    };

    numero_str.parse::&lt;u32&gt;().ok()
}</code></pre>

<div class="callout tip">
<strong>Quando escolher cada ferramenta?</strong>
<ul>
    <li><strong><code>match</code>:</strong> 2 ou mais casos relevantes, ou quando você quer garantia de exaustividade ao tratar todas as variantes de um enum.</li>
    <li><strong><code>if let</code>:</strong> executar algo opcionalmente quando 1 único padrão ocorrer (sem precisar retornar cedo).</li>
    <li><strong><code>let ... else</code>:</strong> validar pré-condições no topo da função ("caminho feliz" reto na margem esquerda, retornando cedo no <code>else</code>!).</li>
</ul>
</div>

<table>
    <thead>
        <tr>
            <th>Sintaxe de Padrão</th>
            <th>Exemplo</th>
            <th>Significado</th>
        </tr>
    </thead>
    <tbody>
        <tr>
            <td>Alternativa (OU)</td>
            <td><code>200 | 201 | 204</code></td>
            <td>Casa se o valor for qualquer um dos listados.</td>
        </tr>
        <tr>
            <td>Intervalo Inclusivo</td>
            <td><code>'a'..='z'</code> ou <code>1..=10</code></td>
            <td>Casa com qualquer valor escalar dentro da faixa fechada.</td>
        </tr>
        <tr>
            <td>Binding <code>@</code></td>
            <td><code>idade @ 18..=64</code></td>
            <td>Testa o subpadrão à direita e vincula o valor à variável <code>idade</code>.</td>
        </tr>
        <tr>
            <td>Match Guard</td>
            <td><code>Some(x) if x % 2 == 0</code></td>
            <td>Só entra no braço se o padrão casar E a condição booleana for verdadeira.</td>
        </tr>
        <tr>
            <td>Ignorar parcial/total</td>
            <td><code>_</code> e <code>..</code></td>
            <td><code>_</code> ignora 1 valor (sem movê-lo!); <code>..</code> ignora os demais campos.</td>
        </tr>
    </tbody>
</table>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "match valor { ... }",
                meaning: "Expressão de casamento de padrões verificada pelo compilador para cobrir 100% dos casos possíveis.",
            },
            SyntaxItem {
                token: "n @ 1..=9",
                meaning: "Operador `@`: verifica se o valor está entre 1 e 9 (inclusive) e guarda esse número na variável `n`.",
            },
            SyntaxItem {
                token: "Some(x) if x > 0",
                meaning: "Match Guard: adiciona uma condição `if` arbitrária ao padrão antes de aceitar aquele braço.",
            },
            SyntaxItem {
                token: "if let Some(v) = opt { ... }",
                meaning: "Executa o bloco apenas se `opt` casar com o padrão `Some(v)`, ignorando os demais casos.",
            },
            SyntaxItem {
                token: "let Some(v) = opt else { return ...; };",
                meaning: "Desempacota `v` no escopo atual ou desvia imediatamente pelo bloco divergente `else`.",
            },
        ],
        tips: &[
            "Diferença sutil de Ownership: `let _x = minha_string;` MOVE `minha_string` para `_x`, enquanto `let _ = minha_string;` NÃO move nada — `_` sozinho descarta o binding sem tomar posse!",
            "Quando você faz `match &meu_enum` (passando uma referência ao `match`), as variáveis extraídas dentro dos padrões já vêm automaticamente como referências (`&String`, `&i32`) graças ao recurso 'Match Ergonomics' do Rust!",
            "A ordem dos braços do `match` importa! Rust testa de cima para baixo e executa o PRIMEIRO braço que casar. Se você colocar um caso genérico acima de um específico, o compilador emitirá o aviso `unreachable pattern`.",
            "Use `matches!(valor, Padrao1 | Padrao2)` (macro da std!) quando quiser apenas um `bool` dizendo se uma variável casa com um padrão, por exemplo: `let eh_digito = matches!(ch, '0'..='9');`.",
        ],
        qa: &[
            QaItem {
                question: "Por que o bloco `else` do `let ... else` dá erro se eu não colocar `return`, `break`, `continue` ou `panic!`?",
                answer: "Porque a variável declarada no `let Some(x) = ...` passa a existir nas linhas seguintes da função! Se o bloco `else` pudesse simplesmente terminar e continuar para a linha de baixo, `x` estaria não-inicializada. Exigir que o `else` divirja garante 100% que `x` sempre estará válida após o `;`.",
            },
            QaItem {
                question: "Posso usar variáveis dinâmicas como padrão direto no `match` (ex: `match x { esperado => ... }`)?",
                answer: "CUIDADO! Um identificador minúsculo como `esperado` em um padrão NÃO compara com a variável externa `esperado`: ele cria uma NOVA variável chamada `esperado` que casa com tudo (fazendo shadowing)! Para comparar com uma variável externa, use um Match Guard: `val if val == esperado => ...`.",
            },
            QaItem {
                question: "É possível fazer pattern matching diretamente nos parâmetros de uma função ou no `let` comum?",
                answer: "Sim, desde que o padrão seja 'irrefutável' (sempre case, como structs e tuplas)! Exemplo: `fn distancia((x1, y1): (f64, f64), (x2, y2): (f64, f64)) -> f64` ou `let Ponto { x, y } = meu_ponto;`.",
            },
        ],
        quiz: Quiz {
            question: "O que acontece ao escrever `let limite = 10; match 5 { limite => println!(\"A\"), _ => println!(\"B\") }`?",
            options: &[
                "Imprime \"B\", porque 5 é diferente de `limite` (10).",
                "Imprime \"A\" (com um aviso de compilação), porque `limite` no padrão cria uma nova variável que casa com qualquer inteiro (5), sombreando a variável externa `limite`!",
                "Erro de compilação: não é permitido usar nomes de variáveis dentro de `match`.",
                "Imprime \"A\" somente se `limite` for declarada como `const`.",
            ],
            correct_index: 1,
            explanation: "Em padrões do `match`, um identificador simples (`limite`) é sempre um novo binding de variável irrefutável que captura o valor testado (`5`)! O compilador inclusive avisa que `_` ficou inalcançável. Para comparar com uma variável existente, usa-se `n if n == limite => ...` (ou declara-se `const LIMITE: i32 = 10;`).",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Classificador de Respostas HTTP com Pattern Matching Avançado</h4>
<p>Vamos construir um analisador expressivo de respostas HTTP usando <code>let ... else</code>, <code>match</code>, binding <code>@</code> e <em>Match Guards</em>:</p>
<ol>
    <li>Temos o enum <code>RespostaHttp</code> com as variantes:
        <ul>
            <li><code>Sucesso { status: u16, bytes: usize }</code></li>
            <li><code>Redirecionamento(String)</code></li>
            <li><code>Erro { status: u16, mensagem: String }</code></li>
        </ul>
    </li>
    <li>Implemente <code>classificar(resp: Option&lt;&amp;RespostaHttp&gt;) -&gt; String</code>:
        <ul>
            <li>Primeiro, use <strong><code>let Some(r) = resp else { ... };</code></strong> para retornar <code>String::from("Sem resposta")</code> caso seja <code>None</code>.</li>
            <li>Depois, faça um <code>match r</code> exaustivo:
                <ul>
                    <li><code>RespostaHttp::Sucesso { status: 204, .. }</code> (ou quando <code>bytes == 0</code> usando guard/padrão): retorne <code>"Vazio (204/0B)"</code> se <code>status == 204 || *bytes == 0</code>! (Dica: um Match Guard <code>RespostaHttp::Sucesso { status, bytes } if *status == 204 || *bytes == 0 =&gt; ...</code> resolve ambos de uma vez!)</li>
                    <li><code>RespostaHttp::Sucesso { status: s @ 200..=299, bytes }</code>: retorne <code>format!("OK {} ({}B)", s, bytes)</code>.</li>
                    <li><code>RespostaHttp::Sucesso { status, .. }</code>: retorne <code>format!("Status atípico {}", status)</code>.</li>
                    <li><code>RespostaHttp::Redirecionamento(url)</code>: retorne <code>format!("Ir para {}", url)</code>.</li>
                    <li><code>RespostaHttp::Erro { status: s @ 400..=499, mensagem }</code>: retorne <code>format!("Erro cliente {}: {}", s, mensagem)</code>.</li>
                    <li><code>RespostaHttp::Erro { status, mensagem }</code>: retorne <code>format!("Erro servidor {}: {}", status, mensagem)</code>.</li>
                </ul>
            </li>
        </ul>
    </li>
    <li>No <code>main</code>, teste e imprima os resultados para <code>Sucesso { status: 200, bytes: 1024 }</code>, <code>Erro { status: 404, mensagem: "Não achado" }</code> e <code>None</code> conforme o código inicial.</li>
</ol>
"###,
        starter_code: r###"#[derive(Debug, Clone, PartialEq)]
pub enum RespostaHttp {
    Sucesso { status: u16, bytes: usize },
    Redirecionamento(String),
    Erro { status: u16, mensagem: String },
}

pub fn classificar(resp: Option<&RespostaHttp>) -> String {
    // 1. Use `let Some(r) = resp else { ... };`
    // 2. Use `match r` com guard (`if ...`) e binding `@` para intervalos!
    todo!()
}

fn main() {
    let r1 = RespostaHttp::Sucesso {
        status: 200,
        bytes: 1024,
    };
    let r2 = RespostaHttp::Erro {
        status: 404,
        mensagem: String::from("Não achado"),
    };

    println!("{}", classificar(Some(&r1)));
    println!("{}", classificar(Some(&r2)));
    println!("{}", classificar(None));
}
"###,
        test_harness: r###"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_todos_os_padroes_http() {
        assert_eq!(classificar(None), "Sem resposta");

        let vazio_204 = RespostaHttp::Sucesso { status: 204, bytes: 50 };
        let vazio_0b = RespostaHttp::Sucesso { status: 200, bytes: 0 };
        assert_eq!(classificar(Some(&vazio_204)), "Vazio (204/0B)");
        assert_eq!(classificar(Some(&vazio_0b)), "Vazio (204/0B)");

        let ok = RespostaHttp::Sucesso { status: 201, bytes: 512 };
        assert_eq!(classificar(Some(&ok)), "OK 201 (512B)");

        let redir = RespostaHttp::Redirecionamento(String::from("/login"));
        assert_eq!(classificar(Some(&redir)), "Ir para /login");

        let e404 = RespostaHttp::Erro {
            status: 403,
            mensagem: String::from("Proibido"),
        };
        assert_eq!(classificar(Some(&e404)), "Erro cliente 403: Proibido");

        let e500 = RespostaHttp::Erro {
            status: 502,
            mensagem: String::from("Bad Gateway"),
        };
        assert_eq!(classificar(Some(&e500)), "Erro servidor 502: Bad Gateway");
    }
}
"###,
        expected_stdout: &[
            "OK 200 (1024B)",
            "Erro cliente 404: Não achado",
            "Sem resposta",
        ],
        required_patterns: &["else", "match ", "@"],
        forbidden_patterns: &["todo!()", "unimplemented!()", ".unwrap()"],
        hints: &[
            "Comece `classificar` com: `let Some(r) = resp else { return String::from(\"Sem resposta\"); };`.",
            "No primeiro braço do `match r`, use o guard: `RespostaHttp::Sucesso { status, bytes } if *status == 204 || *bytes == 0 => String::from(\"Vazio (204/0B)\"),`.",
            "Para capturar o código dentro de uma faixa, escreva `status: s @ 200..=299` (em `Sucesso`) e `status: s @ 400..=499` (em `Erro`).",
        ],
        solution_code: r###"#[derive(Debug, Clone, PartialEq)]
pub enum RespostaHttp {
    Sucesso { status: u16, bytes: usize },
    Redirecionamento(String),
    Erro { status: u16, mensagem: String },
}

pub fn classificar(resp: Option<&RespostaHttp>) -> String {
    let Some(r) = resp else {
        return String::from("Sem resposta");
    };

    match r {
        RespostaHttp::Sucesso { status, bytes } if *status == 204 || *bytes == 0 => {
            String::from("Vazio (204/0B)")
        }
        RespostaHttp::Sucesso {
            status: s @ 200..=299,
            bytes,
        } => format!("OK {} ({}B)", s, bytes),
        RespostaHttp::Sucesso { status, .. } => format!("Status atípico {}", status),
        RespostaHttp::Redirecionamento(url) => format!("Ir para {}", url),
        RespostaHttp::Erro {
            status: s @ 400..=499,
            mensagem,
        } => format!("Erro cliente {}: {}", s, mensagem),
        RespostaHttp::Erro { status, mensagem } => {
            format!("Erro servidor {}: {}", status, mensagem)
        }
    }
}

fn main() {
    let r1 = RespostaHttp::Sucesso {
        status: 200,
        bytes: 1024,
    };
    let r2 = RespostaHttp::Erro {
        status: 404,
        mensagem: String::from("Não achado"),
    };

    println!("{}", classificar(Some(&r1)));
    println!("{}", classificar(Some(&r2)));
    println!("{}", classificar(None));
}
"###,
        solution_explanation: "Combinamos três técnicas idiomáticas do Rust moderno: `let Some(r) = resp else { ... }` elimina um nível inteiro de indentação logo na entrada; o Match Guard `if *status == 204 || *bytes == 0` filtra respostas vazias antes do intervalo geral; e o operador `@` (`s @ 200..=299` e `s @ 400..=499`) valida a faixa de status HTTP e captura o número exato ao mesmo tempo, sem nenhum `_` ocultando variantes do enum!",
        related_project_id: None,
    },
];
