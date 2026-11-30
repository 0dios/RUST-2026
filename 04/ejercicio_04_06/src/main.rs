fn main() {

    /* f64 tiene el doble de precision */
    /* 0.1 y 0.2 no se pueden representar exactamente en binario
       como 1/3 en decimla, asi que se guardan aproximaciones y el
       erro se acumula al sumarlas */
    let v1: f64 = 0.1;
    let v2: f64 = 0.2;
    let suma: f64 = v1 + v2;
    println!("Suma: {suma}");
    //comparar flotantes es peligroso: compara bit a bit
    println!("{}", suma == 0.3);
    //Forma correcta de comparar: Tolerancia / epsilon
    //abs da el valor absoluto, para que no importe el signo
    println!("{}", ((suma - 0.3).abs() < 1e-9));

    /* f32 tiene una precision simple */
    let v1: f32 = 0.1;
    let v2: f32 = 0.2;
    let suma: f32 = v1 + v2;
    println!("Suma: {suma}"); // 0.3
    //Da true pero no por tener mas precision, sino por el redondeo de la suma
    //por tener menos bits
    println!("{}", suma == 0.3); // true
    //La tolerancia debe de ir de acuerdo al tipo
    //f32::EPSILON o f64::EPSILON
    println!("{}", ((suma - 0.3).abs() < 1e-9));

    /* Nunca hay que comparar flotantes con ==, es mejor utilizar tolerancias */
}
