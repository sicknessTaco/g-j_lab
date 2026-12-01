use g_j_lab::{
    Matrix,
    matrix::{self, MatrixKind, Operation, SolutionKind},
};

fn assert_matrix(actual: &[Vec<f64>], expected: &[Vec<f64>]) {
    assert_eq!(actual.len(), expected.len());
    for (a, b) in actual.iter().zip(expected) {
        assert_eq!(a.len(), b.len());
        for (&left, &right) in a.iter().zip(b) {
            assert!(
                (left - right).abs() <= 1e-9 * right.abs().max(1.0),
                "{left} != {right}"
            );
        }
    }
}

fn output(op: Operation, a: &Matrix, b: &Matrix) -> Matrix {
    matrix::calculate(op, a, b, 2.0, 2).unwrap().matrix.unwrap()
}

#[test]
fn rectangular_arithmetic_and_transpose() {
    let a = vec![vec![1., -2., 3.], vec![4., 5., 6.]];
    let b = vec![vec![2., 3., 4.], vec![-1., 0., 2.]];
    assert_matrix(
        &output(Operation::Add, &a, &b),
        &[vec![3., 1., 7.], vec![3., 5., 8.]],
    );
    assert_matrix(
        &output(Operation::Subtract, &a, &b),
        &[vec![-1., -5., -1.], vec![5., 5., 4.]],
    );
    assert_matrix(
        &output(Operation::Scale, &a, &b),
        &[vec![2., -4., 6.], vec![8., 10., 12.]],
    );
    assert_matrix(
        &matrix::transpose(&matrix::transpose(&a).unwrap()).unwrap(),
        &a,
    );
    assert_matrix(
        &matrix::multiply(&a, &[vec![1., 2.], vec![3., 4.], vec![5., 6.]]).unwrap(),
        &[vec![10., 12.], vec![49., 64.]],
    );
}

#[test]
fn matrix_multiplication_is_not_commutative() {
    let a = vec![vec![1., 2.], vec![0., 1.]];
    let b = vec![vec![2., 0.], vec![1., 3.]];
    assert_ne!(
        matrix::multiply(&a, &b).unwrap(),
        matrix::multiply(&b, &a).unwrap()
    );
    assert_matrix(&matrix::multiply(&a, &matrix::identity(2)).unwrap(), &a);
}

#[test]
fn determinant_handles_swaps_singular_and_scaled_inputs() {
    assert_eq!(
        matrix::determinant(&[vec![0., 2.], vec![1., -1.]]).unwrap(),
        -2.0
    );
    assert_eq!(
        matrix::determinant(&[vec![1., 2.], vec![2., 4.]]).unwrap(),
        0.0
    );
    assert!(
        (matrix::determinant(&[vec![1e-20, 0.], vec![0., 2e-20]]).unwrap() / 2e-40 - 1.0).abs()
            < 1e-10
    );
    let balanced = vec![
        vec![1e200, 0., 0., 0.],
        vec![0., 1e200, 0., 0.],
        vec![0., 0., 1e-200, 0.],
        vec![0., 0., 0., 1e-200],
    ];
    assert!((matrix::determinant(&balanced).unwrap() - 1.0).abs() < 1e-10);
}

#[test]
fn inverses_and_adjugates_satisfy_their_defining_identities() {
    for a in [
        vec![vec![4.]],
        vec![vec![2., 1.], vec![1., 3.]],
        vec![vec![0., 1., 2.], vec![1., 0., 1.], vec![3., 1., 0.]],
    ] {
        let inverse = matrix::inverse(&a).unwrap();
        assert_matrix(
            &matrix::multiply(&a, &inverse).unwrap(),
            &matrix::identity(a.len()),
        );
        let adj = output(Operation::Adjugate, &a, &vec![]);
        let det = matrix::determinant(&a).unwrap();
        let det_identity: Matrix = matrix::identity(a.len())
            .iter()
            .map(|r| r.iter().map(|v| v * det).collect())
            .collect();
        assert_matrix(&matrix::multiply(&a, &adj).unwrap(), &det_identity);
    }
    assert_matrix(
        &output(Operation::Cofactors, &vec![vec![5.]], &vec![]),
        &[vec![1.]],
    );
    assert!(matrix::inverse(&MatrixKind::Singular.example()).is_err());
}

#[test]
fn zero_and_negative_powers_follow_matrix_rules() {
    let a = vec![vec![2., 1.], vec![1., 3.]];
    let calculate = |exponent| {
        matrix::calculate(Operation::Power, &a, &[], 1.0, exponent)
            .unwrap()
            .matrix
            .unwrap()
    };
    assert_matrix(&calculate(0), &matrix::identity(2));
    assert_matrix(&calculate(2), &matrix::multiply(&a, &a).unwrap());
    assert_matrix(
        &matrix::multiply(&calculate(-2), &calculate(2)).unwrap(),
        &matrix::identity(2),
    );
    assert!(matrix::calculate(Operation::Power, &a, &[], 1.0, 13).is_err());
}

#[test]
fn rref_skips_empty_columns_and_counts_rectangular_rank() {
    let a = vec![
        vec![0., 1., 2., 3.],
        vec![0., 2., 4., 6.],
        vec![0., 0., 1., 2.],
    ];
    let reduced = matrix::rref(&a).unwrap();
    assert_eq!(reduced.pivot_columns, vec![1, 2]);
    assert_matrix(
        &reduced.matrix,
        &[
            vec![0., 1., 0., -1.],
            vec![0., 0., 1., 2.],
            vec![0., 0., 0., 0.],
        ],
    );
    assert_matrix(
        &matrix::rref(&reduced.matrix).unwrap().matrix,
        &reduced.matrix,
    );
    assert_eq!(
        matrix::rref(&vec![vec![0.; 4]; 3])
            .unwrap()
            .pivot_columns
            .len(),
        0
    );
    assert_eq!(reduced.steps.last().unwrap().matrix, reduced.matrix);
}

#[test]
fn linear_systems_distinguish_all_three_cases() {
    let a = vec![vec![1., 2.], vec![2., 4.]];
    let dependent = matrix::solve_system(&a, &[3., 6.]).unwrap();
    assert_eq!(dependent.kind, SolutionKind::Infinite);
    assert_eq!((dependent.rank_a, dependent.rank_augmented), (1, 1));
    let inconsistent = matrix::solve_system(&a, &[3., 7.]).unwrap();
    assert_eq!(inconsistent.kind, SolutionKind::Inconsistent);
    assert_eq!((inconsistent.rank_a, inconsistent.rank_augmented), (1, 2));
    assert!(inconsistent.particular.is_none());
    assert!(inconsistent.null_basis.is_empty());
    let overdetermined =
        matrix::solve_system(&[vec![1., 0.], vec![0., 1.], vec![1., 1.]], &[2., 3., 5.]).unwrap();
    assert_eq!(overdetermined.kind, SolutionKind::Unique);
    assert_eq!(overdetermined.particular.unwrap(), vec![2., 3.]);
}

#[test]
fn parametric_solutions_satisfy_the_original_rectangular_system() {
    let a = vec![vec![0., 1., 2., 3.], vec![0., 2., 4., 6.]];
    let b = vec![5., 10.];
    let solution = matrix::solve_system(&a, &b).unwrap();
    assert_eq!(solution.kind, SolutionKind::Infinite);
    assert_eq!(solution.free_columns, vec![0, 2, 3]);
    for parameters in [[0., 0., 0.], [2., -3., 4.], [-1.25, 0.5, 7.]] {
        let mut x = solution.particular.clone().unwrap();
        for (direction, parameter) in solution.null_basis.iter().zip(parameters) {
            for (value, &delta) in x.iter_mut().zip(direction) {
                *value += parameter * delta;
            }
        }
        let column: Matrix = x.into_iter().map(|v| vec![v]).collect();
        assert_matrix(
            &matrix::multiply(&a, &column).unwrap(),
            &b.iter().map(|&v| vec![v]).collect::<Matrix>(),
        );
    }
}

#[test]
fn row_scaling_preserves_rank_and_solution_even_with_tiny_coefficients() {
    let a = vec![vec![1e-25, 0.], vec![0., 2e25]];
    assert_eq!(matrix::rref(&a).unwrap().pivot_columns.len(), 2);
    assert_matrix(
        &matrix::multiply(&a, &matrix::inverse(&a).unwrap()).unwrap(),
        &matrix::identity(2),
    );
    let solution = matrix::solve_system(&a, &[3e-25, 8e25]).unwrap();
    assert_eq!(solution.kind, SolutionKind::Unique);
    assert_matrix(&[solution.particular.unwrap()], &[vec![3., 4.]]);
    assert_eq!(
        matrix::solve_system(&[vec![0.]], &[1e-25]).unwrap().kind,
        SolutionKind::Inconsistent
    );
}

#[test]
fn validates_shapes_nonfinite_values_and_arithmetic_overflow() {
    for bad in [
        vec![],
        vec![vec![]],
        vec![vec![1.], vec![1., 2.]],
        vec![vec![f64::NAN]],
        vec![vec![f64::INFINITY]],
    ] {
        assert!(matrix::rref(&bad).is_err());
        assert!(matrix::transpose(&bad).is_err());
    }
    assert!(matrix::multiply(&[vec![1., 2.]], &[vec![1., 2.]]).is_err());
    assert!(matrix::calculate(Operation::Add, &[vec![1., 2.]], &[vec![1.]], 1., 1).is_err());
    assert!(matrix::inverse(&[vec![1., 2.]]).is_err());
    assert!(matrix::determinant(&[vec![1., 2.]]).is_err());
    assert!(matrix::multiply(&[vec![1e308]], &[vec![1e308]]).is_err());
    assert!(matrix::calculate(Operation::Add, &[vec![1e308]], &[vec![1e308]], 1., 1).is_err());
    assert!(matrix::calculate(Operation::Scale, &[vec![1.]], &[], f64::NAN, 1).is_err());
    assert!(matrix::solve_system(&[vec![1.]], &[]).is_err());
}

#[test]
fn table_import_round_trips_and_preserves_decimal_commas() {
    let a = matrix::parse_matrix("1/2\t-2\n0,5;1e-3").unwrap();
    assert_eq!(a, vec![vec![0.5, -2.], vec![0.5, 0.001]]);
    assert_eq!(matrix::parse_matrix(&matrix::matrix_text(&a)).unwrap(), a);
    for text in ["", "1 2\n3", "1 NaN", "1/0"] {
        assert!(matrix::parse_matrix(text).is_err());
    }
}

#[test]
fn recognizes_matrix_types_and_all_examples_are_valid() {
    for kind in MatrixKind::ALL {
        assert!(!matrix::classify(&kind.example()).unwrap().is_empty());
    }
    let identity = matrix::classify(&matrix::identity(3)).unwrap();
    for kind in [
        "Identidad",
        "Diagonal",
        "Escalar",
        "Simétrica",
        "Ortogonal",
        "Invertible",
    ] {
        assert!(identity.contains(&kind));
    }
    assert!(
        matrix::classify(&MatrixKind::Skew.example())
            .unwrap()
            .contains(&"Antisimétrica")
    );
    assert!(
        matrix::classify(&MatrixKind::Singular.example())
            .unwrap()
            .contains(&"Singular")
    );
    assert!(
        matrix::classify(&[vec![1e-20]])
            .unwrap()
            .contains(&"Invertible")
    );
    assert!(!matrix::classify(&[vec![1e-20]]).unwrap().contains(&"Nula"));
}
