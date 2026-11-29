fn main() {
    let mut edad = 20;
    println!("Edad: {edad}");

    edad = 21;
    println!("Edad: {edad}");

    //Error: cannot assign twice to immutable variable `edad`
}
