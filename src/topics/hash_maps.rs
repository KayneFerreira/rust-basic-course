use std::collections::HashMap;

use crate::utils::tools::*;

#[allow(unused)]
pub fn run() {
    title("HASH MAPS");
    separator();

    /*
     * HASH MAPS
     * Hash Maps são estruturas que utilizam o conceito de chave e valor.
     * Por exemplo: "key": "value" ou "key": 1.
     * A vantagem de usar essa estrutura, é a possibilidade de alterar o valor
     * das chaves e verificar se a chave ja existe para possibilitar a inserção
     * ou alteração dependendo da existência da mesma.
     */

    let mut data1: HashMap<&str, u16> = HashMap::new();
    data1.insert("Altura", 10);
    data1.insert("Largura", 20);

    let value = data1.get("Altura");
    // let value = hashmap1.get("chave falsa");

    // Como o get retorna um Option, é necessário tratar de alguma forma,
    // nesse caso utilizamos uma condicional para capturar um Some().
    topic("GET DO HASHMAP");
    if let Some(value) = value {
        println!("Dado coletado: {}", value);
    } else {
        println!("Chave não encontrada.");
    }
    separator();


    // FIND ENTRY OR INSERT NEW
    topic("NOVA ENTRADA");
    let avg = data1.entry("Media").or_insert(15);
    println!("Novo dado inserido: {}", avg);
    separator();


    // VAR DUMP
    // Lista o HashMap inteiro
    topic("VAR DUMP");
    println!("{:?}", data1);
    separator();


    // HASHMAP FROM TUPLE
    let new_map = HashMap::from([
       ("Velocidade", 30),
       ("Distância", 200)
    ]);


    // HASHMAP FROM STRUCT
    struct User {
        name: String,
        age: u16
    }

    let mut user1 = User {
        name: String::from("Alice"),
        age: 35
    };

    let mut new_user_hash: HashMap<String, String> = [
        ("name".to_string(), user1.name),
        ("age".to_string(), user1.age.to_string()),
    ].iter().cloned().collect();
}
