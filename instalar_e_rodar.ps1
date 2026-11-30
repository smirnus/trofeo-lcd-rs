$ErrorActionPreference = 'Stop'
# Resolve the project directory from this script itself. This avoids passing a
# trailing-backslash path from CMD/PowerShell, which caused GetFullPath to fail.
$ProjectDir = [System.IO.Path]::GetFullPath((Split-Path -Parent $PSCommandPath))
Set-Location -LiteralPath $ProjectDir
$LogPath = Join-Path $ProjectDir 'compilacao.log'
$ErrPath = Join-Path $ProjectDir 'erro.txt'
$RuntimeLog = Join-Path $ProjectDir 'trofeo_lcd_runtime.log'

function Write-Step([string]$Message) { Write-Output "[$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')] $Message" }
function Invoke-Cmd([string]$CommandLine, [string]$FailureMessage) {
    # Capture stdout/stderr inside cmd.exe. This avoids PowerShell treating
    # normal compiler stderr progress lines as terminating NativeCommandError.
    $capturePath = Join-Path $ProjectDir 'comando_temp.log'
    Write-Step "Executando: $CommandLine"
    Add-Content -LiteralPath $LogPath -Value "[$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')] $CommandLine" -Encoding UTF8
    Remove-Item -LiteralPath $capturePath -Force -ErrorAction SilentlyContinue
    $quotedCapture = '"' + $capturePath + '"'
    $wrappedCommand = $CommandLine + ' > ' + $quotedCapture + ' 2>&1'
    & $env:ComSpec /d /s /c $wrappedCommand
    $code = $LASTEXITCODE
    if (Test-Path -LiteralPath $capturePath) {
        Get-Content -LiteralPath $capturePath | ForEach-Object {
            Write-Output $_
            Add-Content -LiteralPath $LogPath -Value $_ -Encoding UTF8
        }
        Remove-Item -LiteralPath $capturePath -Force -ErrorAction SilentlyContinue
    }
    Add-Content -LiteralPath $LogPath -Value "[$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')] Exit code: $code" -Encoding UTF8
    if ($code -ne 0) { throw "$FailureMessage Codigo de saida: $code. Comando: $CommandLine" }
}

try {
    Remove-Item -LiteralPath $LogPath,$ErrPath -Force -ErrorAction SilentlyContinue
    Write-Step "Pasta resolvida: $ProjectDir"
    if (-not (Test-Path -LiteralPath (Join-Path $ProjectDir 'Cargo.toml'))) { throw 'Cargo.toml nao encontrado na pasta principal do projeto.' }

    $cargo = Get-Command cargo.exe -ErrorAction SilentlyContinue
    if (-not $cargo) {
        Write-Step 'Rust/Cargo nao encontrado. Verificando winget.'
        if (-not (Get-Command winget.exe -ErrorAction SilentlyContinue)) { throw 'Rust/Cargo nao esta instalado e winget nao foi encontrado. Instale Rustup e tente novamente.' }
        Invoke-Cmd 'winget install --id Rustlang.Rustup -e --silent --accept-package-agreements --accept-source-agreements' 'Falha ao instalar Rust via winget.'
        $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
        if (Test-Path -LiteralPath $cargoBin) { $env:PATH = "$cargoBin;$env:PATH" }
        $cargo = Get-Command cargo.exe -ErrorAction SilentlyContinue
        if (-not $cargo) { throw 'Rust foi instalado, mas cargo.exe nao esta disponivel. Reinicie o Windows e execute novamente.' }
    }
    $env:PATH = "$(Split-Path -Parent $cargo.Source);$env:PATH"
    $env:RUST_BACKTRACE = '1'; $env:CARGO_TERM_COLOR = 'never'
    Write-Step "Cargo encontrado: $($cargo.Source)"
    Invoke-Cmd 'rustc --version' 'Nao foi possivel executar rustc.'
    Invoke-Cmd 'cargo --version' 'Nao foi possivel executar cargo.'

    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    $vsPath = $null
    if (Test-Path -LiteralPath $vswhere) { $vsPath = (& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null | Select-Object -First 1) }
    if (-not $vsPath) {
        Write-Step 'Visual Studio C++ Build Tools nao encontrados.'
        if (-not (Get-Command winget.exe -ErrorAction SilentlyContinue)) { throw 'Instale Visual Studio 2022 Build Tools com Desenvolvimento para desktop com C++.' }
        Invoke-Cmd 'winget install --id Microsoft.VisualStudio.2022.BuildTools -e --silent --accept-package-agreements --accept-source-agreements --override "--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"' 'Falha ao instalar Visual Studio C++ Build Tools.'
        if (Test-Path -LiteralPath $vswhere) { $vsPath = (& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null | Select-Object -First 1) }
    }
    if (-not $vsPath) { throw 'Nao foi possivel localizar Visual Studio C++ Build Tools. Instale o workload Desenvolvimento para desktop com C++.' }
    $vsDevCmd = Join-Path $vsPath 'Common7\Tools\VsDevCmd.bat'
    if (-not (Test-Path -LiteralPath $vsDevCmd)) { throw "VsDevCmd.bat nao encontrado: $vsDevCmd" }

    Write-Step 'Compilando executaveis em modo release. A primeira compilacao pode demorar.'
    $buildCommand = 'call "' + $vsDevCmd + '" -arch=x64 -host_arch=x64 >nul && cargo build --release --bins'
    Invoke-Cmd $buildCommand 'A compilacao Rust falhou. Consulte compilacao.log.'

    $exe = Join-Path $ProjectDir 'target\release\trofeo_lcd.exe'
    if (-not (Test-Path -LiteralPath $exe)) { throw "Executavel esperado nao encontrado: $exe" }
    Write-Step "Compilacao concluida: $exe"
    $RuntimeErrorLog = Join-Path $ProjectDir 'trofeo_lcd_runtime_error.log'
    Remove-Item -LiteralPath $RuntimeLog,$RuntimeErrorLog -Force -ErrorAction SilentlyContinue
    Write-Step 'Iniciando Trofeo LCD.'
    $process = Start-Process -FilePath $exe -WorkingDirectory $ProjectDir -RedirectStandardOutput $RuntimeLog -RedirectStandardError $RuntimeErrorLog -PassThru
    Start-Sleep -Seconds 3
    if ($process.HasExited) { throw "Trofeo LCD encerrou ao iniciar. Codigo: $($process.ExitCode). Consulte os logs runtime." }
    Write-Step "Trofeo LCD iniciado. PID: $($process.Id)"
    exit 0
}
catch {
    $details = ($_ | Out-String)
    Write-Output 'FALHA:'; Write-Output $details
    $diagnostic = @('TROFEO LCD 2.30 - PERFORMANCE CONTROL - DIAGNOSTICO DE FALHA', "Data: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')", "Pasta: $ProjectDir", '', 'ERRO EXATO:', $details, '', 'ULTIMAS LINHAS DO LOG DE EXECUCAO:', $(if (Test-Path -LiteralPath $RuntimeLog) { Get-Content -LiteralPath $RuntimeLog -Tail 100 | Out-String } else { 'Sem log de execucao.' }), $(if (Test-Path -LiteralPath (Join-Path $ProjectDir 'trofeo_lcd_runtime_error.log')) { Get-Content -LiteralPath (Join-Path $ProjectDir 'trofeo_lcd_runtime_error.log') -Tail 100 | Out-String } else { '' })) -join [Environment]::NewLine
    Set-Content -LiteralPath $ErrPath -Value $diagnostic -Encoding UTF8
    Write-Output "Diagnostico salvo em: $ErrPath"
    exit 1
}
