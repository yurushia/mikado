<#
.SYNOPSIS
  Reports which build tools from docs/TOOLCHAIN.md are installed. Installs nothing.
#>
param([string]$Sdk = $env:ANDROID_HOME, [string]$Ndk = $env:ANDROID_NDK_HOME)
function Show-Tool($name, $cmd, $want) {
  $v = try { & $cmd[0] $cmd[1..($cmd.Count-1)] 2>&1 | Select-Object -First 1 } catch { 'not found' }
  '{0,-14} want {1,-22} have {2}' -f $name, $want, $v
}
Show-Tool 'rustup'  @('rustup','--version')            'any'
Show-Tool 'rust'    @('rustc','+1.95.0','--version')   '1.95.0'
Show-Tool 'cargo'   @('cargo','--version')             '(follows rustc)'
Show-Tool 'java'    @('java','-version')               'JDK 17 (or Studio JBR)'
Show-Tool 'cmake'   @('cmake','--version')             '3.31.6'
Show-Tool 'python'  @('python','--version')            '3.x'
Show-Tool 'git'     @('git','--version')               'any'
$targets = try { rustup target list --installed --toolchain 1.95.0 2>$null } catch { @() }
'{0,-14} want {1,-22} have {2}' -f 'rust target', 'aarch64-linux-android', ($(if ($targets -contains 'aarch64-linux-android') { 'installed' } else { 'missing' }))
'{0,-14} want {1,-22} have {2}' -f 'ANDROID_HOME', 'platforms;android-37.0', ($(if ($Sdk -and (Test-Path "$Sdk/platforms/android-37.0")) { 'present' } else { "missing ($Sdk)" }))
'{0,-14} want {1,-22} have {2}' -f 'build-tools', '36.0.0', ($(if ($Sdk -and (Test-Path "$Sdk/build-tools/36.0.0")) { 'present' } else { 'missing' }))
$ndkProps = if ($Ndk) { Join-Path $Ndk 'source.properties' } else { $null }
$ndkVer = if ($ndkProps -and (Test-Path $ndkProps)) { (Select-String -Path $ndkProps -Pattern 'Pkg.Revision').Line } else { "missing ($Ndk)" }
'{0,-14} want {1,-22} have {2}' -f 'NDK', 'r27c = 27.2.12479018', $ndkVer
