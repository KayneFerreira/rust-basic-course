pub fn _run() {
    print!("
        |-----[          VECS          ]-----|
        |------------------------------------|\n\n");

    // VECTORS (ARRAY LISTS)
    let mut _v1: Vec<i32> = Vec::new();   // vetor vazio

    let mut v2 = vec![1, 2, 3];     // vetor com valores

    v2.push(4);     // adiciona o valor ao fim da lista
    v2.pop();       // remove o ultimo valor
    v2.remove(1);   // remove o elemento do índice '1'
    v2.is_empty();  // verifica se está vazio e retorna um bool
    v2.len();       // retorna o tamanho da lista
    for x in &v2 {  // itera sobre as referencias do vetor
        println!("Iteration: {}" ,x);
    }

    println!("Is vector empty: {}", v2.is_empty());
    println!("Vector length: {}", v2.len());

    v2.clear();     // limpa o vetor
    println!("Cleaning vector...");

    println!("Is vector empty: {}", v2.is_empty());
}
