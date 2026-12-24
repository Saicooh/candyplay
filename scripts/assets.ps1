function Get-VerifiedAsset($Url,$Path,$Sha256) {
    if ((Test-Path -LiteralPath $Path) -and ((Get-FileHash -LiteralPath $Path).Hash -eq $Sha256)) {return}
    $temp = "$Path.part"
    & curl.exe --fail --silent --show-error --location --retry 2 --output $temp $Url
    if ($LASTEXITCODE -ne 0 -or (Get-FileHash -LiteralPath $temp).Hash -ne $Sha256) {
        throw "No se pudo verificar $Url"
    }
    Move-Item -LiteralPath $temp -Destination $Path -Force
}
