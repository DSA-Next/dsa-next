$ErrorActionPreference = 'Stop'

# Canonical signing domain separators (used only inside the signed digest
# input, never written into metadata JSON).
$script:WsaInnerScheme = 'dsa-next-inner-v1'
$script:WsaOuterScheme = 'dsa-next-outer-v1'
# File-level signed footer magics.
$script:WsaInnerMagic = 'WSANXTF1'
$script:WsaOuterMagic = 'WSANXTF2'
$script:WsaDefaultThumbprint = '4363C88D29B7E2B7015760885EF3AF97AAB455E6'
$script:WsaUtf8 = New-Object System.Text.UTF8Encoding($false)
$script:WsaStep = 0

$script:WsaForbiddenMetaFields = @(
    'certificate', 'public_key', 'thumbprint', 'certificate_sha256',
    'sha256', 'archive_sha256', 'modified_at', 'signature',
    'metadata_signature', 'content_signature', 'signature_algorithm',
    'metadata_version', 'scheme'
)

function Write-WsaStep {
    param(
        [Parameter(Mandatory = $true)][string]$Tag,
        [Parameter(Mandatory = $true)][string]$Status,
        [string]$Detail = ''
    )
    $script:WsaStep++
    $num = '{0:D2}' -f $script:WsaStep
    $line = ("  [{0}] {1,-22} {2}  {3}" -f $num, $Tag, $Status, $Detail).TrimEnd()
    $color = if ($Status -eq 'OK') { 'Green' } elseif ($Status -eq 'FAILED') { 'Red' } elseif ($Status -eq 'WAIT') { 'Yellow' } else { 'Gray' }
    Write-Host $line -ForegroundColor $color
}

function Get-WsaUtf8Bytes([string]$Text) {
    return $script:WsaUtf8.GetBytes($Text)
}

function Find-WsaSevenZip([string]$Explicit) {
    $candidates = New-Object System.Collections.Generic.List[string]
    if (-not [string]::IsNullOrWhiteSpace($Explicit)) { $candidates.Add($Explicit) }
    if (-not [string]::IsNullOrWhiteSpace($env:SEVENZIP)) { $candidates.Add($env:SEVENZIP) }
    foreach ($cmdName in @('7z.exe', '7z', '7zz.exe', '7zz', '7za.exe', '7za')) {
        $cmd = Get-Command $cmdName -ErrorAction SilentlyContinue
        if ($cmd -and $cmd.Source) { $candidates.Add($cmd.Source) }
    }
    foreach ($candidate in @(
        'D:\DSA-Next\assets\7z.exe',
        "$env:ProgramFiles\7-Zip\7z.exe",
        "${env:ProgramFiles(x86)}\7-Zip\7z.exe"
    )) {
        if ($candidate) { $candidates.Add($candidate) }
    }
    foreach ($candidate in $candidates) {
        if ($candidate -and (Test-Path -LiteralPath $candidate -PathType Leaf)) {
            return (Get-Item -LiteralPath $candidate).FullName
        }
    }
    throw '7z.exe not found. Pass -SevenZip or set SEVENZIP.'
}

function Get-WsaSigningKey([string]$Thumbprint) {
    if ([string]::IsNullOrWhiteSpace($Thumbprint)) { $Thumbprint = $script:WsaDefaultThumbprint }
    $cert = Get-Item -LiteralPath "Cert:\CurrentUser\My\$Thumbprint" -ErrorAction Stop
    if (-not $cert.HasPrivateKey) {
        throw "Code-signing certificate private key is missing for thumbprint $Thumbprint"
    }
    $rsa = [System.Security.Cryptography.X509Certificates.RSACertificateExtensions]::GetRSAPrivateKey($cert)
    if (-not $rsa) {
        throw "Unable to open RSA private key for thumbprint $Thumbprint"
    }
    return @{ Cert = $cert; Rsa = $rsa }
}

function Get-WsaSha256DigestWithSuffix {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        [byte[]]$Suffix,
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
                throw "File is shorter than expected while hashing: $FilePath"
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

function Invoke-WsaRsaSignDigest($Rsa, [byte[]]$Digest) {
    return $Rsa.SignHash(
        $Digest,
        [System.Security.Cryptography.HashAlgorithmName]::SHA256,
        [System.Security.Cryptography.RSASignaturePadding]::Pkcs1
    )
}

function Test-WsaRsaSignature($Cert, [byte[]]$Digest, [byte[]]$Signature) {
    if ($null -eq $Cert -or $null -eq $Digest -or $null -eq $Signature) { return $false }
    if ($Signature.Length -ne 384) { return $false }
    $pub = [System.Security.Cryptography.X509Certificates.RSACertificateExtensions]::GetRSAPublicKey($Cert)
    if (-not $pub) { return $false }
    try {
        return $pub.VerifyHash(
            $Digest,
            $Signature,
            [System.Security.Cryptography.HashAlgorithmName]::SHA256,
            [System.Security.Cryptography.RSASignaturePadding]::Pkcs1
        )
    } catch {
        return $false
    } finally {
        $pub.Dispose()
    }
}

function Get-WsaInnerCanonical([string]$DestinationPath, [string]$Path, [string]$Version, [long]$Size) {
    return (@($script:WsaInnerScheme, $DestinationPath, $Path, $Version, 'none', [string]$Size) -join "`n")
}

function Get-WsaOuterCanonical([string]$DestinationPath, [string]$Path, [string]$Version, [string]$ProductVersion, [string]$Compression, [long]$Size, [string]$Critical = '') {
    $lines = @($script:WsaOuterScheme, $DestinationPath, $Path, $Version, $ProductVersion, $Compression, [string]$Size)
    if (-not [string]::IsNullOrEmpty($Critical)) {
        if ($Critical -cne 'true' -and $Critical -cne 'false') {
            throw "Outer canonical critical value must be 'true' or 'false': $Critical"
        }
        $lines += $Critical
    }
    return ($lines -join "`n")
}

function Add-WsaUInt32($Stream, [uint32]$Value) {
    $bytes = [System.BitConverter]::GetBytes($Value)
    $Stream.Write($bytes, 0, $bytes.Length)
}

function Add-WsaBytes($Stream, [byte[]]$Bytes) {
    if ($Bytes -and $Bytes.Length -gt 0) {
        $Stream.Write($Bytes, 0, $Bytes.Length)
    }
}

function New-WsaFileFooter([byte[]]$MetadataBytes, [byte[]]$SignatureBytes, [string]$Magic) {
    $ms = New-Object System.IO.MemoryStream
    try {
        Add-WsaBytes $ms $MetadataBytes
        Add-WsaBytes $ms $SignatureBytes
        Add-WsaUInt32 $ms ([uint32]$MetadataBytes.Length)
        Add-WsaUInt32 $ms ([uint32]$SignatureBytes.Length)
        Add-WsaBytes $ms ([System.Text.Encoding]::ASCII.GetBytes($Magic))
        return $ms.ToArray()
    } finally {
        $ms.Dispose()
    }
}

function Read-WsaFileFooter([string]$Path, [string]$ExpectedMagic) {
    $size = [long](Get-Item -LiteralPath $Path -ErrorAction Stop).Length
    if ($size -lt 16) { throw "File is too small to contain a signed footer: $Path" }
    $fs = [System.IO.File]::Open($Path, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
    try {
        [void]$fs.Seek(-16, [System.IO.SeekOrigin]::End)
        $trailer = New-Object byte[] 16
        $read = $fs.Read($trailer, 0, 16)
        if ($read -ne 16) { throw "Unable to read footer trailer: $Path" }
        $magic = [System.Text.Encoding]::ASCII.GetString($trailer, 8, 8)
        if ($magic -cne $ExpectedMagic) {
            throw "Footer magic mismatch in ${Path}: found '$magic', expected '$ExpectedMagic'"
        }
        $metaLen = [long][System.BitConverter]::ToUInt32($trailer, 0)
        $sigLen = [long][System.BitConverter]::ToUInt32($trailer, 4)
        if ($metaLen -lt 2 -or $metaLen -gt 1048576) { throw "Invalid metadata length $metaLen in $Path" }
        if ($sigLen -ne 384) { throw "Invalid signature length $sigLen in $Path" }
        $footerLen = $metaLen + $sigLen + 16
        if ($footerLen -gt $size) { throw "Footer length exceeds file size in $Path" }
        $contentLen = $size - $footerLen
        [void]$fs.Seek(-$footerLen, [System.IO.SeekOrigin]::End)
        $footer = New-Object byte[] ([int]$footerLen)
        $offset = 0
        while ($offset -lt $footer.Length) {
            $n = $fs.Read($footer, $offset, $footer.Length - $offset)
            if ($n -le 0) { throw "Unexpected end of file while reading footer: $Path" }
            $offset += $n
        }
        $metaBytes = New-Object byte[] ([int]$metaLen)
        [Array]::Copy($footer, 0, $metaBytes, 0, [int]$metaLen)
        $sigBytes = New-Object byte[] ([int]$sigLen)
        [Array]::Copy($footer, [int]$metaLen, $sigBytes, 0, [int]$sigLen)
        $metaJson = [System.Text.Encoding]::UTF8.GetString($metaBytes)
        return [pscustomobject]@{
            FileSize      = $size
            ContentLength = $contentLen
            MetadataBytes = $metaBytes
            MetadataJson  = $metaJson
            Signature     = $sigBytes
        }
    } finally {
        $fs.Dispose()
    }
}

function Assert-WsaStandardMetadata {
    param(
        [Parameter(Mandatory = $true)]$Metadata,
        [Parameter(Mandatory = $true)][string]$Kind,
        [Parameter(Mandatory = $true)][string]$Name,
        [Parameter(Mandatory = $true)][string]$DestinationPath,
        [Parameter(Mandatory = $true)][string]$RepoPath,
        [Parameter(Mandatory = $true)][string]$Version,
        [Parameter(Mandatory = $true)][string]$Compression,
        [Parameter(Mandatory = $true)][long]$Size,
        [string]$ProductVersion = ''
    )
    foreach ($field in @($Metadata.PSObject.Properties.Name)) {
        if ($script:WsaForbiddenMetaFields -contains $field) {
            throw "$Kind metadata contains forbidden field '$field'"
        }
    }
    $expected = [ordered]@{
        name             = $Name
        destination_path = $DestinationPath
        path             = $RepoPath
        version          = $Version
        compression      = $Compression
        size             = $Size
    }
    if (-not [string]::IsNullOrWhiteSpace($ProductVersion)) {
        $expected['product_version'] = $ProductVersion
    }
    $actualFields = @($Metadata.PSObject.Properties.Name)
    if ($Kind -eq 'outer' -and ($actualFields -contains 'critical')) {
        if (-not ($Metadata.critical -is [bool])) {
            throw "outer metadata field 'critical' must be a boolean"
        }
        $expected['critical'] = [bool]$Metadata.critical
    }
    if ($actualFields.Count -ne $expected.Count) {
        throw ("$Kind metadata field set mismatch: found [{0}], expected [{1}]" -f ($actualFields -join ','), (($expected.Keys) -join ','))
    }
    foreach ($key in $expected.Keys) {
        if (-not ($Metadata.PSObject.Properties.Name -contains $key)) {
            throw "$Kind metadata is missing field '$key'"
        }
        $actual = $Metadata.$key
        if ($actual -is [bool]) {
            if ([bool]$actual -ne [bool]$expected[$key]) {
                throw "$Kind metadata '$key' mismatch: got $actual, expected $($expected[$key])"
            }
        } elseif ($actual -is [long] -or $actual -is [int]) {
            if ([long]$actual -ne [long]$expected[$key]) {
                throw "$Kind metadata '$key' mismatch: got $actual, expected $($expected[$key])"
            }
        } else {
            if ([string]$actual -cne [string]$expected[$key]) {
                throw "$Kind metadata '$key' mismatch: got '$actual', expected '$($expected[$key])'"
            }
        }
    }
}

function Write-WsaFileFromStream($Stream, [string]$DestinationPath) {
    $parent = [System.IO.Path]::GetDirectoryName($DestinationPath)
    if (-not [string]::IsNullOrWhiteSpace($parent)) {
        [void][System.IO.Directory]::CreateDirectory($parent)
    }
    $fs = [System.IO.File]::Open($DestinationPath, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write, [System.IO.FileShare]::None)
    try {
        $Stream.Position = 0
        $Stream.CopyTo($fs)
        $fs.Flush()
    } finally {
        $fs.Dispose()
    }
}

function New-WsaSignedContainer {
    param(
        [Parameter(Mandatory = $true)][string]$SourceFile,
        [Parameter(Mandatory = $true)][string]$Version,
        [Parameter(Mandatory = $true)][string]$RepoPath,
        [string]$DestinationPath = '/',
        [string]$ProductVersion = '2407.40000.4.0',
        [string]$Thumbprint = '',
        [string]$SevenZip = '',
        [Parameter(Mandatory = $true)][string]$OutputFile,
        [string]$TempRoot = '',
        [switch]$Critical
    )

    $script:WsaStep = 0
    $sourceItem = Get-Item -LiteralPath $SourceFile -ErrorAction Stop
    if ($sourceItem.PSIsContainer) { throw "Input must be a file, not a directory: $SourceFile" }
    $sourcePath = $sourceItem.FullName
    $originalSize = [long]$sourceItem.Length
    if ([string]::IsNullOrWhiteSpace($Version)) { throw 'Version is required' }
    $RepoPath = $RepoPath.Replace('\', '/').TrimStart('/')
    if ([string]::IsNullOrWhiteSpace($RepoPath)) { throw 'Repository path is required' }
    if ([string]::IsNullOrWhiteSpace($DestinationPath)) { $DestinationPath = '/' }
    if ([string]::IsNullOrWhiteSpace($ProductVersion)) { $ProductVersion = '2407.40000.4.0' }
    if ([string]::IsNullOrWhiteSpace($Thumbprint)) { $Thumbprint = $script:WsaDefaultThumbprint }
    $seven = Find-WsaSevenZip $SevenZip
    $key = Get-WsaSigningKey $Thumbprint
    $cert = $key.Cert
    $fileName = [System.IO.Path]::GetFileName($RepoPath)
    if ([string]::IsNullOrWhiteSpace($fileName)) { throw "Invalid repository path: $RepoPath" }

    # Confirm the source can actually be opened read-only before signing.
    try {
        $probe = [System.IO.File]::Open($sourcePath, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
        $probe.Dispose()
    } catch {
        throw "Unable to read source file ${sourcePath}: $($_.Exception.Message)"
    }
    Write-WsaStep 'SOURCE_READ' 'OK' ("bytes={0} mode=read-only path={1}" -f $originalSize, $sourcePath)

    if ([string]::IsNullOrWhiteSpace($TempRoot)) {
        $TempRoot = [System.IO.Path]::GetTempPath()
    }
    $work = Join-Path $TempRoot ("wsa-sign-" + [Guid]::NewGuid().ToString('N'))
    $payloadDir = Join-Path $work 'payload'
    [void][System.IO.Directory]::CreateDirectory($payloadDir)
    $tmpOutput = "$OutputFile.tmp-" + [Guid]::NewGuid().ToString('N')

    try {
        # ---- Inner metadata (basic info + version only) -------------------
        $innerMeta = [ordered]@{
            name             = $fileName
            destination_path = $DestinationPath
            path             = $RepoPath
            version          = [string]$Version
            compression      = 'none'
            size             = $originalSize
        }
        Write-WsaStep 'INNER_META_PREPARE' 'OK' ("fields={0} (no certificate/hash/signature fields)" -f (($innerMeta.Keys) -join ','))
        $innerMetaJson = ($innerMeta | ConvertTo-Json -Compress -Depth 5)
        $innerMetaBytes = Get-WsaUtf8Bytes $innerMetaJson
        $innerMetaCheck = $innerMetaJson | ConvertFrom-Json
        Assert-WsaStandardMetadata -Metadata $innerMetaCheck -Kind 'inner' -Name $fileName `
            -DestinationPath $DestinationPath -RepoPath $RepoPath -Version ([string]$Version) `
            -Compression 'none' -Size $originalSize
        Write-WsaStep 'INNER_META_VERIFY' 'OK' ("name={0} path={1} destination={2} version={3} compression=none size={4}" -f $fileName, $RepoPath, $DestinationPath, $Version, $originalSize)

        # ---- Inner file-level signature over payload bytes + canonical ----
        $innerCanonical = Get-WsaInnerCanonical $DestinationPath $RepoPath ([string]$Version) $originalSize
        $innerCanonicalBytes = Get-WsaUtf8Bytes $innerCanonical
        $innerDigest = Get-WsaSha256DigestWithSuffix -FilePath $sourcePath -Suffix $innerCanonicalBytes
        $innerSignature = Invoke-WsaRsaSignDigest $key.Rsa $innerDigest
        Write-WsaStep 'INNER_FILE_SIGN' 'OK' ("algorithm=RSA-SHA256 input=file bytes + canonical metadata signature_bytes={0}" -f $innerSignature.Length)
        if (-not (Test-WsaRsaSignature $cert $innerDigest $innerSignature)) {
            throw 'Inner file signature verification failed against the public certificate'
        }
        Write-WsaStep 'INNER_SIGN_VERIFY' 'OK' ("embedded public key verified file signature thumbprint={0}" -f $cert.Thumbprint)

        # ---- Inner footer injection ---------------------------------------
        $innerFooter = New-WsaFileFooter $innerMetaBytes $innerSignature $script:WsaInnerMagic
        $innerSignedPath = Join-Path $payloadDir $fileName
        $outFs = [System.IO.File]::Open($innerSignedPath, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write, [System.IO.FileShare]::None)
        try {
            $inFs = [System.IO.File]::Open($sourcePath, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
            try {
                $inFs.CopyTo($outFs)
            } finally {
                $inFs.Dispose()
            }
            $outFs.Write($innerFooter, 0, $innerFooter.Length)
            $outFs.Flush()
        } finally {
            $outFs.Dispose()
        }
        $innerSignedSize = [long](Get-Item -LiteralPath $innerSignedPath).Length
        Write-WsaStep 'INNER_FOOTER_INJECT' 'OK' ("magic={0} metadata_bytes={1} signature_bytes={2} total_bytes={3}" -f $script:WsaInnerMagic, $innerMetaBytes.Length, $innerSignature.Length, $innerSignedSize)

        # ---- Read back and verify the inner footer ------------------------
        $innerRead = Read-WsaFileFooter -Path $innerSignedPath -ExpectedMagic $script:WsaInnerMagic
        if ($innerRead.ContentLength -ne $originalSize) {
            throw "Inner footer content length mismatch: $($innerRead.ContentLength) / $originalSize"
        }
        $innerReadMeta = $innerRead.MetadataJson | ConvertFrom-Json
        Assert-WsaStandardMetadata -Metadata $innerReadMeta -Kind 'inner' -Name $fileName `
            -DestinationPath $DestinationPath -RepoPath $RepoPath -Version ([string]$Version) `
            -Compression 'none' -Size $innerRead.ContentLength
        $innerReadCanonical = Get-WsaInnerCanonical $DestinationPath $RepoPath ([string]$Version) $innerRead.ContentLength
        $innerReadDigest = Get-WsaSha256DigestWithSuffix -FilePath $innerSignedPath -Suffix (Get-WsaUtf8Bytes $innerReadCanonical) -Length $innerRead.ContentLength
        if (-not (Test-WsaRsaSignature $cert $innerReadDigest $innerRead.Signature)) {
            throw 'Inner footer file signature verification failed'
        }
        Write-WsaStep 'INNER_FOOTER_VERIFY' 'OK' ("magic={0} version={1} payload_bytes={2} signature verified" -f $script:WsaInnerMagic, $innerReadMeta.version, $innerRead.ContentLength)

        # ---- 7z compression of the inner-signed payload -------------------
        $coreArchive = Join-Path $work 'core.7z'
        Push-Location -LiteralPath $payloadDir
        try {
            $sevenOutput = & $seven a -t7z -mx=7 -mmt=4 -md=32m -bd -y $coreArchive $fileName 2>&1
            if ($LASTEXITCODE -ne 0) {
                throw ("7z compression failed for {0}:`n{1}" -f $RepoPath, ($sevenOutput -join "`n"))
            }
        } finally {
            Pop-Location
        }
        if (-not (Test-Path -LiteralPath $coreArchive -PathType Leaf)) {
            throw "7z compression did not produce an archive for $RepoPath"
        }
        $coreSize = [long](Get-Item -LiteralPath $coreArchive).Length
        Write-WsaStep 'COMPRESS_7Z' 'OK' ("format=7z method=LZMA2 archive_bytes={0}" -f $coreSize)

        # ---- Size check: original vs compressed ---------------------------
        if ($coreSize -le 0) { throw '7z archive is empty' }
        $sigFs = [System.IO.File]::Open($coreArchive, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
        try {
            $magicBuf = New-Object byte[] 6
            if ($sigFs.Read($magicBuf, 0, 6) -ne 6 -or [BitConverter]::ToString($magicBuf) -ne '37-7A-BC-AF-27-1C') {
                throw 'Compressed core does not start with the 7z signature'
            }
        } finally {
            $sigFs.Dispose()
        }
        $ratioPct = if ($originalSize -gt 0) { [Math]::Round(($coreSize / [double]$originalSize) * 100.0, 1) } else { 0.0 }
        Write-WsaStep 'SIZE_CHECK' 'OK' ("original_bytes={0} compressed_bytes={1} ratio={2}%" -f $originalSize, $coreSize, $ratioPct)

        # ---- Outer metadata (basic info + version only) -------------------
        $isCritical = [bool]$Critical
        $critText = if ($isCritical) { 'true' } else { 'false' }
        $outerMeta = [ordered]@{
            name             = $fileName
            destination_path = $DestinationPath
            path             = $RepoPath
            version          = [string]$Version
            product_version  = [string]$ProductVersion
            compression      = '7z'
            size             = $originalSize
            critical         = $isCritical
        }
        Write-WsaStep 'OUTER_META_PREPARE' 'OK' ("fields={0} (no certificate/hash/signature fields)" -f (($outerMeta.Keys) -join ','))
        $outerMetaJson = ($outerMeta | ConvertTo-Json -Compress -Depth 5)
        $outerMetaBytes = Get-WsaUtf8Bytes $outerMetaJson
        $outerMetaCheck = $outerMetaJson | ConvertFrom-Json
        Assert-WsaStandardMetadata -Metadata $outerMetaCheck -Kind 'outer' -Name $fileName `
            -DestinationPath $DestinationPath -RepoPath $RepoPath -Version ([string]$Version) `
            -Compression '7z' -Size $originalSize -ProductVersion ([string]$ProductVersion)
        Write-WsaStep 'OUTER_META_VERIFY' 'OK' ("name={0} path={1} destination={2} version={3} product_version={4} compression=7z size={5} critical={6}" -f $fileName, $RepoPath, $DestinationPath, $Version, $ProductVersion, $originalSize, $critText)

        # ---- Outer file-level signature over 7z core + canonical ----------
        $outerCanonical = Get-WsaOuterCanonical $DestinationPath $RepoPath ([string]$Version) ([string]$ProductVersion) '7z' $originalSize $critText
        $outerCanonicalBytes = Get-WsaUtf8Bytes $outerCanonical
        $outerDigest = Get-WsaSha256DigestWithSuffix -FilePath $coreArchive -Suffix $outerCanonicalBytes
        $outerSignature = Invoke-WsaRsaSignDigest $key.Rsa $outerDigest
        Write-WsaStep 'OUTER_FILE_SIGN' 'OK' ("algorithm=RSA-SHA256 input=7z core bytes + canonical metadata signature_bytes={0}" -f $outerSignature.Length)
        if (-not (Test-WsaRsaSignature $cert $outerDigest $outerSignature)) {
            throw 'Outer file signature verification failed against the public certificate'
        }
        Write-WsaStep 'OUTER_SIGN_VERIFY' 'OK' ("embedded public key verified file signature thumbprint={0}" -f $cert.Thumbprint)

        # ---- Outer footer injection ---------------------------------------
        $outerFooter = New-WsaFileFooter $outerMetaBytes $outerSignature $script:WsaOuterMagic
        $outParent = [System.IO.Path]::GetDirectoryName($OutputFile)
        if (-not [string]::IsNullOrWhiteSpace($outParent)) {
            [void][System.IO.Directory]::CreateDirectory($outParent)
        }
        $finalFs = [System.IO.File]::Open($tmpOutput, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write, [System.IO.FileShare]::None)
        try {
            $coreFs = [System.IO.File]::Open($coreArchive, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
            try {
                $coreFs.CopyTo($finalFs)
            } finally {
                $coreFs.Dispose()
            }
            $finalFs.Write($outerFooter, 0, $outerFooter.Length)
            $finalFs.Flush()
        } finally {
            $finalFs.Dispose()
        }
        $tmpSize = [long](Get-Item -LiteralPath $tmpOutput).Length
        Write-WsaStep 'OUTER_FOOTER_INJECT' 'OK' ("magic={0} metadata_bytes={1} signature_bytes={2} container_bytes={3}" -f $script:WsaOuterMagic, $outerMetaBytes.Length, $outerSignature.Length, $tmpSize)

        # ---- Read back and verify the outer footer ------------------------
        $outerRead = Read-WsaFileFooter -Path $tmpOutput -ExpectedMagic $script:WsaOuterMagic
        if ($outerRead.ContentLength -ne $coreSize) {
            throw "Outer footer 7z core length mismatch: $($outerRead.ContentLength) / $coreSize"
        }
        $outerReadMeta = $outerRead.MetadataJson | ConvertFrom-Json
        Assert-WsaStandardMetadata -Metadata $outerReadMeta -Kind 'outer' -Name $fileName `
            -DestinationPath $DestinationPath -RepoPath $RepoPath -Version ([string]$Version) `
            -Compression '7z' -Size $originalSize -ProductVersion ([string]$ProductVersion)
        if (-not (@($outerReadMeta.PSObject.Properties.Name) -contains 'critical')) {
            throw 'Outer footer is missing the critical flag'
        }
        if ([bool]$outerReadMeta.critical -ne $isCritical) {
            throw 'Outer footer critical flag mismatch'
        }
        $outerReadCrit = if ([bool]$outerReadMeta.critical) { 'true' } else { 'false' }
        $outerReadCanonical = Get-WsaOuterCanonical $DestinationPath $RepoPath ([string]$Version) ([string]$ProductVersion) '7z' $originalSize $outerReadCrit
        $outerReadDigest = Get-WsaSha256DigestWithSuffix -FilePath $tmpOutput -Suffix (Get-WsaUtf8Bytes $outerReadCanonical) -Length $outerRead.ContentLength
        if (-not (Test-WsaRsaSignature $cert $outerReadDigest $outerRead.Signature)) {
            throw 'Outer footer file signature verification failed'
        }
        Write-WsaStep 'OUTER_FOOTER_VERIFY' 'OK' ("magic={0} version={1} product_version={2} core_bytes={3} signature verified" -f $script:WsaOuterMagic, $outerReadMeta.version, $outerReadMeta.product_version, $outerRead.ContentLength)

        if (Test-Path -LiteralPath $OutputFile) {
            Remove-Item -LiteralPath $OutputFile -Force
        }
        Move-Item -LiteralPath $tmpOutput -Destination $OutputFile -Force

        return [pscustomobject]@{
            Path            = $RepoPath
            Version         = [string]$Version
            ProductVersion  = [string]$ProductVersion
            Size            = $originalSize
            ArchiveSize     = $tmpSize
            Critical        = $isCritical
            OutputFile      = (Get-Item -LiteralPath $OutputFile).FullName
            InnerSignature  = [Convert]::ToBase64String($innerSignature)
            OuterSignature  = [Convert]::ToBase64String($outerSignature)
        }
    } finally {
        if (-not [string]::IsNullOrWhiteSpace($tmpOutput) -and (Test-Path -LiteralPath $tmpOutput)) {
            Remove-Item -LiteralPath $tmpOutput -Force -ErrorAction SilentlyContinue
        }
        if (Test-Path -LiteralPath $work) {
            Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
}
