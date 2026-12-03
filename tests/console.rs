use std::io::Write;
use std::process::{Command, Stdio};
use std::{fs, path::Path};

fn calculator(input: &str) -> String {
    // Hasta los casos válidos se ejecutan en copias; nunca en el artefacto original.
    let directory = tempfile::tempdir().unwrap();
    let original = Path::new(env!("CARGO_BIN_EXE_g-j_lab"));
    let root = original.parent().unwrap();
    let binary = directory.path().join(original.file_name().unwrap());
    fs::copy(original, &binary).unwrap();
    fs::copy(
        root.join(g_j_lab::checksum::NOTICE_FILE),
        directory.path().join(g_j_lab::checksum::NOTICE_FILE),
    )
    .unwrap();
    for relative in g_j_lab::checksum::PROTECTED_FILES
        .iter()
        .copied()
        .chain([g_j_lab::checksum::MANIFEST_FILE])
    {
        let relative = Path::new(g_j_lab::checksum::SOURCE_DIRECTORY).join(relative);
        let destination = directory.path().join(&relative);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(root.join(relative), destination).unwrap();
    }
    let mut process = Command::new(binary)
        .arg("--calculadora")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    process
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = process.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn calculates_matrix_products_with_the_interactive_menu() {
    let output = calculator("3\n2\n2\n2 1\n1 3\n2\n2\n1 2\n3 4\n0\n");
    assert!(output.contains("Resultado:\n[ 5  8 ]\n[ 10  14 ]"));
    assert!(output.contains("Paso 4"));
}

#[test]
fn explains_parametric_solutions_in_the_console() {
    let output = calculator("14\n2\n2\n1 2\n2 4\n2\n1\n3\n6\n0\n");
    assert!(output.contains("Infinitas soluciones"));
    assert!(output.contains("Solución general"));
    assert!(output.contains("v1 = [-2.0, 1.0]"));
}

#[test]
fn invalid_dimensions_and_eof_do_not_panic() {
    assert!(calculator("3\n0\n0\n").contains("La dimensión debe estar entre 1 y 12."));
    assert!(calculator("").contains("Entrada finalizada."));
    assert!(calculator("3\n2\n2\n1 2\n").contains("Entrada finalizada."));
}
