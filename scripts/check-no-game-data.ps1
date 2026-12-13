<#
.SYNOPSIS
  Fails if anything that looks like game data, keys, generated recompiler output or a
  compiled title library is tracked by git or present outside local/ and upstream/.
  Read-only. Run before every commit (or install as a pre-commit hook yourself).
#>
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$bad = @()
$patterns = '\.(3ds|cci|cia|cxi|cfa|ncch|ncsd|3dsx|tmd|tik|cetk|z3ds|zcci|zcia|cro|crr|so|a|o|sav|state|jks|keystore|p12|pfx|apk|aab)$',
            '(^|/)(exefs|romfs|romfs_ext|code)/', '(^|/)(code\.bin|exheader\.bin|aes_keys\.txt|seeddb\.bin|movable\.sed|boot9.*\.bin|boot11.*\.bin|otp.*\.bin)$',
            '(^|/)code[0-9]{3}\.c$', '(^|/)entries\.c$'
# 1) tracked files
if (Test-Path (Join-Path $root '.git')) {
  $tracked = git -C $root ls-files
  foreach ($f in $tracked) { foreach ($p in $patterns) { if ($f -match $p) { $bad += "tracked: $f" } } }
}
# 2) any file outside local/ and upstream/ (tracked or not)
Get-ChildItem -LiteralPath $root -Recurse -File -Force |
  Where-Object { $_.FullName -notmatch '\\(local|upstream|\.git)\\' } |
  ForEach-Object {
    $rel = $_.FullName.Substring($root.Length + 1).Replace('\', '/')
    foreach ($p in $patterns) { if ($rel -match $p) { $bad += "present: $rel" } }
    # 3) NCSD / NCCH magic at 0x100, whatever the extension
    if ($_.Length -ge 0x104) {
      $fs = [IO.File]::OpenRead($_.FullName)
      try { $buf = New-Object byte[] 4; [void]$fs.Seek(0x100, 'Begin'); [void]$fs.Read($buf, 0, 4) } finally { $fs.Dispose() }
      $magic = [Text.Encoding]::ASCII.GetString($buf)
      if ($magic -eq 'NCSD' -or $magic -eq 'NCCH') { $bad += "3DS image header ($magic): $rel" }
    }
  }
if ($bad.Count) { $bad | Sort-Object -Unique | ForEach-Object { Write-Host "FAIL $_" }; exit 1 }
Write-Host 'OK: no game data, keys, generated code or title libraries outside local/ and upstream/.'
