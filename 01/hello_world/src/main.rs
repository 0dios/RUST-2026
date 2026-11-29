use std::io;

fn main() {
    println!("Hola, mundo !!!. Estoy muy feliz"); // usar ! significa que es una macro en lugar
    println!("Presion una tecla para salir..."); // de una funcion normal

    let mut entrada: String = String::new();
    io::stdin().read_line(&mut entrada).unwrap();
}
