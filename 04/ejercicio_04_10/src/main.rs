const NOTA_APROBATORIA : f64 = 6.0;
fn main() {
    let tupla : (&str, [i32; 3], bool) = ("Ulises", [9,10,10], true);

    // Calcular el promedio
    let mut total: i32 = 0;
    for nota in tupla.1 {
        total += nota;
    }
    let a: f64 = total as f64 / tupla.1.len() as f64;
    println!("El promedio fue: {a}");
    let a: bool = if a >= NOTA_APROBATORIA {
        true
    } else {
        false
    };
    println!("{} ¿Esta aprobado? {}", tupla.0, a);
}
