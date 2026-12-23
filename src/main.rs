use std::path::PathBuf;

use clap::{Parser, Subcommand, value_parser};

mod completions;
mod config;
mod dependencies;
mod input;
mod install;
mod manage;

use config::{config_path, set_defaults};
use dependencies::{OdooVersion, Result, install_dependencies};
use input::{ask_input, ask_route};
use install::fresh_install;
use manage::{create_db, init_shell, install_module, scaffold, start_odoo, test, update_module};

#[derive(Parser)]
#[command(name = "odoo-dev", version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Inicia Odoo en la terminal actual
    Start,
    /// Instala el módulo seleccionado
    Install,
    /// Actualiza el módulo seleccionado
    Update,
    /// Inicia la consola de Odoo
    Shell,
    /// Crea un nuevo módulo de Odoo
    Scaffold,
    /// Ejecuta los tests programados
    Test,
    /// Crea e inicializa una base de datos de Odoo
    CreateDb,
    /// Establece las rutas y valores predeterminados de odoo-dev
    SetDefaults,
    /// Instala Odoo desde el código fuente y lo deja corriendo
    FreshInstall {
        /// Carpeta donde se creará odoo-dev-fresh
        #[arg(long)]
        path: Option<PathBuf>,
        /// Versión de Odoo (17.0, 18.0 o 19.0)
        #[arg(long)]
        version: Option<OdooVersion>,
        /// Puerto HTTP de la instancia local
        #[arg(long, default_value_t = 8069, value_parser = value_parser!(u16).range(1..))]
        port: u16,
    },
    /// Instala las dependencias del sistema y prepara PostgreSQL
    #[command(name = "install-depencies", visible_alias = "install-dependencies")]
    InstallDependencies {
        /// Versión de Odoo (17.0, 18.0 o 19.0)
        #[arg(long, default_value = "19.0")]
        version: OdooVersion,
    },
    /// Instala el autocompletado para la terminal
    Completions,
}

fn run() -> Result {
    let cli = Cli::parse();
    if matches!(cli.command, Commands::Completions) {
        return completions::install_completions("odoo-dev");
    }
    let config = config_path()?;
    match cli.command {
        Commands::Start => start_odoo(&config)?,
        Commands::Install => {
            install_module(&config)?;
            println!("Módulo instalado");
        }
        Commands::Update => {
            update_module(&config)?;
            println!("Módulo actualizado");
        }
        Commands::Shell => init_shell(&config)?,
        Commands::Scaffold => {
            let name = ask_input("Nombre del nuevo módulo: ")?;
            scaffold(&config, &name)?;
            println!("Módulo {name} creado");
        }
        Commands::Test => {
            test(&config)?;
            println!("Pruebas ejecutadas");
        }
        Commands::CreateDb => {
            let name = ask_input("Nombre de la base de datos: ")?;
            create_db(&config, &name)?;
            println!("Base de datos {name} inicializada");
        }
        Commands::SetDefaults => {
            let odoo_dir = ask_route("Ruta al repositorio de Odoo: ")?;
            let conf = ask_route("Ruta al archivo .conf: ")?;
            let db = ask_input("Nombre de la base de datos: ")?;
            let module = ask_input("Nombre del módulo de Odoo: ")?;
            let addons = ask_route("Ruta de los módulos personalizados: ")?;
            set_defaults(&config, &odoo_dir, &conf, &db, &module, &addons)?;
            println!("Configuración guardada");
        }
        Commands::FreshInstall {
            path,
            version,
            port,
        } => {
            let path = match path {
                Some(path) => path,
                None => ask_route("Ruta donde se instalará Odoo: ")?,
            };
            let version = match version {
                Some(version) => version,
                None => ask_input("Versión de Odoo (17.0, 18.0 o 19.0): ")?.parse()?,
            };
            let installation = fresh_install(&config, &path, version, port)?;
            println!(
                "Odoo {version} está corriendo en http://127.0.0.1:{}/web/login (PID {}).\nBase: {}\nCódigo: {}\nRegistro: {}",
                installation.port,
                installation.pid,
                installation.database,
                installation.source.display(),
                installation.log.display()
            );
        }
        Commands::InstallDependencies { version } => {
            let dependencies = install_dependencies(&config, version)?;
            println!(
                "Dependencias listas para Odoo {version}.\nPython: {}\nRol PostgreSQL: {} (puerto {})",
                dependencies.python.display(),
                dependencies.postgres.user,
                dependencies.postgres.port
            );
        }
        Commands::Completions => {
            unreachable!("Las completions se gestionan al analizar el comando")
        }
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
