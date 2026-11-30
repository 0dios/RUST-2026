fn main() {
    let array: [i32; 5] = [67, 33, 92, 100, 77];

    // Referencia al primer elemento del array
    let first: &i32 = match array.first() {
        Some(f) => f,
        None => {
            println!("Array vacio!");
            return;
        }
    };

    // Clon del ultimo elemento del array
    let last: i32 = match array.last() {
        Some(l) => l.clone(),
        None => {
            println!("Array vacio!");
            return;
        }
    };

    println!("Primer elemento: {first}, Ultimo elemento: {last}, Longitud: {}", array.len()); 



    let array2: [i32; 10] = [0; 10];
    println!("{:?}", array2);

    let mut sumatoria = 0;
    for index in 0..array.len() {
        sumatoria += array[index];
    }
    println!("El total es: {}", sumatoria);
    println!("El promedio es: {}", sumatoria as f64 / array.len() as f64);

    // Acceder a un indice fuera del arreglo (PANIC)
    //println!("{}", array[6]);
}
