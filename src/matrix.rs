//! Operaciones y procedimientos para matrices reales, también rectangulares.
use crate::{Matrix, parse_number};

pub const TOLERANCE: f64 = 1e-12;

#[derive(Clone, Debug)]
pub struct Step {
    pub description: String,
    pub matrix: Matrix,
}

#[derive(Clone, Debug)]
pub struct Calculation {
    pub matrix: Option<Matrix>,
    pub scalar: Option<f64>,
    pub explanation: String,
    pub steps: Vec<Step>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Scale,
    Transpose,
    Determinant,
    Inverse,
    Power,
    Rref,
    Rank,
    Trace,
    Cofactors,
    Adjugate,
}

impl Operation {
    pub const ALL: [Self; 13] = [
        Self::Add,
        Self::Subtract,
        Self::Multiply,
        Self::Scale,
        Self::Transpose,
        Self::Determinant,
        Self::Inverse,
        Self::Power,
        Self::Rref,
        Self::Rank,
        Self::Trace,
        Self::Cofactors,
        Self::Adjugate,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Add => "Suma · A + B",
            Self::Subtract => "Resta · A − B",
            Self::Multiply => "Multiplicación · A × B",
            Self::Scale => "Escalar · kA",
            Self::Transpose => "Transpuesta · A^T",
            Self::Determinant => "Determinante · det(A)",
            Self::Inverse => "Inversa · A^(-1)",
            Self::Power => "Potencia · A^n",
            Self::Rref => "Gauss-Jordan · RREF",
            Self::Rank => "Rango · rg(A)",
            Self::Trace => "Traza · tr(A)",
            Self::Cofactors => "Matriz de cofactores",
            Self::Adjugate => "Adjunta · adj(A)",
        }
    }

    pub fn rule(self) -> &'static str {
        match self {
            Self::Add => {
                "A y B deben tener las mismas dimensiones. Suma las entradas de la misma posición: c[i,j] = a[i,j] + b[i,j]."
            }
            Self::Subtract => {
                "A y B deben tener las mismas dimensiones. Resta las entradas de la misma posición: c[i,j] = a[i,j] − b[i,j]."
            }
            Self::Multiply => {
                "Columnas de A = filas de B. Cada entrada es el producto punto de una fila y una columna: c[i,j] = Σ a[i,k] · b[k,j]. En general, AB ≠ BA."
            }
            Self::Scale => "Multiplica cada entrada de A por el número k: c[i,j] = k · a[i,j].",
            Self::Transpose => {
                "Intercambia filas y columnas: (A^T)[i,j] = a[j,i]. Una matriz m × n pasa a ser n × m."
            }
            Self::Determinant => {
                "Solo matrices cuadradas. Triangulariza con pivoteo parcial; multiplica los pivotes y cambia el signo por cada intercambio de filas. Si falta un pivote, det(A) = 0."
            }
            Self::Inverse => {
                "Solo matrices cuadradas de rango completo. Reduce [A | I] con Gauss-Jordan hasta [I | A^(-1)]. Comprueba que A · A^(-1) = I."
            }
            Self::Power => {
                "Solo matrices cuadradas. A^0 = I; para n > 0 multiplica A sucesivamente; para n < 0 usa (A^(-1))^(-n). El exponente debe ser entero entre −12 y 12."
            }
            Self::Rref => {
                "Admite matrices rectangulares. Intercambia filas, convierte cada pivote en 1 y anula su columna arriba y abajo. Las columnas sin pivote se saltan."
            }
            Self::Rank => {
                "Reduce A con Gauss-Jordan y cuenta los pivotes. El rango es el número de filas o columnas linealmente independientes."
            }
            Self::Trace => {
                "Solo matrices cuadradas. Suma la diagonal principal: tr(A) = a₁₁ + a₂₂ + … + aₙₙ."
            }
            Self::Cofactors => {
                "Solo matrices cuadradas. Elimina la fila i y la columna j, calcula el determinante del menor y aplica el signo: C[i,j] = (−1)^(i+j) · det(M[i,j])."
            }
            Self::Adjugate => {
                "La adjunta clásica es la transpuesta de la matriz de cofactores. Si det(A) ≠ 0, A^(-1) = adj(A) / det(A). No es la transpuesta conjugada."
            }
        }
    }

    pub fn needs_b(self) -> bool {
        matches!(self, Self::Add | Self::Subtract | Self::Multiply)
    }
}

pub fn shape(a: &[Vec<f64>]) -> Result<(usize, usize), String> {
    let _credits = crate::checksum::embedded_credits()?;
    let columns = a.first().map_or(0, Vec::len);
    if a.is_empty() || columns == 0 || a.iter().any(|row| row.len() != columns) {
        return Err(
            "La matriz debe tener al menos una fila y una columna, todas de igual longitud.".into(),
        );
    }
    finite(a)?;
    Ok((a.len(), columns))
}

fn finite(a: &[Vec<f64>]) -> Result<(), String> {
    if a.iter().flatten().any(|value| !value.is_finite()) {
        return Err(
            "El cálculo contiene valores fuera del rango de f64. Reescala los datos.".into(),
        );
    }
    Ok(())
}

fn square(a: &[Vec<f64>]) -> Result<usize, String> {
    let (rows, columns) = shape(a)?;
    if rows != columns {
        return Err(format!(
            "Esta operación requiere una matriz cuadrada; A es {rows} × {columns}."
        ));
    }
    Ok(rows)
}

pub fn identity(n: usize) -> Matrix {
    (0..n)
        .map(|i| (0..n).map(|j| f64::from(i == j)).collect())
        .collect()
}

pub fn transpose(a: &[Vec<f64>]) -> Result<Matrix, String> {
    let (rows, columns) = shape(a)?;
    Ok((0..columns)
        .map(|j| (0..rows).map(|i| a[i][j]).collect())
        .collect())
}

pub fn multiply(a: &[Vec<f64>], b: &[Vec<f64>]) -> Result<Matrix, String> {
    let (rows, inner) = shape(a)?;
    let (b_rows, columns) = shape(b)?;
    if inner != b_rows {
        return Err(format!(
            "No se puede multiplicar: A tiene {inner} columnas y B tiene {b_rows} filas. Deben coincidir."
        ));
    }
    let result: Matrix = (0..rows)
        .map(|i| {
            (0..columns)
                .map(|j| (0..inner).map(|k| a[i][k] * b[k][j]).sum())
                .collect()
        })
        .collect();
    finite(&result)?;
    Ok(result)
}

#[derive(Clone, Debug)]
pub struct Reduction {
    pub matrix: Matrix,
    pub pivot_columns: Vec<usize>,
    pub steps: Vec<Step>,
}

/// Escala cada ecuación antes del pivoteo: la tolerancia es relativa a su fila.
/// `pivot_limit` excluye los términos independientes de la búsqueda de pivotes.
fn reduce(a: &[Vec<f64>], pivot_limit: usize) -> Result<Reduction, String> {
    let (rows, columns) = shape(a)?;
    let mut matrix = a.to_vec();
    let mut steps = vec![Step {
        description: "Matriz inicial".into(),
        matrix: matrix.clone(),
    }];
    for i in 0..rows {
        let coefficient_scale = matrix[i][..pivot_limit]
            .iter()
            .map(|v| v.abs())
            .fold(0.0, f64::max);
        let scale = if coefficient_scale == 0.0 {
            matrix[i].iter().map(|v| v.abs()).fold(0.0, f64::max)
        } else {
            coefficient_scale
        };
        if scale != 0.0 && scale != 1.0 {
            for value in &mut matrix[i] {
                *value /= scale;
            }
            finite(&matrix)?;
            steps.push(Step {
                description: format!("Escalar F{}: F{} / ({scale:.6e})", i + 1, i + 1),
                matrix: matrix.clone(),
            });
        }
    }
    let mut pivot_columns = Vec::new();
    for col in 0..pivot_limit {
        let next = pivot_columns.len();
        if next == rows {
            break;
        }
        let best = (next..rows)
            .max_by(|&i, &j| matrix[i][col].abs().total_cmp(&matrix[j][col].abs()))
            .unwrap();
        if matrix[best][col].abs() <= TOLERANCE {
            continue;
        }
        if best != next {
            matrix.swap(best, next);
            steps.push(Step {
                description: format!("Intercambiar F{} y F{}", next + 1, best + 1),
                matrix: matrix.clone(),
            });
        }
        let pivot = matrix[next][col];
        for value in &mut matrix[next] {
            *value /= pivot;
        }
        matrix[next][col] = 1.0;
        finite(&matrix)?;
        steps.push(Step {
            description: format!(
                "Pivote en columna {}: F{} / ({pivot:.6e})",
                col + 1,
                next + 1
            ),
            matrix: matrix.clone(),
        });
        let pivot_row = matrix[next].clone();
        for row in 0..rows {
            if row == next {
                continue;
            }
            let factor = matrix[row][col];
            if factor == 0.0 {
                continue;
            }
            for j in 0..columns {
                matrix[row][j] -= factor * pivot_row[j];
            }
            matrix[row][col] = 0.0;
            finite(&matrix)?;
            steps.push(Step {
                description: format!(
                    "F{} = F{} − ({factor:.6e}) · F{}",
                    row + 1,
                    row + 1,
                    next + 1
                ),
                matrix: matrix.clone(),
            });
        }
        pivot_columns.push(col);
    }
    // Solo los residuos de coeficientes sin pivote se anulan según la tolerancia.
    for row in matrix.iter_mut().skip(pivot_columns.len()) {
        for value in &mut row[..pivot_limit] {
            if value.abs() <= TOLERANCE {
                *value = 0.0;
            }
        }
    }
    steps.push(Step {
        description: format!("Forma reducida final: {} pivotes", pivot_columns.len()),
        matrix: matrix.clone(),
    });
    Ok(Reduction {
        matrix,
        pivot_columns,
        steps,
    })
}

pub fn rref(a: &[Vec<f64>]) -> Result<Reduction, String> {
    let (_, columns) = shape(a)?;
    reduce(a, columns)
}

fn determinant_steps(a: &[Vec<f64>]) -> Result<(f64, Vec<Step>), String> {
    let n = square(a)?;
    let mut matrix = a.to_vec();
    let mut scales: Vec<f64> = a
        .iter()
        .map(|r| r.iter().map(|v| v.abs()).fold(0.0, f64::max))
        .collect();
    let mut steps = vec![Step {
        description: "Triangularizar A sin normalizar pivotes".into(),
        matrix: matrix.clone(),
    }];
    let mut product = 1.0;
    let mut log_product = 0.0;
    let mut sign = 1.0;
    for col in 0..n {
        let score = |i: usize| {
            if scales[i] == 0.0 {
                0.0
            } else {
                matrix[i][col].abs() / scales[i]
            }
        };
        let best = (col..n)
            .max_by(|&i, &j| score(i).total_cmp(&score(j)))
            .unwrap();
        if score(best) <= TOLERANCE {
            steps.push(Step {
                description: format!("Columna {} sin pivote numérico: det(A) = 0", col + 1),
                matrix,
            });
            return Ok((0.0, steps));
        }
        if best != col {
            matrix.swap(best, col);
            scales.swap(best, col);
            sign = -sign;
            steps.push(Step {
                description: format!(
                    "F{} ↔ F{}: cambia el signo del determinante",
                    col + 1,
                    best + 1
                ),
                matrix: matrix.clone(),
            });
        }
        let pivot = matrix[col][col];
        product *= pivot;
        log_product += pivot.abs().ln();
        if pivot < 0.0 {
            sign = -sign;
        }
        for row in col + 1..n {
            let factor = matrix[row][col] / pivot;
            if factor == 0.0 {
                continue;
            }
            for j in col + 1..n {
                matrix[row][j] -= factor * matrix[col][j];
            }
            matrix[row][col] = 0.0;
            finite(&matrix)?;
            steps.push(Step {
                description: format!(
                    "F{} = F{} − ({factor:.6e}) · F{}; el determinante se conserva",
                    row + 1,
                    row + 1,
                    col + 1
                ),
                matrix: matrix.clone(),
            });
        }
    }
    let determinant = if product.is_finite() && product != 0.0 {
        sign * product.abs()
    } else {
        sign * log_product.exp()
    };
    if !determinant.is_finite() || determinant == 0.0 {
        return Err(
            "El determinante queda fuera del rango representable de f64. Reescala A.".into(),
        );
    }
    steps.push(Step {
        description: format!(
            "Producto de la diagonal × signo de intercambios: det(A) = {determinant}"
        ),
        matrix,
    });
    Ok((determinant, steps))
}

pub fn determinant(a: &[Vec<f64>]) -> Result<f64, String> {
    determinant_steps(a).map(|(value, _)| value)
}

fn inverse_steps(a: &[Vec<f64>]) -> Result<(Matrix, Vec<Step>), String> {
    let n = square(a)?;
    let augmented: Matrix = a
        .iter()
        .zip(identity(n))
        .map(|(row, eye)| row.iter().copied().chain(eye).collect())
        .collect();
    let mut reduction = reduce(&augmented, n)?;
    if reduction.pivot_columns.len() != n {
        return Err("A es singular según la tolerancia numérica: no tiene inversa. Puedes consultar su rango y forma reducida.".into());
    }
    reduction.steps[0].description = "Construir la matriz ampliada [A | I]".into();
    let inverse: Matrix = reduction
        .matrix
        .iter()
        .map(|row| row[n..].to_vec())
        .collect();
    reduction.steps.push(Step {
        description: "El bloque derecho de [I | A^(-1)] es la inversa".into(),
        matrix: inverse.clone(),
    });
    Ok((inverse, reduction.steps))
}

pub fn inverse(a: &[Vec<f64>]) -> Result<Matrix, String> {
    inverse_steps(a).map(|(value, _)| value)
}

pub fn calculate(
    op: Operation,
    a: &[Vec<f64>],
    b: &[Vec<f64>],
    scalar: f64,
    exponent: i32,
) -> Result<Calculation, String> {
    let (rows, columns) = shape(a)?;
    let mut result = Calculation {
        matrix: None,
        scalar: None,
        explanation: op.rule().into(),
        steps: Vec::new(),
    };
    match op {
        Operation::Add | Operation::Subtract => {
            if shape(b)? != (rows, columns) {
                return Err(
                    "Para sumar o restar, A y B deben tener las mismas dimensiones.".into(),
                );
            }
            let mut output = vec![vec![0.0; columns]; rows];
            let sign = if op == Operation::Add { 1.0 } else { -1.0 };
            for i in 0..rows {
                for j in 0..columns {
                    output[i][j] = a[i][j] + sign * b[i][j];
                    result.steps.push(Step {
                        description: format!(
                            "c[{},{}] = ({}) {} ({}) = {}",
                            i + 1,
                            j + 1,
                            a[i][j],
                            if sign > 0.0 { "+" } else { "−" },
                            b[i][j],
                            output[i][j]
                        ),
                        matrix: output.clone(),
                    });
                }
            }
            result.matrix = Some(output);
        }
        Operation::Multiply => {
            let output = multiply(a, b)?;
            for (i, row) in output.iter().enumerate() {
                for (j, value) in row.iter().enumerate() {
                    let terms = (0..columns)
                        .map(|k| format!("({})·({})", a[i][k], b[k][j]))
                        .collect::<Vec<_>>()
                        .join(" + ");
                    result.steps.push(Step {
                        description: format!(
                            "Fila {} de A · columna {} de B: c[{},{}] = {terms} = {value}",
                            i + 1,
                            j + 1,
                            i + 1,
                            j + 1
                        ),
                        matrix: vec![row.clone()],
                    });
                }
            }
            result.matrix = Some(output);
        }
        Operation::Scale => {
            if !scalar.is_finite() {
                return Err("El escalar debe ser finito.".into());
            }
            let output: Matrix = a
                .iter()
                .map(|row| row.iter().map(|v| scalar * v).collect())
                .collect();
            for (i, row) in output.iter().enumerate() {
                result.steps.push(Step {
                    description: format!(
                        "Multiplicar cada entrada de la fila {} por k = {scalar}",
                        i + 1
                    ),
                    matrix: vec![row.clone()],
                });
            }
            result.matrix = Some(output);
        }
        Operation::Transpose => {
            let output = transpose(a)?;
            for (i, row) in output.iter().enumerate() {
                result.steps.push(Step {
                    description: format!(
                        "La columna {} de A se convierte en la fila {} de A^T",
                        i + 1,
                        i + 1
                    ),
                    matrix: vec![row.clone()],
                });
            }
            result.matrix = Some(output);
        }
        Operation::Determinant => {
            let (value, steps) = determinant_steps(a)?;
            result.scalar = Some(value);
            result.steps = steps;
        }
        Operation::Inverse => {
            let (value, steps) = inverse_steps(a)?;
            result.matrix = Some(value);
            result.steps = steps;
        }
        Operation::Rref | Operation::Rank => {
            let reduced = rref(a)?;
            if op == Operation::Rank {
                result.scalar = Some(reduced.pivot_columns.len() as f64);
            } else {
                result.matrix = Some(reduced.matrix);
            }
            result.steps = reduced.steps;
        }
        Operation::Trace => {
            let n = square(a)?;
            let mut trace = 0.0;
            for (i, row) in a.iter().enumerate().take(n) {
                trace += row[i];
                result.steps.push(Step {
                    description: format!(
                        "Sumar a[{},{}] = {}. Suma parcial = {trace}",
                        i + 1,
                        i + 1,
                        row[i]
                    ),
                    matrix: vec![vec![trace]],
                });
            }
            result.scalar = Some(trace);
        }
        Operation::Power => {
            let n = square(a)?;
            if !(-12..=12).contains(&exponent) {
                return Err("Usa un exponente entero entre −12 y 12.".into());
            }
            let base = if exponent < 0 {
                let (value, steps) = inverse_steps(a)?;
                result.steps = steps;
                value
            } else {
                a.to_vec()
            };
            let mut output = identity(n);
            result.steps.push(Step {
                description: "Comenzar con A^0 = I".into(),
                matrix: output.clone(),
            });
            for power in 1..=exponent.unsigned_abs() {
                output = multiply(&output, &base)?;
                result.steps.push(Step {
                    description: format!(
                        "Multiplicación {power}: A^{}",
                        if exponent < 0 {
                            -(power as i32)
                        } else {
                            power as i32
                        }
                    ),
                    matrix: output.clone(),
                });
            }
            result.matrix = Some(output);
        }
        Operation::Cofactors | Operation::Adjugate => {
            let n = square(a)?;
            let mut output = vec![vec![0.0; n]; n];
            for (i, row) in output.iter_mut().enumerate() {
                for (j, value) in row.iter_mut().enumerate() {
                    let minor: Matrix = a
                        .iter()
                        .enumerate()
                        .filter(|(r, _)| *r != i)
                        .map(|(_, r)| {
                            r.iter()
                                .enumerate()
                                .filter(|(c, _)| *c != j)
                                .map(|(_, v)| *v)
                                .collect()
                        })
                        .collect();
                    let det = if n == 1 { 1.0 } else { determinant(&minor)? };
                    *value = if (i + j) % 2 == 0 { det } else { -det };
                    result.steps.push(Step { description: format!("C[{},{}] = (−1)^{} · det(M) = {}. El menor vacío tiene determinante 1.",i+1,j+1,i+j+2,*value), matrix: if n==1 {vec![vec![1.0]]} else {minor} });
                }
            }
            if op == Operation::Adjugate {
                output = transpose(&output)?;
                result.steps.push(Step {
                    description: "Transponer la matriz de cofactores para obtener adj(A)".into(),
                    matrix: output.clone(),
                });
            }
            result.matrix = Some(output);
        }
    }
    if let Some(matrix) = &result.matrix {
        finite(matrix)?;
    }
    if result.scalar.is_some_and(|value| !value.is_finite()) {
        return Err("El resultado excedió el rango de f64. Reescala los datos.".into());
    }
    Ok(result)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolutionKind {
    Unique,
    Infinite,
    Inconsistent,
}

#[derive(Clone, Debug)]
pub struct SystemSolution {
    pub kind: SolutionKind,
    pub rank_a: usize,
    pub rank_augmented: usize,
    pub particular: Option<Vec<f64>>,
    /// Base del espacio nulo: x = particular + Σ tᵢ · null_basis[i].
    pub null_basis: Vec<Vec<f64>>,
    pub free_columns: Vec<usize>,
    pub reduced: Matrix,
    pub steps: Vec<Step>,
}

pub fn solve_system(a: &[Vec<f64>], b: &[f64]) -> Result<SystemSolution, String> {
    let (rows, columns) = shape(a)?;
    if b.len() != rows || b.iter().any(|v| !v.is_finite()) {
        return Err("b debe tener un número finito por cada fila de A.".into());
    }
    let augmented: Matrix = a
        .iter()
        .zip(b)
        .map(|(row, rhs)| row.iter().copied().chain([*rhs]).collect())
        .collect();
    let reduction = reduce(&augmented, columns)?;
    let rank_a = reduction.pivot_columns.len();
    let inconsistent = reduction
        .matrix
        .iter()
        .skip(rank_a)
        .any(|row| row[columns].abs() > TOLERANCE);
    let kind = if inconsistent {
        SolutionKind::Inconsistent
    } else if rank_a == columns {
        SolutionKind::Unique
    } else {
        SolutionKind::Infinite
    };
    let free_columns: Vec<usize> = (0..columns)
        .filter(|c| !reduction.pivot_columns.contains(c))
        .collect();
    let mut particular = vec![0.0; columns];
    let mut null_basis = Vec::new();
    if !inconsistent {
        for (row, &col) in reduction.pivot_columns.iter().enumerate() {
            particular[col] = reduction.matrix[row][columns];
        }
        for &free in &free_columns {
            let mut direction = vec![0.0; columns];
            direction[free] = 1.0;
            for (row, &col) in reduction.pivot_columns.iter().enumerate() {
                direction[col] = -reduction.matrix[row][free];
            }
            null_basis.push(direction);
        }
    }
    Ok(SystemSolution {
        kind,
        rank_a,
        rank_augmented: rank_a + usize::from(inconsistent),
        particular: if inconsistent { None } else { Some(particular) },
        null_basis,
        free_columns,
        reduced: reduction.matrix,
        steps: reduction.steps,
    })
}

/// Filas por salto de línea; columnas por espacios, tabuladores o punto y coma.
/// La coma se reserva al separador decimal, como en la entrada de celdas.
pub fn parse_matrix(text: &str) -> Result<Matrix, String> {
    let matrix = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .enumerate()
        .map(|(i, line)| {
            line.split(|c: char| c.is_whitespace() || c == ';')
                .filter(|part| !part.is_empty())
                .enumerate()
                .map(|(j, part)| {
                    parse_number(part)
                        .map_err(|error| format!("Fila {}, columna {}: {error}", i + 1, j + 1))
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<Matrix, _>>()?;
    shape(&matrix)?;
    Ok(matrix)
}

pub fn matrix_text(a: &[Vec<f64>]) -> String {
    a.iter()
        .map(|row| {
            row.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\t")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn classify(a: &[Vec<f64>]) -> Result<Vec<&'static str>, String> {
    let (rows, columns) = shape(a)?;
    let mut kinds = vec![if rows == columns {
        "Cuadrada"
    } else {
        "Rectangular"
    }];
    if rows == 1 {
        kinds.push("Fila");
    }
    if columns == 1 {
        kinds.push("Columna");
    }
    let scale = a.iter().flatten().map(|v| v.abs()).fold(0.0, f64::max);
    let zero = |v: f64| v.abs() <= TOLERANCE * scale;
    if a.iter().flatten().all(|&v| zero(v)) {
        kinds.push("Nula");
    }
    if rows == columns {
        let upper = a
            .iter()
            .enumerate()
            .all(|(i, row)| row.iter().enumerate().all(|(j, &v)| i <= j || zero(v)));
        let lower = a
            .iter()
            .enumerate()
            .all(|(i, row)| row.iter().enumerate().all(|(j, &v)| i >= j || zero(v)));
        if upper {
            kinds.push("Triangular superior");
        }
        if lower {
            kinds.push("Triangular inferior");
        }
        if upper && lower {
            kinds.push("Diagonal");
            if a.iter().enumerate().all(|(i, row)| zero(row[i] - a[0][0])) {
                kinds.push("Escalar");
            }
        }
        if a.iter().enumerate().all(|(i, row)| {
            row.iter()
                .enumerate()
                .all(|(j, &v)| (v - f64::from(i == j)).abs() <= TOLERANCE)
        }) {
            kinds.push("Identidad");
        }
        if a.iter()
            .enumerate()
            .all(|(i, row)| row.iter().enumerate().all(|(j, &v)| zero(v - a[j][i])))
        {
            kinds.push("Simétrica");
        }
        if a.iter()
            .enumerate()
            .all(|(i, row)| row.iter().enumerate().all(|(j, &v)| zero(v + a[j][i])))
        {
            kinds.push("Antisimétrica");
        }
        if let Ok(product) = multiply(&transpose(a)?, a)
            && product.iter().enumerate().all(|(i, row)| {
                row.iter()
                    .enumerate()
                    .all(|(j, &v)| (v - f64::from(i == j)).abs() <= 1e-10)
            })
        {
            kinds.push("Ortogonal");
        }
        kinds.push(if rref(a)?.pivot_columns.len() == rows {
            "Invertible"
        } else {
            "Singular"
        });
    }
    Ok(kinds)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatrixKind {
    Rectangular,
    Row,
    Column,
    Square,
    Zero,
    Identity,
    Diagonal,
    Scalar,
    Upper,
    Lower,
    Symmetric,
    Skew,
    Orthogonal,
    Singular,
    Hilbert,
}

impl MatrixKind {
    pub const ALL: [Self; 15] = [
        Self::Rectangular,
        Self::Row,
        Self::Column,
        Self::Square,
        Self::Zero,
        Self::Identity,
        Self::Diagonal,
        Self::Scalar,
        Self::Upper,
        Self::Lower,
        Self::Symmetric,
        Self::Skew,
        Self::Orthogonal,
        Self::Singular,
        Self::Hilbert,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::Rectangular => "Rectangular",
            Self::Row => "Fila",
            Self::Column => "Columna",
            Self::Square => "Cuadrada invertible",
            Self::Zero => "Nula",
            Self::Identity => "Identidad",
            Self::Diagonal => "Diagonal",
            Self::Scalar => "Escalar",
            Self::Upper => "Triangular superior",
            Self::Lower => "Triangular inferior",
            Self::Symmetric => "Simétrica",
            Self::Skew => "Antisimétrica",
            Self::Orthogonal => "Ortogonal",
            Self::Singular => "Singular",
            Self::Hilbert => "Hilbert",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Rectangular => {
                "Tiene distinto número de filas y columnas. Puedes sumarla con otra del mismo tamaño, transponerla, reducirla y multiplicarla si las dimensiones lo permiten. No tiene determinante ni inversa bilateral."
            }
            Self::Row => {
                "Tiene una sola fila. Su transpuesta es una matriz columna. Su producto por una columna compatible es un producto punto."
            }
            Self::Column => {
                "Tiene una sola columna. Sirve para representar vectores como b y x. Una fila por una columna produce un escalar; una columna por una fila produce una matriz."
            }
            Self::Square => {
                "Tiene igual número de filas y columnas. Para invertirla reduce [A | I]. Solo es invertible si tiene rango completo y determinante distinto de cero."
            }
            Self::Zero => {
                "Todas sus entradas son cero. A + 0 = A; un producto compatible por 0 da una matriz nula. Su rango es 0 y una matriz nula cuadrada no tiene inversa."
            }
            Self::Identity => {
                "Tiene unos en la diagonal y ceros fuera de ella. AI = IA = A; I^(-1) = I y det(I) = 1. Es el punto de partida para calcular inversas."
            }
            Self::Diagonal => {
                "Solo la diagonal puede ser distinta de cero. Su determinante es el producto de la diagonal; si ninguna entrada diagonal es cero, su inversa contiene sus recíprocos."
            }
            Self::Scalar => {
                "Es una matriz diagonal con el mismo número k en la diagonal: kI. Su determinante es k^n y, si k ≠ 0, su inversa es (1/k)I."
            }
            Self::Upper => {
                "Tiene ceros debajo de la diagonal. Su determinante es el producto de la diagonal. Un sistema triangular superior se resuelve por sustitución hacia atrás."
            }
            Self::Lower => {
                "Tiene ceros encima de la diagonal. Su determinante es el producto de la diagonal. Un sistema triangular inferior se resuelve por sustitución hacia adelante."
            }
            Self::Symmetric => {
                "Cumple A^T = A. Para reconocerla compara las entradas reflejadas respecto de la diagonal. Puede ser invertible o singular."
            }
            Self::Skew => {
                "Cumple A^T = −A y su diagonal es cero. Si su orden es impar, su determinante es cero. Compruébalo transponiendo y cambiando el signo."
            }
            Self::Orthogonal => {
                "Cumple A^T · A = I. Sus columnas son ortonormales, A^(-1) = A^T y su determinante es 1 o −1. El ejemplo representa una rotación de 90 grados."
            }
            Self::Singular => {
                "Su determinante es cero y no tiene inversa. Reduce [A | b] y compara rangos: si rg(A) < rg(A|b), no hay solución; si los rangos coinciden y son menores que las incógnitas, hay infinitas."
            }
            Self::Hilbert => {
                "Sus entradas son 1/(i+j−1). Es simétrica y puede estar muy mal condicionada. Usa el modo Auditoría para comparar f64 y f32 y revisar el residual."
            }
        }
    }
    pub fn example(self) -> Matrix {
        match self {
            Self::Rectangular => vec![vec![1., 2., 3.], vec![4., 5., 6.]],
            Self::Row => vec![vec![1., 2., 3.]],
            Self::Column => vec![vec![1.], vec![2.], vec![3.]],
            Self::Square => vec![vec![2., 1.], vec![1., 3.]],
            Self::Zero => vec![vec![0.; 3]; 2],
            Self::Identity => identity(3),
            Self::Diagonal => vec![vec![2., 0., 0.], vec![0., 3., 0.], vec![0., 0., 4.]],
            Self::Scalar => vec![vec![3., 0.], vec![0., 3.]],
            Self::Upper => vec![vec![2., 1., -1.], vec![0., 3., 2.], vec![0., 0., 4.]],
            Self::Lower => vec![vec![2., 0., 0.], vec![1., 3., 0.], vec![-1., 2., 4.]],
            Self::Symmetric => vec![vec![2., 1., 3.], vec![1., 4., 0.], vec![3., 0., 5.]],
            Self::Skew => vec![vec![0., 2., -1.], vec![-2., 0., 3.], vec![1., -3., 0.]],
            Self::Orthogonal => vec![vec![0., -1.], vec![1., 0.]],
            Self::Singular => vec![vec![1., 2.], vec![2., 4.]],
            Self::Hilbert => (0..4)
                .map(|i| (0..4).map(|j| 1.0 / (i + j + 1) as f64).collect())
                .collect(),
        }
    }
}
