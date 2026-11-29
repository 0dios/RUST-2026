use std::io; //modulo de entrada y salida. Viene de la biblioteca estandar "std"
use std::cmp::Ordering; //El tipo Ordering es un enum que trae las variantes Less, Greater, Equal
                        //estas tres son las variantes al momento de comparar dos valores
//use rand::Rng; //un crate es una coleccion de archivos de codigo fuente de Rust
               // el trait Rng define metodos que los generadores de numeros aleatorios implementan
use rand::prelude::*;

fn main() {
    
    println!("Guess the number");



    //let secret_number: u8 = rand::thread_rng().gen_range(1..=100);
    /* rand::thread_rng nos da el generador de numeros aleatorios que vamos a usar */
    /* el metodo gen_range() toma una expresion de rango como argumento y genera un numero
       aleatorio en el rango start..=end (inclusivo inferior y superior) */



    let secret_number: u8 = rand::rng().random_range(1..=100);



    loop {
    /* La palabra loop crea un bucle infinito */

        println!("Please input ur answer: ");

        let mut input: String = String::new(); //para hacer la variable mutable se agrega "mut"
                                               //String::new() devuelve una instancia de un String
        /* String es un tipo de cadena proporcionada por la biblioteca estandar que es parte de 
        texto codificada en UTF-8 que puede crecer */
        /* :: indica que new es una funcion asociada del tipo String */
        


        io::stdin()
            .read_line(&mut input)
            .expect("Error: fail to read line");
        /* Si no hubiera agregado "use std::io al inicio, aun se podria usar como:
        std::io::stdin */
        
        /* La funcion stdin devuelve una instancia de std::io::Stdin, un tipo que representa
        un manejador de la entrada estandar para la terminal */

        /* la línea .read_line(&mut input) llama al metodo read_line en el manejador 
        de entrada estandar para obtener la entrada del usuario.
        &mut input le dice a read_line en donde almacenar la entrada del ususario */
        
        /* Se agrega a la cadena, por lo que no sobreescribe su contenido */

        /* el & indica que este argumento es una referencia */
        /* Da una forma de permitir que varias partes del codigo accedan a los datos, sin
        la necesidad de copiar esos datos en la memoria varias veces */

        /* read_line devuelve un Result, el cual es una enumeracion, que tiene las variantes de Ok y Err */
        // Ok indica que la variante fue exitosa
        // Err indica que la operacion fallo (Contiene informacion sobre el fallo)

        /* Una instacio Result tiene un metodo expect que se puede llamar, Si esta instancia de Result
        es un valor Err, expect hara que el programa se bloquee y muestre el mensaje que se paso como
        argumento */



        // let input: u8 = input.trim().parse().expect("Pleas type a number");
        /* Shadowing: permite volver a usar el mismo nombre de la variable en lugar de obligar a crear dos
        variables unicas */
        /* El metodo trim() en una instancia String, eliminara cualquier espacio en blanco al principio y al final
        elimina \n o \r\n, lo que resulta en solo el numero */
        /* El metodo parse() en las cadenas convierte una cadena en otro tipo, le decimos a Rust el tipo de numero exacto que
        queremos usar "let input: u8" */
        /* El metodo parse() devuelve un Result de igual forma que read_line, el cual se tratara de la misma manera con expect */



        let input: u8 = match input.trim().parse() {
            Ok(number) => number,
            Err(_) => {
                println!("Invalid Number!");
                continue;
            }
        };
        /* Se cambia la llamada expect por una expresion match para poder pasar de bloquear el programa en un error a manejar el error */



        match input.cmp(&secret_number) {
        /* compara ej: 50 < 38, 50 > 38, 50 == 38 */
        /* el metodo cmp compara dos valores, se puede usar en cualquier cosa que se pueda comparar */
        /* Toma una referencia a lo que quiere comparar (aqui esta comparando input con secret_number) 
        y devuelve una variante del enum Ordering*/
        /* match decide que hacer a continuacion basandose en la variante del enum */
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!!!");
                break;
                /* break hace que salga del bucle */
            }
        }

    } 

}
