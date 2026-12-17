use std::path::PathBuf;

use crate::{HashMap, fs};
use dirs::config_dir;

pub fn create_config(base_config: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Resolver carpeta .config del SO

    //Crear carpeta si no existe
    match fs::create_dir_all(base_config) {
        Ok(()) => {}
        Err(e) => {
            eprintln!("ODOO-DEV:");
            eprintln!("- No se pudo crear el archivo de configuracion.");
            eprintln!("Error: {}", e);
        }
    };

    // Crear el archivo de configuración
    let config_content: HashMap<&str, &str> = HashMap::new();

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
    fs::write(base_config, &json_file)?;

    Ok(())
}
