fn main() {
    // EXPRESIONES IF
    /* Perimite dividir el codigo segun las condiciones */
    let number = 7;

    // La condicion debe de ser un bool
    if number < 5 {
        println!("The condition was true");
    } else {
        println!("The condition was false");
    }


    let number = 6;

    // Se va a ejecutar solo el primer cuerpo para la cual la condicion se evalua como true
    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }

    /* Dado que if es una expresion, podemos usarlo en el lado derecho de una declaracion let */
    let condition = true;
    // Los tipos de valor tienen que ser compatibles en las dos ramas
    // let number = if condition { 5 } else { "six" }; <------ ERROR
    let number = if condition {5} else {6};
    println!("The value of number is: {number}");




    /* Rust tiene tres tipos de bluces: loop, while y for */
    // - LOOP
    /* La palabra clave loop le dice a Rust que ejecute un bloque de codigo una y otra vez
       para siempre hasta que se le indique explicitamente que se detenga */
    /* Rust tambien proporciona la palabra clave break dentro del bucle para decirle al
       programa cuando dejar de ejecutar el bucle */
    /* continue le dice al programa que omita cualquier codigo restante en esa iteracion
       del bucle y pase a la siguiente iteracion */
    loop {
        println!("again!");
        //continue;
        break;
    }

    let mut counter = 0;
    
    // Loop devuelve a counter en el break
    /* Tambien se puede usar return dentro de un loop. Mientras que break solo
       existe para el loop actual, return siempre existe para la funcion actual */
    let result = loop {
        counter += 1;

        if counter >= 10 {
            break counter * 2;
        }

    };

    println!("The results is {result}");



    /* Etiquetas de bucle para distinguir entre varios bucles */
    /* Si se tienen bucles dentro de bucles, break y continue se aplican para el bucle
       mas interno en ese punto */
    // Se puede especificar una etiqueta de bucle que luego puede usar con break o continue
    
    let mut count = 0;

    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;
        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            } 
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }
        count += 1;
    }
    println!("End count = {count}");

    // - BUCLES CONDICIONALES CON WHILE
    let mut number = 3;
    while number != 0 {
        println!("number = {number}");
        number -= 1;
    }
    println!("LIFTOFF!!!!");

    // - BUCLES A TRAVES DE UNA COLECCION CON FOR
    let a = [10, 20, 30, 40, 50];
    let mut index = 0;
    
    /* propenso a errores */
    while index < 5 {
        println!("{}", a[index]);
        index += 1;
    }

    /* forma correcta */
    for element in a {
        println!("{element}");
    }

    for i in (1..4).rev(){
        println!("{i}");
    }

}
