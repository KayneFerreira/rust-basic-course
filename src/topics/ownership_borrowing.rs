use crate::utils::tools::*;

pub fn run() {
    title("OWNERSHIP & BORROWING");
    separator();

    /*
     * OWNERSHIP & BORROWING
     *
     * O Ownership dita que cada valor na memória tem um único dono (uma variável), e
     * quando esse dono sai de escopo, o valor é destruído. Para evitar a perda de acesso
     * ao transferir o valor, usamos o Borrowing, que permite criar referências (ponteiros)
     * temporárias para ler dados simultaneamente (&) ou modificar o valor original de
     * forma exclusiva (&mut), garantindo segurança sem um Garbage Collector.
     */


    // COPY
    // Variáveis de tipos que implementam 'Copy' podem ser copiadas para um novo endereço;
    // PS: O formatador {:p} exibe o endereço de memória para onde o ponteiro aponta;
    println!("< COPY >");
    let x: i32 = 10;
    let y: i32 = x;     // cópia de x

    // y é uma cópia de x e possuem endereços diferentes;
    println!("Valor de x: {} -> Endereço de x: {:p}", x, &x);
    println!("Valor de y: {} -> Endereço de y: {:p}", y, &y);
    separator();


    // REFERENCE
    println!("< REFERENCE >");
    let a: i32 = 20;
    let b: &i32 = &a;   // referência de a

    // b é uma referência de a, portanto possuem o mesmo endereço;
    println!("Valor de a: {} -> Endereço de a: {:p}", a, &a);
    println!("Valor de b: {} -> Endereço de b: {:p}", b, b);    // como b já é uma referência, não precisa do ponteiro "&"
    separator();


    // DEREFERENCE
    println!("< DEREFERENCE >");
    let h: i32 = 100;   // nova variável
    let j: &i32 = &h;   // aponta para h
    let k: &i32 = j;    // aponta para j que aponta para h
    let b: i32 = *j;    // copia o valor da referência j que aponta para h (desreferenciação)

    // j é uma referência de h;
    // k copia a referência de j passando a apontar para h;
    // b é uma copia desreferenciada de j com um novo endereço;
    println!("Valor de h: {} -> Endereço de h: {:p}", h, &h);
    println!("Valor de j: {} -> Endereço de j: {:p}", j, j);
    println!("Valor de k: {} -> Endereço de k: {:p}", k, k);
    println!("Valor de b: {} -> Endereço de b: {:p}", b, &b);

    let w: i32 = 300;
    let mut r: &i32 = &w;
    println!("Valor original da referência r: {}", r);

    // r é uma variável mutável que guarda uma referência imutável.
    // Inicialmente aponta para w e depois é reatribuída para apontar
    // para o valor anônimo 500;
    r = &500;
    println!("Valor original de w: {}", w);
    println!("Valor alterado da referência r: {}", r);
    separator();

    // Uma variável não pode ser alterada enquanto ela for referenciada.
    //
    // Por exemplo:
    // - Abaixo foi criada a variável mutável c com valor de 200;
    // - Depois foi criada uma referência na variável v apontando para c;
    // - Em seguida, houve uma tentativa de alterar o valor de c para 400;
    //
    // Neste caso, para manter a integridade da referência ativa, o compilador
    // bloqueia a possibilidade de alterações em variáveis referenciadas;

    /*
        let mut c: i32 = 200;
        let v: &i32 = &c;
        c = 400;
        println!("{}", v);
    */


    // MUTABLE BORROWING
    // - Referências imutáveis (&) não podem alterar o valor, enquanto referências mutáveis
    //      (&mut) permitem modificar o valor da variável original através delas;
    // - Ao passar uma referência mutável (&mut) como parâmetro para uma função, o valor
    //      da variável original que foi referenciada pode ser alterado de dentro da função;
    topic("MUTABLE BORROWING");

    let mut start_value: i32 = 20;
    println!("Valor original: {} -> Endereço: {:p}", start_value, &start_value);

    start_value += 20;
    println!("Valor original alterado antes da função: {} -> Endereço: {:p}", start_value, &start_value);

    print_mut_borrow(&mut start_value);

    fn print_mut_borrow(value: &mut i32) {
        *value += 30;
        println!("Valor alterado na função: {} -> Endereço: {:p}", value, &value);
    }
    println!("Valor original alterado após função: {} -> Endereço: {:p}", start_value, &start_value);
    separator();


    // REBORROWING
    // A diferença para o mutable borrowing padrão é que, em vez de emprestar a variável original
    // diretamente para a função, re-emprestamos uma referência mutável já existente.
    // O Rust faz um re-empréstimo temporário implícito, o que impede que a posse (ownership) da
    // referência seja movida, permitindo reutilizar o valor da variável após a função terminar.
    topic("RE-BORROWING");

    let mut og_value: i32 = 250;
    println!("Valor original: {} -> Endereço: {:p}", og_value, &og_value);

    let borrowed_value = &mut og_value;
    println!("Valor emprestado: {} -> Endereço: {:p}", borrowed_value, borrowed_value);

    print_mut_reborrow(borrowed_value);

    fn print_mut_reborrow(value: &mut i32) {
        *value += 100;
        println!("Valor alterado na função: {} -> Endereço: {:p}", value, &value);
    }
    // println!("Valor original alterado após função: {} -> Endereço: {:p}", og_value, &og_value);
    println!("Valor emprestado alterado após função: {} -> Endereço: {:p}", borrowed_value, borrowed_value);
    separator();
}
