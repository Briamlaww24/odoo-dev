use std::path::Path;

use crate::{HashMap, fs};
use dirs::config_dir;

pub fn create_config() -> Result<(), Box<dyn std::error::Error>> {
    // Resolver carpeta .config del SO
    let config_path = config_dir().unwrap_or_default().join("odoo-dev");
    let config_file = config_path.join("odoo-dev-config.json");

    //Crear carpeta si no existe
    match fs::create_dir_all(&config_path) {
        Ok(()) => {}
        Err(e) => {
            eprintln!("ODOO-DEV:");
            eprintln!("- No se pudo crear la carpeta de configuracion.");
            eprintln!("Error: {}", e);
        }
    };

    // Crear el archivo de configuración
    let config_content: HashMap<String, String> = HashMap::new();

    // Escribirlo en el sistema
    let json_file = match serde_json::to_string_pretty(&config_content) {
        Ok(json_file) => json_file,
        Err(e) => {
            eprintln!("ODOO-DEV:");
            eprintln!("- No se ah podido crear el json de configuración.");
            eprintln!("Error: {}", e);
            String::new()
        }
    };
    fs::write(&config_file, &json_file)?;

    Ok(())
}

pub fn set_defaults(
    check_config: &Path,
    odoo_dir: &Path,
    conf: &Path,
    db: &str,
    modulo: &str,
    custom_addons: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(check_config)?;
    let mut config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;

    // Pedir los inputs de los defaults
    // Directorio de odoo
    let abs_odoo_dir = odoo_dir.canonicalize()?;
    config_content.insert(
        "odoo-dir".to_owned(),
        abs_odoo_dir.to_string_lossy().into_owned(),
    );
    // Archivo .conf
    let abs_conf = conf.canonicalize()?;
    config_content.insert("config".to_owned(), abs_conf.to_string_lossy().into_owned());
    // Nombre de la base de datos
    config_content.insert("database".to_owned(), db.to_owned());
    // Nombre del módulo
    config_content.insert("modulo".to_owned(), modulo.to_owned());
    // Ruta al entorno virtual de python
    let venv = if cfg!(windows) {
        odoo_dir.join(".venv").join("Scripts").join("python.exe")
    } else {
        odoo_dir.join(".venv").join("bin").join("python")
    };
    config_content.insert("venv".to_owned(), venv.to_string_lossy().into_owned());
    // Ruta al binario de odoo
    let odoo_bin = odoo_dir.join("odoo-bin");
    config_content.insert(
        "odoo-bin".to_owned(),
        odoo_bin.to_string_lossy().into_owned(),
    );
    // Ruta a la carpeta de custom addons
    let abs_custom_addons = custom_addons.canonicalize()?;
    config_content.insert(
        "custom-addons".to_owned(),
        abs_custom_addons.to_string_lossy().into_owned(),
    );

    // Escribir los cambios en el archivo json de configuracion
    let json_file = serde_json::to_string_pretty(&config_content)?;
    fs::write(check_config, &json_file)?;

    Ok(())
}
