//! Autoría, verificación MD5, excepción de mantenimiento y retirada de esta distribución.
//! No busca archivos fuera de la carpeta del ejecutable ni borra directorios.
use std::{
    fmt, fs,
    path::{Component, Path, PathBuf},
};

pub const AUTHOR: &str = "David Lopez (sicknessTaco)";
pub const REPOSITORY: &str = "https://github.com/sicknessTaco/g-j_lab";
pub const ALTERED_MESSAGE: &str =
    "Este código ha sido alterado, por favor de descargarlo nuevamente de la página de GitHub";
pub const NOTICE_FILE: &str = "CREDITS.md";
pub const SOURCE_DIRECTORY: &str = ".matrix-lab-source";
pub const MANIFEST_FILE: &str = "installation.md5";
pub const CREDITS_MARKDOWN: &str = include_str!("../CREDITS.md");
const TRUSTED_CREDITS_MD5: &str = "23be826f6d5058df014b36fc5205aeaf";
const TRUSTED_SOURCE_MD5: &str = "3fb5d9f0aeda5e914dc17daf0d1667c9";

/// Lista cerrada; nunca se obtiene de argumentos, del CWD ni de un manifiesto externo.
pub const PROTECTED_FILES: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "README.md",
    "CREDITS.md",
    "build.rs",
    "src/Checksum.rs",
    "src/lib.rs",
    "src/main.rs",
    "src/console.rs",
    "src/gui.rs",
    "src/matrix.rs",
    "src/matrix_gui.rs",
    "src/bin/grafico.rs",
    "tests/console.rs",
    "tests/matrix_operations.rs",
    "tests/integrity.rs",
];

#[derive(Clone, Debug)]
pub struct VerifiedCredits {
    _verified: (),
}

impl VerifiedCredits {
    pub fn author(&self) -> &'static str {
        AUTHOR
    }
    pub fn markdown(&self) -> &'static str {
        CREDITS_MARKDOWN
    }
}

/// Windows: cuenta obtenida del sistema operativo. No se consulta USERNAME ni USER.
pub fn owner_mode() -> bool {
    #[cfg(windows)]
    {
        whoami::fallible::username().is_ok_and(|name| owner_account_matches(&name))
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(any(windows, test))]
fn owner_account_matches(name: &str) -> bool {
    name.eq_ignore_ascii_case("darkd")
}

fn normalized_text(bytes: &[u8]) -> Result<String, String> {
    String::from_utf8(bytes.to_vec())
        .map(|text| text.replace("\r\n", "\n"))
        .map_err(|_| "Un archivo protegido no contiene texto UTF-8 válido.".into())
}

fn text_md5(bytes: &[u8]) -> Result<String, String> {
    Ok(format!(
        "{:x}",
        md5::compute(normalized_text(bytes)?.as_bytes())
    ))
}

fn contains_notice(readme: &[u8], notice: &[u8]) -> Result<bool, String> {
    Ok(normalized_text(readme)?.contains(normalized_text(notice)?.trim()))
}

/// Solo la huella del propio manifiesto se excluye de su autorreferencia.
/// El manifiesto de distribución sí registra todos los bytes de Checksum.rs.
fn source_md5(relative: &str, bytes: &[u8]) -> Result<String, String> {
    let text = normalized_text(bytes)?;
    let normalized = if relative == "src/Checksum.rs" {
        text.split_inclusive('\n')
            .map(|line| {
                if line.starts_with("const TRUSTED_SOURCE_MD5:") {
                    "const TRUSTED_SOURCE_MD5: &str = \"<managed>\";\n"
                } else {
                    line
                }
            })
            .collect::<String>()
    } else {
        text
    };
    Ok(format!("{:x}", md5::compute(normalized.as_bytes())))
}

pub fn embedded_credits() -> Result<VerifiedCredits, String> {
    if !owner_mode() && text_md5(CREDITS_MARKDOWN.as_bytes())? != TRUSTED_CREDITS_MD5 {
        return Err(ALTERED_MESSAGE.into());
    }
    Ok(VerifiedCredits { _verified: () })
}

/// Rechaza rutas absolutas, enlaces simbólicos y puntos de reanálisis de Windows.
fn regular_file_under(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    let mut path = root.to_path_buf();
    for component in relative.components() {
        let Component::Normal(part) = component else {
            return Err("Ruta fuera de la distribución.".into());
        };
        path.push(part);
        let metadata =
            fs::symlink_metadata(&path).map_err(|e| format!("{}: {e}", relative.display()))?;
        if metadata.file_type().is_symlink() {
            return Err("No se permiten enlaces en los archivos protegidos.".into());
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                return Err("No se permiten puntos de reanálisis.".into());
            }
        }
    }
    if !path.is_file() {
        return Err(format!(
            "Falta el archivo protegido {}.",
            relative.display()
        ));
    }
    Ok(path)
}

fn verify_files(root: &Path, manifest: &str, baseline: bool) -> Result<(), String> {
    let lines: Vec<_> = manifest.lines().collect();
    if lines.len() != PROTECTED_FILES.len() {
        return Err("El manifiesto está incompleto.".into());
    }
    for (line, &relative) in lines.iter().zip(PROTECTED_FILES) {
        let (expected, recorded_path) = line.split_once("  ").ok_or("Manifiesto no válido.")?;
        if recorded_path != relative {
            return Err("La lista de archivos protegidos fue alterada.".into());
        }
        let path = regular_file_under(root, Path::new(relative))?;
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        let actual = if baseline {
            source_md5(relative, &bytes)?
        } else {
            text_md5(&bytes)?
        };
        if expected != actual {
            return Err(format!("El archivo {relative} fue alterado."));
        }
    }
    Ok(())
}

fn verify_installation(root: &Path) -> Result<VerifiedCredits, String> {
    if owner_mode() {
        return embedded_credits();
    }
    let credits = embedded_credits()?;
    let notice = regular_file_under(root, Path::new(NOTICE_FILE))?;
    if text_md5(&fs::read(notice).map_err(|e| e.to_string())?)? != TRUSTED_CREDITS_MD5 {
        return Err("Los créditos de la distribución faltan o fueron alterados.".into());
    }
    let bundle = root.join(SOURCE_DIRECTORY);
    let manifest_path = regular_file_under(root, &Path::new(SOURCE_DIRECTORY).join(MANIFEST_FILE))?;
    let actual = normalized_text(&fs::read(manifest_path).map_err(|e| e.to_string())?)?;
    if actual != crate::INSTALLATION_MANIFEST {
        return Err("El manifiesto de la distribución fue alterado.".into());
    }
    verify_files(&bundle, crate::INSTALLATION_MANIFEST, false)?;
    Ok(credits)
}

#[derive(Debug)]
pub struct RejectedInstallation {
    executable: Option<PathBuf>,
    detail: String,
}

impl fmt::Display for RejectedInstallation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{ALTERED_MESSAGE}\n{REPOSITORY}\n{}",
            self.detail
        )
    }
}

pub fn check_startup() -> Result<VerifiedCredits, RejectedInstallation> {
    let executable = std::env::current_exe().map_err(|error| RejectedInstallation {
        executable: None,
        detail: error.to_string(),
    })?;
    let check = executable
        .parent()
        .ok_or_else(|| "No se pudo determinar la carpeta de la aplicación.".to_string())
        .and_then(verify_installation);
    check.map_err(|detail| RejectedInstallation {
        executable: Some(executable),
        detail,
    })
}

#[derive(Default, Debug)]
pub struct CleanupReport {
    pub removed_sources: usize,
    pub executable_scheduled: bool,
    pub errors: Vec<String>,
}

fn remove_bundled_sources(root: &Path) -> CleanupReport {
    let mut report = CleanupReport::default();
    for relative in PROTECTED_FILES.iter().filter(|name| name.ends_with(".rs")) {
        let relative = Path::new(SOURCE_DIRECTORY).join(relative);
        // No se borra un enlace ni se sigue un padre que sea enlace.
        match regular_file_under(root, &relative) {
            Ok(path) => match fs::remove_file(path) {
                Ok(()) => report.removed_sources += 1,
                Err(error) => report
                    .errors
                    .push(format!("{}: {error}", relative.display())),
            },
            Err(_) if !root.join(&relative).exists() => {}
            Err(error) => report.errors.push(error),
        }
    }
    report
}

impl RejectedInstallation {
    /// Llamar al cerrar la alerta. No borra carpetas, documentos ni otras aplicaciones.
    pub fn finish(self) -> CleanupReport {
        if owner_mode() {
            return CleanupReport::default();
        }
        let Some(executable) = self.executable else {
            return CleanupReport::default();
        };
        let Some(root) = executable.parent() else {
            return CleanupReport::default();
        };
        let mut report = remove_bundled_sources(root);
        // La biblioteca se encarga del bloqueo del ejecutable en Windows.
        match self_replace::self_delete_at(&executable) {
            Ok(()) => report.executable_scheduled = true,
            Err(error) => report
                .errors
                .push(format!("No se pudo eliminar el ejecutable: {error}")),
        }
        report
    }
}

fn write_if_changed(path: &Path, bytes: &[u8]) -> Result<(), String> {
    // Tampoco el preparador de distribuciones puede escribir a través de enlaces.
    for ancestor in path.ancestors() {
        if let Ok(metadata) = fs::symlink_metadata(ancestor) {
            if metadata.file_type().is_symlink() {
                return Err("No se puede preparar una distribución sobre enlaces.".into());
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if metadata.file_attributes() & 0x400 != 0 {
                    return Err(
                        "No se puede preparar una distribución sobre puntos de reanálisis.".into(),
                    );
                }
            }
        }
        if ancestor
            .file_name()
            .is_some_and(|name| name == SOURCE_DIRECTORY)
        {
            break;
        }
        if ancestor == path && !path.components().any(|c| c.as_os_str() == SOURCE_DIRECTORY) {
            break;
        }
    }
    if fs::read(path).is_ok_and(|previous| previous == bytes) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(path, bytes).map_err(|e| e.to_string())
}

/// La compilación usa este mismo módulo; eliminarlo impide construir ambos modos.
pub fn prepare_build() -> Result<(), String> {
    let root =
        PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").ok_or("Falta CARGO_MANIFEST_DIR.")?);
    let output = PathBuf::from(std::env::var_os("OUT_DIR").ok_or("Falta OUT_DIR.")?);
    let profile = output
        .ancestors()
        .find(|path| path.file_name().is_some_and(|name| name == "build"))
        .and_then(Path::parent)
        .ok_or("No se encontró el directorio del perfil de Cargo.")?;
    println!("cargo:rerun-if-changed=integrity/source.md5");
    for relative in PROTECTED_FILES {
        println!("cargo:rerun-if-changed={relative}");
    }
    if !owner_mode() {
        let baseline = normalized_text(
            &fs::read(root.join("integrity/source.md5")).map_err(|e| e.to_string())?,
        )?;
        if text_md5(baseline.as_bytes())? != TRUSTED_SOURCE_MD5 {
            return Err("La referencia MD5 fue alterada.".into());
        }
        embedded_credits()?;
        let readme = fs::read(root.join("README.md")).map_err(|e| e.to_string())?;
        if !contains_notice(&readme, CREDITS_MARKDOWN.as_bytes())? {
            return Err("Faltan los créditos completos en README.md.".into());
        }
        verify_files(&root, &baseline, true)?;
    }
    let mut installation = String::new();
    for relative in PROTECTED_FILES {
        let bytes = fs::read(root.join(relative)).map_err(|e| e.to_string())?;
        installation.push_str(&format!("{}  {relative}\n", text_md5(&bytes)?));
        let staged = profile.join(SOURCE_DIRECTORY).join(relative);
        write_if_changed(&staged, &bytes)?;
        println!("cargo:rerun-if-changed={}", staged.display());
    }
    for path in [
        output.join(MANIFEST_FILE),
        profile.join(SOURCE_DIRECTORY).join(MANIFEST_FILE),
    ] {
        write_if_changed(&path, installation.as_bytes())?;
    }
    write_if_changed(&profile.join(NOTICE_FILE), CREDITS_MARKDOWN.as_bytes())?;
    println!(
        "cargo:rerun-if-changed={}",
        profile.join(NOTICE_FILE).display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        profile.join(SOURCE_DIRECTORY).join(MANIFEST_FILE).display()
    );
    Ok(())
}

/// Empaqueta una sola aplicación en una carpeta nueva; no sobrescribe nada.
pub fn package(binary: &str, destination: &Path) -> Result<(), String> {
    if !matches!(binary, "grafico" | "g-j_lab") {
        return Err("Elige grafico o g-j_lab.".into());
    }
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = executable
        .parent()
        .ok_or("No se encontró la carpeta del ejecutable.")?;
    verify_installation(root)?;
    let name = format!("{binary}{}", std::env::consts::EXE_SUFFIX);
    let binary_path = regular_file_under(root, Path::new(&name))?;
    if destination.exists() {
        return Err("La carpeta de destino ya existe. Usa una carpeta nueva.".into());
    }
    if let Some(parent) = destination.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::create_dir(destination).map_err(|e| e.to_string())?;
    fs::copy(binary_path, destination.join(name)).map_err(|e| e.to_string())?;
    fs::copy(root.join(NOTICE_FILE), destination.join(NOTICE_FILE)).map_err(|e| e.to_string())?;
    for relative in PROTECTED_FILES {
        let source = Path::new(SOURCE_DIRECTORY).join(relative);
        let path = regular_file_under(root, &source)?;
        write_if_changed(
            &destination.join(source),
            &fs::read(path).map_err(|e| e.to_string())?,
        )?;
    }
    fs::copy(
        root.join(SOURCE_DIRECTORY).join(MANIFEST_FILE),
        destination.join(SOURCE_DIRECTORY).join(MANIFEST_FILE),
    )
    .map_err(|e| e.to_string())?;
    fs::copy(
        root.join(SOURCE_DIRECTORY).join("README.md"),
        destination.join("README.md"),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn report_cleanup(report: &CleanupReport) {
    for error in &report.errors {
        eprintln!("{error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_exception_is_not_enabled_on_other_platforms() {
        #[cfg(not(windows))]
        assert!(!owner_mode());
        assert_eq!(AUTHOR, "David Lopez (sicknessTaco)");
        assert!(owner_account_matches("darkd"));
        assert!(owner_account_matches("DARKD"));
        assert!(!owner_account_matches("darkd2"));
        assert!(!owner_account_matches("domain\\darkd"));
    }

    #[test]
    fn text_hash_accepts_windows_line_endings() {
        assert_eq!(
            text_md5(b"a\r\nb\r\n").unwrap(),
            text_md5(b"a\nb\n").unwrap()
        );
        assert!(
            contains_notice(
                b"# README\nAutor: darkd\nProyecto\n",
                b"Autor: darkd\r\nProyecto\r\n"
            )
            .unwrap()
        );
        assert!(!contains_notice(b"Sin autor\r\n", b"Autor: darkd\n").unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn staging_does_not_overwrite_through_a_source_directory_symlink() {
        let output = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let source = output.path().join(SOURCE_DIRECTORY);
        fs::create_dir(&source).unwrap();
        fs::write(outside.path().join("lib.rs"), "original").unwrap();
        std::os::unix::fs::symlink(outside.path(), source.join("src")).unwrap();
        assert!(write_if_changed(&source.join("src/lib.rs"), b"reemplazo").is_err());
        assert_eq!(
            fs::read_to_string(outside.path().join("lib.rs")).unwrap(),
            "original"
        );
    }
}
