# Gauss-Jordan Lab

Dos modos para resolver sistemas cuadrados `Ax = b` mediante Gauss-Jordan con pivoteo parcial.

## Modo consola

```powershell
cargo run
```

`src/main.rs` conserva el reporte de la red eléctrica, la matriz de Hilbert y la entrada de un sistema personalizado por consola.

## Modo gráfico

```powershell
cargo run --features gui --bin grafico
```

La ventana permite:

- Editar los coeficientes de **A** y el vector **b** en una cuadrícula de orden 1 a 12.
- Cargar cinco ejemplos: red eléctrica, Hilbert, intercambio de filas, identidad y matriz singular.
- Usar números negativos, punto o coma decimal, notación científica y fracciones como `1/3`.
- Consultar la solución, determinante, rango, inversa, matriz reducida y auditoría f64/f32.
- Recorrer las operaciones de Gauss-Jordan con **Anterior**, **Siguiente** o el control de pasos.

Pulsa **Resolver sistema** o **Ctrl + Enter**. Puedes modificar cualquier ejemplo; al editarlo se descartan los resultados anteriores y su solución esperada. Al cambiar el orden se conservan los coeficientes que caben y los términos de `b` correspondientes. **Limpiar** deja las celdas vacías para introducir otro sistema.

Los errores identifican la celda que necesita corrección. Las matrices singulares o con pivotes menores que `1e-12` muestran un mensaje; el método no calcula una solución única ni inversa para esos casos.

La interfaz está en `src/gui.rs` y su ejecutable en `src/bin/grafico.rs`. Ambos modos comparten el cálculo y los casos de `src/lib.rs`. La dependencia gráfica es opcional, de modo que el modo consola no necesita compilarla.

## Verificación

```powershell
cargo test --all-targets --features gui
cargo clippy --all-targets --features gui -- -D warnings
```
