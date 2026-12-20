use crate::{HashMap, PathBuf, fs};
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

pub fn set_defaults(
    check_config: &PathBuf,
    odoo_dir: &PathBuf,
    conf: &PathBuf,
    db: &String,
    modulo: &String,
    custom_addons: &PathBuf,
) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(check_config)?;
    let mut config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    // Pedir los inputs de los defaults
    // Directorio de odoo
    let abs_odoo_dir = odoo_dir.canonicalize()?;
    config_content.insert("odoo-dir", &abs_odoo_dir.to_str().unwrap());
    // Archivo .conf
    let abs_conf = conf.canonicalize()?;
    config_content.insert("config", abs_conf.to_str().unwrap());
    // Nombre de la base de datos
    config_content.insert("database", db.as_str());
    // Nombre del módulo
    config_content.insert("modulo", modulo.as_str());
    // Ruta al entorno virtual de python
    let venv = if cfg!(windows) {
        odoo_dir.join(".venv").join("Scripts").join("python.exe")
    } else {
        odoo_dir.join(".venv").join("bin").join("python")
    };
    config_content.insert("venv", &venv.to_str().unwrap());
    // Ruta al binario de odoo
    let odoo_bin = odoo_dir.join("odoo-bin");
    config_content.insert("odoo-bin", &odoo_bin.to_str().unwrap());
    // Ruta a la carpeta de custom addons
    let abs_custom_addons = custom_addons.canonicalize()?;
    config_content.insert("custom-addons", &abs_custom_addons.to_str().unwrap());

    // Escribir los cambios en el archivo json de configuracion
    let json_file = serde_json::to_string_pretty(&config_content)?;
    fs::write(check_config, &json_file)?;

    Ok(())
}
