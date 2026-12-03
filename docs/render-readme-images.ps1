# Windows counterpart of render-readme-images.sh. Run from any directory.
# Set MATHIMG to use a prebuilt renderer, or ONLY to render a single font.
# The font path overrides are the same as in the Bash script.
$ErrorActionPreference = 'Stop'

Push-Location (Join-Path $PSScriptRoot '..')
$tempPath = $null
try {
    $windowsFonts = Join-Path $env:WINDIR 'Fonts'
    $userFonts = Join-Path $env:LOCALAPPDATA 'Microsoft/Windows/Fonts'
    $asana = @(
        (Join-Path $userFonts 'Asana-Math.otf')
        (Join-Path $windowsFonts 'Asana-Math.otf')
        (Join-Path $env:USERPROFILE 'Downloads/Asana-Math.otf')
    ) | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
    if (!$asana) { $asana = Join-Path $userFonts 'Asana-Math.otf' }

    $fonts = [ordered]@{
        newcm   = @('NEWCM_MATH', 'web/fonts/newcomputermodern-math.otf')
        pagella = @('PAGELLA_MATH', 'web/fonts/texgyrepagella-math.otf')
        termes  = @('TERMES_MATH', 'web/fonts/texgyretermes-math.otf')
        asana   = @('ASANA_MATH', $asana)
        dejavu  = @('DEJAVU_MATH', (Join-Path $windowsFonts 'DejaVuMathTeXGyre.ttf'))
        bonum   = @('BONUM_MATH', 'web/fonts/texgyrebonum-math.otf')
        schola  = @('SCHOLA_MATH', 'web/fonts/texgyreschola-math.otf')
        fira    = @('FIRA_MATH', 'web/fonts/firamath-regular.otf')
        noto    = @('NOTO_SANS_MATH', 'web/fonts/notosans-math.ttf')
        cambria = @('CAMBRIA_MATH', (Join-Path $windowsFonts 'cambria.ttc'))
        stix    = @('STIX_TWO_MATH', 'web/fonts/stixtwo-math.otf')
    }
    if ($env:ONLY -and !$fonts.Contains($env:ONLY)) {
        throw "Unknown font '$env:ONLY'. Choose from $($fonts.Keys -join ', ')."
    }

    $mathimg = $env:MATHIMG
    if (!$mathimg) {
        cargo build --release -p mathimg
        if ($LASTEXITCODE -ne 0) { throw 'Failed to build mathimg.' }
        $mathimg = 'target/release/mathimg.exe'
    }
    $mathimg = (Resolve-Path -LiteralPath $mathimg).Path

    $fontPaths = @{}
    foreach ($font in $fonts.Keys) {
        if ($env:ONLY -and $font -ne $env:ONLY) { continue }
        $overrideName, $defaultPath = $fonts[$font]
        $path = [Environment]::GetEnvironmentVariable($overrideName)
        if (!$path) { $path = $defaultPath }
        if (Test-Path -LiteralPath $path -PathType Leaf) {
            $fontPaths[$font] = $path
        } else {
            Write-Warning "Skipping $font because '$path' was not found. Set $overrideName to override."
        }
    }

    $outputDir = (New-Item -ItemType Directory -Force 'docs/img').FullName
    $tempPath = [IO.Path]::GetTempFileName()
    $utf8 = [Text.UTF8Encoding]::new($false)
    $colors = @{ light = '#1f2328'; dark = '#e6edf3' }

    function Write-ReadmeImage($equation, $font, $name) {
        $fontPath = $fontPaths[$font]
        $renderArgs = @('-f', $fontPath)
        if ($font -eq 'cambria' -and [IO.Path]::GetFileName($fontPath) -eq 'cambria.ttc') {
            $renderArgs += '--face-index=1'
        }
        & $mathimg @renderArgs $equation.FullName $tempPath
        if ($LASTEXITCODE -ne 0) { throw "Rendering '$name' failed." }

        $svg = [IO.File]::ReadAllText($tempPath).Replace("`r`n", "`n")
        foreach ($theme in $colors.Keys) {
            $path = Join-Path $outputDir "$name-$theme.svg"
            $content = $svg.Replace('"black"', '"' + $colors[$theme] + '"')
            if ([IO.File]::Exists($path) -and [IO.File]::ReadAllText($path).Replace("`r`n", "`n") -ceq $content) {
                continue
            }
            [IO.File]::WriteAllText($path, $content.Replace("`n", [Environment]::NewLine), $utf8)
        }
    }

    foreach ($equation in Get-ChildItem 'docs/equations' -Filter '*.xml' -File) {
        foreach ($font in $fonts.Keys) {
            if (!$fontPaths.ContainsKey($font)) { continue }
            # DejaVu overlaps a subscript in Stokes; Fira lacks the matrix ellipses.
            if ($equation.BaseName -eq 'stokes' -and $font -eq 'dejavu') { continue }
            if ($equation.BaseName -eq 'matrix' -and $font -eq 'fira') { continue }
            Write-ReadmeImage $equation $font "$($equation.BaseName)-$font"
        }
    }

    foreach ($equation in Get-ChildItem 'docs/features' -Filter '*.xml' -File) {
        # The flat-accent example needs Cambria Math's flac feature.
        $font = if ($equation.BaseName -eq 'flat-accents') { 'cambria' } else { 'newcm' }
        if ($fontPaths.ContainsKey($font)) {
            Write-ReadmeImage $equation $font "feature-$($equation.BaseName)"
        }
    }

    # The headline example at the top of the README, in New Computer Modern Math.
    if ($fontPaths.ContainsKey('newcm')) {
        Write-ReadmeImage (Get-Item 'docs/hero.xml') 'newcm' 'hero'
    }
} finally {
    if ($tempPath) { Remove-Item -LiteralPath $tempPath }
    Pop-Location
}
