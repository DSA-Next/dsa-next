param(
    [Parameter(Position = 0, ValueFromRemainingArguments = $true)]
    [string[]]$Targets = @(),
    [string]$Manifest = '',
    [switch]$Offline
)

$ErrorActionPreference = 'Stop'
try {
    [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
    $OutputEncoding = New-Object System.Text.UTF8Encoding($false)
} catch {
}

# ---------------------------------------------------------------------------
# DSA Next signed-file verifier
#
# Verifies the file-level signed footers used by new-format manifest entries:
#   WSANXTF2 : outer 7z container (core bytes + RSA-SHA256 + metadata + footer)
#   WSANXTF1 : inner signed payload (payload bytes + RSA-SHA256 + metadata + footer)
#
# Signatures are always verified locally from the file's own footer using the
# embedded certificate. By default footer metadata is also compared directly
# with the online manifest.json on GitHub (no -Manifest argument needed).
# Use -Manifest <path-or-url> to override, or -Offline to skip manifest compare.
# Unsigned files are never reported as valid.
# ---------------------------------------------------------------------------

$script:DefaultManifestUrl = 'https://raw.githubusercontent.com/DSA-Next/dsa-next-file-host/main/manifest.json'
$script:WsaInnerScheme = 'dsa-next-inner-v1'
$script:WsaOuterScheme = 'dsa-next-outer-v1'
$script:WsaInnerMagic = 'WSANXTF1'
$script:WsaOuterMagic = 'WSANXTF2'
$script:WsaCertThumbprint = '4363C88D29B7E2B7015760885EF3AF97AAB455E6'
$script:WsaCertSha256 = 'ada8ed0e09111719af946a8544352a015a3884fab83a169050007f7b17e0ec01'
$script:WsaCertB64 = 'MIIENjCCAp6gAwIBAgIQQCkvoX481b5G0J6zKeGGxjANBgkqhkiG9w0BAQsFADAzMRswGQYDVQQKDBJXU0EgTmV4dCBQdWJsaXNoZXIxFDASBgNVBAMMC0N5YmVyIEJ1ZGR5MB4XDTI2MTIyMzA1MzkwOVoXDTM2MTIyMzA1NDkwOFowMzEbMBkGA1UECgwSV1NBIE5leHQgUHVibGlzaGVyMRQwEgYDVQQDDAtDeWJlciBCdWRkeTCCAaIwDQYJKoZIhvcNAQEBBQADggGPADCCAYoCggGBAL6apFR74fgOXswFUzbwlA4QG7QzOIhI1bnDkaUqGkTRGcNYS5ZqCwbPFSqma64YsOGoQPx8aoCX0AwxLVDSrbtwQFgC4fKkXtafmhaSt/woKz5/N0w5hNnFW/LoH31aP+42oLSZFKFY+8ovYjODjQGUrDclmLb3FHPY0Ryu+S/1sZqJY5hfmzTfo9bZdcBNZkznKvXgCzXvFBhBdMYTbVG7MLB2EKgam9KScSI6HhmHhpYrx7vkGNqwrRRA/Ci2MIooIluZVp6LBmt/siTHUo7PWf1bxKukn/LXFuXu7w0MICKUGJDn59fslQIJ3BQxVQH7y2uBMxK+zYcmuWmcyYdpBLwFAxdBlMZU9dX5UKRWGnvItZhNIwWUKNqd+4dCGV14TJyxcTLtC4czNvcjdAkR0C9IacEYEoa5x2zmAwv0tGG95qGIA9BAKNCcfDSNbytvT6CQxcfO4+umtHL35cLcJwXSgTRJRs1jHQGTnada5SbDzQJqQEpf36OFUqkdWQIDAQABo0YwRDAOBgNVHQ8BAf8EBAMCB4AwEwYDVR0lBAwwCgYIKwYBBQUHAwMwHQYDVR0OBBYEFMDJtFY5+U/jYc3Q5C8f2TkTnmmUMA0GCSqGSIb3DQEBCwUAA4IBgQAAvCc5kKtvMUgXW5aM0MiP+glr5vH1H2RrgcfPWCki/rJwuHForcxBjm9A0lsbav0ZYwhb8w/2YufKNbYBXNiw0kYjLyJp9dMBn+r3/5T8Acqzy8xWjgvvQi25pr2TfmDH/vTdwqij0ZF+iPs6sF1Hk8/yduqOdC7Iq5CtD5Hw91IJsdXKBP/IHpDGgnUVP6ABOkiX2JqjurRMtP95ng3eNyk9bSAuqgmXulzvf4Dpqn0a0cq3RecwDFh6cHELcVc0SoAouPBBDoHZcIkfm1b+6iwcLPsYJlf5/HZVU6CsyEA8AS2aZw1LXUQq9VBHLhtO808OIIU0L6+RueVF9V4BSACMAtfdb/Pn/T8c4j01WPoDtSzVZkpCDGlZUo8TloWQz4TV1cy3GX8DHrgRAWrO/Sj0lYhr7W4E404wmG0IlAU/Z0GTUXoOmEq8SBjLv9ly/CM6XkR8scFXFkc9uIvS09C/mWrpml7dYeO1SOB/WIFgi3DdBZzy/HcDyjjEQNo='

$script:ForbiddenMetaFields = @(
    'certificate', 'public_key', 'thumbprint', 'certificate_sha256',
    'sha256', 'archive_sha256', 'modified_at', 'signature',
    'metadata_signature', 'content_signature', 'signature_algorithm',
    'metadata_version', 'scheme'
)

$script:ManifestForbiddenFields = @(
    'destination_path', 'sha256', 'archive_sha256', 'modified_at',
    'signature', 'signature_algorithm', 'metadata_signature',
    'content_signature', 'certificate', 'certificate_sha256',
    'certificate_thumbprint', 'public_key', 'metadata_version', 'scheme'
)

function Get-WsaEmbeddedCert {
    $bytes = [Convert]::FromBase64String($script:WsaCertB64)
    $cert = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2(, $bytes)
    if ($cert.Thumbprint -cne $script:WsaCertThumbprint) {
        throw "Embedded certificate thumbprint mismatch: $($cert.Thumbprint)"
    }
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $hash = ($sha.ComputeHash($bytes) | ForEach-Object { $_.ToString('x2') }) -join ''
    } finally {
        $sha.Dispose()
    }
    if ($hash -cne $script:WsaCertSha256) {
        throw "Embedded certificate SHA-256 mismatch: $hash"
    }
    return $cert
}

function Test-WsaRsaSignature {
    param($Rsa, [byte[]]$Digest, [byte[]]$Signature)
    if ($null -eq $Rsa -or $null -eq $Digest -or $null -eq $Signature) { return $false }
    if ($Signature.Length -ne 384) { return $false }
    try {
        return $Rsa.VerifyHash(
            $Digest,
            $Signature,
            [System.Security.Cryptography.HashAlgorithmName]::SHA256,
            [System.Security.Cryptography.RSASignaturePadding]::Pkcs1
        )
    } catch {
        return $false
    }
}

function Get-WsaInnerCanonical {
    param([string]$DestinationPath, [string]$Path, [string]$Version, [long]$Size)
    return (@($script:WsaInnerScheme, $DestinationPath, $Path, $Version, 'none', [string]$Size) -join "`n")
}

function Get-WsaOuterCanonical {
    param([string]$DestinationPath, [string]$Path, [string]$Version, [string]$ProductVersion, [string]$Compression, [long]$Size, [string]$Critical = '')
    $lines = @($script:WsaOuterScheme, $DestinationPath, $Path, $Version, $ProductVersion, $Compression, [string]$Size)
    if (-not [string]::IsNullOrEmpty($Critical)) {
        if ($Critical -cne 'true' -and $Critical -cne 'false') {
            throw "Outer canonical critical value must be 'true' or 'false': $Critical"
        }
        $lines += $Critical
    }
    return ($lines -join "`n")
}

function Get-WsaDigestWithSuffix {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        [Parameter(Mandatory = $true)][byte[]]$Suffix,
        [long]$Length = -1
    )
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $fs = [System.IO.File]::Open($FilePath, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
        try {
            $remaining = if ($Length -ge 0) { $Length } else { [long]::MaxValue }
            $buf = New-Object byte[] (1024 * 1024)
            while ($remaining -gt 0) {
                $want = [int][Math]::Min([long]$buf.Length, $remaining)
                $n = $fs.Read($buf, 0, $want)
                if ($n -le 0) { break }
                [void]$sha.TransformBlock($buf, 0, $n, $buf, 0)
                $remaining -= $n
            }
            if ($Length -ge 0 -and $remaining -ne 0) {
                throw 'File is shorter than expected while hashing'
            }
            if ($Suffix -and $Suffix.Length -gt 0) {
                [void]$sha.TransformFinalBlock($Suffix, 0, $Suffix.Length)
            } else {
                [void]$sha.TransformFinalBlock((New-Object byte[] 0), 0, 0)
            }
            return $sha.Hash
        } finally {
            $fs.Dispose()
        }
    } finally {
        $sha.Dispose()
    }
}

function Get-WsaFooterMagic {
    param([string]$Path)
    try {
        $fs = [System.IO.File]::Open($Path, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
        try {
            if ($fs.Length -lt 16) { return '' }
            [void]$fs.Seek(-16, [System.IO.SeekOrigin]::End)
            $trailer = New-Object byte[] 16
            $read = $fs.Read($trailer, 0, 16)
            if ($read -ne 16) { return '' }
            $magic = [System.Text.Encoding]::ASCII.GetString($trailer, 8, 8)
            if ($magic -ceq $script:WsaInnerMagic -or $magic -ceq $script:WsaOuterMagic) {
                return $magic
            }
            return ''
        } finally {
            $fs.Dispose()
        }
    } catch {
        return ''
    }
}

function Read-WsaSignedFooter {
    param([Parameter(Mandatory = $true)][string]$Path)
    $fi = Get-Item -LiteralPath $Path -ErrorAction Stop
    if ($fi.PSIsContainer) { throw "Path is a directory: $Path" }
    $size = [long]$fi.Length
    if ($size -lt 16) { throw "File is too small to contain a signed footer ($size bytes)" }
    $fs = [System.IO.File]::Open($Path, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
    try {
        [void]$fs.Seek(-16, [System.IO.SeekOrigin]::End)
        $trailer = New-Object byte[] 16
        $read = $fs.Read($trailer, 0, 16)
        if ($read -ne 16) { throw 'Unable to read footer trailer' }
        $magic = [System.Text.Encoding]::ASCII.GetString($trailer, 8, 8)
        if ($magic -cne $script:WsaInnerMagic -and $magic -cne $script:WsaOuterMagic) {
            $shown = ($magic -replace '[^\x20-\x7E]', '.')
            throw "No WSA signed footer found (last 8 bytes '$shown'; expected $($script:WsaInnerMagic) or $($script:WsaOuterMagic))"
        }
        $metaLen = [long][System.BitConverter]::ToUInt32($trailer, 0)
        $sigLen = [long][System.BitConverter]::ToUInt32($trailer, 4)
        if ($metaLen -lt 2 -or $metaLen -gt 1048576) { throw "Invalid metadata length $metaLen" }
        if ($sigLen -ne 384) { throw "Invalid signature length $sigLen (expected 384)" }
        $footerLen = $metaLen + $sigLen + 16
        if ($footerLen -gt $size) { throw "Footer length ($footerLen) exceeds file size ($size)" }
        $contentLen = $size - $footerLen
        [void]$fs.Seek(-$footerLen, [System.IO.SeekOrigin]::End)
        $footer = New-Object byte[] ([int]$footerLen)
        $offset = 0
        while ($offset -lt $footer.Length) {
            $n = $fs.Read($footer, $offset, $footer.Length - $offset)
            if ($n -le 0) { throw 'Unexpected end of file while reading footer' }
            $offset += $n
        }
    } finally {
        $fs.Dispose()
    }
    $metaBytes = New-Object byte[] ([int]$metaLen)
    [Array]::Copy($footer, 0, $metaBytes, 0, [int]$metaLen)
    $sigBytes = New-Object byte[] ([int]$sigLen)
    [Array]::Copy($footer, [int]$metaLen, $sigBytes, 0, [int]$sigLen)
    $metaJson = [System.Text.Encoding]::UTF8.GetString($metaBytes)
    try {
        $meta = $metaJson | ConvertFrom-Json
    } catch {
        throw "Footer metadata is not valid JSON: $($_.Exception.Message)"
    }
    if ($null -eq $meta -or -not ($meta -is [System.Management.Automation.PSCustomObject])) {
        throw 'Footer metadata root is not a JSON object'
    }
    $kind = if ($magic -ceq $script:WsaOuterMagic) { 'outer' } else { 'inner' }
    return [pscustomobject]@{
        Path           = $fi.FullName
        FileSize       = $size
        Magic          = $magic
        Kind           = $kind
        MetaLen        = $metaLen
        SigLen         = $sigLen
        FooterLen      = $footerLen
        ContentLength  = $contentLen
        MetadataJson   = $metaJson
        Metadata       = $meta
        Signature      = $sigBytes
    }
}

function Assert-WsaMetadataStandard {
    param([Parameter(Mandatory = $true)]$Info)
    $meta = $Info.Metadata
    if ($Info.Kind -eq 'inner') {
        $allowed = @('name', 'destination_path', 'path', 'version', 'compression', 'size')
        $required = $allowed
    } else {
        $allowed = @('name', 'destination_path', 'path', 'version', 'product_version', 'compression', 'size', 'critical')
        $required = @('name', 'destination_path', 'path', 'version', 'product_version', 'compression', 'size')
    }
    $actualFields = @($meta.PSObject.Properties.Name)
    foreach ($field in $actualFields) {
        if ($script:ForbiddenMetaFields -ccontains $field) {
            throw "metadata contains forbidden field '$field'"
        }
        if ($allowed -cnotcontains $field) {
            throw "unexpected metadata field '$field' for $($Info.Kind) footer"
        }
    }
    foreach ($field in $required) {
        if ($actualFields -cnotcontains $field) {
            throw "metadata is missing required field '$field'"
        }
    }
    foreach ($field in @('name', 'destination_path', 'path', 'version', 'compression')) {
        if (-not ($meta.$field -is [string]) -or [string]::IsNullOrWhiteSpace([string]$meta.$field)) {
            throw "metadata field '$field' must be a non-empty string"
        }
    }
    if ($Info.Kind -eq 'outer') {
        if (-not ($meta.product_version -is [string]) -or [string]::IsNullOrWhiteSpace([string]$meta.product_version)) {
            throw "metadata field 'product_version' must be a non-empty string"
        }
        if (($actualFields -ccontains 'critical') -and -not ($meta.critical -is [bool])) {
            throw "metadata field 'critical' must be a boolean"
        }
    }
    $expectedCompression = if ($Info.Kind -eq 'inner') { 'none' } else { '7z' }
    if ([string]$meta.compression -cne $expectedCompression) {
        throw "metadata compression '$($meta.compression)' does not match '$expectedCompression'"
    }
    $sizeRaw = $meta.size
    $numeric = ($sizeRaw -is [int]) -or ($sizeRaw -is [long]) -or ($sizeRaw -is [double]) -or ($sizeRaw -is [decimal])
    if (-not $numeric) {
        throw "metadata field 'size' must be an integer number"
    }
    if ($sizeRaw -is [double] -or $sizeRaw -is [decimal]) {
        if ([Math]::Floor([double]$sizeRaw) -ne [double]$sizeRaw) {
            throw "metadata field 'size' must be an integer"
        }
    }
    $size = [long]$sizeRaw
    if ($size -lt 0) { throw "metadata field 'size' is negative" }
    $normalizedPath = ([string]$meta.path).Replace('\', '/').TrimStart('/')
    if ([string]::IsNullOrWhiteSpace($normalizedPath)) {
        throw 'metadata path is empty'
    }
    $parts = $normalizedPath.Split('/')
    $baseName = $parts[$parts.Length - 1]
    if ([string]$meta.name -cne $baseName) {
        throw "metadata name '$($meta.name)' does not match path basename '$baseName'"
    }
    return $size
}

function Assert-WsaOuter7zPrefix {
    param([Parameter(Mandatory = $true)][string]$Path)
    $fs = [System.IO.File]::Open($Path, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
    try {
        $hdr = New-Object byte[] 6
        if ($fs.Read($hdr, 0, 6) -ne 6) { throw 'Unable to read 7z header' }
        $hex = [System.BitConverter]::ToString($hdr)
        if ($hex -ne '37-7A-BC-AF-27-1C') {
            throw "outer container does not start with the 7z signature (found $hex)"
        }
    } finally {
        $fs.Dispose()
    }
}

function Load-WsaManifest {
    param([string]$Source)
    if ([string]::IsNullOrWhiteSpace($Source)) { return $null }
    $label = $Source
    if ($Source -match '^https?://') {
        try {
            try {
                [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor [System.Net.SecurityProtocolType]::Tls12
            } catch {
            }
            $sep = if ($Source.Contains('?')) { '&' } else { '?' }
            $url = $Source + $sep + '_ts=' + [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
            $resp = Invoke-WebRequest -UseBasicParsing -Uri $url -Headers @{
                'Cache-Control' = 'no-cache'
                'Pragma'        = 'no-cache'
            } -TimeoutSec 60 -ErrorAction Stop
            $text = [string]$resp.Content
        } catch {
            throw ("Unable to fetch online manifest {0}: {1}" -f $Source, $_.Exception.Message)
        }
    } else {
        $resolved = (Resolve-Path -LiteralPath $Source -ErrorAction Stop).Path
        $label = $resolved
        $text = [System.IO.File]::ReadAllText($resolved, [System.Text.Encoding]::UTF8)
    }
    try {
        $obj = $text | ConvertFrom-Json
    } catch {
        throw ("Manifest is not valid JSON: {0}" -f $_.Exception.Message)
    }
    if ($null -eq $obj -or -not ($obj -is [System.Management.Automation.PSCustomObject])) {
        throw 'Manifest root is not a JSON object'
    }
    $rootFields = @($obj.PSObject.Properties.Name)
    if ($rootFields -cnotcontains 'files') {
        throw 'Manifest has no files array'
    }
    foreach ($field in @('schema_version', 'signing', 'version')) {
        if ($rootFields -ccontains $field) {
            throw "Manifest top-level contains forbidden field '$field'"
        }
    }
    if (($rootFields -ccontains 'update_message') -and -not ($obj.update_message -is [string])) {
        throw "Manifest top-level 'update_message' must be a string"
    }
    return [pscustomobject]@{ Source = $label; Root = $obj }
}

function Find-WsaManifestEntry {
    param($Root, [string]$Path)
    foreach ($entry in @($Root.files)) {
        if ($null -eq $entry) { continue }
        if ([string]$entry.path -ceq $Path) {
            return $entry
        }
    }
    return $null
}

function Assert-WsaManifestMatch {
    param($Entry, $ManifestRoot, $Info, [long]$MetaSize)
    $meta = $Info.Metadata
    $path = [string]$meta.path
    if ($null -eq $Entry) {
        throw "manifest has no entry for signed metadata path '$path'"
    }
    $entryFields = @($Entry.PSObject.Properties.Name)
    foreach ($field in $script:ManifestForbiddenFields) {
        if ($entryFields -ccontains $field) {
            throw "manifest entry '$path' contains forbidden legacy field '$field'"
        }
    }
    if ($entryFields -ccontains 'name' -and -not [string]::IsNullOrWhiteSpace([string]$Entry.name)) {
        $entryName = [string]$Entry.name
    } else {
        $np = ([string]$Entry.path).Replace('\', '/').TrimStart('/')
        $nparts = $np.Split('/')
        $entryName = $nparts[$nparts.Length - 1]
    }
    if ($entryName -cne [string]$meta.name) {
        throw "metadata name '$($meta.name)' does not match manifest name '$entryName'"
    }
    $manifestDest = if (-not [string]::IsNullOrWhiteSpace([string]$ManifestRoot.destination_path)) {
        [string]$ManifestRoot.destination_path
    } else {
        '/'
    }
    if ($manifestDest -cne [string]$meta.destination_path) {
        throw "metadata destination_path '$($meta.destination_path)' does not match manifest destination_path '$manifestDest'"
    }
    if ($entryFields -cnotcontains 'version') { throw "manifest entry '$path' is missing version" }
    if ([string]$Entry.version -cne [string]$meta.version) {
        throw "metadata version '$($meta.version)' does not match manifest version '$($Entry.version)'"
    }
    if ($entryFields -ccontains 'compression' -and -not [string]::IsNullOrWhiteSpace([string]$Entry.compression)) {
        $entryCompression = [string]$Entry.compression
    } else {
        $entryCompression = '7z'
    }
    if ($entryCompression -cne '7z') {
        throw "manifest entry compression '$entryCompression' is not '7z'"
    }
    if ($entryFields -cnotcontains 'size') { throw "manifest entry '$path' is missing size" }
    if ([long]$Entry.size -ne $MetaSize) {
        throw "metadata size $MetaSize does not match manifest size $([long]$Entry.size)"
    }
    if ($Info.Kind -eq 'outer') {
        if ($entryFields -ccontains 'product_version' -and -not [string]::IsNullOrWhiteSpace([string]$Entry.product_version)) {
            $expectedProduct = [string]$Entry.product_version
        } else {
            $expectedProduct = [string]$ManifestRoot.wsa_build
        }
        if ([string]::IsNullOrWhiteSpace($expectedProduct)) {
            throw "manifest has no product_version/wsa_build to compare"
        }
        if ($expectedProduct -cne [string]$meta.product_version) {
            throw "metadata product_version '$($meta.product_version)' does not match manifest product_version '$expectedProduct'"
        }
        if ($entryFields -cnotcontains 'archive_size') { throw "manifest entry '$path' is missing archive_size" }
        if ([long]$Entry.archive_size -ne [long]$Info.FileSize) {
            throw "container size $($Info.FileSize) does not match manifest archive_size $([long]$Entry.archive_size)"
        }
        $footerCritical = $false
        if ($Info.Metadata.PSObject.Properties.Name -ccontains 'critical') {
            $footerCritical = [bool]$Info.Metadata.critical
        }
        $entryCritical = $false
        if ($entryFields -ccontains 'critical') {
            if (-not ($Entry.critical -is [bool])) {
                throw "manifest entry '$path' field 'critical' must be a boolean"
            }
            $entryCritical = [bool]$Entry.critical
        }
        if ($entryCritical -ne $footerCritical) {
            throw "metadata critical '$footerCritical' does not match manifest critical '$entryCritical'"
        }
        return ("MATCH path={0} version={1} product_version={2} size={3} archive_size={4} critical={5}" -f $meta.path, $meta.version, $meta.product_version, $MetaSize, $Info.FileSize, $footerCritical)
    }
    return ("MATCH path={0} version={1} size={2} (inner signed payload; manifest archive_size applies only to outer container)" -f $meta.path, $meta.version, $MetaSize)
}

function Assert-WsaSignedFileFooter {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        $Rsa,
        $ManifestObject
    )
    $info = Read-WsaSignedFooter -Path $FilePath
    $metaSize = Assert-WsaMetadataStandard -Info $info
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    if ($info.Kind -eq 'outer') {
        if ($info.ContentLength -lt 6) { throw '7z container core is empty' }
        Assert-WsaOuter7zPrefix -Path $FilePath
        $footerCritical = if ($info.Metadata.PSObject.Properties.Name -ccontains 'critical') {
            if ([bool]$info.Metadata.critical) { 'true' } else { 'false' }
        } else {
            ''
        }
        $canonical = Get-WsaOuterCanonical $info.Metadata.destination_path $info.Metadata.path $info.Metadata.version $info.Metadata.product_version '7z' $metaSize $footerCritical
        $digest = Get-WsaDigestWithSuffix -FilePath $FilePath -Suffix $utf8.GetBytes($canonical) -Length $info.ContentLength
    } else {
        if ([long]$info.ContentLength -ne [long]$metaSize) {
            throw "content size mismatch: signed payload is $($info.ContentLength) bytes, metadata.size is $metaSize"
        }
        $canonical = Get-WsaInnerCanonical $info.Metadata.destination_path $info.Metadata.path $info.Metadata.version $metaSize
        $digest = Get-WsaDigestWithSuffix -FilePath $FilePath -Suffix $utf8.GetBytes($canonical) -Length $info.ContentLength
    }
    if (-not (Test-WsaRsaSignature -Rsa $Rsa -Digest $digest -Signature $info.Signature)) {
        throw 'RSA-SHA256 file signature verification failed'
    }
    if ($null -ne $ManifestObject) {
        $entry = Find-WsaManifestEntry -Root $ManifestObject.Root -Path ([string]$info.Metadata.path)
        $manifestSummary = Assert-WsaManifestMatch -Entry $entry -ManifestRoot $ManifestObject.Root -Info $info -MetaSize $metaSize
    } else {
        $manifestSummary = '(not checked; pass -Manifest <local-manifest.json> to compare)'
    }
    return [pscustomobject]@{
        Info = $info
        MetaSize = $metaSize
        ManifestSummary = $manifestSummary
    }
}

function Show-WsaMetadataHuman {
    param(
        [Parameter(Mandatory = $true)]$Metadata,
        [string]$Kind = '',
        [string]$Indent = '    '
    )
    $fieldSpecs = @(
        @{ Key = 'name'; Label = 'Name' },
        @{ Key = 'path'; Label = 'Path' },
        @{ Key = 'destination_path'; Label = 'Destination path' },
        @{ Key = 'version'; Label = 'Version' },
        @{ Key = 'product_version'; Label = 'Product version' },
        @{ Key = 'compression'; Label = 'Compression' },
        @{ Key = 'critical'; Label = 'Critical' },
        @{ Key = 'size'; Label = 'Size' }
    )
    $kindText = ''
    if ($Kind -eq 'outer') { $kindText = ' [outer WSANXTF2]' }
    elseif ($Kind -eq 'inner') { $kindText = ' [inner WSANXTF1]' }
    Write-Host ("{0}Metadata (human-readable){1}:" -f $Indent, $kindText)
    $seen = New-Object System.Collections.Generic.List[string]
    foreach ($spec in $fieldSpecs) {
        $prop = $null
        if ($null -ne $Metadata) { $prop = $Metadata.PSObject.Properties[$spec.Key] }
        if ($null -eq $prop) { continue }
        $seen.Add([string]$spec.Key)
        if ($spec.Key -eq 'size') {
            $bytes = [long]$prop.Value
            if ($bytes -ge 1GB) { $pretty = '{0:N2} GB' -f ($bytes / 1GB) }
            elseif ($bytes -ge 1MB) { $pretty = '{0:N2} MB' -f ($bytes / 1MB) }
            elseif ($bytes -ge 1KB) { $pretty = '{0:N2} KB' -f ($bytes / 1KB) }
            else { $pretty = '{0} bytes' -f $bytes }
            Write-Host ("{0}  {1,-18}: {2:N0} bytes ({3})" -f $Indent, ($spec.Label + ' '), $bytes, $pretty)
        } elseif ($prop.Value -is [bool]) {
            $boolText = if ([bool]$prop.Value) { 'true' } else { 'false' }
            Write-Host ("{0}  {1,-18}: {2}" -f $Indent, ($spec.Label + ' '), $boolText)
        } else {
            Write-Host ("{0}  {1,-18}: {2}" -f $Indent, ($spec.Label + ' '), $prop.Value)
        }
    }
    if ($null -ne $Metadata) {
        foreach ($p in @($Metadata.PSObject.Properties)) {
            if ($null -eq $p) { continue }
            if ($seen -contains [string]$p.Name) { continue }
            Write-Host ("{0}  {1,-18}: {2}" -f $Indent, ([string]$p.Name + ' '), $p.Value)
        }
    }
}

function Invoke-VerifySignedFile {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        $Cert,
        $Rsa,
        $ManifestObject
    )
    Write-Host ''
    Write-Host ("File: {0}" -f $FilePath) -ForegroundColor Cyan
    try {
        $magic = Get-WsaFooterMagic -Path $FilePath
        if ($magic -cne $script:WsaInnerMagic -and $magic -cne $script:WsaOuterMagic) {
            throw "File has no $($script:WsaInnerMagic)/$($script:WsaOuterMagic) signed footer; unsigned files are not valid"
        }

        # Show metadata extracted from the file's own footer in human-readable
        # form even if signature/standard validation later fails.
        $rawInfo = Read-WsaSignedFooter -Path $FilePath
        Show-WsaMetadataHuman -Metadata $rawInfo.Metadata -Kind $rawInfo.Kind -Indent '    '

        $verified = Assert-WsaSignedFileFooter -FilePath $FilePath -Rsa $Rsa -ManifestObject $ManifestObject
        $info = $verified.Info
        $metaSize = $verified.MetaSize
        Write-Host '  [PASS] WSA file signature and metadata verified' -ForegroundColor Green
        $kindLabel = if ($info.Kind -eq 'outer') {
            'outer WSANXTF2 (7z container)'
        } else {
            'inner WSANXTF1 (signed payload)'
        }
        $fieldCount = @($info.Metadata.PSObject.Properties.Name).Count
        Write-Host ("    Footer     : {0}" -f $kindLabel)
        Write-Host ("    Size       : {0} bytes (content {1}, footer {2}, signature {3})" -f $info.FileSize, $info.ContentLength, $info.FooterLen, $info.SigLen)
        Write-Host ("    Meta check : standard {0} fields, no forbidden fields, compression={1}, size={2}, name matches path" -f $fieldCount, $info.Metadata.compression, $metaSize)
        Write-Host ("    Signature  : RSA-SHA256 valid | cert={0} | thumbprint={1}" -f $Cert.Subject, $Cert.Thumbprint)
        Write-Host ("    Manifest   : {0}" -f $verified.ManifestSummary)
        return $true
    } catch {
        Write-Host ("  [FAIL] {0}" -f $_.Exception.Message) -ForegroundColor Red
        return $false
    }
}

try {
    if ($null -eq $Targets) { $Targets = @() }

    $cert = Get-WsaEmbeddedCert
    $rsa = [System.Security.Cryptography.X509Certificates.RSACertificateExtensions]::GetRSAPublicKey($cert)
    if ($null -eq $rsa) { throw 'Unable to read RSA public key from embedded certificate' }

    $manifestObject = $null
    if ($Offline) {
        $manifestLabel = '(offline - local footer metadata only)'
    } else {
        $manifestSource = if (-not [string]::IsNullOrWhiteSpace($Manifest)) { $Manifest } else { $script:DefaultManifestUrl }
        $manifestObject = Load-WsaManifest -Source $manifestSource
        $manifestLabel = $manifestObject.Source
    }

    Write-Host ''
    Write-Host '============================================================' -ForegroundColor DarkGray
    Write-Host ' DSA Next - Signed File Verifier' -ForegroundColor Cyan
    Write-Host (' Certificate : {0}' -f $cert.Subject)
    Write-Host (' Thumbprint  : {0}' -f $cert.Thumbprint)
    Write-Host (' Valid until : {0}' -f $cert.NotAfter.ToString('u'))
    Write-Host (' Manifest    : {0}' -f $manifestLabel)
    Write-Host '============================================================' -ForegroundColor DarkGray
    Write-Host 'Checks WSANXTF2 (outer 7z container) and WSANXTF1 (inner payload) footers locally with the embedded certificate.'
    Write-Host 'Compares footer metadata directly with the online manifest.json on GitHub by default; unsigned files are rejected.'
    Write-Host 'Usage: verify-signed-files.bat <file-or-folder> [<file-or-folder> ...] [-Manifest <local-or-url>] [-Offline]'

    $interactive = -not [Console]::IsInputRedirected
    $nextTargets = @($Targets)

    while ($true) {
        if ($nextTargets.Count -eq 0) {
            if (-not $interactive) { exit 2 }
            while ($true) {
                $entered = Read-Host 'Enter a file or folder path (drag & drop here; press Ctrl+C to exit)'
                if ([string]::IsNullOrWhiteSpace($entered)) { exit 2 }
                $candidate = $entered.Trim().Trim('"')
                if (Test-Path -LiteralPath $candidate) {
                    $nextTargets = @($candidate)
                    break
                }
                Write-Host ("Path not found: {0} - please try again." -f $candidate) -ForegroundColor Yellow
            }
        }

        $passCount = 0
        $failCount = 0
        $unsignedSkipped = 0

        foreach ($rawTarget in $nextTargets) {
            if ([string]::IsNullOrWhiteSpace($rawTarget)) { continue }
            $targetPath = $rawTarget.Trim().Trim('"')
            if (-not (Test-Path -LiteralPath $targetPath)) {
                Write-Host ''
                Write-Host ("[FAIL] Target not found: {0}" -f $targetPath) -ForegroundColor Red
                $failCount++
                continue
            }
            $item = Get-Item -LiteralPath $targetPath -ErrorAction Stop
            if ($item.PSIsContainer) {
                $files = @(Get-ChildItem -LiteralPath $item.FullName -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.FullName -notmatch '[\\/]\.git[\\/]' })
                if ($files.Count -eq 0) {
                    Write-Host ''
                    Write-Host ("Folder is empty: {0}" -f $item.FullName) -ForegroundColor Yellow
                    continue
                }
                $signedFound = 0
                foreach ($file in $files) {
                    $magic = Get-WsaFooterMagic -Path $file.FullName
                    if ($magic -ceq $script:WsaInnerMagic -or $magic -ceq $script:WsaOuterMagic) {
                        $signedFound++
                        if (Invoke-VerifySignedFile -FilePath $file.FullName -Cert $cert -Rsa $rsa -ManifestObject $manifestObject) {
                            $passCount++
                        } else {
                            $failCount++
                        }
                    } else {
                        $unsignedSkipped++
                    }
                }
                if ($signedFound -eq 0) {
                    Write-Host ''
                    Write-Host ("No signed WSANXTF1/WSANXTF2 files found in folder: {0}" -f $item.FullName) -ForegroundColor Yellow
                    $failCount++
                }
            } else {
                if (Invoke-VerifySignedFile -FilePath $item.FullName -Cert $cert -Rsa $rsa -ManifestObject $manifestObject) {
                    $passCount++
                } else {
                    $failCount++
                }
            }
        }

        Write-Host ''
        Write-Host '============================================================' -ForegroundColor DarkGray
        $summaryColor = if ($failCount -gt 0) { 'Red' } elseif ($passCount -gt 0) { 'Green' } else { 'Yellow' }
        Write-Host ("Summary: passed={0} failed={1} unsigned_skipped={2}" -f $passCount, $failCount, $unsignedSkipped) -ForegroundColor $summaryColor
        Write-Host '============================================================' -ForegroundColor DarkGray
        $exitCode = if ($failCount -gt 0) { 1 } elseif ($passCount -eq 0) { 2 } else { 0 }

        if (-not $interactive) { exit $exitCode }

        while ($true) {
            $entered = Read-Host 'Enter next file or folder path to check (drag & drop here; press Ctrl+C to exit)'
            if ([string]::IsNullOrWhiteSpace($entered)) { exit $exitCode }
            $candidate = $entered.Trim().Trim('"')
            if (Test-Path -LiteralPath $candidate) {
                $nextTargets = @($candidate)
                break
            }
            Write-Host ("Path not found: {0} - please try again." -f $candidate) -ForegroundColor Yellow
        }
        Write-Host ''
    }
} catch {
    Write-Host ''
    Write-Host ("ERROR: {0}" -f $_.Exception.Message) -ForegroundColor Red
    exit 1
}
