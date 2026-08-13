use crate::utils::tools::*;

pub fn run() {
    title("LOOPS");
    separator();

    // WHILE LOOPS
    let mut counter = 0;
    while counter < 5 {
        println!("Counter: {}", counter);
        counter += 1;
    }
    separator();


    // WHILE LET
    // Apesar de parecer que o método se assemelha ao laço for each, existe
    // uma vantagem ao usar esta abordagem. Aqui é possível percorrer a
    // lista enquanto os itens são removidos da mesma, possibilitando a
    // liberação da memória;
    let mut items = vec![1, 2, 3, 4, 5];

    while let Some(item) = items.pop() {
        println!("Processing: {}", item);
    }
    separator();


    // LOOPS
    // Substitui o laço "while (true)"
    let condition = true;
    loop {
        if condition {
            break;
        }
    }

    // FOR LOOPS
    for i in 1..5 {
        // exclui ultimo loop (5)
        println!("1st LOOP INDEX: {}", i);
    }
    separator();

    for i in 1..=5 {
        // inclui ultimo loop (5)
        println!("2nd LOOP INDEX: {}", i);
    }
    separator();

    let fruit_list = vec!["Apple", "Banana", "Durian"];

    for fruit in fruit_list {
        println!("{}", fruit);
    }
    separator();

    let cars = vec!["Corvette", "Viper", "Supra"];

    cars.iter().for_each(|fruit| {
        // metodo alternativo (opcional)
        println!("{}", fruit);
    });
    separator();
}
