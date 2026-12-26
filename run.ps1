#!/usr/bin/env pwsh
# Lanzador local para Windows. Los APK y datos viven fuera del repositorio.
# Equivalente a run.sh (Ubuntu) adaptado a PowerShell, con las apps de
# Android 2.0 Eclair, 3/4 y 17 disponibles en el directorio padre.
$ErrorActionPreference = 'Continue'

$repo = $PSScriptRoot
$base = Split-Path -Parent $repo
Set-Location -LiteralPath $base

function Write-Usage {
    $lines = @(
        'ASTEROID - Android 2.x Compatibility Layer',
        'Uso: .\run.ps1                Escritorio de Android 17',
        '     .\run.ps1 eclair         Escritorio antiguo, con las apps de Android 2.0 Eclair',
        '     .\run.ps1 Minecraft      Minecraft 1.26.62.1 (Android 17)',
        '     .\run.ps1 <nombre>       APK individual (Eclair, 3/4 o Android 17)',
        '     .\run.ps1 --lista        APK disponibles',
        'Apps de Android 3/4: copia el APK en android-3-4-local\instaladas\',
        'Apps de Android 17: copia el APK en android-17-local\instaladas\',
        '  (si viene en partes, en una subcarpeta: base.apk y sus split_*.apk)',
        'Esc cierra la ventana; F2 bloquea la pantalla. Registro en la carpeta de datos de cada sesion.'
    )
    foreach ($line in $lines) { [Console]::Error.WriteLine($line) }
}

function Write-Fail([string]$message, [int]$code = 1) {
    [Console]::Error.WriteLine($message)
    exit $code
}

$appsDir = Join-Path $base 'android-2.0-local\apps'
$eclairDir = $appsDir
$classicDir = $appsDir
$froyoDir = $appsDir
$dir34 = Join-Path $base 'android-3-4-local'
$dir17 = Join-Path $base 'android-17-local'

# Busca un APK por nombre en todos los repositorios locales de APK.
function Find-Apk([string]$name) {
    if ($name -match '\.apk$') { $name = $name.Substring(0, $name.Length - 4) }
    if ($name -notmatch '^[A-Za-z0-9_.-]+$') { return $null }
    $candidates = @(
        @{ dir = $eclairDir; profile = '' },
        @{ dir = $classicDir; profile = '' },
        @{ dir = (Join-Path $dir34 'apps'); profile = '' },
        @{ dir = (Join-Path $dir34 'instaladas'); profile = '' },
        @{ dir = (Join-Path $dir17 'instaladas'); profile = 'Android17' }
    )
    foreach ($c in $candidates) {
        $file = Join-Path $c.dir "$name.apk"
        if (Test-Path -LiteralPath $file -PathType Leaf) {
            return @{ path = $file; profile = $c.profile }
        }
        $bundle = Join-Path $c.dir "$name\base.apk"
        if (Test-Path -LiteralPath $bundle -PathType Leaf) {
            return @{ path = $bundle; profile = $c.profile }
        }
    }
    return $null
}

if ($args.Count -gt 1) {
    Write-Usage
    exit 2
}
$arg = if ($args.Count -eq 1) { [string]$args[0] } else { '' }

switch ($arg) {
    { $_ -eq '--help' -or $_ -eq '-h' } {
        $old = [Console]::Out
        $sw = New-Object System.IO.StringWriter
        [Console]::SetOut($sw)
        try { Write-Usage } finally { [Console]::SetOut($old) }
        Write-Host ($sw.ToString() -replace "`r`n", "`n")
        exit 0
    }
    '--lista' {
        $names = New-Object 'System.Collections.Generic.SortedSet[string]'
        foreach ($d in @($eclairDir, $classicDir, $froyoDir,
                         (Join-Path $dir34 'apps'), (Join-Path $dir34 'instaladas'),
                         (Join-Path $dir17 'instaladas'))) {
            if (Test-Path -LiteralPath $d -PathType Container) {
                Get-ChildItem -LiteralPath $d -Filter '*.apk' -File | ForEach-Object { [void]$names.Add($_.BaseName) }
            }
        }
        if (Test-Path -LiteralPath (Join-Path $dir17 'instaladas') -PathType Container) {
            Get-ChildItem -LiteralPath (Join-Path $dir17 'instaladas') -Filter 'base.apk' -File -Recurse |
                ForEach-Object { [void]$names.Add($_.Directory.Name) }
        }
        foreach ($n in $names) { Write-Host $n }
        exit 0
    }
    { $_ -eq '' -or $_ -eq 'eclair' -or $_ -eq '--froyo' -or $_ -eq 'Minecraft' } { }
    default {
        if (-not (Find-Apk $arg)) {
            Write-Fail 'APK desconocido. Consulta .\run.ps1 --lista' 2
        }
    }
}

# Los APK del SDK y el Market del usuario viven fuera del arbol de fuentes.
# El Market solo se descarga la primera vez y nunca se reemplaza al lanzar.
$market = Join-Path $base 'android-2.0-local\market\market.apk'
$marketUrl = 'https://github.com/rdr-retro/Android-Market-2-Engine/raw/refs/heads/main/market.apk'
$marketSha = 'ac55fc799151862eca981023e06dece67f96ea15225b9f3f4ac698f43030e8d9'

function Test-Market {
    if (-not (Test-Path -LiteralPath $market -PathType Leaf)) {
        $marketDir = Split-Path -Parent $market
        New-Item -ItemType Directory -Force -Path $marketDir | Out-Null
        $tmp = "$market.$([guid]::NewGuid().ToString('N')).tmp"
        try {
            & curl.exe -fsSL --proto '=https' --proto-redir '=https' --max-time 10 "$marketUrl" -o "$tmp"
            if ($LASTEXITCODE -ne 0) { return $false }
            $sha = (Get-FileHash -LiteralPath $tmp -Algorithm SHA256).Hash.ToLowerInvariant()
            if ($sha -ne $marketSha) { return $false }
            Move-Item -LiteralPath $tmp -Destination $market -Force
        } catch {
            Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue
            return $false
        }
    }
    return ((Get-FileHash -LiteralPath $market -Algorithm SHA256).Hash.ToLowerInvariant() -eq $marketSha)
}

function Add-Apk([string]$file) {
    if ((Test-Path -LiteralPath $file -PathType Leaf) -and ((Get-Item -LiteralPath $file).Length -gt 0)) {
        $install.Add($file)
        return $true
    }
    return $false
}

$install = New-Object 'System.Collections.Generic.List[string]'
$size = '720x1280'
$extra = New-Object 'System.Collections.Generic.List[string]'

if ($arg -eq '' -or $arg -eq 'eclair' -or $arg -eq '--froyo') {
    # Los escritorios comparten tarjeta SD y datos; cada app guarda los
    # suyos en el espacio de su version de Android.
    $state = Join-Path $base 'android-2.0-local\escritorio-eclair'
    $apk = Join-Path $repo 'crates\apk\assets\inicio.apk'
    $classic = @()
    $sourceDir = $eclairDir
    if ($arg -eq 'eclair') {
        $apk = Join-Path $eclairDir 'Launcher.apk'
        $classic = @('Calculator', 'Settings', 'Music', 'AlarmClock', 'Browser', 'Contacts', 'Camera', 'Mms')
    } elseif ($arg -eq '--froyo') {
        $state = Join-Path $base 'froyo-local'
        $apk = Join-Path $froyoDir 'Launcher2.apk'
        $sourceDir = $froyoDir
        $classic = @('Calculator', 'Settings', 'Music', 'AlarmClock', 'Browser', 'Contacts', 'Camera', 'Mms')
    } else {
        $classic = @('Calculator', 'Settings', 'Music', 'AlarmClock', 'Browser', 'Contacts', 'Camera', 'Mms')
    }
    $storage = Join-Path $base 'froyo-local\sdcard'
    foreach ($name in $classic) {
        if (-not (Add-Apk (Join-Path $sourceDir "$name.apk"))) {
            [Console]::Error.WriteLine("Falta $name.apk en $sourceDir")
        }
    }
    # Instalador de paquetes original de Android 2.0: recibe el APK
    # que descarga Market 2 (ACTION_VIEW application/vnd.android.package-archive).
    if (-not (Add-Apk (Join-Path $sourceDir 'PackageInstaller.apk'))) {
        [Console]::Error.WriteLine('Falta PackageInstaller.apk')
    }
    # Apps de Android 3/4 (perfil automatico por minSdk/targetSdk).
    foreach ($d in @((Join-Path $dir34 'apps'), (Join-Path $dir34 'instaladas'))) {
        if (Test-Path -LiteralPath $d -PathType Container) {
            Get-ChildItem -LiteralPath $d -Filter '*.apk' -File | ForEach-Object { [void](Add-Apk $_.FullName) }
        }
    }
    # Apps de Android 17 (perfil Android17, SystemUI 17).
    # Las que vienen en varias partes (App Bundle) van en su propia carpeta:
    # base.apk y, al lado, sus split_*.apk.
    $instaladas = Join-Path $dir17 'instaladas'
    if (Test-Path -LiteralPath $instaladas -PathType Container) {
        Get-ChildItem -LiteralPath $instaladas -Filter '*.apk' -File | ForEach-Object { [void](Add-Apk $_.FullName) }
        Get-ChildItem -LiteralPath $instaladas -Filter 'base.apk' -File -Recurse | ForEach-Object { [void](Add-Apk $_.FullName) }
    }
    # Motor web del sistema (WebView de Android 17) y nuestro navegador.
    $engine = Join-Path $dir17 'webview-xperia\base.apk'
    if (-not (Add-Apk $engine)) {
        [Console]::Error.WriteLine("Sin motor web: falta $engine")
    } else {
        [void](Add-Apk (Join-Path $repo 'crates\apk\assets\navegador.apk'))
    }
    if (Test-Market) {
        $install.Add($market)
    } else {
        [Console]::Error.WriteLine('Market 2 no se pudo descargar o verificar. Se abrira el escritorio sin la tienda.')
    }
} elseif ($arg -eq 'Minecraft') {
    $state = Join-Path $dir17 'ventana\Minecraft'
    $apk = Join-Path $dir17 'instaladas\Minecraft.apk'
    $storage = Join-Path $state 'sdcard'
    $extra.Add('--profile')
    $extra.Add('Android17')
    $size = '1280x720'
} else {
    $found = Find-Apk $arg
    $apk = $found.path
    if ($found.profile) {
        $extra.Add('--profile')
        $extra.Add($found.profile)
    }
    $state = Join-Path $base "android-2.0-local\ventana\$arg"
    $apkName = [System.IO.Path]::GetFileNameWithoutExtension($apk)
    if ($apkName -eq 'base') { $apkName = Split-Path -Leaf (Split-Path -Parent $apk) }
    if ($found.profile -eq 'Android17') {
        $state = Join-Path $dir17 "ventana\$apkName"
    }
    $storage = Join-Path $state 'sdcard'
}

if (-not (Test-Path -LiteralPath $apk -PathType Leaf)) {
    Write-Fail "Falta $apk"
}
$data = Join-Path $state 'data'
New-Item -ItemType Directory -Force -Path $data, $storage | Out-Null

Set-Location -LiteralPath $repo
$bin = Join-Path $repo 'target\release\apk-run.exe'
if (-not (Test-Path -LiteralPath $bin -PathType Leaf)) {
    $cargo = Get-Command cargo -ErrorAction SilentlyContinue
    if (-not $cargo) {
        $cargoPath = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
        if (-not (Test-Path -LiteralPath $cargoPath -PathType Leaf)) {
            Write-Fail "Falta apk-run y no encuentro Cargo en $cargoPath ni en PATH."
        }
        $env:PATH = "$(Split-Path -Parent $cargoPath);$env:PATH"
    }
    $env:CARGO_PROFILE_RELEASE_LTO = 'false'
    $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'
    $env:CARGO_PROFILE_RELEASE_PANIC = 'unwind'
    & cargo build --release -p asteroid-apk --bin apk-run
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

$log = Join-Path $state 'ventana.log'
Write-Host "ASTEROID - Abriendo $(Split-Path -Leaf $apk) - Esc para salir - F2 bloquea - Registro en $log"
$runArgs = New-Object 'System.Collections.Generic.List[string]'
$runArgs.Add($apk)
foreach ($p in $install) {
    $runArgs.Add('--install')
    $runArgs.Add($p)
}
foreach ($p in @('--nav', '--size', $size, '--density', '2.0')) { $runArgs.Add($p) }
foreach ($p in $extra) { $runArgs.Add($p) }
foreach ($p in @('--data-dir', $data, '--storage-dir', $storage, '--window')) { $runArgs.Add($p) }

# -RedirectStandard* evita que PowerShell 5.1 formatee la salida nativa.
# --bridge (sockets Unix) no esta disponible en Windows.
$logErr = Join-Path $state 'ventana.err'
$quoted = @($runArgs | ForEach-Object { '"' + $_.Replace('"', '\"') + '"' }) -join ' '
$proc = Start-Process -FilePath $bin -ArgumentList $quoted -NoNewWindow -Wait -PassThru `
    -RedirectStandardOutput $log -RedirectStandardError $logErr
$code = $proc.ExitCode
if ($code -ne 0) {
    foreach ($f in @($log, $logErr)) {
        if (Test-Path -LiteralPath $f -PathType Leaf) {
            Get-Content -LiteralPath $f -Tail 8 | ForEach-Object { [Console]::Error.WriteLine($_) }
        }
    }
}
exit $code
