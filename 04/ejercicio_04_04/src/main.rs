fn main() {
    let precio: &str = "49.90";

    // Parse es para texto nada mas
    let precio: f64 = precio.parse::<f64>().unwrap();
    println!("{precio}");

    let precio: i32 = precio as i32;
    println!("{precio}") // Los decimales son recortados
}
