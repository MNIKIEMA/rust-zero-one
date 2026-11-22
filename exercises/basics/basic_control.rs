
fn get_max(a: f32, b: f32) -> f32 {
    let res = {
        if a > b { a }
        else { b }
    };
    res
}


fn main() {
    let a = 16.0;
    let b = 25.0;
    let res = get_max(a, b);
    println!("The result is {res}");
}
