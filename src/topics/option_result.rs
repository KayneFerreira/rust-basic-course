pub fn _run() {
    print!("
        |-----[     OPTION / RESULT    ]-----|
        |------------------------------------|\n\n");

    // OPTION-RESULT
    /*
     * Rust possui uma forma diferente das outra linguagens para tratamento,
     * Option e Result são enums da biblioteca padrão usados para lidar
     * com ausência de valores ou erros sem o uso de Null ou exceptions.
     */

    // OPTION
    // Usado quando algo pode ser opcional. Substitui o conceito de null.
    //
    fn divide(numerator: f32, denominator: f32) -> Option<f32> {
        if denominator == 0.0 {
            None   // ausencia de valor
        } else {
            Some( numerator / denominator )    // valor do tipo <T>
        }
    }

    let res = divide(10.0, 2.0);
    match res {
        Some(value) => println!("Result: {}", value),
        None => println!("Cannot divide by zero."),
    }


    // RESULT
    // Usado para operações que podem falhar e é preciso saber o motivo.
    //
    fn read_file(path: &str) -> Result<String, String> {
        if path == "config.txt" {
            Ok(String::from("File contents..."))
        } else {
            Err(String::from("File not found."))
        }
    }

    // metodo de tratamento para contornar o problema (fallback)
    let content = match read_file("test.txt") {
        Ok(text) => text,
        Err(_) => String::from("File not found...the process will be skipped."),
    };
    println!("Test: {}", content);

    // método de tratamento para encerrar o programa (panic!)
    let content = read_file("test.txt")
        .expect("The file or path does not exists. Please provide a existing one.");
    println!("Test: {}", content);

}
