param(
    [Parameter(Position = 0)]
    [Alias('SourcePath', 'SourceDir', 'Directory', 'Folder', 'File')]
    [string]$Source = '',

    [Parameter(Position = 1)]
    [Alias('Ver')]
    [string]$Version = '',

    [Parameter(Position = 2)]
    [string]$DestinationPath = '',

    [string]$ProductVersion = '',
    [string]$RepoPath = '',
    [string]$HostRepo = '',
    [string]$Branch = 'main',
    [int]$MaxAttempts = 5,
    [int]$TimeoutMinutes = 20,
    [int]$PollSeconds = 5,
    [string]$Thumbprint = '',
    [string]$SevenZip = '',
    [string]$OutputDir = '',
    [switch]$All,
    [switch]$NoUpload,
    [switch]$Critical
)

$ErrorActionPreference = 'Stop'
try {
    [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
    $OutputEncoding = New-Object System.Text.UTF8Encoding($false)
} catch {
}

$script:CommitName = 'CYBER-BUDDY'
$script:CommitEmail = '233571271+gshellmr-code@users.noreply.github.com'
$script:WorkflowFile = 'update-manifest.yml'
$script:DefaultHostRepo = 'DSA-Next/dsa-next-file-host'
$script:Branch = if ([string]::IsNullOrWhiteSpace($Branch)) { 'main' } else { $Branch.Trim() }
$script:LfsThresholdBytes = 40MB
$script:ForbiddenManifestEntryFields = @(
    'destination_path', 'sha256', 'archive_sha256', 'modified_at',
    'signature', 'signature_algorithm', 'metadata_signature',
    'content_signature', 'certificate', 'certificate_sha256',
    'certificate_thumbprint', 'public_key', 'metadata_version', 'scheme'
)
$script:ForbiddenManifestTopFields = @('schema_version', 'signing', 'version')
$script:SessionFileName = 'workdone.json'
$script:ActiveSession = $null
$script:SessionPath = ''
$script:SessionDoneIndex = $null

# Full DSA Next payload structure (matches dist\DSA Next and the image/kernel
# staging layout). Each entry is the repository-relative path and therefore
# the install path under the manifest top-level destination_path (no per-file
# destination_path needed). Versioned Android image files under
# images/images/<version>/ are resolved at runtime by Get-DsaImageVersionForFolder.
$script:WsaSourceStructure = @(
    'assets/7z.dll',
    'assets/7z.exe',
    'assets/fonts/Inter-Bold.ttf',
    'assets/fonts/Inter-LICENSE.txt',
    'assets/fonts/Inter-Medium.ttf',
    'assets/fonts/Inter-Regular.ttf',
    'assets/fonts/Inter-SemiBold.ttf',
    'assets/icon-exe.ico',
    'assets/icon-exe.png',
    'assets/icon.ico',
    'assets/icon.png',
    'assets/ui_icons/about_bmc.png',
    'assets/ui_icons/about_github.png',
    'assets/ui_icons/about_youtube.png',
    'assets/ui_icons/clone.png',
    'assets/ui_icons/cpu_chip.png',
    'assets/ui_icons/github.png',
    'assets/ui_icons/heart_red.png',
    'assets/ui_icons/magisk.png',
    'assets/ui_icons/multi_window.png',
    'assets/ui_icons/permissions.png',
    'assets/ui_icons/restart.png',
    'assets/ui_icons/star_gold.png',
    'assets/ui_icons/zoom_reset.png',
    'assets/wallpaper/lanterns-dusk.mp4',
    'assets/wallpaper/lanterns-dusk.png',
    'assets/wallpaper/rengoku-flame.mp4',
    'assets/wallpaper/rengoku-flame.png',
    'assets/wallpaper/sakura-blossom.mp4',
    'assets/wallpaper/sakura-blossom.png',
    'assets/wallpaper/shibuya-rain.mp4',
    'assets/wallpaper/shibuya-rain.png',
    'dsa-app-window.exe',
    'dsa-app.exe',
    'dsa-gfx.exe',
    'dsa-hostd.exe',
    'dsa-hostd.json',
    'dsa-kernel.exe',
    'dsa-next-window.exe',
    'dsa-notice.exe',
    'dsa-portable.exe',
    'dsa-process.exe',
    'dsa-tray.exe',
    'dsa-wm.exe',
    'dsa.exe',
    'dsa.ico',
    'installed-package.json',
    'kernel/vmlinux',
    'settings/DsaSettings.exe'
)
$script:WsaStructureCache = $null

# Versioned Android image files (always installed under images\images\<version>\)
# and the kernel payload path. The version comes from a sibling image.json, the
# images/images/<version> folder path, or a version-shaped folder name.
$script:DsaImageFileNames = @(
    'image.json',
    'image.json.sig',
    'system.vhdx',
    'initrd.img',
    'apps.zip',
    'arm-translation.zip',
    'notice.html.gz',
    'notice.xml.gz',
    'notice.txt'
)
$script:DsaImageVersion = ''

function Test-DsaImageFileName {
    param([string]$Name)
    if ([string]::IsNullOrWhiteSpace($Name)) { return $false }
    return ($script:DsaImageFileNames -contains $Name.ToLowerInvariant())
}

function Get-DsaImageVersionForFolder {
    param([string]$FolderPath)
    if ([string]::IsNullOrWhiteSpace($FolderPath)) { return $null }
    $json = Join-Path $FolderPath 'image.json'
    if (Test-Path -LiteralPath $json -PathType Leaf) {
        try {
            $obj = Get-Content -Raw -LiteralPath $json | ConvertFrom-Json
            if ($obj -and (Test-WsaHasProperty $obj 'version') -and -not [string]::IsNullOrWhiteSpace([string]$obj.version)) {
                return ([string]$obj.version).Trim()
            }
        } catch { }
    }
    try {
        $norm = ([System.IO.Path]::GetFullPath($FolderPath)).TrimEnd('\', '/').Replace('\', '/')
    } catch {
        return $null
    }
    $m = [regex]::Match($norm, '/images/images/([^/]+)$', [System.Text.RegularExpressions.RegexOptions]::IgnoreCase)
    if ($m.Success) { return $m.Groups[1].Value }
    $name = Split-Path -Leaf $FolderPath
    if ($name -match '^\d+(\.\d+)+([-.][A-Za-z0-9._-]+)?$') { return $name }
    return $null
}

function Get-WsaStructureMaps {
    if ($null -ne $script:WsaStructureCache) { return $script:WsaStructureCache }
    $byName = @{}
    $dirs = @{}
    foreach ($item in $script:WsaSourceStructure) {
        $rel = ([string]$item).Replace('\', '/').Trim('/')
        if ([string]::IsNullOrWhiteSpace($rel)) { continue }
        $name = [System.IO.Path]::GetFileName($rel)
        $key = $name.ToLowerInvariant()
        if (-not $byName.ContainsKey($key)) {
            $byName[$key] = New-Object System.Collections.Generic.List[string]
        }
        if (-not $byName[$key].Contains($rel)) { $byName[$key].Add($rel) }
        $parts = $rel.Split('/')
        for ($i = 1; $i -lt $parts.Length; $i++) {
            $dir = ($parts[0..($i - 1)] -join '/')
            $dkey = $dir.ToLowerInvariant()
            if (-not $dirs.ContainsKey($dkey)) { $dirs[$dkey] = $dir }
        }
    }
    $script:WsaStructureCache = [pscustomobject]@{
        ByName = $byName
        Dirs   = $dirs
    }
    return $script:WsaStructureCache
}

function Get-WsaKnownPathSuffixMatch {
    param([string]$FullPath)
    if ([string]::IsNullOrWhiteSpace($FullPath)) { return $null }
    $norm = ([System.IO.Path]::GetFullPath($FullPath)).Replace('\', '/')
    $best = $null
    foreach ($item in $script:WsaSourceStructure) {
        $rel = ([string]$item).Replace('\', '/').Trim('/')
        $suffix = '/' + $rel
        if ($norm.Length -ge $suffix.Length -and
            $norm.Substring($norm.Length - $suffix.Length).Equals($suffix, [System.StringComparison]::OrdinalIgnoreCase)) {
            if ($null -eq $best -or $rel.Length -gt $best.Length) { $best = $rel }
        }
    }
    return $best
}

function Get-WsaKnownDirectorySuffix {
    param([string]$FolderPath)
    if ([string]::IsNullOrWhiteSpace($FolderPath)) { return $null }
    $norm = ([System.IO.Path]::GetFullPath($FolderPath)).TrimEnd('\', '/').Replace('\', '/')
    $maps = Get-WsaStructureMaps
    $best = $null
    foreach ($kv in $maps.Dirs.GetEnumerator()) {
        $dir = [string]$kv.Value
        $suffix = '/' + $dir
        if ($norm.Length -ge $suffix.Length -and
            $norm.Substring($norm.Length - $suffix.Length).Equals($suffix, [System.StringComparison]::OrdinalIgnoreCase)) {
            if ($null -eq $best -or $dir.Length -gt $best.Length) { $best = $dir }
        }
    }
    return $best
}

function Resolve-WsaAutoRepoPath {
    param([string]$FilePath)
    $full = [System.IO.Path]::GetFullPath($FilePath)
    $norm = $full.Replace('\', '/')
    $fileName = [System.IO.Path]::GetFileName($full)
    # 0. DSA Next kernel and versioned Android image files
    #    (images/images/<version>/image.json, system.vhdx, initrd.img, apps.zip, ...).
    if ($fileName -ieq 'vmlinux') {
        return [pscustomobject]@{ Path = 'kernel/vmlinux'; Candidates = @(); Reason = 'kernel' }
    }
    if (Test-DsaImageFileName $fileName) {
        $version = Get-DsaImageVersionForFolder (Split-Path -Parent $full)
        if (-not [string]::IsNullOrWhiteSpace($version)) {
            return [pscustomobject]@{ Path = ('images/images/' + $version + '/' + $fileName); Candidates = @(); Reason = 'image' }
        }
    }
    # 1. Known full relative path suffix from the DSA Next structure.
    $known = Get-WsaKnownPathSuffixMatch -FullPath $full
    if (-not [string]::IsNullOrWhiteSpace($known)) {
        return [pscustomobject]@{ Path = $known; Candidates = @(); Reason = 'structure' }
    }
    # 2. Known DSA Next directory suffix (also supports new/renamed files inside
    #    an existing folder like assets/ui_icons/new.png).
    $knownDir = Get-WsaKnownDirectorySuffix -FolderPath (Split-Path -Parent $full)
    if (-not [string]::IsNullOrWhiteSpace($knownDir)) {
        $path = ($knownDir.Trim('/') + '/' + $fileName)
        return [pscustomobject]@{ Path = $path; Candidates = @(); Reason = 'folder' }
    }
    # 3. Strictly file-name based mapping so Downloads/Documents files work too.
    $maps = Get-WsaStructureMaps
    $key = if ($null -eq $fileName) { '' } else { $fileName.ToLowerInvariant() }
    if (-not [string]::IsNullOrWhiteSpace($key) -and $maps.ByName.ContainsKey($key)) {
        $cands = @($maps.ByName[$key])
        if ($cands.Count -eq 1) {
            return [pscustomobject]@{ Path = [string]$cands[0]; Candidates = @(); Reason = 'filename' }
        }
        return [pscustomobject]@{ Path = $null; Candidates = $cands; Reason = 'ambiguous' }
    }
    return [pscustomobject]@{ Path = $null; Candidates = @(); Reason = 'unknown' }
}

# ---------------------------------------------------------------------------
# Generic helpers
# ---------------------------------------------------------------------------
function ConvertTo-WsaInputText {
    param([string]$Text)
    if ($null -eq $Text) { return '' }
    return $Text.Trim().Trim('"').Trim()
}

function Invoke-WsaNative {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        [string[]]$Arguments = @(),
        [switch]$AllowFailure
    )
    $oldEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $output = & $FilePath @Arguments 2>&1
        $exitCode = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $oldEap
    }
    $lines = New-Object System.Collections.Generic.List[string]
    foreach ($line in @($output)) {
        if ($null -ne $line) {
            $lines.Add([string]$line)
        }
    }
    $lineArray = $lines.ToArray()
    $result = [pscustomobject]@{
        ExitCode = $exitCode
        Lines    = $lineArray
        Text     = ($lineArray -join "`n")
    }
    if (-not $AllowFailure -and $exitCode -ne 0) {
        throw ("Command failed ({0}): {1} {2}`n{3}" -f $exitCode, $FilePath, ($Arguments -join ' '), $result.Text)
    }
    return $result
}

function Invoke-WsaGh {
    param([string[]]$GhArgs = @(), [switch]$AllowFailure)
    $oldPrompt = $env:GH_PROMPT_DISABLED
    $oldPager = $env:GH_PAGER
    $env:GH_PROMPT_DISABLED = '1'
    $env:GH_PAGER = 'cat'
    try {
        return Invoke-WsaNative -FilePath 'gh' -Arguments $GhArgs -AllowFailure:$AllowFailure
    } finally {
        if ($null -eq $oldPrompt) { Remove-Item Env:\GH_PROMPT_DISABLED -ErrorAction SilentlyContinue } else { $env:GH_PROMPT_DISABLED = $oldPrompt }
        if ($null -eq $oldPager) { Remove-Item Env:\GH_PAGER -ErrorAction SilentlyContinue } else { $env:GH_PAGER = $oldPager }
    }
}

function Invoke-WsaGhApi {
    param(
        [string]$Method = 'GET',
        [Parameter(Mandatory = $true)][string]$Endpoint,
        [string]$Accept = 'application/vnd.github+json',
        $Body = $null,
        [string]$TempDir = '',
        [switch]$AllowFailure
    )
    $ghArgs = @('api', '--method', $Method)
    if (-not [string]::IsNullOrWhiteSpace($Accept)) {
        $ghArgs += @('-H', "Accept: $Accept")
    }
    $bodyFile = $null
    if ($null -ne $Body) {
        if ([string]::IsNullOrWhiteSpace($TempDir)) { $TempDir = $script:ApiWorkDir }
        $bodyFile = Join-Path $TempDir ("gh-api-body-" + [Guid]::NewGuid().ToString('N') + '.json')
        $json = if ($Body -is [string]) { [string]$Body } else { $Body | ConvertTo-Json -Depth 20 -Compress }
        $utf8 = New-Object System.Text.UTF8Encoding($false)
        [System.IO.File]::WriteAllText($bodyFile, $json, $utf8)
        $ghArgs += @('--input', $bodyFile)
    }
    $ghArgs += $Endpoint
    try {
        return Invoke-WsaGh -GhArgs $ghArgs -AllowFailure:$AllowFailure
    } finally {
        if ($bodyFile -and (Test-Path -LiteralPath $bodyFile)) {
            Remove-Item -LiteralPath $bodyFile -Force -ErrorAction SilentlyContinue
        }
    }
}

function ConvertFrom-WsaGhJson {
    param($Result, [string]$What)
    if ($Result.ExitCode -ne 0) {
        throw ("{0} failed (exit {1}): {2}" -f $What, $Result.ExitCode, $Result.Text.Trim())
    }
    $text = [string]$Result.Text
    if ([string]::IsNullOrWhiteSpace($text)) { return $null }
    try {
        return ($text | ConvertFrom-Json)
    } catch {
        throw ("{0} returned invalid JSON: {1}" -f $What, $_.Exception.Message)
    }
}

function Test-WsaHasProperty {
    param($Object, [string]$Name)
    if ($null -eq $Object) { return $false }
    return ($null -ne $Object.PSObject.Properties[$Name])
}

function Show-WsaMetadataHuman {
    param(
        [Parameter(Mandatory = $true)]$Metadata,
        [string]$Title = 'Metadata (human-readable):',
        [string]$Kind = '',
        [string]$Indent = '  '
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
    Write-Host ("{0}{1}{2}" -f $Indent, $Title, $kindText)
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

function Show-WsaSignedContainerMetadataHuman {
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [string]$Indent = '  '
    )
    if (-not (Get-Command Read-WsaFileFooter -ErrorAction SilentlyContinue)) { return }
    try {
        $read = Read-WsaFileFooter -Path $Path -ExpectedMagic $script:WsaOuterMagic
        $meta = $read.MetadataJson | ConvertFrom-Json
        Show-WsaMetadataHuman -Metadata $meta -Title 'Signed container metadata (human-readable):' -Kind 'outer' -Indent $Indent
    } catch {
        Write-Host ("{0}Metadata display unavailable: {1}" -f $Indent, $_.Exception.Message) -ForegroundColor Yellow
    }
}

function Resolve-WsaHostSlug {
    param([string]$Value)
    if ([string]::IsNullOrWhiteSpace($Value)) { $Value = $script:DefaultHostRepo }
    $v = $Value.Trim().Trim('"')
    if ($v -match 'github\.com[:/](?<slug>[^/\s]+/[^/\s]+?)(?:\.git)?/?$') {
        return $Matches['slug']
    }
    if ($v -match '^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$') {
        return $v
    }
    throw "Invalid -HostRepo '$Value'. Use a GitHub owner/repo slug such as $($script:DefaultHostRepo); local host clones are not used."
}

# ---------------------------------------------------------------------------
# Paths, jobs, signing folder
# ---------------------------------------------------------------------------
function Test-DsaPayloadRoot {
    param([string]$FolderPath)
    if ([string]::IsNullOrWhiteSpace($FolderPath)) { return $false }
    return ((Test-Path -LiteralPath (Join-Path $FolderPath 'dsa-hostd.json') -PathType Leaf) -or
            (Test-Path -LiteralPath (Join-Path $FolderPath 'installed-package.json') -PathType Leaf))
}

function Resolve-WsaPayloadFolder {
    param([string]$FolderPath)
    $full = (Get-Item -LiteralPath $FolderPath -Force -ErrorAction Stop).FullName
    if (Test-DsaPayloadRoot -FolderPath $full) {
        return $full
    }
    $children = @(Get-ChildItem -LiteralPath $full -Force -ErrorAction Stop)
    $subdirs = @($children | Where-Object { $_.PSIsContainer })
    $topFiles = @($children | Where-Object { -not $_.PSIsContainer })
    if ($topFiles.Count -eq 0 -and $subdirs.Count -eq 1) {
        $candidate = $subdirs[0].FullName
        if (Test-DsaPayloadRoot -FolderPath $candidate) {
            Write-Host "Using payload source directory: $candidate"
            return $candidate
        }
    }
    return $full
}

function Resolve-WsaReadyToUploadDir {
    param([System.IO.FileSystemInfo]$SourceItem, [string]$Explicit)
    if (-not [string]::IsNullOrWhiteSpace($Explicit)) {
        return [System.IO.Path]::GetFullPath((ConvertTo-WsaInputText $Explicit))
    }
    if ($SourceItem -is [System.IO.DirectoryInfo]) {
        $container = $SourceItem.FullName
    } else {
        $container = Split-Path -Parent $SourceItem.FullName
    }
    $parent = Split-Path -Parent $container
    if ([string]::IsNullOrWhiteSpace($parent)) {
        $parent = $container
    }
    return [System.IO.Path]::GetFullPath((Join-Path $parent 'ready to upload'))
}

function Get-WsaSingleFileRepoPath {
    param([string]$FilePath, [string]$ExplicitRepoPath)
    if (-not [string]::IsNullOrWhiteSpace($ExplicitRepoPath)) {
        $p = $ExplicitRepoPath.Trim().Replace('\', '/').TrimStart('/')
        if ([string]::IsNullOrWhiteSpace($p) -or $p -match '(^|/)\.\.(/|$)' -or $p -match '[\r\n]' -or $p -match '^[A-Za-z]:') {
            throw "Invalid -RepoPath: $ExplicitRepoPath"
        }
        return $p
    }
    $resolved = Resolve-WsaAutoRepoPath -FilePath $FilePath
    if (-not [string]::IsNullOrWhiteSpace([string]$resolved.Path)) {
        Write-Host ("  [PATH] auto-detected DSA Next path ({0}): {1}" -f $resolved.Reason, $resolved.Path) -ForegroundColor Cyan
        return [string]$resolved.Path
    }
    $name = [System.IO.Path]::GetFileName($FilePath)
    if ($resolved.Reason -eq 'ambiguous') {
        $candidates = @($resolved.Candidates)
        $hint = ("Multiple DSA Next destinations match file name '{0}': {1}" -f $name, ($candidates -join ', '))
    } else {
        $hint = ("File name '{0}' is not in the embedded DSA Next structure; enter its destination path inside DSA Next." -f $name)
    }
    if ($script:Interactive) {
        return Read-WsaRepoPathPrompt -Hint $hint
    }
    throw ("Cannot determine DSA Next destination path for {0}. {1} Pass -RepoPath <relative/path>." -f $FilePath, $hint)
}

function Test-WsaReadyDiskSpace {
    param([string]$RelPath, [long]$SourceSize)
    $root = [System.IO.Path]::GetPathRoot([System.IO.Path]::GetFullPath($script:ReadyDir))
    if ([string]::IsNullOrWhiteSpace($root)) { return }
    $letter = $root.Substring(0, 1)
    $drive = Get-PSDrive -Name $letter -ErrorAction SilentlyContinue
    if ($drive -and $null -ne $drive.Free) {
        $required = [long]($SourceSize * 3) + 134217728
        if ([long]$drive.Free -lt $required) {
            throw ("Not enough free space on {0} for {1}: need about {2} GB free, have {3} GB." -f $root, $RelPath, [Math]::Round($required / 1GB, 2), [Math]::Round(([long]$drive.Free) / 1GB, 2))
        }
    }
}

function Remove-WsaReadyDirIfEmpty {
    param([string]$Dir)
    if ([string]::IsNullOrWhiteSpace($Dir)) { return }
    if (-not (Test-Path -LiteralPath $Dir -PathType Container)) { return }
    try {
        $subDirs = @(Get-ChildItem -LiteralPath $Dir -Recurse -Directory -Force -ErrorAction SilentlyContinue |
            Sort-Object { $_.FullName.Length } -Descending)
        foreach ($d in $subDirs) {
            $children = @(Get-ChildItem -LiteralPath $d.FullName -Force -ErrorAction SilentlyContinue)
            if ($children.Count -eq 0) {
                Remove-Item -LiteralPath $d.FullName -Force -ErrorAction SilentlyContinue
            }
        }
        $remaining = @(Get-ChildItem -LiteralPath $Dir -Force -ErrorAction SilentlyContinue)
        if ($remaining.Count -eq 0) {
            Remove-Item -LiteralPath $Dir -Force -ErrorAction SilentlyContinue
            if (-not (Test-Path -LiteralPath $Dir)) {
                Write-Host ("  [CLEANUP] removed empty ready folder: {0}" -f $Dir)
            }
        } else {
            Write-Host ("  [CLEANUP] ready folder kept ({0} remaining item(s)): {1}" -f $remaining.Count, $Dir) -ForegroundColor Yellow
        }
    } catch {
        Write-Host ("  [CLEANUP] unable to remove ready folder {0}: {1}" -f $Dir, $_.Exception.Message) -ForegroundColor Yellow
    }
}

function Remove-WsaReadyContainer {
    param([string]$RelPath)
    $targetPath = Join-Path $script:ReadyDir ($RelPath -replace '/', '\')
    if (Test-Path -LiteralPath $targetPath -PathType Leaf) {
        $size = [long](Get-Item -LiteralPath $targetPath -Force).Length
        Remove-Item -LiteralPath $targetPath -Force -ErrorAction SilentlyContinue
        Write-Host ("  [21] CLEANUP                OK  deleted container from ready folder: {0} ({1} MB freed)" -f $RelPath, [Math]::Round($size / 1MB, 1))
        $rootFull = [System.IO.Path]::GetFullPath($script:ReadyDir).TrimEnd('\')
        $dir = Split-Path -Parent $targetPath
        while (-not [string]::IsNullOrWhiteSpace($dir) -and
            $dir.Length -gt $rootFull.Length -and
            $dir.StartsWith($rootFull, [System.StringComparison]::OrdinalIgnoreCase)) {
            try {
                if ((Test-Path -LiteralPath $dir -PathType Container) -and
                    -not (Get-ChildItem -LiteralPath $dir -Force -ErrorAction SilentlyContinue)) {
                    Remove-Item -LiteralPath $dir -Force -ErrorAction SilentlyContinue
                } else {
                    break
                }
            } catch {
                break
            }
            $dir = Split-Path -Parent $dir
        }
    } else {
        Write-Host ("  [21] CLEANUP                OK  no container left in ready folder for {0}" -f $RelPath)
    }
}

# ---------------------------------------------------------------------------
# Remote GitHub data access (in-memory only; no local clone/manifest edits)
# ---------------------------------------------------------------------------
function Get-WsaRemoteFileText {
    param([string]$Path, [switch]$AllowMissing)
    $encoded = (($Path -split '/') | ForEach-Object { [Uri]::EscapeDataString($_) }) -join '/'
    $endpoint = "repos/$($script:RepoSlug)/contents/${encoded}?ref=$($script:Branch)"
    $res = Invoke-WsaGh -GhArgs @(
        'api',
        '-H', 'Accept: application/vnd.github.raw+json',
        '-H', 'Cache-Control: no-cache',
        $endpoint
    ) -AllowFailure
    if ($res.ExitCode -ne 0) {
        if ($AllowMissing -and ($res.Text -match '404|Not Found|no such file')) { return $null }
        throw ("Unable to read {0} from {1}@{2}: {3}" -f $Path, $script:RepoSlug, $script:Branch, $res.Text.Trim())
    }
    return $res.Text
}

function Get-WsaRemoteManifest {
    $text = Get-WsaRemoteFileText -Path 'manifest.json'
    try {
        $manifest = $text | ConvertFrom-Json
    } catch {
        throw ("Remote manifest.json is not valid JSON: {0}" -f $_.Exception.Message)
    }
    if ($null -eq $manifest -or -not (Test-WsaHasProperty $manifest 'files')) {
        throw 'Remote manifest.json has no files array.'
    }
    if (Test-WsaHasProperty $manifest 'update_message') {
        if (-not ($manifest.update_message -is [string])) {
            throw "Remote manifest.json top-level 'update_message' must be a string."
        }
    }
    return $manifest
}

function Find-WsaManifestEntry {
    param($Manifest, [string]$RelPath)
    if ($null -eq $Manifest -or -not (Test-WsaHasProperty $Manifest 'files')) { return $null }
    foreach ($f in @($Manifest.files)) {
        if ($null -eq $f) { continue }
        if ([string]$f.path -ceq $RelPath) { return $f }
    }
    return $null
}

function Compare-WsaVersionText {
    param([string]$A, [string]$B)
    $ca = if ($null -eq $A) { '' } else { $A.Trim() }
    $cb = if ($null -eq $B) { '' } else { $B.Trim() }
    if ($ca -match '^[vV]') { $ca = $ca.Substring(1) }
    if ($cb -match '^[vV]') { $cb = $cb.Substring(1) }
    $pa = New-Object System.Collections.Generic.List[long]
    $pb = New-Object System.Collections.Generic.List[long]
    foreach ($m in [regex]::Matches($ca, '\d+')) {
        $num = [long]0
        if ([long]::TryParse($m.Value, [ref]$num)) { $pa.Add($num) } else { $pa.Add([long]0) }
    }
    foreach ($m in [regex]::Matches($cb, '\d+')) {
        $num = [long]0
        if ([long]::TryParse($m.Value, [ref]$num)) { $pb.Add($num) } else { $pb.Add([long]0) }
    }
    if ($pa.Count -eq 0 -and $pb.Count -eq 0) {
        $cmpText = [string]::Compare($ca, $cb, [System.StringComparison]::OrdinalIgnoreCase)
        if ($cmpText -lt 0) { return -1 }
        if ($cmpText -gt 0) { return 1 }
        return 0
    }
    $count = [Math]::Max($pa.Count, $pb.Count)
    for ($i = 0; $i -lt $count; $i++) {
        $x = if ($i -lt $pa.Count) { $pa[$i] } else { [long]0 }
        $y = if ($i -lt $pb.Count) { $pb[$i] } else { [long]0 }
        if ($x -lt $y) { return -1 }
        if ($x -gt $y) { return 1 }
    }
    return 0
}

function Get-WsaRemoteEntryCheck {
    param($Manifest, [string]$RelPath, [string]$IncomingVersion)
    $entry = Find-WsaManifestEntry -Manifest $Manifest -RelPath $RelPath
    if ($null -eq $entry) {
        return [pscustomobject]@{
            Exists          = $false
            RemoteVersion   = ''
            IncomingVersion = $IncomingVersion
            Tag             = 'New'
            Summary         = ("no existing entry on GitHub; incoming version {0} is a new file" -f $IncomingVersion)
        }
    }
    $remoteVersion = ''
    if ((Test-WsaHasProperty $entry 'version') -and $null -ne $entry.version) {
        $remoteVersion = [string]$entry.version
    }
    if ([string]::IsNullOrWhiteSpace($remoteVersion)) {
        return [pscustomobject]@{
            Exists          = $true
            RemoteVersion   = ''
            IncomingVersion = $IncomingVersion
            Tag             = 'Unknown'
            Summary         = ("GitHub already has an entry with no version; incoming version {0}" -f $IncomingVersion)
        }
    }
    $cmp = Compare-WsaVersionText -A $remoteVersion -B $IncomingVersion
    if ($cmp -lt 0) {
        $tag = 'Update'
        $summary = ("GitHub has version {0} (older); this file is version {1} (newer) -> tag: Update" -f $remoteVersion, $IncomingVersion)
    } elseif ($cmp -gt 0) {
        $tag = 'Downgrade'
        $summary = ("GitHub has version {0} (newer); this file is version {1} (older) -> tag: Downgrade" -f $remoteVersion, $IncomingVersion)
    } else {
        $tag = 'Renew'
        $summary = ("GitHub already has version {0}; this file is the same version {1} -> tag: Renew" -f $remoteVersion, $IncomingVersion)
    }
    return [pscustomobject]@{
        Exists          = $true
        RemoteVersion   = $remoteVersion
        IncomingVersion = $IncomingVersion
        Tag             = $tag
        Summary         = $summary
    }
}

function Get-WsaForbiddenFieldsPresent {
    param($Object, [string[]]$Forbidden)
    $found = New-Object System.Collections.Generic.List[string]
    if ($null -eq $Object) { return @() }
    $names = @($Object.PSObject.Properties.Name)
    foreach ($field in $Forbidden) {
        foreach ($n in $names) {
            if ([string]$n -ieq [string]$field) {
                if (-not $found.Contains([string]$n)) { $found.Add([string]$n) }
            }
        }
    }
    return $found.ToArray()
}

function Test-WsaEntryBasicShape {
    param($Manifest, $Entry, [string]$RelPath, [string]$ExpectedVersion, [string]$ExpectedProductVersion, [long]$ExpectedSize, [bool]$ExpectedCritical = $false)
    if ($null -eq $Entry) { return $false }
    if (-not (Test-WsaHasProperty $Entry 'path') -or [string]$Entry.path -cne $RelPath) { return $false }
    if (-not (Test-WsaHasProperty $Entry 'name') -or [string]$Entry.name -cne [System.IO.Path]::GetFileName($RelPath)) { return $false }
    if (-not (Test-WsaHasProperty $Entry 'url') -or [string]::IsNullOrWhiteSpace([string]$Entry.url)) { return $false }
    if (-not (Test-WsaHasProperty $Entry 'version') -or [string]$Entry.version -cne $ExpectedVersion) { return $false }
    if (-not (Test-WsaHasProperty $Entry 'product_version') -or [string]$Entry.product_version -cne $ExpectedProductVersion) { return $false }
    if (-not (Test-WsaHasProperty $Entry 'compression') -or [string]$Entry.compression -cne '7z') { return $false }
    if (-not (Test-WsaHasProperty $Entry 'size') -or [long]$Entry.size -ne $ExpectedSize) { return $false }
    if (-not (Test-WsaHasProperty $Entry 'archive_size') -or [long]$Entry.archive_size -le 0) { return $false }
    if (Test-WsaHasProperty $Entry 'destination_path') { return $false }
    $entryCritical = $false
    if (Test-WsaHasProperty $Entry 'critical') {
        if (-not ($Entry.critical -is [bool])) { return $false }
        $entryCritical = [bool]$Entry.critical
    }
    if ($entryCritical -ne $ExpectedCritical) { return $false }
    $dest = if ((Test-WsaHasProperty $Manifest 'destination_path') -and -not [string]::IsNullOrWhiteSpace([string]$Manifest.destination_path)) { [string]$Manifest.destination_path } else { '/' }
    if ($dest -cne $script:DestinationPath) { return $false }
    if (@(Get-WsaForbiddenFieldsPresent -Object $Entry -Forbidden $script:ForbiddenManifestEntryFields).Count -gt 0) { return $false }
    return $true
}

function Test-WsaEntryAlreadyVerified {
    param($Manifest, [string]$RelPath, [string]$ExpectedVersion, [string]$ExpectedProductVersion, [long]$SourceSize, [bool]$ExpectedCritical = $false)
    $entry = Find-WsaManifestEntry -Manifest $Manifest -RelPath $RelPath
    return (Test-WsaEntryBasicShape -Manifest $Manifest -Entry $entry -RelPath $RelPath -ExpectedVersion $ExpectedVersion -ExpectedProductVersion $ExpectedProductVersion -ExpectedSize $SourceSize -ExpectedCritical $ExpectedCritical)
}

function Test-WsaManifestEntryVerified {
    param($Manifest, [string]$RelPath, $Result, [string]$ExpectedVersion, [string]$ExpectedProductVersion, [bool]$ExpectedCritical = $false)
    if ($null -eq $Manifest) { return $false }
    if (@(Get-WsaForbiddenFieldsPresent -Object $Manifest -Forbidden $script:ForbiddenManifestTopFields).Count -gt 0) { return $false }
    $entry = Find-WsaManifestEntry -Manifest $Manifest -RelPath $RelPath
    if (-not (Test-WsaEntryBasicShape -Manifest $Manifest -Entry $entry -RelPath $RelPath -ExpectedVersion $ExpectedVersion -ExpectedProductVersion $ExpectedProductVersion -ExpectedSize ([long]$Result.Size) -ExpectedCritical $ExpectedCritical)) { return $false }
    if ([long]$entry.archive_size -ne [long]$Result.ArchiveSize) { return $false }
    return $true
}

function Wait-WsaRemoteManifestVerified {
    param([string]$RelPath, $Result, [string]$ExpectedVersion, [string]$ExpectedProductVersion, [int]$WaitSeconds, [bool]$ExpectedCritical = $false)
    $deadline = (Get-Date).AddSeconds($WaitSeconds)
    while ($true) {
        try {
            $manifest = Get-WsaRemoteManifest
            if (Test-WsaManifestEntryVerified -Manifest $manifest -RelPath $RelPath -Result $Result -ExpectedVersion $ExpectedVersion -ExpectedProductVersion $ExpectedProductVersion -ExpectedCritical $ExpectedCritical) {
                return $true
            }
        } catch {
        }
        if ((Get-Date) -ge $deadline) { return $false }
        Start-Sleep -Seconds 2
    }
}

# ---------------------------------------------------------------------------
# Git Data API / LFS upload (direct HTTP, no local git)
# ---------------------------------------------------------------------------
function Get-WsaRefInfo {
    $endpoint = "repos/$($script:RepoSlug)/git/ref/heads/$($script:Branch)"
    $res = Invoke-WsaGhApi -Endpoint $endpoint
    $json = ConvertFrom-WsaGhJson $res ("Read branch ref $($script:Branch)")
    if ($null -eq $json -or -not (Test-WsaHasProperty $json 'object') -or [string]::IsNullOrWhiteSpace([string]$json.object.sha)) {
        throw "Unexpected ref response for $($script:Branch)."
    }
    $commitRes = Invoke-WsaGhApi -Endpoint ("repos/{0}/git/commits/{1}" -f $script:RepoSlug, [string]$json.object.sha)
    $commitJson = ConvertFrom-WsaGhJson $commitRes ("Read commit $($json.object.sha)")
    if ($null -eq $commitJson -or -not (Test-WsaHasProperty $commitJson 'tree') -or [string]::IsNullOrWhiteSpace([string]$commitJson.tree.sha)) {
        throw "Unexpected commit response for $($json.object.sha)."
    }
    return [pscustomobject]@{
        Sha     = [string]$json.object.sha
        TreeSha = [string]$commitJson.tree.sha
    }
}

function New-WsaGitBlobBytes {
    param([byte[]]$Bytes, [string]$TempDir)
    $b64 = [Convert]::ToBase64String($Bytes)
    $res = Invoke-WsaGhApi -Method POST -Endpoint ("repos/{0}/git/blobs" -f $script:RepoSlug) -Body ([ordered]@{ content = $b64; encoding = 'base64' }) -TempDir $TempDir
    $json = ConvertFrom-WsaGhJson $res 'Create Git blob'
    if ($null -eq $json -or [string]::IsNullOrWhiteSpace([string]$json.sha)) { throw 'Git blob response has no sha.' }
    return [string]$json.sha
}

function New-WsaGitBlobText {
    param([string]$Text, [string]$TempDir)
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    return New-WsaGitBlobBytes -Bytes ($utf8.GetBytes($Text)) -TempDir $TempDir
}

function New-WsaGitBlobFile {
    param([string]$FilePath, [string]$TempDir)
    $bytes = [System.IO.File]::ReadAllBytes($FilePath)
    return New-WsaGitBlobBytes -Bytes $bytes -TempDir $TempDir
}

function Test-WsaAttrMatchesLfs {
    param([string]$AttrText, [string]$RelPath)
    if ([string]::IsNullOrWhiteSpace($AttrText)) { return $false }
    $matched = $false
    $baseName = [System.IO.Path]::GetFileName($RelPath)
    foreach ($line in ($AttrText -split "`r?`n")) {
        $t = $line.Trim()
        if ($t.Length -eq 0 -or $t.StartsWith('#')) { continue }
        $parts = @($t -split '\s+')
        if ($parts.Count -lt 2) { continue }
        $pattern = $parts[0]
        $isLfs = $false
        $unset = $false
        foreach ($p in @($parts[1..($parts.Count - 1)])) {
            if ($p -ieq 'filter=lfs') { $isLfs = $true; $unset = $false }
            elseif ($p -imatch '^filter=') { $unset = $true; $isLfs = $false }
        }
        $isMatch = $false
        if ($pattern -ceq $RelPath) { $isMatch = $true }
        elseif ($pattern -notmatch '/' -and $pattern -notmatch '[\*\?\[]') {
            if ($pattern -ceq $baseName) { $isMatch = $true }
        }
        elseif ($pattern -notmatch '/' -and $pattern -match '[\*\?\[]') {
            if ($baseName -clike $pattern) { $isMatch = $true }
        }
        elseif ($pattern -match '/') {
            $relPattern = $pattern.TrimStart('/')
            if ($RelPath -clike $relPattern) { $isMatch = $true }
        }
        if ($isMatch) {
            $matched = $isLfs
        }
    }
    return $matched
}

function Test-WsaUseLfs {
    param([string]$RelPath, [long]$Size, [string]$AttrText)
    if (Test-WsaAttrMatchesLfs -AttrText $AttrText -RelPath $RelPath) { return $true }
    if ($RelPath -match '\.vhdx$') { return $true }
    if ($Size -ge $script:LfsThresholdBytes) { return $true }
    return $false
}

function Get-WsaUpdatedAttributes {
    param([string]$RelPath, [string]$AttrText)
    if (Test-WsaAttrMatchesLfs -AttrText $AttrText -RelPath $RelPath) { return $null }
    $lines = New-Object System.Collections.Generic.List[string]
    if (-not [string]::IsNullOrWhiteSpace($AttrText)) {
        foreach ($l in ($AttrText -split "`r?`n")) {
            if ($l -ne '') { $lines.Add($l.TrimEnd()) }
        }
    }
    $rule = $null
    if ($RelPath -match '\.vhdx$') {
        $rule = '*.vhdx'
    } else {
        $ext = [System.IO.Path]::GetExtension($RelPath)
        if (-not [string]::IsNullOrWhiteSpace($ext)) { $rule = '*' + $ext } else { $rule = '/' + $RelPath }
    }
    $lines.Add((("{0} filter=lfs diff=lfs merge=lfs -text" -f $rule)))
    return (($lines -join "`n") + "`n")
}

function Get-WsaFileSha256Hex {
    param([string]$FilePath)
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $fs = [System.IO.File]::Open($FilePath, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
        try {
            $buf = New-Object byte[] (1024 * 1024)
            while (($n = $fs.Read($buf, 0, $buf.Length)) -gt 0) {
                [void]$sha.TransformBlock($buf, 0, $n, $buf, 0)
            }
            [void]$sha.TransformFinalBlock((New-Object byte[] 0), 0, 0)
            return ([BitConverter]::ToString($sha.Hash)).Replace('-', '').ToLowerInvariant()
        } finally {
            $fs.Dispose()
        }
    } finally {
        $sha.Dispose()
    }
}

function Invoke-WsaLfsUpload {
    param([string]$FilePath, [string]$Oid, [long]$Size)
    Add-Type -AssemblyName System.Net.Http -ErrorAction SilentlyContinue
    $auth = 'Basic ' + [Convert]::ToBase64String([System.Text.Encoding]::ASCII.GetBytes("x-access-token:$($script:GhToken)"))
    # GitHub's LFS verify endpoint rejects requests without a User-Agent
    # (HTTP 403). Without a successful verify the PUT object is not published
    # and later git lfs pull reports 404 Object does not exist on the server.
    $userAgent = 'dsa-next-ready-to-upload/1.0'
    $batchUrl = "https://github.com/$($script:RepoSlug).git/info/lfs/objects/batch"
    $payload = ([ordered]@{
        operation = 'upload'
        transfers = @('basic')
        objects   = @([ordered]@{ oid = $Oid; size = $Size })
    } | ConvertTo-Json -Depth 6 -Compress)
    $handler = New-Object -TypeName System.Net.Http.HttpClientHandler
    $client = New-Object -TypeName System.Net.Http.HttpClient -ArgumentList $handler
    $client.Timeout = [TimeSpan]::FromHours(4)
    try {
        $req = New-Object -TypeName System.Net.Http.HttpRequestMessage -ArgumentList ([System.Net.Http.HttpMethod]::Post), $batchUrl
        [void]$req.Headers.TryAddWithoutValidation('User-Agent', $userAgent)
        [void]$req.Headers.TryAddWithoutValidation('Authorization', $auth)
        [void]$req.Headers.TryAddWithoutValidation('Accept', 'application/vnd.git-lfs+json')
        $req.Content = New-Object -TypeName System.Net.Http.StringContent -ArgumentList $payload, ([System.Text.Encoding]::UTF8), 'application/vnd.git-lfs+json'
        $resp = $client.SendAsync($req).GetAwaiter().GetResult()
        $body = $resp.Content.ReadAsStringAsync().GetAwaiter().GetResult()
        $batchStatus = [int]$resp.StatusCode
        $batchOk = $resp.IsSuccessStatusCode
        $resp.Dispose()
        if (-not $batchOk) {
            throw ("Git LFS batch API failed (HTTP {0}): {1}" -f $batchStatus, $body)
        }
        try { $parsed = $body | ConvertFrom-Json } catch { throw "Git LFS batch API returned invalid JSON: $body" }
        $objs = @($parsed.objects)
        if ($objs.Count -eq 0) { throw "Git LFS batch API returned no objects: $body" }
        $obj = $objs[0]
        if ((Test-WsaHasProperty $obj 'error') -and $obj.error) {
            $msg = if (Test-WsaHasProperty $obj.error 'message') { [string]$obj.error.message } else { [string]$obj.error }
            throw "Git LFS batch error: $msg"
        }
        $uploadAction = $null
        if ((Test-WsaHasProperty $obj 'actions') -and $obj.actions -and (Test-WsaHasProperty $obj.actions 'upload')) {
            $uploadAction = $obj.actions.upload
        }
        if ($null -eq $uploadAction) {
            return 'already-exists-on-lfs'
        }
        $putReq = New-Object -TypeName System.Net.Http.HttpRequestMessage -ArgumentList ([System.Net.Http.HttpMethod]::Put), ([string]$uploadAction.href)
        [void]$putReq.Headers.TryAddWithoutValidation('User-Agent', $userAgent)
        if ((Test-WsaHasProperty $uploadAction 'header') -and $uploadAction.header) {
            foreach ($p in $uploadAction.header.PSObject.Properties) {
                [void]$putReq.Headers.TryAddWithoutValidation([string]$p.Name, [string]$p.Value)
            }
        }
        $fs = [System.IO.File]::Open($FilePath, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
        try {
            $streamContent = New-Object -TypeName System.Net.Http.StreamContent -ArgumentList $fs
            $streamContent.Headers.ContentType = New-Object -TypeName System.Net.Http.Headers.MediaTypeHeaderValue -ArgumentList 'application/octet-stream'
            $putReq.Content = $streamContent
            $putResp = $client.SendAsync($putReq).GetAwaiter().GetResult()
            $putBody = $putResp.Content.ReadAsStringAsync().GetAwaiter().GetResult()
            $putStatus = [int]$putResp.StatusCode
            $putOk = $putResp.IsSuccessStatusCode
            $putResp.Dispose()
            if (-not $putOk) {
                throw ("Git LFS upload PUT failed (HTTP {0}): {1}" -f $putStatus, $putBody)
            }
        } finally {
            $fs.Dispose()
        }
        $verifyAction = $null
        if ((Test-WsaHasProperty $obj.actions 'verify') -and $obj.actions.verify) {
            $verifyAction = $obj.actions.verify
        }
        if ($null -ne $verifyAction -and (Test-WsaHasProperty $verifyAction 'href') -and -not [string]::IsNullOrWhiteSpace([string]$verifyAction.href)) {
            $verify = $verifyAction
            $vReq = New-Object -TypeName System.Net.Http.HttpRequestMessage -ArgumentList ([System.Net.Http.HttpMethod]::Post), ([string]$verify.href)
            [void]$vReq.Headers.TryAddWithoutValidation('User-Agent', $userAgent)
            if ((Test-WsaHasProperty $verify 'header') -and $verify.header) {
                foreach ($p in $verify.header.PSObject.Properties) {
                    [void]$vReq.Headers.TryAddWithoutValidation([string]$p.Name, [string]$p.Value)
                }
            }
            $vbody = ([ordered]@{ oid = $Oid; size = $Size } | ConvertTo-Json -Compress)
            $vReq.Content = New-Object -TypeName System.Net.Http.StringContent -ArgumentList $vbody, ([System.Text.Encoding]::UTF8), 'application/vnd.git-lfs+json'
            $vResp = $client.SendAsync($vReq).GetAwaiter().GetResult()
            $vStatus = [int]$vResp.StatusCode
            $vOk = $vResp.IsSuccessStatusCode
            $vText = $vResp.Content.ReadAsStringAsync().GetAwaiter().GetResult()
            $vResp.Dispose()
            if (-not $vOk) {
                throw ("Git LFS verify failed (HTTP {0}): {1}" -f $vStatus, $vText)
            }
        }
        return 'uploaded'
    } finally {
        $client.Dispose()
    }
}

function Invoke-WsaUploadPayload {
    param([string]$FilePath, [string]$RelPath, [long]$Size, [string]$TempDir, [string]$CommitMessage)
    $attrText = Get-WsaRemoteFileText -Path '.gitattributes' -AllowMissing
    if ($null -eq $attrText) { $attrText = '' }
    $useLfs = Test-WsaUseLfs -RelPath $RelPath -Size $Size -AttrText $attrText
    $modeInfo = ''
    $attrUpdate = $null
    if ($useLfs) {
        $attrUpdate = Get-WsaUpdatedAttributes -RelPath $RelPath -AttrText $attrText
        $oid = Get-WsaFileSha256Hex -FilePath $FilePath
        $lfsState = Invoke-WsaLfsUpload -FilePath $FilePath -Oid $oid -Size $Size
        $pointerText = "version https://git-lfs.github.com/spec/v1`noid sha256:$oid`nsize $Size`n"
        $blobSha = New-WsaGitBlobText -Text $pointerText -TempDir $TempDir
        $modeInfo = ("mode=LFS oid=sha256:{0} lfs_state={1} bytes={2} pointer_bytes={3}" -f $oid, $lfsState, $Size, $pointerText.Length)
    } else {
        $blobSha = New-WsaGitBlobFile -FilePath $FilePath -TempDir $TempDir
        $modeInfo = ("mode=regular blob={0} bytes={1}" -f $blobSha, $Size)
    }

    $newCommitSha = $null
    for ($attempt = 1; $attempt -le 4; $attempt++) {
        $ref = Get-WsaRefInfo
        $entries = New-Object System.Collections.Generic.List[object]
        $entries.Add([ordered]@{ path = $RelPath; mode = '100644'; type = 'blob'; sha = $blobSha })
        if ($null -ne $attrUpdate) {
            $attrBlobSha = New-WsaGitBlobText -Text $attrUpdate -TempDir $TempDir
            $entries.Add([ordered]@{ path = '.gitattributes'; mode = '100644'; type = 'blob'; sha = $attrBlobSha })
        }
        $treeRes = Invoke-WsaGhApi -Method POST -Endpoint ("repos/{0}/git/trees" -f $script:RepoSlug) -Body ([ordered]@{ base_tree = $ref.TreeSha; tree = $entries }) -TempDir $TempDir
        $treeJson = ConvertFrom-WsaGhJson $treeRes 'Create Git tree'
        if ($null -eq $treeJson -or [string]::IsNullOrWhiteSpace([string]$treeJson.sha)) { throw 'Git tree response has no sha.' }
        $now = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
        $commitBody = [ordered]@{
            message   = $CommitMessage
            tree      = [string]$treeJson.sha
            parents   = @($ref.Sha)
            author    = [ordered]@{ name = $script:CommitName; email = $script:CommitEmail; date = $now }
            committer = [ordered]@{ name = $script:CommitName; email = $script:CommitEmail; date = $now }
        }
        $commitRes = Invoke-WsaGhApi -Method POST -Endpoint ("repos/{0}/git/commits" -f $script:RepoSlug) -Body $commitBody -TempDir $TempDir -AllowFailure
        if ($commitRes.ExitCode -ne 0) {
            if ($attempt -lt 4) { Start-Sleep -Seconds 2; continue }
            throw ("Create Git commit failed: {0}" -f $commitRes.Text.Trim())
        }
        $commitJson = ConvertFrom-WsaGhJson $commitRes 'Create Git commit'
        $candidateSha = [string]$commitJson.sha
        $patchRes = Invoke-WsaGhApi -Method PATCH -Endpoint ("repos/{0}/git/refs/heads/{1}" -f $script:RepoSlug, $script:Branch) -Body ([ordered]@{ sha = $candidateSha; force = $false }) -TempDir $TempDir -AllowFailure
        if ($patchRes.ExitCode -eq 0) {
            $newCommitSha = $candidateSha
            return [pscustomobject]@{
                CommitSha         = $newCommitSha
                ParentSha         = $ref.Sha
                ModeInfo          = $modeInfo
                UsedLfs           = $useLfs
                AttributesUpdated = ($null -ne $attrUpdate)
            }
        }
        Write-Host ("  [REF UPDATE] attempt {0}/4 failed: {1}" -f $attempt, $patchRes.Text.Trim()) -ForegroundColor Yellow
        if ($attempt -lt 4) { Start-Sleep -Seconds 3 }
    }
    throw 'Updating GitHub branch ref failed after 4 attempts.'
}

# ---------------------------------------------------------------------------
# GitHub Actions run/log retrieval
# ---------------------------------------------------------------------------
function Get-WsaActionRunsForSha {
    param([string]$Sha)
    $res = Invoke-WsaGhApi -Endpoint ("repos/{0}/actions/runs?head_sha={1}&per_page=30" -f $script:RepoSlug, $Sha) -AllowFailure
    if ($res.ExitCode -ne 0) { return @() }
    try { $json = $res.Text | ConvertFrom-Json } catch { return @() }
    if ($null -eq $json -or -not (Test-WsaHasProperty $json 'workflow_runs')) { return @() }
    return @($json.workflow_runs)
}

function Wait-WsaActionForCommit {
    param([string]$Sha, [int]$TimeoutSec, [int]$PollSec)
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    $shortSha = if ($Sha.Length -gt 12) { $Sha.Substring(0, 12) } else { $Sha }
    $lastRunId = [long]0
    $lastStatus = ''
    $lastWaitLog = [DateTime]::MinValue
    while ((Get-Date) -lt $deadline) {
        $runs = @(Get-WsaActionRunsForSha -Sha $Sha | Where-Object {
            if ($null -eq $_) { return $false }
            if ([string]$_.head_sha -ne $Sha) { return $false }
            if ((Test-WsaHasProperty $_ 'path') -and -not [string]::IsNullOrWhiteSpace([string]$_.path)) {
                if ([string]$_.path -notmatch [regex]::Escape($script:WorkflowFile)) { return $false }
            }
            return $true
        })
        $candidate = $runs | Sort-Object { [long]$_.id } -Descending | Select-Object -First 1
        if ($null -eq $candidate) {
            if (((Get-Date) - $lastWaitLog).TotalSeconds -ge 15) {
                Write-Host ("  [GITHUB ACTION] waiting for workflow '{0}' run for commit {1}..." -f $script:WorkflowFile, $shortSha)
                $lastWaitLog = Get-Date
            }
        } else {
            $runId = [long]$candidate.id
            if ($runId -ne $lastRunId) {
                $lastRunId = $runId
                $lastStatus = ''
                Write-Host ("  [GITHUB ACTION] run={0} workflow='{1}' event={2} commit={3} url={4}" -f $runId, $candidate.name, $candidate.event, $shortSha, $candidate.html_url)
            }
            $status = [string]$candidate.status
            if ($status -ne $lastStatus) {
                Write-Host ("  [GITHUB ACTION] run={0} status={1}" -f $runId, $status)
                $lastStatus = $status
            }
            if ($status -eq 'completed') {
                return $candidate
            }
        }
        Start-Sleep -Seconds $PollSec
    }
    throw "Timed out after $TimeoutSec seconds waiting for GitHub Actions verification of commit $Sha."
}

function Get-WsaActionLog {
    param([long]$RunId)
    $res = Invoke-WsaGh -GhArgs @('run', 'view', [string]$RunId, '--repo', $script:RepoSlug, '--log') -AllowFailure
    if ($res.ExitCode -eq 0 -and $res.Lines.Count -gt 0) { return @($res.Lines) }
    $res2 = Invoke-WsaGh -GhArgs @('run', 'view', [string]$RunId, '--repo', $script:RepoSlug, '--log-failed') -AllowFailure
    if ($res2.ExitCode -eq 0 -and $res2.Lines.Count -gt 0) { return @($res2.Lines) }
    return @()
}

function Show-WsaActionLogs {
    param([long]$RunId, [switch]$Failed)
    $lines = @()
    for ($i = 0; $i -lt 6; $i++) {
        $lines = @(Get-WsaActionLog -RunId $RunId)
        if ($lines.Count -gt 0) { break }
        Start-Sleep -Seconds 3
    }
    if ($lines.Count -eq 0) {
        Write-Host ("  [GITHUB ACTION LOG] (no log output available for run {0})" -f $RunId) -ForegroundColor Yellow
        return @()
    }
    if ($Failed) {
        Write-Host ("  --- GitHub Action log (run {0}, FAILED) ---" -f $RunId) -ForegroundColor Red
        foreach ($line in $lines) {
            Write-Host ("  [GITHUB ACTION LOG] {0}" -f $line) -ForegroundColor DarkGray
        }
        Write-Host '  --- end GitHub Action log ---' -ForegroundColor Red
    } else {
        Write-Host ("  --- GitHub Action log summary (run {0}) ---" -f $RunId)
        $matched = @($lines | Where-Object { $_ -match '(?i)\[verify\]|\[update\]|\[reject\]|Updated:|Removed:|Manifest:|manifest\.json|outer file|LFS|ERROR|Traceback|failed|Restoring|decode' })
        if ($matched.Count -eq 0) { $matched = @($lines | Select-Object -Last 25) }
        foreach ($line in ($matched | Select-Object -First 150)) {
            Write-Host ("  [GITHUB ACTION LOG] {0}" -f $line)
        }
        if ($matched.Count -gt 150) {
            Write-Host ("  [GITHUB ACTION LOG] ... ({0} more matching lines)" -f ($matched.Count - 150))
        }
    }
    return $lines
}

# ---------------------------------------------------------------------------
# Per-file upload flow
# ---------------------------------------------------------------------------
function Invoke-WsaUploadOneFile {
    param(
        [string]$SourceFile,
        [string]$RelPath,
        [string]$ExpectedVersion,
        [switch]$ForceRenew,
        [switch]$Critical
    )
    $sourceItem = Get-Item -LiteralPath $SourceFile -Force -ErrorAction Stop
    $sourceSize = [long]$sourceItem.Length
    $maxText = if ($MaxAttempts -le 0) { 'unlimited' } else { [string]$MaxAttempts }
    $attempt = 0

    while ($true) {
        $attempt++
        if ($MaxAttempts -gt 0 -and $attempt -gt $MaxAttempts) {
            throw "Upload was not verified for $RelPath after $MaxAttempts attempt(s)."
        }
        Write-Host ("  Attempt {0}/{1}: {2} (version {3}, critical {4}, source {5} bytes)" -f $attempt, $maxText, $RelPath, $ExpectedVersion, ([bool]$Critical).ToString().ToLowerInvariant(), $sourceSize)
        $attemptWork = Join-Path $script:ReadyDir ('.dsa-next-work-' + [Guid]::NewGuid().ToString('N'))
        [void][System.IO.Directory]::CreateDirectory($attemptWork)
        try {
            # Precheck: already verified on remote with the same version/details?
            $remoteManifest = Get-WsaRemoteManifest
            if (-not $ForceRenew -and (Test-WsaEntryAlreadyVerified -Manifest $remoteManifest -RelPath $RelPath -ExpectedVersion $ExpectedVersion -ExpectedProductVersion $script:ProductVersion -SourceSize $sourceSize -ExpectedCritical ([bool]$Critical))) {
                Write-Host ("  [00] ALREADY_VERIFIED     OK  remote manifest entry matches version {0}, product {1}, critical {2}, size {3}; skipping signing/upload" -f $ExpectedVersion, $script:ProductVersion, ([bool]$Critical).ToString().ToLowerInvariant(), $sourceSize)
                Remove-WsaReadyContainer -RelPath $RelPath
                return $attempt
            }
            if ($ForceRenew) {
                Write-Host ("  [00] RENEW_CONFIRMED      OK  user confirmed renew; signing and uploading even if remote version/size match")
            }

            Test-WsaReadyDiskSpace -RelPath $RelPath -SourceSize $sourceSize
            $outFile = Join-Path $script:ReadyDir ($RelPath -replace '/', '\')
            $outDir = Split-Path -Parent $outFile
            if (-not [string]::IsNullOrWhiteSpace($outDir) -and -not (Test-Path -LiteralPath $outDir -PathType Container)) {
                [void][System.IO.Directory]::CreateDirectory($outDir)
            }
            $result = New-WsaSignedContainer `
                -SourceFile $sourceItem.FullName `
                -Version $ExpectedVersion `
                -RepoPath $RelPath `
                -DestinationPath $script:DestinationPath `
                -ProductVersion $script:ProductVersion `
                -Thumbprint $Thumbprint `
                -SevenZip $SevenZip `
                -OutputFile $outFile `
                -TempRoot $attemptWork `
                -Critical:$Critical
            Show-WsaSignedContainerMetadataHuman -Path $outFile -Indent '    '

            # Re-check remote right before upload.
            $remoteNow = Get-WsaRemoteManifest
            if (-not $ForceRenew -and (Test-WsaManifestEntryVerified -Manifest $remoteNow -RelPath $RelPath -Result $result -ExpectedVersion $ExpectedVersion -ExpectedProductVersion $script:ProductVersion -ExpectedCritical ([bool]$Critical))) {
                Write-Host ("  [00] ALREADY_VERIFIED     OK  remote manifest entry and signatures already match; skipping upload")
                Remove-WsaReadyContainer -RelPath $RelPath
                return $attempt
            }

            $commitMessage = "chore(payload): update $RelPath to $ExpectedVersion"
            $upload = Invoke-WsaUploadPayload -FilePath $outFile -RelPath $RelPath -Size ([long]$result.ArchiveSize) -TempDir $attemptWork -CommitMessage $commitMessage
            Write-Host ("  [16] UPLOAD_GITHUB          OK  {0}" -f $upload.ModeInfo)
            Write-Host ("  [17] COMMIT_PUSH            OK  commit={0} parent={1} branch={2} message='{3}' gitattributes_updated={4}" -f $upload.CommitSha, $upload.ParentSha, $script:Branch, $commitMessage, [bool]$upload.AttributesUpdated)
            Write-Host ("  [18] TRIGGER_ACTION         WAIT  workflow={0} (push event) commit={1}" -f $script:WorkflowFile, $upload.CommitSha)

            $run = Wait-WsaActionForCommit -Sha $upload.CommitSha -TimeoutSec ($TimeoutMinutes * 60) -PollSec $PollSeconds
            $runId = [long]$run.id
            $conclusion = [string]$run.conclusion
            $failed = ($conclusion -ne 'success')
            [void](Show-WsaActionLogs -RunId $runId -Failed:$failed)

            $verified = $false
            if (-not $failed) {
                Write-Host ("  [19] GITHUB_ACTION_LOGS     OK  run={0} conclusion=success url={1}" -f $runId, $run.html_url)
                $verified = Wait-WsaRemoteManifestVerified -RelPath $RelPath -Result $result -ExpectedVersion $ExpectedVersion -ExpectedProductVersion $script:ProductVersion -ExpectedCritical ([bool]$Critical) -WaitSeconds 60
            } else {
                Write-Host ("  [19] GITHUB_ACTION_LOGS     FAILED  run={0} conclusion={1} url={2}" -f $runId, $conclusion, $run.html_url) -ForegroundColor Red
                Write-Host ("  [GITHUB ACTION FAILED] workflow={0} run={1} conclusion={2} commit={3}" -f $script:WorkflowFile, $runId, $conclusion, $upload.CommitSha) -ForegroundColor Red
            }

            if ($verified) {
                Write-Host ("  [20] MANIFEST_VERIFY        OK  remote manifest entry updated: path={0} version={1} product_version={2} critical={3} size={4} archive_size={5}; no hash/signature/cert fields" -f $RelPath, $ExpectedVersion, $script:ProductVersion, ([bool]$Critical).ToString().ToLowerInvariant(), $result.Size, $result.ArchiveSize)
                Remove-WsaReadyContainer -RelPath $RelPath
                return $attempt
            }

            if (-not $failed) {
                Write-Host ("  [20] MANIFEST_VERIFY        FAILED  remote manifest entry not updated for {0} (version {1})" -f $RelPath, $ExpectedVersion) -ForegroundColor Red
                try {
                    $mfNow = Get-WsaRemoteManifest
                    $ent = Find-WsaManifestEntry -Manifest $mfNow -RelPath $RelPath
                    if ($null -ne $ent) {
                        Write-Host ("  [MANIFEST ENTRY NOW] {0}" -f ($ent | ConvertTo-Json -Compress -Depth 6)) -ForegroundColor Yellow
                    } else {
                        Write-Host ("  [MANIFEST ENTRY NOW] (no entry for {0})" -f $RelPath) -ForegroundColor Yellow
                    }
                } catch {
                }
            } else {
                Write-Host ("  [20] MANIFEST_VERIFY        SKIPPED  Action failed; container kept in ready folder for retry: {0}" -f $outFile) -ForegroundColor Yellow
            }

            if ($MaxAttempts -gt 0 -and $attempt -ge $MaxAttempts) {
                throw "Upload was not verified after $MaxAttempts attempt(s): $RelPath"
            }
            Write-Host ("  [RETRY] attempt {0}/{1} failed; retrying {2} after {3}s..." -f $attempt, $maxText, $RelPath, 3) -ForegroundColor Yellow
            Start-Sleep -Seconds 3
        } finally {
            if (Test-Path -LiteralPath $attemptWork) {
                Remove-Item -LiteralPath $attemptWork -Recurse -Force -ErrorAction SilentlyContinue
            }
        }
    }
}

# ---------------------------------------------------------------------------
# Upload session state (workdone.json in the ready-to-upload folder)
# ---------------------------------------------------------------------------
function Get-WsaWorkSessionPath {
    param([Parameter(Mandatory = $true)][string]$ReadyDir)
    return (Join-Path $ReadyDir $script:SessionFileName)
}

function Get-WsaDefaultSessionPermissions {
    return [ordered]@{
        upload    = 'allow'
        renew     = 'unset'
        update    = 'unset'
        downgrade = 'unset'
    }
}

function ConvertTo-WsaSessionPermissionValue {
    param($Value)
    if ($null -eq $Value) { return 'unset' }
    $text = ([string]$Value).Trim().ToLowerInvariant()
    if ($text -eq 'allow' -or $text -eq 'allowed' -or $text -eq 'yes' -or $text -eq 'true' -or $text -eq '1') { return 'allow' }
    if ($text -eq 'deny' -or $text -eq 'denied' -or $text -eq 'skip' -or $text -eq 'no' -or $text -eq 'false' -or $text -eq '0') { return 'deny' }
    return 'unset'
}

function Read-WsaSessionPermissions {
    param($Json)
    $permissions = Get-WsaDefaultSessionPermissions
    if ($null -eq $Json) { return $permissions }
    $source = $null
    if ((Test-WsaHasProperty $Json 'permissions') -and $null -ne $Json.permissions) {
        $source = $Json.permissions
    }
    if ($null -eq $source) { return $permissions }
    foreach ($key in @('upload', 'renew', 'update', 'downgrade')) {
        $raw = $null
        $found = $false
        if ($source -is [System.Collections.IDictionary]) {
            if ($source.Contains($key)) { $raw = $source[$key]; $found = $true }
        } elseif (Test-WsaHasProperty $source $key) {
            $raw = $source.$key
            $found = $true
        }
        if ($found) {
            $value = ConvertTo-WsaSessionPermissionValue -Value $raw
            if ($key -eq 'upload' -and $value -eq 'unset') { $value = 'allow' }
            $permissions[$key] = $value
        }
    }
    return $permissions
}

function Get-WsaSessionPermissionDecision {
    param($Session, [string]$Kind)
    $key = ([string]$Kind).Trim().ToLowerInvariant()
    if ($key -eq 'upload') { $fallback = 'allow' } else { $fallback = 'unset' }
    if ($null -eq $Session) { return $fallback }
    $permissions = $null
    if ($Session -is [System.Collections.IDictionary]) {
        if ($Session.Contains('permissions')) { $permissions = $Session['permissions'] }
    } elseif (Test-WsaHasProperty $Session 'permissions') {
        $permissions = $Session.permissions
    }
    if ($null -eq $permissions) { return $fallback }
    $raw = $null
    $found = $false
    if ($permissions -is [System.Collections.IDictionary]) {
        if ($permissions.Contains($key)) { $raw = $permissions[$key]; $found = $true }
    } elseif (Test-WsaHasProperty $permissions $key) {
        $raw = $permissions.$key
        $found = $true
    }
    if (-not $found) { return $fallback }
    $value = ConvertTo-WsaSessionPermissionValue -Value $raw
    if ($key -eq 'upload' -and $value -eq 'unset') { return 'allow' }
    return $value
}

function Set-WsaSessionPermissionDecision {
    param($Session, [string]$Kind, [string]$Decision)
    if ($null -eq $Session) { return }
    $key = ([string]$Kind).Trim().ToLowerInvariant()
    $value = ConvertTo-WsaSessionPermissionValue -Value $Decision
    if ($key -eq 'upload' -and $value -eq 'unset') { $value = 'allow' }
    if ($Session -is [System.Collections.IDictionary]) {
        $permissions = $null
        if ($Session.Contains('permissions') -and $null -ne $Session['permissions']) {
            $permissions = $Session['permissions']
        } else {
            $permissions = Get-WsaDefaultSessionPermissions
            $Session['permissions'] = $permissions
        }
        if ($permissions -is [System.Collections.IDictionary]) {
            $permissions[$key] = $value
        } else {
            $permissions.$key = $value
        }
    } elseif (Test-WsaHasProperty $Session 'permissions') {
        $Session.permissions.$key = $value
    }
}

function Get-WsaPermissionKindForTag {
    param([string]$Tag)
    switch ($Tag) {
        'Renew' { return 'renew' }
        'Update' { return 'update' }
        'Downgrade' { return 'downgrade' }
        default { return 'renew' }
    }
}

function Remove-WsaWorkSession {
    param([string]$Path = '')
    $target = if (-not [string]::IsNullOrWhiteSpace($Path)) { $Path } else { [string]$script:SessionPath }
    if (-not [string]::IsNullOrWhiteSpace($target)) {
        if (Test-Path -LiteralPath $target -PathType Leaf) {
            Remove-Item -LiteralPath $target -Force -ErrorAction SilentlyContinue
        }
        $tmp = $target + '.tmp'
        if (Test-Path -LiteralPath $tmp -PathType Leaf) {
            Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue
        }
    }
    $script:ActiveSession = $null
    $script:SessionPath = ''
    $script:SessionDoneIndex = $null
}

function Read-WsaWorkSession {
    param([Parameter(Mandatory = $true)][string]$Path)
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) { return $null }
    try {
        $utf8 = New-Object System.Text.UTF8Encoding($false)
        $text = [System.IO.File]::ReadAllText($Path, $utf8)
        $json = $text | ConvertFrom-Json
    } catch {
        Write-Host ("  [SESSION] workdone.json is not valid JSON ({0}); starting a new session." -f $_.Exception.Message) -ForegroundColor Yellow
        return $null
    }
    if ($null -eq $json -or
        -not (Test-WsaHasProperty $json 'schema') -or
        [int]$json.schema -ne 1 -or
        -not (Test-WsaHasProperty $json 'done') -or
        -not (Test-WsaHasProperty $json 'version') -or
        [string]::IsNullOrWhiteSpace([string]$json.version)) {
        Write-Host '  [SESSION] workdone.json has an unsupported or incomplete shape; starting a new session.' -ForegroundColor Yellow
        return $null
    }
    $session = [ordered]@{
        schema           = 1
        tool             = $(if (Test-WsaHasProperty $json 'tool') { [string]$json.tool } else { 'dsa-next-ready-to-upload' })
        source           = $(if (Test-WsaHasProperty $json 'source') { [string]$json.source } else { '' })
        version          = [string]$json.version
        critical         = $(if (Test-WsaHasProperty $json 'critical') { [bool]$json.critical } else { $false })
        permissions      = Read-WsaSessionPermissions -Json $json
        destination_path = $(if (Test-WsaHasProperty $json 'destination_path') { [string]$json.destination_path } else { '/' })
        product_version  = $(if (Test-WsaHasProperty $json 'product_version') { [string]$json.product_version } else { '' })
        repo             = $(if (Test-WsaHasProperty $json 'repo') { [string]$json.repo } else { '' })
        branch           = $(if (Test-WsaHasProperty $json 'branch') { [string]$json.branch } else { 'main' })
        created_at       = $(if (Test-WsaHasProperty $json 'created_at') { [string]$json.created_at } else { '' })
        updated_at       = $(if (Test-WsaHasProperty $json 'updated_at') { [string]$json.updated_at } else { '' })
        completed        = $(if (Test-WsaHasProperty $json 'completed') { [bool]$json.completed } else { $false })
        completed_at     = $(if (Test-WsaHasProperty $json 'completed_at') { [string]$json.completed_at } else { '' })
        total            = $(if (Test-WsaHasProperty $json 'total') { [int]$json.total } else { 0 })
        done             = (New-Object System.Collections.Generic.List[object])
        skipped          = (New-Object System.Collections.Generic.List[object])
    }
    foreach ($item in @($json.done)) {
        if ($null -eq $item) { continue }
        if (-not (Test-WsaHasProperty $item 'path') -or [string]::IsNullOrWhiteSpace([string]$item.path)) { continue }
        $session.done.Add([ordered]@{
            path             = [string]$item.path
            version          = $(if (Test-WsaHasProperty $item 'version') { [string]$item.version } else { '' })
            product_version  = $(if (Test-WsaHasProperty $item 'product_version') { [string]$item.product_version } else { '' })
            critical         = $(if (Test-WsaHasProperty $item 'critical') { [bool]$item.critical } else { $false })
            size             = $(if (Test-WsaHasProperty $item 'size') { [long]$item.size } else { [long]0 })
            archive_size     = $(if (Test-WsaHasProperty $item 'archive_size') { [long]$item.archive_size } else { [long]0 })
            destination_path = $(if (Test-WsaHasProperty $item 'destination_path') { [string]$item.destination_path } else { '' })
            origin           = $(if (Test-WsaHasProperty $item 'origin') { [string]$item.origin } else { 'upload' })
            completed_at     = $(if (Test-WsaHasProperty $item 'completed_at') { [string]$item.completed_at } else { '' })
        })
    }
    if (Test-WsaHasProperty $json 'skipped') {
        foreach ($item in @($json.skipped)) {
            if ($null -eq $item) { continue }
            if (-not (Test-WsaHasProperty $item 'path')) { continue }
            $session.skipped.Add([ordered]@{
                path       = [string]$item.path
                version    = $(if (Test-WsaHasProperty $item 'version') { [string]$item.version } else { '' })
                tag        = $(if (Test-WsaHasProperty $item 'tag') { [string]$item.tag } else { '' })
                critical   = $(if (Test-WsaHasProperty $item 'critical') { [bool]$item.critical } else { $false })
                skipped_at = $(if (Test-WsaHasProperty $item 'skipped_at') { [string]$item.skipped_at } else { '' })
            })
        }
    }
    return $session
}

function Save-WsaWorkSession {
    if ($null -eq $script:ActiveSession -or [string]::IsNullOrWhiteSpace([string]$script:SessionPath)) { return }
    $session = $script:ActiveSession
    $session.updated_at = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
    $doneEntries = New-Object System.Collections.Generic.List[object]
    foreach ($entry in $session.done) {
        if ($null -ne $entry) { $doneEntries.Add($entry) }
    }
    $skippedEntries = New-Object System.Collections.Generic.List[object]
    foreach ($entry in $session.skipped) {
        if ($null -ne $entry) { $skippedEntries.Add($entry) }
    }
    $permissionSnapshot = [ordered]@{
        upload    = (Get-WsaSessionPermissionDecision -Session $session -Kind 'upload')
        renew     = (Get-WsaSessionPermissionDecision -Session $session -Kind 'renew')
        update    = (Get-WsaSessionPermissionDecision -Session $session -Kind 'update')
        downgrade = (Get-WsaSessionPermissionDecision -Session $session -Kind 'downgrade')
    }
    $snapshot = [ordered]@{
        schema           = 1
        tool             = 'dsa-next-ready-to-upload'
        source           = [string]$session.source
        version          = [string]$session.version
        critical         = [bool]$session.critical
        permissions      = $permissionSnapshot
        destination_path = [string]$session.destination_path
        product_version  = [string]$session.product_version
        repo             = [string]$session.repo
        branch           = [string]$session.branch
        created_at       = [string]$session.created_at
        updated_at       = [string]$session.updated_at
        completed        = [bool]$session.completed
        completed_at     = [string]$session.completed_at
        total            = [int]$session.total
        done             = $doneEntries
        skipped          = $skippedEntries
    }
    $json = $snapshot | ConvertTo-Json -Depth 8
    $dir = Split-Path -Parent ([string]$script:SessionPath)
    if (-not [string]::IsNullOrWhiteSpace($dir) -and -not (Test-Path -LiteralPath $dir -PathType Container)) {
        [void][System.IO.Directory]::CreateDirectory($dir)
    }
    $tmp = ([string]$script:SessionPath) + '.tmp'
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($tmp, $json, $utf8)
    try {
        if (Test-Path -LiteralPath $script:SessionPath -PathType Leaf) {
            [System.IO.File]::Replace($tmp, [string]$script:SessionPath, $null)
        } else {
            [System.IO.File]::Move($tmp, [string]$script:SessionPath)
        }
    } catch {
        Copy-Item -LiteralPath $tmp -Destination $script:SessionPath -Force
        Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue
    }
}

function Rebuild-WsaSessionDoneIndex {
    $script:SessionDoneIndex = New-Object 'System.Collections.Generic.Dictionary[string,object]' -ArgumentList ([System.StringComparer]::Ordinal)
    if ($null -eq $script:ActiveSession) { return }
    foreach ($entry in $script:ActiveSession.done) {
        if ($null -eq $entry) { continue }
        $p = [string]$entry.path
        if (-not [string]::IsNullOrWhiteSpace($p)) {
            $script:SessionDoneIndex[$p] = $entry
        }
    }
}

function Get-WsaSessionDoneEntry {
    param([Parameter(Mandatory = $true)][string]$RelPath)
    if ($null -eq $script:SessionDoneIndex) { return $null }
    if ($script:SessionDoneIndex.ContainsKey($RelPath)) { return $script:SessionDoneIndex[$RelPath] }
    return $null
}

function Test-WsaSessionDoneEntry {
    param($Entry, [string]$RelPath, [long]$SourceSize, [bool]$Critical)
    if ($null -eq $Entry) { return $false }
    if ([string]$Entry.path -cne $RelPath) { return $false }
    if ([long]$Entry.size -ne $SourceSize) { return $false }
    if ([string]$Entry.product_version -cne [string]$script:ProductVersion) { return $false }
    if ([bool]$Entry.critical -ne $Critical) { return $false }
    if ([string]$Entry.destination_path -cne [string]$script:DestinationPath) { return $false }
    return $true
}

function Add-WsaSessionDoneEntry {
    param(
        [Parameter(Mandatory = $true)][string]$RelPath,
        [long]$SourceSize = 0,
        [string]$Version = '',
        [bool]$Critical = $false,
        [long]$ArchiveSize = 0,
        [string]$Origin = 'upload',
        [string]$CompletedAt = ''
    )
    if ($null -eq $script:ActiveSession) { return }
    if ([string]::IsNullOrWhiteSpace($Version)) { $Version = [string]$script:ActiveSession.version }
    $entry = Get-WsaSessionDoneEntry -RelPath $RelPath
    if ($null -eq $entry) {
        $entry = [ordered]@{}
        $script:ActiveSession.done.Add($entry)
        if ($null -ne $script:SessionDoneIndex) { $script:SessionDoneIndex[$RelPath] = $entry }
    }
    $existingArchive = [long]0
    if ($entry.Contains('archive_size')) { $existingArchive = [long]$entry['archive_size'] }
    $archiveValue = [long]$ArchiveSize
    if ($archiveValue -le 0) { $archiveValue = $existingArchive }
    $when = if (-not [string]::IsNullOrWhiteSpace($CompletedAt)) { $CompletedAt } else { [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ') }
    $entry['path'] = $RelPath
    $entry['version'] = $Version
    $entry['product_version'] = [string]$script:ProductVersion
    $entry['critical'] = [bool]$Critical
    $entry['size'] = [long]$SourceSize
    $entry['archive_size'] = $archiveValue
    $entry['destination_path'] = [string]$script:DestinationPath
    $entry['origin'] = $Origin
    $entry['completed_at'] = $when
    Save-WsaWorkSession
}

function Add-WsaSessionSkippedEntry {
    param([string]$RelPath, [string]$Version, [string]$Tag, [bool]$Critical)
    if ($null -eq $script:ActiveSession) { return }
    $found = $null
    foreach ($item in $script:ActiveSession.skipped) {
        if ($null -ne $item -and [string]$item.path -ceq $RelPath) { $found = $item; break }
    }
    if ($null -eq $found) {
        $found = [ordered]@{}
        $script:ActiveSession.skipped.Add($found)
    }
    $found['path'] = $RelPath
    $found['version'] = $Version
    $found['tag'] = $Tag
    $found['critical'] = [bool]$Critical
    $found['skipped_at'] = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
    Save-WsaWorkSession
}

function Initialize-WsaRoundSession {
    param(
        [Parameter(Mandatory = $true)][string]$ReadyDir,
        [Parameter(Mandatory = $true)][string]$SourceFullPath,
        [Parameter(Mandatory = $true)][string]$RoundVersion,
        [bool]$RoundCritical = $false,
        [string]$RoundDestinationPath = '/',
        [string]$RoundProductVersion = '',
        [string]$RoundRepo = '',
        [string]$RoundBranch = 'main',
        [int]$TotalJobs = 0
    )
    $path = Get-WsaWorkSessionPath -ReadyDir $ReadyDir
    $script:SessionPath = $path
    $now = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
    $resume = $false
    if ($null -ne $script:ActiveSession) {
        $active = $script:ActiveSession
        if ([string]$active.version -ceq $RoundVersion -and ([bool]$active.critical) -eq $RoundCritical) {
            $resume = $true
        }
    }
    if ($resume) {
        $session = $script:ActiveSession
        if (-not $session.Contains('permissions') -or $null -eq $session['permissions']) {
            $session['permissions'] = Get-WsaDefaultSessionPermissions
        }
        $session['source'] = $SourceFullPath
        $session['destination_path'] = $RoundDestinationPath
        $session['product_version'] = $RoundProductVersion
        $session['repo'] = $RoundRepo
        $session['branch'] = $RoundBranch
        $session['total'] = $TotalJobs
        $session['completed'] = $false
        $session['completed_at'] = ''
        if ([string]::IsNullOrWhiteSpace([string]$session['created_at'])) { $session['created_at'] = $now }
        Write-Host ("  [SESSION] resuming {0}: {1} file(s) already recorded as done; critical={2}, upload={3}, renew/update/downgrade={4}" -f $path, $session.done.Count, ([bool]$session.critical).ToString().ToLowerInvariant(), (Get-WsaSessionPermissionDecision -Session $session -Kind 'upload'), (Get-WsaSessionPermissionDecision -Session $session -Kind 'renew')) -ForegroundColor Cyan
    } else {
        $session = [ordered]@{
            schema           = 1
            tool             = 'dsa-next-ready-to-upload'
            source           = $SourceFullPath
            version          = $RoundVersion
            critical         = $RoundCritical
            permissions      = (Get-WsaDefaultSessionPermissions)
            destination_path = $RoundDestinationPath
            product_version  = $RoundProductVersion
            repo             = $RoundRepo
            branch           = $RoundBranch
            created_at       = $now
            updated_at       = $now
            completed        = $false
            completed_at     = ''
            total            = $TotalJobs
            done             = (New-Object System.Collections.Generic.List[object])
            skipped          = (New-Object System.Collections.Generic.List[object])
        }
        $script:ActiveSession = $session
        Write-Host ("  [SESSION] saving progress to {0}" -f $path) -ForegroundColor Cyan
    }
    Rebuild-WsaSessionDoneIndex
    Save-WsaWorkSession
}

# ---------------------------------------------------------------------------
# Interactive session helpers
# ---------------------------------------------------------------------------
function Read-WsaInteractiveSource {
    param([string]$Prompt)
    if ([Console]::IsInputRedirected) { return '' }
    while ($true) {
        $entered = ''
        try {
            $entered = ConvertTo-WsaInputText (Read-Host $Prompt)
        } catch {
            return ''
        }
        if ([string]::IsNullOrWhiteSpace($entered)) { return '' }
        if (Test-Path -LiteralPath $entered) { return $entered }
        Write-Host ("Path not found: {0} - please try again." -f $entered) -ForegroundColor Yellow
    }
}

function Read-WsaRetryChoice {
    if ([Console]::IsInputRedirected) { return 'exit' }
    Write-Host ''
    Write-Host 'Error detected. Press Ctrl+R to retry this upload, or Ctrl+C to exit.' -ForegroundColor Yellow
    $oldTreat = $false
    try {
        $oldTreat = [Console]::TreatControlCAsInput
        [Console]::TreatControlCAsInput = $true
    } catch {
    }
    try {
        while ($true) {
            $key = $null
            try {
                $key = [Console]::ReadKey($true)
            } catch {
                return 'exit'
            }
            $ctrl = (([int]$key.Modifiers -band [int][System.ConsoleModifiers]::Control) -ne 0)
            if ($key.Key -eq [System.ConsoleKey]::C -and $ctrl) {
                Write-Host ''
                return 'exit'
            }
            if ($key.Key -eq [System.ConsoleKey]::R) {
                Write-Host 'Retry requested.' -ForegroundColor Cyan
                return 'retry'
            }
        }
    } finally {
        try {
            [Console]::TreatControlCAsInput = $oldTreat
        } catch {
        }
    }
}

function Read-WsaVersionPrompt {
    param([string]$Current = '')
    if ([Console]::IsInputRedirected) {
        if ([string]::IsNullOrWhiteSpace($Current)) { throw 'Version is required.' }
        return $Current
    }
    while ($true) {
        $prompt = if ([string]::IsNullOrWhiteSpace($Current)) {
            'Version for this upload (required, for example: 1.3)'
        } else {
            ("Version for this upload (current: {0}; press Enter to keep)" -f $Current)
        }
        $entered = ''
        try {
            $entered = ConvertTo-WsaInputText (Read-Host $prompt)
        } catch {
            throw 'Version input cancelled.'
        }
        if ([string]::IsNullOrWhiteSpace($entered)) {
            if (-not [string]::IsNullOrWhiteSpace($Current)) { return $Current }
            Write-Host 'Version is required (for example: 1.3). Press Ctrl+C to exit.' -ForegroundColor Yellow
            continue
        }
        if ($entered -match '[\r\n]') {
            Write-Host 'Version must not contain line breaks.' -ForegroundColor Yellow
            continue
        }
        return $entered
    }
}

function Read-WsaRepoPathPrompt {
    param([string]$Hint = '')
    if ([Console]::IsInputRedirected) { return '' }
    if (-not [string]::IsNullOrWhiteSpace($Hint)) {
        Write-Host ("  {0}" -f $Hint) -ForegroundColor Yellow
    }
    while ($true) {
        $entered = ''
        try {
            $entered = ConvertTo-WsaInputText (Read-Host 'Destination path inside DSA Next structure (for example: kernel/vmlinux or assets/ui_icons/restart.png; press Ctrl+C to exit)')
        } catch {
            throw 'Destination path input cancelled.'
        }
        if ([string]::IsNullOrWhiteSpace($entered)) {
            Write-Host 'Destination path is required.' -ForegroundColor Yellow
            continue
        }
        if ($entered -match '[\r\n]' -or $entered -match '^[A-Za-z]:') {
            Write-Host 'Enter a relative path inside the DSA Next structure (for example: kernel/vmlinux or assets/ui_icons/restart.png).' -ForegroundColor Yellow
            continue
        }
        $normalized = $entered.Replace('\', '/').Trim().TrimStart('/')
        if ([string]::IsNullOrWhiteSpace($normalized) -or $normalized -match '(^|/)\.\.(/|$)') {
            Write-Host 'Enter a relative path inside the DSA Next structure (for example: kernel/vmlinux or assets/ui_icons/restart.png).' -ForegroundColor Yellow
            continue
        }
        return $normalized
    }
}

function Read-WsaDestinationPrompt {
    param([string]$Current = '')
    if ([Console]::IsInputRedirected) { return $Current }
    while ($true) {
        $prompt = if ([string]::IsNullOrWhiteSpace($Current)) {
            'Destination path where this file should be installed (for example: / or C:\Program Files\DSA Next)'
        } else {
            ("Destination path where this file should be installed (current: {0}; press Enter to keep)" -f $Current)
        }
        $entered = ''
        try {
            $entered = ConvertTo-WsaInputText (Read-Host $prompt)
        } catch {
            throw 'Destination path input cancelled.'
        }
        if ([string]::IsNullOrWhiteSpace($entered)) { return $Current }
        if ($entered -match '[\r\n]') {
            Write-Host 'Destination path must not contain line breaks.' -ForegroundColor Yellow
            continue
        }
        return $entered
    }
}

function Read-WsaCriticalPrompt {
    param([string]$Scope)
    if (-not $script:Interactive) { return [bool]$Critical }
    while ($true) {
        $prompt = "Is this update critical for {0}? Critical updates block the DSA Next client and hide Update Later. Yes/No [y/N]" -f $Scope
        $entered = ''
        try {
            $entered = Read-Host $prompt
        } catch {
            return [bool]$Critical
        }
        if ($null -eq $entered) { return [bool]$Critical }
        $choice = ([string]$entered).Trim().ToLowerInvariant()
        if ($choice -eq 'y' -or $choice -eq 'yes') { return $true }
        if ($choice -eq '' -or $choice -eq 'n' -or $choice -eq 'no') { return $false }
        Write-Host 'Please enter y (Yes / critical) or n (No / not critical).' -ForegroundColor Yellow
    }
}

function Read-WsaRenewConfirmation {
    param([string]$RelPath, $Check)
    if (-not $script:Interactive) { return $true }
    $remoteShown = if ([string]::IsNullOrWhiteSpace([string]$Check.RemoteVersion)) { '(none)' } else { [string]$Check.RemoteVersion }
    while ($true) {
        $prompt = "GitHub version for {0} is {1}; incoming version is {2} (tag: {3}). Allow upload/renew/update/downgrade for this session? [y/N]" -f $RelPath, $remoteShown, $Check.IncomingVersion, $Check.Tag
        $entered = ''
        try {
            $entered = Read-Host $prompt
        } catch {
            return $false
        }
        if ($null -eq $entered) { return $false }
        $choice = ([string]$entered).Trim().ToLowerInvariant()
        if ($choice -eq 'y' -or $choice -eq 'yes') { return $true }
        if ($choice -eq '' -or $choice -eq 'n' -or $choice -eq 'no') { return $false }
        Write-Host 'Please enter y (allow this session) or n (skip existing files).' -ForegroundColor Yellow
    }
}

function Read-WsaResumeChoice {
    param($Session, [string]$SessionPath)
    if (-not $script:Interactive) { return 'continue' }
    $doneCount = 0
    $doneList = $null
    if ($Session -is [System.Collections.IDictionary]) {
        if ($Session.Contains('done')) { $doneList = $Session['done'] }
    } elseif (Test-WsaHasProperty $Session 'done') {
        $doneList = $Session.done
    }
    if ($null -ne $doneList) {
        if ($doneList -is [System.Collections.ICollection]) { $doneCount = $doneList.Count }
        elseif ($doneList -is [System.Collections.IEnumerable] -and -not ($doneList -is [string])) {
            foreach ($ignored in $doneList) { $doneCount++ }
        }
    }
    $versionText = if ([string]::IsNullOrWhiteSpace([string]$Session.version)) { '(none)' } else { [string]$Session.version }
    $criticalText = if ([bool]$Session.critical) { 'yes' } else { 'no' }
    $completedText = if ([bool]$Session.completed) { 'yes' } else { 'no' }
    $updatedText = if ([string]::IsNullOrWhiteSpace([string]$Session.updated_at)) { '(unknown)' } else { [string]$Session.updated_at }
    Write-Host ''
    Write-Host 'Previous upload session found (workdone.json):' -ForegroundColor Cyan
    Write-Host ("  File      : {0}" -f $SessionPath)
    Write-Host ("  Source    : {0}" -f [string]$Session.source)
    Write-Host ("  Version   : {0} (critical: {1})" -f $versionText, $criticalText)
    Write-Host ("  Progress  : {0} file(s) already done, last update {1}" -f $doneCount, $updatedText)
    Write-Host ("  Completed : {0}" -f $completedText)
    Write-Host '  Continue previous work from where it stopped, or start again from the beginning?' -ForegroundColor Yellow
    while ($true) {
        $entered = ''
        try {
            $entered = ConvertTo-WsaInputText (Read-Host 'Do you want to continue the previous work? [Y = continue / N = start from the beginning]')
        } catch {
            return 'continue'
        }
        $choice = ([string]$entered).Trim().ToLowerInvariant()
        if ($choice -eq '' -or $choice -eq 'y' -or $choice -eq 'yes' -or $choice -eq 'continue' -or $choice -eq 'c') { return 'continue' }
        if ($choice -eq 'n' -or $choice -eq 'no' -or $choice -eq 'fresh' -or $choice -eq 'start' -or $choice -eq 'restart' -or $choice -eq 'beginning') { return 'fresh' }
        Write-Host 'Please enter Y to continue previous work or N to start from the beginning.' -ForegroundColor Yellow
    }
}

function Invoke-WsaUploadRound {
    param(
        [Parameter(Mandatory = $true)][string]$RoundSource,
        [Parameter(Mandatory = $true)][string]$RoundVersion
    )

    $sourceItem = Get-Item -LiteralPath $RoundSource -Force -ErrorAction Stop
    $script:ReadyDir = Resolve-WsaReadyToUploadDir -SourceItem $sourceItem -Explicit $OutputDir
    $jobs = New-Object System.Collections.Generic.List[object]

    if ($sourceItem.PSIsContainer) {
        $root = Resolve-WsaPayloadFolder -FolderPath $sourceItem.FullName
        $rootPrefix = $root.TrimEnd('\', '/') + '\'
        $structurePrefix = ''
        if (-not (Test-DsaPayloadRoot -FolderPath $root)) {
            $imageVersion = Get-DsaImageVersionForFolder $root
            if (-not [string]::IsNullOrWhiteSpace($imageVersion)) {
                $structurePrefix = 'images/images/' + $imageVersion
            } else {
                $structurePrefix = Get-WsaKnownDirectorySuffix -FolderPath $root
            }
            if (-not [string]::IsNullOrWhiteSpace($structurePrefix)) {
                Write-Host ("  [PATH] auto-detected DSA Next folder prefix: {0}" -f $structurePrefix) -ForegroundColor Cyan
            }
        }
        $readyFull = [System.IO.Path]::GetFullPath($script:ReadyDir).TrimEnd('\', '/')
        $rootFull = [System.IO.Path]::GetFullPath($root).TrimEnd('\', '/')
        if ($readyFull -ieq $rootFull -or $readyFull.StartsWith($rootFull + '\', [System.StringComparison]::OrdinalIgnoreCase)) {
            throw "Ready-to-upload folder must be outside the source folder: $readyFull"
        }
        $files = @(
            Get-ChildItem -LiteralPath $root -Recurse -File -Force -ErrorAction Stop |
                Sort-Object FullName
        )
        if ($files.Count -eq 0) {
            throw "No files found in source folder: $root"
        }
        foreach ($file in $files) {
            $rel = $file.FullName.Substring($rootPrefix.Length).Replace('\', '/')
            if (-not [string]::IsNullOrWhiteSpace($structurePrefix)) {
                $rel = ($structurePrefix.Trim('/') + '/' + $rel.TrimStart('/'))
            }
            if ([string]::IsNullOrWhiteSpace($rel) -or $rel -match '[\r\n]') {
                throw "Invalid relative path for source file: $($file.FullName)"
            }
            # Per-machine state is written by the installer/first run; never ship it.
            if ($rel -ieq 'dsa-next-state.json') {
                Write-Host ("  [SKIP] {0} is per-machine state and is not uploaded" -f $rel) -ForegroundColor DarkGray
                continue
            }
            $jobs.Add([pscustomobject]@{ SourceFile = $file.FullName; RepoPath = $rel })
        }
    } else {
        if ($All) {
            throw "All/directory mode requires a folder, not a file: $RoundSource"
        }
        $rel = Get-WsaSingleFileRepoPath -FilePath $sourceItem.FullName -ExplicitRepoPath $RepoPath
        if ([string]::IsNullOrWhiteSpace($rel) -or $rel -match '[\r\n]') {
            throw "Invalid repository path for $($sourceItem.FullName)"
        }
        $jobs.Add([pscustomobject]@{ SourceFile = $sourceItem.FullName; RepoPath = $rel })
    }

    [void][System.IO.Directory]::CreateDirectory($script:ReadyDir)

    # Ask the critical flag once for the whole round/folder and apply the
    # same answer to every file in this round.
    $criticalScope = if ($sourceItem.PSIsContainer) {
        "all {0} file(s) in folder '{1}'" -f $jobs.Count, $sourceItem.Name
    } else {
        $jobs[0].RepoPath
    }
    $roundCritical = $false
    if ($null -ne $script:ActiveSession -and [string]$script:ActiveSession.version -ceq [string]$RoundVersion) {
        $roundCritical = [bool]$script:ActiveSession.critical
        Write-Host ("  [SESSION] using saved critical={0} from workdone.json" -f $roundCritical.ToString().ToLowerInvariant()) -ForegroundColor Cyan
    } else {
        $roundCritical = [bool](Read-WsaCriticalPrompt -Scope $criticalScope)
    }

    if ($NoUpload) {
        if ([string]::IsNullOrWhiteSpace($script:DestinationPath)) { $script:DestinationPath = '/' }
        if ([string]::IsNullOrWhiteSpace($script:ProductVersion)) { $script:ProductVersion = '1.2.0' }
        $script:DestinationPath = $script:DestinationPath.Trim()
        $script:ProductVersion = $script:ProductVersion.Trim()
        Write-Host ''
        Write-Host 'DSA Next - Ready to Upload (sign only, no upload)'
        Write-Host ("  Source files : {0}" -f $jobs.Count)
        Write-Host ("  Version      : {0}" -f $RoundVersion)
        Write-Host ("  Destination  : {0}" -f $script:DestinationPath)
        Write-Host ("  Product ver. : {0}" -f $script:ProductVersion)
        Write-Host ("  Ready folder : {0}" -f $script:ReadyDir)
        Write-Host ''
        $index = 0
        $total = $jobs.Count
        foreach ($job in $jobs) {
            $index++
            Write-Host ("[{0}/{1}] {2}" -f $index, $total, $job.RepoPath)
            $outFile = Join-Path $script:ReadyDir ($job.RepoPath -replace '/', '\')
            $work = Join-Path $script:ReadyDir ('.dsa-next-work-' + [Guid]::NewGuid().ToString('N'))
            [void][System.IO.Directory]::CreateDirectory($work)
            try {
                $result = New-WsaSignedContainer `
                    -SourceFile $job.SourceFile `
                    -Version $RoundVersion `
                    -RepoPath $job.RepoPath `
                    -DestinationPath $script:DestinationPath `
                    -ProductVersion $script:ProductVersion `
                    -Thumbprint $Thumbprint `
                    -SevenZip $SevenZip `
                    -OutputFile $outFile `
                    -TempRoot $work `
                    -Critical:$roundCritical
                Write-Host ("  Signed container ready: original={0} bytes, container={1} bytes, critical={2} -> {3}" -f $result.Size, $result.ArchiveSize, ([bool]$roundCritical).ToString().ToLowerInvariant(), $result.OutputFile)
                Show-WsaSignedContainerMetadataHuman -Path $outFile -Indent '    '
            } finally {
                if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue }
            }
        }
        Write-Host ''
        Write-Host ("Prepared {0} signed container(s) in {1} (not uploaded)." -f $jobs.Count, $script:ReadyDir)
        return
    }

    # Online mode: direct GitHub API / LFS upload.
    if (-not (Get-Command gh -ErrorAction SilentlyContinue)) {
        throw 'GitHub CLI (gh) was not found in PATH. Install/connect GitHub CLI to upload.'
    }
    $script:RepoSlug = Resolve-WsaHostSlug -Value $HostRepo
    $script:ApiWorkDir = Join-Path $script:ReadyDir ('.dsa-next-work-' + [Guid]::NewGuid().ToString('N'))
    [void][System.IO.Directory]::CreateDirectory($script:ApiWorkDir)
    try {
        # Token only in memory (used for direct Git LFS HTTP requests).
        $tokenRes = Invoke-WsaGh -GhArgs @('auth', 'token') -AllowFailure
        if ($tokenRes.ExitCode -eq 0 -and -not [string]::IsNullOrWhiteSpace($tokenRes.Text)) {
            $script:GhToken = $tokenRes.Text.Trim()
        } elseif (-not [string]::IsNullOrWhiteSpace($env:GH_TOKEN)) {
            $script:GhToken = $env:GH_TOKEN.Trim()
        } else {
            throw ("Unable to get a GitHub token from 'gh auth token' or GH_TOKEN. Run 'gh auth login' and retry.`n{0}" -f $tokenRes.Text.Trim())
        }

        $repoRes = Invoke-WsaGhApi -Endpoint ("repos/{0}" -f $script:RepoSlug) -AllowFailure
        if ($repoRes.ExitCode -ne 0) {
            throw ("Cannot access GitHub repository {0}: {1}" -f $script:RepoSlug, $repoRes.Text.Trim())
        }
        $repoInfo = $repoRes.Text | ConvertFrom-Json
        if ((Test-WsaHasProperty $repoInfo 'permissions') -and $repoInfo.permissions -and (Test-WsaHasProperty $repoInfo.permissions 'push')) {
            if (-not [bool]$repoInfo.permissions.push) {
                throw ("GitHub token does not have push permission for {0}." -f $script:RepoSlug)
            }
        }

        # Capability gate: host Action must already be upgraded to the new
        # file-level signed minimal-manifest format. Never fall back to v2 hashes.
        $workflowText = Get-WsaRemoteFileText -Path ('.github/workflows/' + $script:WorkflowFile)
        if ($workflowText -notmatch 'update_manifest\.py') {
            throw ("GitHub workflow .github/workflows/{0} on {1}@{2} is not the file-level signed updater workflow." -f $script:WorkflowFile, $script:RepoSlug, $script:Branch)
        }
        $hostScriptText = Get-WsaRemoteFileText -Path 'scripts/update_manifest.py'
        if ($hostScriptText -notmatch 'WSANXTF2') {
            throw ("GitHub host Action on {0}@{1} is still the old hash/signature manifest format. Update .github/workflows/{2} and scripts/update_manifest.py to the file-level signed format (WSANXTF2) first; refusing to add hash/signature fields to manifest JSON." -f $script:RepoSlug, $script:Branch, $script:WorkflowFile)
        }
        if ($hostScriptText -notmatch 'critical') {
            throw ("GitHub host Action on {0}@{1} does not support the signed 'critical' update metadata flag yet. Update .github/workflows/{2} and scripts/update_manifest.py first." -f $script:RepoSlug, $script:Branch, $script:WorkflowFile)
        }
        if ($hostScriptText -notmatch 'update_message') {
            throw ("GitHub host Action on {0}@{1} does not support the top-level manifest 'update_message' field yet. Update .github/workflows/{2} and scripts/update_manifest.py first." -f $script:RepoSlug, $script:Branch, $script:WorkflowFile)
        }
        if ($hostScriptText -notmatch 'dsa-next-outer-v1') {
            throw ("GitHub host Action on {0}@{1} still signs/verifies the old outer scheme. Update scripts/update_manifest.py to OUTER_SCHEME = 'dsa-next-outer-v1' first so it matches DSA Next's signed containers." -f $script:RepoSlug, $script:Branch)
        }

        $remoteManifest = Get-WsaRemoteManifest
        if ([string]::IsNullOrWhiteSpace($script:DestinationPath)) {
            if ((Test-WsaHasProperty $remoteManifest 'destination_path') -and -not [string]::IsNullOrWhiteSpace([string]$remoteManifest.destination_path)) {
                $script:DestinationPath = [string]$remoteManifest.destination_path
            } else {
                $script:DestinationPath = '/'
            }
        }
        $script:DestinationPath = $script:DestinationPath.Trim()
        if ($script:DestinationPath -match '[\r\n]') { throw 'DestinationPath must not contain line breaks.' }
        if ([string]::IsNullOrWhiteSpace($script:ProductVersion)) {
            if ((Test-WsaHasProperty $remoteManifest 'product_version') -and -not [string]::IsNullOrWhiteSpace([string]$remoteManifest.product_version)) {
                $script:ProductVersion = [string]$remoteManifest.product_version
            } else {
                $script:ProductVersion = '1.2.0'
            }
        }
        $script:ProductVersion = $script:ProductVersion.Trim()
        if ($script:ProductVersion -match '[\r\n]') { throw 'ProductVersion must not contain line breaks.' }

        Initialize-WsaRoundSession `
            -ReadyDir $script:ReadyDir `
            -SourceFullPath $sourceItem.FullName `
            -RoundVersion $RoundVersion `
            -RoundCritical ([bool]$roundCritical) `
            -RoundDestinationPath $script:DestinationPath `
            -RoundProductVersion $script:ProductVersion `
            -RoundRepo $script:RepoSlug `
            -RoundBranch $script:Branch `
            -TotalJobs $jobs.Count

        Write-Host ''
        Write-Host 'DSA Next - Ready to Upload'
        Write-Host ("  Source files : {0}" -f $jobs.Count)
        Write-Host ("  Version      : {0}" -f $RoundVersion)
        Write-Host ("  Destination  : {0}" -f $script:DestinationPath)
        Write-Host ("  Product ver. : {0}" -f $script:ProductVersion)
        Write-Host ("  Ready folder : {0}" -f $script:ReadyDir)
        Write-Host ("  Session file : {0}" -f $script:SessionPath)
        Write-Host ("  GitHub repo  : {0} (branch {1})" -f $script:RepoSlug, $script:Branch)
        Write-Host ("  Host Action  : file-level signed format ready (WSANXTF2 detected)")
        Write-Host ("  Work mode    : direct GitHub API/LFS; no local clone, no local temp root, no local manifest edits")
        Write-Host ("  Max attempts : {0} (0 = unlimited)" -f $MaxAttempts)
        Write-Host ''

        $completed = 0
        $sessionSkipped = 0
        $skipped = 0
        $total = $jobs.Count
        $index = 0
        # Upload/renew/update/downgrade permission is asked at most once per
        # session and stored in workdone.json; later files, retries and resumed
        # sessions reuse the saved decision without prompting again.
        foreach ($job in $jobs) {
            $index++
            Write-Host ''
            Write-Host ("[{0}/{1}] {2}" -f $index, $total, $job.RepoPath)

            # Resume fast-path: if workdone.json already recorded this file as
            # uploaded for this session, skip it without touching remote/GitHub.
            $doneEntry = Get-WsaSessionDoneEntry -RelPath $job.RepoPath
            if ($null -ne $doneEntry) {
                $jobSourceSize = [long](Get-Item -LiteralPath $job.SourceFile -Force -ErrorAction Stop).Length
                if (Test-WsaSessionDoneEntry -Entry $doneEntry -RelPath $job.RepoPath -SourceSize $jobSourceSize -Critical ([bool]$roundCritical)) {
                    $sessionSkipped++
                    Write-Host ("  [SESSION] ALREADY_DONE     OK  workdone.json has version {0}, critical {1}, size {2}; skipping (completed {3})" -f $doneEntry.version, ([bool]$doneEntry.critical).ToString().ToLowerInvariant(), $jobSourceSize, $doneEntry.completed_at) -ForegroundColor DarkGray
                    $leftoverFile = Join-Path $script:ReadyDir ($job.RepoPath -replace '/', '\')
                    if (Test-Path -LiteralPath $leftoverFile -PathType Leaf) {
                        Remove-WsaReadyContainer -RelPath $job.RepoPath
                    }
                    continue
                }
            }

            # Hidden online check: fetch manifest.json silently (no raw JSON
            # dump), compare this file's incoming version with the existing
            # GitHub entry, and apply an Update/Downgrade/Renew/New tag.
            $checkManifest = $remoteManifest
            try { $checkManifest = Get-WsaRemoteManifest } catch { }
            $check = Get-WsaRemoteEntryCheck -Manifest $checkManifest -RelPath $job.RepoPath -IncomingVersion $RoundVersion
            $tagColor = 'Green'
            if ($check.Tag -eq 'Update') { $tagColor = 'Yellow' }
            elseif ($check.Tag -eq 'Downgrade') { $tagColor = 'Blue' }
            elseif ($check.Tag -eq 'Renew') { $tagColor = 'Cyan' }
            elseif ($check.Tag -eq 'Unknown') { $tagColor = 'Yellow' }
            Write-Host ("  [REMOTE CHECK] {0} | {1}" -f $job.RepoPath, $check.Summary) -ForegroundColor $tagColor

            $proceed = $true
            $forceRenew = $false
            if ($check.Exists) {
                $permissionKind = Get-WsaPermissionKindForTag -Tag $check.Tag
                $permissionDecision = Get-WsaSessionPermissionDecision -Session $script:ActiveSession -Kind $permissionKind
                $decisionFromSession = ($permissionDecision -ne 'unset')
                if (-not $decisionFromSession) {
                    $allowed = [bool](Read-WsaRenewConfirmation -RelPath $job.RepoPath -Check $check)
                    $permissionDecision = if ($allowed) { 'allow' } else { 'deny' }
                    foreach ($permKind in @('renew', 'update', 'downgrade')) {
                        Set-WsaSessionPermissionDecision -Session $script:ActiveSession -Kind $permKind -Decision $permissionDecision
                    }
                    Set-WsaSessionPermissionDecision -Session $script:ActiveSession -Kind 'upload' -Decision 'allow'
                    if ($null -ne $script:ActiveSession) { Save-WsaWorkSession }
                    Write-Host ("  [SESSION] saved permission upload=allow renew/update/downgrade={0} for this session" -f $permissionDecision) -ForegroundColor Cyan
                } else {
                    Write-Host ("  [SESSION] using saved {0} permission={1} from workdone.json" -f $permissionKind, $permissionDecision) -ForegroundColor Cyan
                }
                $proceed = ($permissionDecision -eq 'allow')
                if ($proceed -and $check.Tag -eq 'Renew' -and ($script:Interactive -or $decisionFromSession)) { $forceRenew = $true }
            }
            if (-not $proceed) {
                $skipped++
                Write-Host ("  [SKIPPED] saved session permission denied upload/renew/update/downgrade for {0} (tag {1})." -f $job.RepoPath, $check.Tag) -ForegroundColor Yellow
                Add-WsaSessionSkippedEntry -RelPath $job.RepoPath -Version $RoundVersion -Tag $check.Tag -Critical ([bool]$roundCritical)
                continue
            }

            $attemptsUsed = Invoke-WsaUploadOneFile -SourceFile $job.SourceFile -RelPath $job.RepoPath -ExpectedVersion $RoundVersion -ForceRenew:$forceRenew -Critical:$roundCritical
            $completed++
            $jobSourceSize = [long](Get-Item -LiteralPath $job.SourceFile -Force -ErrorAction Stop).Length
            Add-WsaSessionDoneEntry -RelPath $job.RepoPath -SourceSize $jobSourceSize -Version $RoundVersion -Critical ([bool]$roundCritical)
            Write-Host ("  Verified and manifest updated ({0}/{1} complete, {2} attempt(s), tag {3}, critical {4})." -f $completed, $total, $attemptsUsed, $check.Tag, ([bool]$roundCritical).ToString().ToLowerInvariant())
            if ($index -lt $total) {
                Write-Host '  Moving to next file...'
            }
        }

        $completedSessionPath = [string]$script:SessionPath
        if ($null -ne $script:ActiveSession) {
            $script:ActiveSession['completed'] = $true
            $script:ActiveSession['completed_at'] = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
            Save-WsaWorkSession
        }

        Write-Host ''
        if ($sessionSkipped -gt 0 -or $skipped -gt 0) {
            Write-Host ("All done: {0}/{1} file(s) verified on GitHub this run, {2} already done in previous session, {3} skipped; manifest.json updated to version {4}." -f $completed, $total, $sessionSkipped, $skipped, $RoundVersion)
        } else {
            Write-Host ("All done: {0}/{1} file(s) verified on GitHub and manifest.json updated to version {2}." -f $completed, $total, $RoundVersion)
        }
        if (-not [string]::IsNullOrWhiteSpace($completedSessionPath)) {
            Remove-WsaWorkSession -Path $completedSessionPath
            Write-Host ("  [SESSION] cleared session file after successful direct upload: {0}" -f $completedSessionPath) -ForegroundColor Cyan
        }
    } finally {
        if (Test-Path -LiteralPath $script:ApiWorkDir) {
            Remove-Item -LiteralPath $script:ApiWorkDir -Recurse -Force -ErrorAction SilentlyContinue
        }
        Remove-WsaReadyDirIfEmpty -Dir $script:ReadyDir
    }
}

# ---------------------------------------------------------------------------
# Main
# ---------------------------------------------------------------------------
try {
    if ($Source -ieq 'all') {
        # Legacy style: ready-to-upload.bat all <folder> <version>
        $All = $true
        $legacySource = $Version
        $legacyVersion = $DestinationPath
        $Source = $legacySource
        $Version = $legacyVersion
        $DestinationPath = ''
    }

    $Source = ConvertTo-WsaInputText $Source
    $Version = ConvertTo-WsaInputText $Version
    if ($Version -match '[\r\n]') {
        throw 'Version must not contain line breaks.'
    }

    $signerPath = Join-Path $PSScriptRoot 'wsa-signing.ps1'
    if (-not (Test-Path -LiteralPath $signerPath -PathType Leaf)) {
        throw "Local signer script not found: $signerPath"
    }
    . $signerPath
    if (-not (Get-Command New-WsaSignedContainer -ErrorAction SilentlyContinue)) {
        throw "New-WsaSignedContainer was not loaded from $signerPath"
    }

    if (-not [string]::IsNullOrWhiteSpace($DestinationPath)) {
        $DestinationPath = $DestinationPath.Trim()
        if ($DestinationPath -match '[\r\n]') { throw 'DestinationPath must not contain line breaks.' }
    }
    if (-not [string]::IsNullOrWhiteSpace($ProductVersion)) {
        $ProductVersion = $ProductVersion.Trim()
        if ($ProductVersion -match '[\r\n]') { throw 'ProductVersion must not contain line breaks.' }
    }
    $script:DestinationPath = $DestinationPath
    $script:ProductVersion = $ProductVersion

    $interactive = -not [Console]::IsInputRedirected
    $script:Interactive = $interactive

    $currentSource = $Source
    if ([string]::IsNullOrWhiteSpace($currentSource)) {
        if (-not $interactive) { throw 'Source path is required.' }
        $currentSource = Read-WsaInteractiveSource -Prompt 'Source destination path (folder or single file; drag & drop here; press Ctrl+C to exit)'
        if ([string]::IsNullOrWhiteSpace($currentSource)) { exit 0 }
    } elseif (-not (Test-Path -LiteralPath $currentSource)) {
        throw "Source path not found: $currentSource"
    }

    $versionArgProvided = -not [string]::IsNullOrWhiteSpace($Version)
    $isInitialRound = $true
    $needPrompts = $true
    while ($true) {
        $retryRound = $false
        try {
            $sourceItem = Get-Item -LiteralPath $currentSource -Force -ErrorAction Stop

            if ($needPrompts -and -not $NoUpload) {
                $script:ActiveSession = $null
                $script:SessionPath = ''
                $script:SessionDoneIndex = $null
                $preReadyDir = Resolve-WsaReadyToUploadDir -SourceItem $sourceItem -Explicit $OutputDir
                $preSessionPath = Get-WsaWorkSessionPath -ReadyDir $preReadyDir
                if (Test-Path -LiteralPath $preSessionPath -PathType Leaf) {
                    $existingSession = Read-WsaWorkSession -Path $preSessionPath
                    if ($null -ne $existingSession) {
                        $explicitConflict = $isInitialRound -and $versionArgProvided -and ([string]$existingSession.version -cne $Version)
                        $sourceConflict = $false
                        if ($isInitialRound -and -not [string]::IsNullOrWhiteSpace([string]$existingSession.source)) {
                            $currentSourceFull = [System.IO.Path]::GetFullPath($sourceItem.FullName).TrimEnd('\', '/')
                            $sessionSourceFull = [System.IO.Path]::GetFullPath([string]$existingSession.source).TrimEnd('\', '/')
                            $sourceConflict = ($sessionSourceFull -ine $currentSourceFull)
                        }
                        $removeReason = ''
                        if ([bool]$existingSession.completed) {
                            $removeReason = 'previous session was already completed'
                        } elseif ($explicitConflict) {
                            $removeReason = ("previous session is for version {0}; requested version is {1}" -f $existingSession.version, $Version)
                        } elseif ($sourceConflict) {
                            $removeReason = ("previous session is for a different source folder: {0}" -f [string]$existingSession.source)
                        }
                        if (-not [string]::IsNullOrWhiteSpace($removeReason)) {
                            Remove-Item -LiteralPath $preSessionPath -Force -ErrorAction SilentlyContinue
                            $preSessionTmp = $preSessionPath + '.tmp'
                            if (Test-Path -LiteralPath $preSessionTmp -PathType Leaf) {
                                Remove-Item -LiteralPath $preSessionTmp -Force -ErrorAction SilentlyContinue
                            }
                            Write-Host ("  [SESSION] removed old workdone.json ({0}) -> starting a new session." -f $removeReason) -ForegroundColor Yellow
                        } else {
                            $script:ActiveSession = $existingSession
                            $script:SessionPath = $preSessionPath
                            $Version = [string]$existingSession.version
                            $savedUpload = Get-WsaSessionPermissionDecision -Session $existingSession -Kind 'upload'
                            $savedRenew = Get-WsaSessionPermissionDecision -Session $existingSession -Kind 'renew'
                            Write-Host ("  [SESSION] detected workdone.json; auto-continuing with saved permission: {0} file(s) done, version {1}, critical={2}, upload={3}, renew/update/downgrade={4}." -f $existingSession.done.Count, $existingSession.version, ([bool]$existingSession.critical).ToString().ToLowerInvariant(), $savedUpload, $savedRenew) -ForegroundColor Green
                        }
                    }
                }
            }

            if ($needPrompts) {
                if ($isInitialRound) {
                    if ([string]::IsNullOrWhiteSpace($Version)) {
                        if (-not $interactive) {
                            throw 'Version is required. Example: ready-to-upload.bat "D:\path\to\DSA Next" 1.3'
                        }
                        $Version = Read-WsaVersionPrompt -Current ''
                    }
                } elseif ($interactive -and $null -eq $script:ActiveSession) {
                    # New source after a completed upload: ask version again.
                    # Top-level destination_path comes from the remote manifest
                    # (or an explicit -DestinationPath); per-file path is
                    # auto-resolved from the embedded DSA Next structure/file name.
                    $Version = Read-WsaVersionPrompt -Current $Version
                }
            }

            $Version = ConvertTo-WsaInputText $Version
            if ([string]::IsNullOrWhiteSpace($Version)) { throw 'Version is required.' }
            if ($Version -match '[\r\n]') { throw 'Version must not contain line breaks.' }
            if (-not [string]::IsNullOrWhiteSpace($DestinationPath)) {
                $DestinationPath = $DestinationPath.Trim()
                if ($DestinationPath -match '[\r\n]') { throw 'DestinationPath must not contain line breaks.' }
            }
            $script:DestinationPath = $DestinationPath
            $script:ProductVersion = $ProductVersion

            Invoke-WsaUploadRound -RoundSource $currentSource -RoundVersion $Version
        } catch {
            Write-Host ''
            Write-Host ("ERROR: {0}" -f $_.Exception.Message) -ForegroundColor Red
            if ($_.ScriptStackTrace) {
                Write-Host $_.ScriptStackTrace -ForegroundColor DarkGray
            }
            if (-not [string]::IsNullOrWhiteSpace([string]$script:ReadyDir)) {
                Remove-WsaReadyDirIfEmpty -Dir $script:ReadyDir
            }
            if (-not $interactive) {
                exit 1
            }
            $choice = Read-WsaRetryChoice
            if ($choice -eq 'retry') {
                $retryRound = $true
                $needPrompts = $false
            } else {
                exit 1
            }
        }

        if ($retryRound) {
            Write-Host ''
            Write-Host ("Retrying {0}..." -f $currentSource) -ForegroundColor Cyan
            continue
        }

        if (-not $interactive) {
            exit 0
        }

        $nextSource = Read-WsaInteractiveSource -Prompt 'Enter next file or folder path to upload (drag & drop here; press Ctrl+C to exit)'
        if ([string]::IsNullOrWhiteSpace($nextSource)) {
            exit 0
        }
        $currentSource = $nextSource
        $isInitialRound = $false
        $needPrompts = $true
        Write-Host ''
    }
} catch {
    Write-Host ''
    Write-Host ("ERROR: {0}" -f $_.Exception.Message) -ForegroundColor Red
    if ($_.ScriptStackTrace) {
        Write-Host $_.ScriptStackTrace -ForegroundColor DarkGray
    }
    if (-not [string]::IsNullOrWhiteSpace([string]$script:ReadyDir)) {
        Remove-WsaReadyDirIfEmpty -Dir $script:ReadyDir
    }
    exit 1
}
