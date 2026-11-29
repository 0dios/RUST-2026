const IVA: f64 = 0.16;
const DESCUENTO_MAX: f64 = 0.20;

/* Mini programa : Boleta de compra */
fn main() {
    let pollo: f64 = 32.0;
    let huevos: f64 = 16.0;
    let arroz: f64 = 24.0;

    let subtotal = pollo + huevos + arroz;
    
    let mut total = subtotal;
    
    println!("subtotal = {subtotal}");


    total = total * ( 1.0 - DESCUENTO_MAX);
    println!("Total con Descuento del {}% = {total}", DESCUENTO_MAX * 100.0);

    let total = total * ( 1.0 + IVA );
    println!("Total con IVA de {}% = {total}", IVA * 100.0);
}
