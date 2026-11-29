fn main() {
    let x = 100;

    {
        let x = x / 4;
        println!("x = {x}"); //25
    }
    
    println!("x = {x}"); //100

    /* Matiene el valor ya que x se cambio dentro de un ambito, cuando se acaba ese
       ambito, x tiene su valor original  */
}
