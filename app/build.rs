//! Pone el icono y la versión en el ejecutable de Windows.
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=recursos/marca/sobremesa.ico");
    println!("cargo:rerun-if-env-changed=RC");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let version = env!("CARGO_PKG_VERSION");
    let icono = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos/marca/sobremesa.ico");
    let texto = format!(
        r#"1 ICON "{}"
1 VERSIONINFO
FILEVERSION {numeros},0
PRODUCTVERSION {numeros},0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "0C0A04B0"
    BEGIN
      VALUE "FileDescription", "Sobremesa"
      VALUE "ProductName", "Sobremesa"
      VALUE "CompanyName", "SifG22"
      VALUE "FileVersion", "{version}"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0C0A, 1200
  END
END
"#,
        icono.display().to_string().replace('\\', "/"),
        numeros = version.replace('.', ","),
    );
    let archivo = PathBuf::from(env::var_os("OUT_DIR").expect("la pone cargo")).join("sobremesa.rc");
    fs::write(&archivo, texto).expect("se puede escribir donde dice cargo");
    if env::var_os("RC").is_none() {
        if let Some(rc) = compilador() {
            env::set_var("RC", rc);
        }
    }
    let puesto = embed_resource::compile_for(archivo, ["sobremesa"], embed_resource::NONE);
    // Sin el compilador de recursos de Windows funciona igual, solo que sin icono en el archivo.
    if let Err(error) = puesto.manifest_optional() {
        println!("cargo:warning=sobremesa.exe se queda sin icono: {error}");
    }
}

/// El `rc.exe` más nuevo de los que trae el SDK de Windows. En los ordenadores ARM no siempre aparece solo.
fn compilador() -> Option<PathBuf> {
    let propio = if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" };
    let sdk = PathBuf::from(env::var_os("ProgramFiles(x86)")?).join(r"Windows Kits\10\bin");
    let versiones = fs::read_dir(sdk).ok()?.flatten().map(|v| v.path().join(propio).join("rc.exe"));
    versiones.filter(|rc| rc.is_file()).max()
}
