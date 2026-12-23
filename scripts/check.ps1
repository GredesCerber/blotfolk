# Fast check (format, lint, tests); exits 0 on pass, well under 2 minutes.
# A Claude Code Stop hook runs it after code changes. The full CI is scripts/ci.sh.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)

$env:CARGO_TERM_COLOR = "never"
# The laptop has other work to do: fewer threads and a lower priority (children inherit it).
(Get-Process -Id $PID).PriorityClass = 'BelowNormal'
$steps = @(
    @('fmt', @('fmt', '--all', '--check')),
    @('clippy', @('clippy', '-j', '4', '--workspace', '--all-targets', '--locked', '--quiet', '--', '-D', 'warnings')),
    @('test', @('test', '-j', '4', '--workspace', '--lib', '--bins', '--tests', '--locked', '--quiet', '--', '--test-threads=4'))
)
foreach ($s in $steps) {
    Write-Host "== $($s[0])"
    & cargo @($s[1])
    if ($LASTEXITCODE -ne 0) {
        Write-Host "check.ps1: $($s[0]) failed (exit $LASTEXITCODE)"
        exit 1
    }
}
Write-Host 'check.ps1: all checks passed'
exit 0
