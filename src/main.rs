use clap::{Parser, Subcommand};
use dirs::config_dir;
use std::{
    collections::HashMap,
    env::args,
    fs::{self},
    path::PathBuf,
};

//Modulos del proyecto
mod config;
use config::create_config;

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
}

// Inicio del programa
fn main() {
    let check_config = config_dir()
        .ok_or("No se ah encontrado carpeta de configuración en este sistema.")
        .unwrap()
        .join("odoo_dev")
        .join("odoo_dev_config.json");

    if !check_config.exists() {
        create_config(&check_config);
    }

    let cli = Cli::parse();

    match cli.command {
        Commands::Start => {}
        Commands::Install => {}
        Commands::Update => {}
        Commands::Shell => {}
        Commands::Scaffold => {}
        Commands::Test => {}
        Commands::SetDefaults => {}
    }
}
