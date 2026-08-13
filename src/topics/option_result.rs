use crate::utils::tools::*;

pub fn run() {
    title("OPTION / RESULT");
    separator();

    // OPTION-RESULT
    /*
     * Rust possui uma forma diferente das outra linguagens para tratamento,
     * Option e Result são enums da biblioteca padrão usados para lidar
     * com ausência de valores ou erros sem o uso de Null ou exceptions.
     */

    // OPTION
    // Usado quando algo pode ser opcional. Substitui o conceito de null.
    fn divide(numerator: f32, denominator: f32) -> Option<f32> {
        if denominator == 0.0 {
            None   // ausencia de valor
        } else {
            Some( numerator / denominator )    // valor do tipo <T>
        }
    }

    let res = divide(10.0, 2.0);
    match res {
        Some(value) => println!("Resultado: {}", value),
        None => println!("Não pode dividir por zero."),
    }
    separator();


    // RESULT
    // Usado para operações que podem falhar e é preciso saber o motivo.
    fn read_file(path: &str) -> Result<String, String> {
        if path == "file.txt" {
            Ok(String::from("Conteúdo do arquivo..."))
        } else {
            Err(String::from("Arquivo não encontrado."))
        }
    }
    separator();


    // metodo de tratamento para contornar o problema (fallback)
    let content = match read_file("wrong.txt") {
        Ok(text) => text,
        Err(_) => String::from("Arquivo não encontrado...O processo será ignorado."),
    };
    println!("Teste: {}", content);

    // método de tratamento para encerrar o programa (panic!)
    let content = read_file("wrong.txt")
        .expect("O caminho ou arquivo não existe. Favor inserir um arquivo válido.");
    println!("Teste: {}", content);
}
