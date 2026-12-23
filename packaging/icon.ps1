# Draws the icon of the program. Usage: powershell -File icon.ps1
# The results are part of the repository, so this is only needed for changes.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

function New-Icon([int]$size) {
    $image = New-Object System.Drawing.Bitmap $size, $size
    $canvas = [System.Drawing.Graphics]::FromImage($image)
    $canvas.SmoothingMode = 'AntiAlias'
    $canvas.PixelOffsetMode = 'HighQuality'

    $margin = $size * 0.04
    $side = $size - 2 * $margin
    $corner = $size * 0.4
    $tile = New-Object System.Drawing.Drawing2D.GraphicsPath
    $right = $margin + $side - $corner
    $tile.AddArc($margin, $margin, $corner, $corner, 180, 90)
    $tile.AddArc($right, $margin, $corner, $corner, 270, 90)
    $tile.AddArc($right, $right, $corner, $corner, 0, 90)
    $tile.AddArc($margin, $right, $corner, $corner, 90, 90)
    $tile.CloseFigure()
    $area = New-Object System.Drawing.RectangleF 0, 0, $size, $size
    $top = [System.Drawing.Color]::FromArgb(41, 140, 250)
    $bottom = [System.Drawing.Color]::FromArgb(0, 76, 184)
    $canvas.FillPath((New-Object System.Drawing.Drawing2D.LinearGradientBrush $area, $top, $bottom, 90), $tile)

    # An arrow that lands in a tray: something new arrives.
    $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::White), ($size * 0.085)
    $pen.StartCap = 'Round'; $pen.EndCap = 'Round'; $pen.LineJoin = 'Round'
    $lines = @(
        @(0.5, 0.20, 0.5, 0.60),
        @(0.34, 0.45, 0.5, 0.61, 0.66, 0.45),
        @(0.23, 0.62, 0.23, 0.79, 0.77, 0.79, 0.77, 0.62)
    )
    foreach ($line in $lines) {
        $points = for ($i = 0; $i -lt $line.Count; $i += 2) {
            New-Object System.Drawing.PointF ($size * $line[$i]), ($size * $line[$i + 1])
        }
        $canvas.DrawLines($pen, [System.Drawing.PointF[]]$points)
    }
    $canvas.Dispose()
    $stream = New-Object System.IO.MemoryStream
    $image.Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
    , $stream.ToArray()
}

$sizes = 16, 20, 24, 32, 40, 48, 64, 256
$images = foreach ($size in $sizes) { , (New-Icon $size) }
[System.IO.File]::WriteAllBytes("$PSScriptRoot\icon.png", $images[-1])

# An ICO file is a list of positions, followed by the pictures.
$file = New-Object System.IO.MemoryStream
$writer = New-Object System.IO.BinaryWriter $file
foreach ($value in 0, 1, $sizes.Count) { $writer.Write([uint16]$value) }
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
    # 0 stands for 256.
    $side = [byte]($sizes[$i] % 256)
    foreach ($value in $side, $side, 0, 0) { $writer.Write([byte]$value) }
    foreach ($value in 1, 32) { $writer.Write([uint16]$value) }
    foreach ($value in $images[$i].Length, $offset) { $writer.Write([uint32]$value) }
    $offset += $images[$i].Length
}
foreach ($image in $images) { $writer.Write([byte[]]$image) }
[System.IO.File]::WriteAllBytes("$PSScriptRoot\icon.ico", $file.ToArray())
