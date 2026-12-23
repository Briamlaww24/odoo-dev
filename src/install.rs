use std::{
    fs::{self, OpenOptions},
    io::{self, BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use crate::{
    config::{canonical_path, set_defaults, venv_python, write_atomic},
    dependencies::{
        Dependencies, OdooVersion, Result, install_dependencies, lock_file, random_hex, run_checked,
    },
};

pub struct Installation {
    pub source: PathBuf,
    pub log: PathBuf,
    pub database: String,
    pub port: u16,
    pub pid: u32,
}

pub fn fresh_install(
    config: &Path,
    parent: &Path,
    version: OdooVersion,
    port: u16,
) -> Result<Installation> {
    check_config_path(&std::path::absolute(parent)?)?;
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = TcpListener::bind(address)
        .map_err(|error| format!("El puerto HTTP {address} no está disponible: {error}"))?;

    fs::create_dir_all(parent)?;
    let parent = canonical_path(parent)?;
    check_config_path(&parent)?;
    let _lock = lock_file(&parent.join(".odoo-dev-fresh.lock"))
        .map_err(|error| format!("No se pudo reservar la carpeta de instalación: {error}"))?;
    let root = parent.join("odoo-dev-fresh");
    let marker = root.join(".odoo-dev-install.json");
    let previous = if root.exists() {
        let metadata = fs::symlink_metadata(&root)?;
        if !metadata.is_dir()
            || !fs::symlink_metadata(&marker).is_ok_and(|metadata| metadata.is_file())
        {
            return Err(format!("La carpeta {} ya existe y no tiene una instalación iniciada por esta versión de odoo-dev", root.display()).into());
        }
        let state: (u8, String, String) = serde_json::from_slice(&fs::read(&marker)?)?;
        if state.0 != version.0 || !valid_state(&state.1, &state.2) {
            return Err(format!("La instalación de {} corresponde a otra versión de Odoo o sus datos de instalación son inválidos", root.display()).into());
        }
        Some((state.1, state.2))
    } else {
        None
    };

    let dependencies = install_dependencies(config, version)?;
    let (database, admin_password) = match previous {
        Some(state) => state,
        None => {
            let token = random_hex(&dependencies.python)?;
            let database = format!("odoo_{}_{}", version.0, &token[..16]);
            let admin_password = random_hex(&dependencies.python)?;
            fs::create_dir(&root)?;
            write_atomic(
                &marker,
                &serde_json::to_vec(&(version.0, &database, &admin_password))?,
            )?;
            (database, admin_password)
        }
    };

    let source = root.join(format!("odoo-{version}"));
    prepare_source(&root, &source, &dependencies, version)?;
    let addons = root.join("custom-addons");
    let data = root.join("filestore");
    fs::create_dir_all(&addons)?;
    fs::create_dir_all(&data)?;

    let conf = root.join("odoo.conf");
    let postgres = &dependencies.postgres;
    let mut options = format!(
        "[options]\naddons_path = {},{}\nadmin_passwd = {admin_password}\ndata_dir = {}\ndb_name = {database}\ndb_user = {}\ndb_port = {}\nhttp_interface = 127.0.0.1\nhttp_port = {port}\nworkers = 0\n",
        source.join("addons").display(),
        addons.display(),
        data.display(),
        postgres.user,
        postgres.port,
    );
    if let (Some(host), Some(password)) = (postgres.host, &postgres.password) {
        options.push_str(&format!("db_host = {host}\ndb_password = {password}\n"));
    }
    write_atomic(&conf, options.as_bytes())?;

    let python = venv_python(&source);
    let command = |interpreter: &Path| {
        let mut command = Command::new(interpreter);
        command
            .arg(source.join("odoo-bin"))
            .arg("-c")
            .arg(&conf)
            .args(["-d", &database]);
        command
    };
    if postgres.base_installed(&database).is_err() {
        let mut initialize = command(&python);
        initialize.args(["-i", "base", "--stop-after-init", "--no-http"]);
        run_checked(initialize, "crear e inicializar la base de datos de Odoo")?;
        postgres.base_installed(&database)?;
    }

    let log = root.join("odoo.log");
    // El servidor en segundo plano de Windows no debe depender de una consola.
    let server_python = if cfg!(windows) {
        python.with_file_name("pythonw.exe")
    } else {
        python
    };
    let mut start = command(&server_python);
    start.arg("--dev=xml");
    drop(listener);
    let mut child = spawn_server(start, &log)?;
    let result = wait_for_odoo(&mut child, address, &database)
        .and_then(|()| set_defaults(config, &source, &conf, &database, "base", &addons));
    if let Err(error) = result {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!("{error}. Registro: {}", log.display()).into());
    }
    Ok(Installation {
        source,
        log,
        database,
        port,
        pid: child.id(),
    })
}

fn valid_state(database: &str, password: &str) -> bool {
    database.starts_with("odoo_")
        && database.len() <= 63
        && database
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        && password.len() == 48
        && password.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn check_config_path(path: &Path) -> Result {
    let path = path
        .to_str()
        .ok_or("La ruta de instalación debe ser texto Unicode")?;
    if path.contains([',', '\r', '\n']) {
        return Err("La ruta de instalación no puede contener comas ni saltos de línea por el formato de addons_path".into());
    }
    Ok(())
}

fn prepare_source(
    root: &Path,
    source: &Path,
    dependencies: &Dependencies,
    version: OdooVersion,
) -> Result {
    if !source.exists() {
        let clone_path = root.join(format!(".clone-{}", random_hex(&dependencies.python)?));
        let mut clone = Command::new(&dependencies.git);
        clone.arg("clone");
        if cfg!(windows) {
            clone.args(["--config", "core.longpaths=true"]);
        }
        clone
            .args(["--depth", "1", "--no-tags", "--branch"])
            .arg(version.to_string())
            .arg("https://github.com/odoo/odoo.git")
            .arg(&clone_path);
        run_checked(clone, "clonar el repositorio de Odoo")?;
        fs::rename(clone_path, source)?;
    }

    let requirements = source.join("requirements.txt");
    let expected = fs::read(&requirements)?;
    if !source.join("odoo-bin").is_file() || !source.join("addons").is_dir() {
        return Err(format!(
            "Los archivos de Odoo están incompletos en {}",
            source.display()
        )
        .into());
    }
    let installed = root.join(".installed-requirements");
    let python = venv_python(source);
    if !python.is_file() {
        if installed.exists() {
            fs::remove_file(&installed)?;
        }
        let mut venv = Command::new(&dependencies.python);
        venv.args(["-m", "venv"]).arg(source.join(".venv"));
        run_checked(venv, "crear el entorno virtual de Python")?;
    }
    if fs::read(&installed).as_deref().ok() != Some(expected.as_slice()) {
        let mut pip = Command::new(&python);
        pip.args([
            "-m",
            "pip",
            "--disable-pip-version-check",
            "install",
            "--prefer-binary",
            "-r",
        ])
        .arg(&requirements);
        run_checked(pip, "instalar los requisitos Python de Odoo")?;
        write_atomic(&installed, &expected)?;
    }
    Ok(())
}

fn spawn_server(mut command: Command, log: &Path) -> Result<Child> {
    let log = OpenOptions::new().create(true).append(true).open(log)?;
    command
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    Ok(command.spawn()?)
}

fn wait_for_odoo(child: &mut Child, address: SocketAddr, database: &str) -> Result {
    let deadline = Instant::now() + Duration::from_secs(90);
    while Instant::now() < deadline {
        if let Some(status) = child.try_wait()? {
            return Err(
                format!("Odoo terminó antes de atender el inicio de sesión: {status}").into(),
            );
        }
        if login_available(address, database).unwrap_or(false) && child.try_wait()?.is_none() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(250));
    }
    Err(format!("Odoo no respondió al inicio de sesión en {address} dentro de 90 segundos").into())
}

fn login_available(address: SocketAddr, database: &str) -> io::Result<bool> {
    let (status, session) = login_response(address, database, None)?;
    if matches!(status, 302 | 303)
        && let Some(session) = session
    {
        return Ok(login_response(address, database, Some(&session))?.0 == 200);
    }
    Ok(status == 200)
}

fn login_response(
    address: SocketAddr,
    database: &str,
    session: Option<&str>,
) -> io::Result<(u16, Option<String>)> {
    let timeout = Some(Duration::from_secs(2));
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_millis(250))?;
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)?;
    write!(
        stream,
        "GET /web/login?db={database} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n"
    )?;
    if let Some(session) = session {
        write!(stream, "Cookie: {session}\r\n")?;
    }
    stream.write_all(b"\r\n")?;

    let mut response = BufReader::new(stream).take(16 * 1024);
    let mut line = String::new();
    response.read_line(&mut line)?;
    let status = line
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    if !matches!(status, 302 | 303) {
        return Ok((status, None));
    }
    loop {
        line.clear();
        if response.read_line(&mut line)? == 0 || line == "\r\n" {
            break;
        }
        if let Some((header, value)) = line.split_once(':')
            && header.eq_ignore_ascii_case("Set-Cookie")
            && let Some(cookie) = value.trim().split(';').next()
            && cookie.starts_with("session_id=")
        {
            return Ok((status, Some(cookie.to_owned())));
        }
    }
    Ok((status, None))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_odoo_login_redirect_with_session_cookie() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            for expected_cookie in [false, true] {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut request = BufReader::new(&mut stream);
                let mut cookie = false;
                loop {
                    let mut line = String::new();
                    if request.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                        break;
                    }
                    cookie |= line.starts_with("Cookie: session_id=example");
                }
                assert_eq!(cookie, expected_cookie);
                if expected_cookie {
                    stream
                        .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n")
                        .unwrap();
                } else {
                    stream.write_all(b"HTTP/1.1 302 Found\r\nSet-Cookie: session_id=example; HttpOnly\r\n\r\n").unwrap();
                }
            }
        });
        assert!(login_available(address, "odoo_test").unwrap());
        server.join().unwrap();
    }
}
