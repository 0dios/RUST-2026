# Proyecto: ejercicios del libro de Rust (RUST-2026)

El usuario estudia *The Rust Programming Language*. Cada carpeta numerada (`01/`, `02/`, `03/`, ...) corresponde a un capítulo/lección y contiene uno o más proyectos de Cargo con sus apuntes en comentarios dentro de `src/main.rs` (en español).

## Comando clave

Cuando el usuario diga algo como **"Necesito ejercicios de las nuevas lecciones que vi en el libro"**, haz lo siguiente sin pedir más contexto:

1. Lista las carpetas numeradas desde `03/` en adelante (`01/` y `02/` NO llevan ejercicios).
2. Detecta cuáles **no tienen** `README.md` en su raíz (ej. `07/README.md`). Esas son las lecciones nuevas. No toques ni regeneres los README existentes, salvo que el usuario lo pida.
3. Para cada carpeta nueva, **lee sus `src/**/*.rs`** para identificar exactamente los temas vistos y su nivel de detalle; los ejercicios deben basarse en eso, no solo en el índice del libro.
4. Crea `NN/README.md` con **10 ejercicios**.
5. Actualiza la tabla "Estado actual" de este archivo y resume al final qué carpetas se generaron.

## Reglas de contenido de los ejercicios

- **Acumulativos y progresivos:** los ejercicios de la carpeta `N` deben practicar los conceptos de *todas* las carpetas `03..N` (variables y mutabilidad, tipos de datos, funciones, control de flujo, y así sucesivamente), con énfasis en el tema nuevo de `N`. Mientras mayor el número de carpeta, más complejos implícitamente.
- **Progresión dentro del README:** del ejercicio 1 (muy sencillo, introduce el concepto nuevo) al 10 (mini programa que integra todo lo visto hasta esa carpeta).
- Prácticos y ejecutables con `cargo run`; evita dependencias externas (`rand`, etc.) salvo que el tema lo exija.
- Incluye, cuando sea útil, ejercicios de "provocar el error del compilador y explicarlo en un comentario".
- Solo enunciados, sin soluciones (el usuario quiere resolverlos). Da una solución únicamente si la pide.

## Formato del README

- Idioma: **español**, igual que los apuntes.
- Título: `# NN - Ejercicios: <temas acumulados separados por comas>`
- Línea `**Conceptos a practicar:**` con el tema nuevo y "todo lo de las carpetas anteriores".
- Cada ejercicio: `### Ejercicio N — <título corto>` seguido de un párrafo con el enunciado concreto (nombres de funciones/tipos esperados cuando ayude).
- Usa como referencia de estilo `03/README.md` a `06/README.md`.

## Estado actual

| Carpeta | Tema | README de ejercicios |
|---|---|---|
| 01, 02 | Hello World / Cargo / Guessing game | No aplica |
| 03 | Variables y mutabilidad | ✅ |
| 04 | Tipos de datos | ✅ |
| 05 | Funciones | ✅ |
| 06 | Control de flujo | ✅ |
