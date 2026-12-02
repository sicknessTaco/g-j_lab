use std::io::{self, Write};

mod console;

use g_j_lab::{PresetCase, matrix_inf_norm, solve_gauss_jordan_f32, solve_gauss_jordan_f64};

/// Imprime la supermatriz ampliada [ A | I | b ]
fn print_augmented(mat: &[Vec<f64>], n: usize) {
    for row in mat {
        print!("  [ ");
        for value in &row[..n] {
            print!("{:9.4} ", value);
        }
        print!("| ");
        for value in &row[n..2 * n] {
            print!("{:9.4} ", value);
        }
        println!("| {:9.4} ]", row[2 * n]);
    }
    println!();
}

/// Ejecuta el reporte completo y la auditoría numérica de un caso
fn run_audit_case(
    title: &str,
    a: &[Vec<f64>],
    b: &[f64],
    exact_expected: Option<&[f64]>,
    verbose: bool,
) {
    println!("================================================================================");
    println!("{}", title);
    println!("================================================================================");

    match solve_gauss_jordan_f64(a, b, verbose) {
        Ok(res) => {
            for step in &res.steps {
                println!("{}", step.description);
                print_augmented(&step.augmented, res.n);
            }
            println!("--- RESULTADOS DE FASE 2 (RANGO, DETERMINANTE, INVERSA Y SOLUCIÓN) ---");
            println!(
                "Rango(A) = {} | Rango(A|b) = {} | n = {} -> Solución Única (Teorema Rouché-Frobenius)",
                res.rank, res.rank, res.n
            );
            println!("Determinante det(A) = {:.6}\n", res.determinant);

            println!("Matriz Inversa A^-1:");
            for row in &res.inverse {
                print!("  [ ");
                for val in row {
                    print!("{:10.6} ", val);
                }
                println!("]");
            }

            println!("\nVector Solución x (f64):");
            for (i, val) in res.solution.iter().enumerate() {
                println!("  x_{} = {:.15}", i + 1, val);
            }

            // Fase 3: Auditoría Numérica
            println!("\n--- RESULTADOS DE FASE 3 (AUDITORÍA NUMÉRICA Y CONDICIONAMIENTO) ---");
            let norm_a = matrix_inf_norm(a);
            let norm_inv = matrix_inf_norm(&res.inverse);
            let cond_number = norm_a * norm_inv;
            println!("Norma infinito ||A||_inf    = {:.6}", norm_a);
            println!("Norma infinito ||A^-1||_inf = {:.6}", norm_inv);
            println!("Número de condición K_inf(A) = {:.6}", cond_number);

            // Cálculo del vector residual r = A*x - b
            let mut max_residual = 0.0_f64;
            for i in 0..res.n {
                let ax_i: f64 = (0..res.n).map(|j| a[i][j] * res.solution[j]).sum();
                let res_i = (ax_i - b[i]).abs();
                if res_i > max_residual {
                    max_residual = res_i;
                }
            }
            println!(
                "Error Residual Máximo ||Ax - b||_inf (f64) = {:.3e}",
                max_residual
            );

            // Comparación f32 vs f64 vs Solución Analítica Exacta
            if let Some(sol_f32) = solve_gauss_jordan_f32(a, b) {
                println!("\nComparativa de precisión (Analítica Exacta vs IEEE 754 f64 vs f32):");
                println!(
                    "  {:>4} | {:>14} | {:>20} | {:>14} | {:>12} | {:>12}",
                    "Var", "Exacta (Man.)", "Rust f64", "Rust f32", "Err |f64|", "Err |f32|"
                );
                println!("  {}", "-".repeat(88));
                for (i, value_f32) in sol_f32.iter().enumerate() {
                    let exact = exact_expected.map(|e| e[i]).unwrap_or(res.solution[i]);
                    let err_f64 = (res.solution[i] - exact).abs();
                    let err_f32 = (*value_f32 as f64 - exact).abs();
                    println!(
                        "  x_{:<2} | {:14.6} | {:20.15} | {:14.7} | {:12.3e} | {:12.3e}",
                        i + 1,
                        exact,
                        res.solution[i],
                        value_f32,
                        err_f64,
                        err_f32
                    );
                }
            }
            println!();
        }
        Err(e) => println!("Error al resolver el sistema: {}\n", e),
    }
}

/// Modo interactivo para ingresar cualquier matriz n x n en el taller
fn interactive_custom_matrix() {
    print!("¿Deseas ingresar otro sistema personalizado (n x n)? (s/n): ");
    io::stdout().flush().unwrap();
    let mut ans = String::new();
    if io::stdin().read_line(&mut ans).is_ok() && ans.trim().eq_ignore_ascii_case("s") {
        print!("Ingresa el orden n de la matriz: ");
        io::stdout().flush().unwrap();
        let mut n_str = String::new();
        io::stdin().read_line(&mut n_str).unwrap();
        let n: usize = n_str.trim().parse().expect("Orden n inválido");

        let mut a = vec![vec![0.0; n]; n];
        let mut b = vec![0.0; n];

        println!(
            "Ingresa cada fila de la matriz ampliada (n coeficientes de A seguidos de b_i separados por espacio):"
        );
        for i in 0..n {
            print!("Fila {}: ", i + 1);
            io::stdout().flush().unwrap();
            let mut row_str = String::new();
            io::stdin().read_line(&mut row_str).unwrap();
            let vals: Vec<f64> = row_str
                .split_whitespace()
                .map(|v| v.parse::<f64>().expect("Número inválido"))
                .collect();
            assert_eq!(
                vals.len(),
                n + 1,
                "Debes ingresar exactamente n + 1 valores."
            );
            a[i].copy_from_slice(&vals[..n]);
            b[i] = vals[n];
        }
        run_audit_case("SISTEMA PERSONALIZADO (n x n)", &a, &b, None, true);
    }
}

fn main() {
    let credits = match g_j_lab::checksum::check_startup() {
        Ok(credits) => credits,
        Err(rejected) => {
            eprintln!("{rejected}");
            g_j_lab::checksum::report_cleanup(&rejected.finish());
            std::process::exit(78);
        }
    };
    println!("Créditos · {}", credits.author());
    match std::env::args().nth(1).as_deref() {
        Some("--calculadora") => {
            console::run(&credits);
            return;
        }
        Some("--empaquetar") => {
            let args: Vec<_> = std::env::args().skip(2).collect();
            if args.len() != 2 {
                eprintln!("Uso: --empaquetar grafico|g-j_lab CARPETA_NUEVA");
                std::process::exit(2);
            }
            if let Err(error) = g_j_lab::checksum::package(&args[0], std::path::Path::new(&args[1]))
            {
                eprintln!("{error}");
                std::process::exit(2);
            }
            println!("Distribución completa creada en {}", args[1]);
            return;
        }
        Some("--help" | "-h") => {
            println!(
                "Matrix Lab · Gauss-Jordan\ncargo run -- --calculadora    Calculadora interactiva y sistemas rectangulares\ncargo run                    Reportes originales de red eléctrica y Hilbert\ncargo run --features gui --bin grafico    Interfaz gráfica completa\ncargo run -- --empaquetar grafico|g-j_lab CARPETA_NUEVA    Distribución completa"
            );
            return;
        }
        Some(option) => {
            eprintln!("Opción desconocida: {option}. Usa --help.");
            std::process::exit(2);
        }
        None => {}
    }
    for (preset, title, verbose) in [
        (
            PresetCase::Circuit,
            "CASO 1: RED ELÉCTRICA EN ESCALERA DE 4 NODOS (ORDEN 4x4 - BIEN CONDICIONADA)",
            true,
        ),
        (
            PresetCase::Hilbert,
            "CASO 2 (AUDITORÍA FASE 3): MATRIZ DE HILBERT 4x4 (SISTEMA MAL CONDICIONADO)",
            false,
        ),
    ] {
        let system = preset.system();
        run_audit_case(
            title,
            &system.a,
            &system.b,
            system.exact_expected.as_deref(),
            verbose,
        );
    }
    interactive_custom_matrix();
}
