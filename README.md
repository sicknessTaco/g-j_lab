# Matrix Lab · Gauss-Jordan

Laboratorio de álgebra lineal en Rust, con interfaz gráfica y consola en español. Calcula con matrices reales de **1 a 12 filas y columnas**, consulta sus propiedades y recorre cada procedimiento.

## Interfaz gráfica

```sh
cargo run --features gui --bin grafico
```

La aplicación tiene cuatro espacios de trabajo:

### Calculadora

- **13 operaciones:** suma, resta, multiplicación matricial, producto por escalar, transpuesta, determinante, inversa, potencias enteras de −12 a 12, forma escalonada reducida (RREF), rango, traza, cofactores y adjunta clásica.
- Editores independientes de A y B, con dimensiones rectangulares y conservación de las celdas al redimensionar.
- Reglas de compatibilidad y errores que identifican la matriz y la celda incorrecta.
- Resultado y **paso a paso**, con navegación por botones y deslizador. La inversa muestra la reducción de `[A | I]` a `[I | A⁻¹]`.
- Intercambio de A y B, reutilización del resultado como A e historial de los últimos 20 cálculos de la sesión, con restauración de entradas y resultados.
- Copia del resultado como tabla o del procedimiento completo al portapapeles.

### Sistemas Ax = b

Admite sistemas cuadrados, subdeterminados y sobredeterminados. Compara `rg(A)` y `rg(A|b)` para distinguir:

- **Solución única:** muestra el vector solución.
- **Infinitas soluciones:** muestra una solución particular, las variables libres y una base del espacio nulo para escribir `x = x₀ + Σ tᵢvᵢ`.
- **Sin solución:** identifica la contradicción y la diferencia entre rangos.

Incluye seis ejemplos editables y las operaciones de Gauss-Jordan sobre `[A | b]`.

### Tipos y métodos

Guía con definición, propiedades, ejemplo y botón para experimentar con **15 tipos de matrices**: rectangular, fila, columna, cuadrada invertible, nula, identidad, diagonal, escalar, triangular superior, triangular inferior, simétrica, antisimétrica, ortogonal, singular y Hilbert. Incluye las reglas y el método de cada operación. Una matriz puede pertenecer a varios tipos simultáneamente.

### Auditoría f64 / f32

Conserva el laboratorio original para sistemas cuadrados: red eléctrica, Hilbert, intercambio de filas, identidad y matriz singular. Muestra la inversa, el determinante, el número de condición, el residual y la comparación entre precisiones. Las referencias analíticas de los ejemplos se descartan al editar sus datos.

## Entrada de datos

Las celdas aceptan negativos, punto o coma decimal (`0.5`, `0,5`), notación científica (`1e-3`) y fracciones (`1/3`). **Ctrl + Enter** calcula en el espacio activo; **Tab** cambia de celda. Al editar datos o cambiar de operación se descarta el resultado anterior.

**Pegar tabla** importa filas separadas por saltos de línea y columnas por espacios, tabuladores o punto y coma. La coma queda reservada al separador decimal. En tablas escribe las fracciones sin espacios:

```text
1/2  2  -3
0,5  4  1e-3
```

La importación valida toda la tabla antes de sustituir los datos. Las entradas vacías deben completarse; **Ceros** rellena con cero y **Vaciar** limpia para escribir de nuevo.

## Consola

Calculadora interactiva con las mismas 13 operaciones, sistemas rectangulares y guía de tipos:

```sh
cargo run -- --calculadora
```

Reportes originales de red eléctrica y Hilbert, seguidos de la entrada de un sistema cuadrado:

```sh
cargo run
```

Ayuda:

```sh
cargo run -- --help
```

La dependencia gráfica es opcional; el modo consola no necesita compilarla.

## Precisión y métodos

Los cálculos son aproximados en `f64`, incluso cuando la entrada es una fracción. El nuevo motor escala cada fila antes de Gauss-Jordan y usa una tolerancia de pivote de `1e-12`, relativa a la escala de la fila de entrada. Las columnas sin pivote se saltan, lo que permite resolver matrices singulares y rectangulares. El determinante usa eliminación con pivoteo parcial escalado y corrección del signo por intercambios; los cofactores se obtienen de sus menores.

El rango y la clasificación son numéricos y dependen de la tolerancia. Los resultados no finitos y el desbordamiento se informan como errores. Para sistemas muy sensibles, revisa el modo Auditoría: este conserva el método original, con umbrales absolutos de `1e-12` en f64 y `1e-6` en f32; requiere una matriz cuadrada invertible.

## Verificación

```sh
cargo fmt --all -- --check
cargo test --all-targets --features gui
cargo clippy --all-targets --features gui -- -D warnings
cargo test --all-targets
```

Las pruebas verifican operaciones rectangulares, identidades de inversa y adjunta, signos del determinante, potencias negativas, invariancia ante escala de filas, compatibilidad de sistemas, soluciones paramétricas por sustitución, entradas inválidas y desbordamiento. Las pruebas de interfaz cubren las 13 operaciones, los resultados y pasos, los seis sistemas de ejemplo, anchos de 620 y 1180 píxeles y matrices de tamaño máximo.

El motor está en `src/matrix.rs`; el laboratorio gráfico, en `src/matrix_gui.rs`; la auditoría original, en `src/lib.rs` y `src/gui.rs`; y la calculadora de consola, en `src/console.rs`.
