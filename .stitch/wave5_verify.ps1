# ASCII-only. Verifies drag fix at runtime: starts exe, waits, reads diag log.
$ErrorActionPreference = 'Stop'
$exe = 'C:\Tools2\czkawka\target\release\krokiet.exe'
$log = Join-Path $env:TEMP 'krokiet_drag_diag.log'

# Fresh log
Remove-Item $log -ErrorAction SilentlyContinue

# Kill old instance
Get-Process krokiet -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 800

Start-Process -FilePath $exe
Start-Sleep -Seconds 12

if (-not (Test-Path $log)) {
    "RESULT: NO_LOG_FILE - tick never fired, timer still dead"
    exit 1
}
$lines = Get-Content $log
"LOG_LINES: $($lines.Count)"
$lines | Select-Object -First 10
if ($lines -match 'TICK_FIRST') {
    "RESULT: TICK_ALIVE - timer survives into event loop (root-cause fix verified)"
} else {
    "RESULT: NO_TICK - heartbeat absent, investigate further"
}
