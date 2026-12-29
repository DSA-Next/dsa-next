param(
    [Parameter(Mandatory = $true)]
    [string]$ExePath
)
$ErrorActionPreference = 'Stop'

if (-not (Test-Path -LiteralPath $ExePath)) {
    Write-Host "[sign] EXE not found: $ExePath"
    exit 1
}
# DSA Next's own code-signing certificate. Set DSA_SIGN_THUMB to pin a specific
# thumbprint; otherwise a certificate whose subject names DSA Next is preferred,
# falling back to the previously installed DSA Next publisher certificate.
$defaultThumb = '4363C88D29B7E2B7015760885EF3AF97AAB455E6'
$thumb = $env:DSA_SIGN_THUMB
if ([string]::IsNullOrWhiteSpace($thumb)) {
    $cert = Get-ChildItem -Path 'Cert:\CurrentUser\My' -ErrorAction SilentlyContinue |
        Where-Object { $_.HasPrivateKey -and $_.Subject -match 'DSA\s*Next' } |
        Sort-Object NotAfter -Descending | Select-Object -First 1
    if ($cert) { $thumb = $cert.Thumbprint } else { $thumb = $defaultThumb }
}
if (-not (Test-Path -LiteralPath "Cert:\CurrentUser\My\$thumb")) {
    Write-Host "[sign] DSA Next code-signing certificate missing from CurrentUser\My ($thumb)"
    Write-Host '       Install your certificate or set DSA_SIGN_THUMB to its thumbprint.'
    exit 1
}

$roots = @(
    "${env:ProgramFiles(x86)}\Windows Kits\10\bin",
    "$env:ProgramFiles\Windows Kits\10\bin"
) | Where-Object { Test-Path -LiteralPath $_ }
$signtool = Get-ChildItem -Path $roots -Recurse -Filter 'signtool.exe' -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -match '\\x64\\signtool\.exe$' } |
    Sort-Object FullName -Descending |
    Select-Object -First 1
if (-not $signtool) {
    Write-Host '[sign] signtool.exe (x64) not found - install the Windows SDK signing tools.'
    exit 1
}

& $signtool.FullName sign /fd SHA256 /sha1 $thumb $ExePath
if ($LASTEXITCODE -ne 0) {
    Write-Host "[sign] signtool failed with exit code $LASTEXITCODE"
    exit $LASTEXITCODE
}

$sig = Get-AuthenticodeSignature -LiteralPath $ExePath
Write-Host ("[sign] Status: " + $sig.Status)
if ($sig.SignerCertificate) {
    Write-Host ("[sign] Publisher: " + $sig.SignerCertificate.Subject)
}
if ($sig.Status -ne 'Valid') {
    Write-Host ("[sign] Signature not trusted yet: " + $sig.StatusMessage)
    exit 2
}
exit 0
