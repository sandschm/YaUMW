# Draws the icon of the program. Usage: powershell -File icon.ps1
# The results are part of the repository, so this is only needed for changes.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

# All shapes are described on an area of this size with its centre at 0, 0.
$area = 512
# Drawing larger and shrinking the result gives smooth edges everywhere.
$oversampling = 8

function New-Brush([string]$color) {
    New-Object System.Drawing.SolidBrush ([System.Drawing.ColorTranslator]::FromHtml($color))
}

function New-Points([float[]]$values) {
    $points = for ($i = 0; $i -lt $values.Count; $i += 2) {
        New-Object System.Drawing.PointF $values[$i], $values[$i + 1]
    }
    , [System.Drawing.PointF[]]$points
}

function New-Polygon([float[]]$values) {
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath
    $path.AddPolygon((New-Points $values))
    , $path
}

# Fills a shape and rounds its corners.
function Add-Rounded($canvas, $path, [string]$color, [float]$rounding) {
    $brush = New-Brush $color
    $pen = New-Object System.Drawing.Pen $brush, $rounding
    $pen.LineJoin = 'Round'
    $canvas.FillPath($brush, $path)
    $canvas.DrawPath($pen, $path)
}

function Add-Circle($canvas, [string]$color, [float]$y, [float]$radius) {
    $canvas.FillEllipse((New-Brush $color), -$radius, $y - $radius, 2 * $radius, 2 * $radius)
}

function New-Gear([float]$root, [float]$tip, [int]$teeth) {
    $step = 2 * [Math]::PI / $teeth
    $corners = @($root, -0.30), @($tip, -0.19), @($tip, 0.19), @($root, 0.30), @($root, 0.5)
    $values = for ($i = 0; $i -lt $teeth; $i++) {
        foreach ($corner in $corners) {
            $angle = ($i + $corner[1]) * $step - [Math]::PI / 2
            $corner[0] * [Math]::Cos($angle)
            $corner[0] * [Math]::Sin($angle)
        }
    }
    New-Polygon $values
}

function Add-Screwdriver($canvas, $look) {
    $w = $look.Blade
    $blade = New-Polygon @(-($w + 7), -186, ($w + 7), -186, $w, -132, $w, 0, -$w, 0, -$w, -132)
    Add-Rounded $canvas $blade '#33475B' 6
    $w = $look.Grip
    # The rounding is part of the size.
    $grip = New-Polygon @(-($w - 24), 44, ($w - 24), 44, ($w - 24), 158, -($w - 24), 158)
    Add-Rounded $canvas $grip '#F59E1B' 48
    if ($look.HasDetails) {
        $pen = New-Object System.Drawing.Pen (New-Brush '#B96A00'), 9
        $pen.StartCap = 'Round'; $pen.EndCap = 'Round'
        foreach ($x in -13, 13) { $canvas.DrawLine($pen, $x, 62, $x, 146) }
    }
}

function Add-Wrench($canvas, $look) {
    $color = '#0B4F3A'
    $state = $canvas.Save()
    $j = $look.Jaw
    $jaw = New-Polygon @(-$j, -260, -$j, -134, 0, -120, $j, -134, $j, -260)
    $canvas.SetClip($jaw, 'Exclude')
    if ($look.HasDetails) {
        $hole = New-Object System.Drawing.Drawing2D.GraphicsPath
        $hole.AddEllipse(-15, 121, 30, 30)
        $canvas.SetClip($hole, 'Exclude')
    }
    Add-Circle $canvas $color -136 $look.Head
    Add-Circle $canvas $color 136 $look.End
    $w = $look.Handle
    $canvas.FillRectangle((New-Brush $color), -$w, -136, 2 * $w, 272)
    $canvas.Restore($state)
}

function New-Icon([int]$size) {
    # Small icons need thicker tools and fewer details.
    $look = if ($size -le 32) {
        @{ Circle = 252; Root = 146; Tip = 196; Teeth = 8; Blade = 21; Grip = 46; Jaw = 32
           Head = 76; End = 36; Handle = 33; Gap = 56; HasDetails = $false }
    } else {
        @{ Circle = 244; Root = 142; Tip = 180; Teeth = 10; Blade = 15; Grip = 37; Jaw = 30
           Head = 64; End = 36; Handle = 25; Gap = 37; HasDetails = $true }
    }
    $large = New-Object System.Drawing.Bitmap ($size * $oversampling), ($size * $oversampling)
    $canvas = [System.Drawing.Graphics]::FromImage($large)
    $canvas.SmoothingMode = 'AntiAlias'
    $canvas.PixelOffsetMode = 'HighQuality'
    $scale = $size * $oversampling / $area
    $canvas.ScaleTransform($scale, $scale)
    $canvas.TranslateTransform($area / 2, $area / 2)

    Add-Circle $canvas '#B4E3CB' 0 $look.Circle
    Add-Rounded $canvas (New-Gear $look.Root $look.Tip $look.Teeth) '#6FBE9A' 16

    # The wrench lies on top. A gap keeps the two tools apart.
    $canvas.RotateTransform(-45)
    $state = $canvas.Save()
    $g = $look.Gap
    $canvas.SetClip((New-Polygon @(-$g, -136, $g, -136, $g, 136, -$g, 136)), 'Exclude')
    $canvas.RotateTransform(90)
    Add-Screwdriver $canvas $look
    $canvas.Restore($state)
    Add-Wrench $canvas $look
    $canvas.Dispose()

    $image = New-Object System.Drawing.Bitmap $size, $size
    $canvas = [System.Drawing.Graphics]::FromImage($image)
    $canvas.InterpolationMode = 'HighQualityBilinear'
    $canvas.PixelOffsetMode = 'HighQuality'
    $canvas.DrawImage($large, 0, 0, $size, $size)
    $canvas.Dispose()
    $large.Dispose()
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
