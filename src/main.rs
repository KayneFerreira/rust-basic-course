mod topics;

use std::io;

fn _start(opt: u8) {
    match opt {
        1 => topics::types::_run(),
        2 => topics::strings::_run(),
        3 => topics::variables::_run(),
        4 => topics::conditionals::_run(),
        5 => topics::loops::_run(),
        6 => topics::arrays::_run(),
        7 => topics::vecs::_run(),
        8 => topics::hash_maps::_run(),
        9 => topics::structs::_run(),
        10 => topics::traits::_run(),
        11 => topics::enums::_run(),
        12 => topics::option_result::_run(),
        13 => topics::ownership_borrowing::_run(),
        _ => println!("Opção inválida! "),
    }
}


fn _options_menu() {
    print!("
    | ==========================
    |  1. Types
    |  2. Strings
    |  3. Variables
    |  4. Conditionals
    |  5. Loops
    |  6. Arrays
    |  7. Vecs
    |  8. Hash Maps
    |  9. Structs
    |  10. Traits
    |  11. Enums
    |  12. Option/Result
    |  13. Ownership/Borrowing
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
        |---<[        MODULE END        ]>---|
        |------------------------------------|
        ");
}


fn main() {
    _input_option();
}
