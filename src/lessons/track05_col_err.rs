use crate::models::{Lesson, QaItem, Quiz, SyntaxItem};

pub const LESSONS: &[Lesson] = &[
    // =========================================================================
    // AULA 17 — VEC<T> E STRING UTF-8
    // =========================================================================
    Lesson {
        id: "17-vec-string-utf8",
        number: 17,
        track_number: 5,
        track_title: "Trilha 5: Coleções Dinâmicas e Tratamento Profissional de Erros",
        title: "Vetores Dinâmicos (Vec<T>) e Strings UTF-8 Reais",
        subtitle: "Capacidade vs Tamanho no Heap, Acesso Seguro com .get() e os Segredos do UTF-8 em String",
        level: "Intermediário",
        estimated_minutes: 35,
        theory_html: r###"
<h3>Coleções no Heap: Crescendo em Tempo de Execução</h3>
<p>Arrays fixos como <code>[i32; 4]</code> vivem na Stack e precisam ter seu tamanho conhecido em tempo de compilação. Na vida real — lendo linhas de um arquivo, recebendo JSON da rede ou digitando texto — usamos <strong>coleções alocadas no Heap</strong>, começando pelas duas estrelas absolutas de Rust: <code>Vec&lt;T&gt;</code> e <code>String</code>.</p>

<h3>1. <code>Vec&lt;T&gt;</code>: Anatomia, Capacidade vs Tamanho e Borrow Checker</h3>
<p>Um <code>Vec&lt;T&gt;</code> (vetor contíguo dinâmico) é representado na Stack por apenas <strong>3 palavras de máquina</strong> (24 bytes em 64-bits): um ponteiro para o buffer no Heap, o <strong>tamanho atual (<code>len</code>)</strong> e a <strong>capacidade reservada (<code>capacity</code>)</strong>.</p>

<div class="mem-diagram"><pre>
 Stack (`v: Vec&lt;i32&gt;`)              Heap (bloco contíguo de `i32`)
 +-----------+-----+-----+          +----+----+----+----+
 | ptr       | len | cap | -------&gt; | 10 | 20 | 30 | ?? |
 | 0x7f80... |  3  |  4  |          +----+----+----+----+
 +-----------+-----+-----+            [0]  [1]  [2]  (livre)
</pre></div>

<p>Enquanto <code>len &lt; capacity</code>, chamar <code>v.push(item)</code> custa <strong>O(1)</strong> instantâneo, sem pedir memória ao sistema operacional! Quando <code>len == capacity</code>, o <code>Vec</code> aloca um novo bloco maior (geralmente dobrando a capacidade), copia os elementos e libera o bloco antigo automaticamente.</p>

<pre><code>fn main() {
    // Pré-alocar quando sabemos o tamanho aproximado evita realocações!
    let mut notas: Vec&lt;i32&gt; = Vec::with_capacity(4);
    notas.push(85);
    notas.push(92);
    notas.push(78);

    // Ou usando a macro ergonômica `vec![]`:
    let mut fila = vec![10, 20, 30];
    let ultimo: Option&lt;i32&gt; = fila.pop(); // Some(30)

    // DUAS FORMAS DE ACESSAR ÍNDICES:
    let direto = notas[0];         // 85 (CUIDADO: notas[99] causa PANIC!)
    let seguro = notas.get(99);    // None (SEGURO: retorna Option&lt;&amp;i32&gt;!)

    println!("Direto: {}, Seguro: {:?}, Pop: {:?}", direto, seguro, ultimo);

    // Iterando sem mover (emprestando com `&amp;` ou `&amp;mut`):
    for n in &amp;mut notas {
        *n += 5; // Desreferencia com `*` para somar 5 no lugar
    }
}</code></pre>

<div class="callout warn">
<strong>Por que não posso fazer <code>v.push(...)</code> enquanto guardo <code>let primeiro = &amp;v[0];</code>?</strong>
Imagine que <code>v</code> atingiu sua capacidade máxima! O <code>v.push(...)</code> realocaria o vetor em outro endereço do Heap e liberaria o bloco antigo, deixando <code>primeiro</code> apontando para memória destruída (<em>dangling pointer</em> — um bug clássico e mortal em C++!). O <em>Borrow Checker</em> do Rust impede isso em tempo de compilação!
</div>

<h3>2. <code>String</code>: Um <code>Vec&lt;u8&gt;</code> com Garantia UTF-8</h3>
<p>Por baixo dos panos, uma <code>String</code> em Rust é literalmente uma struct envolvendo um <code>Vec&lt;u8&gt;</code> com uma invariante sagrada: <strong>seus bytes são SEMPRE UTF-8 válido</strong>!</p>
<p>Em UTF-8, um caractere pode ocupar de <strong>1 a 4 bytes</strong>:</p>
<ul>
    <li>Letras ASCII (<code>'A'</code>, <code>'7'</code>): <strong>1 byte</strong>.</li>
    <li>Letras acentuadas (<code>'ã'</code>, <code>'é'</code>, <code>'ç'</code>): <strong>2 bytes</strong>.</li>
    <li>Ideogramas CJK (<code>'錆'</code> — "ferrugem" em japonês): <strong>3 bytes</strong>.</li>
    <li>Emojis (<code>'🦀'</code> — o mascote Ferris!): <strong>4 bytes</strong>.</li>
</ul>

<h4>Por que <code>minha_string[0]</code> NÃO compila em Rust?!</h4>
<p>Porque <code>s.len()</code> retorna a quantidade de <strong>bytes</strong>, não de letras! Na palavra <code>"🦀Rust"</code> (8 bytes no total, 5 caracteres Unicode), o byte <code>0</code> é apenas <code>0xF0</code> — um quarto de um caranguejo inválido sozinho! Além disso, encontrar o N-ésimo caractere UTF-8 exige varrer desde o início em tempo <strong>O(N)</strong>, e Rust jamais esconde uma operação O(N) atrás do operador <code>[]</code> (que promete O(1)).</p>

<pre><code>fn main() {
    let s = String::from("Olá 🦀");
    println!("Bytes (.len()): {}", s.len());               // 9 bytes! ('á'=2, '🦀'=4)
    println!("Caracteres: {}", s.chars().count());         // 5 valores escalares Unicode!

    // Iterando sobre `char` (Unicode Scalar Values de 4 bytes cada):
    for c in s.chars() {
        print!("[{}] ", c); // [O] [l] [á] [ ] [🦀]
    }
    println!();

    // Pegando o N-ésimo caractere explicitamente com `.chars().nth(i)`:
    let emoji: Option&lt;char&gt; = s.chars().nth(4); // Some('🦀')

    // Concatenando Strings:
    // 1. `push_str(&amp;str)` e `push(char)` mutam no lugar (rápido, zero cópias extras!):
    let mut msg = String::from("Rust");
    msg.push(' ');
    msg.push_str("Brasil");

    // 2. `format!` monta uma nova String sem mover/consumir nenhum dos argumentos!
    let completa = format!("{} - {}", s, msg);
    println!("{} | {:?}", completa, emoji);
}</code></pre>

<div class="callout tip">
<strong>Cuidado ao Fatiar Strings (<code>&amp;s[inicio..fim]</code>):</strong> Fatiar uma string por índices de byte só funciona se <code>inicio</code> e <code>fim</code> caírem exatamente na fronteira de um caractere UTF-8; cortar no meio dos 4 bytes de <code>'🦀'</code> causa <code>panic!</code>. Prefira métodos seguros como <code>.chars()</code>, <code>.split_whitespace()</code>, <code>.lines()</code>, <code>.strip_prefix()</code> e <code>.get(0..3)</code> (que retorna <code>None</code> em vez de entrar em pânico se cortar um caractere ao meio!).
</div>

<table>
    <thead>
        <tr>
            <th>Operação</th>
            <th>Em <code>Vec&lt;T&gt;</code></th>
            <th>Em <code>String</code></th>
        </tr>
    </thead>
    <tbody>
        <tr>
            <td>Criar com capacidade</td>
            <td><code>Vec::with_capacity(n)</code></td>
            <td><code>String::with_capacity(bytes)</code></td>
        </tr>
        <tr>
            <td>Adicionar ao final</td>
            <td><code>v.push(valor)</code> / <code>v.extend(iter)</code></td>
            <td><code>s.push(ch)</code> / <code>s.push_str("txt")</code></td>
        </tr>
        <tr>
            <td>Acesso seguro sem panic</td>
            <td><code>v.get(idx)</code> &rarr; <code>Option&lt;&amp;T&gt;</code></td>
            <td><code>s.chars().nth(idx)</code> &rarr; <code>Option&lt;char&gt;</code></td>
        </tr>
        <tr>
            <td>Emprestar como fatia (slice)</td>
            <td><code>&amp;v</code> ou <code>v.as_slice()</code> &rarr; <code>&amp;[T]</code></td>
            <td><code>&amp;s</code> ou <code>s.as_str()</code> &rarr; <code>&amp;str</code></td>
        </tr>
    </tbody>
</table>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "vec![1, 2, 3]",
                meaning: "Macro da biblioteca padrão que aloca um `Vec<T>` no Heap já inicializado com os elementos fornecidos.",
            },
            SyntaxItem {
                token: "Vec::with_capacity(100)",
                meaning: "Aloca espaço prévio para 100 elementos (`len = 0`, `capacity = 100`), evitando realocações durante `push`.",
            },
            SyntaxItem {
                token: "vetor.get(indice)",
                meaning: "Retorna `Some(&elemento)` se o índice existir ou `None` se estiver fora dos limites (nunca dá `panic!`).",
            },
            SyntaxItem {
                token: "texto.chars()",
                meaning: "Retorna um iterador que decodifica os bytes UTF-8 da string em valores `char` Unicode individuais.",
            },
            SyntaxItem {
                token: "texto.bytes()",
                meaning: "Retorna um iterador sobre cada byte bruto (`u8`) que compõe a string UTF-8.",
            },
        ],
        tips: &[
            "Ao escrever funções que apenas leem coleções, receba `&[T]` em vez de `&Vec<T>` e `&str` em vez de `&String`: assim sua função aceita tanto vetores/strings do Heap quanto arrays fixos e literais estáticos!",
            "O operador `+` em strings (`s1 + &s2`) MOVE `s1` (porque chama `fn add(self, rhs: &str) -> String` para reaproveitar o buffer de `s1`!). Quando quiser combinar várias strings sem perder a posse delas, `format!(\"{}{}\", s1, s2)` é muito mais legível.",
            "`v.clear()` zera o `len` do `Vec` (destruindo os elementos), mas MANTÉM a `capacity` alocada no Heap! Isso é excelente para reutilizar buffers dentro de loops de alta performance.",
            "Para remover elementos filtrando uma condição no próprio vetor sem alocar outro, use `v.retain(|x| *x > 0);`!",
        ],
        qa: &[
            QaItem {
                question: "Qual a diferença entre `s.len()` e `s.chars().count()` em uma `String`?",
                answer: "`s.len()` é O(1) instantâneo e retorna quantos BYTES UTF-8 a string ocupa na memória. `s.chars().count()` é O(N) porque percorre a string decodificando cada sequência UTF-8 para contar quantos pontos de código Unicode (`char`) existem. Em `\"ação\"`, `len()` é 6 (pois `ç` e `ã` ocupam 2 bytes cada), mas `chars().count()` é 4!",
            },
            QaItem {
                question: "Como guardar tipos diferentes dentro do mesmo `Vec` se `Vec<T>` exige um único tipo `T`?",
                answer: "A forma mais idiomática e rápida em Rust (quando você conhece as variantes possíveis) é criar um `enum Celula { Inteiro(i64), Texto(String), Decimal(f64) }` e usar `Vec<Celula>`! Tudo fica contíguo no mesmo bloco do Heap, sem indireções extras!",
            },
            QaItem {
                question: "O que acontece com a memória no Heap quando um `Vec<T>` ou `String` sai de escopo?",
                answer: "Assim que a variável sai de escopo (`}`), o trait `Drop` é executado deterministicamente: primeiro cada elemento interno do `Vec` é destruído, e em seguida o buffer do Heap é liberado na hora — sem Garbage Collector e sem vazamento de memória!",
            },
        ],
        quiz: Quiz {
            question: "Considere `let palavra = String::from(\"ação\");`. Qual será o valor da tupla `(palavra.len(), palavra.chars().count())`?",
            options: &[
                "(4, 4), pois `String` em Rust armazena cada caractere com tamanho fixo de 1 byte.",
                "(16, 4), pois cada `char` em Rust tem sempre 4 bytes dentro de `String`.",
                "(6, 4), pois em UTF-8 `'a'` e `'o'` ocupam 1 byte cada, enquanto `'ç'` e `'ã'` ocupam 2 bytes cada (1 + 2 + 2 + 1 = 6 bytes para 4 caracteres).",
                "O código não compila porque `len()` não existe em `String` devido ao UTF-8.",
            ],
            correct_index: 2,
            explanation: "Em memória, `String` usa UTF-8 compacto: `'a'` (1B) + `'ç'` (2B) + `'ã'` (2B) + `'o'` (1B) = 6 bytes (`len() == 6`), que decodificados por `.chars().count()` correspondem a 4 caracteres Unicode!",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Inspetor UTF-8 e Janela Segura de Vetor</h4>
<p>Vamos praticar manipulação segura de <code>Vec&lt;i32&gt;</code> (sem pânico por índice inválido!) e análise real de strings UTF-8 com acentos e emojis:</p>
<ol>
    <li>Implemente <code>soma_vizinhos_segura(dados: &amp;[i32], indice: usize) -&gt; Option&lt;i32&gt;</code>:
        <ul>
            <li>Use <code>dados.get(indice)</code> para buscar o elemento central. Se não existir (<code>None</code>), retorne <code>None</code>!</li>
            <li>Se existir, some o valor central com o vizinho anterior (se <code>indice &gt; 0</code>, pegue <code>dados.get(indice - 1)</code> ou <code>0</code>) e o vizinho seguinte (<code>dados.get(indice + 1)</code>, usando <code>0</code> se estiver na borda direita). Retorne <code>Some(soma)</code>.</li>
        </ul>
    </li>
    <li>Implemente <code>resumo_utf8(texto: &amp;str) -&gt; String</code>:
        <ul>
            <li>Calcule <code>bytes</code> com <code>texto.len()</code> e <code>caracteres</code> com <code>texto.chars().count()</code>.</li>
            <li>Construa uma nova <code>String</code> chamada <code>inverso</code> contendo os caracteres de <code>texto</code> na ordem inversa (dica: percorra <code>for ch in texto.chars().rev()</code> dando <code>inverso.push(ch)</code>, ou use <code>.collect::&lt;String&gt;()</code>!).</li>
            <li>Retorne <code>format!("chars={} | bytes={} | rev={}", caracteres, bytes, inverso)</code>.</li>
        </ul>
    </li>
    <li>No <code>main</code>, execute sobre o vetor <code>vec![10, 20, 30]</code> e a string <code>"Café 🦀"</code> imprimindo:<br>
    <code>Vizinhos(0): Some(30), Vizinhos(1): Some(60), Vizinhos(9): None</code><br>
    <code>chars=6 | bytes=10 | rev=🦀 éfaC</code></li>
</ol>
"###,
        starter_code: r###"pub fn soma_vizinhos_segura(dados: &[i32], indice: usize) -> Option<i32> {
    // Use `.get(...)` para nunca causar panic por índice fora dos limites!
    todo!()
}

pub fn resumo_utf8(texto: &str) -> String {
    // Conte caracteres Unicode (.chars()), bytes (.len()) e inverta os caracteres!
    todo!()
}

fn main() {
    let numeros = vec![10, 20, 30];
    println!(
        "Vizinhos(0): {:?}, Vizinhos(1): {:?}, Vizinhos(9): {:?}",
        soma_vizinhos_segura(&numeros, 0),
        soma_vizinhos_segura(&numeros, 1),
        soma_vizinhos_segura(&numeros, 9)
    );
    println!("{}", resumo_utf8("Café 🦀"));
}
"###,
        test_harness: r###"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_soma_vizinhos_bordas_e_fora() {
        let v = vec![5, 10, 20, 40];
        assert_eq!(soma_vizinhos_segura(&v, 0), Some(15)); // 5 + 10
        assert_eq!(soma_vizinhos_segura(&v, 2), Some(70)); // 10 + 20 + 40
        assert_eq!(soma_vizinhos_segura(&v, 3), Some(60)); // 20 + 40
        assert_eq!(soma_vizinhos_segura(&v, 4), None);
        assert_eq!(soma_vizinhos_segura(&[], 0), None);
    }

    #[test]
    fn testa_resumo_utf8_multibyte() {
        assert_eq!(resumo_utf8("Rust"), "chars=4 | bytes=4 | rev=tsuR");
        assert_eq!(resumo_utf8("ação"), "chars=4 | bytes=6 | rev=oãça");
        assert_eq!(resumo_utf8("Café 🦀"), "chars=6 | bytes=10 | rev=🦀 éfaC");
    }
}
"###,
        expected_stdout: &[
            "Vizinhos(0): Some(30), Vizinhos(1): Some(60), Vizinhos(9): None",
            "chars=6 | bytes=10 | rev=🦀 éfaC",
        ],
        required_patterns: &[".get(", ".chars()"],
        forbidden_patterns: &["todo!()", "unimplemented!()", ".unwrap()"],
        hints: &[
            "Em `soma_vizinhos_segura`, use `let Some(&centro) = dados.get(indice) else { return None; };`.",
            "Para o vizinho esquerdo sem underflow em `usize`: `let esq = if indice > 0 { dados.get(indice - 1).copied().unwrap_or(0) } else { 0 };` e para o direito: `let dir = dados.get(indice + 1).copied().unwrap_or(0);`.",
            "Em `resumo_utf8`, `let inverso: String = texto.chars().rev().collect();` (ou um loop com `inverso.push(c)`) inverte perfeitamente acentos e emojis sem quebrar nenhum byte UTF-8!",
        ],
        solution_code: r###"pub fn soma_vizinhos_segura(dados: &[i32], indice: usize) -> Option<i32> {
    let Some(&centro) = dados.get(indice) else {
        return None;
    };

    let esquerda = if indice > 0 {
        dados.get(indice - 1).copied().unwrap_or(0)
    } else {
        0
    };
    let direita = dados.get(indice + 1).copied().unwrap_or(0);

    Some(esquerda + centro + direita)
}

pub fn resumo_utf8(texto: &str) -> String {
    let bytes = texto.len();
    let caracteres = texto.chars().count();
    let mut inverso = String::with_capacity(bytes);
    for ch in texto.chars().rev() {
        inverso.push(ch);
    }
    format!("chars={} | bytes={} | rev={}", caracteres, bytes, inverso)
}

fn main() {
    let numeros = vec![10, 20, 30];
    println!(
        "Vizinhos(0): {:?}, Vizinhos(1): {:?}, Vizinhos(9): {:?}",
        soma_vizinhos_segura(&numeros, 0),
        soma_vizinhos_segura(&numeros, 1),
        soma_vizinhos_segura(&numeros, 9)
    );
    println!("{}", resumo_utf8("Café 🦀"));
}
"###,
        solution_explanation: "Usamos `.get()` em `soma_vizinhos_segura` para tratar bordas e índices inexistentes sem risco de `panic!`, inclusive cuidando para não subtrair `indice - 1` quando `indice == 0` (o que causaria underflow em `usize`). Em `resumo_utf8`, pré-alocamos `String::with_capacity(bytes)` (já que a string invertida ocupa exatamente a mesma quantidade de bytes UTF-8!) e iteramos sobre `texto.chars().rev()`, preservando intactos tanto o `'é'` (2 bytes) quanto o `'🦀'` (4 bytes).",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 18 — HASHMAP, BTREEMAP, HASHSET E ENTRY API
    // =========================================================================
    Lesson {
        id: "18-hashmap-colecoes",
        number: 18,
        track_number: 5,
        track_title: "Trilha 5: Coleções Dinâmicas e Tratamento Profissional de Erros",
        title: "Mapas e Conjuntos: HashMap, BTreeMap, HashSet e a Entry API",
        subtitle: "Buscas em O(1), Ownership das Chaves e Atualizações Atômicas com .entry().or_insert()",
        level: "Intermediário",
        estimated_minutes: 35,
        theory_html: r###"
<h3>Associando Chaves a Valores com <code>std::collections</code></h3>
<p>Diferente de <code>Vec&lt;T&gt;</code> e <code>String</code>, as demais coleções da biblioteca padrão moram no módulo <code>std::collections</code> e precisam de um <code>use</code> no topo do arquivo. As três mais utilizadas no dia a dia são:</p>
<ul>
    <li><strong><code>HashMap&lt;K, V&gt;</code>:</strong> Dicionário baseado em tabela hash (algoritmo SwissTable ultrarrápido e resistente a ataques HashDoS!). Busca, inserção e remoção em <strong>O(1) médio</strong>, mas <strong>sem ordem garantida</strong>.</li>
    <li><strong><code>BTreeMap&lt;K, V&gt;</code>:</strong> Mapa baseado em Árvore B que mantém as chaves <strong>sempre ordenadas</strong>! Busca e inserção em <strong>O(log N)</strong>, ideal para relatórios ordenados e buscas por faixa de chaves (<code>.range(a..=b)</code>).</li>
    <li><strong><code>HashSet&lt;T&gt;</code> (e <code>BTreeSet&lt;T&gt;</code>):</strong> Conjunto matemático de elementos <strong>únicos</strong> sem duplicatas, com operações de união, interseção e diferença!</li>
</ul>

<h3>1. Operações Fundamentais e Ownership no <code>HashMap</code></h3>
<p>Ao inserir <code>mapa.insert(chave, valor)</code>, preste muita atenção ao <strong>Ownership</strong>: tipos que não implementam <code>Copy</code> (como <code>String</code>) são <strong>movidos para dentro do mapa</strong>!</p>

<pre><code>use std::collections::HashMap;

fn main() {
    let mut estoques: HashMap&lt;String, u32&gt; = HashMap::new();

    let item = String::from("SSD 1TB");
    estoques.insert(item, 15);
    // `item` foi MOVIDA para dentro do HashMap e não pode mais ser usada fora!

    // Buscando valores: `.get(&amp;chave)` aceita `&amp;str` mesmo quando a chave é `String`!
    // Ele retorna `Option&lt;&amp;V&gt;` (ex: `Option&lt;&amp;u32&gt;`).
    if let Some(&amp;qtd) = estoques.get("SSD 1TB") {
        println!("Temos {} unidades!", qtd);
    }

    // Sobrescrevendo: um segundo `.insert` com a mesma chave substitui o valor
    // e devolve o valor antigo em um `Option&lt;V&gt;`!
    let antigo = estoques.insert(String::from("SSD 1TB"), 20); // Some(15)
    println!("Estoque antigo era: {:?}", antigo);
}</code></pre>

<div class="callout info">
<strong>Por que <code>estoques.get("SSD 1TB")</code> funciona com <code>&amp;str</code> se a chave do mapa é <code>String</code>?</strong>
Graças ao trait <code>Borrow</code> da biblioteca padrão! Você não precisa alocar uma <code>String::from("SSD 1TB")</code> descartável no Heap só para consultar ou remover (<code>.remove("SSD 1TB")</code>) uma chave existente!
</div>

<h3>2. A Jóia Idiomática do Rust: A <code>Entry API</code></h3>
<p>Um padrão comuníssimo em programação é: <em>"Se a chave não existir no mapa, insira um valor inicial; se já existir, atualize o valor atual"</em>. Em muitas linguagens você faz duas buscas na tabela hash (um <code>containsKey</code>/<code>get</code> seguido de um <code>put</code>). Em Rust, o método <code>.entry(chave)</code> calcula o hash <strong>uma única vez</strong> e devolve uma visão inteligente do slot (ocupado ou vago)!</p>

<div class="mem-diagram"><pre>
  mapa.entry(chave)  ──(1 único cálculo de hash!)──&gt;  enum Entry&lt;K, V&gt;
                                                      ├── Occupied(slot) -&gt; aponta pro valor existente
                                                      └── Vacant(slot)   -&gt; pronto pra inserir no buraco!
</pre></div>

<pre><code>use std::collections::HashMap;

fn contar_palavras(frase: &amp;str) -&gt; HashMap&lt;String, usize&gt; {
    let mut placar = HashMap::new();

    for palavra in frase.split_whitespace() {
        // `.or_insert(0)` devolve `&amp;mut usize` apontando diretamente para o valor dentro do mapa!
        let contador: &amp;mut usize = placar.entry(palavra.to_lowercase()).or_insert(0);
        *contador += 1; // Incrementa diretamente na memória do HashMap!
    }

    placar
}

fn main() {
    let contagem = contar_palavras("Rust é rápido e Rust é seguro");
    println!("Vezes que 'rust' apareceu: {:?}", contagem.get("rust")); // Some(2)
}</code></pre>

<div class="callout tip">
<strong>Variações Poderosas da Entry API:</strong>
<ul>
    <li><code>.entry(k).or_insert(padrao)</code>: insere <code>padrao</code> se não existir e retorna <code>&amp;mut V</code>.</li>
    <li><code>.entry(k).or_insert_with(|| criar_caro())</code>: só executa a função/alocação caso a chave realmente ainda não exista!</li>
    <li><code>.entry(k).or_default()</code>: insere o valor padrão do tipo (<code>0</code> para números, <code>Vec::new()</code> para vetores!) — perfeito para agrupar listas por categoria: <code>grupos.entry(cat).or_default().push(item);</code>!</li>
    <li><code>.entry(k).and_modify(|v| *v += 10).or_insert(10)</code>: altera se já existir, ou inicia com valor específico se for novo!</li>
</ul>
</div>

<h3>3. Conjuntos Únicos com <code>HashSet&lt;T&gt;</code> e Ordenação com <code>BTreeMap</code></h3>
<p>Um <code>HashSet&lt;T&gt;</code> é internamente um <code>HashMap&lt;T, ()&gt;</code> (onde o valor é o tipo unitário de 0 bytes!). Ele elimina duplicatas em O(1) e oferece teoria dos conjuntos pronta:</p>

<pre><code>use std::collections::{BTreeMap, HashSet};

fn main() {
    let mut tags_post1 = HashSet::from(["rust", "backend", "cli"]);
    let tags_post2 = HashSet::from(["rust", "wasm", "frontend"]);

    // `.insert` em HashSet retorna `true` se era inédito, `false` se já existia!
    let era_novo = tags_post1.insert("rust"); // false!

    let em_comum: Vec&lt;&amp;&amp;str&gt; = tags_post1.intersection(&amp;tags_post2).collect();
    println!("Novo? {} | Em comum: {:?}", era_novo, em_comum);

    // Precisa iterar sempre em ordem alfabética/numérica determinística? Use BTreeMap!
    let mut ranking = BTreeMap::new();
    ranking.insert("Zeca", 80);
    ranking.insert("Ana", 95);
    ranking.insert("Beto", 90);
    for (nome, nota) in &amp;ranking {
        // Sempre imprimirá na ordem: Ana, Beto, Zeca!
        println!("{}: {}", nome, nota);
    }
}</code></pre>

<table>
    <thead>
        <tr>
            <th>Coleção</th>
            <th>Requisitos da Chave <code>K</code></th>
            <th>Complexidade</th>
            <th>Ordem de Iteração</th>
        </tr>
    </thead>
    <tbody>
        <tr>
            <td><code>HashMap&lt;K, V&gt;</code></td>
            <td><code>Eq + Hash</code> (ex: inteiros, <code>String</code>, <code>bool</code>; NÃO <code>f64</code>!)</td>
            <td>O(1) médio</td>
            <td>Arbitrária (aleatorizada por execução!)</td>
        </tr>
        <tr>
            <td><code>BTreeMap&lt;K, V&gt;</code></td>
            <td><code>Ord</code> (ordenação total)</td>
            <td>O(log N)</td>
            <td>Sempre ordenada pela chave <code>K</code></td>
        </tr>
        <tr>
            <td><code>HashSet&lt;T&gt;</code></td>
            <td><code>Eq + Hash</code></td>
            <td>O(1) médio</td>
            <td>Arbitrária, sem elementos repetidos</td>
        </tr>
    </tbody>
</table>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "use std::collections::{HashMap, HashSet};",
                meaning: "Importa múltiplas coleções do módulo padrão `std::collections` em uma única linha.",
            },
            SyntaxItem {
                token: "mapa.insert(chave, valor)",
                meaning: "Move `chave` e `valor` para o mapa, retornando `Some(valor_antigo)` se a chave já existia ou `None`.",
            },
            SyntaxItem {
                token: "mapa.entry(chave).or_insert(0)",
                meaning: "Busca o slot da chave uma única vez, inicializando com `0` caso vago e devolvendo `&mut V` para edição direta.",
            },
            SyntaxItem {
                token: "*contador += 1",
                meaning: "O operador `*` desreferencia `&mut V` retornado por `or_insert`, alterando o valor armazenado dentro do mapa.",
            },
            SyntaxItem {
                token: "conjunto.insert(item)",
                meaning: "Em `HashSet`, insere o elemento caso não exista e retorna `bool` (`true` = inédito, `false` = duplicado).",
            },
        ],
        tips: &[
            "NUNCA confie na ordem de iteração de um `HashMap` ou `HashSet` (especialmente em testes que comparam strings de saída!): o Rust usa uma semente criptográfica aleatória a cada execução para proteger contra ataques de colisão de hash (DoS). Quando precisar de saída determinística ordenada, use `BTreeMap` ou ordene um `Vec`!",
            "Por que `f64` não pode ser chave de `HashMap` nem de `BTreeMap`? Porque no padrão IEEE 754 `f64::NAN != f64::NAN`, violando a reflexividade matemática dos traits `Eq` e `Ord`!",
            "Para construir um `HashMap` a partir de um vetor ou iterador de tuplas `(K, V)`, basta usar `.into_iter().collect::<HashMap<_, _>>()` ou `HashMap::from([(k1, v1), (k2, v2)])`!",
            "Se você quiser usar uma `struct` sua como chave de um `HashMap`, basta adicionar `#[derive(Debug, Clone, PartialEq, Eq, Hash)]` acima dela!",
        ],
        qa: &[
            QaItem {
                question: "Por que `#[derive(Hash)]` exige tanto `PartialEq` quanto `Eq`?",
                answer: "Uma tabela hash exige que `a == b` implique `hash(a) == hash(b)`, e que todo elemento seja igual a si mesmo (`a == a`, propriedade garantida pelo trait marcador `Eq`). Tipos com valores como `NaN` implementam apenas `PartialEq`, não `Eq`, sendo barrados em tempo de compilação de quebrarem o `HashMap`!",
            },
            QaItem {
                question: "Quando vale a pena usar `BTreeMap` em vez de `HashMap`?",
                answer: "Use `BTreeMap` quando precisar iterar nas chaves em ordem crescente/alfabética, pegar a menor/maior chave rapidamente (`first_key_value` / `last_key_value`), ou buscar intervalos de chaves (como todas as datas entre segunda e sexta via `.range(seg..=sex)`).",
            },
            QaItem {
                question: "A Entry API (`mapa.entry(chave)`) exige passar a chave por valor (owned), mesmo se a chave já existir?",
                answer: "Sim, na `std::collections::HashMap`, `.entry(k)` recebe `K` por valor porque caso a entrada esteja vaga (`Vacant`), ela precisará guardar `k` sem pedir mais nada. Se `K` for `String` e a maioria absoluta das chamadas for em chaves que JÁ existem, você pode primeiro tentar `if let Some(v) = mapa.get_mut(chave_str)` para evitar alocar a `String` no caminho quente!",
            },
        ],
        quiz: Quiz {
            question: "O que retorna a chamada `let mut s = HashSet::new(); (s.insert(10), s.insert(10), s.len())`?",
            options: &[
                "(None, Some(10), 1)",
                "(true, false, 1)",
                "(true, true, 2)",
                "(10, 10, 1)",
            ],
            correct_index: 1,
            explanation: "Em `HashSet`, `.insert(val)` retorna `true` quando o elemento é adicionado pela primeira vez e `false` quando ele já estava presente no conjunto, mantendo `s.len() == 1`!",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Analisador de Logs por Nível e IPs Únicos</h4>
<p>Você recebeu uma lista de eventos de servidor no formato <code>(nivel, ip)</code> (ex.: <code>("ERRO", "10.0.0.1")</code>) e precisa gerar métricas consolidadas e determinísticas:</p>
<ol>
    <li>Importe <code>BTreeMap</code> e <code>HashSet</code> de <code>std::collections</code> (usaremos <code>BTreeMap</code> para que o relatório saia sempre em ordem alfabética das chaves, facilitando a leitura e os testes!).</li>
    <li>Implemente <code>contar_por_nivel(eventos: &amp;[(&amp;str, &amp;str)]) -&gt; BTreeMap&lt;String, usize&gt;</code>:
        <ul>
            <li>Percorra cada <code>(nivel, _ip)</code> e use o padrão idiomático <strong><code>.entry(nivel.to_string()).or_insert(0)</code></strong> para incrementar a contagem de cada nível.</li>
        </ul>
    </li>
    <li>Implemente <code>contar_ips_unicos(eventos: &amp;[(&amp;str, &amp;str)]) -&gt; usize</code>:
        <ul>
            <li>Insira todos os IPs em um <code>HashSet&lt;&amp;str&gt;</code> (ou <code>HashSet&lt;String&gt;</code>) e retorne <code>.len()</code>.</li>
        </ul>
    </li>
    <li>No <code>main</code>, processe a amostra fornecida e imprima:<br>
    <code>Níveis: {"ERRO": 2, "INFO": 3, "WARN": 1}</code><br>
    <code>IPs únicos: 3</code></li>
</ol>
"###,
        starter_code: r###"use std::collections::{BTreeMap, HashSet};

pub fn contar_por_nivel(eventos: &[(&str, &str)]) -> BTreeMap<String, usize> {
    // Use `.entry(...).or_insert(0)` para contabilizar cada nível!
    todo!()
}

pub fn contar_ips_unicos(eventos: &[(&str, &str)]) -> usize {
    // Use `HashSet` para descobrir quantos IPs distintos apareceram!
    todo!()
}

fn main() {
    let logs = [
        ("INFO", "10.0.0.1"),
        ("ERRO", "10.0.0.2"),
        ("INFO", "10.0.0.1"),
        ("WARN", "10.0.0.3"),
        ("ERRO", "10.0.0.1"),
        ("INFO", "10.0.0.2"),
    ];

    let por_nivel = contar_por_nivel(&logs);
    let ips = contar_ips_unicos(&logs);

    println!("Níveis: {:?}", por_nivel);
    println!("IPs únicos: {}", ips);
}
"###,
        test_harness: r###"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_contagem_entry_e_hashset() {
        let dados = [
            ("ERRO", "192.168.0.1"),
            ("ERRO", "192.168.0.1"),
            ("DEBUG", "192.168.0.9"),
        ];
        let mapa = contar_por_nivel(&dados);
        assert_eq!(mapa.get("ERRO"), Some(&2));
        assert_eq!(mapa.get("DEBUG"), Some(&1));
        assert_eq!(mapa.get("INFO"), None);

        assert_eq!(contar_ips_unicos(&dados), 2);
        assert_eq!(contar_ips_unicos(&[]), 0);
    }
}
"###,
        expected_stdout: &[
            "Níveis: {\"ERRO\": 2, \"INFO\": 3, \"WARN\": 1}",
            "IPs únicos: 3",
        ],
        required_patterns: &[".entry(", ".or_insert(", "HashSet"],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Em `contar_por_nivel`, crie `let mut mapa = BTreeMap::new();` e dentro de `for (nivel, _) in eventos` faça `*mapa.entry(nivel.to_string()).or_insert(0) += 1;`.",
            "Não esqueça do asterisco `*` na frente de `*mapa.entry(...)` (ou guarde em `let cont = mapa.entry(...).or_insert(0); *cont += 1;`), pois `or_insert` retorna `&mut usize`!",
            "Em `contar_ips_unicos`, crie `let mut conjunto = HashSet::new();`, chame `conjunto.insert(*ip);` para cada `(_, ip)` em `eventos` e retorne `conjunto.len()`.",
        ],
        solution_code: r###"use std::collections::{BTreeMap, HashSet};

pub fn contar_por_nivel(eventos: &[(&str, &str)]) -> BTreeMap<String, usize> {
    let mut mapa = BTreeMap::new();
    for (nivel, _) in eventos {
        let contador = mapa.entry(nivel.to_string()).or_insert(0);
        *contador += 1;
    }
    mapa
}

pub fn contar_ips_unicos(eventos: &[(&str, &str)]) -> usize {
    let mut ips = HashSet::new();
    for (_, ip) in eventos {
        ips.insert(*ip);
    }
    ips.len()
}

fn main() {
    let logs = [
        ("INFO", "10.0.0.1"),
        ("ERRO", "10.0.0.2"),
        ("INFO", "10.0.0.1"),
        ("WARN", "10.0.0.3"),
        ("ERRO", "10.0.0.1"),
        ("INFO", "10.0.0.2"),
    ];

    let por_nivel = contar_por_nivel(&logs);
    let ips = contar_ips_unicos(&logs);

    println!("Níveis: {:?}", por_nivel);
    println!("IPs únicos: {}", ips);
}
"###,
        solution_explanation: "A Entry API funciona de maneira idêntica tanto em `HashMap` quanto em `BTreeMap`: `mapa.entry(nivel.to_string()).or_insert(0)` localiza ou cria o registro numa única busca na árvore e devolve `&mut usize` para incrementarmos com `*contador += 1`, garantindo saída ordenada por chave. Em `contar_ips_unicos`, `HashSet<&str>` deduplica os endereços IP em tempo O(1) sem sequer clonar strings no Heap!",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 19 — RESULT<T, E> E O OPERADOR ?
    // =========================================================================
    Lesson {
        id: "19-erros-result-interrogacao",
        number: 19,
        track_number: 5,
        track_title: "Trilha 5: Coleções Dinâmicas e Tratamento Profissional de Erros",
        title: "Tratamento de Erros: panic!, Result<T, E> e o Operador ?",
        subtitle: "Por que Erros como Valores superam Exceções Ocultas e como propagá-los com uma única tecla",
        level: "Intermediário",
        estimated_minutes: 35,
        theory_html: r###"
<h3>Erros São Dados, Não Bombas Invisíveis!</h3>
<p>Em linguagens baseadas em exceções (<code>try / catch / throw</code>), qualquer chamada inocente como <code>calcularImposto(pedido)</code> pode abortar o fluxo normal e pular dez funções na pilha sem que a assinatura da função dê a menor pista disso.</p>
<p>Rust adota uma filosofia radicalmente honesta e segura: <strong>erros recuperáveis são valores explícitos retornados na assinatura da função!</strong> E divide falhas em duas categorias claras:</p>

<ol>
    <li><strong>Erros Irrecuperáveis (<code>panic!</code>):</strong> Bugs de programação e invariantes violadas (ex.: acessar <code>vetor[999]</code> fora dos limites). A thread atual interrompe a execução, desfaz a pilha limpando a memória com segurança (<em>stack unwinding</em>) e encerra sem corromper dados.</li>
    <li><strong>Erros Recuperáveis (<code>Result&lt;T, E&gt;</code>):</strong> Situações esperadas do mundo real — arquivo inexistente, JSON malformado, texto que não é número, timeout de rede.</li>
</ol>

<h3>1. O Enum <code>Result&lt;T, E&gt;</code></h3>
<p>Assim como <code>Option&lt;T&gt;</code>, o <code>Result&lt;T, E&gt;</code> já faz parte do prelúdio do Rust. Ele tem dois parâmetros genéricos: <code>T</code> (o tipo do sucesso) e <code>E</code> (o tipo do erro):</p>

<pre><code>enum Result&lt;T, E&gt; {
    Ok(T),  // Operação deu certo e produziu T
    Err(E), // Operação falhou pelo motivo E
}</code></pre>

<div class="callout info">
<strong>O Compilador Não Deixa Você Esquecer um Erro!</strong> O tipo <code>Result</code> é marcado internamente com <code>#[must_use]</code>. Se você chamar uma função que retorna <code>Result</code> e ignorar o retorno (sem tratar, propagar ou atribuir), o compilador emite imediatamente um aviso severo: <em>"unused `Result` that must be used"</em>!
</div>

<h3>2. Combinadores Ergonômicos: <code>map_err</code>, <code>ok_or</code>, <code>unwrap_or</code></h3>
<p>Antes mesmo de abrir um <code>match</code>, <code>Result</code> e <code>Option</code> conversam perfeitamente entre si através de métodos combinadores:</p>

<pre><code>fn ler_porta(texto: &amp;str) -&gt; Result&lt;u16, String&gt; {
    // `.trim()` remove espaços; `.parse::&lt;u16&gt;()` retorna `Result&lt;u16, ParseIntError&gt;`.
    // `.map_err(...)` converte o erro original em uma `String` amigável!
    let porta = texto
        .trim()
        .parse::&lt;u16&gt;()
        .map_err(|e| format!("Porta inválida '{}': {}", texto, e))?;

    if porta == 0 {
        return Err(String::from("A porta não pode ser 0"));
    }
    Ok(porta)
}

// Convertendo `Option&lt;T&gt;` em `Result&lt;T, E&gt;` com `.ok_or(...)` ou `.ok_or_else(...)`:
fn primeiro_nao_vazio&lt;'a&gt;(itens: &amp;'a [&amp;'a str]) -&gt; Result&lt;&amp;'a str, String&gt; {
    let primeiro = itens
        .first()
        .ok_or_else(|| String::from("Lista vazia"))?;
    Ok(*primeiro)
}</code></pre>

<h3>3. Propagação Elegante com o Operador <code>?</code></h3>
<p>Olhe para aquele símbolo <code>?</code> no final das expressões acima! Sem ele, propagar erros de várias etapas exigiria um <code>match</code> repetitivo a cada 3 linhas. O operador <code>?</code> colocado após um <code>Result&lt;T, E&gt;</code> faz exatamente isto:</p>

<div class="mem-diagram"><pre>
  let valor = operacao_que_pode_falhar()?;

  Equivale aproximadamente a:
  let valor = match operacao_que_pode_falhar() {
      Ok(v)  =&gt; v,                        // Desembrulha `v` e segue a linha!
      Err(e) =&gt; return Err(From::from(e)), // Retorna cedo da função atual convertendo o erro!
  };
</pre></div>

<pre><code>fn somar_par_csv(linha: &amp;str) -&gt; Result&lt;i64, String&gt; {
    // `split_once(',')` retorna `Option&lt;(&amp;str, &amp;str)&gt;` -&gt; `.ok_or` vira `Result` -&gt; `?` extrai!
    let (esq, dir) = linha
        .split_once(',')
        .ok_or_else(|| String::from("Faltou vírgula separadora"))?;

    let a: i64 = esq.trim().parse().map_err(|_| format!("'{}' não é inteiro", esq.trim()))?;
    let b: i64 = dir.trim().parse().map_err(|_| format!("'{}' não é inteiro", dir.trim()))?;

    Ok(a + b)
}

fn main() {
    println!("{:?}", somar_par_csv(" 40, 2 "));  // Ok(42)
    println!("{:?}", somar_par_csv("10, abc"));  // Err("'abc' não é inteiro")
}</code></pre>

<div class="callout warn">
<strong>Regra de Ouro do Operador <code>?</code>:</strong> Você só pode usar <code>?</code> dentro de uma função cujo tipo de retorno seja compatível com o que está sendo interrogado (isto é, usar <code>?</code> num <code>Result</code> dentro de uma função que retorna <code>Result</code>, ou usar <code>?</code> num <code>Option</code> dentro de uma função que retorna <code>Option</code>!). Inclusive, em Rust até a função <code>fn main() -&gt; Result&lt;(), Box&lt;dyn std::error::Error&gt;&gt;</code> pode retornar <code>Result</code>!
</div>

<table>
    <thead>
        <tr>
            <th>Ferramenta</th>
            <th>Assinatura / Efeito</th>
            <th>Quando Usar</th>
        </tr>
    </thead>
    <tbody>
        <tr>
            <td><code>res?</code></td>
            <td>Extrai <code>T</code> de <code>Ok(T)</code> ou dá <code>return Err(...)</code> imediato</td>
            <td>95% das propagações de erro entre funções de negócio.</td>
        </tr>
        <tr>
            <td><code>res.map_err(|e| ...)</code></td>
            <td>Mantém <code>Ok(T)</code> intacto; transforma <code>Err(E1)</code> em <code>Err(E2)</code></td>
            <td>Enriquecer contexto ou adaptar tipos de erro antes do <code>?</code>.</td>
        </tr>
        <tr>
            <td><code>opt.ok_or(erro)</code></td>
            <td>Converte <code>Some(T)</code> em <code>Ok(T)</code> e <code>None</code> em <code>Err(erro)</code></td>
            <td>Integrar buscas <code>Option</code> (ex: <code>HashMap::get</code>) num fluxo <code>Result</code>.</td>
        </tr>
        <tr>
            <td><code>res.ok()</code></td>
            <td>Converte <code>Ok(T)</code> em <code>Some(T)</code> e descarta <code>Err(_)</code> como <code>None</code></td>
            <td>Quando o motivo exato da falha não importa.</td>
        </tr>
        <tr>
            <td><code>res.expect("msg")</code></td>
            <td>Extrai <code>T</code> ou entra em <code>panic!</code> com a mensagem explicativa</td>
            <td>Apenas em testes automatizados ou invariantes provadas!</td>
        </tr>
    </tbody>
</table>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "Result<T, E>",
                meaning: "Enum padrão para operações falíveis: `Ok(T)` em caso de sucesso ou `Err(E)` carregando o erro.",
            },
            SyntaxItem {
                token: "expressao?",
                meaning: "Operador de propagação: desempacota `Ok(v)` / `Some(v)` ou retorna imediatamente o erro/None da função atual.",
            },
            SyntaxItem {
                token: ".map_err(|e| ...)",
                meaning: "Transforma apenas o valor da variante `Err(e)` em outro erro, deixando `Ok(v)` passar intocado.",
            },
            SyntaxItem {
                token: ".ok_or_else(|| ...)",
                meaning: "Transforma um `Option<T>` em `Result<T, E>`, gerando o erro sob demanda apenas se for `None`.",
            },
            SyntaxItem {
                token: "panic!(\"falha crítica\")",
                meaning: "Aborta o fluxo atual para bugs irrecuperáveis de lógica interna (não deve ser usado para validação de entrada do usuário!).",
            },
        ],
        tips: &[
            "Nunca use `panic!`, `.unwrap()` ou `.expect()` para validar dados vindos do usuário, arquivos externos ou rede! Um JSON inválido enviado por um cliente web deve retornar `Err(...)` (ex: HTTP 400), jamais derrubar a requisição com panic!",
            "Sabia que você também pode usar o operador `?` em `Option<T>`? Dentro de uma função que retorna `Option<U>`, escrever `let x = opt?;` extrai o valor de `Some` ou retorna `None` imediatamente!",
            "Outro truque incrível: `Vec<Result<T, E>>` pode ser invertido em `Result<Vec<T>, E>` automaticamente com `.collect::<Result<Vec<_>, _>>()`! Se todos forem `Ok`, você ganha o vetor pronto; no primeiro `Err`, a coleta para e devolve aquele `Err`!",
            "Prefira `.expect(\"Config estática embutida deve ser TOML válido\")` em vez de `.unwrap()` nos raros casos onde uma falha seria um bug impossível: documente a invariante na própria string do `expect`!",
        ],
        qa: &[
            QaItem {
                question: "O operador `?` tem custo de performance comparado a exceções `try/catch`?",
                answer: "Pelo contrário: para erros frequentes (como validação e rede), `Result` + `?` é uma simples ramificação de enum (`if/else` de máquina na Stack), muito mais rápida e previsível que construir stack traces e desenrolar a pilha de exceções (`throw`)!",
            },
            QaItem {
                question: "Posso misturar `?` de `Option` e `?` de `Result` na mesma função?",
                answer: "Não diretamente com `?` puro, porque o tipo de retorno da função só pode ser um dos dois (`Result` OU `Option`). Para misturar, converta o `Option` em `Result` antes do `?` usando `.ok_or(\"motivo\")?` (ou converta `Result` em `Option` usando `.ok()?`)!",
            },
            QaItem {
                question: "Quando faz sentido usar `panic!` então?",
                answer: "Quando seu código detecta um estado corrompido ou violação de contrato de API interna (um bug do programador que chama sua função fora das pré-condições documentadas), em protótipos rápidos descartáveis e dentro de testes unitários (`assert_eq!`).",
            },
        ],
        quiz: Quiz {
            question: "Dentro de `fn processar(s: Option<&str>) -> Result<i32, String>`, qual linha extrai `&str` de `s` e propaga um erro `Err(\"Vazio\".to_string())` caso `s` seja `None`?",
            options: &[
                "let texto = s?;",
                "let texto = s.unwrap_or(\"Vazio\")?;",
                "let texto = s.ok_or_else(|| String::from(\"Vazio\"))?;",
                "let texto = s.map_err(|_| String::from(\"Vazio\"))?;",
            ],
            correct_index: 2,
            explanation: "Como `s` é um `Option<&str>` e a função retorna `Result<i32, String>`, `s?` sozinho não compilaria. Primeiro `.ok_or_else(|| String::from(\"Vazio\"))` converte `Option<&str>` em `Result<&str, String>`, e então o `?` extrai `&str` ou retorna `Err(\"Vazio\")`!",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Parser Seguro de Transferência Bancária com <code>Result</code> e <code>?</code></h4>
<p>Vamos implementar o parser de uma linha de transação no formato <code>"ORIGEM-&gt;DESTINO:VALOR"</code> (ex.: <code>"Ana-&gt;Beto:250"</code>) usando <code>Result</code>, <code>ok_or_else</code>, <code>map_err</code> e o operador <code>?</code> — <strong>zero <code>unwrap()</code> permitido!</strong></p>
<ol>
    <li>A struct <code>Transferencia</code> possui <code>origem: String</code>, <code>destino: String</code> e <code>valor: u64</code>.</li>
    <li>Implemente <code>parse_transferencia(linha: &amp;str) -&gt; Result&lt;Transferencia, String&gt;</code>:
        <ul>
            <li>Separe <code>linha</code> pelo caractere <code>':'</code> usando <code>linha.split_once(':')</code>, convertendo o <code>Option</code> em <code>Result</code> com <code>.ok_or_else(|| String::from("Formato inválido: faltou ':'"))?</code>.</li>
            <li>Separe a parte esquerda (as contas) por <code>"-&gt;"</code> usando <code>.split_once("-&gt;")</code> e <code>.ok_or_else(|| String::from("Formato inválido: faltou '-&gt;'"))?</code>.</li>
            <li>Aplique <code>.trim()</code> em <code>origem</code> e <code>destino</code>. Se qualquer um dos dois estiver vazio (<code>.is_empty()</code>), retorne <code>Err(String::from("Conta vazia"))</code>; se forem iguais (<code>origem == destino</code>), retorne <code>Err(String::from("Origem igual ao destino"))</code>.</li>
            <li>Faça o parse do valor (com <code>.trim().parse::&lt;u64&gt;()</code>) usando <code>.map_err(|_| String::from("Valor numérico inválido"))?</code>.</li>
            <li>Se <code>valor == 0</code>, retorne <code>Err(String::from("Valor deve ser positivo"))</code>.</li>
            <li>Retorne <code>Ok(Transferencia { origem: origem.to_string(), destino: destino.to_string(), valor })</code>.</li>
        </ul>
    </li>
    <li>No <code>main</code>, processe <code>"Ana -&gt; Beto : 250"</code> e <code>"Ana -&gt; Ana : 100"</code> imprimindo:<br>
    <code>Sucesso: Ok(Transferencia { origem: "Ana", destino: "Beto", valor: 250 })</code><br>
    <code>Falha: Err("Origem igual ao destino")</code></li>
</ol>
"###,
        starter_code: r###"#[derive(Debug, Clone, PartialEq)]
pub struct Transferencia {
    pub origem: String,
    pub destino: String,
    pub valor: u64,
}

pub fn parse_transferencia(linha: &str) -> Result<Transferencia, String> {
    // Use split_once, ok_or_else, map_err e o operador `?` (sem unwrap!)
    todo!()
}

fn main() {
    let ok = parse_transferencia("Ana -> Beto : 250");
    let falha = parse_transferencia("Ana -> Ana : 100");

    println!("Sucesso: {:?}", ok);
    println!("Falha: {:?}", falha);
}
"###,
        test_harness: r###"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_casos_validos_e_todos_os_erros() {
        assert_eq!(
            parse_transferencia("  Marina -> Carlos : 1500 "),
            Ok(Transferencia {
                origem: String::from("Marina"),
                destino: String::from("Carlos"),
                valor: 1500,
            })
        );

        assert_eq!(
            parse_transferencia("Marina -> Carlos 1500"),
            Err(String::from("Formato inválido: faltou ':'"))
        );
        assert_eq!(
            parse_transferencia("Marina - Carlos : 1500"),
            Err(String::from("Formato inválido: faltou '->'"))
        );
        assert_eq!(
            parse_transferencia(" -> Carlos : 1500"),
            Err(String::from("Conta vazia"))
        );
        assert_eq!(
            parse_transferencia("Carlos -> Carlos : 1500"),
            Err(String::from("Origem igual ao destino"))
        );
        assert_eq!(
            parse_transferencia("Marina -> Carlos : abc"),
            Err(String::from("Valor numérico inválido"))
        );
        assert_eq!(
            parse_transferencia("Marina -> Carlos : 0"),
            Err(String::from("Valor deve ser positivo"))
        );
    }
}
"###,
        expected_stdout: &[
            "Sucesso: Ok(Transferencia { origem: \"Ana\", destino: \"Beto\", valor: 250 })",
            "Falha: Err(\"Origem igual ao destino\")",
        ],
        required_patterns: &["Result<Transferencia, String>", "?", "map_err"],
        forbidden_patterns: &["todo!()", "unimplemented!()", "unwrap()", "expect("],
        hints: &[
            "Comece com: `let (contas, valor_str) = linha.split_once(':').ok_or_else(|| String::from(\"Formato inválido: faltou ':'\"))?;`.",
            "Em seguida: `let (orig_bruta, dest_bruta) = contas.split_once(\"->\").ok_or_else(|| String::from(\"Formato inválido: faltou '->'\"))?;` e aplique `.trim()` em ambas.",
            "Converta o número com `let valor = valor_str.trim().parse::<u64>().map_err(|_| String::from(\"Valor numérico inválido\"))?;` e valide `if valor == 0` antes do `Ok(...)`.",
        ],
        solution_code: r###"#[derive(Debug, Clone, PartialEq)]
pub struct Transferencia {
    pub origem: String,
    pub destino: String,
    pub valor: u64,
}

pub fn parse_transferencia(linha: &str) -> Result<Transferencia, String> {
    let (contas, valor_str) = linha
        .split_once(':')
        .ok_or_else(|| String::from("Formato inválido: faltou ':'"))?;

    let (orig_bruta, dest_bruta) = contas
        .split_once("->")
        .ok_or_else(|| String::from("Formato inválido: faltou '->'"))?;

    let origem = orig_bruta.trim();
    let destino = dest_bruta.trim();

    if origem.is_empty() || destino.is_empty() {
        return Err(String::from("Conta vazia"));
    }
    if origem == destino {
        return Err(String::from("Origem igual ao destino"));
    }

    let valor = valor_str
        .trim()
        .parse::<u64>()
        .map_err(|_| String::from("Valor numérico inválido"))?;

    if valor == 0 {
        return Err(String::from("Valor deve ser positivo"));
    }

    Ok(Transferencia {
        origem: origem.to_string(),
        destino: destino.to_string(),
        valor,
    })
}

fn main() {
    let ok = parse_transferencia("Ana -> Beto : 250");
    let falha = parse_transferencia("Ana -> Ana : 100");

    println!("Sucesso: {:?}", ok);
    println!("Falha: {:?}", falha);
}
"###,
        solution_explanation: "Veja como o código ficou linear, legível da primeira à última linha e 100% à prova de pânico! `split_once` + `ok_or_else` + `?` desestrutura a string e sai cedo se faltar delimitador; validações simples de domínio retornam `Err(...)`; e `parse::<u64>().map_err(...)?` traduz o erro da biblioteca padrão para a mensagem esperada.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 20 — ERROS CUSTOMIZADOS PROFISSIONAIS (DISPLAY, ERROR E FROM)
    // =========================================================================
    Lesson {
        id: "20-erros-customizados",
        number: 20,
        track_number: 5,
        track_title: "Trilha 5: Coleções Dinâmicas e Tratamento Profissional de Erros",
        title: "Arquitetura Profissional de Erros Customizados",
        subtitle: "Modelando enum MeuErro com Display, std::error::Error e Conversão Automática From para o Operador ?",
        level: "Intermediário",
        estimated_minutes: 40,
        theory_html: r###"
<h3>Por que <code>Result&lt;T, String&gt;</code> Não Basta em Sistemas Reais?</h3>
<p>Usar <code>String</code> como tipo de erro é ótimo para scripts rápidos, mas em bibliotecas e backends profissionais o chamador precisa <strong>reagir programaticamente</strong> ao erro: se foi <code>TimeoutRede</code>, tente novamente em 2 segundos; se foi <code>SaldoInsuficiente { faltam: 500 }</code>, mostre o valor exato na tela; se foi <code>ErroParse</code>, retorne HTTP 400.</p>
<p>Fazer <code>if erro_str.contains("Saldo")</code> em texto livre é frágil e perigoso! Em Rust profissional, modelamos falhas de domínio com um <strong><code>enum</code> de Erro Tipado</strong>!</p>

<h3>1. Os 3 Pilares de um Tipo de Erro Padrão em Rust</h3>
<p>Para que seu <code>enum</code> de erro seja um cidadão de primeira classe em todo o ecossistema Rust, ele implementa três coisas:</p>
<ol>
    <li><strong><code>#[derive(Debug)]</code>:</strong> Representação técnica para logs de desenvolvedor (<code>{:?}</code>).</li>
    <li><strong><code>std::fmt::Display</code>:</strong> Mensagem legível para humanos (<code>{}</code>), escrita com a macro <code>write!(f, "...", ...)</code>.</li>
    <li><strong><code>std::error::Error</code>:</strong> O trait oficial de erros da biblioteca padrão (que exige <code>Debug + Display</code> e opcionalmente expõe a causa raiz via <code>fn source(&amp;self)</code>).</li>
</ol>

<pre><code>use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum ErroConfig {
    ChaveAusente(String),
    NumeroInvalido(ParseIntError),
    ForaDaFaixa { chave: String, valor: i32 },
}

// 1. Implementando Display para formatação humana `{}`:
impl fmt::Display for ErroConfig {
    fn fmt(&amp;self, f: &amp;mut fmt::Formatter&lt;'_&gt;) -&gt; fmt::Result {
        match self {
            Self::ChaveAusente(k) =&gt; write!(f, "configuração obrigatória ausente: '{}'", k),
            Self::NumeroInvalido(e) =&gt; write!(f, "falha ao converter inteiro: {}", e),
            Self::ForaDaFaixa { chave, valor } =&gt; {
                write!(f, "valor {} inválido para '{}'", valor, chave)
            }
        }
    }
}

// 2. Registrando oficialmente como `std::error::Error`:
impl Error for ErroConfig {
    fn source(&amp;self) -&gt; Option&lt;&amp;(dyn Error + 'static)&gt; {
        match self {
            Self::NumeroInvalido(e) =&gt; Some(e), // Encadeia a causa original!
            _ =&gt; None,
        }
    }
}</code></pre>

<h3>2. A Mágica Oculta do Operador <code>?</code>: O Trait <code>From</code>!</h3>
<p>Lembra que na aula anterior mostramos que o operador <code>?</code> executa <code>return Err(From::from(e))</code> nos bastidores? Isso significa que se uma função retorna <code>Result&lt;i32, ErroConfig&gt;</code> e dentro dela chamamos <code>"abc".parse::&lt;i32&gt;()?</code> (que falha com <code>ParseIntError</code>) <strong>ou</strong> lemos um arquivo com <code>std::fs::read_to_string(path)?</code> (que falha com <code>std::io::Error</code>), basta implementarmos <code>From&lt;ErroExterno&gt; for ErroConfig</code> uma única vez!</p>

<div class="mem-diagram"><pre>
  Camada Baixa               Conversão Automática (`From`)        Camada de Negócio
  ┌────────────────┐         ┌────────────────────────────┐       ┌─────────────────────┐
  │ ParseIntError  │ ── `?` ─┼─&gt; ErroConfig::from(err) ───┼──────&gt;│ Result&lt;T,ErroConfig&gt;│
  ├────────────────┤         └────────────────────────────┘       └─────────────────────┘
  │ io::Error      │ ── `?` ───&gt; ErroConfig::from(io_err) ────────┘ (Zero `.map_err`!)
  └────────────────┘
</pre></div>

<pre><code>// 3. Implementando `From` para conversão automática no `?`:
impl From&lt;ParseIntError&gt; for ErroConfig {
    fn from(erro: ParseIntError) -&gt; Self {
        Self::NumeroInvalido(erro)
    }
}

// Agora olhe que limpeza absurda na função de negócio — ZERO `.map_err` manual!
pub fn ler_workers(mapa: &amp;std::collections::HashMap&lt;String, String&gt;) -&gt; Result&lt;i32, ErroConfig&gt; {
    let texto = mapa
        .get("workers")
        .ok_or_else(|| ErroConfig::ChaveAusente(String::from("workers")))?;

    // `texto.parse::&lt;i32&gt;()` retorna `Result&lt;i32, ParseIntError&gt;`.
    // O `?` chama `ErroConfig::from(ParseIntError)` AUTOMATICAMENTE!
    let qtd: i32 = texto.parse()?;

    if !(1..=64).contains(&amp;qtd) {
        return Err(ErroConfig::ForaDaFaixa {
            chave: String::from("workers"),
            valor: qtd,
        });
    }
    Ok(qtd)
}</code></pre>

<div class="callout tip">
<strong>No Mundo Real (Crates <code>thiserror</code> e <code>anyhow</code>):</strong> Em projetos Cargo de produção, você não precisa digitar <code>impl Display</code> e <code>impl From</code> manualmente toda vez — a famosa crate <strong><code>thiserror</code></strong> gera exatamente esse código que você acabou de aprender usando atributos como <code>#[error("...")]</code> e <code>#[from]</code>! Entender como <code>Display</code>, <code>Error</code> e <code>From</code> funcionam na unha faz você dominar <code>thiserror</code> e <code>anyhow</code> instantaneamente (veremos ambas na vitrine de crates do curso!).
</div>

<table>
    <thead>
        <tr>
            <th>Trait Implementado no Erro</th>
            <th>O Que Ele Habilita</th>
        </tr>
    </thead>
    <tbody>
        <tr>
            <td><code>Debug</code> (via <code>#[derive(Debug)]</code>)</td>
            <td>Impressão técnica <code>{:?}</code> e uso em <code>assert_eq!</code> / <code>unwrap()</code> em testes.</td>
        </tr>
        <tr>
            <td><code>std::fmt::Display</code></td>
            <td>Impressão amigável <code>println!("{}", err)</code> e <code>err.to_string()</code> gratuito!</td>
        </tr>
        <tr>
            <td><code>std::error::Error</code></td>
            <td>Compatibilidade universal com <code>Box&lt;dyn Error&gt;</code>, <code>anyhow</code> e rastreamento <code>source()</code>.</td>
        </tr>
        <tr>
            <td><code>From&lt;OutroErro&gt;</code></td>
            <td>Permite usar <code>?</code> diretamente em chamadas que produzem <code>OutroErro</code>!</td>
        </tr>
    </tbody>
</table>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "impl fmt::Display for MeuErro",
                meaning: "Ensina o Rust a formatar seu tipo como texto humano ao usar `{}` ou `.to_string()`.",
            },
            SyntaxItem {
                token: "write!(f, \"erro: {}\", msg)",
                meaning: "Escreve texto formatado diretamente no buffer `Formatter` sem alocar uma `String` intermediária.",
            },
            SyntaxItem {
                token: "impl std::error::Error for MeuErro {}",
                meaning: "Marca o tipo como um erro oficial do ecossistema Rust (requer que ele já implemente `Debug` e `Display`).",
            },
            SyntaxItem {
                token: "impl From<ParseIntError> for MeuErro",
                meaning: "Define conversão infalível de `ParseIntError` para `MeuErro`, acionada automaticamente pelo operador `?`.",
            },
        ],
        tips: &[
            "Um bônus gratuito: todo tipo que implementa `fmt::Display` ganha automaticamente o trait `ToString` (e portanto o método `.to_string()`) pela biblioteca padrão! Nunca implemente `ToString` manualmente; implemente sempre `Display`!",
            "Em bibliotecas (`lib.rs`) consumidas por terceiros, crie enums de erro específicos e bem estruturados; em aplicações finais (`main.rs` / CLIs), você pode unificar erros na fronteira superior com um enum da aplicação ou `Box<dyn std::error::Error>`.",
            "Cuidado ao ter duas variantes diferentes envolvidas por `From<std::io::Error>` no mesmo enum: `From` só pode converter um tipo de origem de uma única maneira. Quando precisar distinguir 'erro ao abrir arquivo A' de 'erro ao gravar arquivo B', adicione contexto específico com `.map_err`!",
            "Mantenha as mensagens de `Display` em letras minúsculas e sem ponto final (ex: `\"chave ausente: 'porta'\"`): essa é a convenção oficial da biblioteca padrão do Rust para que erros encadeados (`\"falha ao iniciar servidor: chave ausente: 'porta'\"`) fiquem naturais!",
        ],
        qa: &[
            QaItem {
                question: "Por que `impl Error for MeuErro {}` pode ter o corpo completamente vazio `{}`?",
                answer: "Porque todos os métodos do trait `std::error::Error` (como `source()`) já possuem uma implementação padrão na biblioteca padrão (retornando `None`)! Desde que seu tipo implemente os pré-requisitos `Debug` e `Display`, `impl Error for MeuErro {}` já é 100% válido!",
            },
            QaItem {
                question: "Qual a diferença entre `write!(f, ...)` dentro de `Display` e `format!(...)`?",
                answer: "`format!` sempre aloca uma nova `String` no Heap. Já `write!(f, ...)` transmite os bytes diretamente para o destino do `Formatter` (que pode ser o terminal `stdout`, um socket de rede ou um arquivo), com zero alocação extra de memória!",
            },
            QaItem {
                question: "Se eu implementar `From<ParseIntError> for MeuErro`, também ganho `.into()`?",
                answer: "Sim! A biblioteca padrão tem uma implementação automática (blanket impl): sempre que você implementa `From<A> for B`, o Rust implementa `Into<B> for A` gratuitamente para você!",
            },
        ],
        quiz: Quiz {
            question: "O que é necessário para que `let n: i32 = texto.parse()?;` compile diretamente (sem `.map_err`) dentro de uma função que retorna `Result<i32, ErroApp>`?",
            options: &[
                "Basta que `ErroApp` tenha `#[derive(Debug, Clone)]`.",
                "Implementar `From<std::num::ParseIntError> for ErroApp`.",
                "Implementar `fmt::Display for ParseIntError` no seu código.",
                "Não é possível; o operador `?` exige que o erro da chamada interna seja exatamente idêntico ao erro do retorno da função.",
            ],
            correct_index: 1,
            explanation: "O operador `?` invoca `From::from(erro)` automaticamente ao retornar um `Err`. Como `texto.parse::<i32>()` retorna `Result<i32, ParseIntError>`, implementar `From<ParseIntError> for ErroApp` permite que `?` faça a conversão transparente!",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Camada de Domínio de Estoque com Erro Customizado Completo</h4>
<p>Hora de construir uma arquitetura profissional de erros do zero, integrando <code>Display</code>, <code>std::error::Error</code> e <code>From&lt;ParseIntError&gt;</code> com o operador <code>?</code>:</p>
<ol>
    <li>Temos o enum <code>ErroPedido</code> (com <code>#[derive(Debug, PartialEq)]</code>) com três variantes:
        <ul>
            <li><code>QuantidadeTextoInvalida(ParseIntError)</code></li>
            <li><code>QuantidadeZero</code></li>
            <li><code>EstoqueInsuficiente { solicitado: u32, disponivel: u32 }</code></li>
        </ul>
    </li>
    <li>Implemente <code>fmt::Display for ErroPedido</code> produzindo exatamente estas mensagens:
        <ul>
            <li><code>QuantidadeTextoInvalida(e)</code> &rarr; <code>write!(f, "quantidade inválida: {}", e)</code></li>
            <li><code>QuantidadeZero</code> &rarr; <code>write!(f, "quantidade deve ser maior que zero")</code></li>
            <li><code>EstoqueInsuficiente { solicitado, disponivel }</code> &rarr; <code>write!(f, "estoque insuficiente: pediu {}, temos {}", solicitado, disponivel)</code></li>
        </ul>
    </li>
    <li>Implemente <code>std::error::Error for ErroPedido</code> e <code>From&lt;ParseIntError&gt; for ErroPedido</code>.</li>
    <li>Implemente <code>reservar_estoque(qtd_str: &amp;str, disponivel: u32) -&gt; Result&lt;u32, ErroPedido&gt;</code>:
        <ul>
            <li>Converta <code>qtd_str.trim().parse::&lt;u32&gt;()?</code> usando <strong>apenas o operador <code>?</code></strong> (graças ao seu <code>From</code>!).</li>
            <li>Se <code>solicitado == 0</code>, retorne <code>Err(ErroPedido::QuantidadeZero)</code>.</li>
            <li>Se <code>solicitado &gt; disponivel</code>, retorne <code>Err(ErroPedido::EstoqueInsuficiente { solicitado, disponivel })</code>.</li>
            <li>Caso contrário, retorne <code>Ok(disponivel - solicitado)</code> (o estoque restante!).</li>
        </ul>
    </li>
    <li>No <code>main</code>, execute os três cenários do código base imprimindo o sucesso e o <code>Display</code> (<code>{}</code>) dos erros!</li>
</ol>
"###,
        starter_code: r###"use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum ErroPedido {
    QuantidadeTextoInvalida(ParseIntError),
    QuantidadeZero,
    EstoqueInsuficiente { solicitado: u32, disponivel: u32 },
}

// 1. Implemente `fmt::Display` para `ErroPedido`

// 2. Implemente `Error` para `ErroPedido`

// 3. Implemente `From<ParseIntError>` para `ErroPedido`

pub fn reservar_estoque(qtd_str: &str, disponivel: u32) -> Result<u32, ErroPedido> {
    // Use `qtd_str.trim().parse::<u32>()?` diretamente sem `map_err`!
    todo!()
}

fn main() {
    println!("Restante: {:?}", reservar_estoque("4", 10));

    if let Err(e) = reservar_estoque("25", 10) {
        println!("Erro 1: {}", e);
    }
    if let Err(e) = reservar_estoque("0", 10) {
        println!("Erro 2: {}", e);
    }
}
"###,
        test_harness: r###"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_sucesso_e_erros_tipados() {
        assert_eq!(reservar_estoque(" 3 ", 10), Ok(7));
        assert_eq!(reservar_estoque("0", 10), Err(ErroPedido::QuantidadeZero));
        assert_eq!(
            reservar_estoque("12", 5),
            Err(ErroPedido::EstoqueInsuficiente {
                solicitado: 12,
                disponivel: 5
            })
        );

        let err_parse = reservar_estoque("dez", 10).unwrap_err();
        assert!(matches!(err_parse, ErroPedido::QuantidadeTextoInvalida(_)));
        assert!(err_parse.to_string().starts_with("quantidade inválida:"));
    }

    #[test]
    fn testa_display_e_trait_std_error() {
        let e = ErroPedido::EstoqueInsuficiente {
            solicitado: 8,
            disponivel: 2,
        };
        assert_eq!(e.to_string(), "estoque insuficiente: pediu 8, temos 2");

        // Garante que ErroPedido realmente implementa `std::error::Error`!
        let _boxed: Box<dyn Error> = Box::new(e);
    }
}
"###,
        expected_stdout: &[
            "Restante: Ok(6)",
            "Erro 1: estoque insuficiente: pediu 25, temos 10",
            "Erro 2: quantidade deve ser maior que zero",
        ],
        required_patterns: &[
            "Display for ErroPedido",
            "Error for ErroPedido",
            "From<ParseIntError> for ErroPedido",
            "?",
        ],
        forbidden_patterns: &["todo!()", "unimplemented!()", "map_err"],
        hints: &[
            "No `impl fmt::Display for ErroPedido`, a assinatura do método é `fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result` com um `match self` chamando `write!(f, ...)`.",
            "Para registrar como erro padrão, basta `impl Error for ErroPedido {}`. E para o `From`: `impl From<ParseIntError> for ErroPedido { fn from(e: ParseIntError) -> Self { Self::QuantidadeTextoInvalida(e) } }`.",
            "Dentro de `reservar_estoque`, faça `let solicitado = qtd_str.trim().parse::<u32>()?;` (sem `map_err`!), verifique `solicitado == 0` e `solicitado > disponivel`, e retorne `Ok(disponivel - solicitado)`.",
        ],
        solution_code: r###"use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum ErroPedido {
    QuantidadeTextoInvalida(ParseIntError),
    QuantidadeZero,
    EstoqueInsuficiente { solicitado: u32, disponivel: u32 },
}

impl fmt::Display for ErroPedido {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QuantidadeTextoInvalida(e) => write!(f, "quantidade inválida: {}", e),
            Self::QuantidadeZero => write!(f, "quantidade deve ser maior que zero"),
            Self::EstoqueInsuficiente {
                solicitado,
                disponivel,
            } => write!(
                f,
                "estoque insuficiente: pediu {}, temos {}",
                solicitado, disponivel
            ),
        }
    }
}

impl Error for ErroPedido {}

impl From<ParseIntError> for ErroPedido {
    fn from(erro: ParseIntError) -> Self {
        Self::QuantidadeTextoInvalida(erro)
    }
}

pub fn reservar_estoque(qtd_str: &str, disponivel: u32) -> Result<u32, ErroPedido> {
    let solicitado = qtd_str.trim().parse::<u32>()?;
    if solicitado == 0 {
        return Err(ErroPedido::QuantidadeZero);
    }
    if solicitado > disponivel {
        return Err(ErroPedido::EstoqueInsuficiente {
            solicitado,
            disponivel,
        });
    }
    Ok(disponivel - solicitado)
}

fn main() {
    println!("Restante: {:?}", reservar_estoque("4", 10));

    if let Err(e) = reservar_estoque("25", 10) {
        println!("Erro 1: {}", e);
    }
    if let Err(e) = reservar_estoque("0", 10) {
        println!("Erro 2: {}", e);
    }
}
"###,
        solution_explanation: "Esta é a arquitetura clássica de erros de qualquer crate profissional em Rust! `ErroPedido` preserva dados estruturados para pattern matching (`solicitado`, `disponivel` e o `ParseIntError` original), formata mensagens humanas via `Display`, integra-se a `Box<dyn Error>` via `std::error::Error`, e permite usar `?` sem nenhum `.map_err` graças ao `From<ParseIntError>`!",
        related_project_id: None,
    },
];
