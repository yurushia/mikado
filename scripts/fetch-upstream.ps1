<#
.SYNOPSIS
  Re-creates the unmodified upstream reference clones in upstream/ at the commits in docs/UPSTREAM-PINS.md.
  Read-only with respect to everything outside upstream/. Never downloads game data.
#>
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$up = Join-Path $root 'upstream'
$pins = @(
  @{ Dir='zakuro';      Url='https://github.com/fearkov/zakuro.git';            Rev='14e5786904727f8438600741e6b74b65be5e9f42' },
  @{ Dir='3dsrecomp';   Url='https://github.com/fearkov/3dsrecomp.git';         Rev='d143f2c51834bd89f32c0ac79465f1855d7d6f8e' },
  @{ Dir='Zakuroishi';  Url='https://github.com/Sekyleky/Zakuroishi.git';       Rev='9c6b1fb9d8bc3b710325b6558d567fedaf378bc0' },
  @{ Dir='EmblemDS';    Url='https://github.com/teton-dev/EmblemDS.git';        Rev='d823c692f08ca6935eba91142022e755325250a5' },
  @{ Dir='smt4-recomp'; Url='https://github.com/Invictus-potens/smt4-recomp.git'; Rev='88bb44669d88f2225cb0955301e33acd90fadd39' }
)
foreach ($p in $pins) {
  $dir = Join-Path $up $p.Dir
  if (-not (Test-Path $dir)) {
    git init -q $dir
    git -C $dir remote add origin $p.Url
  }
  git -C $dir fetch -q --depth 1 origin $p.Rev
  git -C $dir checkout -q --detach FETCH_HEAD
  $head = git -C $dir rev-parse HEAD
  if ($head -ne $p.Rev) { throw "$($p.Dir): expected $($p.Rev), got $head" }
  Write-Host "$($p.Dir) @ $head"
}
# termux-packages: sparse, only the LLVM/NDK recipes
$tp = Join-Path $up 'termux-packages'
if (-not (Test-Path $tp)) {
  git clone -q --depth 1 --filter=blob:none --sparse https://github.com/termux/termux-packages.git $tp
  git -C $tp sparse-checkout set --no-cone '/packages/libllvm/' '/packages/ndk-sysroot/' '/packages/rust/' '/scripts/properties.sh' '/scripts/setup-android-sdk.sh'
}
Write-Host "termux-packages @ $(git -C $tp rev-parse HEAD) (pinned for reference: 577662b074c269d53897d271a495aeb769e7a347)"
