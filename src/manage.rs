use std::{path::PathBuf, process::Command};

use crate::{HashMap, fs};

pub fn start_odoo(check_config: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(&check_config)?;
    let config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    let _ = Command::new(config_content["venv"])
        .arg(config_content["odoo-bin"])
        .arg("-c")
        .arg(config_content["config"])
        .arg("--dev=xml")
        .status()?;

    Ok(())
}

pub fn install_module(check_config: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(&check_config)?;
    let config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    let _ = Command::new(config_content["venv"])
        .arg(config_content["odoo-bin"])
        .arg("-c")
        .arg(config_content["config"])
        .arg("-d")
        .arg(config_content["database"])
        .arg("-i")
        .arg(config_content["modulo"])
        .arg("--stop-after-init")
        .status()?;

    Ok(())
}

pub fn update_module(check_config: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(&check_config)?;
    let config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    let _ = Command::new(config_content["venv"])
        .arg(config_content["odoo-bin"])
        .arg("-c")
        .arg(config_content["config"])
        .arg("-d")
        .arg(config_content["database"])
        .arg("-u")
        .arg(config_content["modulo"])
        .arg("--stop-after-init")
        .status()?;

    Ok(())
}

pub fn init_shell(check_config: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(&check_config)?;
    let config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    let _ = Command::new(config_content["venv"])
        .arg(config_content["odoo-bin"])
        .arg("shell")
        .arg("-c")
        .arg(config_content["config"])
        .arg("-d")
        .arg(config_content["database"])
        .status()?;

    Ok(())
}

pub fn scaffold(
    check_config: &PathBuf,
    module_name: &String,
) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(&check_config)?;
    let config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    let _ = Command::new(config_content["venv"])
        .arg(config_content["odoo-bin"])
        .arg("-c")
        .arg(config_content["config"])
        .arg("scaffold")
        .arg(module_name)
        .arg(config_content["custom-addons"])
        .status()?;

    Ok(())
}

pub fn test(check_config: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(&check_config)?;
    let config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    let _ = Command::new(config_content["venv"])
        .arg(config_content["odoo-bin"])
        .arg("-c")
        .arg(config_content["config"])
        .arg("-d")
        .arg(config_content["database"])
        .arg("-u")
        .arg(config_content["modulo"])
        .arg("--test-enable")
        .arg("--stop-after-init")
        .status()?;

    Ok(())
}
