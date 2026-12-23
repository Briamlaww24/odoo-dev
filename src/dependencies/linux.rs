use std::{collections::HashSet, fs, path::Path};

use super::*;

const DEBIAN_PACKAGES: &[&str] = &[
    "ca-certificates",
    "git",
    "python3-pip",
    "build-essential",
    "pkg-config",
    "libpq-dev",
    "libldap2-dev",
    "libsasl2-dev",
    "libxml2-dev",
    "libxslt1-dev",
    "libjpeg-dev",
    "zlib1g-dev",
    "libfreetype-dev",
    "liblcms2-dev",
    "libwebp-dev",
    "libtiff-dev",
    "libhpdf-dev",
    "libofx-dev",
    "libblas-dev",
    "liblapack-dev",
    "postgresql",
    "postgresql-contrib",
];

const FEDORA_PACKAGES: &[&str] = &[
    "ca-certificates",
    "git",
    "python3-pip",
    "gcc",
    "gcc-c++",
    "make",
    "pkgconf-pkg-config",
    "libpq-devel",
    "openldap-devel",
    "cyrus-sasl-devel",
    "libxml2-devel",
    "libxslt-devel",
    "libjpeg-turbo-devel",
    "zlib-devel",
    "freetype-devel",
    "lcms2-devel",
    "libwebp-devel",
    "libtiff-devel",
    "libharu-devel",
    "libofx-devel",
    "blas-devel",
    "lapack-devel",
    "postgresql-server",
    "postgresql-contrib",
];

#[derive(Clone, Copy)]
enum Distro {
    Debian,
    Fedora,
}

impl Distro {
    fn detect() -> Result<Self> {
        let os = fs::read_to_string("/etc/os-release")?;
        let id = os
            .lines()
            .find_map(|line| line.strip_prefix("ID="))
            .unwrap_or("")
            .trim_matches('"');
        let like = os
            .lines()
            .find_map(|line| line.strip_prefix("ID_LIKE="))
            .unwrap_or("")
            .trim_matches('"');
        let mut ids = std::iter::once(id).chain(like.split_whitespace());
        match ids.find(|id| matches!(*id, "debian" | "ubuntu" | "fedora")) {
            Some("debian" | "ubuntu") => Ok(Self::Debian),
            Some("fedora") => Ok(Self::Fedora),
            _ => Err(format!("Distribución Linux sin instalación automática: {id}. Se requiere Ubuntu, Debian o Fedora").into()),
        }
    }

    fn install_missing(self, version: OdooVersion) -> Result {
        let mut update_needed = true;
        let max = if version.0 == 19 { 13 } else { 12 };
        let mut packages = match self {
            Self::Debian => {
                let mut policy = apt_python_candidate()?;
                if debian_candidate(&policy).is_none_or(|version| version == "(none)") {
                    update_apt()?;
                    update_needed = false;
                    policy = apt_python_candidate()?;
                }
                let mut packages = DEBIAN_PACKAGES.to_vec();
                let compatible = debian_candidate(&policy)
                    .is_some_and(|version| compatible_python(version, max));
                packages.extend(if compatible {
                    ["python3", "python3-venv", "python3-dev"]
                } else {
                    ["python3.12", "python3.12-venv", "python3.12-dev"]
                });
                packages
            }
            Self::Fedora => {
                let mut python = Command::new("/usr/bin/python3");
                python.arg("--version");
                let compatible = successful_output(python).is_some_and(|text| {
                    text.trim()
                        .strip_prefix("Python ")
                        .is_some_and(|version| compatible_python(version, max))
                });
                let mut packages = FEDORA_PACKAGES.to_vec();
                packages.extend(if compatible {
                    ["python3", "python3-devel"]
                } else {
                    ["python3.12", "python3.12-devel"]
                });
                packages
            }
        };

        let mut query = match self {
            Self::Debian => {
                let mut command = Command::new("dpkg-query");
                command.args(["-W", "-f=${Package}\t${Status}\n"]);
                command
            }
            Self::Fedora => {
                let mut command = Command::new("rpm");
                command.args(["-q", "--qf", "%{NAME}\n"]);
                command
            }
        };
        let output = query.args(&packages).output()?;
        let stdout = String::from_utf8(output.stdout)?;
        let installed: HashSet<_> = stdout
            .lines()
            .filter_map(|line| match self {
                Self::Debian => line.strip_suffix("\tinstall ok installed"),
                Self::Fedora => Some(line),
            })
            .collect();
        if matches!(self, Self::Fedora)
            && !installed.contains("zlib-devel")
            && quiet_status(Command::new("rpm").args(["-q", "--whatprovides", "zlib-devel"]))
        {
            packages.retain(|package| *package != "zlib-devel");
        }
        packages.retain(|package| !installed.contains(package));
        if packages.is_empty() {
            return Ok(());
        }

        println!("Instalando paquetes del sistema: {}", packages.join(", "));
        let mut install = Command::new("sudo");
        match self {
            Self::Debian => {
                if update_needed {
                    update_apt()?;
                }
                install.args([
                    "--",
                    "env",
                    "DEBIAN_FRONTEND=noninteractive",
                    "apt-get",
                    "install",
                    "-y",
                ]);
            }
            Self::Fedora => {
                install.args(["--", "dnf", "install", "-y"]);
            }
        }
        install.args(packages);
        run_checked(install, "instalar los paquetes del sistema")
    }

    fn start_postgres(self, port: u16) -> Result {
        if pg_ready(port) {
            return Ok(());
        }
        match self {
            Self::Debian => {
                let mut clusters = Command::new("pg_lsclusters");
                clusters.arg("-h");
                let entries = checked_output(clusters, "identificar el clúster de PostgreSQL")?;
                let port = port.to_string();
                let mut entries = entries.lines().map(str::split_whitespace);
                let (major, name) = entries
                    .find_map(|mut columns| {
                        let (major, name, current_port) =
                            (columns.next()?, columns.next()?, columns.next()?);
                        (current_port == port).then_some((major, name))
                    })
                    .ok_or_else(|| {
                        format!("No hay un clúster de PostgreSQL configurado para el puerto {port}")
                    })?;
                let mut start = Command::new("sudo");
                start.args(["--", "pg_ctlcluster", major, name, "start"]);
                run_checked(start, "iniciar PostgreSQL")
            }
            Self::Fedora => {
                let service = || {
                    let mut command = Command::new("sudo");
                    command.args(["--", "systemctl", "start", "postgresql.service"]);
                    command
                };
                if run_checked(service(), "iniciar PostgreSQL").is_ok() {
                    return Ok(());
                }
                let mut init = Command::new("sudo");
                init.args(["--", "postgresql-setup", "--initdb"]);
                run_checked(init, "inicializar el clúster PostgreSQL de Fedora")?;
                run_checked(service(), "iniciar PostgreSQL")
            }
        }
    }
}

fn compatible_python(version: &str, max: u8) -> bool {
    version
        .strip_prefix("3.")
        .and_then(|rest| rest.split('.').next())
        .and_then(|minor| minor.parse().ok())
        .is_some_and(|minor| (10..=max).contains(&minor))
}

fn apt_python_candidate() -> Result<String> {
    let mut apt = Command::new("apt-cache");
    apt.env("LC_ALL", "C").args(["policy", "python3"]);
    checked_output(apt, "identificar el Python de la distribución")
}

fn debian_candidate(output: &str) -> Option<&str> {
    output
        .lines()
        .find_map(|line| line.trim().strip_prefix("Candidate: "))
}

fn update_apt() -> Result {
    let mut command = Command::new("sudo");
    command.args(["--", "apt-get", "update"]);
    run_checked(command, "actualizar los índices de APT")
}

fn pg_ready(port: u16) -> bool {
    quiet_status(
        Command::new("pg_isready")
            .env_remove("PGHOST")
            .env_remove("PGHOSTADDR")
            .env_remove("PGSERVICE")
            .args(["-t", "3", "-p"])
            .arg(port.to_string()),
    )
}

pub fn prepare(_: &Path, version: OdooVersion) -> Result<Dependencies> {
    let port = postgres_port()?;
    let username = checked_output(Command::new("whoami"), "obtener el usuario de Linux")?;
    let username = username.trim();
    if matches!(username, "" | "root" | "postgres") {
        return Err("Ejecuta odoo-dev desde tu cuenta de usuario. El instalador usará sudo para los pasos del sistema".into());
    }
    let distro = Distro::detect()?;
    distro.install_missing(version)?;

    let python = [
        "/usr/bin/python3.12",
        "/usr/bin/python3",
        "/usr/bin/python3.11",
        "/usr/bin/python3.13",
        "/usr/bin/python3.10",
    ]
    .iter()
    .find_map(|program| python_at(Path::new(program), &[], version))
    .ok_or("No se encontró una versión de Python compatible con venv y ensurepip")?;
    distro.start_postgres(port)?;
    if !pg_ready(port) {
        return Err(format!("PostgreSQL aún no acepta conexiones en el puerto {port}").into());
    }

    let postgres = Postgres {
        psql: PathBuf::from("psql"),
        user: username.to_owned(),
        host: None,
        port,
        password: None,
    };
    if !postgres.usable(version) {
        let mut create = Command::new("sudo");
        create
            .args([
                "-u",
                "postgres",
                "--",
                "psql",
                "-X",
                "-w",
                "-v",
                "ON_ERROR_STOP=1",
                "-d",
                "postgres",
                "-p",
            ])
            .arg(port.to_string())
            .arg("-v")
            .arg(format!("username={username}"));
        let sql = br"
SELECT format('CREATE ROLE %I WITH LOGIN CREATEDB NOCREATEROLE NOSUPERUSER', :'username')
WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = :'username') \gexec
SELECT format('ALTER ROLE %I CREATEDB', :'username')
FROM pg_roles WHERE rolname = :'username' AND rolcanlogin AND NOT rolcreatedb AND NOT rolsuper AND NOT rolcreaterole \gexec
";
        let attempt = run_with_input(create, "preparar el rol local de PostgreSQL", sql);
        if !postgres.usable(version) {
            if let Err(error) = attempt {
                eprintln!("{error}");
            }
            return Err(format!(
                "Comprueba que el rol {username} pueda conectarse por el socket local con LOGIN y CREATEDB, sin SUPERUSER ni CREATEROLE, y que PostgreSQL sea compatible con Odoo {version}"
            ).into());
        }
    }

    Ok(Dependencies {
        git: PathBuf::from("git"),
        python,
        postgres,
    })
}
