fn main() {
    let numero : u8 = 250;

    //Estos metodos usan referencia, por lo que no es necesario que tome una referencia
    //mutable, numero puede ser inmutable

    let suma: u8 = numero.wrapping_add(10);
    println!("{suma}");
    //Se envuelve el valor, si se pasa por 1, da 0, si se pasa por 2, da 1
    // y asi sucesivamente

    let suma: Option<u8> = numero.checked_add(10);
    println!("{:?}", suma);
    //Devuelve un Option: Some(No se paso, devuelve el resultado)
    // None: se paso

    let suma: (u8, bool) = numero.overflowing_add(10);
    println!("{} {}", suma.0, suma.1);
    //Devuelve una tupla con : El valor envuelto y un bool que dice si se paso

    let suma: u8 = numero.saturating_add(10);
    println!("{suma}");
    //Se mantiene en el valor maximo (en este caso porque se usa add.)
}
