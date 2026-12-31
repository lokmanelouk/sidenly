# Puts Sidenly.exe in a package for the Microsoft Store, with the packager that is part of Windows. The Store signs it.
# Title is the name that is reserved in the Store. Name, Publisher and Shown are on the page "Product identity" of the app in Partner Center.
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Out, [string]$Name = 'LokmaneLouk.SidenlyPanel', [string]$Publisher = 'CN=04DDA81A-C3AE-401C-B663-20086358A8CC', [string]$Shown = 'Lokmane Louk', [string]$Title = 'Sidenly Panel')
$ErrorActionPreference = 'Stop'
$version = [regex]::Match([IO.File]::ReadAllText("$PSScriptRoot\..\Cargo.toml"), '(?m)^version = "(\d+\.\d+\.\d+)"').Groups[1].Value + '.0'
$dir = Join-Path $Out 'files'
New-Item -ItemType Directory -Force "$dir\Assets" | Out-Null
Copy-Item $Exe "$dir\Sidenly.exe" -Force
$text = [IO.File]::ReadAllText("$PSScriptRoot\AppxManifest.xml")
foreach ($p in @(('@NAME@', $Name), ('@PUBLISHER@', $Publisher), ('@VERSION@', $version), ('@SHOWN@', $Shown), ('@TITLE@', $Title))) { $text = $text.Replace($p[0], [Security.SecurityElement]::Escape($p[1])) }
[IO.File]::WriteAllText("$dir\AppxManifest.xml", $text)
Add-Type -AssemblyName System.Drawing
$logo = [Drawing.Image]::FromFile("$PSScriptRoot\..\assets\logo.png")
# the size of the picture, and of the logo in it
foreach ($a in @(('StoreLogo', 50, 44), ('Square44', 44, 40), ('Square150', 150, 76))) {
  $b = New-Object Drawing.Bitmap $a[1], $a[1]; $g = [Drawing.Graphics]::FromImage($b)
  $g.InterpolationMode = 'HighQualityBicubic'; $g.PixelOffsetMode = 'HighQuality'
  $at = ($a[1] - $a[2]) / 2; $g.DrawImage($logo, [single]$at, [single]$at, [single]$a[2], [single]$a[2])
  $b.Save("$dir\Assets\$($a[0]).png"); $g.Dispose(); $b.Dispose()
}
$logo.Dispose()
Add-Type -TypeDefinition @'
using System; using System.IO; using System.Runtime.InteropServices; using System.Runtime.InteropServices.ComTypes;
public static class Pack {
  [StructLayout(LayoutKind.Sequential)] struct Settings { public int zip32; public IntPtr hash; }
  [ComImport, Guid("beb94909-e451-438b-b5a7-d79e767b75d8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IFactory { IWriter CreatePackageWriter(IStream o, ref Settings s); }
  [ComImport, Guid("9099e33b-246f-41e4-881a-008eb613f858"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IWriter {
    void AddPayloadFile([MarshalAs(UnmanagedType.LPWStr)] string name, [MarshalAs(UnmanagedType.LPWStr)] string type, int compression, IStream s); void Close(IStream manifest); }
  [ComImport, Guid("5842a140-ff9f-4166-8f5c-62f5b7b0c781")] class Factory { }
  [DllImport("shlwapi.dll", CharSet = CharSet.Unicode, PreserveSig = false)] static extern void SHCreateStreamOnFileEx(string f, uint mode, uint attr, bool create, IntPtr t, out IStream s);
  [DllImport("urlmon.dll", CharSet = CharSet.Unicode, PreserveSig = false)] static extern void CreateUri(string u, uint flags, IntPtr r, out IntPtr uri);
  static IStream Open(string f, bool write) { IStream s; SHCreateStreamOnFileEx(f, write ? 0x1011u : 0x20u, 0x80, write, IntPtr.Zero, out s); return s; }
  public static void Make(string dir, string to) {
    var set = new Settings(); CreateUri("http://www.w3.org/2001/04/xmlenc#sha256", 1, IntPtr.Zero, out set.hash);
    var o = Open(to, true); var w = ((IFactory)new Factory()).CreatePackageWriter(o, ref set);
    foreach (var f in Directory.GetFiles(dir, "*", SearchOption.AllDirectories)) {
      var n = f.Substring(dir.Length + 1); if (n == "AppxManifest.xml") continue;
      var s = Open(f, false); w.AddPayloadFile(n, n.EndsWith(".png") ? "image/png" : "application/x-msdownload", n.EndsWith(".png") ? 0 : 1, s); Marshal.ReleaseComObject(s);
    }
    var m = Open(Path.Combine(dir, "AppxManifest.xml"), false); w.Close(m);
    Marshal.ReleaseComObject(m); Marshal.ReleaseComObject(w); Marshal.ReleaseComObject(o); Marshal.Release(set.hash);
  }
}
'@
$msix = Join-Path (Resolve-Path $Out) "Sidenly-$version.msix"
[Pack]::Make((Resolve-Path $dir).Path, $msix)
Get-Item $msix | Select-Object Name, Length
