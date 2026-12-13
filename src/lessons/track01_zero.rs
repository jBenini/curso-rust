use crate::models::{Lesson, QaItem, Quiz, SyntaxItem};

pub const LESSONS: &[Lesson] = &[
    // =========================================================================
    // AULA 01 — O QUE É PROGRAMAR?
    // =========================================================================
    Lesson {
        id: "01-o-que-e-programar",
        number: 1,
        track_number: 1,
        track_title: "Trilha 1: Primeiros Passos na Programação (Zero Absoluto)",
        title: "O que é Programar? Do Texto ao Processador",
        subtitle: "Entenda como computadores executam ordens, o papel do compilador e o ecossistema Rust",
        level: "Iniciante Absoluto",
        estimated_minutes: 25,
        theory_html: r###"
<h3>Bem-vindo ao Universo da Programação!</h3>
<p>Se você nunca escreveu uma única linha de código na vida, respire fundo: você está exatamente no lugar certo. Muitas pessoas acham que programar exige ser um gênio da matemática, mas a verdade é muito mais simples. <strong>Programar é a arte de escrever instruções claras, passo a passo, para que uma máquina realize uma tarefa por você.</strong></p>

<p>Imagine que você contratou um assistente culinário extremamente rápido, incansável, porém <em>100% literal</em>. Se uma receita para um humano diz <em>"quebre dois ovos na tigela e mexa"</em>, o humano entende que precisa jogar as cascas fora. Já um computador, se não receber instruções exatas, jogaria os ovos inteiros com casca dentro da tigela! O processador do seu computador (a <strong>CPU</strong>) não tem bom senso nem intuição: ele apenas obedece ordens minúsculas bilhão de vezes por segundo.</p>

<h3>A Linguagem da Máquina vs. Código-Fonte</h3>
<p>Lá no fundo dos circuitos eletrônicos, o processador só entende impulsos elétricos: ligado e desligado, que representamos pelos números <code>1</code> e <code>0</code> (o chamado <strong>código binário</strong> ou <strong>código de máquina</strong>). Escrever um programa diretamente em zeros e uns seria quase impossível para seres humanos.</p>

<p>Por isso inventamos as <strong>linguagens de programação</strong> — como o <strong>Rust</strong>! Nelas, escrevemos ordens usando palavras legíveis (geralmente baseadas no inglês, como <code>fn</code> para função e <code>println</code> para imprimir uma linha). Esse texto puro que nós humanos escrevemos e salvamos em arquivos terminados em <code>.rs</code> chama-se <strong>código-fonte</strong> (<em>source code</em>).</p>

<div class="mem-diagram"><pre>
 [ Você escreve ]          [ O Tradutor ]            [ A Máquina roda ]
  arquivo main.rs   ---&gt;   Compilador Rust   ---&gt;   Programa Executável
  (Código-Fonte)              (rustc)               (Binário 01011010)
</pre></div>

<h3>Compilador vs. Interpretador: As Duas Formas de Traduzir</h3>
<p>Se o computador só entende binário e nós escrevemos código-fonte em Rust, alguém precisa traduzir um para o outro. No mundo da tecnologia, existem duas grandes abordagens para fazer essa tradução:</p>

<ul>
  <li><strong>Linguagens Interpretadas (ex.: Python, JavaScript):</strong> Funcionam como um <em>tradutor simultâneo</em> em uma palestra. Um programa chamado interpretador lê a primeira linha do seu texto, traduz na hora e executa; depois lê a segunda linha, traduz e executa. É prático para testes rápidos, mas o programa roda mais devagar (pois está traduzindo ao vivo) e você só descobre um erro na linha 50 quando o programa finalmente chega nela!</li>
  <li><strong>Linguagens Compiladas (ex.: Rust, C, C++):</strong> Funcionam como <em>traduzir um livro inteiro na editora antes de publicá-lo</em>. Um programa chamado <strong>compilador</strong> lê todo o seu código-fonte de ponta a ponta, verifica rigorosamente se não há erros lógicos ou de memória, otimiza cada detalhe e gera um arquivo final pronto (um executável nativo). Quando o usuário abre esse programa, a CPU o executa diretamente na velocidade máxima do hardware!</li>
</ul>

<table>
  <thead>
    <tr>
      <th>Característica</th>
      <th>Linguagem Compilada (Rust)</th>
      <th>Linguagem Interpretada (ex.: Python)</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong>Momento da tradução</strong></td>
      <td>Antes de rodar (gera binário nativo)</td>
      <td>Durante a execução, linha por linha</td>
    </tr>
    <tr>
      <td><strong>Velocidade de execução</strong></td>
      <td>Ultrarrápida (nível máximo da CPU)</td>
      <td>Mais lenta (custo da tradução ao vivo)</td>
    </tr>
    <tr>
      <td><strong>Detecção de erros</strong></td>
      <td>Antecipada: pega milhares de bugs antes de rodar</td>
      <td>Tardia: muitos erros só explodem quando o usuário usa</td>
    </tr>
    <tr>
      <td><strong>Distribuição</strong></td>
      <td>Um único arquivo executável independente</td>
      <td>Exige instalar o interpretador na máquina</td>
    </tr>
  </tbody>
</table>

<div class="callout info">
  <strong>Por que o Rust é tão especial?</strong> Durante décadas, os programadores precisavam escolher entre duas opções difíceis: usar linguagens super-rápidas (como C e C++), mas perigosas — onde um pequeno descuido causava travamentos e falhas graves de segurança —, ou usar linguagens seguras, porém mais lentas e pesadas na memória. O <strong>Rust</strong> revolucionou a computação ao entregar <strong>velocidade máxima E segurança total de memória ao mesmo tempo</strong>, graças a um compilador genial que atua como seu professor particular!
</div>

<h3>O Ecossistema Rust: <code>rustup</code>, <code>rustc</code> e <code>cargo</code></h3>
<p>Quando instalamos o Rust no computador, três ferramentas trabalham em equipe para nós:</p>
<ol>
  <li><strong><code>rustup</code> (O Instalador e Atualizador):</strong> É a ferramenta que instala o Rust na sua máquina e mantém suas versões sempre atualizadas (basta rodar <code>rustup update</code> no terminal).</li>
  <li><strong><code>rustc</code> (O Compilador Rust):</strong> É o motor de tradução em si. Se você entrega um arquivo <code>ola.rs</code> para o <code>rustc</code>, ele analisa seu código e produz o programa executável. (É exatamente o <code>rustc</code> que roda nos bastidores desta plataforma toda vez que você clica em <em>Executar Código</em>!).</li>
  <li><strong><code>cargo</code> (O Maestro de Projetos):</strong> Em projetos reais com dezenas de arquivos, você não chama o <code>rustc</code> manualmente. Você usa o <code>cargo</code>! Com comandos simples como <code>cargo new</code> (cria um projeto), <code>cargo run</code> (compila e roda), <code>cargo test</code> (executa testes automáticos) e <code>cargo add</code> (baixa bibliotecas prontas da comunidade), ele cuida de toda a organização para você.</li>
</ol>

<h3>Seu Primeiro Código Executável em Rust</h3>
<p>Veja abaixo como é um programa real, completo e funcional em Rust, explicado linha por linha:</p>

<pre><code>// Linhas iniciadas com duas barras são comentários: o computador as ignora!
// Elas servem como anotações para nós, seres humanos.

fn main() {
    // Tudo aqui dentro roda quando o programa inicia:
    println!("Olá, mundo! Meu primeiro programa em Rust!");
    println!("O computador executa uma linha após a outra, de cima para baixo.");
}</code></pre>

<div class="callout tip">
  <strong>O compilador é seu melhor amigo!</strong> Quando você esquecer uma aspa ou um ponto e vírgula, o <code>rustc</code> vai exibir uma mensagem em inglês indicando exatamente o arquivo, o número da linha e muitas vezes até sugerindo a correção pronta. Errar e ler a mensagem do compilador faz parte do dia a dia de todo programador profissional!
</div>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "fn main()",
                meaning: "Define a função principal: o ponto exato onde o computador começa a executar seu programa.",
            },
            SyntaxItem {
                token: "{ ... }",
                meaning: "Chaves que abrem e fecham o bloco de instruções pertencentes ao main.",
            },
            SyntaxItem {
                token: "println!(...)",
                meaning: "Comando (macro) que exibe uma linha de texto na tela (console) e pula para a linha seguinte.",
            },
            SyntaxItem {
                token: "\"texto\"",
                meaning: "Aspas duplas delimitam um texto literal (chamado de string) para o computador exibir exatamente como está.",
            },
            SyntaxItem {
                token: ";",
                meaning: "Ponto e vírgula: encerra uma instrução, avisando ao compilador onde aquela ordem termina.",
            },
        ],
        tips: &[
            "O computador executa as instruções dentro de fn main() em ordem estrita: da primeira linha até a última, de cima para baixo.",
            "Rust diferencia letras maiúsculas de minúsculas (case-sensitive): escrever Println! com P maiúsculo causará erro; use sempre println! em minúsculas.",
            "Sempre que abrir aspas duplas (\"...\"), parênteses (...) ou chaves {...}, certifique-se de fechá-los correspondente.",
            "No mundo real, 99% dos projetos Rust são criados com o comando 'cargo new nome_do_projeto' e executados com 'cargo run'.",
        ],
        qa: &[
            QaItem {
                question: "Eu preciso decorar todos os comandos de uma linguagem para programar?",
                answer: "De jeito nenhum! Nem programadores com 20 anos de experiência decoram tudo. O importante é entender a lógica e os conceitos; detalhes de nomes você ganha com a prática e consultando a documentação e as dicas do próprio compilador.",
            },
            QaItem {
                question: "O que acontece se eu cometer um erro de digitação no código Rust?",
                answer: "Nada vai quebrar no seu computador! O compilador (rustc) simplesmente vai recusar gerar o executável e mostrará uma mensagem detalhada apontando a linha e a coluna exatas onde encontrou o problema.",
            },
            QaItem {
                question: "Qual a diferença prática entre rustc e cargo?",
                answer: "O rustc é o compilador puro (ótimo para compilar um único arquivo .rs isolado, como nos exercícios deste curso). O cargo é o gerenciador completo que organiza pastas, baixa bibliotecas externas e chama o rustc automaticamente para você em projetos reais.",
            },
        ],
        quiz: Quiz {
            question: "Qual é a principal função do compilador Rust (rustc) antes de seu programa poder rodar?",
            options: &[
                "Executar o código linha por linha na internet sem gerar nenhum arquivo.",
                "Traduzir todo o código-fonte (.rs) para código de máquina nativo após verificar se não há erros.",
                "Servir apenas como editor de texto colorido para escrever comentários.",
                "Atualizar o sistema operacional sempre que o computador é ligado.",
            ],
            correct_index: 1,
            explanation: "O compilador rustc analisa todo o seu código-fonte (.rs), garante que todas as regras de tipos e memória foram respeitadas e o traduz antecipadamente para um arquivo executável binário ultrarrápido.",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Dando Vida ao Seu Primeiro Programa!</h4>
<p>Chegou a hora de escrever e compilar seu primeiro código em Rust! No editor ao lado, temos o esqueleto da função <code>fn main()</code> com uma instrução incompleta.</p>
<p>Para concluir esta missão, faça seu programa exibir no console duas mensagens exatas (uma em cada linha):</p>
<ol>
  <li>Na primeira mensagem, exiba: <code>Iniciando minha jornada em Rust!</code></li>
  <li>Logo abaixo, adicione outro <code>println!</code> exibindo: <code>Compilado com sucesso!</code></li>
</ol>
<p>Clique em <strong>▶ Executar Código</strong> para testar a saída e depois em <strong>✔ Verificar Exercício</strong>!</p>
"###,
        starter_code: r###"fn main() {
    // TODO: Complete o primeiro println! e adicione o segundo logo abaixo.
    // Lembre-se de fechar os parênteses e colocar o ponto e vírgula (;) no final!
    println!("Iniciando minha jornada em Rust!");
}
"###,
        test_harness: r###"
#[test]
fn verifica_execucao_sem_panico() {
    main();
}
"###,
        expected_stdout: &[
            "Iniciando minha jornada em Rust!",
            "Compilado com sucesso!",
        ],
        required_patterns: &["fn main()", "println!"],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "A primeira linha com println!(\"Iniciando minha jornada em Rust!\"); já está pronta! Você só precisa adicionar uma segunda linha parecida logo abaixo dela, ainda dentro das chaves { }.",
            "Para imprimir a segunda frase, escreva println!(\"Compilado com sucesso!\"); antes da chave de fechamento }.",
            "Verifique a grafia exata das palavras e garanta que ambas as linhas terminam com );",
        ],
        solution_code: r###"fn main() {
    println!("Iniciando minha jornada em Rust!");
    println!("Compilado com sucesso!");
}
"###,
        solution_explanation: "Dentro do bloco fn main() { ... }, colocamos duas chamadas consecutivas à macro println!. O compilador traduz ambas para instruções nativas que imprimem cada frase seguida de uma quebra de linha, exatamente na ordem de cima para baixo.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 02 — ANATOMIA COMPLETA DE UM PROGRAMA RUST
    // =========================================================================
    Lesson {
        id: "02-ola-mundo-anatomia",
        number: 2,
        track_number: 1,
        track_title: "Trilha 1: Primeiros Passos na Programação (Zero Absoluto)",
        title: "Anatomia Completa de um Programa Rust",
        subtitle: "Desvendando fn main(), chaves, ponto e vírgula, println!, placeholders {} e {:?} e comentários",
        level: "Iniciante Absoluto",
        estimated_minutes: 30,
        theory_html: r###"
<h3>Nada de "Mágica": Entendendo Cada Símbolo</h3>
<p>Quando alguém começa a programar, é comum copiar símbolos como <code>fn</code>, <code>()</code>, <code>{}</code>, <code>!</code> e <code>;</code> sem saber o motivo de cada um existir. Nesta aula vamos colocar nosso programa sob um microscópio para que nenhum caractere seja misterioso para você.</p>

<pre><code>/// Programa demonstrativo da anatomia do Rust.
fn main() {
    // Imprime texto simples e valores formatados:
    println!("Olá, {}! Você está na aula {}.", "Explorador", 2);
    println!("Inspeção técnica (Debug): {:?}", (10, 20));
}</code></pre>

<h3>1. A Porta de Entrada: <code>fn main()</code></h3>
<ul>
  <li><strong><code>fn</code></strong> é a abreviação de <em>function</em> (função). Uma função é simplesmente um conjunto de instruções agrupadas sob um nome.</li>
  <li><strong><code>main</code></strong> significa "principal" em inglês. Todo programa executável em Rust <strong>precisa obrigatoriamente ter uma função chamada <code>main</code></strong>. Pense nela como a porta da frente de um edifício: não importa quantas salas o prédio tenha, a execução sempre entra por <code>fn main()</code>.</li>
  <li><strong><code>()</code></strong> são os parênteses de parâmetros (entradas da função). Como <code>main</code> não recebe nenhum dado externo diretamente aqui, os parênteses ficam vazios.</li>
</ul>

<h3>2. Paredes e Pontos Finais: <code>{ }</code> e <code>;</code></h3>
<ul>
  <li><strong>Chaves <code>{</code> e <code>}</code>:</strong> Delimitam um <strong>bloco de código</strong> (também chamado de <em>escopo</em>). Tudo que está entre a abertura <code>{</code> e o fechamento <code>}</code> pertence à função <code>main</code>. Por convenção universal em Rust, recuamos as linhas internas com <strong>4 espaços</strong> (indentação) para deixar visualmente claro o que está dentro do bloco.</li>
  <li><strong>Ponto e vírgula <code>;</code>:</strong> Funciona como o ponto final de uma frase em português. Ele diz ao compilador: <em>"Esta instrução acabou; agora execute a próxima"</em>. Inclusive, o Rust não liga se você pular linhas extras ou deixar espaços — quem realmente separa uma ordem da outra é o <code>;</code>!</li>
</ul>

<h3>3. Por que <code>println!</code> tem um Ponto de Exclamação <code>!</code>?</h3>
<p>Reparou no <code>!</code> colado em <code>println!</code>? Em Rust, quando um nome termina com <code>!</code>, ele não é uma função comum, e sim uma <strong>macro</strong>.</p>
<p>Qual a diferença prática para você agora? Uma função comum em Rust exige um número fixo e rígido de entradas. Já uma <strong>macro</strong> é um "gerador inteligente de código" que atua durante a compilação: graças a isso, o <code>println!</code> aceita 1, 2, 5 ou 10 valores diferentes, e ainda confere em tempo de compilação se você não esqueceu nenhum valor para preencher o texto!</p>

<div class="callout info">
  <strong><code>print!</code> vs. <code>println!</code>:</strong> Existe também a macro <code>print!("texto");</code> (sem o <code>ln</code> de <em>line</em>). Ela escreve na tela, mas <strong>não pula para a linha de baixo</strong> no final. Já <code>println!</code> sempre adiciona uma quebra de linha automática após imprimir.
</div>

<h3>4. Placeholders (Lacunas): <code>{}</code> vs. <code>{:?}</code></h3>
<p>Raramente queremos imprimir apenas frases estáticas. Na maioria das vezes, queremos inserir números, nomes ou resultados de cálculos no meio de uma frase. Para isso usamos <strong>placeholders</strong> (marcadores de posição) dentro das aspas:</p>

<pre><code>fn main() {
    // O primeiro {} recebe "Ferris", o segundo {} recebe 100:
    println!("Mascote: {} | Energia: {}%", "Ferris", 100);

    // Você até pode fazer contas diretamente nos argumentos!
    println!("2 + 3 é igual a {}", 2 + 3);

    // E o marcador {:?} (Debug)?
    // Estruturas agrupadas, como o par (10, 25), não têm um formato "bonito para usuário final",
    // mas podem ser inspecionadas por programadores usando {:?}:
    println!("Coordenadas no mapa: {:?}", (10, 25));
}</code></pre>

<table>
  <thead>
    <tr>
      <th>Marcador</th>
      <th>Nome em Rust</th>
      <th>Quando usar?</th>
      <th>Exemplo de Saída</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>{}</code></td>
      <td><strong>Display</strong> (Exibição)</td>
      <td>Textos limpos para o usuário final (números, palavras, booleanos).</td>
      <td><code>Olá, Maria</code> (sem aspas)</td>
    </tr>
    <tr>
      <td><code>{:?}</code></td>
      <td><strong>Debug</strong> (Depuração)</td>
      <td>Inspeção técnica para o programador: mostra aspas, listas, pares e detalhes internos.</td>
      <td><code>"Maria"</code> ou <code>(10, 25)</code></td>
    </tr>
    <tr>
      <td><code>{:#?}</code></td>
      <td><strong>Pretty Debug</strong></td>
      <td>Igual ao <code>{:?}</code>, mas quebra linhas e indenta estruturas grandes para facilitar a leitura.</td>
      <td>Estrutura formatada em várias linhas</td>
    </tr>
  </tbody>
</table>

<h3>5. Comentários: Bilhetes para Humanos</h3>
<p>Às vezes queremos deixar explicações no código sem que o compilador tente traduzi-las como ordens. O Rust possui três estilos de comentários:</p>
<ul>
  <li><strong><code>// Comentário de linha</code>:</strong> Tudo após <code>//</code> até o fim daquela linha é ignorado pelo compilador. É o mais usado no dia a dia.</li>
  <li><strong><code>/* Comentário de bloco */</code>:</strong> Ignora tudo entre <code>/*</code> e <code>*/</code>, podendo atravessar várias linhas.</li>
  <li><strong><code>/// Comentário de documentação</code> (três barras!):</strong> Especial do Rust! Usado acima de funções para explicar o que elas fazem. O comando <code>cargo doc</code> lê todos os <code>///</code> do seu projeto e gera automaticamente um site HTML completo de documentação oficial!</li>
</ul>

<div class="callout warn">
  <strong>Erro clássico de iniciante:</strong> Colocar dois marcadores <code>{}</code> dentro da frase, mas passar apenas um valor após a vírgula — por exemplo: <code>println!("{} e {}", 10);</code>. A boa notícia? O compilador Rust detecta isso na hora e avisa exatamente qual marcador ficou faltando!
</div>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "!",
                meaning: "Indica invocação de uma macro (como println! ou format!) em vez de uma função comum.",
            },
            SyntaxItem {
                token: "{}",
                meaning: "Placeholder de Display: lacuna substituída pelo próximo argumento formatado para leitura humana.",
            },
            SyntaxItem {
                token: "{:?}",
                meaning: "Placeholder de Debug: lacuna que exibe a representação técnica/interna de valores e coleções.",
            },
            SyntaxItem {
                token: "//",
                meaning: "Inicia um comentário de linha simples, totalmente ignorado pelo compilador.",
            },
            SyntaxItem {
                token: "///",
                meaning: "Comentário de documentação (Doc Comment) usado pelo cargo doc para gerar documentação HTML.",
            },
        ],
        tips: &[
            "Se você realmente quiser imprimir os caracteres '{' ou '}' literais na tela dentro de um println!, basta duplicá-los: println!(\"Chaves: {{ e }}\");",
            "Use {:?} sempre que o compilador reclamar que um tipo 'doesn't implement std::fmt::Display' ao tentar imprimi-lo com {}.",
            "Bons comentários explicam o PORQUÊ de uma regra ou decisão, não o óbvio (evite comentar '// soma 1' acima de uma soma simples).",
            "No Rust real, a ferramenta 'rustfmt' (ou 'cargo fmt') formata automaticamente os espaços e chaves de todo o seu código seguindo o padrão oficial da comunidade.",
        ],
        qa: &[
            QaItem {
                question: "O que acontece se eu esquecer o ponto de exclamação e escrever println(\"oi\")?",
                answer: "O compilador exibirá um erro dizendo que não encontrou uma função chamada 'println' e dirá explicitamente: 'help: use `!` to invoke the macro: `println!`'. É um dos lembretes mais amigáveis do rustc!",
            },
            QaItem {
                question: "Os comentários deixam meu programa final mais lento ou mais pesado?",
                answer: "Não! Comentários com // e /* */ são completamente descartados na primeira etapa da compilação. O executável binário gerado não guarda nenhum rastro deles e roda exatamente na mesma velocidade.",
            },
            QaItem {
                question: "Por que (10, 25) precisa de {:?} e não funciona com {}?",
                answer: "Porque não existe uma única maneira universal de mostrar um par de dados para um usuário final (deveria ser '10 e 25'? '10, 25'? '[10; 25]'?). O Rust prefere não adivinhar no Display ({}), reservando o formato padrão '(10, 25)' para o modo técnico de Debug ({:?}).",
            },
        ],
        quiz: Quiz {
            question: "Qual linha abaixo imprime corretamente o texto 'Pontos: 50 | Posicao: (3, 7)' usando placeholders do Rust?",
            options: &[
                "println(\"Pontos: {} | Posicao: {}\", 50, (3, 7));",
                "println!(\"Pontos: {} | Posicao: {:?}\", 50, (3, 7));",
                "println!(\"Pontos: {} | Posicao: {:?}\", 50);",
                "println!('Pontos: {} | Posicao: {:?}', 50, (3, 7));",
            ],
            correct_index: 1,
            explanation: "Precisamos do '!' em println!, aspas duplas para o texto de formatação, '{}' (Display) para o número 50, '{:?}' (Debug) para o par (3, 7) e ambos os argumentos separados por vírgula!",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Painel de Telemetria com Placeholders</h4>
<p>O código inicial abaixo tenta exibir o painel de telemetria de uma sonda espacial, mas está incompleto e faltam os placeholders corretos.</p>
<p>Complete e ajuste os comandos <code>println!</code> dentro de <code>fn main()</code> usando <strong>obrigatoriamente placeholders</strong> (<code>{}</code> e <code>{:?}</code>) para exibir estas 3 linhas exatas:</p>
<ol>
  <li><code>Missao: Explorador Rust</code> (passando <code>"Explorador Rust"</code> em um placeholder <code>{}</code>)</li>
  <li><code>Nivel atual: 2 de 50</code> (passando os números <code>2</code> e <code>50</code> em dois placeholders <code>{}</code>)</li>
  <li><code>Coordenadas: (10, 25)</code> (passando o par <code>(10, 25)</code> em um placeholder de Debug <code>{:?}</code>)</li>
</ol>
"###,
        starter_code: r###"fn main() {
    // 1. Complete usando o placeholder {} para inserir o nome da missão:
    println!("Missao: {}", "Explorador Rust");

    // 2. TODO: Imprima "Nivel atual: 2 de 50" passando 2 e 50 como argumentos de dois {}:
    println!("Nivel atual: ...");

    // 3. TODO: Imprima "Coordenadas: (10, 25)" usando o placeholder de Debug {:?} com (10, 25):
}
"###,
        test_harness: r###"
#[test]
fn verifica_painel_telemetria() {
    main();
}
"###,
        expected_stdout: &[
            "Missao: Explorador Rust",
            "Nivel atual: 2 de 50",
            "Coordenadas: (10, 25)",
        ],
        required_patterns: &["println!", "{}", "{:?}"],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Para a segunda linha, use dois marcadores {} na frase: println!(\"Nivel atual: {} de {}\", 2, 50);",
            "Para a terceira linha, lembre-se de que o par (10, 25) precisa do marcador de Debug {:?} dentro das aspas.",
            "A terceira linha ficará: println!(\"Coordenadas: {:?}\", (10, 25));",
        ],
        solution_code: r###"fn main() {
    println!("Missao: {}", "Explorador Rust");
    println!("Nivel atual: {} de {}", 2, 50);
    println!("Coordenadas: {:?}", (10, 25));
}
"###,
        solution_explanation: "Usamos '{}' (Display) para formatar texto e números inteiros diretamente para leitura humana, e '{:?}' (Debug) para inspecionar a tupla (10, 25). Cada placeholder dentro da string de formato corresponde, na ordem, a um argumento passado após a vírgula.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 03 — VARIÁVEIS, MUTABILIDADE, CONSTANTES E SHADOWING
    // =========================================================================
    Lesson {
        id: "03-variaveis-mutabilidade",
        number: 3,
        track_number: 1,
        track_title: "Trilha 1: Primeiros Passos na Programação (Zero Absoluto)",
        title: "Caixas na Memória: Variáveis, Mutabilidade e Shadowing",
        subtitle: "Como guardar dados na memória RAM com let, let mut, const e por que a imutabilidade evita bugs",
        level: "Iniciante Absoluto",
        estimated_minutes: 35,
        theory_html: r###"
<h3>O que é uma Variável? Caixas Etiquetadas na Memória RAM</h3>
<p>Até agora, nosso programa apenas imprimiu valores e os esqueceu imediatamente. Mas qualquer programa útil — um jogo, um aplicativo bancário, um editor de fotos — precisa <strong>lembrar informações</strong> enquanto funciona: qual é o nome do jogador? Quantas moedas ele tem? Qual é o saldo da conta?</p>

<p>Para guardar dados temporariamente enquanto um programa roda, o computador usa a <strong>Memória RAM</strong> (pense nela como uma imensa estante cheia de gavetas numeradas e ultrarrápidas). Uma <strong>variável</strong> nada mais é do que uma <em>caixa com uma etiqueta legível</em> que colocamos nessa estante para guardar um valor e consultá-lo depois pelo nome!</p>

<div class="mem-diagram"><pre>
 Memória RAM do Programa:
 +--------------------+     +--------------------+
 | Etiqueta: jogador  |     | Etiqueta: moedas   |
 | Valor:   "Ana"     |     | Valor:    150      |
 | Trava:   LACRADA   |     | Trava:    ABERTA   |
 +--------------------+     +--------------------+
   (criada com `let`)         (criada com `let mut`)
</pre></div>

<h3>Criando Variáveis com <code>let</code> e a Imutabilidade por Padrão</h3>
<p>Em Rust, criamos uma variável usando a palavra-chave <code>let</code> ("deixe que / associe"):</p>

<pre><code>fn main() {
    let nome_jogador = "Ana";
    let nivel = 1;
    println!("Jogadora: {} | Nível: {}", nome_jogador, nivel);
}</code></pre>

<p>Repare no estilo do nome <code>nome_jogador</code>: em Rust, nomes de variáveis sempre usam letras minúsculas separadas por sublinhado (<code>_</code>), convenção chamada de <strong><code>snake_case</code></strong>.</p>

<p>Agora vem uma das ideias mais brilhantes do Rust. O que acontece se tentarmos alterar o valor de <code>nivel</code> na linha seguinte?</p>

<pre><code>fn main() {
    let nivel = 1;
    nivel = 2; // ❌ ERRO DE COMPILAÇÃO! (error[E0384]: cannot assign twice to immutable variable)
}</code></pre>

<p><strong>Em Rust, toda variável criada com <code>let</code> é IMUTÁVEL por padrão!</strong> Uma vez que você guardou um valor na caixa, a caixa é lacrada.</p>

<div class="callout info">
  <strong>Por que imutável por padrão?! Isso não atrapalha?</strong> Pelo contrário: isso salva horas da sua vida! Em outras linguagens onde tudo pode mudar a qualquer momento, um dos bugs mais difíceis de rastrear acontece quando uma parte distante de um sistema altera acidentalmente um valor que outra parte achava que estava fixo. Em Rust, 80% das variáveis que criamos na prática não precisam mudar depois de calculadas — e mantê-las lacradas garante segurança total (especialmente quando o computador executa várias tarefas em paralelo!).
</div>

<h3>Abrindo a Trava: Mutabilidade Explícita com <code>let mut</code></h3>
<p>É claro que muitos valores <em>precisam</em> mudar ao longo do programa (a pontuação de um jogo, um contador, o saldo após uma compra). Quando você <strong>quiser</strong> que uma variável possa ter seu valor alterado, basta declarar essa intenção explicitamente com <strong><code>let mut</code></strong> (de <em>mutable</em>, mutável):</p>

<pre><code>fn main() {
    let mut energia = 100; // Caixa com trava aberta!
    println!("Energia inicial: {}", energia);

    energia = 75; // ✅ Permitido! Alteramos o valor dentro da mesma caixa.
    println!("Após correr: {}", energia);

    energia = energia + 10; // ✅ Lê o 75 atual, soma 10 e guarda 85 na caixa!
    println!("Após descansar: {}", energia);
}</code></pre>

<p>Perceba como o código fica transparente para quem lê: bateu o olho em <code>let taxa = 5;</code>, você tem 100% de certeza matemática de que <code>taxa</code> será <code>5</code> até o fim. Bateu o olho em <code>let mut saldo = 100;</code>, você já sabe que esse valor sofrerá alterações nas próximas linhas!</p>

<h3>Constantes (<code>const</code>): Regras Universais do Programa</h3>
<p>Além das variáveis imutáveis com <code>let</code>, o Rust possui as <strong>constantes</strong>, declaradas com <code>const</code>. Elas representam valores fixos conhecidos antes mesmo do programa rodar (como a gravidade da Terra, o número máximo de jogadores ou uma taxa fixa):</p>

<pre><code>// Constantes podem viver FORA do fn main(), visíveis no arquivo inteiro!
// Convenção: LETRAS_MAIUSCULAS (SCREAMING_SNAKE_CASE) e tipo obrigatório (: i32)
const VIDAS_INICIAIS: i32 = 3;

fn main() {
    println!("Todo jogador começa com {} vidas.", VIDAS_INICIAIS);
}</code></pre>

<ul>
  <li>Constantes <strong>nunca</strong> podem usar <code>mut</code> — são eternamente imutáveis.</li>
  <li>Exigem que informemos o tipo do dado após dois-pontos (como <code>: i32</code> para número inteiro, que estudaremos a fundo na próxima aula).</li>
  <li>Usam nomes em <code>MAIUSCULAS_COM_SUBLINHADO</code>.</li>
</ul>

<h3>Shadowing (Sombreamento): Criando uma Nova Caixa com o Mesmo Nome</h3>
<p>O Rust tem um superpoder muito elegante chamado <strong>Shadowing</strong> ("sombreamento"). Você pode escrever <code>let</code> novamente usando o <em>mesmo nome</em> de uma variável anterior! Isso não altera a caixa antiga: cria uma <strong>nova caixa</strong> que passa a "fazer sombra" sobre a anterior dali em diante:</p>

<pre><code>fn main() {
    let preco = 100;
    // Criamos uma NOVA variável `preco` a partir da antiga, e ela volta a ser imutável!
    let preco = preco + 20;
    println!("Preço com imposto: {}", preco); // Imprime 120

    // Melhor ainda: com Shadowing podemos até MUDAR O TIPO do dado sem inventar nomes feios
    // como `texto_espacos` e `numero_espacos`!
    let espacos = "   ";          // Aqui `espacos` é um texto
    let espacos = espacos.len();  // Agora `espacos` é o número 3! (Com `let mut` isso daria erro!)
    println!("Quantidade de espaços: {}", espacos);
}</code></pre>

<table>
  <thead>
    <tr>
      <th>Característica</th>
      <th>Mutabilidade (<code>let mut x</code>)</th>
      <th>Shadowing (novo <code>let x</code>)</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong>Como atualiza?</strong></td>
      <td><code>x = novo_valor;</code> (sem <code>let</code>)</td>
      <td><code>let x = novo_valor;</code> (repete o <code>let</code>)</td>
    </tr>
    <tr>
      <td><strong>O que ocorre na memória?</strong></td>
      <td>Reaproveita e modifica a mesma caixa</td>
      <td>Cria uma nova variável com a mesma etiqueta</td>
    </tr>
    <tr>
      <td><strong>Continua mutável depois?</strong></td>
      <td>Sim, até o fim do bloco</td>
      <td>Não! Volta a ficar lacrada (imutável)</td>
    </tr>
    <tr>
      <td><strong>Pode mudar o tipo do dado?</strong></td>
      <td><strong>Não!</strong> (texto não vira número)</td>
      <td><strong>Sim!</strong> Ideal para converter dados em etapas</td>
    </tr>
  </tbody>
</table>

<div class="callout tip">
  <strong>Regra prática de ouro:</strong> Comece sempre declarando suas variáveis apenas com <code>let</code>. Se mais adiante precisar atualizar o valor repetidas vezes (por exemplo, um contador), adicione <code>mut</code>. Se quiser apenas transformar um valor em uma ou duas etapas e depois travá-lo novamente, use <em>Shadowing</em>!
</div>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "let nome = valor;",
                meaning: "Cria uma variável imutável (lacrada) associando um nome a um valor na memória.",
            },
            SyntaxItem {
                token: "let mut nome = valor;",
                meaning: "Cria uma variável mutável, permitindo alterar seu valor posteriormente com 'nome = outro_valor;'.",
            },
            SyntaxItem {
                token: "=",
                meaning: "Operador de atribuição: lê-se 'recebe' (guarda o resultado da direita dentro da variável da esquerda).",
            },
            SyntaxItem {
                token: "const NOME: i32 = 10;",
                meaning: "Declara uma constante global/local avaliada em tempo de compilação, com tipo explícito obrigatório.",
            },
            SyntaxItem {
                token: "let x = x + 1;",
                meaning: "Shadowing: declara uma nova variável imutável 'x' calculada a partir do valor do 'x' anterior.",
            },
        ],
        tips: &[
            "Em programação, o sinal '=' NÃO significa igualdade matemática, e sim ATRIBUIÇÃO ('guarde o valor da direita na caixa da esquerda'). Por isso 'pontos = pontos + 10;' faz total sentido!",
            "Se você criar uma variável e não usá-la em lugar nenhum, o Rust mostrará um aviso amigável ('unused variable'). Se for intencional, comece o nome com sublinhado: 'let _rascunho = 10;'.",
            "Se você colocar 'let mut' em uma variável mas nunca alterar o valor dela, o compilador também avisará ('variable does not need to be mutable') para manter seu código limpo.",
            "Jamais tente mudar o tipo de uma variável 'let mut' (ex.: guardar texto onde antes havia um número). Para transformar tipos mantendo o nome, use Shadowing ('let x = ...').",
        ],
        qa: &[
            QaItem {
                question: "Qual a diferença entre uma variável imutável (let) e uma constante (const)?",
                answer: "Uma constante (const) precisa ter seu valor conhecido já durante a compilação (não pode guardar o resultado de algo digitado pelo usuário na hora) e exige anotação de tipo explícita. Já uma variável imutável (let) pode receber um valor calculado enquanto o programa roda — ela apenas não pode mais mudar depois de criada!",
            },
            QaItem {
                question: "Usar Shadowing desperdiça memória criando várias caixas?",
                answer: "Na prática, não! O otimizador do compilador Rust (baseado no LLVM) é extremamente inteligente e reaproveita os registradores da CPU automaticamente quando percebe que a versão anterior da variável não será mais usada.",
            },
            QaItem {
                question: "Por que o código 'let mut x = 5; x = \"cinco\";' não compila mesmo tendo 'mut'?",
                answer: "Porque 'mut' permite trocar o CONTEÚDO da caixa, mas não o FORMATO da caixa! Uma caixa criada para guardar um número inteiro só aceita números inteiros. Se quiser criar uma nova caixa de texto com o mesmo nome, use Shadowing: 'let x = \"cinco\";'.",
            },
        ],
        quiz: Quiz {
            question: "O que acontece ao tentar compilar o código: `let saldo = 100; saldo = 150;`?",
            options: &[
                "O programa compila normalmente e saldo passa a valer 150.",
                "O programa compila, mas saldo continua valendo 100 em silêncio.",
                "O compilador recusa o código com erro E0384, pois variáveis criadas apenas com `let` são imutáveis por padrão.",
                "O programa apaga a variável saldo da memória.",
            ],
            correct_index: 2,
            explanation: "Em Rust, `let saldo = 100;` cria uma variável imutável. Tentar reatribuir `saldo = 150;` gera o erro de compilação E0384 em tempo de compilação, protegendo você contra mutações acidentais. Para permitir a alteração, seria necessário declarar `let mut saldo = 100;`.",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Calculando Pontuação com <code>const</code>, <code>let mut</code> e Shadowing</h4>
<p>O código inicial abaixo contém um bug clássico de imutabilidade! Siga os 3 passos para consertá-lo e concluir o cálculo da fase:</p>
<ol>
  <li>Fora do <code>main</code>, mantenha (ou confira) a constante <code>const BONUS_FASE: i32 = 50;</code>.</li>
  <li>Dentro de <code>fn main()</code>, torne a variável <code>pontos</code> <strong>mutável</strong> (<code>let mut</code>) para que a linha <code>pontos = pontos + BONUS_FASE;</code> funcione sem erro.</li>
  <li>Em seguida, aplique <strong>Shadowing</strong> criando uma nova variável imutável chamada <code>pontos</code> que guarde o dobro do valor atual (<code>let pontos = pontos * 2;</code>) e imprima exatamente: <code>Pontuacao final: 300</code>.</li>
</ol>
"###,
        starter_code: r###"const BONUS_FASE: i32 = 50;

fn main() {
    // 1. TODO: Corrija a declaração abaixo para permitir mutação:
    let pontos = 100;
    pontos = pontos + BONUS_FASE;

    // 2. TODO: Use Shadowing (`let pontos = ...`) para dobrar o valor de `pontos`
    // (multiplicando por 2 com `* 2`) e travá-lo novamente como imutável:

    println!("Pontuacao final: {}", pontos);
}
"###,
        test_harness: r###"
#[test]
fn verifica_constante_e_execucao() {
    assert_eq!(BONUS_FASE, 50, "A constante BONUS_FASE deve continuar valendo 50");
    main();
}
"###,
        expected_stdout: &["Pontuacao final: 300"],
        required_patterns: &["const BONUS_FASE", "let mut pontos", "let pontos ="],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Na primeira declaração dentro de main(), troque 'let pontos = 100;' por 'let mut pontos = 100;'. Assim a soma com BONUS_FASE passará a valer 150.",
            "Logo abaixo da soma, faça o shadowing escrevendo novamente 'let' (sem mut!): let pontos = pontos * 2;",
            "100 + 50 resulta em 150, e 150 * 2 resulta em 300, imprimindo 'Pontuacao final: 300'!",
        ],
        solution_code: r###"const BONUS_FASE: i32 = 50;

fn main() {
    let mut pontos = 100;
    pontos = pontos + BONUS_FASE;

    let pontos = pontos * 2;

    println!("Pontuacao final: {}", pontos);
}
"###,
        solution_explanation: "Usamos 'const BONUS_FASE: i32 = 50;' para o valor fixo conhecido em compilação, 'let mut pontos = 100;' para permitir somar o bônus na mesma variável (chegando a 150), e por fim Shadowing ('let pontos = pontos * 2;') para transformar o resultado em 300 e torná-lo imutável novamente.",
        related_project_id: None,
    },

    // =========================================================================
    // AULA 04 — TIPOS DE DADOS FUNDAMENTAIS
    // =========================================================================
    Lesson {
        id: "04-tipos-primitivos",
        number: 4,
        track_number: 1,
        track_title: "Trilha 1: Primeiros Passos na Programação (Zero Absoluto)",
        title: "Tipos de Dados Fundamentais",
        subtitle: "Inteiros (i32, u32, usize), decimais (f64), booleanos, caracteres Unicode (char), tuplas e arrays",
        level: "Iniciante Absoluto",
        estimated_minutes: 40,
        theory_html: r###"
<h3>Por Que os "Tipos de Dados" Existem?</h3>
<p>Lembra que, na memória RAM, absolutamente tudo é guardado como sequências de bits (zeros e uns)? Surge uma pergunta crucial: se na memória estiver gravada a sequência <code>01000001</code>, isso representa o número inteiro <strong>65</strong> ou a letra maiúscula <strong>'A'</strong>?</p>

<p>Quem responde a essa pergunta é o <strong>Tipo de Dado</strong>! Em Rust, toda variável tem um tipo bem definido em tempo de compilação (dizemos que Rust tem <em>tipagem estática e forte</em>). O tipo diz duas coisas fundamentais ao compilador:</p>
<ol>
  <li><strong>Quantos bytes de espaço</strong> reservar na memória RAM para aquela caixa.</li>
  <li><strong>Quais operações fazem sentido</strong> com aquele valor (você pode dividir dois números, mas não faz sentido dividir a palavra <code>"banana"</code> por <code>3</code>!).</li>
</ol>

<p>Na maioria das vezes, o Rust descobre o tipo sozinho olhando para o valor (<strong>inferência de tipos</strong>), mas também podemos — e muitas vezes queremos — escrever o tipo explicitamente após dois-pontos (<code>:</code>):</p>

<pre><code>let quantidade = 42;          // Inferência automática: o Rust deduz `i32`
let idade: u32 = 28;          // Anotação explícita: inteiro sem sinal de 32 bits</code></pre>

<h3>1. Números Inteiros (Sem Casas Decimais)</h3>
<p>Em Rust, escolhemos o tipo inteiro combinando uma letra inicial com o tamanho em bits:</p>
<ul>
  <li>Letra <strong><code>i</code></strong> (<em>integer / signed</em> — <strong>com sinal</strong>): aceita números <strong>positivos, zero e negativos</strong> (ex.: temperatura <code>-15</code>, saldo <code>-50</code>).</li>
  <li>Letra <strong><code>u</code></strong> (<em>unsigned</em> — <strong>sem sinal</strong>): aceita apenas números <strong>zero ou positivos</strong> (ex.: idade <code>28</code>, quantidade de itens no estoque <code>500</code>). Como não gasta espaço com negativos, consegue ir até o dobro do valor positivo!</li>
</ul>

<table>
  <thead>
    <tr>
      <th>Tamanho</th>
      <th>Com Sinal (Negativos e Positivos)</th>
      <th>Sem Sinal (Apenas &gt;= 0)</th>
      <th>Faixa de Valores (Exemplos)</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>8 bits (1 byte)</td>
      <td><code>i8</code></td>
      <td><code>u8</code></td>
      <td><code>i8</code>: -128 a 127 | <code>u8</code>: 0 a 255</td>
    </tr>
    <tr>
      <td>16 bits (2 bytes)</td>
      <td><code>i16</code></td>
      <td><code>u16</code></td>
      <td><code>u16</code>: 0 a 65.535</td>
    </tr>
    <tr>
      <td><strong>32 bits (4 bytes)</strong></td>
      <td><strong><code>i32</code> (padrão do Rust!)</strong></td>
      <td><code>u32</code></td>
      <td><code>i32</code>: ~ -2,1 bilhões a +2,1 bilhões</td>
    </tr>
    <tr>
      <td>64 bits (8 bytes)</td>
      <td><code>i64</code></td>
      <td><code>u64</code></td>
      <td>Até quintilhões!</td>
    </tr>
    <tr>
      <td>128 bits (16 bytes)</td>
      <td><code>i128</code></td>
      <td><code>u128</code></td>
      <td>Números astronômicos / criptografia</td>
    </tr>
    <tr>
      <td>Arquitetura da CPU</td>
      <td><code>isize</code></td>
      <td><strong><code>usize</code></strong></td>
      <td>64 bits em PCs modernos (usado para índices e tamanhos na memória!)</td>
    </tr>
  </tbody>
</table>

<div class="callout tip">
  <strong>Dica visual incrível do Rust:</strong> Para escrever números grandes sem errar a contagem de zeros, você pode usar sublinhados (<code>_</code>) como separadores visuais! Para o Rust, <code>1_000_000</code> é exatamente igual a <code>1000000</code> (um milhão), mas cem vezes mais fácil de ler!
</div>

<h3>2. Ponto Flutuante: Números com Casas Decimais (<code>f64</code> e <code>f32</code>)</h3>
<p>Para medidas contínuas com vírgula (que em programação sempre escrevemos com <strong>ponto</strong>, padrão americano, como <code>3.14</code> ou <code>9.99</code>), usamos tipos de ponto flutuante:</p>
<ul>
  <li><strong><code>f64</code> (padrão do Rust — 64 bits):</strong> Dupla precisão, altíssima exatidão e velocidade excelente nos processadores atuais.</li>
  <li><strong><code>f32</code> (32 bits):</strong> Precisão simples, usado principalmente em placas de vídeo (jogos 3D e IA) para economizar metade da memória.</li>
</ul>
<pre><code>let temperatura: f64 = 23.5;
let altura = 1.78; // O Rust infere `f64` automaticamente!</code></pre>

<h3>3. Booleanos (<code>bool</code>) e Caracteres Unicode (<code>char</code>)</h3>
<ul>
  <li><strong><code>bool</code> (1 byte):</strong> Só admite dois estados no universo: <code>true</code> (verdadeiro) ou <code>false</code> (falso). É a base de toda tomada de decisão que faremos na Trilha 2!</li>
  <li><strong><code>char</code> (4 bytes!):</strong> Representa <strong>um único caractere</strong> e usa <strong>aspas simples</strong> (<code>'A'</code>), diferente de textos inteiros que usam aspas duplas (<code>"texto"</code>). Em linguagens antigas como C, um <code>char</code> tinha apenas 1 byte e só cabia o alfabeto inglês sem acentos. Em Rust, o <code>char</code> ocupa <strong>4 bytes</strong> completos (padrão Unicode!), suportando nativamente letras acentuadas (<code>'ã'</code>, <code>'ç'</code>), ideogramas japoneses (<code>'錆'</code>) e até emojis como o nosso mascote caranguejo Ferris: <code>'🦀'</code>!</li>
</ul>

<pre><code>let sistema_ativo: bool = true;
let inicial: char = 'R';
let mascote: char = '🦀';</code></pre>

<h3>4. Tipos Compostos: Agrupando Valores com Tuplas e Arrays</h3>
<p>E quando queremos guardar vários valores juntos na mesma variável? O Rust oferece dois agrupadores primitivos de tamanho fixo:</p>

<h4>A) Tuplas — Tamanho Fixo, Tipos Misturados</h4>
<p>Uma <strong>tupla</strong> agrupa uma quantidade fixa de valores entre parênteses <code>(...)</code>, e cada posição pode ter um <strong>tipo diferente</strong>:</p>
<pre><code>fn main() {
    // Uma tupla com (texto, inteiro, decimal, booleano):
    let sonda: (&amp;str, u32, f64, bool) = ("Voyager", 1977, 17.0, true);

    // Forma 1 de ler: acessando a posição pelo ponto (.0, .1, .2...) — começa do ZERO!
    println!("Nome: {} | Ano: {}", sonda.0, sonda.1);

    // Forma 2 de ler: Desestruturação (desempacota tudo em variáveis de uma vez!)
    let (nome, ano, velocidade, ativa) = sonda;
    println!("{} viaja a {} km/s (ativa: {})", nome, velocidade, ativa);
}</code></pre>

<h4>B) Arrays (<code>[T; N]</code>) — Tamanho Fixo, TODOS do Mesmo Tipo</h4>
<p>Um <strong>array</strong> guarda uma sequência fixa de elementos entre colchetes <code>[...]</code>, onde <strong>todos obrigatoriamente têm o mesmo tipo</strong>. Sua assinatura de tipo escreve-se <code>[Tipo; Quantidade]</code>:</p>

<pre><code>fn main() {
    // Array de 4 números f64:
    let leituras: [f64; 4] = [19.5, 21.0, 22.8, 20.1];

    // Atalho útil: cria um array com cinco zeros [0, 0, 0, 0, 0]
    let zeros = [0; 5];

    // Acessamos usando colchetes [índice], SEMPRE COMEÇANDO DO ZERO!
    println!("Primeira leitura: {}", leituras[0]); // 19.5
    println!("Última leitura: {}", leituras[3]);   // 20.1
    println!("Total de itens: {}", leituras.len()); // 4 (retorna um `usize`!)
    println!("Zeros: {:?}", zeros);
}</code></pre>

<div class="callout warn">
  <strong>Em programação, contamos a partir do ZERO!</strong> Em um array de 3 itens <code>[10, 20, 30]</code>, os índices válidos são <code>[0]</code>, <code>[1]</code> e <code>[2]</code>. Se você tentar acessar <code>[3]</code>, linguagens inseguras como C leem lixo secreto da memória vizinha (causando falhas de segurança gravíssimas!). O Rust <strong>jamais</strong> permite isso: ele bloqueia na compilação quando possível ou encerra o programa de forma limpa e segura imediatamente (*bounds checking*).
</div>
"###,
        syntax_xray: &[
            SyntaxItem {
                token: "let n: u32 = 10;",
                meaning: "Anotação explícita de tipo (: u32) garantindo um inteiro sem sinal de 32 bits.",
            },
            SyntaxItem {
                token: "'🦀'",
                meaning: "Aspas simples definem um único caractere Unicode (tipo char, 4 bytes na memória).",
            },
            SyntaxItem {
                token: "(a, b, c)",
                meaning: "Tupla de tamanho fixo capaz de agrupar valores de tipos diferentes; acessada com .0, .1, .2.",
            },
            SyntaxItem {
                token: "[f64; 3]",
                meaning: "Tipo de um Array de tamanho fixo contendo exatamente 3 elementos do tipo f64.",
            },
            SyntaxItem {
                token: "arr[0]",
                meaning: "Indexação baseada em zero: acessa o primeiro elemento do array 'arr'.",
            },
        ],
        tips: &[
            "Na dúvida sobre qual tipo numérico usar para contas gerais do dia a dia, os padrões do Rust — i32 para inteiros e f64 para decimais — são excelentes escolhas.",
            "Não confunda aspas simples com aspas duplas! 'A' é um caractere único (char); \"A\" é um texto (&str).",
            "Ao anotar um número f64 literal, inclua sempre o ponto decimal (escreva 10.0 em vez de 10, pois 10 sem ponto é considerado um número inteiro!).",
            "Arrays têm tamanho fixo decidido na compilação (ótimo para dias da semana, coordenadas [x, y, z]). Mais à frente conheceremos o Vec<T>, que cresce e diminui dinamicamente!",
        ],
        qa: &[
            QaItem {
                question: "Por que os índices em programação começam no 0 e não no 1?",
                answer: "Porque o índice representa a DISTÂNCIA (deslocamento ou 'offset') a partir do início do array na memória RAM! O primeiro elemento está a 0 posições de distância do começo (índice 0); o segundo está a 1 posição de distância (índice 1), e assim por diante.",
            },
            QaItem {
                question: "Posso somar um número inteiro i32 diretamente com um decimal f64 em Rust?",
                answer: "Não automaticamente! O Rust nunca faz conversões silenciosas entre tipos numéricos diferentes (evitando perdas sutis de precisão). Na próxima aula aprenderemos a converter tipos explicitamente com a palavra-chave 'as'.",
            },
            QaItem {
                question: "O que é a tupla vazia '()' que às vezes aparece em mensagens do compilador?",
                answer: "Em Rust, '()' chama-se tipo 'unit' (unidade). Ele representa um agrupamento vazio — é o que funções que apenas realizam uma ação (como println! ou fn main()) devolvem quando não têm nenhum valor útil para retornar.",
            },
        ],
        quiz: Quiz {
            question: "Dado o array `let temperaturas: [f64; 3] = [18.5, 22.0, 25.4];`, qual expressão acessa o ÚLTIMO elemento (`25.4`) e qual é a característica correta do tipo `char` em Rust?",
            options: &[
                "`temperaturas[3]` e o `char` ocupa 1 byte usando aspas duplas.",
                "`temperaturas[2]` e o `char` ocupa 4 bytes (Unicode) usando aspas simples.",
                "`temperaturas.2` e o `char` ocupa 4 bytes usando aspas duplas.",
                "`temperaturas[1]` e o `char` só aceita letras sem acento.",
            ],
            correct_index: 1,
            explanation: "Como a indexação começa em 0, os 3 elementos estão nos índices 0, 1 e 2 — portanto o último é `temperaturas[2]` (notação `.2` é exclusiva de tuplas!). Além disso, o `char` em Rust usa aspas simples (`'a'`, `'🦀'`) e ocupa 4 bytes para representar qualquer caractere Unicode.",
        },
        exercise_prompt_html: r###"
<h4>Desafio: Ficha Técnica Tipada da Estação Meteorológica</h4>
<p>Complete o código no editor declarando e utilizando os tipos primitivos e compostos que acabamos de estudar:</p>
<ol>
  <li>Complete a variável <code>icone</code> com o tipo <code>char</code> guardando o caractere <code>'🦀'</code> (com aspas simples!).</li>
  <li>Crie uma tupla chamada <code>estacao</code> com os valores <code>("Andes", 4200, true)</code> representando nome, altitude e status ativo.</li>
  <li>Crie um array chamado <code>leituras</code> com anotação explícita <code>[f64; 3]</code> contendo <code>[12.5, 15.0, 11.8]</code>.</li>
  <li>Exiba as 3 linhas exatas no console usando os dados criados:
    <ul>
      <li><code>Estacao: Andes | Altitude: 4200m | Ativa: true</code></li>
      <li><code>Icone do sistema: 🦀</code></li>
      <li><code>Primeira leitura: 12.5 | Ultima leitura: 11.8</code></li>
    </ul>
  </li>
</ol>
"###,
        starter_code: r###"fn main() {
    // 1. TODO: Declare `icone` do tipo `char` com o valor '🦀':
    let icone: char = '🦀';

    // 2. TODO: Crie a tupla `estacao` com ("Andes", 4200, true):
    let estacao: (&str, u32, bool) = ("Andes", 4200, true);

    // 3. TODO: Crie o array `leituras` do tipo [f64; 3] com [12.5, 15.0, 11.8]:

    // 4. TODO: Imprima as 3 linhas pedidas acessando os campos da tupla (.0, .1, .2)
    // e os índices do array ([0] e [2]):
    println!(
        "Estacao: {} | Altitude: {}m | Ativa: {}",
        estacao.0, estacao.1, estacao.2
    );
    println!("Icone do sistema: {}", icone);
}
"###,
        test_harness: r###"
#[test]
fn verifica_tipos_primitivos() {
    main();
}
"###,
        expected_stdout: &[
            "Estacao: Andes | Altitude: 4200m | Ativa: true",
            "Icone do sistema: 🦀",
            "Primeira leitura: 12.5 | Ultima leitura: 11.8",
        ],
        required_patterns: &["char", "[f64; 3]", "estacao.0", "leituras[0]", "leituras[2]"],
        forbidden_patterns: &["todo!()", "unimplemented!()"],
        hints: &[
            "Declare o array exatamente assim: let leituras: [f64; 3] = [12.5, 15.0, 11.8];",
            "Em um array de 3 elementos, o primeiro está no índice [0] (leituras[0]) e o último está no índice [2] (leituras[2]).",
            "Adicione o último println!: println!(\"Primeira leitura: {} | Ultima leitura: {}\", leituras[0], leituras[2]);",
        ],
        solution_code: r###"fn main() {
    let icone: char = '🦀';
    let estacao: (&str, u32, bool) = ("Andes", 4200, true);
    let leituras: [f64; 3] = [12.5, 15.0, 11.8];

    println!(
        "Estacao: {} | Altitude: {}m | Ativa: {}",
        estacao.0, estacao.1, estacao.2
    );
    println!("Icone do sistema: {}", icone);
    println!(
        "Primeira leitura: {} | Ultima leitura: {}",
        leituras[0], leituras[2]
    );
}
"###,
        solution_explanation: "Declaramos um char Unicode de 4 bytes ('🦀'), uma tupla heterogênea (&str, u32, bool) acessada por ponto (.0, .1, .2) e um array homogêneo [f64; 3] indexado a partir do zero (leituras[0] para o primeiro e leituras[2] para o terceiro e último valor).",
        related_project_id: None,
    },
];
