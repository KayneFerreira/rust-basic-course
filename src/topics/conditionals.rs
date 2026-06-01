pub fn _run() {
    print!("
        |-----[      CONDITIONALS      ]-----|
        |------------------------------------|\n\n");

    /* ----------------------------------------------------------------------------
     * IF ELSE
     * Condicionais não exigem de parenteses e podem ser usados como expressões
     * para atribuir valores;
     */
    let mut value = 5;

    if value != 5 {
        println!("Valor é 5!");
    } else {
        println!("Valor não é 5!");
    }

    value = 4;
    let response = if value == 5 { "Valor é 5!" } else { "Valor não é 5!" };
    println!("{}", response);

    /* ----------------------------------------------------------------------------
     * MATCH
     * Equivalente ao switch case, porém possui mais possibilidades;
     */
    let x = 1;

    match x {
        1 => println!("Valor igual a 1!"),
        2 | 3 => println!("Valor igual a 2 ou 3!"),
        4..=10 => println!("Valor entre 4 e 10!"),
        _ => println!("Qualquer outro valor!"),     // valor default obrigatório
    }


    /* ----------------------------------------------------------------------------
     * IF LET
     * Verifica o valor de entrada, caso ele exista e o padrão casar,
     * é guardado na variável para ser usada no escopo condicional,
     * caso contrário, a condição é ignorada;
     */
    let config = Some(7) ;

    if let Some(x) = config {
        println!("Valor {}!", x);
    }


    /* ----------------------------------------------------------------------------
     * LET ELSE
     * Tenta extrair um valor, caso falhe, obrigatoriamente deve sair do
     * escopo usando return, break, continue ou panic!;
     */
    let number = Some(10);
    let Some(n) = number else { return };
    println!("Double: {}", n*2);

    _operators();

}


fn _operators() {
    print!(
    "
    |----------|--------------------------|-----------|
    | Operador | Nome                     | Exemplo   |
    |----------|--------------------------|-----------|
    | ==       | Igual a                  | x == y    |
    | !=       | Diferente de             | x != y    |
    | >        | Maior que                | x > y     |
    | <        | Menor que                | x < y     |
    | >=       | Maior ou igual a         | x >= y    |
    | <=       | Menor ou igual a         | x <= y    |
    | &&       | E (AND)                  | x && y    |
    | ||       | OU (OR)                  | x || y    |
    | !        | NÃO (NOT)                | !x        |
    |----------|--------------------------|-----------|
    "
    );
}
