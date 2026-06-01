pub fn _run() {
    print!("
        |-----[         STRINGS        ]-----|
        |------------------------------------|\n\n");

    // CHARS
    let _c1: char = 'a';
    let _c2: char = 'Z';
    let _c3: char = '😻';


    // QUICK STRINGS
    let _s1 = "Static Text";
    let _s2: &str = "Static Text";


    // CONCAT
    let w1 = "Hello";
    let w2 = "World";
    let _text = format!("{} {}", w1, w2);


    // STRING BUILDERS
    let _s3 = String::from("Dynamic Text");
    let mut _s4: String = String::from("Dynamic Text");
    _s4 += " Extended!";
}
