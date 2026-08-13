pub fn separator() {
    println!("\n{}",
        String::from("-").repeat(62)
    );
}


pub fn topic(txt: &str) {
    println!("< {} >", txt);
}


pub fn line_skip() {
    println!();
}


pub fn wrapper(start: fn(u: u8), opt: u8) {
    print!("\x1B[2J\x1B[1;1H");     // Limpa a tela e move o cursor para o topo
    print!("
            |------------------------------------|
            |---<[       MODULE .START      ]>---|"
        );
    start(opt);
    print!("
            |------------------------------------|
            |---<[        MODULE .END       ]>---|
            |------------------------------------|
        ");
}


// FIX <<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<
pub fn title(txt: &str) {
    let line_size = 32.0;
    let text_size = txt.len() as f32;
    let empty_space = (line_size - text_size) / 2.0;

    let left_side = empty_space.ceil() as usize;
    let right_side = empty_space.floor() as usize;

    print!("
            |-[{}{}{}]-|
            |------------------------------------|\n",
        " ".repeat(left_side), txt, " ".repeat(right_side)
    );
}
