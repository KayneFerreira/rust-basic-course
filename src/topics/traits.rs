pub fn _run() {
    print!("
        |-----[         TRAITS         ]-----|
        |------------------------------------|\n\n");

    // TRAITS (POLYMORPHISM)
    /*
     * Além da possibilidade de criar traits, existem traits padrões que são
     * implementadas automaticamente, como: Debug; Clone; PartialEq;
     */
    trait Comm {
        fn make_sound(&self) -> String;
    }

    struct Cat;
    struct Dog;

    impl Comm for Cat {
        fn make_sound(&self) -> String {
            String::from("Meow!")
        }
    }

    impl Comm for Dog {
        fn make_sound(&self) -> String {
            String::from("Bark!!!")
        }
    }

    let gato = Cat;
    let dogo = Dog;

    println!("{}", gato.make_sound());
    println!("{}", dogo.make_sound());

}
