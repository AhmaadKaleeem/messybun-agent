# Run only inside a disposable Windows VM or Sandbox with WinGet available.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$winget = (Get-Command winget.exe -CommandType Application).Source
$packages = [ordered]@{
    'OpenAI.Codex' = 'codex.exe'
    'Anthropic.ClaudeCode' = 'claude.exe'
}
$links = Join-Path $env:LOCALAPPDATA 'Microsoft\WinGet\Links'

foreach ($id in $packages.Keys) {
    $exe = $packages[$id]
    if ((Get-Command $exe -ErrorAction SilentlyContinue) -or
        (Get-Command ([IO.Path]::GetFileNameWithoutExtension($exe)) -ErrorAction SilentlyContinue) -or
        (Test-Path -LiteralPath (Join-Path $links $exe))) {
        throw "The test requires a clean Windows environment. $exe is already present."
    }
    & $winget list --id $id --exact --source winget --disable-interactivity
    if ($LASTEXITCODE -ne -1978335212) { # 0x8A150014 means no packages found.
        throw "Cannot confirm $id is absent. WinGet list exit code $LASTEXITCODE."
    }
}

Get-CimInstance Win32_OperatingSystem | Select-Object Caption, BuildNumber, OSArchitecture
& $winget --version
if ($LASTEXITCODE -ne 0) { throw "WinGet version check failed with exit $LASTEXITCODE." }

foreach ($id in $packages.Keys) {
    # Same arguments as Tool::install_args in src/discovery.rs.
    & $winget install --id $id --exact --source winget --scope user --interactive --no-upgrade
    if ($LASTEXITCODE -ne 0) { throw "WinGet install for $id failed with exit $LASTEXITCODE." }

    & $winget list --id $id --exact --source winget --disable-interactivity
    if ($LASTEXITCODE -ne 0) { throw "WinGet did not list $id after installation." }

    $exe = Join-Path $links $packages[$id]
    if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) {
        throw "WinGet did not create $exe."
    }
    $reported = & $exe --version
    if ($LASTEXITCODE -ne 0 -or ($reported -join ' ') -notmatch '\d+\.\d+') {
        throw "$id did not report a version."
    }
    Write-Host "$id installed and reported $reported"
}
