const NAME_APP: &str = "UlisesAPP";
fn main() {

    // Esta constante se puede usar bajo cualquier ambito debido a que se declaro
    // de manera global
    /* A diferencia de un let que no permite declararse de manera global, si importaria
       el ambito en el que se manda a llamar */

    println!("Nombre de la app: {NAME_APP}");
    {
        {
            println!("Nombre de la app: {NAME_APP}");
        }
    }
}
