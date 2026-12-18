use crate::PathBuf;
use std::io::{self, Write};

pub fn pedir_input(pregunta: &str) -> String {
    print!("{}", pregunta);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    input.trim().to_string()
}

pub fn pedir_ruta(pregunta: &str) -> PathBuf {
    print!("{}", pregunta);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    PathBuf::from(input.trim())
}
