use std::{
    collections::HashMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use crate::dependencies::{Result, lock_file};

pub type Config = HashMap<String, String>;

pub fn config_path() -> Result<PathBuf> {
    Ok(dirs::config_dir()
        .ok_or("No se encontró la carpeta de configuración")?
        .join("odoo-dev/odoo-dev-config.json"))
}

pub fn read_config(path: &Path) -> Result<Config> {
    match fs::read(path) {
        Ok(data) => Ok(serde_json::from_slice(&data)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Config::new()),
        Err(error) => Err(error.into()),
    }
}

pub fn canonical_path(path: &Path) -> io::Result<PathBuf> {
    let path = path.canonicalize()?;
    #[cfg(windows)]
    let path = windows_tool_path(path);
    Ok(path)
}

#[cfg(windows)]
fn windows_tool_path(path: PathBuf) -> PathBuf {
    use std::{
        ffi::OsString,
        path::{Component, Prefix},
    };

    let mut components = path.components();
    let Some(Component::Prefix(prefix)) = components.next() else {
        return path;
    };
    let mut normal = match prefix.kind() {
        Prefix::VerbatimDisk(drive) => PathBuf::from(format!("{}:\\", char::from(drive))),
        Prefix::VerbatimUNC(server, share) => {
            let mut prefix = OsString::from(r"\\");
            prefix.push(server);
            prefix.push(r"\");
            prefix.push(share);
            PathBuf::from(prefix)
        }
        _ => return path,
    };
    if matches!(components.clone().next(), Some(Component::RootDir)) {
        components.next();
    }
    normal.extend(components);
    normal
}

pub fn venv_python(odoo_dir: &Path) -> PathBuf {
    odoo_dir.join(if cfg!(windows) {
        ".venv/Scripts/python.exe"
    } else {
        ".venv/bin/python"
    })
}

pub fn write_atomic(path: &Path, data: &[u8]) -> io::Result<()> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other("Falta el nombre del archivo"))?;
    let temp = path.with_file_name(format!(".{}.odoo-dev-tmp", name.to_string_lossy()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&temp)?;
    file.write_all(data)?;
    drop(file);
    fs::rename(temp, path)
}

pub fn set_defaults(
    path: &Path,
    odoo_dir: &Path,
    conf: &Path,
    db: &str,
    modulo: &str,
    custom_addons: &Path,
) -> Result {
    let parent = path.parent().ok_or("Falta la carpeta de configuración")?;
    fs::create_dir_all(parent)?;
    let _lock = lock_file(&parent.join("defaults.lock"))
        .map_err(|error| format!("No se pudo reservar la configuración de odoo-dev: {error}"))?;
    let mut content = read_config(path)?;
    let odoo_dir = canonical_path(odoo_dir)?;
    let conf = canonical_path(conf)?;
    let custom_addons = canonical_path(custom_addons)?;
    let venv = venv_python(&odoo_dir);
    let odoo_bin = odoo_dir.join("odoo-bin");

    for (key, value) in [
        ("odoo-dir", &odoo_dir),
        ("config", &conf),
        ("venv", &venv),
        ("odoo-bin", &odoo_bin),
        ("custom-addons", &custom_addons),
    ] {
        content.insert(key.into(), value.to_string_lossy().into_owned());
    }
    content.insert("database".into(), db.into());
    content.insert("modulo".into(), modulo.into());
    write_atomic(path, &serde_json::to_vec_pretty(&content)?)?;
    Ok(())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn converts_canonical_paths_for_external_windows_tools() {
        for (canonical, expected) in [
            (r"\\?\C:\Prueba de ruta\odoo", r"C:\Prueba de ruta\odoo"),
            (
                r"\\?\UNC\servidor\proyectos\Odoo",
                r"\\servidor\proyectos\Odoo",
            ),
        ] {
            assert_eq!(
                windows_tool_path(PathBuf::from(canonical)),
                Path::new(expected)
            );
        }
    }
}
