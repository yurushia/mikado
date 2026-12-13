<#
.SYNOPSIS
  Builds the arm64 title.so for any title in Mikado's registry (titles/<TITLE_ID>/title.toml) on this PC,
  for development and checks. The app itself builds title.so on the device during setup; this is the same 3dsrecomp
  (730fbac with the fork's patches) and the same flags, through the fork's zakuro-build-title, with the title's own
  overrides and generated-code patches.

.EXAMPLE
  ./scripts/build-title-so.ps1 -Rom "C:\path\to\Shin Megami Tensei IV (USA).cci"
  ./scripts/build-title-so.ps1 -Rom "C:\path\to\Shin Megami Tensei IV - Apocalypse (USA).cci"

  Writes local/build/title-<TITLE_ID>-<time>/title.so (git-ignored) and checks it with scripts/check-title-so.py.
  Reads the dump's header only to identify it; nothing of the game leaves local/.
#>
param(
    [Parameter(Mandatory)][string]$Rom,
    [string]$Ndk = '',
    [string]$Builder = ''
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
# 8.3 form: MinGW and cmd tools break on a space in the repository's path
$short = (New-Object -ComObject Scripting.FileSystemObject).GetFolder($root).ShortPath
if (!$Ndk) { $Ndk = "$short\local\build\toolchain\android-ndk-r27c" }
# the repository's own tool (cargo build --release -p zakuro-build-title, target dir local\build\fork-tools-target): it
# builds a title with the overrides and patches in titles/<id>, as the app's setup does
if (!$Builder) { $Builder = "$short\local\build\fork-tools-target\release\zakuro-build-title.exe" }
foreach ($need in @($Rom, $Builder, "$Ndk\toolchains\llvm\prebuilt\windows-x86_64\bin\clang.exe")) {
    if (!(Test-Path -LiteralPath $need)) { throw "Missing: $need (see docs/TOOLCHAIN.md)" }
}

# which registry title the dump is: its program ID and product code, both from the header
$probe = @'
import struct, sys, tomllib, pathlib
rom, titles = sys.argv[1], pathlib.Path(sys.argv[2])
with open(rom, 'rb') as f:
    head = f.read(0x200)
    if head[0x100:0x104] == b'NCSD':
        f.seek(struct.unpack_from('<I', head, 0x120)[0] * 0x200)
    elif head[0x100:0x104] != b'NCCH':
        sys.exit('not a .3ds/.cci/.cxi this script reads (a .cia: use the app, or extract it first)')
    else:
        f.seek(0)
    ncch = f.read(0x200)
pid = '%016X' % struct.unpack_from('<Q', ncch, 0x118)[0]
code = ncch[0x150:0x160].rstrip(b'\0').decode('ascii', 'replace')
if not ncch[0x18F] & 4:
    sys.exit('the dump is encrypted: 3dsrecomp needs a decrypted copy')
for spec in sorted(titles.glob('*/title.toml')):
    t = tomllib.load(open(spec, 'rb'))
    if t['id'] == pid and t['product_code'] == code:
        print(pid + '|' + t['name'])
        sys.exit(0)
sys.exit('title ' + pid + ' (' + code + ') is not in titles/: add its title.toml first')
'@
$probeFile = Join-Path ([IO.Path]::GetTempPath()) ("mikado-probe-" + [guid]::NewGuid().ToString('N') + ".py")
Set-Content -LiteralPath $probeFile -Value $probe -Encoding ascii
try {
    $found = & python -I $probeFile $Rom "$root\titles" 2>&1
    if ($LASTEXITCODE -ne 0) { throw "$found" }
} finally { Remove-Item -LiteralPath $probeFile -ErrorAction SilentlyContinue }
$id, $name = "$found".Split('|', 2)
Write-Host "Title: $name ($id)"

$out = "$short\local\build\title-$id-" + (Get-Date -Format 'yyyyMMdd-HHmmss')
& $Builder $Rom $out $Ndk
if ($LASTEXITCODE -ne 0) { throw "zakuro-build-title failed ($LASTEXITCODE)" }
& python -I "$root\scripts\check-title-so.py" "$out\title.so"
if ($LASTEXITCODE -ne 0) { throw "title.so does not meet the host contract" }
Write-Host "title.so: $out\title.so"
