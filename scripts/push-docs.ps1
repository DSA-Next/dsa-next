# Push DSA Next documentation to GitHub.
# Stages only docs/ and the root documentation files; never stages source, runtime, or build output.
param(
    [string]$Message = 'Update DSA Next documentation',
    [string]$Remote = 'origin',
    [string]$Branch = '',
    [string]$RepoRoot = (Split-Path -Parent $PSScriptRoot),
    [switch]$DryRun,
    [switch]$SetRemote
)

$ErrorActionPreference = 'Stop'

Push-Location $RepoRoot
try {
    $gitOk = Get-Command git -ErrorAction SilentlyContinue
    if (-not $gitOk) { throw '[push-docs] git is not installed or not on PATH.' }

    $inside = git rev-parse --is-inside-work-tree 2>$null
    if ($LASTEXITCODE -ne 0 -or $inside.Trim() -ne 'true') {
        throw "[push-docs] Not a git work tree: $RepoRoot"
    }

    if ($SetRemote) {
        $url = 'https://github.com/DSA-Next/dsa-next.git'
        $existing = git remote get-url $Remote 2>$null
        if ($LASTEXITCODE -ne 0) {
            git remote add $Remote $url
            Write-Host "[push-docs] Added remote ${Remote} -> $url"
        } else {
            git remote set-url $Remote $url
            Write-Host "[push-docs] Updated remote ${Remote} -> $url"
        }
    }

    if (-not $Branch) {
        $Branch = git branch --show-current
        if ($LASTEXITCODE -ne 0 -or -not $Branch.Trim()) { throw '[push-docs] Could not determine current branch; pass -Branch.' }
        $Branch = $Branch.Trim()
    }

    $targets = @('docs', 'README.md', 'PROJECT_LAYOUT.md')
    foreach ($t in $targets) {
        if (-not (Test-Path (Join-Path $RepoRoot $t))) {
            throw "[push-docs] Missing documentation target: $t"
        }
    }

    Write-Host "[push-docs] Staging: $($targets -join ', ')"
    if ($DryRun) {
        git status --short -- $targets
        Write-Host '[push-docs] Dry run complete. Nothing staged, committed, or pushed.'
        return
    }

    git add -- $targets
    if ($LASTEXITCODE -ne 0) { throw '[push-docs] git add failed.' }

    $staged = git diff --cached --name-only -- $targets
    if (-not $staged) {
        Write-Host '[push-docs] No documentation changes to commit.'
        return
    }
    Write-Host "[push-docs] Staged files: $($staged.Count)"

    git commit -m $Message -- $targets
    if ($LASTEXITCODE -ne 0) { throw '[push-docs] git commit failed.' }

    Write-Host "[push-docs] Pushing ${Branch} to ${Remote}..."
    git push $Remote $Branch
    if ($LASTEXITCODE -ne 0) { throw '[push-docs] git push failed.' }

    Write-Host '[push-docs] Done.'
} finally {
    Pop-Location
}
