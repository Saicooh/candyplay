function Get-VerifiedAsset($Url,$Path,$Sha256) {
    if ((Test-Path -LiteralPath $Path) -and ((Get-FileHash -LiteralPath $Path).Hash -eq $Sha256)) {return}
    $temp = "$Path.part"
    & curl.exe --fail --silent --show-error --location --retry 2 --output $temp $Url
    if ($LASTEXITCODE -ne 0 -or (Get-FileHash -LiteralPath $temp).Hash -ne $Sha256) {
        throw "No se pudo verificar $Url"
    }
    Move-Item -LiteralPath $temp -Destination $Path -Force
}
# Replace a folder with a zip published by GitHub Actions. The hash is pinned in the repository, so
# replacing the published file makes the build fail.
function Expand-PinnedAsset($Pin,$Zip,$Folder) {
    Get-VerifiedAsset $Pin.url $Zip $Pin.hash
    if (Test-Path -LiteralPath $Folder) { Remove-Item -LiteralPath $Folder -Recurse -Force }
    New-Item -ItemType Directory -Path $Folder | Out-Null
    & "$env:SystemRoot\System32\tar.exe" -xf $Zip -C $Folder
    if ($LASTEXITCODE -ne 0) { throw "No se pudo extraer $Zip" }
}
