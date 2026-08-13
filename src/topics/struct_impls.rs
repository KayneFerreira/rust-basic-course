use std::fmt;
use crate::utils::tools::*;

pub fn run() {
    title("IMPL");
    separator();

    struct User {
        name: String, age: u16, active: bool
    }
    let user1 = User {
        name: String::from("Alice McGee"), age: 30, active: false
    };


    // IMPL
    // Em Rust, os dados (atributos) são separados dos comportamentos
    // (métodos/funções). Para isso são usados blocos 'impl' para definir
    // métodos;

    // AUX FUNCTIONS AND METHODS
    impl User {
        fn is_working(&self) {
            if self.active {
                return println!("{} está trabalhando!", self.name)
            }
            return println!("{} está ociosa!", self.name)
        }

        fn to_string(&self) -> String {
            format!("\nNome: {}\nIdade: {}\nAtivo: {}",
                self.name, self.age, self.active
            )
        }
    }
    topic("TO STRING AUX FUNCION");
    println!("{}", user1.to_string());
    user1.is_working();
    separator();


    // TO STRING (EMBEDDED)
    impl fmt::Display for User {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f,"
                Nome: {}
                Idade: {}
                Ativo: {}
                ", self.name, self.age, self.active
            )
        }
    }
    topic("EMBEDDED TO STRING");
    println!("{}", user1);
    separator();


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
    separator();
}
