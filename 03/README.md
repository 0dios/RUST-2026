# 03 - Ejercicios: Variables y mutabilidad

**Conceptos a practicar:** `let`, inmutabilidad por defecto, `mut`, constantes (`const`), shadowing, ámbitos (`{ }`).

> Crea cada ejercicio en su propio proyecto (`cargo new ejercicio_03_01`) o como una función separada en un solo proyecto. Ejecuta con `cargo run`.

---

### Ejercicio 1 — Inmutable vs mutable
Declara `let edad = 20;` e imprímela. Luego intenta reasignarla (`edad = 21;`) y **lee el error del compilador**. Corrígelo con `mut` e imprime ambos valores. Anota en un comentario qué dice el error.

### Ejercicio 2 — Contador manual
Crea `let mut contador = 0;` y súmale 1 cinco veces seguidas (sin bucles), imprimiendo el valor después de cada suma. Usa `+=`.

### Ejercicio 3 — Intercambio de valores
Declara dos variables mutables `a = 10` y `b = 20`. Intercambia sus valores usando una tercera variable temporal. Imprime antes y después.

### Ejercicio 4 — Constantes
Declara las constantes `SEGUNDOS_POR_MINUTO`, `MINUTOS_POR_HORA` y `HORAS_POR_DIA`. Con ellas, calcula en otra constante `SEGUNDOS_POR_DIA` (debe calcularse en tiempo de compilación). Imprímela.

### Ejercicio 5 — Constante global
Define una constante **fuera de `main`** llamada `NOMBRE_APP` y úsala dentro de `main` y de dos bloques `{ }` anidados. Explica en un comentario por qué una constante puede ser global y una `let` no.

### Ejercicio 6 — Shadowing básico
Empieza con `let x = 5;`. Haz shadowing sumándole 10, luego multiplicándolo por 2. Imprime `x` tras cada paso y predice el resultado **antes** de ejecutar.

### Ejercicio 7 — Shadowing en ámbitos
Declara `let x = 100;`. Dentro de un bloque `{ }` haz `let x = x / 4;` e imprímelo. Fuera del bloque imprime `x` otra vez. ¿Qué valor tiene cada uno y por qué?

### Ejercicio 8 — Shadowing que cambia el tipo
Declara `let dato = "12345";` (texto) y haz shadowing con `let dato = dato.len();`. Luego intenta lo mismo con `let mut dato = "12345"; dato = dato.len();` y explica en un comentario por qué falla.

### Ejercicio 9 — `mut` vs shadowing
Escribe dos versiones de un programa que convierte una temperatura: parte de `let temp = 98;`, réstale 32, multiplícala por 5 y divídela entre 9. Hazlo (a) con `mut` y (b) con shadowing. ¿Cuál deja la variable inmutable al final?

### Ejercicio 10 — Mini programa: boleta de compra
Define constantes `IVA` (por ejemplo `16`) y `DESCUENTO_MAX`. Con `let` y `mut` calcula: subtotal de 3 productos (variables inmutables), aplica un descuento mutando `total`, y usa shadowing para convertir `total` en el monto final con IVA. Imprime un resumen con `{variable}` dentro del `println!`.
