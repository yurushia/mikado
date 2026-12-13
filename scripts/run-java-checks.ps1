<#
.SYNOPSIS
  Compiles and runs Mikado's Java host checks (android/app/tests/*Check.java): plain javac and java on this PC, no device.
  Prints one line per check: its exit code and its last line of output.
.EXAMPLE
  ./scripts/run-java-checks.ps1 -JavaHome <jdk 17> -Jar <sdk>/platforms/android-37.0/android.jar
  Two checks (ImportPlanCheck, NativeLibraryCheck) were already failing in the EmblemDS code this
  started from, on this PC, and have not been looked into.
#>
param(
    [Parameter(Mandatory)][string]$JavaHome,
    [Parameter(Mandatory)][string]$Jar,
    [string]$Classes = ''
)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
$app = Join-Path $root 'android/app'
if (!$Classes) { $Classes = Join-Path ([IO.Path]::GetTempPath()) 'mikado-java-checks' }
if (Test-Path $Classes) { Remove-Item -Recurse -Force $Classes }
New-Item -ItemType Directory $Classes | Out-Null
$tests = Get-ChildItem "$app/tests" -Filter '*.java' | ForEach-Object FullName
$out = & "$JavaHome/bin/javac.exe" -nowarn -encoding UTF-8 --release 11 -cp $Jar -d $Classes -sourcepath "$app/src/main/java" @tests 2>&1 | Where-Object { "$_" -notmatch 'Picked up' }
if ($LASTEXITCODE -ne 0) { 'COMPILE FAILED'; $out | Select-Object -First 20; exit 1 }
foreach ($t in Get-ChildItem "$app/tests" -Filter '*Check.java') {
    $res = & "$JavaHome/bin/java.exe" -cp "$Classes$([IO.Path]::PathSeparator)$Jar" ('io.github.zakuro.android.' + $t.BaseName) 2>&1 | Where-Object { "$_" -notmatch 'Picked up' }
    $last = "$($res | Select-Object -Last 1)"
    '{0,-26} exit {1}  {2}' -f $t.BaseName, $LASTEXITCODE, $last.Substring(0, [Math]::Min(110, $last.Length))
}
