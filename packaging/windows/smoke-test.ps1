# Checks that a release mthreads.exe runs on a bare Windows PC:
#   1. it needs no Visual C++ runtime DLLs (skip with -AllowRuntimeDlls for GNU builds)
#   2. the window opens, both with the automatic choice of graphics backend and with each
#      DirectX fallback
# Usage: ./packaging/windows/smoke-test.ps1 target/release/mthreads.exe
param(
    [Parameter(Mandatory)] [string] $Exe,
    [int] $TimeoutSec = 40,
    [switch] $AllowRuntimeDlls
)
$ErrorActionPreference = 'Stop'
$Exe = (Resolve-Path $Exe).Path
$failed = $false

if (-not $AllowRuntimeDlls) {
    $text = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($Exe))
    $dlls = [regex]::Matches($text, '(?i)(vcruntime|msvcp|api-ms-win-crt-)[\w-]*\.dll') |
        ForEach-Object { $_.Value.ToLower() } | Sort-Object -Unique
    if ($dlls) {
        Write-Host "FAIL needs runtime DLLs: $($dlls -join ', ')"
        $failed = $true
    } else {
        Write-Host 'ok   no Visual C++ runtime DLLs needed'
    }
}

$oldAppData = $env:APPDATA
$oldRenderer = $env:MTHREADS_RENDERER
$name = [IO.Path]::GetFileNameWithoutExtension($Exe)
try {
    foreach ($renderer in 'auto', 'directx', 'software') {
        # a fresh settings folder, so nothing is remembered between runs
        $data = Join-Path ([IO.Path]::GetTempPath()) "mthreads-smoke-$([guid]::NewGuid())"
        New-Item -ItemType Directory $data | Out-Null
        $env:APPDATA = $data
        $env:MTHREADS_RENDERER = if ($renderer -eq 'auto') { $null } else { $renderer }
        $log = Join-Path $data 'MThreads\mthreads.log'
        # a backend chosen by name must work itself, not through its fallback
        $want = if ($renderer -eq 'auto') { 'started with' } else { "started with $renderer" }

        Start-Process $Exe
        $deadline = (Get-Date).AddSeconds($TimeoutSec)
        $started = $false
        while (-not $started -and (Get-Date) -lt $deadline) {
            Start-Sleep -Milliseconds 250
            $started = (Test-Path $log) -and (Select-String -Path $log -Pattern $want -Quiet)
        }
        # it must also survive its first moments; a fallback runs in a new process, so match by path
        Start-Sleep -Seconds 2
        $procs = @(Get-Process -Name $name -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $Exe })
        if ($started -and $procs) {
            Write-Host "ok   $renderer"
        } else {
            Write-Host "FAIL $renderer (started: $started, still running: $([bool]$procs))"
            $failed = $true
        }
        if (Test-Path $log) { Get-Content $log | ForEach-Object { Write-Host "       $_" } }
        $procs | Stop-Process -Force
        $procs | ForEach-Object { $_.WaitForExit(5000) | Out-Null }
        Remove-Item -Recurse -Force $data -ErrorAction SilentlyContinue
    }
} finally {
    $env:APPDATA = $oldAppData
    $env:MTHREADS_RENDERER = $oldRenderer
}
if ($failed) { exit 1 }
