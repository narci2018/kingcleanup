# Wave-3 release build + verify. No CJK in this file on purpose (PS5.1 BOM trap).
param([int]$Step = 1)

$ErrorActionPreference = "Continue"
$repo = "C:\Tools2\czkawka"
$exe = "$repo\target\release\krokiet.exe"
$out = "$env:TEMP\wave3"

if (-not (Test-Path $out)) { New-Item -ItemType Directory -Path $out | Out-Null }

function Write-DotConfig {
    param($cfg, [string]$Path)
    # PS5.1 UTF8 = UTF-8 with BOM; serde_json rejects a BOM leading the file
    # (would silently reset every setting to defaults). Write BOM-less UTF-8.
    $json = $cfg | ConvertTo-Json -Depth 10
    [IO.File]::WriteAllText($Path, $json, (New-Object System.Text.UTF8Encoding($false)))
}

function Wait-CargoLock {
    for ($i = 0; $i -lt 240; $i++) {
        $lock = Get-ChildItem "$repo\target\debug\.cargo-lock","$repo\target\.cargo-lock" -Force -ErrorAction SilentlyContinue
        if (-not $lock) { return }
        Start-Sleep -Seconds 5
    }
}

Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public class W3 {
    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc cb, IntPtr lp);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
    public struct RECT { public int L; public int T; public int R; public int B; }
}
"@

switch ($Step) {
    1 {
        Wait-CargoLock
        Set-Location $repo
        cargo build --release -p krokiet 2>&1 | Out-File -Encoding UTF8 "$out\build.txt"
        "BUILD_DONE"
    }
    2 {
        Get-Process krokiet -ErrorAction SilentlyContinue | Stop-Process -Force
        Start-Sleep -Seconds 2
        Start-Process $exe -WorkingDirectory (Split-Path $exe)
        Start-Sleep -Seconds 9
        $target = (Get-Process krokiet).Id
        $best = [IntPtr]::Zero; $bestArea = 0
        $cb = [W3+EnumWindowsProc]{
            param($h, $lp)
            if (-not [W3]::IsWindowVisible($h)) { return $true }
            $p = 0
            [W3]::GetWindowThreadProcessId($h, [ref]$p) | Out-Null
            if ($p -eq $target) {
                $r = New-Object W3+RECT
                [W3]::GetWindowRect($h, [ref]$r) | Out-Null
                $area = ($r.R - $r.L) * ($r.B - $r.T)
                if ($area -gt $bestArea) { $bestArea = $area; $script:best = $h }
            }
            return $true
        }
        [W3]::EnumWindows($cb, [IntPtr]::Zero) | Out-Null
        if ($script:best -eq [IntPtr]::Zero) { "NO_WINDOW"; exit 1 }
        Set-Content -Encoding ASCII -Path "$env:TEMP\krokiet_hwnd.txt" -Value ($script:best.ToInt64())
        [W3]::SetWindowPos($script:best, [IntPtr](-1), 0, 0, 1920, 1040, 0x0040) | Out-Null
        Start-Sleep -Seconds 2
        "HWND_OK $($script:best.ToInt64())"
    }
    3 {
        Add-Type -AssemblyName System.Drawing
        $hwnd = [IntPtr][long](Get-Content "$env:TEMP\krokiet_hwnd.txt")
        $r = New-Object W3+RECT
        [W3]::GetWindowRect($hwnd, [ref]$r) | Out-Null
        $w = $r.R - $r.L; $h = $r.B - $r.T
        $bmp = New-Object System.Drawing.Bitmap $w, $h
        $g = [System.Drawing.Graphics]::FromImage($bmp)
        $hdc = $g.GetHdc()
        [W3]::PrintWindow($hwnd, $hdc, 2) | Out-Null
        $g.ReleaseHdc($hdc); $g.Dispose()
        $bmp.Save("$out\shot_dark.png", [System.Drawing.Imaging.ImageFormat]::Png)
        $bmp.Dispose()
        "CAPTURE_DARK_OK ${w}x${h}"
    }
    4 {
        # Light theme: flip dark_theme=false in config, restart, capture
        $cfgPath = "C:\Users\narci\AppData\Roaming\Qarmin\Krokiet\config\config_general.json"
        $cfg = Get-Content $cfgPath -Raw | ConvertFrom-Json
        $cfg.dark_theme = $false
        Write-DotConfig $cfg $cfgPath
        & "$PSCommandPath" -Step 2 | Out-Null
        Start-Sleep -Seconds 2
        Add-Type -AssemblyName System.Drawing
        $hwnd = [IntPtr][long](Get-Content "$env:TEMP\krokiet_hwnd.txt")
        $r = New-Object W3+RECT
        [W3]::GetWindowRect($hwnd, [ref]$r) | Out-Null
        $w = $r.R - $r.L; $h = $r.B - $r.T
        $bmp = New-Object System.Drawing.Bitmap $w, $h
        $g = [System.Drawing.Graphics]::FromImage($bmp)
        $hdc = $g.GetHdc()
        [W3]::PrintWindow($hwnd, $hdc, 2) | Out-Null
        $g.ReleaseHdc($hdc); $g.Dispose()
        $bmp.Save("$out\shot_light.png", [System.Drawing.Imaging.ImageFormat]::Png)
        $bmp.Dispose()
        "CAPTURE_LIGHT_OK ${w}x${h}"
    }
    5 {
        # English language: flip language=en, keep light theme, restart, capture
        $cfgPath = "C:\Users\narci\AppData\Roaming\Qarmin\Krokiet\config\config_general.json"
        $cfg = Get-Content $cfgPath -Raw | ConvertFrom-Json
        $cfg.language = "en"
        Write-DotConfig $cfg $cfgPath
        & "$PSCommandPath" -Step 2 | Out-Null
        Start-Sleep -Seconds 2
        Add-Type -AssemblyName System.Drawing
        $hwnd = [IntPtr][long](Get-Content "$env:TEMP\krokiet_hwnd.txt")
        $r = New-Object W3+RECT
        [W3]::GetWindowRect($hwnd, [ref]$r) | Out-Null
        $w = $r.R - $r.L; $h = $r.B - $r.T
        $bmp = New-Object System.Drawing.Bitmap $w, $h
        $g = [System.Drawing.Graphics]::FromImage($bmp)
        $hdc = $g.GetHdc()
        [W3]::PrintWindow($hwnd, $hdc, 2) | Out-Null
        $g.ReleaseHdc($hdc); $g.Dispose()
        $bmp.Save("$out\shot_en.png", [System.Drawing.Imaging.ImageFormat]::Png)
        $bmp.Dispose()
        "CAPTURE_EN_OK ${w}x${h}"
    }
    6 {
        # Restore user defaults: dark + zh-CN, restart
        $cfgPath = "C:\Users\narci\AppData\Roaming\Qarmin\Krokiet\config\config_general.json"
        $cfg = Get-Content $cfgPath -Raw | ConvertFrom-Json
        $cfg.dark_theme = $true
        $cfg.language = "zh-CN"
        Write-DotConfig $cfg $cfgPath
        & "$PSCommandPath" -Step 2 | Out-Null
        "RESTORED_DEFAULTS"
    }
    default { "UNKNOWN_STEP" }
}
