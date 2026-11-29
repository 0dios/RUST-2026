fn main() {
    let mut a = 10;
    let mut b = 20;
    println!("a = {a}, b = {b}");

    /* tambien se puede hacer
        let temp;
        temp = a;
    */    

    let temp = a;
    a = b;
    b = temp;
    println!("a = {a}, b = {b}");
}
