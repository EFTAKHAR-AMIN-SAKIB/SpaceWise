# Idempotent script to create the SpaceWise sandbox fixture inside %TEMP%\spacewise-sandbox
$ErrorActionPreference = "Stop"

$Root = Join-Path $env:TEMP "spacewise-sandbox"
$Profile = Join-Path $Root "FakeProfile"
$Win = Join-Path $Root "FakeWindows"

function New-DummyFile {
    param(
        [string]$Path,
        [int]$SizeBytes = 8192,
        [int]$AgeDays = 0
    )
    $dir = Split-Path -Parent $Path
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $bytes = New-Object byte[] $SizeBytes
    for ($i = 0; $i -lt [Math]::Min($SizeBytes, 64); $i++) { $bytes[$i] = ($i + 42) % 255 }
    [System.IO.File]::WriteAllBytes($Path, $bytes)
    if ($AgeDays -gt 0) {
        (Get-Item $Path).LastWriteTime = (Get-Date).AddDays(-$AgeDays)
    }
}

Write-Host "Creating SpaceWise sandbox at $Root ..."

# Temp junk
New-DummyFile "$Profile\AppData\Local\Temp\old_junk.tmp" 16384 3
New-DummyFile "$Profile\AppData\Local\Temp\fresh.tmp" 4096 0

# Browser
New-DummyFile "$Profile\AppData\Local\Google\Chrome\User Data\Default\Cache\f_001" 32768 0
New-DummyFile "$Profile\AppData\Local\Google\Chrome\User Data\Default\Login Data" 2048 0
New-DummyFile "$Profile\AppData\Local\Google\Chrome\User Data\Default\Bookmarks" 512 0

# Electron app
New-DummyFile "$Profile\AppData\Roaming\FakeApp\Cache\c1" 8192 0
New-DummyFile "$Profile\AppData\Roaming\FakeApp\Code Cache\c2" 8192 0
New-DummyFile "$Profile\AppData\Roaming\FakeApp\User\settings.json" 512 0

# Antigravity & Claude Code
New-DummyFile "$Profile\AppData\Roaming\Antigravity\Cache\c1" 16384 0
New-DummyFile "$Profile\.gemini\antigravity\conversations\a.pb" 4096 0
New-DummyFile "$Profile\.gemini\antigravity\brain\123\task.md" 1024 0
New-DummyFile "$Profile\.gemini\antigravity-backup\old.json" 2048 0
New-DummyFile "$Profile\.claude\settings.json" 512 0
New-DummyFile "$Profile\.claude\projects\p\s.jsonl" 4096 0

# Dev caches
New-DummyFile "$Profile\AppData\Local\npm-cache\_cacache\obj1" 16384 0
New-DummyFile "$Profile\.cargo\registry\cache\crate.crate" 16384 0

# Dev projects
$webApp = "$Profile\Projects\web-app"
New-DummyFile "$webApp\package.json" 256 0
New-DummyFile "$webApp\src\index.ts" 256 0
Set-Content -Path "$webApp\.gitignore" -Value "node_modules`n.next`ndist" -Encoding ASCII
Set-Content -Path "$webApp\.env" -Value "SECRET=demo" -Encoding ASCII
New-DummyFile "$webApp\node_modules\pkg\index.js" 32768 0
New-DummyFile "$webApp\.next\cache\a" 16384 0
New-DummyFile "$webApp\dist\bundle.js" 16384 0

$oldApi = "$Profile\Projects\old-api"
New-DummyFile "$oldApi\package.json" 256 200
New-DummyFile "$oldApi\node_modules\x\a.js" 24576 200

$rustTool = "$Profile\Projects\rust-tool"
New-DummyFile "$rustTool\Cargo.toml" 256 0
New-DummyFile "$rustTool\src\main.rs" 256 0
New-DummyFile "$rustTool\target\debug\app.exe" 32768 0

$pyMl = "$Profile\Projects\py-ml"
New-DummyFile "$pyMl\pyproject.toml" 256 0
New-DummyFile "$pyMl\.venv\pyvenv.cfg" 128 0
New-DummyFile "$pyMl\.venv\lib\a.py" 12288 0
New-DummyFile "$pyMl\__pycache__\m.pyc" 1024 0

$distNotIgnored = "$Profile\Projects\dist-not-ignored"
New-DummyFile "$distNotIgnored\package.json" 256 0
New-DummyFile "$distNotIgnored\dist\important.js" 2048 0

# Personal & sparse large file
New-DummyFile "$Profile\Downloads\setup.exe" 8192 0
New-DummyFile "$Profile\Downloads\photos.zip" 8192 0
New-DummyFile "$Profile\Pictures\Screenshots\Screenshot 1.png" 4096 0
New-DummyFile "$Profile\Videos\clip.mp4" 16384 0

$bigIso = "$Profile\Downloads\big.iso"
if (-not (Test-Path $bigIso)) {
    fsutil file createnew $bigIso 536870912 | Out-Null
}

$dupData = [byte[]](1..64) * 320
New-Item -ItemType Directory -Force -Path "$Profile\Documents" | Out-Null
[System.IO.File]::WriteAllBytes("$Profile\Documents\a.pdf", $dupData)
[System.IO.File]::WriteAllBytes("$Profile\Downloads\a (1).pdf", $dupData)

# Virtual disk
New-DummyFile "$Profile\AppData\Local\Docker\wsl\disk\docker_data.vhdx" 32768 0

# FakeWindows
New-DummyFile "$Win\Temp\x.tmp" 8192 3
New-DummyFile "$Win\System32\kernel32.dll" 4096 0

# Optional git init on web-app and old-api if git is available
if (Get-Command git -ErrorAction SilentlyContinue) {
    if (-not (Test-Path "$webApp\.git")) {
        Push-Location $webApp
        git init -q
        git add src/index.ts package.json .gitignore
        git commit -q -m "init"
        Add-Content -Path "src\index.ts" -Value "// uncommitted change"
        Pop-Location
    }
    if (-not (Test-Path "$oldApi\.git")) {
        Push-Location $oldApi
        git init -q
        git add package.json
        git commit -q -m "init"
        git remote add origin "https://example.invalid/old-api.git" 2>$null
        Pop-Location
    }
}

Write-Host "Sandbox ready at $Root"
