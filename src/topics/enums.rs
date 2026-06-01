#[allow(unused)]
pub fn _run() {
    print!("
        |-----[          ENUMS         ]-----|
        |------------------------------------|\n\n");

    // SIMPLE ENUMS
    //
    enum Directions {
        North,
        South,
        East,
        West
    }


    // ENUMS WITH DATA FORMAT
    //
    enum Message {
        Exit,                       // no data
        Move { x: i32, y: i32 },    // unamed struct
        Write(String),              // string
        ChangeColor(i32, i32, i32)  // tuple
    }


    // CONTROL
    //
    // let msg = Message::Exit;
    // let msg = Message::Move { x: 13, y: 27 };
    let msg = Message::Write(String::from("Hello"));

    match msg {
        Message::Exit => println!("Exiting..."),
        Message::Move { x, y } => println!("Moving to {}, {}.", x, y),
        Message::Write(text) => println!("Text: {}", text),
        _ => (),
    }
}
