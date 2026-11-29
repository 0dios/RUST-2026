fn main() {
    let dato: &str = "12345";
    println!("dato = {dato}");
    let dato = dato.len();
    println!("dato = {dato}");

    //--------------------------
    let mut dato: &str = "12345";
    println!("dato = {dato}");

    dato = dato.len(); //ERROR
    println!("dato = {dato}");

    /* El la primera fase no marca error, debido a que se esta haciendo shadowing, el
       cual crea una nueva variable reutilizando el nombre, lo que permite cambiar el 
       tipo de dato. En la segunda fase, no se hace esto, se declara la variable como
       mutable, pero se debe de seguir respetando el tipo de dato ya que esta nunca es
       declara de nuevo */
}
