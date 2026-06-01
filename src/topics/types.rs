pub fn _run() {
    print!("
        |-----[          TYPES         ]-----|
        |------------------------------------|\n\n");

    print!(
"
|---------------------|--------------|---------------------------------------------------------------------------|
| Category            | Type         | Details (MIN / MAX)                                                       |
|---------------------|--------------|---------------------------------------------------------------------------|
| Signed Integers     | i8           | MIN: -128                              , MAX: 127                         |
| Signed Integers     | i16          | MIN: -32,768                           , MAX: 32,767                      |
| Signed Integers     | i32          | MIN: -2,147,483,648                    , MAX: 2,147,483,647               |
| Signed Integers     | i64          | MIN: -9,223,372,036,854,775,808        , MAX: 9,223,372,036,854,775,807   |
| Signed Integers     | i128         | MIN: ~-1.7 * 10^38                     , MAX: ~1.7 * 10^38                |
| Signed Integers     | isize        | Architecture dependent (32 or 64 bits)                                    |
| Unsigned Integers   | u8           | MIN: 0                                 , MAX: 255                         |
| Unsigned Integers   | u16          | MIN: 0                                 , MAX: 65,535                      |
| Unsigned Integers   | u32          | MIN: 0                                 , MAX: 4,294,967,295               |
| Unsigned Integers   | u64          | MIN: 0                                 , MAX: 18,446,744,073,709,551,615  |
| Unsigned Integers   | u128         | MIN: 0                                 , MAX: ~3.4 * 10^38                |
| Unsigned Integers   | usize        | Architecture dependent (32 or 64 bits)                                    |
| Floating Point      | f32          | MIN: -3.40282347e+38                   , MAX: 3.40282347e+38              |
| Floating Point      | f64          | MIN: -1.7976931348623157e+308          , MAX: 1.7976931348623157e+308     |
| Boolean             | bool         | -                                                                         |
| Character           | char         | -                                                                         |
| Textual Sequences   | str, String  | -                                                                         |
| Compounds           | (T1, T2)     | -                                                                         |
| Compounds           | [T; N]       | -                                                                         |
| Collections         | [T]          | -                                                                         |
| Collections         | Vec<T>       | -                                                                         |
| Structured          | struct       | -                                                                         |
| Structured          | enum         | -                                                                         |
| Structured          | union        | -                                                                         |
| Pointers            | &T           | -                                                                         |
| Pointers            | &mut T       | -                                                                         |
| Pointers            | *const T     | -                                                                         |
| Pointers            | *mut T       | -                                                                         |
| Smart Pointers      | Box<T>       | -                                                                         |
| Specials            | ()           | -                                                                         |
| Specials            | !            | -                                                                         |
| Specials            | fn           | -                                                                         |
|---------------------|--------------|---------------------------------------------------------------------------|
\n");
}
