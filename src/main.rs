mod topics;

use std::io;

fn _start(opt: u8) {
    match opt {
        1 => topics::types::_run(),
        2 => topics::variables::_run(),
        3 => topics::conditionals::_run(),
        4 => topics::loops::_run(),
        5 => topics::ownership_borrowing::_run(),
        6 => topics::strings::_run(),
        7 => topics::tuples::_run(),
        8 => topics::arrays::_run(),
        9 => topics::vecs::_run(),
        10 => topics::hash_maps::_run(),
        11 => topics::structs::_run(),
        12 => topics::traits::_run(),
        13 => topics::enums::_run(),
        14 => topics::option_result::_run(),
        _ => println!("Opção inválida! "),
    }
}


fn _options_menu() {
    print!("
    | ==========================
    |  1. Types
    |  2. Variables
    |  3. Conditionals
    |  4. Loops
    |  5. Ownership/Borrowing
    |  6. Strings
    |  7. Tuples
    |  8. Arrays
    |  9. Vecs
    |  10. Hash Maps
    |  11. Structs
    |  12. Traits
    |  13. Enums
    |  14. Option/Result
    | ==========================
    ");
}


fn _input_option() {

    _options_menu();
    let input = io::stdin();

    println!("\nSelecione um item do menu > ");
    let mut opt = String::new();

    input.read_line(&mut opt).expect("Falha na leitura!");
    let opt: u8 = opt.trim().parse().expect("Insira uma opção válida!");

    _wrapper(opt);
}


fn _wrapper(opt: u8) {
    print!("\x1B[2J\x1B[1;1H");     // Limpa a tela e move o cursor para o topo
    print!("
        |------------------------------------|
        |---<[       MODULE .START      ]>---|"
        );
    _start(opt);
    print!("
        |------------------------------------|
        |---<[        MODULE .END       ]>---|
        |------------------------------------|
        ");
}


fn main() {
    _input_option();
}
