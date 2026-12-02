//! Cálculo compartido por el modo consola y la interfaz gráfica.

pub mod matrix;

#[path = "Checksum.rs"]
pub mod checksum;

const INSTALLATION_MANIFEST: &str = include_str!(concat!(env!("OUT_DIR"), "/installation.md5"));

pub type Matrix = Vec<Vec<f64>>;
const EPSILON_F64: f64 = 1e-12;

#[derive(Clone, Debug)]
pub struct GaussJordanStep {
    pub description: String,
    pub augmented: Matrix,
}

#[derive(Clone, Debug)]
pub struct GaussJordanResult {
    pub n: usize,
    pub rref_augmented: Matrix,
    pub solution: Vec<f64>,
    pub inverse: Matrix,
    pub rank: usize,
    pub determinant: f64,
    pub steps: Vec<GaussJordanStep>,
}

/// Norma infinito: máximo de la suma de valores absolutos por fila.
pub fn matrix_inf_norm(mat: &[Vec<f64>]) -> f64 {
    mat.iter()
        .map(|row| row.iter().map(|val| val.abs()).sum::<f64>())
        .fold(0.0_f64, f64::max)
}

fn validate_system(a: &[Vec<f64>], b: &[f64]) -> Result<(), String> {
    let _credits = checksum::embedded_credits()?;
    let n = a.len();
    if n == 0 || b.len() != n || a.iter().any(|row| row.len() != n) {
        return Err("Las dimensiones de A (n x n) y b (n) no coinciden.".into());
    }
    if a.iter().flatten().chain(b).any(|value| !value.is_finite()) {
        return Err("Todos los coeficientes de A y b deben ser números finitos.".into());
    }
    Ok(())
}

fn record_step(steps: &mut Vec<GaussJordanStep>, enabled: bool, description: String, aug: &Matrix) {
    if enabled {
        steps.push(GaussJordanStep {
            description,
            augmented: aug.clone(),
        });
    }
}

/// Gauss-Jordan con pivoteo parcial sobre [ A | I | b ].
/// `record_steps` conserva cada operación para mostrarla en cualquiera de los modos.
pub fn solve_gauss_jordan_f64(
    a: &[Vec<f64>],
    b: &[f64],
    record_steps: bool,
) -> Result<GaussJordanResult, String> {
    validate_system(a, b)?;
    let n = a.len();
    let cols = 2 * n + 1;
    let mut aug = vec![vec![0.0; cols]; n];
    for (i, row) in aug.iter_mut().enumerate() {
        row[..n].copy_from_slice(&a[i]);
        row[n + i] = 1.0;
        row[2 * n] = b[i];
    }
    let mut steps = Vec::new();
    record_step(
        &mut steps,
        record_steps,
        "Matriz ampliada inicial [ A | I | b ]".into(),
        &aug,
    );
    let mut determinant = 1.0_f64;

    for col in 0..n {
        let max_row = (col..n)
            .max_by(|&left, &right| aug[left][col].abs().total_cmp(&aug[right][col].abs()))
            .expect("La columna tiene al menos una fila");

        if aug[max_row][col].abs() < EPSILON_F64 {
            return Err(format!(
                "Matriz singular o numéricamente degenerada en la columna {} (pivote < 1e-12). No se puede obtener una solución única ni la inversa.",
                col + 1
            ));
        }
        if max_row != col {
            aug.swap(col, max_row);
            determinant = -determinant;
            record_step(
                &mut steps,
                record_steps,
                format!(
                    "Intercambio de renglones: R{} <-> R{}",
                    col + 1,
                    max_row + 1
                ),
                &aug,
            );
        }

        let pivot = aug[col][col];
        determinant *= pivot;
        for value in &mut aug[col][col..] {
            *value /= pivot;
        }
        record_step(
            &mut steps,
            record_steps,
            format!("Normalizar R{}: R{} / ({pivot:.6e})", col + 1, col + 1),
            &aug,
        );

        let pivot_row = aug[col][col..].to_vec();
        for row in 0..n {
            if row == col {
                continue;
            }
            let factor = aug[row][col];
            if factor != 0.0 {
                for (value, pivot_value) in aug[row][col..].iter_mut().zip(&pivot_row) {
                    *value -= factor * pivot_value;
                }
                aug[row][col] = 0.0;
                record_step(
                    &mut steps,
                    record_steps,
                    format!(
                        "R{} <- R{} - ({factor:.6e}) * R{}",
                        row + 1,
                        row + 1,
                        col + 1
                    ),
                    &aug,
                );
            }
        }
        if aug.iter().flatten().any(|value| !value.is_finite()) {
            return Err(
                "El cálculo excedió la precisión de f64. Reescala los valores del sistema.".into(),
            );
        }
    }
    if !determinant.is_finite() {
        return Err(
            "El determinante excedió el rango de f64. Reescala los valores del sistema.".into(),
        );
    }

    let inverse = aug.iter().map(|row| row[n..2 * n].to_vec()).collect();
    let solution = aug.iter().map(|row| row[2 * n]).collect();
    Ok(GaussJordanResult {
        n,
        rref_augmented: aug,
        solution,
        inverse,
        rank: n,
        determinant,
        steps,
    })
}

/// Precisión simple para comparar el efecto del redondeo IEEE 754.
pub fn solve_gauss_jordan_f32(a: &[Vec<f64>], b: &[f64]) -> Option<Vec<f32>> {
    validate_system(a, b).ok()?;
    let n = a.len();
    let mut aug: Vec<Vec<f32>> = a
        .iter()
        .zip(b)
        .map(|(row, rhs)| {
            row.iter()
                .chain(std::iter::once(rhs))
                .map(|&value| value as f32)
                .collect()
        })
        .collect();
    if aug.iter().flatten().any(|value| !value.is_finite()) {
        return None;
    }
    for col in 0..n {
        let max_row = (col..n)
            .max_by(|&left, &right| aug[left][col].abs().total_cmp(&aug[right][col].abs()))?;
        if aug[max_row][col].abs() < 1e-6 {
            return None;
        }
        aug.swap(col, max_row);
        let pivot = aug[col][col];
        for value in &mut aug[col][col..] {
            *value /= pivot;
        }
        let pivot_row = aug[col][col..].to_vec();
        for (row_index, row) in aug.iter_mut().enumerate() {
            if row_index != col {
                let factor = row[col];
                for (value, pivot_value) in row[col..].iter_mut().zip(&pivot_row) {
                    *value -= factor * pivot_value;
                }
            }
        }
        if aug.iter().flatten().any(|value| !value.is_finite()) {
            return None;
        }
    }
    Some(aug.iter().map(|row| row[n]).collect())
}

/// Acepta punto o coma decimal, notación científica y fracciones simples.
pub fn parse_number(text: &str) -> Result<f64, String> {
    let normalized = text.trim().replace(',', ".");
    let parse = |part: &str| {
        part.trim()
            .parse::<f64>()
            .map_err(|_| "Ingresa un número, por ejemplo -2, 0.5, 1e-3 o 1/3.".to_string())
    };
    let value = if let Some((numerator, denominator)) = normalized.split_once('/') {
        let numerator = parse(numerator)?;
        let denominator = parse(denominator)?;
        if !numerator.is_finite() || !denominator.is_finite() || denominator == 0.0 {
            return Err(
                "La fracción debe tener valores finitos y denominador distinto de cero.".into(),
            );
        }
        numerator / denominator
    } else {
        parse(&normalized)?
    };
    if !value.is_finite() {
        return Err("Ingresa un número finito; NaN e infinito no son válidos.".into());
    }
    Ok(value)
}

#[derive(Clone, Debug)]
pub struct LinearSystem {
    pub a: Matrix,
    pub b: Vec<f64>,
    pub exact_expected: Option<Vec<f64>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresetCase {
    Circuit,
    Hilbert,
    RowSwap,
    Identity,
    Singular,
}

impl PresetCase {
    pub const ALL: [Self; 5] = [
        Self::Circuit,
        Self::Hilbert,
        Self::RowSwap,
        Self::Identity,
        Self::Singular,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Circuit => "Red eléctrica · 4 x 4",
            Self::Hilbert => "Hilbert · 4 x 4",
            Self::RowSwap => "Intercambio de filas · 2 x 2",
            Self::Identity => "Matriz identidad · 3 x 3",
            Self::Singular => "Matriz singular · 2 x 2",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Circuit => "Red en escalera de cuatro nodos. Solución esperada: [8, 12, 14, 15].",
            Self::Hilbert => {
                "Sistema mal condicionado para comparar f64 y f32. Solución esperada: [1, 1, 1, 1]."
            }
            Self::RowSwap => {
                "El primer pivote es cero; requiere intercambiar filas. Solución esperada: [3, 2]."
            }
            Self::Identity => {
                "Caso de comprobación: A es la identidad y la solución coincide con b."
            }
            Self::Singular => {
                "Filas dependientes: el sistema no tiene solución única y A no tiene inversa."
            }
        }
    }

    pub fn system(self) -> LinearSystem {
        let (a, b, exact_expected) = match self {
            Self::Circuit => (
                vec![
                    vec![2.0, -1.0, 0.0, 0.0],
                    vec![-1.0, 2.0, -1.0, 0.0],
                    vec![0.0, -1.0, 2.0, -1.0],
                    vec![0.0, 0.0, -1.0, 1.0],
                ],
                vec![4.0, 2.0, 1.0, 1.0],
                Some(vec![8.0, 12.0, 14.0, 15.0]),
            ),
            Self::Hilbert => {
                let a: Matrix = (0..4)
                    .map(|i| (0..4).map(|j| 1.0 / (i + j + 1) as f64).collect())
                    .collect();
                let b = a.iter().map(|row| row.iter().sum()).collect();
                (a, b, Some(vec![1.0; 4]))
            }
            Self::RowSwap => (
                vec![vec![0.0, 2.0], vec![1.0, -1.0]],
                vec![4.0, 1.0],
                Some(vec![3.0, 2.0]),
            ),
            Self::Identity => (
                vec![
                    vec![1.0, 0.0, 0.0],
                    vec![0.0, 1.0, 0.0],
                    vec![0.0, 0.0, 1.0],
                ],
                vec![1.0, 2.0, 3.0],
                Some(vec![1.0, 2.0, 3.0]),
            ),
            Self::Singular => (vec![vec![1.0, 2.0], vec![2.0, 4.0]], vec![3.0, 6.0], None),
        };
        LinearSystem {
            a,
            b,
            exact_expected,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_recover_solutions_and_inverses() {
        for preset in PresetCase::ALL {
            let system = preset.system();
            if preset == PresetCase::Singular {
                assert!(solve_gauss_jordan_f64(&system.a, &system.b, true).is_err());
                continue;
            }
            let result = solve_gauss_jordan_f64(&system.a, &system.b, true).unwrap();
            for (actual, expected) in result.solution.iter().zip(system.exact_expected.unwrap()) {
                assert!(
                    (actual - expected).abs() < 1e-9,
                    "{}: {actual} != {expected}",
                    preset.title()
                );
            }
            for (i, row) in system.a.iter().enumerate() {
                for (j, _) in result.inverse[0].iter().enumerate() {
                    let product: f64 = row
                        .iter()
                        .enumerate()
                        .map(|(k, value)| value * result.inverse[k][j])
                        .sum();
                    let expected = if i == j { 1.0 } else { 0.0 };
                    assert!((product - expected).abs() < 1e-9);
                }
            }
            assert_eq!(
                result.steps.first().unwrap().augmented[0][..result.n],
                system.a[0]
            );
            assert_eq!(
                result.steps.last().unwrap().augmented,
                result.rref_augmented
            );
        }
    }

    #[test]
    fn row_swap_changes_determinant_sign() {
        let system = PresetCase::RowSwap.system();
        let result = solve_gauss_jordan_f64(&system.a, &system.b, true).unwrap();
        assert_eq!(result.determinant, -2.0);
        assert!(
            result
                .steps
                .iter()
                .any(|step| step.description.starts_with("Intercambio"))
        );
        assert_eq!(
            solve_gauss_jordan_f32(&system.a, &system.b).unwrap(),
            vec![3.0, 2.0]
        );
    }

    #[test]
    fn validates_dimensions_nonfinite_values_and_overflow() {
        for (a, b) in [
            (vec![], vec![]),
            (vec![vec![1.0, 2.0]], vec![1.0]),
            (vec![vec![1.0]], vec![]),
            (vec![vec![f64::NAN]], vec![1.0]),
            (vec![vec![1.0]], vec![f64::INFINITY]),
            (vec![vec![1e-10]], vec![1e308]),
        ] {
            assert!(solve_gauss_jordan_f64(&a, &b, false).is_err());
            assert!(solve_gauss_jordan_f32(&a, &b).is_none());
        }
    }

    #[test]
    fn accepts_decimal_fraction_and_scientific_input() {
        for (text, expected) in [
            (" -2 ", -2.0),
            ("0,5", 0.5),
            ("1 / 4", 0.25),
            ("1e-3", 0.001),
        ] {
            assert_eq!(parse_number(text).unwrap(), expected);
        }
        for text in ["", "abc", "1/0", "NaN", "inf", "1e999", "1/2/3", "1/inf"] {
            assert!(parse_number(text).is_err(), "{text}");
        }
    }

    #[test]
    fn handles_one_variable_without_collecting_steps() {
        let result = solve_gauss_jordan_f64(&[vec![4.0]], &[10.0], false).unwrap();
        assert_eq!(result.solution, vec![2.5]);
        assert_eq!(result.inverse, vec![vec![0.25]]);
        assert_eq!(result.determinant, 4.0);
        assert!(result.steps.is_empty());
    }
}
