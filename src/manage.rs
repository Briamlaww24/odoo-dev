use std::{path::Path, process::Command};

use crate::{
    config::{Config, read_config},
    dependencies::{Result, run_checked},
};

fn required<'a>(config: &'a Config, key: &str) -> Result<&'a str> {
    config
        .get(key)
        .map(String::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            format!("Falta la clave '{key}' en la configuración. Ejecuta 'odoo-dev set-defaults'")
                .into()
        })
}

fn odoo_command(config: &Config, subcommand: Option<&str>, with_conf: bool) -> Result<Command> {
    let mut command = Command::new(required(config, "venv")?);
    command.arg(required(config, "odoo-bin")?);
    if let Some(subcommand) = subcommand {
        command.arg(subcommand);
    }
    if with_conf {
        command.args(["-c", required(config, "config")?]);
    }
    Ok(command)
}

pub fn start_odoo(path: &Path) -> Result {
    let mut command = odoo_command(&read_config(path)?, None, true)?;
    command.arg("--dev=xml");
    run_checked(command, "iniciar Odoo")
}

pub fn install_module(path: &Path) -> Result {
    module_command(path, "-i", false, "instalar el módulo")
}

pub fn update_module(path: &Path) -> Result {
    module_command(path, "-u", false, "actualizar el módulo")
}

pub fn test(path: &Path) -> Result {
    module_command(path, "-u", true, "ejecutar las pruebas del módulo")
}

fn module_command(path: &Path, option: &str, tests: bool, action: &str) -> Result {
    let config = read_config(path)?;
    let mut command = odoo_command(&config, None, true)?;
    command.args([
        "-d",
        required(&config, "database")?,
        option,
        required(&config, "modulo")?,
    ]);
    if tests {
        command.arg("--test-enable");
    }
    command.arg("--stop-after-init");
    run_checked(command, action)
}

pub fn init_shell(path: &Path) -> Result {
    let config = read_config(path)?;
    let mut command = odoo_command(&config, Some("shell"), true)?;
    command.args(["-d", required(&config, "database")?]);
    run_checked(command, "iniciar la consola de Odoo")
}

pub fn scaffold(path: &Path, module: &str) -> Result {
    let config = read_config(path)?;
    let mut command = odoo_command(&config, Some("scaffold"), false)?;
    command.args([module, required(&config, "custom-addons")?]);
    run_checked(command, "crear el módulo")
}

pub fn create_db(path: &Path, database: &str) -> Result {
    let mut command = odoo_command(&read_config(path)?, None, true)?;
    command.args(["-d", database, "-i", "base", "--stop-after-init"]);
    run_checked(command, "crear o inicializar la base de datos")
}
