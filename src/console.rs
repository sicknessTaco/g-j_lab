//! Calculadora interactiva que usa el mismo motor que la interfaz gráfica.
use g_j_lab::{
    Matrix,
    matrix::{self, MatrixKind, Operation, SolutionKind},
    parse_number,
};
use std::io::{self, Write};

fn read(prompt: &str) -> Result<String, String> {
    print!("{prompt}");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut line = String::new();
    if io::stdin()
        .read_line(&mut line)
        .map_err(|e| e.to_string())?
        == 0
    {
        return Err("Entrada finalizada.".into());
    }
    Ok(line.trim().into())
}

fn dimension(prompt: &str) -> Result<usize, String> {
    let value = read(prompt)?
        .parse::<usize>()
        .map_err(|_| "Ingresa una dimensión entera entre 1 y 12.".to_string())?;
    if !(1..=12).contains(&value) {
        return Err("La dimensión debe estar entre 1 y 12.".into());
    }
    Ok(value)
}

fn read_matrix(name: &str) -> Result<Matrix, String> {
    println!("Matriz {name}");
    let rows = dimension("Filas (1 a 12): ")?;
    let columns = dimension("Columnas (1 a 12): ")?;
    println!("Una fila por línea. Separa columnas con espacios o ;. Acepta 1/3, 0,5 y 1e-3.");
    let mut matrix = Vec::new();
    for row in 0..rows {
        let line = read(&format!("Fila {}: ", row + 1))?;
        let parsed = matrix::parse_matrix(&line)?;
        if parsed[0].len() != columns {
            return Err(format!("La fila {} necesita {columns} valores.", row + 1));
        }
        matrix.push(parsed[0].clone());
    }
    Ok(matrix)
}

fn print_matrix(matrix: &[Vec<f64>]) {
    for row in matrix {
        println!(
            "[ {} ]",
            row.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("  ")
        );
    }
}

fn action(choice: usize) -> Result<(), String> {
    if choice == 15 {
        for kind in MatrixKind::ALL {
            println!("\n{}\n{}", kind.title(), kind.description());
            print_matrix(&kind.example());
        }
        return Ok(());
    }
    let a = read_matrix("A")?;
    if choice == 14 {
        let b = read_matrix("b (una columna, mismas filas que A)")?;
        if b[0].len() != 1 {
            return Err("b debe tener una sola columna.".into());
        }
        let solution = matrix::solve_system(&a, &b.iter().map(|row| row[0]).collect::<Vec<_>>())?;
        println!(
            "{}",
            match solution.kind {
                SolutionKind::Unique => "Solución única",
                SolutionKind::Infinite => "Infinitas soluciones",
                SolutionKind::Inconsistent => "Sin solución",
            }
        );
        println!(
            "rg(A) = {}; rg(A|b) = {}",
            solution.rank_a, solution.rank_augmented
        );
        if let Some(particular) = solution.particular {
            println!("x₀ = {particular:?}");
        }
        if !solution.null_basis.is_empty() {
            println!("Solución general: x = x₀ + Σ t_i · v_i, t_i reales");
        }
        for (i, basis) in solution.null_basis.iter().enumerate() {
            println!("v{} = {basis:?}", i + 1);
        }
        for step in solution.steps {
            println!("\n{}", step.description);
            print_matrix(&step.matrix);
        }
    } else {
        let op = Operation::ALL[choice - 1];
        println!("{}", op.rule());
        let b = if op.needs_b() {
            read_matrix("B")?
        } else {
            Vec::new()
        };
        let scalar = if op == Operation::Scale {
            parse_number(&read("Escalar k: ")?)?
        } else {
            1.0
        };
        let exponent = if op == Operation::Power {
            read("Exponente entero (−12 a 12): ")?
                .parse::<i32>()
                .map_err(|_| "El exponente debe ser entero.".to_string())?
        } else {
            1
        };
        let result = matrix::calculate(op, &a, &b, scalar, exponent)?;
        if let Some(value) = result.scalar {
            println!("\nResultado: {value}");
        }
        if let Some(matrix) = result.matrix {
            println!("\nResultado:");
            print_matrix(&matrix);
        }
        for (i, step) in result.steps.iter().enumerate() {
            println!("\nPaso {}: {}", i + 1, step.description);
            print_matrix(&step.matrix);
        }
    }
    Ok(())
}

pub fn run(credits: &g_j_lab::checksum::VerifiedCredits) {
    loop {
        println!("\nMATRIX LAB · CALCULADORA DE MATRICES");
        println!("Créditos · {}", credits.author());
        for (i, op) in Operation::ALL.iter().enumerate() {
            println!("{} · {}", i + 1, op.title());
        }
        println!("14 · Resolver sistemas Ax = b\n15 · Tipos de matrices y métodos\n0 · Salir");
        let choice = match read("Operación: ") {
            Ok(line) => match line.parse::<usize>() {
                Ok(0) => return,
                Ok(n @ 1..=15) => n,
                _ => {
                    println!("Elige una opción de 0 a 15.");
                    continue;
                }
            },
            Err(error) => {
                println!("{error}");
                return;
            }
        };
        if let Err(error) = action(choice) {
            println!("{error}");
            if error == "Entrada finalizada." {
                return;
            }
        }
    }
}
