pub fn _run() {
    print!("
        |-----[          VECS          ]-----|
        |------------------------------------|\n\n");

    // VECTORS (ARRAY LISTS)
    let mut _v1: Vec<i32> = Vec::new();   // novo vetor vazio

    let mut v2 = vec![1, 2, 3, 4, 5];     // vetor com valores

    // Os métodos não precisam de uma variável para armazenar seu retorno.
    // Os exemplos a seguir utilizam variaveis para fins demonstrativos.
    //
    let _return_value = v2.push(6);     // adiciona o valor ao fim da lista
    let _return_value = v2.pop();       // remove o ultimo valor
    let _return_value = v2.remove(1);   // remove o elemento do índice '1'
    let _return_value = v2.is_empty();  // verifica se está vazio e retorna um bool
    let _return_value = v2.len();       // retorna o tamanho da lista
    let _return_value = v2.get(1);      // pega o valor no indice determinado
    for x in &v2 {  // itera sobre as referencias do vetor
        println!("Iteração: {}" ,x);
    }

    println!("Vetor vazio: {}", v2.is_empty());
    println!("Tamanho do vetor: {}", v2.len());

    v2.clear();     // limpa o vetor
    println!("Limpando vetor...");

    println!("Vetor vazio: {}", v2.is_empty());
}
