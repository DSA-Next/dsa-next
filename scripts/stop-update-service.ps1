param([switch]$Elevated)

# Stop the DSA Next service (DsaHost) so the currently registered exe is no
# longer locked by the service process before run.bat/run_ui.bat rebuilds it.
# The service grants Interactive Users stop/start/query access, so this works
# without elevation after the first run of the updated DSA Next build. One
# elevated retry (UAC prompt) handles services created by older builds.

$ErrorActionPreference = 'SilentlyContinue'
$name = 'DsaHost'

$svc = Get-Service -Name $name -ErrorAction SilentlyContinue
if (-not $svc -or $svc.Status -eq 'Stopped') { exit 0 }

$sc = Join-Path $env:SystemRoot 'System32\sc.exe'
if ($svc.Status -ne 'StopPending') {
    & $sc stop $name *> $null
    if ($LASTEXITCODE -ne 0) {
        if (-not $Elevated) {
            try {
                $ps = (Get-Process -Id $PID).Path
                $script = $MyInvocation.MyCommand.Path
                $argLine = '-NoProfile -ExecutionPolicy Bypass -File "' + $script + '" -Elevated'
                Start-Process -FilePath $ps -Verb RunAs -ArgumentList $argLine -Wait
            } catch {
                Write-Host "[WARN] Could not elevate to stop '$name'. If the build fails with access denied, run 'sc.exe stop `"$name`"' as administrator, or stop it from services.msc."
                exit 1
            }
        } else {
            Write-Host "[WARN] Could not stop '$name'."
            exit 1
        }
    }
}

for ($i = 0; $i -lt 200; $i++) {
    $svc = Get-Service -Name $name -ErrorAction SilentlyContinue
    if (-not $svc -or $svc.Status -eq 'Stopped') { exit 0 }
    Start-Sleep -Milliseconds 100
}

Write-Host "[WARN] Timed out waiting for '$name' to stop; the build may fail if the exe is still locked."
exit 1
