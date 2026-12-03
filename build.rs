// Checksum.rs es una dependencia obligatoria de la compilación y de la aplicación.
const INSTALLATION_MANIFEST: &str = "";

#[allow(dead_code)]
#[path = "src/Checksum.rs"]
mod checksum;

fn main() {
    checksum::prepare_build()
        .unwrap_or_else(|error| panic!("{}\n{error}", checksum::ALTERED_MESSAGE));
}
