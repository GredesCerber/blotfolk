# Redraws the pictures of the README from the made-up demo. Needs a release build.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
$exe = 'target/release/agent-guild.exe'
$out = 'docs/images'
New-Item -ItemType Directory -Force $out | Out-Null
$jobs = @(
    "--world office --at 41 --seconds 13 --switch 6 --scale 2 --gif $out/both-worlds.gif",
    "--world office --at 41 --seconds 9 --scale 2 --gif $out/office.gif",
    "--world dnd --at 41 --seconds 9 --scale 2 --gif $out/guild-hall.gif",
    "--world dnd --at 104 --scale 2 --open card --shot $out/card.png",
    "--world office --at 160 --scale 2 --open history --shot $out/history.png",
    "--world dnd --at 47 --scale 2 --open help --shot $out/legend.png"
)
$running = foreach ($job in $jobs) {
    Start-Process $exe -ArgumentList "--demo --lang en $job" -PassThru -WindowStyle Hidden
}
$running | Wait-Process -Timeout 100
Get-ChildItem $out | Select-Object Name, Length
