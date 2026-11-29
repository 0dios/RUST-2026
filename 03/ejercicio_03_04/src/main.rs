const SEGUNDOS_MINUTO: i32 = 60;
const MINUTOS_HORA: i32 = 60;
const HORAS_DIA: i32 = 24;

const SEGUNDOS_DIA: i32 = SEGUNDOS_MINUTO * MINUTOS_HORA * HORAS_DIA;

fn main() {
    println!("Segundos por dia: {SEGUNDOS_DIA}");
}
