fn main() {
    // Acceder a la tupla mediante indices
    let tupla : (&str, i32, f64) = ("Ana", 28, 1.65);
    println!("Nombre: {}, Edad: {}, Estatura: {}", tupla.0, tupla.1, tupla.2);

    //Desestructurar
    let (nombre, edad, estatura) = tupla;
    println!("Nombre: {nombre}, Edad: {edad}, Estatura: {estatura}");

    // Se hace toda la tupla mutable
    //Desestructurar la tupla mutable no referencia las variables a la tupla por lo que son independientes
    let mut tupla_mutable : (&str, i32, f64) = ("Ana", 28, 1.65);
    println!("Nombre: {}, Edad: {}, Estatura: {}", tupla_mutable.0, tupla_mutable.1, tupla_mutable.2);
    tupla_mutable.1 = 21;
    println!("Nombre: {}, Edad: {}, Estatura: {}", tupla_mutable.0, tupla_mutable.1, tupla_mutable.2);
}
