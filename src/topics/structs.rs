use crate::utils::tools::*;

#[allow(unused)]
pub fn run() {
    title("STRUCTS");
    separator();

    /**
     * STRUCTS
     * Em Rust, objetos concretos são criados através de structs, sua sintaxe se
     * assemelha a objetos em Javascript, porém não são dinâmicas, mas sim tipadas
     * e estáticas. Diferente de linguagens voltadas a POO, não segue o paradigma
     * de classes normalmente utilizados em Java ou C#.
     */
    struct User {
        name: String,
        age: u16,
        active: bool
    }

    let mut user1 = User {
        name: String::from("Alice"),
        age: 25,
        active: true
    };

    topic("ACESSO DIRETO");
    println!("Nome: {} \nIdade: {} \nAtivo: {}", user1.name, user1.age, user1.active);

    user1.name = String::from("Alice McGee");
    user1.age = 30;

    println!("Novo nome: {}", user1.name);
    println!("Nova idade: {}", user1.age);
    separator();


    // AUX CONSTRUCTOR FUNCTION
    fn build_user(name: String, age: u16) -> User {
        User {
            name,
            age,
            active: false,
        }
    }

    let mut user2 = build_user(
        String::from("Roberto"),
        25
    );
    topic("FUNÇÃO CONSTRUTORA AUXILIAR");
    println!("Nome: {} \nIdade: {} \nAtivo: {}", user2.name, user2.age, user2.active);
    separator();


    // OPTIONAL STRUCT
    struct OptUser {
        name: Option<String>,
        age: Option<u16>,
        active: Option<bool>
    }

    fn build_opt_user() -> OptUser {
        OptUser {
            name: None,
            age: None,
            active: None
        }
    }

    let mut user3 = build_opt_user();
    user3.name = Some(String::from("Hernesto"));
    user3.age = Some(23);
    user3.active = Some(true);

    topic("IMPLEMENTAÇÃO COM OPTIONAL STRUCT");
    println!("Nome: {}", user3.name.as_ref().unwrap_or(&String::from("")));
    println!("Idade: {}", user3.age.unwrap_or(0));
    println!("Ativo: {}", user3.active.unwrap_or(false));
    separator();


    // DERIVE DEBUG
    // possibilita a visualização dos dados de uma struct instanciada
    // sem precisar de um metodo auxiliar
    #[derive(Debug)]
    struct DebugUser {
        name: String,
        age: u16
    }

    let mut user4 = DebugUser {
        name: String::from("João Doria"),
        age: 40
    };

    topic("DERIVE DEBUG");
    println!("\nINLINE:\n  {:?}", user4);
    println!("\nJSON STYLE:\n  {:#?}", user4);
    separator();


    // TUPLE STRUCTS
    // São structs sem nomes para os atributos, apenas os tipos são definidos;
    struct Color(i32, i32, i32);
    let _black = Color(0,0,0);
}
