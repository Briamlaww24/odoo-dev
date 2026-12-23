use std::{
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

use crate::{HashMap, config::set_defaults, fs};

pub fn start_odoo(check_config: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear un HashMap
    let config_file = fs::read_to_string(check_config)?;
    let config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;

    // Comprobar si existe la configuracion necesaria
    let values: Vec<&str> = vec!["modulo", "custom-addons", "config", "odoo-dir", "database"];
    if values.iter().any(|key| !config_content.contains_key(*key)) {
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
    let config_file = fs::read_to_string(check_config)?;
    let config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;

    // Comprobar si existe la configuracion necesaria
    let values: Vec<&str> = vec!["modulo", "custom-addons", "config", "odoo-dir", "database"];
    if values.iter().any(|key| !config_content.contains_key(*key)) {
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
    let config_file = fs::read_to_string(check_config)?;
    let config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;

    // Comprobar si existe la configuracion necesaria
    let values: Vec<&str> = vec!["modulo", "custom-addons", "config", "odoo-dir", "database"];
    if values.iter().any(|key| !config_content.contains_key(*key)) {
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
    let config_file = fs::read_to_string(check_config)?;
    let config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;

    // Comprobar si existe la configuracion necesaria
    let values: Vec<&str> = vec!["modulo", "custom-addons", "config", "odoo-dir", "database"];
    if values.iter().any(|key| !config_content.contains_key(*key)) {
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
    let config_file = fs::read_to_string(check_config)?;
    let config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;

    // Comprobar si existe la configuracion necesaria
    let values: Vec<&str> = vec!["modulo", "custom-addons", "config", "odoo-dir", "database"];
    if values.iter().any(|key| !config_content.contains_key(*key)) {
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
    let config_file = fs::read_to_string(check_config)?;
    let config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;

    // Comprobar si existe la configuracion necesaria
    let values: Vec<&str> = vec!["modulo", "custom-addons", "config", "odoo-dir", "database"];
    if values.iter().any(|key| !config_content.contains_key(*key)) {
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

pub fn create_db(
    check_config: &PathBuf,
    database: &String,
) -> Result<(), Box<dyn std::error::Error>> {
    let config_file = fs::read_to_string(check_config)?;
    let config_content: HashMap<String, String> = serde_json::from_str(&config_file)?;
    let required = ["config", "odoo-bin", "venv"];
    if let Some(missing) = required
        .iter()
        .find(|key| !config_content.contains_key(**key))
    {
        return Err(format!(
            "Falta la clave '{missing}' en la configuración; ejecuta 'odoo-dev set-defaults'"
        )
        .into());
    }

    let mut command = Command::new(&config_content["venv"]);
    command
        .arg(&config_content["odoo-bin"])
        .arg("-c")
        .arg(&config_content["config"])
        .arg("-d")
        .arg(database)
        .arg("-i")
        .arg("base")
        .arg("--stop-after-init");
    run_checked(command, "crear o inicializar la base de datos")
}

pub fn fresh_install(
    check_config: &Path,
    install_path: &Path,
    odoo_version: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut version_parts = odoo_version.split('.');
    let major = version_parts
        .next()
        .and_then(|part| part.parse::<u32>().ok());
    let minor = version_parts
        .next()
        .and_then(|part| part.parse::<u32>().ok());
    if !matches!((major, minor), (Some(major), Some(_)) if major >= 9)
        || version_parts.next().is_some()
    {
        return Err("Introduce una versión de Odoo válida, por ejemplo 19.0".into());
    }

    fs::create_dir_all(install_path)?;
    let path = install_path.canonicalize()?.join("odoo-dev-fresh");
    if path.exists() {
        return Err(format!(
            "La carpeta {} ya existe; elige otra ruta para evitar sobrescribir archivos",
            path.display()
        )
        .into());
    }
    fs::create_dir_all(&path)?;

    let odoo_dir = path.join(format!("odoo-{odoo_version}"));
    let mut clone = Command::new("git");
    clone
        .args(["clone", "--depth", "1", "--branch", odoo_version])
        .arg("https://github.com/odoo/odoo.git")
        .arg(&odoo_dir);
    run_checked(clone, "clonar el repositorio de Odoo")?;

    let venv_dir = odoo_dir.join(".venv");
    let mut create_venv = if cfg!(windows) {
        let mut command = Command::new("py");
        command.args(["-3", "-m", "venv"]);
        command
    } else {
        let mut command = Command::new("python3");
        command.args(["-m", "venv"]);
        command
    };
    create_venv.arg(&venv_dir);
    run_checked(create_venv, "crear el entorno virtual de Python")?;

    let venv_python = if cfg!(windows) {
        venv_dir.join("Scripts").join("python.exe")
    } else {
        venv_dir.join("bin").join("python")
    };
    let mut upgrade_pip = Command::new(&venv_python);
    upgrade_pip.args(["-m", "pip", "install", "--upgrade", "pip"]);
    run_checked(upgrade_pip, "actualizar pip")?;

    let mut install_requirements = Command::new(&venv_python);
    install_requirements
        .args(["-m", "pip", "install", "-r"])
        .arg(odoo_dir.join("requirements.txt"));
    run_checked(install_requirements, "instalar las dependencias de Odoo")?;

    let custom_addons = path.join("custom-addons");
    fs::create_dir_all(&custom_addons)?;
    let data_dir = path.join("filestore");
    fs::create_dir_all(&data_dir)?;
    let conf = path.join("odoo.conf");
    let database = format!("odoo-{odoo_version}-dev");
    let conf_content = format!(
        "[options]\naddons_path = {},{}\nadmin_passwd = admin\ndata_dir = {}\ndb_name = {}\nhttp_interface = 127.0.0.1\nhttp_port = 8069\nworkers = 0\n",
        odoo_dir.join("addons").display(),
        custom_addons.display(),
        data_dir.display(),
        database
    );
    fs::write(&conf, conf_content)?;

    let module = String::from("base");
    set_defaults(
        check_config,
        &odoo_dir,
        &conf,
        &database,
        &module,
        &custom_addons,
    )?;

    let address: SocketAddr = "127.0.0.1:8069".parse()?;
    let listener = TcpListener::bind(address).map_err(|error| {
        format!("No se puede iniciar Odoo: localhost:8069 no está disponible ({error})")
    })?;
    drop(listener);

    // Odoo crea la base si falta; si ya existe, base permanece instalado.
    let mut initialize_database = Command::new(&venv_python);
    initialize_database
        .arg(odoo_dir.join("odoo-bin"))
        .arg("-c")
        .arg(&conf)
        .arg("-d")
        .arg(&database)
        .arg("-i")
        .arg("base")
        .arg("--stop-after-init");
    run_checked(initialize_database, "crear o inicializar la base de datos")?;

    let mut child = Command::new(&venv_python)
        .arg(odoo_dir.join("odoo-bin"))
        .arg("-c")
        .arg(&conf)
        .arg("-d")
        .arg(&database)
        .arg("--dev=xml")
        .spawn()?;

    let timeout = Duration::from_secs(60);
    let started = Instant::now();
    loop {
        if TcpStream::connect_timeout(&address, Duration::from_millis(500)).is_ok() {
            // Al salir de esta función se libera el handle, pero el proceso de Odoo sigue corriendo.
            return Ok(());
        }
        if let Some(status) = child.try_wait()? {
            return Err(format!(
                "Odoo terminó antes de abrir localhost:8069 (código {:?})",
                status.code()
            )
            .into());
        }
        if started.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Odoo no abrió localhost:8069 dentro de 60 segundos".into());
        }
        thread::sleep(Duration::from_millis(500));
    }
}

fn run_checked(mut command: Command, action: &str) -> Result<(), Box<dyn std::error::Error>> {
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("No se pudo {action} (código {:?})", status.code()).into())
    }
}
