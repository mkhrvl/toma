$ErrorActionPreference = 'Stop'
$previousPath = $env:Path
Push-Location (Join-Path $PSScriptRoot '..')
try {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        $env:Path = "$HOME\.cargo\bin;$env:Path"
    }
    function Invoke-TomaCargo {
        & cargo @args
        if ($LASTEXITCODE -ne 0) { throw "cargo $args failed ($LASTEXITCODE)" }
    }

    $metadata = Invoke-TomaCargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    $core = @($metadata.packages | Where-Object name -eq 'toma-core')
    if ($core.Count -ne 1) { throw 'Expected one toma-core workspace member.' }
    $deps = @($core[0].dependencies | Where-Object { $_.kind -ne 'dev' })
    if ($deps.Count) { throw "Keep toma-core standard-library only. Found $($deps.name -join ', ')." }
    Invoke-TomaCargo fmt --all --check
    Invoke-TomaCargo clippy --locked --workspace --all-targets '--' -D warnings
    Invoke-TomaCargo test --locked --workspace
    Invoke-TomaCargo build --locked -p toma
} finally {
    $env:Path = $previousPath
    Pop-Location
}
