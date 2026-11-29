fn main() {
    /* El codigo en Rust usa snake case como estilo de convencion para las funciones
       y variables */

    println!("Hello, World!");

    another_function();
    another_function2(2);
    print_labeled_measurement(5, 'h');



    /* Los cuerpos de las funciones estan compuestos por una serie de sentencias
       opcionalmente terminadas en una expresion */
    // Rust es un lenguaje basado en expresiones
        // Sentencia: son instrucciones que realizan alguna accion y no devuelven un valor
        // Expresion: evaluan a un valor resultante
    // Definir una funcion es una sentencia
    // Ejecutar una funcion no es una sentencia


    //EJEMPLO DE SENTENCIA
    // 6 en si mismo es una expresion
    let y = 6;
    println!("{y}");
    
    /* Las sentencias no devuelven valores. Por lo tanto, no se puede asignar una sentencia
       let a otra variable */
    // let x = (let y = 6);

    /* Las expresiones evaluan un valor. Considera una operacion matematica, como 5 + 6, que es
       una expresion que evalua el valor 11 */
       // - Llamar a una funcion es una expresion
       // - Llamar a una macro es una expresion
       // - Un bloque de ambito creado con llaves es una expresion
    let y = {
        let x = 3;
        x + 1
        /* Las expresiones no lleva ; al final. Si se agrega, se convierte en una sentencia, y
           entonces no devolvera un valor */
    };
    println!("The value of y is: {y}");

    /* Las funciones pueden devolver valores al codigo que las llama */
    let x = five();
    println!("The value of x is: {x}");
    let x = plus_one(5);
    println!("The value of x is: {x}");
}

/* Definimos una funcion en Rust escribiendo fn seguido del nombre de la funcion y 
   un conjunto de parentesis. Las llaves indican al compilador donde comienza y 
   termina el cuerpo de la funcion. */
fn another_function() {
    println!("Another function");
}

/* Podemos definir funciones que tengan argumentos o parametros dicho coloquialmente */
// En las firmas de las funciones, se debe declarar el tipo de cada parametro
fn another_function2(x: i32) {
    println!("The value of x is {x}");
}

/* Al definir multiples parametros, separa las declaraciones de parametros con comas */
fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

/* Se debe declarar el tipo del valor de retorno despues de una flecha -> */
fn five() -> i32 {
    5 // Valor de retorno de la funcion
}

fn plus_one(x: i32) -> i32 {
    x + 1
}
