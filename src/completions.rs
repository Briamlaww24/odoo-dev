use clap::CommandFactory;
use clap_complete::{Shell, generate};
use std::{env, fs};

use crate::{Cli, dependencies::Result};

pub fn install_completions(bin_name: &str) -> Result {
    let user_shell = env::var("SHELL").unwrap_or_default();
    let shell = user_shell.rsplit('/').next().unwrap_or_default();
    let home = dirs::home_dir().ok_or("No se encontró la carpeta personal del usuario")?;

    let (shell_type, path) = match shell {
        "zsh" => (
            Shell::Zsh,
            home.join(format!(
                ".oh-my-zsh/custom/plugins/zsh-completions/src/_{bin_name}"
            )),
        ),
        "fish" => (
            Shell::Fish,
            home.join(format!(".config/fish/completions/{bin_name}.fish")),
        ),
        _ if cfg!(windows) => (
            Shell::PowerShell,
            crate::config::config_path()?.with_file_name(format!("{bin_name}.ps1")),
        ),
        _ => (
            Shell::Bash,
            home.join(format!(
                ".local/share/bash-completion/completions/{bin_name}"
            )),
        ),
    };

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::File::create(&path)?;
    generate(shell_type, &mut Cli::command(), bin_name, &mut file);
    println!("Autocompletado instalado en {}", path.display());
    if shell_type == Shell::PowerShell {
        println!(
            "Cárgalo en PowerShell con: . '{}'",
            path.display().to_string().replace('\'', "''")
        );
    } else {
        println!("Abre una nueva terminal para cargarlo");
    }
    Ok(())
}
