fn main() {
    // VARIABLES
    /* Las variables son inmutables por defecto */
    let mut x = 5; // para hacerla mutable se agrela la palabra "mut"
    println!("The value of x is {x}");
    x = 6;
    println!("The value of x is {x}");



    //CONSTANTES
    /* Las constantes son valores vinculados a un nombre y no se les permite cambiar */
    /* Las constantes son inmutables siempre, no se permite el uso de mut */
    /* Se pueden declarar en cualquier ambito incluyendo el ambito global */
    /* No se pueden calcular en tiempo de ejecucion */
    const THREE_HOURS_IN_SECONDS: u16 = 60 * 60 * 3;
        //La convencion es usar mayusculas con guion bajo entre palabras
        //const solo puede usar operaciones eque el compilador sepa antes de correr el codigo
    println!("{THREE_HOURS_IN_SECONDS}");


    //SHADOWING
    /* Podemos ocultar una variable usando el mismo nombre de la variable y repitiendo el uso
       de la palabra clave "let" de la siguiente manera */
    let x = 5; // x=5
    let x = x + 1; //x=6
    {
        let x = x * 2; //x=12
        println!("The value of x in the inner scope si: {x}");
        //el ambito finaliza
    }
    println!("The value of x is: {x}"); //x=6
    /* El Shadowing es diferente de mut porque obtendremos un error de tiempo de compilacion si
       accidentalmente intentamos volver a asignar esta variables sin usar la palabra "let" */
    /* Al usar let, podemos realizar algunas transformaciones en un valor, pero la variables
       debe de ser inmutable despues de que se hayan completado esas transformaciones */
    /* Otra diferencia entre mut y Shadowing es que, debido a que efectivamente estamos creando
       una nueva variable cuando usamos la palabra clave let nuevamente, podemos cambiar el tipo
       de valor pero reutilizar el mismo nombre. Como en el siguiente ejemplo: */
    let spaces: &str = "   ";
    let spaces: usize = spaces.len();
    /* ERROR DE COMPILACION */
    /*     let mut spaces = "   ";
           spaces = spaces.len(); */
    println!("{spaces}");

}
