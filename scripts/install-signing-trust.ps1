# Run elevated once: trusts the embedded DSA Next code-signing certificate
# (Cyber Buddy / DSA Next Publisher) for this machine's UAC publisher check.
$ErrorActionPreference = 'Stop'

$thumb = '4363C88D29B7E2B7015760885EF3AF97AAB455E6'
$certB64 = 'MIIENjCCAp6gAwIBAgIQQCkvoX481b5G0J6zKeGGxjANBgkqhkiG9w0BAQsFADAzMRswGQYDVQQKDBJXU0EgTmV4dCBQdWJsaXNoZXIxFDASBgNVBAMMC0N5YmVyIEJ1ZGR5MB4XDTI2MTIyMzA1MzkwOVoXDTM2MTIyMzA1NDkwOFowMzEbMBkGA1UECgwSV1NBIE5leHQgUHVibGlzaGVyMRQwEgYDVQQDDAtDeWJlciBCdWRkeTCCAaIwDQYJKoZIhvcNAQEBBQADggGPADCCAYoCggGBAL6apFR74fgOXswFUzbwlA4QG7QzOIhI1bnDkaUqGkTRGcNYS5ZqCwbPFSqma64YsOGoQPx8aoCX0AwxLVDSrbtwQFgC4fKkXtafmhaSt/woKz5/N0w5hNnFW/LoH31aP+42oLSZFKFY+8ovYjODjQGUrDclmLb3FHPY0Ryu+S/1sZqJY5hfmzTfo9bZdcBNZkznKvXgCzXvFBhBdMYTbVG7MLB2EKgam9KScSI6HhmHhpYrx7vkGNqwrRRA/Ci2MIooIluZVp6LBmt/siTHUo7PWf1bxKukn/LXFuXu7w0MICKUGJDn59fslQIJ3BQxVQH7y2uBMxK+zYcmuWmcyYdpBLwFAxdBlMZU9dX5UKRWGnvItZhNIwWUKNqd+4dCGV14TJyxcTLtC4czNvcjdAkR0C9IacEYEoa5x2zmAwv0tGG95qGIA9BAKNCcfDSNbytvT6CQxcfO4+umtHL35cLcJwXSgTRJRs1jHQGTnada5SbDzQJqQEpf36OFUqkdWQIDAQABo0YwRDAOBgNVHQ8BAf8EBAMCB4AwEwYDVR0lBAwwCgYIKwYBBQUHAwMwHQYDVR0OBBYEFMDJtFY5+U/jYc3Q5C8f2TkTnmmUMA0GCSqGSIb3DQEBCwUAA4IBgQAAvCc5kKtvMUgXW5aM0MiP+glr5vH1H2RrgcfPWCki/rJwuHForcxBjm9A0lsbav0ZYwhb8w/2YufKNbYBXNiw0kYjLyJp9dMBn+r3/5T8Acqzy8xWjgvvQi25pr2TfmDH/vTdwqij0ZF+iPs6sF1Hk8/yduqOdC7Iq5CtD5Hw91IJsdXKBP/IHpDGgnUVP6ABOkiX2JqjurRMtP95ng3eNyk9bSAuqgmXulzvf4Dpqn0a0cq3RecwDFh6cHELcVc0SoAouPBBDoHZcIkfm1b+6iwcLPsYJlf5/HZVU6CsyEA8AS2aZw1LXUQq9VBHLhtO808OIIU0L6+RueVF9V4BSACMAtfdb/Pn/T8c4j01WPoDtSzVZkpCDGlZUo8TloWQz4TV1cy3GX8DHrgRAWrO/Sj0lYhr7W4E404wmG0IlAU/Z0GTUXoOmEq8SBjLv9ly/CM6XkR8scFXFkc9uIvS09C/mWrpml7dYeO1SOB/WIFgi3DdBZzy/HcDyjjEQNo='
$cert = [System.Security.Cryptography.X509Certificates.X509Certificate2]::new([Convert]::FromBase64String($certB64))
if ($cert.Thumbprint -ne $thumb) {
    throw "[trust] Embedded certificate thumbprint mismatch: $($cert.Thumbprint)"
}

foreach ($name in @(
    [System.Security.Cryptography.X509Certificates.StoreName]::Root,
    [System.Security.Cryptography.X509Certificates.StoreName]::TrustedPublisher
)) {
    $store = [System.Security.Cryptography.X509Certificates.X509Store]::new(
        $name,
        [System.Security.Cryptography.X509Certificates.StoreLocation]::LocalMachine
    )
    try {
        $store.Open([System.Security.Cryptography.X509Certificates.OpenFlags]::ReadWrite)
        $existing = $store.Certificates.Find(
            [System.Security.Cryptography.X509Certificates.X509FindType]::FindByThumbprint,
            $thumb,
            $false
        )
        if ($existing.Count -eq 0) {
            $store.Add($cert)
        }
    } finally {
        $store.Close()
    }
}
Write-Host '[trust] Installed embedded certificate into LocalMachine\Root and LocalMachine\TrustedPublisher.'

# Close any running copy so its EXE is not locked while signing.
Get-Process -Name 'WSNXTest' -ErrorAction SilentlyContinue | ForEach-Object {
    try { $_.Kill() } catch {}
}
Start-Sleep -Milliseconds 500
exit 0
