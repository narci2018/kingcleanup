# ASCII-only. Runtime verification for the frameless drag clamp + whole-window
# drag fallback. No synthetic mouse input: read-only probes + heartbeat log.
# The live clamp is verified by a human dragging to the screen edge; the log
# then contains CLAMP_HIT and CB_STATE_SET with y>=46 (whole-window area).
$ErrorActionPreference = 'Stop'
$exe = 'C:\Tools2\czkawka\target\release\krokiet.exe'
$log = Join-Path $env:TEMP 'krokiet_drag_diag.log'

Add-Type @"
using System;
using System.Runtime.InteropServices;
public class WCheck6 {
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern int GetSystemMetrics(int i);
    public struct RECT { public int L, T, R, B; }
}
"@

Get-Process krokiet -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500
Remove-Item $log -ErrorAction SilentlyContinue
Start-Process -FilePath $exe
Start-Sleep -Seconds 10

$p = Get-Process krokiet -ErrorAction SilentlyContinue
if (-not $p) { "RESULT: NO_PROCESS"; exit 1 }
$h = $p.MainWindowHandle
$r = New-Object WCheck6+RECT
[WCheck6]::GetWindowRect($h, [ref]$r) | Out-Null
$vy = [WCheck6]::GetSystemMetrics(77)
"LAUNCH_RECT: ($($r.L),$($r.T))-($($r.R),$($r.B)) virtual_screen_top=$vy"
if ($r.T -ge $vy) { "RESULT: STARTUP_VISIBLE - title bar on screen" }
else { "RESULT: STARTUP_OFFSCREEN - startup clamp did not fire"; exit 1 }

if (Test-Path $log) {
    $lines = Get-Content $log
    if ($lines -match 'TICK_FIRST') { "RESULT: TICK_ALIVE - drag timer in event loop" }
    else { "RESULT: TICK_DEAD"; exit 1 }
    "LOG_LINES: $($lines.Count)"
} else { "RESULT: NO_LOG (timer dead)"; exit 1 }

"READY_FOR_HUMAN_TEST: drag the window (any blank area) upward past the screen top edge; then report back to read CLAMP_HIT."
