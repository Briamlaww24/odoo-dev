use clap::{Parser, Subcommand};
use dirs::config_dir;
use std::{
    collections::HashMap,
    fs::{self},
    path::PathBuf,
};

//Modulos del proyecto
mod completions;
mod config;
mod input;
mod manage;
use completions::install_completions;
use config::{create_config, set_defaults};
use input::{pedir_input, pedir_ruta};
use manage::start_odoo;

use crate::manage::{init_shell, install_module, scaffold, test, update_module};

// Autocompletado de linea de comandos
#[derive(Parser)]
#[command(name = "odoo-dev")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}
#[derive(Subcommand)]
enum Commands {
    /// Inicia el servicio de odoo en la web
    Start,
    /// Instala el modulo seleccionado
    Install,
    /// Actualiza el modulo seleccionado
    Update,
    /// Inicia la shell de odoo en consola
    Shell,
    /// Crea un nuevo modulo de odoo vacio
    Scaffold,
    /// Ejecuta los tests programados
    Test,
    /// Establece los valores por default para esta utilidad
    SetDefaults,
    /// Instala el script de autocompletado para el programa (Solo para zsh, bash y fish)
    Completions,
}

// Inicio del programa
fn main() {
    // Comprobar si existe el archivo de configuración
    let check_config = config_dir()
        .ok_or("No se ah encontrado carpeta de configuración en este sistema.")
        .unwrap_or_default()
        .join("odoo-dev")
        .join("odoo-dev-config.json");

    // Si no existe genera el archivo de configuración
    if !check_config.exists() {
        let _ = create_config();
    }

    // Argumentos de linea de comandos
    let cli = Cli::parse();

    match cli.command {
        Commands::Start => {
            match start_odoo(&check_config) {
                Ok(_) => println!("ODOO INICIADO!"),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1)
                }
            };
        }
        Commands::Install => {
            match install_module(&check_config) {
                Ok(_) => println!("MODULO INSTALADO!"),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1)
                }
            };
        }
        Commands::Update => {
            match update_module(&check_config) {
                Ok(_) => println!("MODULO ACTUALIZADO!"),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1)
                }
            };
        }
        Commands::Shell => {
            match init_shell(&check_config) {
                Ok(_) => println!("ODOO SHELL CERRADA!"),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1)
                }
            };
        }
        Commands::Scaffold => {
            let module_name = pedir_input("Introduzca el nombre de su modulo personalizado: \n-: ");
            match scaffold(&check_config, &module_name) {
                Ok(_) => println!("MODULO {} CREADO!", module_name.to_uppercase()),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1)
                }
            };
        }
        Commands::Test => {
            match test(&check_config) {
                Ok(_) => println!("TESTS EJECUTADOS!"),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1)
                }
            };
        }
        Commands::SetDefaults => {
            println!("ODOO-DEV:");
            let odoo_dir = pedir_ruta("Introduzca la ruta a su repositorio de odoo: \n-: ");
            let conf = pedir_ruta("Introduzca la ruta a su archivo .conf: \n-: ");
            let db = pedir_input("Introduzca el nombre de su base de datos: \n-: ");
            let modulo = pedir_input("Introduzca el nombre de su modulo de odoo: \n-: ");
            let custom_addons =
                pedir_ruta("Introduzca la ruta de sus modulos personalizados: \n-: ");
            match set_defaults(
                &check_config,
                &odoo_dir,
                &conf,
                &db,
                &modulo,
                &custom_addons,
            ) {
                Ok(_) => println!("CONFIGURACION DEFAULT CREADA!"),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1)
                }
            };
        }
        Commands::Completions => {
            install_completions("odoo-dev");
        }
    }
}
