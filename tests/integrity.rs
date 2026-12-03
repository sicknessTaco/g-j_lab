//! Todas las pruebas de retirada usan copias físicas en directorios temporales.
use g_j_lab::checksum::{self, MANIFEST_FILE, NOTICE_FILE, PROTECTED_FILES, SOURCE_DIRECTORY};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

struct Distribution {
    directory: tempfile::TempDir,
    executable: PathBuf,
}

impl Distribution {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let original = PathBuf::from(env!("CARGO_BIN_EXE_g-j_lab"));
        let root = original.parent().unwrap();
        let executable = directory
            .path()
            .join(format!("matrix-test{}", std::env::consts::EXE_SUFFIX));
        fs::copy(&original, &executable).unwrap();
        fs::copy(root.join(NOTICE_FILE), directory.path().join(NOTICE_FILE)).unwrap();
        for relative in PROTECTED_FILES.iter().copied().chain([MANIFEST_FILE]) {
            let source_relative = Path::new(SOURCE_DIRECTORY).join(relative);
            let destination = directory.path().join(&source_relative);
            fs::create_dir_all(destination.parent().unwrap()).unwrap();
            fs::copy(root.join(source_relative), destination).unwrap();
        }
        Self {
            directory,
            executable,
        }
    }

    fn root(&self) -> &Path {
        self.directory.path()
    }
    fn bundled(&self, path: &str) -> PathBuf {
        self.root().join(SOURCE_DIRECTORY).join(path)
    }
    fn launch(&self) -> Output {
        Command::new(&self.executable)
            .arg("--help")
            .current_dir(self.root())
            .output()
            .unwrap()
    }

    fn assert_retired(&self, output: &Output) {
        assert_eq!(
            output.status.code(),
            Some(78),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stderr).contains(checksum::ALTERED_MESSAGE));
        // Windows elimina el ejecutable después de terminar el proceso principal.
        for _ in 0..200 {
            if !self.executable.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(!self.executable.exists());
        for source in PROTECTED_FILES.iter().filter(|path| path.ends_with(".rs")) {
            assert!(!self.bundled(source).is_file(), "No se retiró {source}");
        }
        assert!(
            Path::new(env!("CARGO_BIN_EXE_g-j_lab")).is_file(),
            "La prueba no debe retirar el ejecutable original"
        );
    }
}

#[test]
fn valid_distribution_starts_and_displays_credits() {
    let copy = Distribution::new();
    let output = copy.launch();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains(checksum::AUTHOR));
    assert!(copy.executable.is_file());
    assert!(copy.bundled("src/Checksum.rs").is_file());
}

#[test]
fn missing_credits_blocks_startup_and_removes_only_owned_code() {
    if checksum::owner_mode() {
        return;
    }
    let copy = Distribution::new();
    fs::remove_file(copy.root().join(NOTICE_FILE)).unwrap();
    fs::write(copy.root().join("notas.md"), "documento del usuario").unwrap();
    fs::write(copy.root().join("personal.rs"), "fuente ajena").unwrap();
    let output = copy.launch();
    copy.assert_retired(&output);
    assert_eq!(
        fs::read_to_string(copy.root().join("notas.md")).unwrap(),
        "documento del usuario"
    );
    assert_eq!(
        fs::read_to_string(copy.root().join("personal.rs")).unwrap(),
        "fuente ajena"
    );
    assert!(copy.bundled("README.md").is_file());
    assert!(copy.bundled("Cargo.toml").is_file());
}

#[test]
fn modified_credits_and_missing_checksum_source_are_rejected() {
    if checksum::owner_mode() {
        return;
    }
    for missing_source in [false, true] {
        let copy = Distribution::new();
        if missing_source {
            fs::remove_file(copy.bundled("src/Checksum.rs")).unwrap();
        } else {
            fs::write(copy.root().join(NOTICE_FILE), "sin autoría").unwrap();
        }
        copy.assert_retired(&copy.launch());
    }
}

#[test]
fn source_changes_and_manifest_path_injection_are_rejected() {
    if checksum::owner_mode() {
        return;
    }
    for changed_manifest in [false, true] {
        let copy = Distribution::new();
        if changed_manifest {
            fs::write(copy.bundled(MANIFEST_FILE), "0000  ../../personal.rs\n").unwrap();
        } else {
            fs::write(copy.bundled("src/main.rs"), "fn main() {}\n").unwrap();
        }
        fs::write(copy.root().join("personal.rs"), "conservar").unwrap();
        copy.assert_retired(&copy.launch());
        assert_eq!(
            fs::read_to_string(copy.root().join("personal.rs")).unwrap(),
            "conservar"
        );
    }
}

#[cfg(not(windows))]
#[test]
fn username_environment_variables_cannot_enable_windows_owner_mode() {
    let copy = Distribution::new();
    fs::remove_file(copy.root().join(NOTICE_FILE)).unwrap();
    let output = Command::new(&copy.executable)
        .arg("--help")
        .env("USERNAME", "darkd")
        .env("USER", "darkd")
        .output()
        .unwrap();
    copy.assert_retired(&output);
}

#[cfg(unix)]
#[test]
fn source_directory_symlink_does_not_delete_external_files() {
    let copy = Distribution::new();
    let external = tempfile::tempdir().unwrap();
    for file in [
        "lib.rs",
        "main.rs",
        "Checksum.rs",
        "console.rs",
        "gui.rs",
        "matrix.rs",
        "matrix_gui.rs",
    ] {
        fs::write(external.path().join(file), "archivo externo").unwrap();
    }
    // Solo se retiran archivos de prueba de este TempDir para colocar el enlace.
    fs::remove_dir_all(copy.bundled("src")).unwrap();
    std::os::unix::fs::symlink(external.path(), copy.bundled("src")).unwrap();
    let output = copy.launch();
    assert_eq!(output.status.code(), Some(78));
    assert!(!copy.executable.exists());
    for file in [
        "lib.rs",
        "main.rs",
        "Checksum.rs",
        "console.rs",
        "gui.rs",
        "matrix.rs",
        "matrix_gui.rs",
    ] {
        assert_eq!(
            fs::read_to_string(external.path().join(file)).unwrap(),
            "archivo externo"
        );
    }
}
