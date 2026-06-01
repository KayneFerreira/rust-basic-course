#[allow(unused)]
pub fn _run() {
    print!("
        |-----[         STRUCTS        ]-----|
        |------------------------------------|\n\n");

    // STRUCTS
    //
    struct User {
        active: bool,
        name: String,
        age: u32
    }

    let user1 = User {
        active: true,
        name: String::from("Alice"),
        age: 30,
    };

    println!("Active: {}", user1.active);
    println!("Name: {}", user1.name);
    println!("Age: {}", user1.age);


    // TUPLES
    // São structs sem nomes para os atributos, apenas os tipos são definidos;
    //
    struct Color(i32, i32, i32);
    let _black = Color(0,0,0);


    // IMPL
    // Em Rust, os dados (atributos) são separados dos comportamentos
    // (métodos/funções). Para isso são usados blocos 'impl' para definir
    // métodos;
    //
    struct Rectangle {
        width: u32,
        height: u32
    }

    impl Rectangle {
        // Método: usa &self para acessar os dados da struct;
        // Depende de dados de uma instância do objeto para funcionar;
        fn _area(&self) -> u32 {
            self.width * self.height
        }

        // Função associada: não usa &self;
        // Funciona sem a dependencia de dados de uma instância do objeto;
        fn _new(w: u32, h: u32) -> Rectangle {
            Rectangle { width: w, height: h }
        }
    }

    let rect = Rectangle::_new(10, 20);
    println!("Rectangle area: {}", rect._area());
}
