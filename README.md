# odoo-dev

CLI en Rust para preparar un entorno local de Odoo y desarrollar módulos. Instala Odoo desde el código fuente, configura PostgreSQL y reúne los comandos que se usan al crear, instalar, actualizar y probar módulos.

## Instalación de la CLI

Ejecuta estos comandos desde la raíz del repositorio, con Rust y Cargo instalados.

```sh
cargo install --path . --locked
odoo-dev --version
```

Para compilar sin instalar el ejecutable en el PATH, usa `cargo build --release --locked`. El binario queda en `target/release/odoo-dev` en Linux y en `target/release/odoo-dev.exe` en Windows.

## Arranque rápido

Desde el directorio en el que quieres preparar el entorno:

```sh
odoo-dev fresh-install --path . --version 19.0 --port 8069
```

El comando prepara las dependencias del sistema, descarga Odoo, instala sus paquetes Python en `.venv`, inicializa la base y arranca el servidor en segundo plano. Al terminar, muestra la URL, la base de datos y la ruta de `odoo.log`. Con el puerto del ejemplo, abre [Odoo en localhost](http://127.0.0.1:8069/web/login) desde el mismo equipo.

Los archivos de la instancia quedan en `odoo-dev-fresh/`, con el código de Odoo, `custom-addons/`, `filestore/` y `odoo.conf`. Si una instalación se interrumpe, repite el comando con la misma carpeta y versión para reutilizar lo que ya se preparó. Usa `odoo-dev start` para arrancar en primer plano una instancia configurada cuyo puerto web esté libre.

### Dependencias

Puedes preparar el equipo antes de instalar Odoo:

```sh
odoo-dev install-depencies --version 19.0
```

`install-dependencies` es un alias del mismo comando. `fresh-install` ya ejecuta esa preparación.

- **Linux (Ubuntu, Debian y Fedora).** Ejecuta la CLI con una cuenta normal que tenga acceso a `sudo`. La CLI usa APT o DNF según la distribución y configura un rol local de PostgreSQL con permiso para crear bases de datos.
- **Windows.** Ten disponible WinGet mediante App Installer. La CLI detecta Git, Python, Visual C++ y PostgreSQL e instala los componentes que falten. Los instaladores pueden pedir autorización de administrador. Para crear el rol de desarrollo, la CLI usa las credenciales del administrador local de PostgreSQL disponibles en `pgpass.conf` o en el archivo indicado por `PGPASSFILE`. En una terminal interactiva solicita la contraseña si hace falta.

`--port` indica el puerto **web de Odoo**. Para usar una instalación de **PostgreSQL** que escuche en otro puerto, define `ODOO_DEV_PGPORT` antes de ejecutar los comandos de instalación. El valor predeterminado de PostgreSQL es `5432`.

## Crear y probar un módulo

```sh
odoo-dev scaffold
odoo-dev set-defaults
odoo-dev install
odoo-dev update
odoo-dev test
```

`scaffold` solicita el nombre técnico del módulo. En `set-defaults`, indica las rutas del repositorio de Odoo, el archivo `odoo.conf` y la carpeta de módulos personalizados, junto con el nombre de la base y del módulo. También puedes usar `set-defaults` para registrar un entorno existente. La CLI espera encontrar `.venv` dentro del repositorio de Odoo.

| Comando | Qué hace |
| --- | --- |
| `fresh-install` | Instala Odoo desde el código fuente y deja el servidor en ejecución. |
| `install-depencies` | Instala las dependencias del sistema y prepara PostgreSQL. |
| `set-defaults` | Guarda las rutas, la base de datos y el módulo activo. |
| `scaffold` | Genera la estructura de un módulo en la carpeta de módulos personalizados. |
| `start` | Ejecuta Odoo en primer plano con la configuración guardada. |
| `create-db` | Crea e inicializa la base de datos cuyo nombre indiques. |
| `install` | Instala el módulo seleccionado en la base configurada. |
| `update` | Actualiza el módulo seleccionado tras cambiar su código o sus datos. |
| `test` | Actualiza el módulo y ejecuta las pruebas de Odoo. Devuelve un código distinto de cero si fallan. |
| `shell` | Abre la consola de Odoo usando la base configurada. |
| `completions` | Genera el autocompletado para Bash, Zsh, Fish o PowerShell. Imprime la ubicación del archivo generado. |

Consulta las opciones de cada comando con `odoo-dev help <comando>`. En PowerShell, `completions` también imprime cómo cargar el script. En Zsh, si tu configuración no carga esa carpeta automáticamente, añade al `fpath` el directorio que contiene el archivo generado antes de llamar a `compinit`.

## Compatibilidad y comprobaciones

La instalación automática admite las ramas **17.0, 18.0 y 19.0**. La instalación completa de **Odoo 19.0** se verificó en Ubuntu 24.04, Fedora 45 y Windows 11. En Fedora 45 y Windows 11 también se probaron los comandos auxiliares. Para las ramas 17.0 y 18.0 se comprobó la aceptación de la versión en la CLI.

Para comprobar cambios en el código Rust:

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```
