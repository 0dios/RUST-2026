# 05 - Ejercicios: Variables, mutabilidad, tipos de datos y funciones

**Conceptos a practicar:** todo lo de 03 y 04 + definir funciones (`fn`), parámetros con tipo, valores de retorno, sentencias vs expresiones, bloques como expresión y `snake_case`.

---

### Ejercicio 1 — Mi primera función
Crea `fn saludar()` que imprima un saludo y llámala 3 veces desde `main`. Usa `snake_case` en el nombre.

### Ejercicio 2 — Parámetros
Crea `fn saludar_a(nombre: &str, edad: u8)` que imprima `"Hola {nombre}, tienes {edad} años"`. Llámala con dos personas distintas.

### Ejercicio 3 — Retorno de valores
Escribe `fn cuadrado(n: i32) -> i32` **sin** usar `return` (expresión final sin `;`). Después añade un `;` al final, lee el error y explica en un comentario por qué ocurre.

### Ejercicio 4 — Operaciones con flotantes
Crea `fn area_circulo(radio: f64) -> f64` usando una constante global `PI` (3.14159). Crea también `fn perimetro_circulo(radio: f64) -> f64`. Imprime ambos resultados para radio 2.5.

### Ejercicio 5 — Conversión de unidades
Crea `fn celsius_a_fahrenheit(c: f64) -> f64` y `fn fahrenheit_a_celsius(f: f64) -> f64`. Comprueba que `fahrenheit_a_celsius(celsius_a_fahrenheit(x))` devuelve `x` (con tolerancia, como en 04/ejercicio 6).

### Ejercicio 6 — Sentencias vs expresiones
Escribe `let y = { let x = 3; x * x + 1 };` y explica en comentarios cuál línea es sentencia y cuál expresión. Luego añade un `;` tras `x * x + 1` para ver cómo cambia el tipo de `y` (de `i32` a `()`).

### Ejercicio 7 — Funciones con `bool` y `char`
Crea `fn es_par(n: i32) -> bool` y `fn es_vocal(c: char) -> bool`. Pruébalas con distintos valores en `main` y guarda los resultados en variables (usa shadowing cuando repitas nombres).

### Ejercicio 8 — Tuplas como retorno
Crea `fn min_max(a: i32, b: i32, c: i32) -> (i32, i32)` que devuelva el menor y el mayor (puedes usar `.min()` y `.max()`). Desestructura el resultado con `let (menor, mayor) = ...;`.

### Ejercicio 9 — Arreglos y funciones
Crea `fn suma(arr: [i32; 5]) -> i32` y `fn promedio(arr: [i32; 5]) -> f64`. La segunda debe llamar a la primera. Pruébalas con un arreglo `mut` que modifiques entre llamadas.

### Ejercicio 10 — Mini programa: calculadora de IMC
Crea `fn imc(peso_kg: f64, estatura_m: f64) -> f64` y `fn categoria(imc: f64) -> char` que devuelva `'B'` (bajo), `'N'` (normal) o `'A'` (alto) usando una expresión (sin `if` por ahora: puedes combinar comparaciones `bool` con `as u8`). Define constantes para los umbrales. En `main` usa una tupla `(peso, estatura)`, llama a las funciones y muestra el resultado.
