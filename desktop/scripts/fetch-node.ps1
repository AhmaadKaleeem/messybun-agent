# Downloads the official Node.js for Windows x64, checks its SHA-256 against the
# published SHASUMS256.txt, and keeps node, npm and npx in src-tauri/resources/node.
$ErrorActionPreference = "Stop"
$version = "v24.18.0"
$base = "https://nodejs.org/dist/$version"
$zipName = "node-$version-win-x64.zip"
$target = Join-Path $PSScriptRoot "..\src-tauri\resources\node"
if (Test-Path (Join-Path $target "node.exe")) { Write-Host "Node.js is already in place."; exit 0 }
$work = Join-Path ([IO.Path]::GetTempPath()) "messy-bun-node"
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $work | Out-Null
$zip = Join-Path $work $zipName
Invoke-WebRequest "$base/$zipName" -OutFile $zip -UseBasicParsing
$sums = (Invoke-RestMethod "$base/SHASUMS256.txt") -split "`n"
$line = $sums | Where-Object { $_ -match [regex]::Escape($zipName) } | Select-Object -First 1
$expected = ($line -split "\s+")[0]
$actual = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
if (-not $expected -or $expected -ne $actual) { throw "The Node.js download does not match its published checksum." }
Expand-Archive $zip -DestinationPath $work
$source = Join-Path $work "node-$version-win-x64"
New-Item -ItemType Directory -Force $target | Out-Null
foreach ($name in "node.exe", "npm", "npm.cmd", "npx", "npx.cmd", "node_modules") {
  Copy-Item (Join-Path $source $name) (Join-Path $target $name) -Recurse -Force
}
Copy-Item (Join-Path $source "LICENSE") (Join-Path $target "LICENSE") -Force
Remove-Item -Recurse -Force $work
Write-Host "Node.js $version is ready in $target."

