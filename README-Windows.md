# Asteroid Rust para Windows

Portabilidad a Windows del lanzador `run.sh` (Ubuntu) y de la compilacion de
`apk-run` (VM Dalvik + framework Android 2.x/17 en Rust), basada en la version
v96 del repositorio original.

## Cambios respecto al repositorio original

- `run.ps1`: traduccion de `run.sh` v96 a PowerShell (funciona en Windows
  PowerShell 5.1 y PowerShell 7). Soporta `.\run.ps1` (escritorio de Android 17),
  `.\run.ps1 eclair`, `.\run.ps1 Minecraft`, `.\run.ps1 Calculator`, `--lista` y
  `--help`. Instala las apps clasicas, `PackageInstaller.apk`, las APK de
  `android-3-4-local\instaladas` y `android-17-local\instaladas`, el motor web y
  `market.apk` (descargado y verificado por SHA-256 la primera vez). Compila
  `apk-run.exe` si no existe y guarda el registro de cada sesion en
  `ventana.log` / `ventana.err`.
- `crates/vm/src/win.rs`: compatibilidad con Windows para el codigo escrito
  contra `std::os::fd` / `std::os::unix` y las llamadas POSIX de los perfiles de
  Android 17 (`AsRawFd`/`FromRawFd`/`IntoRawFd` sobre descriptores CRT y
  `SOCKET` de WinSock, `MetadataExt`, `PermissionsExt`, `OpenOptionsExt`,
  `FileExt::read_exact_at`, `poll` sobre `WSAPoll`, `socketpair`, `pipe2`,
  `fcntl`, zona horaria con `GetTimeZoneInformation`).
- `crates/vm/src/native/windows.rs`: sustituto del modulo `native` (cargador
  ELF/bionic y traductor ARM64 de Linux) para que el VM completo compile en
  Windows. Las apps de Android 2.x del lanzador no usan esas rutas.
- `crates/vm/src/natives.rs`: `java.io.File` y
  `BitmapFactory.decodeFileDescriptor` mapean permisos al atributo de solo
  lectura y descriptores CRT a `HANDLE` mediante `_get_osfhandle`.
- `crates/vm/Cargo.toml`: `asteroid-arm` restringido a
  `cfg(all(target_os = "linux", target_arch = "x86_64"))`.
- `crates/bridge/src/win.rs` y `crates/bridge/src/lib.rs`: el puente original
  usa sockets Unix `/dev/ttyGS0` y USB gadget de Linux; en Windows se mantiene
  la API para compilar y `run.ps1` no pasa `--bridge`.
- Ajustes condicionales (`#[cfg(unix)]` / `#[cfg(windows)]`) en
  `lib.rs`, `android.rs`, `apksig.rs`, `accounts17.rs`, `crypto.rs`, `nio17.rs`,
  `fd17.rs`, `sockets.rs`, `tls17.rs`, `localtime.rs` y `touch17.rs`.
- `crates/vm/assets/`: binarios incluidos en el repo para los `include_bytes!`
  de `gui.rs` (fuentes `DroidSans*.ttf`, iconos de la barra de estado y
  `default_wallpaper.png`), obtenidos del SDK oficial de Android 2.2 y AOSP.
- `.gitignore`: no excluye esos assets en el repositorio Windows.

## Limitaciones en Windows

- No se ejecuta codigo nativo ARM/ELF de las apps (solo bytecode Dalvik y
  framework); `mod native` queda desactivado.
- `--bridge` (sockets Unix) no esta disponible.

## Como usarlo

1. Instalar Rust (https://rustup.rs) con el toolchain estable de Windows (MSVC).
2. Colocar los APK y datos fuera del repositorio, en el directorio padre:

   ```
   <padre>\android-2.0-local\apps\*.apk          (Launcher.apk, Calculator, PackageInstaller.apk, ...)
   <padre>\android-2.0-local\market\market.apk   (lo descarga run.ps1 la primera vez)
   <padre>\android-2.0-local\escritorio-eclair\  (estado del escritorio)
   <padre>\froyo-local\sdcard\                   (almacenamiento compartido)
   <padre>\android-3-4-local\instaladas\*.apk
   <padre>\android-17-local\instaladas\*.apk
   <padre>\android-17-local\webview-xperia\base.apk
   ```

   Los APK de Android 2.0/2.2 del SDK se pueden obtener del `system.img`
   incluido en el SDK oficial `android-2.2_r03-linux.zip` (`/system/app/*.apk`).
3. Ejecutar desde la carpeta del repositorio:

   ```powershell
   powershell -ExecutionPolicy Bypass -File .\run.ps1 --lista
   powershell -ExecutionPolicy Bypass -File .\run.ps1 Calculator
   powershell -ExecutionPolicy Bypass -File .\run.ps1 eclair
   powershell -ExecutionPolicy Bypass -File .\run.ps1
   ```

   Esc cierra la ventana, F2 bloquea la pantalla. Si `apk-run.exe` no existe,
   `run.ps1` lo compila con
   `cargo build --release -p asteroid-apk --bin apk-run` (LTO desactivado).

## Verificado en Windows 11

- `cargo build --release -p asteroid-apk --bin apk-run` -> OK.
- `.\run.ps1 Calculator` -> infla el layout real de Calculator (46 vistas) y
  completa el ciclo de vida sin excepciones.
- `.\run.ps1` -> escritorio de Android 17 con `inicio.apk`, `bloqueo.apk`,
  `PackageInstaller.apk` y `market.apk` (icono real de la tienda), sin
  excepciones.
- `.\run.ps1 eclair` -> Launcher de Android 2.0 Eclair con widgets y apps
  clasicas, sin excepciones.
