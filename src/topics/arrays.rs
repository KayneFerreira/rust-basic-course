pub fn _run() {
    print!("
        |-----[         ARRAYS         ]-----|
        |------------------------------------|\n\n");

    /*
     * ARRAYS
     *
     * Em Rust, arrays não podem ser acessados ou modificados caso estejam vazios;
     * Não é necessário definir tipo e tamanho quando valores iniciais estão presentes;
     */

    let _a1: [i32; 3];  // array vazio com 3 posições
    _a1 = [16, 32, 64];  // preenchimento do array pós inicialização

    let _a2 = [1, 2, 3];    // array com valores pre definidos
    let mut _a3: [i32; 3] = [1, 2, 3];  // array mutável pre definido com valores, tipo e tamanho
    let _a4 = [0; 100];     // array pre definido com repetição de valores (100x o valor zero)

    let a1: [i32; 5] = [10, 20, 30, 40, 50];

    println!("Valor do indice 4: {}", a1[4]);
    println!("Tamanho do array: {}\n", a1.len());

    for n in a1 {
        println!("Loop: {}", n);
    }

    for n in a1.iter() {
        println!("Loop com iter(): {}", n);
    }

}
