fn main() {
    println!("\nParte 1");
    let mut temp = 98;
    temp = temp - 32;
    temp = temp * 5;
    temp = temp / 9;
    println!("Temperatura con mut: {temp}");
    //Termina con la variable mutable al final

    println!("\nParte 2");
    let temp = 98;
    let temp = temp - 32;
    let temp = temp * 5;
    let temp = temp / 9;
    println!("Temperatura con mut: {temp}");
    //Termina con la variable inmutable al final

    
}
