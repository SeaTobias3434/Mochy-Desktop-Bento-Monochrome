#Requires -Version 7.4
param(
    [Parameter(Mandatory)][string]$Binary,
    [Parameter(Mandatory)][ValidateSet('x86_64', 'aarch64')][string]$Architecture,
    [Parameter(Mandatory)][ValidateRange(1, 999)][int]$Revision,
    [Parameter(Mandatory)][string]$Nfpm,
    [Parameter(Mandatory)][string]$Stage,
    [Parameter(Mandatory)][string]$Output
)
$ErrorActionPreference = 'Stop'
$Nfpm = (Resolve-Path -LiteralPath $Nfpm).Path
$repo = Split-Path $PSScriptRoot
$Stage = (New-Item -ItemType Directory -Path $Stage -Force).FullName
$Output = (New-Item -ItemType Directory -Path $Output -Force).FullName
$payload = (New-Item -ItemType Directory -Force "$Stage/build/linux").FullName

$elf = [System.IO.File]::ReadAllBytes((Resolve-Path -LiteralPath $Binary).Path)
$machine = if ($Architecture -eq 'aarch64') { 183 } else { 62 }
if ($elf.Length -lt 64 -or [BitConverter]::ToString($elf, 0, 6) -ne '7F-45-4C-46-02-01' -or
    [BitConverter]::ToUInt16($elf, 18) -ne $machine) {
    throw "Se esperaba un ejecutable ELF de 64 bits para $Architecture."
}
Copy-Item -LiteralPath $Binary -Destination "$payload/mochy"
Copy-Item "$repo/native/assets/app-icons/icon.png" "$payload/mochy.png"
Copy-Item "$repo/LICENSE" "$Stage/LICENSE"
Copy-Item "$Stage/LICENSE" "$payload/LICENSE"
@'
[Desktop Entry]
Name=Mochy
Comment=Native desktop music player
Comment[es]=Reproductor de música
Comment[fr]=Lecteur de musique
Comment[ko]=음악 플레이어
Comment[pt_BR]=Reprodutor de música
Exec=mochy
Icon=mochy
Terminal=false
Type=Application
Categories=AudioVideo;Audio;Music;Player;
StartupWMClass=mochy
'@.Replace("`r", '') | Set-Content "$payload/mochy.desktop" -Encoding utf8NoBOM

$arch = if ($Architecture -eq 'aarch64') { 'arm64' } else { 'amd64' }
$config = (Get-Content "$repo/scripts/nfpm.yaml" -Raw).
    Replace('arch: amd64', "arch: $arch").
    Replace('release: 1', "release: $Revision").
    Replace('realidkroo <123474119+realidkroo@users.noreply.github.com>', 'Mochy Community Build <mochy@localhost>').
    Replace('vendor: Mochy', 'vendor: Mochy Community Build').
    Replace('      - vulkan-loader', "      - glibc >= 2.35`n      - libgcc`n      - vulkan-loader")
$config | Set-Content "$Stage/nfpm.yaml" -Encoding utf8NoBOM
$env:VERSION = '1.0.9'
$packages = [ordered]@{ deb = "mochy_1.0.9-${Revision}_$arch.deb" }
if ($Architecture -eq 'x86_64') {
    $packages.rpm = "mochy-1.0.9-$Revision.x86_64.rpm"
    $packages.archlinux = "mochy-1.0.9-$Revision-x86_64.pkg.tar.zst"
}
Push-Location $Stage
try {
    foreach ($packager in $packages.Keys) {
        & $Nfpm package --config nfpm.yaml --packager $packager --target "$Output/$($packages[$packager])"
        if ($LASTEXITCODE) { throw "nFPM falló para $packager ($Architecture)." }
    }
} finally {
    Pop-Location
}

$file = [IO.File]::Create("$Output/Mochy-Desktop-1.0.9-R$Revision-linux-$Architecture.tar.gz")
$gzip = [IO.Compression.GZipStream]::new($file, [IO.Compression.CompressionLevel]::Optimal)
$tar = [System.Formats.Tar.TarWriter]::new($gzip)
try {
    foreach ($name in 'mochy', 'mochy.desktop', 'mochy.png', 'LICENSE') {
        $entry = [System.Formats.Tar.PaxTarEntry]::new([System.Formats.Tar.TarEntryType]::RegularFile, "mochy-1.0.9/$name")
        $entry.Mode = if ($name -eq 'mochy') { 493 } else { 420 }
        $entry.DataStream = [IO.File]::OpenRead("$payload/$name")
        try { $tar.WriteEntry($entry) } finally { $entry.DataStream.Dispose() }
    }
} finally {
    $tar.Dispose()
    $gzip.Dispose()
    $file.Dispose()
}
