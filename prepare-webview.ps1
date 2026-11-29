param([Parameter(Mandatory=$true)][string]$Destination)
$ErrorActionPreference = 'Stop'
$version = '1.0.3405.78'
$root = Join-Path $PSScriptRoot 'target\webview-sdk'
$loader = Join-Path $root 'build\native\x64\WebView2Loader.dll'
if (-not (Test-Path -LiteralPath $loader)) {
    New-Item -ItemType Directory -Path $root -Force | Out-Null
    $zip = Join-Path $root 'sdk.zip'
    $package = "https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/$version/microsoft.web.webview2.$version.nupkg"
    curl.exe --fail --silent --show-error --location --max-time 90 $package --output $zip
    if ($LASTEXITCODE -ne 0) { throw 'WebView2 SDK download failed.' }
    Expand-Archive -LiteralPath $zip -DestinationPath $root -Force
}
Copy-Item -LiteralPath $loader -Destination $Destination -Force
