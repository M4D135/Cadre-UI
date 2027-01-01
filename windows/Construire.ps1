# Exécuter depuis une console x64 avec Rust MSVC et la cible wasm32-unknown-unknown.
param(
    [ValidateSet('grille','glpi','bibliotheque','atelier')]
    [string] $Exemple = 'grille',
    [switch] $Verifier
)
$ErrorActionPreference = 'Stop'
$produits = @{ grille = 'parc-demo'; glpi = 'glpi-pilot'; bibliotheque = 'bibliotheque'; atelier = 'trio' }
$ancienModule = $env:CADRE_UI_WASM
$ancienneEmpreinte = $env:CADRE_UI_SHA256
$ancienProduit = $env:CADRE_UI_PRODUIT
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $cible = 'x86_64-pc-windows-msvc'
    $dossier = Join-Path $PWD "target/portable/$Exemple"
    New-Item -ItemType Directory -Force -Path $dossier | Out-Null
    $page = Join-Path $dossier 'bureau.html'
    cargo build --locked --release --target wasm32-unknown-unknown --features atelier --lib
    if ($LASTEXITCODE) { throw 'Échec de compilation du moteur WebAssembly' }
    $env:CADRE_UI_WASM = Join-Path $PWD 'target/wasm32-unknown-unknown/release/cadre_ui.wasm'
    cargo run --locked --features atelier --example $Exemple -- $page
    if ($LASTEXITCODE) { throw 'Échec de génération du bureau' }
    $env:CADRE_UI_SHA256 = (Get-FileHash -LiteralPath $page -Algorithm SHA256).Hash.ToLowerInvariant()
    $env:CADRE_UI_PRODUIT = $produits[$Exemple]
    cargo build --locked --release --target $cible --features hote --example windows
    if ($LASTEXITCODE) { throw 'Échec de compilation Windows' }
    $exe = Join-Path $dossier 'CadreUI.exe'
    Copy-Item -LiteralPath "target/$cible/release/examples/windows.exe" -Destination $exe
    if ($Verifier) {
        $test = Start-Process -FilePath $exe -ArgumentList '--controle' -PassThru -Wait
        if ($test.ExitCode -ne 0) { throw 'Le bureau WebView2 ne répond pas au contrôle.' }
    }
    Write-Output $dossier
}
finally {
    $env:CADRE_UI_WASM = $ancienModule
    $env:CADRE_UI_SHA256 = $ancienneEmpreinte
    $env:CADRE_UI_PRODUIT = $ancienProduit
    Pop-Location
}
