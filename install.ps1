param(
    [switch]$Run,
    [switch]$KeepTarget
)

$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if ((Test-Path $cargoBin) -and ($env:PATH -notlike "*$cargoBin*")) {
    $env:PATH = "$cargoBin;$env:PATH"
}

Write-Host "Academia Rust - Instalador Nativo (Windows)" -ForegroundColor Cyan
Write-Host "--------------------------------------------------"

try {
    $cpuName = (Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name).Trim()
} catch {
    $cpuName = $env:PROCESSOR_IDENTIFIER
}
Write-Host "Processador: $cpuName"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue) -or -not (Get-Command rustc -ErrorAction SilentlyContinue)) {
    Write-Host ""
    Write-Host "Rust (cargo/rustc) nao encontrado nesta maquina." -ForegroundColor Yellow
    Write-Host "Instale em https://rustup.rs (ou rode: winget install Rustlang.Rustup) e execute .\install.ps1 novamente."
    exit 1
}

Write-Host "Toolchain:   $(rustc --version)"
Write-Host ""
Write-Host "Compilando curso-rust.exe otimizado para este processador..."

$previousRustFlags = $env:RUSTFLAGS
try {
    $env:RUSTFLAGS = "-C target-cpu=native"
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "Falha com target-cpu=native" }
} catch {
    Write-Host "Compilacao com target-cpu=native falhou; tentando com alvo padrao..." -ForegroundColor Yellow
    if ($null -eq $previousRustFlags) {
        Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
    } else {
        $env:RUSTFLAGS = $previousRustFlags
    }
    cargo build --release
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    if ($null -eq $previousRustFlags) {
        Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
    } else {
        $env:RUSTFLAGS = $previousRustFlags
    }
}

Copy-Item -Force "target\release\curso-rust.exe" ".\curso-rust.exe"

Write-Host "Validando o binario gerado..."
& .\curso-rust.exe --ajuda | Out-Null
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

if (-not $KeepTarget) {
    Remove-Item -Recurse -Force "target"
}

Write-Host ""
Write-Host "Instalacao concluida com sucesso!" -ForegroundColor Green
Write-Host "Para iniciar o curso, execute:"
Write-Host "  .\curso-rust.exe"

if ($Run) {
    & .\curso-rust.exe
}
