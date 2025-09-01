/*  Variables in RUST*/
fn main() {
    /*
     *  Primitive data types
     *  We have 4 primitive data types
     *  int ,float, bool, char
     */

    //Int for integer may be signed (+ and -) or unsigned (only+) with different sizes
    //i8, i16, i32, i64, i128
    //u8, u16, u32, u64, u128
    //Number after letter represent bits for date
    //range = 2^n -- (2^n)-1
    let int_var: i32 = 254;
    let uint_var: u32 = 8754;
    println!("Signe int value = {}", int_var);
    println!("Unsigne int value = {}", uint_var);

    //Float represent floatings points types
    //f32, f64
    let _float_var: f32 = 2458.124455;

    // boolean values : true or false
    let _bool_var: bool = true;

    //Char represent character
    let char_var: char = '🦀';
    println!("char_var : {}", char_var);
}
