# 06 - Ejercicios: Variables, mutabilidad, tipos de datos, funciones y control de flujo

**Conceptos a practicar:** todo lo de 03–05 + `if` / `else if` / `else`, `if` como expresión, `loop`, `break` con valor, `continue`, etiquetas de bucle (`'externo:`), `while`, `for` sobre colecciones y rangos (`1..4`, `.rev()`).

---

### Ejercicio 1 — Par o impar
Crea `fn es_par(n: i32) -> bool` y úsala con un `if` para imprimir `"par"` o `"impar"` para un número guardado en una variable.

### Ejercicio 2 — Clasificador de notas
Crea `fn clasificar(nota: u8) -> char` con `if / else if / else` que devuelva `'A'` (≥90), `'B'` (≥80), `'C'` (≥70), `'D'` (≥60) o `'F'`. Pruébala con un arreglo de 5 notas.

### Ejercicio 3 — `if` como expresión
Reescribe el ejercicio anterior usando `let letra = if ... { 'A' } else { ... };` sin `return`. Luego haz que una rama devuelva `'A'` y otra `"B"` y analiza el error de tipos.

### Ejercicio 4 — Cuenta regresiva
Con un `while` y una variable `mut`, imprime una cuenta regresiva de 10 a 1 y al final `"¡Despegue!"`. Haz una segunda versión con `for` y `(1..=10).rev()`.

### Ejercicio 5 — Suma con `for`
Crea `fn suma_hasta(n: u32) -> u32` que sume de 1 a `n` con un `for`. Compruébala contra la fórmula `n * (n + 1) / 2` guardando el resultado de la comparación en un `bool`.

### Ejercicio 6 — Recorrer un arreglo
Dado `let nums = [4, 9, 15, 22, 31, 8];` recórrelo con `for` para calcular el máximo, el mínimo, la suma y cuántos son pares (usa `continue` para saltar los impares en el conteo). Devuelve máximo y mínimo como tupla desde una función.

### Ejercicio 7 — `loop` con `break` y valor
Con `loop`, duplica una variable `mut` empezando en 1 hasta que supere 1000 y devuelve con `break` **cuántas** duplicaciones hicieron falta: `let pasos = loop { ... break contador; };`.

### Ejercicio 8 — Fibonacci
Crea `fn fibonacci(n: u32) -> u64` iterativa (con `for` o `while` y dos variables `mut`). Imprime los primeros 15 términos y compara qué pasa con `u32` vs `u64` al crecer (usa `checked_add` del tema 04).

### Ejercicio 9 — Etiquetas de bucle (tablas)
Imprime la tabla de multiplicar del 1 al 9 con dos `for` anidados. Después usa una etiqueta `'externo:` para detener **ambos** bucles en cuanto un producto sea mayor a 40.

### Ejercicio 10 — Mini programa: adivina el número (sin `rand`)
Define `const SECRETO: u32 = 37;` y un arreglo de intentos `[50, 25, 40, 30, 37, 10]`. Recórrelo con `for`; por cada intento indica si es `"muy alto"`, `"muy bajo"` o acierto (en ese caso `break` con la cantidad de intentos usados). Muestra un mensaje distinto si ningún intento acierta. Encapsula la comparación en una función que devuelva un `char` o un `bool`.
