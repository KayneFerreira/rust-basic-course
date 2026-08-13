mod topics;
mod utils;

use std::io;
use crate::topics::*;
use crate::utils::tools::*;

macro_rules! define_topics {
    ($( $num:expr => $name:expr => $func:expr ),* $(,)?) => {
        fn start(opt: u8) {
            match opt {
                $( $num => $func(), )*
                _ => println!("Opção inválida!"),
            }
        }

        fn options_menu() {
            line_skip();
            println!("\t| ==========================");
            $( println!("\t|  {}. {}", $num, $name); )*
            println!("\t| ==========================");
        }
    };
}


define_topics! {
    1  => "Types"                   => types::run,
    2  => "Variables"               => variables::run,
    3  => "Conditionals"            => conditionals::run,
    4  => "Loops"                   => loops::run,
    5  => "Ownership/Borrowing"     => ownership_borrowing::run,
    6  => "Strings"                 => strings::run,
    7  => "Tuples"                  => tuples::run,
    8  => "Arrays"                  => arrays::run,
    9  => "Vecs"                    => vecs::run,
    10 => "Hash Maps"               => hash_maps::run,
    11 => "Structs"                 => structs::run,
    12 => "Impl"                    => struct_impls::run,
    13 => "Traits"                  => traits::run,
    14 => "Enums"                   => enums::run,
    15 => "Destructuring"           => destructuring::run,
    16 => "Option/Result"           => option_result::run,
}


fn input_option() {

    options_menu();
    let input = io::stdin();

    println!("\nSelecione um item do menu > ");
    let mut opt = String::new();

    input.read_line(&mut opt).expect("Falha na leitura!");
    let opt: u8 = opt.trim().parse().expect("Insira uma opção válida!");

    wrapper(start, opt);
}


fn main() {
    input_option();
}
