fn main() {
    let some_char = "a";
    println!("The char is {some_char}");
    let some_str = "a string";
    println!("The char is {some_str}");
    let x = "out block";
    // The block is an expression
    {
        let x = "in block";
        println!("x inside the block is {x}");
    }
    println!("x outside the block is {x}");
}
