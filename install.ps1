# Torvon Scan installer for Windows.
#   irm https://raw.githubusercontent.com/TorvonHQ/torvon/main/install.ps1 | iex
# TORVON_VERSION       release tag such as v0.1.0 (default: latest)
# TORVON_INSTALL_DIR   where to put the binary (default: %LOCALAPPDATA%\Programs\torvon)
# TORVON_NO_PATH=1     do not change the user PATH

# Everything runs from one function, so a download cut in the middle executes nothing.
function Install-TorvonScan {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'   # the progress bar makes PowerShell 5.1 downloads slow
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $releases = 'https://github.com/TorvonHQ/torvon/releases'
    $asset = 'torvon-x86_64-pc-windows-msvc.zip'

    $arch = $env:PROCESSOR_ARCHITECTURE
    if ($env:PROCESSOR_ARCHITEW6432) { $arch = $env:PROCESSOR_ARCHITEW6432 }
    if ($arch -eq 'ARM64') { Write-Warning 'No ARM64 build; installing the x64 one, which runs under emulation.' }
    elseif ($arch -ne 'AMD64') { throw "Unsupported architecture: $arch" }

    $version = $env:TORVON_VERSION
    if (-not $version) { $base = "$releases/latest/download" }
    elseif ($version -match '^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?\z') { $base = "$releases/download/$version" }
    else { throw 'TORVON_VERSION must look like v0.1.0' }

    $dir = $env:TORVON_INSTALL_DIR
    if (-not $dir) { $dir = Join-Path $env:LOCALAPPDATA 'Programs\torvon' }
    # The folder goes into the user PATH: it must be one full path, with nothing to expand.
    if ($dir -match '[;%]' -or $dir -notmatch '^([A-Za-z]:[\\/]|\\\\)') {
        throw 'TORVON_INSTALL_DIR must be a full path without ; or %'
    }

    $tmp = Join-Path ([IO.Path]::GetTempPath()) ('torvon-' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $tmp | Out-Null
    try {
        foreach ($file in $asset, 'SHA256SUMS') {
            Invoke-WebRequest -UseBasicParsing -Uri "$base/$file" -OutFile (Join-Path $tmp $file)
        }
        $line = Get-Content (Join-Path $tmp 'SHA256SUMS') |
            Where-Object { $_ -match "^[0-9a-f]{64} [ *]$([regex]::Escape($asset))$" } |
            Select-Object -First 1
        if (-not $line) { throw "SHA256SUMS has no entry for $asset" }
        $actual = (Get-FileHash -Algorithm SHA256 -Path (Join-Path $tmp $asset)).Hash
        if ($line.Substring(0, 64) -ne $actual) { throw 'Checksum mismatch; nothing was installed.' }

        Expand-Archive -Path (Join-Path $tmp $asset) -DestinationPath (Join-Path $tmp 'out')
        # Tried before it replaces the installed one.
        $new = Join-Path $tmp 'out\torvon.exe'
        $reported = & $new --version
        if ($LASTEXITCODE -ne 0) { throw 'The downloaded binary does not run; nothing was changed.' }
        New-Item -ItemType Directory -Force -Path $dir | Out-Null
        Copy-Item $new (Join-Path $dir 'torvon.exe') -Force
    }
    finally {
        Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
    }

    if ($env:TORVON_NO_PATH -ne '1') { Add-TorvonToPath $dir }
    Write-Host "Installed $reported in $dir"
}

# Edits the registry value directly, so that %VARIABLES% already in the user PATH stay as written.
function Add-TorvonToPath($dir) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
    try {
        $current = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
        $parts = @($current -split ';' | Where-Object { $_ })
        if ($parts -notcontains $dir) {
            $key.SetValue('Path', (($parts + $dir) -join ';'), 'ExpandString')
            Write-Host "Added $dir to your PATH. Open a new terminal to use it."
        }
    }
    finally { $key.Close() }
    if (($env:Path -split ';') -notcontains $dir) { $env:Path = "$env:Path;$dir" }
}

Install-TorvonScan
