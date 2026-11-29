fn main() {

    /* Cada valor en Rust es de un cierto tipo de dato, que le dice a Rust que tipo de
       dato se esta especificando para que sepa trabajar con ese dato */
    /* Rust debe de conocer los tipos de datos de todas las variables en tiempo de 
       compilacion */


    // TIPOS ESCALARES
        /* Un tipo escalar representa un solo valor. Rust tiene cuatro tipos escalares
           principales: enteros, numeros de punto flotante, booleanos y caracteres */
    
    // - TIPOS ENTEROS
            /* Un entero es un numero sin componente fraccionario */
            /* los tipos enteros con signo empiezan con i en lugar de u */
            //------------------------------------------------------------
            // 8-bit : i8, u8
            // 16-bit: i16, u16
            // 32-bit : i32, u32
            // 64-bit : i64, u64
            // 128-bit : i128, u128
            // Dependiente de la arquitectura : isize, usize
            //------------------------------------------------------------
            /* n es el numero de bits que usa la variante */
            /* Cada variante con signo (i) puede almacenar numeros de -(2^(n-1)) a 2^(n-1) - 1 */
            /* Cada variante sin signo (u) puede almacenar numeros de 0 a 2^n - 1 */
            /* Los tipos isize y usize depende de la arquitectura de la computadora que se este
               ejecutando (64 bits o 32 bits) */
            
            /* Los literales numericos permiten sufijos para designar el tipo
               Tambien pueden usar "_" como separador visual para facilitar la lectura del numero */
            //------------------------------------------------------------
            // Decimal : 98_222
            // Hex : 0xff
            // Octal : 0o77
            // Binario : 0b1111_0000
            //Byte (u8 solamente) : b'A'
            //------------------------------------------------------------

            /* Cuando se esta compilando en modo de lanzamiento con la bandera --release, Rust
               no incluye comprobaciones para el desbordamiento de enteros */
            /* Los valores mayores que el valor maximo que el tipo puede contener "se envuelve"
               al minimo de los valores que el tipo puede contener */
            /* Ejemplo: u8, el valor 256 se convierte en 0, el valor 257 se convierte en 1, y
               asi sucesivamente. El programa no se desbordara */

            /* Para manejar explícitamente la posibilidad de desbordamiento, puede usar estas 
               familias de métodos proporcionados por la biblioteca estándar para tipos numéricos primitivos:
                - Envolver en todos los modos con los métodos wrapping_*, como wrapping_add.
                - Devolver el valor None si hay desbordamiento con los métodos checked_*.
                - Devolver el valor y un booleano que indica si hubo desbordamiento con los métodos overflowing_*.
                - Saturar en los valores mínimos o máximos del valor con los métodos saturating_*. */
    let n: u8 = 255;
    println!("{}", n.wrapping_add(1));    // 0
    println!("{:?}", n.checked_add(1));   // None
    println!("{:?}", n.overflowing_add(1)); // (0, true)
    println!("{}", n.saturating_add(1));  // 255
        

    // - TIPOS DE PUNTO FLOTANTE
            /* Los numeros de punto flotante son numeros con puntos decimales */
            /* Los tipos de punto flotante de Rust son f32 y f64, que contienen 32 bits y 64 bits de tamano 
               respectivamente */
            /* El tipo predeterminado es f64 porque en CPUs modernas, es aproximadamente la misma velocidad que
               f32 pero es capaz de mas precision */
            // Todos los tipos de punto flotante son con signo

    let x = 2.0; //f64
    println!("{x}");
    let x: f32 = 3.0; //f32
    println!("{x}");


    // OPERACIONES NUMERICAS
    /* Rust admite las operaciones matematicas basicas que esperaria para todos los tipos de numeros:
       adicion, sustraccion, multiplicacion, division y resto */
       // La division entera se trunca hacia cero al entero mas cercano

    //Adicion
    let sum = 5 + 10;
    println!("{sum}");
    //Sustraccion
    let difference = 95.5 - 4.3;
    println!("{difference}");
    //Multiplicacion
    let product = 4 * 30;
    println!("{product}");
    //Division
    let quotient = 56.7 / 32.2;
    println!("{quotient}");
    let truncated = -5 / 3;
    println!("{truncated}");
    //Resto
    let remainder = 43 % 5;
    println!("{remainder}");

    // - TIPO BOOLEANO
            /* Un tipo booleano en Rust tiene dos posibles valores: true y false
               Los booleanos tienen un byte de tamano */
    let t = true;
    println!("{t}");
    let f: bool = false;
    println!("{f}");



    // - TIPO DE CARACTER
            /* El tipo char de Rust es el tipo alfabetico mas primitivo del lenguaje */
            /* Especificamos literales char con comillas simples, para cadena se utiliza comillas dobles */
            //El tipo char de Rust tiene un tamano de 4 bytes
            /* puede representar mucho más que ASCII.
               Letras acentuadas; Caracteres chinos, japoneses y coreanos; Emojis; y espacios de ancho cero */
    let c = 'z';
    println!("{c}");
    let z: char = 'Z';
    println!("{z}");
    let heart_eyed_cat = '😻';
    println!("{heart_eyed_cat}");



    // TIPOS COMPUESTOS
        /* Los tipos compuestos pueden agrupar multiples valores en un solo tipo
           Rust tiene dos tipos compuestos primitivos: tuplas y arreglos */
    
    // - TIPO TUPLA
            /* Una tupla es una forma general de agrupar varios valores de distintos tipos en
               un tipo compuesto. Las tuplas tienen una longitud fija, una vez declaradas
               su tamano no puede aumentar ni disminuir */
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    println!("{:?}", tup);
    //Desestructurar valores de una tupla
    let (x, y, z) = tup;
    println!("The value of x is: {x}, y: {y}, z: {z}");
    /* Tambien podemos acceder directamente a un elemento de la tupla usando un punto (.) 
       seguido del valor del indice al que queremos acceder */
    let five_hundred = tup.0;
    println!("{five_hundred}");
    let six_point_four = tup.1;
    println!("{six_point_four}");
    let one = tup.2;
    println!("{one}");
            /* La tupla sin ningun valor tiene un nombre especial, unit. Este valor y su tipo
               correspondiente estan escritos ambos como () y representa un valor vacio o un
               tipo de retorno vacio. Las expresiones devuelven implicitamente el valor unit
               si no devuelven ningun otro valor */

    

    // - TIPO ARREGLO
            /* A diferencia de una tupla, cada elemento de un arreglo debe de tener el mismo tipo
               Los arreglos en Rust tienen una logitud fija */
    let a: [i32; 5] = [1, 2, 3, 4, 5];
            /* Los arreglos son utiles cuando desea que sus datos se asignen en el stack en lugar
               del heap o cuando desea asegurarse de que siempre tenga un numero fijo de elementos */
    
    // un Vector es un tipo de coleccion similar proporcionado por la biblioteca estandar que puede crecer
    // o reducir su tamano porque sus contenidos viven en el heap
    let months = ["January", "February", "March", "April", "May", "June", "July",
                              "August", "September", "October", "November", "December"];
    println!("{:?}", months);
    let b: [i32; 5] = [3; 5]; // Contendra 5 elementos con el valor de 3
    println!("{:?}", b);
    /* Un arreglo es un trozo de memoria de tamano fijo y conocido que puede asignarse a la pila.
       Se puede acceder a los elementos de un arreglo utilizando la indexacion */
    let first = a[0];
    println!("{first}");
    let second = a[1];
    println!("{second}");

            /* Que sucede si se intenta acceder a un elemento de un arreglo que esta mas alla
               del final del arreglo */
    
    println!("Please enter an array index: ");
    let mut input: String = String::new();

    match std::io::stdin().read_line(&mut input) {
        Ok(_) => {},
        Err(_) => {
            eprintln!("Invalid Input!");
            return;
        }
    }

    let input: usize = match input.trim().parse() {
        Ok(numero) => numero,
        Err(_) => {
            println!("Invalid Number!");
            return;
        }
    };

    let element: i32 = a[input];

    println!("The value of the element at index {input} is: {element}")
    /* Si se introduce un numero mas alla del final del arreglo Rust entrara en panico */
    /* Esta comprobacion tiene que ocurrir en tiempo de ejecucion */
    /* Este es un ejemplo de los principios de seguridad de memoria de Rust en accion. En muchos
       lenguajes de bajo nivel, este tipo de comprobacion no se hace, y cuando proporcionas un indice
       incorrecto, se puede acceder a memoria invalida. Rust protege contra este tipo de error saliendo
       inmediatamente en lugar de permitir el acceso a la memoria y continuar */

}