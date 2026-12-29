#requires -Version 5.1
<#
  Converts a PNG into a multi-resolution Windows .ico (PNG-compressed frames).

  Usage: powershell -ExecutionPolicy Bypass -File scripts\make-ico.ps1 -Source assets\icon.png -Output out\icon.ico
#>
param(
    [Parameter(Mandatory = $true)][string]$Source,
    [Parameter(Mandatory = $true)][string]$Output,
    [int[]]$Sizes = @(16, 24, 32, 48, 64, 128, 256)
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$srcPath = (Resolve-Path -LiteralPath $Source).Path
$outFull = [System.IO.Path]::GetFullPath($Output)
$outDir = [System.IO.Path]::GetDirectoryName($outFull)
if ($outDir -and -not (Test-Path -LiteralPath $outDir)) {
    New-Item -ItemType Directory -Force -Path $outDir | Out-Null
}

$src = [System.Drawing.Image]::FromFile($srcPath)
try {
    $frames = New-Object System.Collections.Generic.List[object]
    foreach ($size in ($Sizes | Sort-Object -Unique)) {
        $bmp = New-Object System.Drawing.Bitmap($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        $g = [System.Drawing.Graphics]::FromImage($bmp)
        try {
            $g.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceCopy
            $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
            $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
            $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
            $g.Clear([System.Drawing.Color]::Transparent)

            # Fit the source inside the square, preserving aspect ratio.
            $scale = [Math]::Min($size / $src.Width, $size / $src.Height)
            $w = [int][Math]::Max(1, [Math]::Round($src.Width * $scale))
            $h = [int][Math]::Max(1, [Math]::Round($src.Height * $scale))
            $x = [int](($size - $w) / 2)
            $y = [int](($size - $h) / 2)
            $g.DrawImage($src, $x, $y, $w, $h)
        } finally {
            $g.Dispose()
        }

        $ms = New-Object System.IO.MemoryStream
        try {
            $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
            $png = $ms.ToArray()
        } finally {
            $ms.Dispose()
            $bmp.Dispose()
        }
        $frames.Add([pscustomobject]@{ Size = $size; Data = $png })
    }

    $fs = [System.IO.File]::Create($outFull)
    try {
        $bw = New-Object System.IO.BinaryWriter($fs)
        $bw.Write([UInt16]0)                      # reserved
        $bw.Write([UInt16]1)                      # type: icon
        $bw.Write([UInt16]$frames.Count)

        $offset = 6 + (16 * $frames.Count)
        foreach ($f in $frames) {
            $dim = if ($f.Size -ge 256) { 0 } else { $f.Size }
            $bw.Write([byte]$dim)                 # width
            $bw.Write([byte]$dim)                 # height
            $bw.Write([byte]0)                    # palette count
            $bw.Write([byte]0)                    # reserved
            $bw.Write([UInt16]1)                  # planes
            $bw.Write([UInt16]32)                 # bit count
            $bw.Write([UInt32]$f.Data.Length)     # bytes in resource
            $bw.Write([UInt32]$offset)            # image offset
            $offset += $f.Data.Length
        }
        foreach ($f in $frames) {
            $bw.Write($f.Data)
        }
        $bw.Flush()
        $bw.Dispose()
    } finally {
        $fs.Dispose()
    }
} finally {
    $src.Dispose()
}

Write-Host "ICO: $outFull ($($frames.Count) sizes, $((Get-Item -LiteralPath $outFull).Length) bytes)"
