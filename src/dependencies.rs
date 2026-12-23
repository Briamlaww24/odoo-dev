use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

pub type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct OdooVersion(pub u8);

impl std::str::FromStr for OdooVersion {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value {
            "17.0" => Ok(Self(17)),
            "18.0" => Ok(Self(18)),
            "19.0" => Ok(Self(19)),
            _ => Err("La instalación automática admite Odoo 17.0, 18.0 y 19.0".into()),
        }
    }
}

impl std::fmt::Display for OdooVersion {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}.0", self.0)
    }
}

pub struct Dependencies {
    pub git: PathBuf,
    pub python: PathBuf,
    pub postgres: Postgres,
}

pub struct Postgres {
    psql: PathBuf,
    pub user: String,
    pub host: Option<&'static str>,
    pub port: u16,
    pub password: Option<String>,
}

impl Postgres {
    fn command(&self, database: &str) -> Command {
        let mut command = Command::new(&self.psql);
        command
            .env("PGCONNECT_TIMEOUT", "5")
            .env_remove("PGHOST")
            .env_remove("PGHOSTADDR")
            .env_remove("PGSERVICE")
            .env_remove("PGPASSWORD")
            .args(["-X", "-w", "-A", "-t", "-v", "ON_ERROR_STOP=1", "-U"])
            .arg(&self.user)
            .arg("-p")
            .arg(self.port.to_string())
            .arg("-d")
            .arg(database);
        if let Some(host) = self.host {
            command.args(["-h", host]);
        }
        if let Some(password) = &self.password {
            command.env("PGPASSWORD", password);
        }
        command
    }

    pub fn base_installed(&self, database: &str) -> Result {
        let mut command = self.command(database);
        command.args([
            "-c",
            "SELECT 1 FROM ir_module_module WHERE name = 'base' AND state = 'installed'",
        ]);
        if checked_output(command, "verificar la base de Odoo")?.trim() == "1" {
            Ok(())
        } else {
            Err(format!("El módulo base de Odoo no quedó instalado en {database}").into())
        }
    }

    fn usable(&self, version: OdooVersion) -> bool {
        let min_server = if version.0 == 19 { 130000 } else { 120000 };
        let mut command = self.command("postgres");
        command.args([
            "-c",
            "SELECT current_setting('server_version_num'), rolcanlogin, rolcreatedb, rolsuper, rolcreaterole FROM pg_roles WHERE rolname = current_user",
        ]);
        successful_output(command).is_some_and(|output| {
            let (version, privileges) = output.trim().split_once('|').unwrap_or_default();
            version
                .parse::<u32>()
                .is_ok_and(|number| number >= min_server)
                && privileges == "t|t|f|f"
        })
    }
}

pub fn run_checked(mut command: Command, action: &str) -> Result {
    let status = command.status().map_err(|error| {
        format!(
            "No se pudo {action} ({}): {error}",
            command.get_program().to_string_lossy()
        )
    })?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("No se pudo {action}: {status}").into())
    }
}

fn run_with_input(mut command: Command, action: &str, input: &[u8]) -> Result {
    let mut child = command
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|error| format!("No se pudo {action}: {error}"))?;
    let write = child
        .stdin
        .take()
        .ok_or("No se pudo abrir stdin del proceso")?
        .write_all(input);
    let status = child.wait()?;
    if !status.success() {
        return Err(format!("No se pudo {action}: {status}").into());
    }
    write?;
    Ok(())
}

pub fn checked_output(mut command: Command, action: &str) -> Result<String> {
    let Output {
        status,
        stdout,
        stderr,
    } = command.output().map_err(|error| {
        format!(
            "No se pudo {action} ({}): {error}",
            command.get_program().to_string_lossy()
        )
    })?;
    if !status.success() {
        return Err(format!(
            "No se pudo {action}: {status}. {}",
            String::from_utf8_lossy(&stderr).trim()
        )
        .into());
    }
    Ok(String::from_utf8(stdout)?)
}

pub fn successful_output(mut command: Command) -> Option<String> {
    let result = command.output().ok()?;
    result
        .status
        .success()
        .then(|| String::from_utf8_lossy(&result.stdout).into_owned())
}

fn quiet_status(command: &mut Command) -> bool {
    command
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn python_at(program: &Path, args: &[&str], version: OdooVersion) -> Option<PathBuf> {
    let upper = if version.0 == 19 { 13 } else { 12 };
    let mut command = Command::new(program);
    command.env("PYTHONIOENCODING", "utf-8").args(args).args([
        "-c",
        "import ensurepip, sys, venv; print(sys.executable); print(*sys.version_info[:2])",
    ]);
    let output = successful_output(command)?;
    let (path, number) = output.trim().rsplit_once('\n')?;
    let minor: u8 = number.trim().strip_prefix("3 ")?.parse().ok()?;
    (10..=upper)
        .contains(&minor)
        .then(|| PathBuf::from(path.trim_end_matches('\r')))
}

pub fn random_hex(python: &Path) -> Result<String> {
    let mut command = Command::new(python);
    command.args(["-c", "import secrets; print(secrets.token_hex(24))"]);
    Ok(checked_output(command, "generar credenciales locales")?
        .trim()
        .to_owned())
}

fn postgres_port() -> Result<u16> {
    match std::env::var("ODOO_DEV_PGPORT") {
        Ok(value) => value
            .parse()
            .ok()
            .filter(|port| *port != 0)
            .ok_or_else(|| "ODOO_DEV_PGPORT debe contener un puerto entre 1 y 65535".into()),
        Err(std::env::VarError::NotPresent) => Ok(5432),
        Err(error) => Err(error.into()),
    }
}

pub fn install_dependencies(config: &Path, version: OdooVersion) -> Result<Dependencies> {
    platform::prepare(config, version)
}

#[cfg(target_os = "linux")]
#[path = "dependencies/linux.rs"]
mod platform;

#[cfg(windows)]
#[path = "dependencies/windows.rs"]
mod platform;

#[cfg(not(any(target_os = "linux", windows)))]
mod platform {
    use super::*;

    pub fn prepare(_: &Path, _: OdooVersion) -> Result<Dependencies> {
        Err("La instalación automática está disponible en Linux y Windows".into())
    }
}

pub fn lock_file(path: &Path) -> io::Result<std::fs::File> {
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    file.try_lock().map_err(io::Error::from)?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_supported_odoo_branches() {
        for version in ["17.0", "18.0", "19.0"] {
            assert_eq!(version.parse::<OdooVersion>().unwrap().to_string(), version);
        }
        for version in ["19", "19.1", "16.0", "20.0", "../19.0"] {
            assert!(version.parse::<OdooVersion>().is_err());
        }
    }
}
