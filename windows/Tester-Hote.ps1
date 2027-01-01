# Tester les fichiers livrables sans toucher aux profils ni au contenu des paquets.
$ErrorActionPreference = 'Stop'
$racine = Join-Path $PSScriptRoot '../target/portable'
function Tester-Bureau([string] $Dossier, [int] $Attendu) {
    $exe = Join-Path $Dossier 'CadreUI.exe'
    $test = Start-Process -FilePath $exe -ArgumentList '--controle' -PassThru
    if (-not $test.WaitForExit(90000)) {
        $test.Kill($true)
        throw "Délai dépassé pour $exe"
    }
    if ($test.ExitCode -ne $Attendu) {
        throw "$exe a renvoyé $($test.ExitCode), code attendu $Attendu"
    }
    Write-Host "$exe --controle validé (code $Attendu)"
}
foreach ($nom in 'grille','glpi','bibliotheque','atelier') {
    Tester-Bureau (Join-Path $racine $nom) 0
}

# Le contrôle d'empreinte doit refuser le mauvais bureau, même valide en soi.
$essai = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName()))
try {
    Copy-Item "$racine/grille/CadreUI.exe","$racine/glpi/bureau.html" -Destination $essai.FullName
    Tester-Bureau $essai.FullName 1
} finally {
    Remove-Item -LiteralPath $essai.FullName -Recurse -Force
}
