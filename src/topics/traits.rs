use crate::utils::tools::*;

pub fn run() {
    title("TRAITS");

    // TRAITS (POLYMORPHISM)
    /*
     * Além da possibilidade de criar traits, existem traits padrões que são
     * implementadas automaticamente, como: Debug; Clone; PartialEq;
     */
    trait Comm {
        fn make_sound(&self) -> String;
    }

    struct Cat;
    struct Duck;

    impl Comm for Cat {
        fn make_sound(&self) -> String {
            String::from("Cat says: Meow!")
        }
    }

    impl Comm for Duck {
        fn make_sound(&self) -> String {
            String::from("Duck says: Quack!!!")
        }
    }

    let gato = Cat;
    let dogo = Duck;

    separator();
    topic("TRAITS TEST");
    println!("{}", gato.make_sound());
    println!("{}", dogo.make_sound());

    separator();
}
