fn main() {
    let decimal = 255;
    let hexadecimal = 0xff;
    let octal = 0o377;
    let binario = 0b1111_1111;

    let byte = b'A';
    //Podemos imprimir el valor en los diferentes formatos
    println!("{:#b}", byte); // Binario
    println!("{:#o}", byte); // Octal
    println!("{:#x}", byte); // Hexadecimal
    println!("{}\n", byte);    // Decimal


    // Se les tiene que poner el formato en el print, sino apareceran con su
    // valor en decimal
    if decimal == hexadecimal {
        println!("{decimal} = {:#x}, {}", hexadecimal, decimal == hexadecimal);
        if hexadecimal == octal {
            println!("{hexadecimal} = {:#o}, {}", octal, decimal == hexadecimal);
            if octal == binario {
                println!("{octal} = {:#b}, {}", binario, decimal == hexadecimal);
            }
        }
    }

    
}
