pub fn _run() {
    print!("
        |-----[         TUPLES         ]-----|
        |------------------------------------|\n\n");

    /*
     * TUPLES
     *
     * Tuplas mutáveis podem ter valores alterados, mas seu tamanho
     * e tipos são imutáveis.
     */

    let _tuple: (i32, f64, u8) = (500, 3.14, 7);     // typed
    let tuple = (500, 3.14, 7);

    println!("Posição 1: {}", tuple.0);
    println!("Posição 2: {}", tuple.1);
    println!("Posição 3: {}", tuple.2);

    let (x, y, z) = tuple;      // spreading
    println!("\nSPREAD -> x: {}, y: {}, z: {}\n", x,y,z);

    let _tuple: (&str, &str, String) = (
        "valor 1",
        "valor 2",
        "valor 3".to_string(),  // heap
    );


    // NESTING TUPLES
    let tuple: ((i32, i32), &str) = ((15, 20), "Rust");
    println!("Acesso 1: {}", tuple.0.0);
    println!("Acesso 2: {}", (tuple.0).1);  // método de acesso alternativo
    println!("Acesso 3: {}", tuple.1);

}
