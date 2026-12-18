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
    fs::write(&config_file, &json_file)?;

    Ok(())
}
