param([string]$Rustc = 'rustc')
$ErrorActionPreference = 'Stop'
$build = Join-Path $PSScriptRoot 'build'
New-Item -ItemType Directory -Force $build | Out-Null
$tools = Join-Path $build 'tools.zip'
& tar.exe -a -cf $tools -C (Join-Path $PSScriptRoot 'tools') .
if ($LASTEXITCODE) { throw 'Packing media tools failed.' }
Push-Location $build
try {
    & $Rustc --edition=2021 -C opt-level=2 -C strip=symbols -o worker.exe (Join-Path $PSScriptRoot 'src/worker.rs')
    if ($LASTEXITCODE) { throw 'Rust worker build failed.' }
    $fw = Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
    $arguments = @(
        '/nologo', '/target:winexe', '/platform:x64', '/optimize+', '/out:ytmp.exe',
        "/win32icon:$PSScriptRoot/src/logo.ico", "/resource:$PSScriptRoot/src/ui.xaml,ui.xaml",
        "/resource:$PSScriptRoot/src/logo.ico,logo.ico", '/resource:worker.exe,worker.exe',
        "/resource:$tools,tools.zip", "/r:$fw/WPF/PresentationFramework.dll",
        "/r:$fw/WPF/PresentationCore.dll", "/r:$fw/WPF/WindowsBase.dll",
        '/r:System.Web.dll', '/r:System.Xaml.dll', '/r:System.IO.Compression.dll',
        '/r:System.IO.Compression.FileSystem.dll', (Join-Path $PSScriptRoot 'src/ui.cs')
    )
    & "$fw/csc.exe" @arguments
    if ($LASTEXITCODE) { throw 'Desktop build failed.' }
    Write-Output (Join-Path $build 'ytmp.exe')
} finally { Pop-Location }

