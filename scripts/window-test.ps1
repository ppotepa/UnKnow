param([string]$Exe, [string]$Out)
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class W {
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
    public struct RECT { public int l, t, r, b; }
}
'@
function Send-Key([IntPtr]$h, [int]$vk, [int]$ms) {
    [void][W]::PostMessageW($h, 0x100, [IntPtr]$vk, [IntPtr]1)
    Start-Sleep -Milliseconds $ms
    [void][W]::PostMessageW($h, 0x101, [IntPtr]$vk, [IntPtr]1)
    Start-Sleep -Milliseconds 150
}
function Save-Shot([IntPtr]$h, [string]$path) {
    $r = New-Object W+RECT
    [void][W]::GetClientRect($h, [ref]$r)
    $bmp = New-Object System.Drawing.Bitmap $r.r, $r.b
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $dc = $g.GetHdc()
    [void][W]::PrintWindow($h, $dc, 1)   # 1 = client area only
    $g.ReleaseHdc($dc)
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
}
$p = Start-Process -FilePath $Exe -ArgumentList '--seed','6','--scale','1','--warp','720' -PassThru
$h = [IntPtr]::Zero
for ($i = 0; $i -lt 50 -and $h -eq [IntPtr]::Zero; $i++) { Start-Sleep -Milliseconds 100; $p.Refresh(); $h = $p.MainWindowHandle }
if ($h -eq [IntPtr]::Zero) { Write-Output 'no window'; $p.Kill(); exit 1 }
Start-Sleep -Milliseconds 500
Save-Shot $h "$Out\w0.png"
Send-Key $h 0x71 80      # F2: overlay
Send-Key $h 0x27 1200    # right
Send-Key $h 0x28 1200    # down
Save-Shot $h "$Out\w1.png"
Send-Key $h 0x72 80      # F3: fright
Start-Sleep -Milliseconds 1200
Send-Key $h 0x70 80      # F1: next palette
Save-Shot $h "$Out\w2.png"
[void][W]::PostMessageW($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)   # WM_CLOSE
$closed = $p.WaitForExit(5000)
if (-not $closed) { $p.Kill(); Write-Output 'did not close'; exit 1 }
Write-Output "closed=$closed exit=$($p.ExitCode)"
