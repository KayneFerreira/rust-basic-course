pub fn _run() {
    print!("
        |-----[         STRINGS        ]-----|
        |------------------------------------|\n\n");

            /* --------------------------------------------------------------------------------
            * STRINGS
            *
            * Existem basicamente duas formas de utilizar strings em Rust:
            *
            * - String Slices (&str): São referências imutáveis a uma sequência de texto UTF-8.
            * Quando literais (ex: "texto"), os dados ficam na memória estática do binário,
            * e apenas o ponteiro fica na stack. São extremamente rápidas e eficientes, mas
            * têm tamanho fixo. Podem gerar novas strings via macro format!();
            *
            * - Dynamic String (String): É um tipo expansível guardado na memória heap (embora
            * seu ponteiro, tamanho e capacidade fiquem na stack). É mais verbosa e possui um
            * pequeno custo de alocação, mas é totalmente mutável e dinâmica, oferecendo
            * métodos nativos como push(), pop(), insert() e clone();
            * --------------------------------------------------------------------------------
            */

    // CHARS
    let _c1: char = 'a';
    let _c2: char = 'Z';
    let _c3: char = '😻';


    // STRINGS
    let s1: String = String::from("Dynamic String");
    let s2: String = s1.clone();

    println!("String s1: {} -> Referência: {:p}", s1, &s1);
    println!("String s2: {} -> Referência: {:p}", s2, &s2);

    let s1: String = String::from("");
    let s2: String = s1;    // borowing

    // println!("String s1: {} -> Referência: {:p}", s1, &s1);
    println!("String s2: {} -> Referência: {:p}", s2, &s2);


    // STRING BUILDER
    let mut s1 = String::from("Dynamic Text");
    s1 += " extended with +=";
    s1 = s1 + ", s1 + &str";
    s1.push_str(" and with push_str()");
    println!("{}", s1);


    // STATIC STRINGS
    let _s1 = "Static Text";
    let _s2: &str = "Static Text";


    // CONCAT
    let s1 = "Hello";
    let s2 = "World";
    let _text = format!("{} {}", s1, s2);   // nova &str concatenado


    // EMPTY STRINGS
    let _s1 = String::new();
    let _s2 = "".to_string();


    // STRING SLICING
    let og_string = String::from("Rust is amazing!");
    let substring = &og_string[0..4];

    println!("String original: {} -> Referência: {:p}", og_string, &og_string);
    println!("Substring: {} -> Referência: {:p}", substring, substring);


    // STRING TO SLICE
    let s1 = String::from("String to slice usando as_str()");
    let reference_to_s1: &str = s1.as_str();
    println!("s1 (String): {} -> Referência: {:p}", s1, &s1);
    println!("s1 (referencia &str): {} -> Referência: {:p}", reference_to_s1, &reference_to_s1);

    let s2 = String::from("String to slice usando Deref Coercion");
    let reference_to_s2: &str = &s2;
    println!("s2 (String): {} -> Referência: {:p}", s2, &s2);
    println!("s2 (referencia &str): {} -> Referência: {:p}", reference_to_s2, &reference_to_s2);


    // SLICE TO STRING
    let _s1 = String::from("Slice to String usando a trait from<&str>");
    let _s2 = "Slice to String usando to_string()".to_string();
    let _s3 = format!("Slice to String usando format!()");


    // STRING METHODS & TRAITS
    let _s01 = String::new();                                       // nova string vazia
    let _s02 = String::from("test");                                // nova string de uma &str
    let _s03: &str = _s2.as_str();                                  // extrai uma string para uma &str
    let _s04: String = s2.clone();                                  // copia uma String para outro endereço
    let _s05: String = "test".to_string();                          // converte para String
    let _s06: String = "test".to_uppercase();                       // converte para maiúsculas
    let _s07: String = "TEST".to_lowercase();                       // converte para minúsculas
    let _s08: &str = "   test   ".trim();                           // limpa (remove) os espaços
    let _s09: &str = "   test   ".trim_start();                     // limpa os espaços no início
    let _s10: &str = "   test   ".trim_end();                       // limpa os espaços no fim
    let _s11: String = "string test".replace("test", "result");     // substitui um trecho da string por outro
    let _s12: String = "hello".chars().rev().collect();             // inverte a string
    let _b1: bool = "string test".contains("test");                 // verifica se a string contêm um item (slice)
    let _v1: Vec<&str> = "string-test".split("-").collect();        // separa uma string usando um separador definido e guarda em um array
    let _s13: &str = &"hello!"[..4];                                // substring do início até o index
    let _s14: &str = &"hello!"[2..];                                // substring do index até o fim
    let _s15: &str = &"hello!"[2..4];                               // substring do index inicial até index final

}
