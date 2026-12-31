$ErrorActionPreference = "Stop"

$Root = Resolve-Path (Join-Path $PSScriptRoot "../..")
$Dist = Join-Path $Root "dist"
$Version = "0.1.0"

New-Item -ItemType Directory -Force -Path $Dist | Out-Null
Push-Location $Root
try {
    cargo build --release

    $Portable = Join-Path $Dist "noiris-$Version-windows-x64"
    if (Test-Path $Portable) { Remove-Item -Recurse -Force $Portable }
    New-Item -ItemType Directory -Path $Portable | Out-Null
    Copy-Item "target/release/noiris.exe" $Portable
    Copy-Item "README.md", "LICENSE" $Portable

    $Zip = Join-Path $Dist "noiris-$Version-windows-x64.zip"
    if (Test-Path $Zip) { Remove-Item -Force $Zip }
    Compress-Archive -Path "$Portable/*" -DestinationPath $Zip

    $Iscc = Get-Command iscc.exe -ErrorAction SilentlyContinue
    if ($Iscc) {
        & $Iscc.Source (Join-Path $PSScriptRoot "noiris.iss")
    } else {
        Write-Host "Portable ZIP created. Install Inno Setup and rerun to create the Windows installer."
    }
}
finally {
    Pop-Location
}

Write-Host "Windows packages created in $Dist"
