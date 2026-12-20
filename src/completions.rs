use clap::CommandFactory;
use clap_complete::{Shell, generate};
use std::{env, fs};

use crate::Cli;

pub fn install_completions(bin_name: &str) {
    // Detectar el shell
    let user_shell = env::var("SHELL").unwrap_or_default();
    let shell = user_shell.rsplit('/').next().unwrap_or("bash");

    let (shell_type, path) = match shell {
        "zsh" => (
            Shell::Zsh,
            dirs::home_dir().unwrap().join(format!(
                ".oh-my-zsh/custom/plugins/zsh-completions/src/_{bin_name}"
            )),
        ),
        "fish" => (
            Shell::Fish,
            dirs::home_dir()
                .unwrap()
                .join(format!(".config/fish/completions/{bin_name}.fish")),
        ),
        _ => (
            Shell::Bash,
            dirs::home_dir().unwrap().join(format!(
                ".local/share/bash-completion/completions/{bin_name}"
            )),
        ),
    };

    // Crear carpeta si esta no existe
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).ok();
    }

    // Escribir el script
    let mut file = fs::File::create(&path).expect("No se pudo crear el archivo");
    generate(shell_type, &mut Cli::command(), bin_name, &mut file);

    // Printar mensaje de exito
    println!("{}:", bin_name.to_uppercase());
    println!("- Completions instalados en {}", path.display());
    if shell_type == Shell::Fish {
        println!("- Abre una nueva terminal para recargar las completions")
    } else {
        println!(
            "- Ejecuta 'source ~/.{}rc' o abre una nueva terminal",
            shell
        );
    }
    println!("- Nota: Para shells zsh solo funciona si posee 'oh-my-zsh'");
}
