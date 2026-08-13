use crate::utils::tools::*;

#[allow(unused)]
pub fn run() {
    title("DESTRUCTURING");
    separator();

    /*
     * DESTRUCTURING
     * É o simples conceito de desestruturar uma estrutura em variáveis avulsas.
     */

    // ARRAY DESTRUCTURING
    let array1 = [10, 20, 30, 40, 50];
    let [a1, a2, a3, ..] = array1;
    // os 2 pontos ao final '..' tem o propósito de ignorar o restando do array


    // TUPLE DESTRUCTURING
    let tuple1 = ("Item 1", "Item 2", "Item 3");
    let (t1, t2, t3) = tuple1;


    // ENUM DESTRUCTURING
    enum Message {
        Send { id: u16, msg: String }
    }

    let msg = Message::Send { id: 1, msg: String::from("Mensagem teste.") };

    match msg {
        Message::Send { id: ident, msg: message } => {}
    }


    // STRUCT DESTRUCTURING
    struct User {
        name: String,
        age: u16
    }

    let user1 = User {
        name: String::from("Alice"),
        age: 35
    };

    let User {name: nome, age: idade} = &user1;     // destructuring via ponteiro

    topic("NO PRINTS AVAILABLE");
    separator();

}
