use std::{env, fs, io::IsTerminal};

use super::*;

fn winget_install(id: &str) -> Command {
    let mut install = Command::new("winget.exe");
    install.args([
        "install",
        "--id",
        id,
        "--exact",
        "--source",
        "winget",
        "--accept-package-agreements",
        "--accept-source-agreements",
    ]);
    install
}

fn install_package(id: &str, interactive: bool) -> Result {
    let mut install = winget_install(id);
    install.arg(if interactive {
        "--interactive"
    } else {
        "--silent"
    });
    run_checked(
        install,
        &format!("instalar {id} mediante WinGet (App Installer)"),
    )
}

fn has_msvc() -> bool {
    let Some(program_files) = env::var_os("ProgramFiles(x86)") else {
        return false;
    };
    let mut locate = Command::new(
        PathBuf::from(program_files).join("Microsoft Visual Studio/Installer/vswhere.exe"),
    );
    locate.args([
        "-latest",
        "-products",
        "*",
        "-requires",
        "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
        "-property",
        "installationPath",
    ]);
    successful_output(locate).is_some_and(|path| !path.trim().is_empty())
}

fn ensure_msvc() -> Result {
    if has_msvc() {
        return Ok(());
    }
    let mut install = winget_install("Microsoft.VisualStudio.2022.BuildTools");
    install.args([
        "--override",
        "--passive --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended",
    ]);
    run_checked(
        install,
        "instalar Visual Studio Build Tools con el compilador de C++ y el SDK",
    )?;
    if !has_msvc() {
        return Err("No se detectó el compilador de C++. Agrega Desarrollo para el escritorio con C++ en Visual Studio Installer y repite el comando".into());
    }
    Ok(())
}

fn git_path() -> Option<PathBuf> {
    ["ProgramFiles", "ProgramW6432", "LOCALAPPDATA"]
        .into_iter()
        .filter_map(env::var_os)
        .map(PathBuf::from)
        .flat_map(|base| {
            [
                base.join("Git/cmd/git.exe"),
                base.join("Programs/Git/cmd/git.exe"),
            ]
        })
        .chain([PathBuf::from("git.exe")])
        .find(|path| quiet_status(Command::new(path).arg("--version")))
}

fn python_path(version: OdooVersion) -> Option<PathBuf> {
    for (tag, dir) in [
        ("-3.12", "Python312"),
        ("-3.11", "Python311"),
        ("-3.13", "Python313"),
        ("-3.10", "Python310"),
    ] {
        if let Some(python) = python_at(Path::new("py.exe"), &[tag], version) {
            return Some(python);
        }
        for base in ["LOCALAPPDATA", "ProgramFiles", "ProgramW6432"]
            .into_iter()
            .filter_map(env::var_os)
            .map(PathBuf::from)
        {
            for program in [base.join("Programs/Python").join(dir), base.join(dir)] {
                if let Some(python) = python_at(&program.join("python.exe"), &[], version) {
                    return Some(python);
                }
            }
        }
    }
    python_at(Path::new("python.exe"), &[], version)
}

fn postgres_tools() -> Option<(PathBuf, PathBuf)> {
    let mut directories: Vec<_> = ["ProgramW6432", "ProgramFiles"]
        .into_iter()
        .filter_map(env::var_os)
        .filter_map(|path| fs::read_dir(PathBuf::from(path).join("PostgreSQL")).ok())
        .flatten()
        .filter_map(std::result::Result::ok)
        .filter_map(|entry| {
            let version: u16 = entry.file_name().to_str()?.parse().ok()?;
            (version >= 13).then(|| (version, entry.path().join("bin")))
        })
        .collect();
    directories.sort_unstable_by_key(|(version, _)| std::cmp::Reverse(*version));
    directories
        .into_iter()
        .map(|(_, directory)| directory)
        .chain([PathBuf::new()])
        .find_map(|directory| {
            let psql = directory.join("psql.exe");
            let ready = directory.join("pg_isready.exe");
            (quiet_status(Command::new(&psql).arg("--version"))
                && quiet_status(Command::new(&ready).arg("--version")))
            .then_some((psql, ready))
        })
}

fn ensure_postgres_running(ready: &Path, port: u16) -> Result {
    let port = port.to_string();
    let ready =
        || quiet_status(Command::new(ready).args(["-h", "127.0.0.1", "-t", "3", "-p", &port]));
    if ready() {
        return Ok(());
    }
    let mut start = Command::new("powershell.exe");
    start.args(["-NoProfile", "-NonInteractive", "-Command", concat!(
        "$ErrorActionPreference = 'Stop'; ",
        "$services = @(Get-Service -Name 'postgresql*' -ErrorAction SilentlyContinue); ",
        "if ($services.Count -ne 1) { throw 'Inicie el servicio PostgreSQL que corresponda al puerto indicado' }; ",
        "Start-Service -InputObject $services[0]"
    )]);
    run_checked(
        start,
        "iniciar el servicio de PostgreSQL (se pueden requerir permisos de administrador)",
    )?;
    if ready() {
        Ok(())
    } else {
        Err(format!("PostgreSQL no acepta conexiones en 127.0.0.1:{port}. Si usa otro puerto, defínelo en ODOO_DEV_PGPORT").into())
    }
}

fn provision_role(postgres: &Postgres, python: &Path) -> Result {
    let mut admin = Postgres {
        psql: postgres.psql.clone(),
        user: "postgres".into(),
        host: postgres.host,
        port: postgres.port,
        password: None,
    };

    // psql usa las credenciales de libpq, incluido PGPASSFILE.
    if !quiet_status(admin.command("postgres").args(["-c", "SELECT 1"])) {
        if !io::stdin().is_terminal() {
            return Err("No se pudo autenticar al administrador postgres. Usa una terminal interactiva o configura PGPASSFILE para la conexión local".into());
        }
        admin.password = Some(prompt_admin_password(python)?);
    }
    let password = postgres
        .password
        .as_deref()
        .ok_or("Falta la contraseña del rol de Odoo")?;
    // Usuario y contraseña se generan localmente y solo contienen los caracteres validados abajo.
    let sql = format!(
        "CREATE ROLE {} WITH LOGIN CREATEDB NOINHERIT NOSUPERUSER NOCREATEROLE PASSWORD '{}';\n",
        postgres.user, password,
    );
    run_with_input(
        admin.command("postgres"),
        "crear el rol de PostgreSQL",
        sql.as_bytes(),
    )
}

fn prompt_admin_password(python: &Path) -> Result<String> {
    println!("Introduce la contraseña del administrador postgres para crear el rol de desarrollo.");
    let mut prompt = Command::new(python);
    prompt
        .env("PYTHONIOENCODING", "utf-8")
        .args([
            "-c",
            "import getpass; print(getpass.getpass('Contraseña de PostgreSQL: '))",
        ])
        .stdin(Stdio::inherit())
        .stderr(Stdio::inherit());
    let output = prompt.output()?;
    if !output.status.success() {
        return Err("No se pudo leer la contraseña de PostgreSQL".into());
    }
    let password = String::from_utf8(output.stdout)?;
    Ok(password.trim_end_matches(['\r', '\n']).to_owned())
}

fn valid_credentials(user: &str, password: &str) -> bool {
    user.strip_prefix("odoo_dev_").is_some_and(|suffix| {
        suffix.len() == 16 && suffix.bytes().all(|byte| byte.is_ascii_hexdigit())
    }) && password.len() == 48
        && password.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub fn prepare(config: &Path, version: OdooVersion) -> Result<Dependencies> {
    let port = postgres_port()?;
    let git = match git_path() {
        Some(git) => git,
        None => {
            install_package("Git.Git", false)?;
            git_path().ok_or("Git se instaló pero no se encontró git.exe. Abre otra terminal y vuelve a ejecutar el comando")?
        }
    };
    let python = match python_path(version) {
        Some(python) => python,
        None => {
            install_package("Python.Python.3.12", false)?;
            python_path(version)
                .ok_or("No se encontró Python 3.12 con venv después de instalarlo")?
        }
    };
    ensure_msvc()?;
    let (psql, ready) = match postgres_tools() {
        Some(tools) => tools,
        None => {
            println!(
                "En el instalador de PostgreSQL, conserva el servidor y las herramientas CLI. Define la contraseña de postgres."
            );
            install_package("PostgreSQL.PostgreSQL.16", true)?;
            postgres_tools().ok_or(
                "No se encontraron psql.exe y pg_isready.exe después de instalar PostgreSQL",
            )?
        }
    };
    ensure_postgres_running(&ready, port)?;

    let directory = config
        .parent()
        .ok_or("No se encontró la carpeta de configuración")?;
    fs::create_dir_all(directory)?;
    let credentials = directory.join(format!("postgres-{port}.json"));
    let _lock = lock_file(&directory.join(format!("postgres-{port}.lock")))
        .map_err(|error| format!("No se pudo reservar la configuración de PostgreSQL: {error}"))?;
    let (user, password): (String, String) = match fs::read(&credentials) {
        Ok(contents) => serde_json::from_slice(&contents)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let token = random_hex(&python)?;
            let role = format!("odoo_dev_{}", &token[..16]);
            let password = random_hex(&python)?;
            crate::config::write_atomic(&credentials, &serde_json::to_vec(&(&role, &password))?)?;
            (role, password)
        }
        Err(error) => return Err(error.into()),
    };
    if !valid_credentials(&user, &password) {
        return Err("Las credenciales locales de desarrollo tienen un formato inválido".into());
    }
    let postgres = Postgres {
        psql,
        user,
        host: Some("127.0.0.1"),
        port,
        password: Some(password),
    };
    if !postgres.usable(version) {
        let attempt = provision_role(&postgres, &python);
        if !postgres.usable(version) {
            attempt?;
            return Err(format!("El rol de desarrollo requiere LOGIN y CREATEDB, sin SUPERUSER, y PostgreSQL debe ser compatible con Odoo {version}").into());
        }
    }
    Ok(Dependencies {
        git,
        python,
        postgres,
    })
}
