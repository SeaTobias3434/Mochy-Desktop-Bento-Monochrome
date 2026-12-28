param([switch]$Test,[string]$Player,[string]$OutputFile,
      [ValidateSet('x64','x86')][string]$Arch='x64')
$ErrorActionPreference='Stop'
$root=Split-Path (Split-Path $PSScriptRoot)
$build=Join-Path $root 'Mochy-Desktop-Installer-Kit/windows/build.ps1'
if(!$Player){
 & $build -PrepareSdk
 $options=@('--manifest-path',"$root/native/Cargo.toml",'--locked','--release','--bin','mochy-native','--bin','mochy-mcp')
 $release="$root/native/target/release"
 if($Arch -eq 'x86'){
  $options+=@('--target','i686-pc-windows-msvc')
  $release="$root/native/target/i686-pc-windows-msvc/release"
 }
 & cargo build @options
 if($LASTEXITCODE){throw 'Bento UI build failed'}
 $Player="$release/mochy-native.exe"
}
& $build -Player $Player -Test:$Test -OutputFile $OutputFile
