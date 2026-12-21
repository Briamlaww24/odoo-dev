use std::{path::PathBuf, process::Command};

use crate::{HashMap, fs};

pub fn start_odoo(check_config: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(&check_config)?;
    let config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;

    // Comprobar si existe la configuracion necesaria
    let values: Vec<&str> = vec!["modulo", "custom-addons", "config", "odoo-dir", "database"];
    if values.iter().all(|key| !config_content.contains_key(*key)) {
        eprintln!("ODOO-DEV:");
        eprintln!(
            "Considere ejecutar 'odoo-dev set-defaults' para crear las rutas de configuracion necesarias."
        );
        return Err("Faltan rutas de configuracion en el archivo config".into());
    }

    let status = Command::new(&config_content["venv"])
        .arg(&config_content["odoo-bin"])
        .arg("-c")
        .arg(&config_content["config"])
        .arg("--dev=xml")
        .status()?;

    match status.code() {
        Some(0) => Ok(()),
        Some(code) => {
            eprintln!("ODOO-DEV:");
            eprintln!("No se ah podido iniciar odoo!");
            Err(format!("Codigo de error: {code}").into())
        }
        None => Err("Odoo ah terminado sin un codigo de salida!".into()),
    }
}

pub fn install_module(check_config: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(&check_config)?;
    let config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;

    // Comprobar si existe la configuracion necesaria
    let values: Vec<&str> = vec!["modulo", "custom-addons", "config", "odoo-dir", "database"];
    if values.iter().all(|key| !config_content.contains_key(*key)) {
        eprintln!("ODOO-DEV:");
        eprintln!(
            "Considere ejecutar 'odoo-dev set-defaults' para crear las rutas de configuracion necesarias."
        );
        return Err("Faltan rutas de configuracion en el archivo config".into());
    }

    let status = Command::new(&config_content["venv"])
        .arg(&config_content["odoo-bin"])
        .arg("-c")
        .arg(&config_content["config"])
        .arg("-d")
        .arg(&config_content["database"])
        .arg("-i")
        .arg(&config_content["modulo"])
        .arg("--stop-after-init")
        .status()?;

    match status.code() {
        Some(0) => Ok(()),
        Some(code) => {
            eprintln!("ODOO-DEV:");
            eprintln!("No se ah podido instalar el modulo odoo!");
            Err(format!("Codigo de error: {code}").into())
        }
        None => Err("Odoo ah terminado sin un codigo de salida!".into()),
    }
}

pub fn update_module(check_config: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(&check_config)?;
    let config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;

    // Comprobar si existe la configuracion necesaria
    let values: Vec<&str> = vec!["modulo", "custom-addons", "config", "odoo-dir", "database"];
    if values.iter().all(|key| !config_content.contains_key(*key)) {
        eprintln!("ODOO-DEV:");
        eprintln!(
            "Considere ejecutar 'odoo-dev set-defaults' para crear las rutas de configuracion necesarias."
        );
        return Err("Faltan rutas de configuracion en el archivo config".into());
    }

    let status = Command::new(&config_content["venv"])
        .arg(&config_content["odoo-bin"])
        .arg("-c")
        .arg(&config_content["config"])
        .arg("-d")
        .arg(&config_content["database"])
        .arg("-u")
        .arg(&config_content["modulo"])
        .arg("--stop-after-init")
        .status()?;

    match status.code() {
        Some(0) => Ok(()),
        Some(code) => {
            eprintln!("ODOO-DEV:");
            eprintln!("No se ah podido actualizar el modulo odoo!");
            Err(format!("Codigo de error: {code}").into())
        }
        None => Err("Odoo ah terminado sin un codigo de salida!".into()),
    }
}

pub fn init_shell(check_config: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(&check_config)?;
    let config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;

    // Comprobar si existe la configuracion necesaria
    let values: Vec<&str> = vec!["modulo", "custom-addons", "config", "odoo-dir", "database"];
    if values.iter().all(|key| !config_content.contains_key(*key)) {
        eprintln!("ODOO-DEV:");
        eprintln!(
            "Considere ejecutar 'odoo-dev set-defaults' para crear las rutas de configuracion necesarias."
        );
        return Err("Faltan rutas de configuracion en el archivo config".into());
    }

    let status = Command::new(&config_content["venv"])
        .arg(&config_content["odoo-bin"])
        .arg("shell")
        .arg("-c")
        .arg(&config_content["config"])
        .arg("-d")
        .arg(&config_content["database"])
        .status()?;

    match status.code() {
        Some(0) => Ok(()),
        Some(code) => {
            eprintln!("ODOO-DEV:");
            eprintln!("No se ah podido iniciar la shell de odoo!");
            Err(format!("Codigo de error: {code}").into())
        }
        None => Err("Odoo ah terminado sin un codigo de salida!".into()),
    }
}

pub fn scaffold(
    check_config: &PathBuf,
    module_name: &String,
) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(&check_config)?;
    let config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;

    // Comprobar si existe la configuracion necesaria
    let values: Vec<&str> = vec!["modulo", "custom-addons", "config", "odoo-dir", "database"];
    if values.iter().all(|key| !config_content.contains_key(*key)) {
        eprintln!("ODOO-DEV:");
        eprintln!(
            "Considere ejecutar 'odoo-dev set-defaults' para crear las rutas de configuracion necesarias."
        );
        return Err("Faltan rutas de configuracion en el archivo config".into());
    }

    let status = Command::new(&config_content["venv"])
        .arg(&config_content["odoo-bin"])
        .arg("scaffold")
        .arg(module_name)
        .arg(&config_content["custom-addons"])
        .status()?;

    match status.code() {
        Some(0) => Ok(()),
        Some(code) => {
            eprintln!("ODOO-DEV:");
            eprintln!("No se ah podido crear un nuevo modulo odoo!");
            Err(format!("Codigo de error: {code}").into())
        }
        None => Err("Odoo ah terminado sin un codigo de salida!".into()),
    }
}

pub fn test(check_config: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(&check_config)?;
    let config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;

    // Comprobar si existe la configuracion necesaria
    let values: Vec<&str> = vec!["modulo", "custom-addons", "config", "odoo-dir", "database"];
    if values.iter().all(|key| !config_content.contains_key(*key)) {
        eprintln!("ODOO-DEV:");
        eprintln!(
            "Considere ejecutar 'odoo-dev set-defaults' para crear las rutas de configuracion necesarias."
        );
        return Err("Faltan rutas de configuracion en el archivo config".into());
    }

    let status = Command::new(&config_content["venv"])
        .arg(&config_content["odoo-bin"])
        .arg("-c")
        .arg(&config_content["config"])
        .arg("-d")
        .arg(&config_content["database"])
        .arg("-u")
        .arg(&config_content["modulo"])
        .arg("--test-enable")
        .arg("--stop-after-init")
        .status()?;

    match status.code() {
        Some(0) => Ok(()),
        Some(code) => {
            eprintln!("ODOO-DEV:");
            eprintln!("No se han podido ejecutar los tests!");
            Err(format!("Codigo de error: {code}").into())
        }
        None => Err("Odoo ah terminado sin un codigo de salida!".into()),
    }
}
