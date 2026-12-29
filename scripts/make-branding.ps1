#requires -Version 5.1
<#
  Renders the installer's branding bitmaps in the Hive palette using the
  Windows system font (Segoe UI; no bundled font file needed).

  Output: header.bmp (150x57), welcome.bmp (164x314)
#>
param(
    [Parameter(Mandatory = $true)][string]$OutDir,
    [string]$IconPath
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
if (-not $IconPath) { $IconPath = Join-Path $root 'assets\icon.png' }
if (-not (Test-Path $OutDir)) { New-Item -ItemType Directory -Force -Path $OutDir | Out-Null }

# Windows' own UI face; fall back to the generic sans family if unavailable.
try {
    $family = [System.Drawing.FontFamily]::new('Segoe UI')
    if ($family.Name -ne 'Segoe UI') { throw 'Segoe UI not installed' }
} catch {
    $family = [System.Drawing.FontFamily]::GenericSansSerif
}

$bg = [System.Drawing.ColorTranslator]::FromHtml('#FFF8F3')
$ink = [System.Drawing.ColorTranslator]::FromHtml('#1F1B16')
$muted = [System.Drawing.ColorTranslator]::FromHtml('#6B5E52')
$honey = [System.Drawing.ColorTranslator]::FromHtml('#8A5100')
$comb = [System.Drawing.Color]::FromArgb(28, 138, 81, 0)
$combGlow = [System.Drawing.Color]::FromArgb(80, 255, 185, 94)

function New-Canvas([int]$w, [int]$h) {
    $bmp = New-Object System.Drawing.Bitmap($w, $h, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
    $g.Clear($bg)
    return @($bmp, $g)
}

function Draw-Comb($g, [int]$w, [int]$h) {
    $r = 17.0
    $dx = $r * 1.5
    $dy = $r * 1.7320508
    $pen = New-Object System.Drawing.Pen($comb, 1.0)
    $glow = New-Object System.Drawing.Pen($combGlow, 1.0)
    $row = 0
    $y = -$r
    while ($y -lt ($h + $r)) {
        $x = if ($row % 2 -eq 0) { -$dx } else { -$dx / 2 }
        while ($x -lt ($w + $dx)) {
            $pts = New-Object 'System.Drawing.PointF[]' 6
            for ($i = 0; $i -lt 6; $i++) {
                $a = [Math]::PI / 180.0 * (60.0 * $i - 30.0)
                $pts[$i] = New-Object System.Drawing.PointF(
                    [float]($x + $r * [Math]::Cos($a)),
                    [float]($y + $r * [Math]::Sin($a)))
            }
            $g.DrawPolygon($pen, $pts)
            if ((($x + $y) % 3) -lt 1) { $g.DrawPolygon($glow, $pts) }
            $x += $dx
        }
        $y += $dy
        $row++
    }
    $pen.Dispose()
    $glow.Dispose()
}

# --- header (top strip on inner pages) ---
$hdr = New-Canvas 150 57
$hb = $hdr[0]; $hg = $hdr[1]
Draw-Comb $hg 150 57
$fTitle = [System.Drawing.Font]::new($family, 16.0, [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
$fSub = [System.Drawing.Font]::new($family, 9.0, [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)
$hg.DrawString('DSA Next', $fTitle, (New-Object System.Drawing.SolidBrush($honey)), 10, 10)
$hg.DrawString('Android 17 / Linux', $fSub, (New-Object System.Drawing.SolidBrush($muted)), 11, 31)
$hg.Dispose()
$hb.Save((Join-Path $OutDir 'header.bmp'), [System.Drawing.Imaging.ImageFormat]::Bmp)
$hb.Dispose()

# --- welcome / finish side panel ---
$wel = New-Canvas 164 314
$wb = $wel[0]; $wg = $wel[1]
Draw-Comb $wg 164 314
$fBig = [System.Drawing.Font]::new($family, 21.0, [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
$fTag = [System.Drawing.Font]::new($family, 10.0, [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)
if (Test-Path $IconPath) {
    $icon = [System.Drawing.Image]::FromFile((Resolve-Path -LiteralPath $IconPath).Path)
    $wg.DrawImage($icon, 40, 42, 84, 84)
    $icon.Dispose()
}
$wg.DrawString('DSA Next', $fBig, (New-Object System.Drawing.SolidBrush($ink)), 28, 146)
$wg.DrawString('Linux-based Android 17,', $fTag, (New-Object System.Drawing.SolidBrush($muted)), 28, 178)
$wg.DrawString('native features, right', $fTag, (New-Object System.Drawing.SolidBrush($muted)), 28, 194)
$wg.DrawString('on your desktop.', $fTag, (New-Object System.Drawing.SolidBrush($muted)), 28, 210)
$wg.Dispose()
$wb.Save((Join-Path $OutDir 'welcome.bmp'), [System.Drawing.Imaging.ImageFormat]::Bmp)
$wb.Dispose()

Write-Host "Branding: $(Join-Path $OutDir 'header.bmp'), $(Join-Path $OutDir 'welcome.bmp')"
