pub fn _run() {
    print!("
        |-----[        VARIABLES       ]-----|
        |------------------------------------|\n\n");

    /*
     * VARABLES AND TYPES
     * PS: variáveis criadas com underscore no início, ignoram a condição de "unused"
     */

    let _n1 = 10;                    // imutable
    let mut _n2 = 10;                // mutable
    const _CONST_VALUE: i32 = 10;    // imutable constant
    static _STATIC_VALUE: i32 = 20;  // imutable static


    // UNSIGNED INTEGERS
    // Apenas números inteiros positivos:
    let _u1: u32 = 12850;
    let _u2: u64 = 212850;


    // SIGNED INTEGERS
    // Números inteiros positivos e negativos:
    let _i1: i32 = 12850;
    let _i2: i64 = -212850;


    // FLOAT
    // // Números fracionados positivos e negativos:
    let _f1: f32 = 3.141592;
    let _f2: f64 = -5.174415677820;


    // BOOLEAN
    let _b1: bool = true;


    // SHADOWING
    // Em Rust, é possível redeclarar uma mesma variável.
    //
    // Com isso, é possível reatribuir um valor ou tipo a uma variável, sem a necessidade
    // de criar outras variáveis. A variável anterior é omitida, e permanece o valor/tipo
    // da variável recentemente reatribuida.
    //
    // Quando a variável é criada no escopo de uma função (por exemplo), e reatribuída dentro
    // de outro escopo (como uma condicional), o novo valor é considerado apenas dentro
    // daquele escopo. Então, o valor volta a ser considerado de acordo com a ultima
    // atribuição dentro do escopo original.

    let _x = 10;
    let _x = _x + 10;
    {
        let _x = _x * 10;
        println!("Valor de _x dentro do escopo: {}", _x);   // imprime o valor do escopo atual
    }
    println!("Valor de _x fora do escopo: {}", _x);     // imprime o último valor atribuido antes de entrar no escopo

}
