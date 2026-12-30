# Builds Sidenly.exe, gives it its icon and puts it in the dist folder. Settings and notes in dist\data are not touched.
param([string]$Target = "$env:TEMP\sidenly-build", [string]$Folder = (Join-Path $PSScriptRoot 'dist'))
$ErrorActionPreference = 'Stop'
$env:CARGO_TARGET_DIR = $Target
# keeps the folders of this PC, and so the name of its user, out of the finished program
$env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=."
Push-Location $PSScriptRoot
try {
  $ErrorActionPreference = 'Continue'
  & "$env:USERPROFILE\.cargo\bin\cargo.exe" build --release -q
  if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }
  $ErrorActionPreference = 'Stop'
  $out = $Folder
  New-Item -ItemType Directory -Force $out | Out-Null
  $exe = Join-Path $out 'Sidenly.exe'
  # a running copy cannot be overwritten, but it can be renamed; it keeps working until it is closed
  if (Get-Process Sidenly -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe }) {
    $n = 1; while (Test-Path (Join-Path $out "Sidenly.old$n.exe")) { $n++ }
    try { [IO.File]::Open($exe, 'Open', 'Write').Close() } catch { Move-Item $exe (Join-Path $out "Sidenly.old$n.exe") }
  }
  Copy-Item "$Target\release\Sidenly.exe" $exe -Force
  Add-Type -Namespace Win -Name Res -MemberDefinition @'
[DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)] public static extern IntPtr BeginUpdateResource(string f, bool clear);
[DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)] public static extern bool UpdateResource(IntPtr h, IntPtr type, IntPtr name, ushort lang, byte[] data, uint size);
[DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)] public static extern bool EndUpdateResource(IntPtr h, bool discard);
'@
  $ico = [IO.File]::ReadAllBytes("$PSScriptRoot\panel.ico"); $n = [BitConverter]::ToUInt16($ico, 4)
  $h = [Win.Res]::BeginUpdateResource($exe, $false)
  $group = New-Object IO.MemoryStream; $group.Write($ico, 0, 6)
  for ($i = 0; $i -lt $n; $i++) {
    $e = 6 + 16 * $i; $size = [BitConverter]::ToInt32($ico, $e + 8); $at = [BitConverter]::ToInt32($ico, $e + 12)
    $img = New-Object byte[] $size; [Array]::Copy($ico, $at, $img, 0, $size)
    if (-not [Win.Res]::UpdateResource($h, [IntPtr]3, [IntPtr]($i + 1), 0, $img, $size)) { throw 'The icon could not be added.' }
    $group.Write($ico, $e, 12); $group.Write([BitConverter]::GetBytes([uint16]($i + 1)), 0, 2)
  }
  $g = $group.ToArray()
  if (-not [Win.Res]::UpdateResource($h, [IntPtr]14, [IntPtr]1, 0, $g, $g.Length)) { throw 'The icon could not be added.' }
  if (-not [Win.Res]::EndUpdateResource($h, $false)) { throw 'The icon could not be saved.' }
  "Ready: $exe ($([int]((Get-Item $exe).Length / 1KB)) KB)"
} finally { Pop-Location }
