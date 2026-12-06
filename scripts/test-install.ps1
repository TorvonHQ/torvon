# Tests install.ps1 against a fake release: a stand-in Invoke-WebRequest serves local files. No network.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$work = Join-Path ([IO.Path]::GetTempPath()) ('torvon-test-' + [Guid]::NewGuid().ToString('N'))
$asset = 'torvon-x86_64-pc-windows-msvc.zip'

function New-FakeRelease($folder, $version, $exit = 0) {
    New-Item -ItemType Directory -Force -Path "$work/$folder", "$work/pack" | Out-Null
    Remove-Item "$work/pack/torvon.exe" -ErrorAction SilentlyContinue
    $code = 'class P' + [Guid]::NewGuid().ToString('N') + ' { static int Main() { System.Console.WriteLine("fake ' + $version + '"); return ' + $exit + '; } }'
    Add-Type -TypeDefinition $code -OutputAssembly "$work/pack/torvon.exe" -OutputType ConsoleApplication
    Compress-Archive -Path "$work/pack/torvon.exe" -DestinationPath "$work/$folder/$asset" -Force
    $hash = (Get-FileHash -Algorithm SHA256 "$work/$folder/$asset").Hash.ToLower()
    Set-Content -Path "$work/$folder/SHA256SUMS" -Value "$hash  $asset" -Encoding ascii
}

# A function shadows the cmdlet of the same name for the script under test.
function Invoke-WebRequest {
    param($Uri, $OutFile, [switch]$UseBasicParsing)
    if ($Uri -notlike 'https://github.com/TorvonHQ/torvon/releases/*') { throw "unexpected URL $Uri" }
    Copy-Item (Join-Path $work ($Uri -replace '^https://github.com/TorvonHQ/torvon/releases/', '')) $OutFile
}

function Invoke-Installer($version) {
    $env:TORVON_VERSION = $version
    try { Invoke-Expression (Get-Content -Raw "$root/install.ps1") *> $null; return $true }
    catch { $script:lastError = $_; return $false }
}

function Assert($ok, $what) { if (-not $ok) { throw "FAIL: $what $script:lastError" } }
function Get-Installed { & "$work/dest/torvon.exe" }

$env:TORVON_INSTALL_DIR = "$work/dest"
$env:TORVON_NO_PATH = '1'
try {
    New-FakeRelease 'latest/download' '0.2.0'
    New-FakeRelease 'download/v0.1.0' '0.1.0'
    Assert (Invoke-Installer 'v0.1.0') 'pinned install'
    Assert ((Get-Installed) -eq 'fake 0.1.0') 'pinned version'
    Assert (Invoke-Installer '') 'latest install'
    Assert ((Get-Installed) -eq 'fake 0.2.0') 'upgrade in place'

    Add-Content "$work/latest/download/$asset" 'tampered'
    Remove-Item -Recurse -Force "$work/dest"
    Assert (-not (Invoke-Installer '')) 'a wrong checksum must stop'
    Assert (-not (Test-Path "$work/dest/torvon.exe")) 'nothing is installed after a wrong checksum'
    Assert (-not (Invoke-Installer 'v1/../../x')) 'a malformed version must stop'
    New-FakeRelease 'latest/download' '0.3.0' 3
    Assert (-not (Invoke-Installer '')) 'a binary that does not run must stop'
    Assert (-not (Test-Path "$work/dest/torvon.exe")) 'a binary that does not run is not installed'
    foreach ($bad in 'tools', "$work;$work", "$work/%TEMP%") {
        $env:TORVON_INSTALL_DIR = $bad
        Assert (-not (Invoke-Installer 'v0.1.0')) "install folder $bad must stop"
    }
    Write-Output 'install.ps1: all tests passed'
}
finally {
    Remove-Item Env:TORVON_VERSION, Env:TORVON_INSTALL_DIR, Env:TORVON_NO_PATH -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
# A failed assert throws above. Without this, the exit code of the last fake binary leaks out.
exit 0
