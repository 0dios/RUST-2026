# 04 - Ejercicios: Variables, mutabilidad y tipos de datos

**Conceptos a practicar:** todo lo de la carpeta 03 + enteros (`i8`…`u128`, `isize`/`usize`), desbordamiento (`wrapping_`, `checked_`, `overflowing_`, `saturating_`), flotantes (`f32`/`f64`), operaciones numéricas, `bool`, `char`, tuplas y arreglos.

---

### Ejercicio 1 — Rangos de enteros
Imprime el valor mínimo y máximo de `i8`, `u8`, `i16` y `u32` usando `i8::MIN`, `u8::MAX`, etc. Guarda cada uno en una variable con su tipo anotado explícitamente.

### Ejercicio 2 — Literales numéricos
Declara el número 255 en decimal, hexadecimal (`0xff`), octal (`0o377`) y binario (`0b1111_1111`); además declara el byte `b'A'`. Comprueba con `==` que los cuatro primeros son iguales e imprime el resultado `bool`.

### Ejercicio 3 — Desbordamiento
Con `let n: u8 = 250;` aplica `wrapping_add(10)`, `checked_add(10)`, `overflowing_add(10)` y `saturating_add(10)`. Imprime los cuatro resultados y explica en comentarios la diferencia.

### Ejercicio 4 — Conversión con shadowing y `as`
Parte de `let precio = "49.90";` (texto) y conviértelo a `f64` con `.parse::<f64>().unwrap()` usando shadowing. Luego conviértelo a `i32` con `as i32` y observa qué pasa con los decimales.

### Ejercicio 5 — Operaciones numéricas
Declara `a = 17` y `b = 5` (enteros) y calcula suma, resta, producto, división entera y residuo (`%`). Repite la división con `f64` (`17.0 / 5.0`) y compara ambos resultados.

### Ejercicio 6 — Precisión de flotantes
Suma `0.1 + 0.2` en `f64` e imprímelo. Compáralo con `0.3` usando `==` y luego con una tolerancia (`(x - 0.3).abs() < 1e-9`). Haz lo mismo con `f32`.

### Ejercicio 7 — Booleanos y caracteres
Declara `let c = 'z';`. Guarda en variables `bool` si es alfabético (`c.is_alphabetic()`), si es mayúscula y si es dígito. Imprime también `c as u32` (su código Unicode) y repite con `'😻'` y `'7'`.

### Ejercicio 8 — Tuplas
Crea una tupla `persona = ("Ana", 28, 1.65)` (nombre, edad, estatura). Accede con índices (`persona.0`) y también desestructura con `let (nombre, edad, estatura) = persona;`. Crea otra tupla con `mut` y modifica la edad.

### Ejercicio 9 — Arreglos
Crea un arreglo `[i32; 5]` con notas. Imprime el primer y último elemento y su longitud con `.len()`; crea otro arreglo `[0; 10]`. Calcula (sumando por índice a mano) el total de las notas y el promedio como `f64`. Prueba acceder a un índice fuera de rango y observa el *panic*.

### Ejercicio 10 — Mini programa: ficha de estudiante
Define una constante `NOTA_APROBATORIA: f64 = 6.0`. Crea una tupla `(nombre, [nota1, nota2, nota3], activo)`. Calcula el promedio (`f64`), guarda en un `bool` si aprobó y muestra un resumen. Usa shadowing al menos una vez y `mut` al menos una vez.
