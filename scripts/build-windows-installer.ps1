$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$distDir = Join-Path $repoRoot 'dist'
$payloadDir = Join-Path $distDir 'CBT-SetupContent'
$ollamaHome = if ($env:OLLAMA_HOME) {
    $env:OLLAMA_HOME
} else {
    Join-Path $env:LOCALAPPDATA 'Programs\Ollama'
}
$modelRoot = if ($env:OLLAMA_MODELS) {
    $env:OLLAMA_MODELS
} else {
    Join-Path $env:USERPROFILE '.ollama\models'
}
$modelManifest = Join-Path $modelRoot 'manifests\registry.ollama.ai\library\qwen2.5\3b'
$ollamaExecutable = Join-Path $ollamaHome 'ollama.exe'
$ollamaLibraries = Join-Path $ollamaHome 'lib\ollama'

if (!(Test-Path $ollamaExecutable)) {
    throw "ollama.exe tidak ditemukan: $ollamaExecutable"
}
if (!(Test-Path $ollamaLibraries)) {
    throw "Pustaka runtime Ollama tidak ditemukan: $ollamaLibraries"
}
if (!(Test-Path $modelManifest)) {
    throw "Model qwen2.5:3b tidak ditemukan: $modelManifest. Jalankan 'ollama pull qwen2.5:3b' terlebih dahulu."
}

$innoCompilerCandidates = @(
    (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
    (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 7\ISCC.exe'),
    'C:\Program Files (x86)\Inno Setup 6\ISCC.exe',
    'C:\Program Files\Inno Setup 6\ISCC.exe'
)
$innoCompilerCandidates += Get-ChildItem 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall','HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue |
    Get-ItemProperty -ErrorAction SilentlyContinue |
    Where-Object { $_.DisplayName -like '*Inno Setup*' -and $_.InstallLocation } |
    ForEach-Object { Join-Path $_.InstallLocation 'ISCC.exe' }
$innoCompiler = $innoCompilerCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (!$innoCompiler) {
    throw 'Inno Setup 6/7 tidak ditemukan. Pasang melalui winget: winget install JRSoftware.InnoSetup'
}

$resolvedDist = [System.IO.Path]::GetFullPath($distDir)
$resolvedPayload = [System.IO.Path]::GetFullPath($payloadDir)
if (!$resolvedPayload.StartsWith($resolvedDist + [System.IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
    throw "Lokasi staging tidak aman untuk dibersihkan: $resolvedPayload"
}
if (Test-Path $resolvedPayload) {
    Remove-Item -LiteralPath $resolvedPayload -Recurse -Force
}

New-Item -ItemType Directory -Path $payloadDir -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $payloadDir 'static') -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $payloadDir 'ollama\lib\ollama') -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $payloadDir 'ollama\models') -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $payloadDir 'licenses') -Force | Out-Null

Push-Location $repoRoot
$cargoTargetDir = Join-Path $repoRoot 'target\installer-build'
try {
    cargo build --release --bin cbt --target-dir $cargoTargetDir
    if ($LASTEXITCODE -ne 0) {
        throw 'Build aplikasi release gagal.'
    }
} finally {
    Pop-Location
}

Copy-Item (Join-Path $cargoTargetDir 'release\cbt.exe') $payloadDir
Copy-Item (Join-Path $repoRoot 'static\*') (Join-Path $payloadDir 'static') -Recurse -Force
Copy-Item $ollamaExecutable (Join-Path $payloadDir 'ollama\ollama.exe')

# Ship the CPU runtime and its notices; optional CUDA/ROCm/Vulkan runtimes add several GB.
Get-ChildItem $ollamaLibraries -File | Copy-Item -Destination (Join-Path $payloadDir 'ollama\lib\ollama') -Force
$modelCopy = Join-Path $payloadDir 'ollama\models'
robocopy $modelRoot $modelCopy /E /COPY:DAT /R:2 /W:2 /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) {
    throw "Gagal menyalin model Ollama (robocopy exit code $LASTEXITCODE)."
}

$manifest = Get-Content $modelManifest -Raw | ConvertFrom-Json
$licenseLayer = $manifest.layers | Where-Object { $_.mediaType -eq 'application/vnd.ollama.image.license' } | Select-Object -First 1
if (!$licenseLayer) {
    throw 'Berkas lisensi model tidak ditemukan di manifest Ollama.'
}
$licenseBlob = Join-Path (Join-Path $modelRoot 'blobs') ("sha256-" + ($licenseLayer.digest -replace '^sha256:', ''))
if (!(Test-Path $licenseBlob)) {
    throw "Berkas lisensi model tidak ditemukan: $licenseBlob"
}
Copy-Item $licenseBlob (Join-Path $payloadDir 'licenses\QWEN_RESEARCH_LICENSE.txt')

$ollamaLicense = @'
MIT License

Copyright (c) Ollama

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
'@
Set-Content -Path (Join-Path $payloadDir 'licenses\OLLAMA_LICENSE.txt') -Value $ollamaLicense -Encoding UTF8

$notice = @'
Third-party components bundled with CBT

Ollama
The Ollama executable and CPU runtime libraries are distributed with their
upstream license at licenses\OLLAMA_LICENSE.txt and third-party notices in
ollama\lib\ollama (including GO_LICENSE and component license files).

Qwen2.5 3B
Copyright (c) Alibaba Cloud. All Rights Reserved.
Licensed under the Qwen RESEARCH LICENSE AGREEMENT. A copy is provided at
licenses\QWEN_RESEARCH_LICENSE.txt. This license grants use and redistribution
for non-commercial purposes only; obtain a separate license from Alibaba Cloud
for commercial use.

The Qwen model is optional to the CBT application itself and runs locally
through the bundled Ollama runtime.
'@
Set-Content -Path (Join-Path $payloadDir 'THIRD_PARTY_NOTICES.txt') -Value $notice -Encoding UTF8

$readme = @'
CBT - quick start

1. Install CBT and launch it from the Start menu or Desktop.
2. Sign in with the initial account admin / admin123.
3. Change the initial password immediately in the supervisor profile.
4. CBT stores exams and its database in %LOCALAPPDATA%\CBT\data.
   Uninstalling CBT intentionally preserves this data.
5. AI written-answer grading uses the bundled local Ollama/Qwen model.
   Answers stay on this computer; AI scores are suggestions until approved
   or edited by a supervisor.
6. To let participants connect over the local network, allow CBT through
   Windows Firewall on private networks and share this computer's LAN address.

The bundled Qwen model is licensed for non-commercial purposes only.
Review THIRD_PARTY_NOTICES.txt before redistribution or use.
'@
Set-Content -Path (Join-Path $payloadDir 'README_INSTALL.txt') -Value $readme -Encoding UTF8

Push-Location (Join-Path $repoRoot 'installer')
try {
    & $innoCompiler 'CBT.iss'
    if ($LASTEXITCODE -ne 0) {
        throw 'Kompilasi installer Inno Setup gagal.'
    }
} finally {
    Pop-Location
}

Write-Output "Installer siap: $(Join-Path $distDir 'CBT-Setup-x64.exe')"
