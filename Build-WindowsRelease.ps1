#Requires -Version 5.1

$ErrorActionPreference = 'Stop'
$projectDir = $PSScriptRoot
$frontendDir = Join-Path $projectDir 'frontend'
$cargoManifest = Join-Path $frontendDir 'Cargo.toml'
$targetDir = Join-Path $frontendDir 'target'
$resourceDir = Join-Path $projectDir 'backend/src/main/resources/desktop-downloads'
$cargo = (Get-Command cargo.exe -CommandType Application -ErrorAction Stop).Source
$maven = (Get-Command mvn.cmd -CommandType Application -ErrorAction Stop).Source

# Resolve the pinned Rust toolchain from this checkout even when the caller
# runs this script from a different working directory.
$versionLine = Select-String -LiteralPath (Join-Path $projectDir 'rust-toolchain.toml') -Pattern '^channel\s*=\s*"([^"]+)"'
$toolchain = '+' + $versionLine.Matches[0].Groups[1].Value

$builds = @(
    @{ Target = 'x86_64-pc-windows-msvc'; Filename = 'windows-x64.exe' }
    @{ Target = 'aarch64-pc-windows-msvc'; Filename = 'windows-arm64.exe' }
)

foreach ($build in $builds) {
    & $cargo $toolchain build --release --locked --manifest-path $cargoManifest --target $build.Target --target-dir $targetDir
    if ($LASTEXITCODE -ne 0) { throw "Cargo build failed for $($build.Target)." }
    $binary = Get-Item -LiteralPath (Join-Path $targetDir "$($build.Target)/release/rmvconflicts.exe")
    if ($binary.Length -eq 0) { throw "Cargo produced an empty binary for $($build.Target)." }
    $build.BinaryPath = $binary.FullName
}

[void][IO.Directory]::CreateDirectory($resourceDir)
foreach ($build in $builds) {
    Copy-Item -LiteralPath $build.BinaryPath -Destination (Join-Path $resourceDir $build.Filename)
}

$pom = Join-Path $projectDir 'pom.xml'
& $maven --file $pom --projects backend '-Dtest=DesktopDownloadControllerTests' package
if ($LASTEXITCODE -ne 0) { throw 'Maven could not package the backend and desktop downloads.' }

$backendPom = [xml][IO.File]::ReadAllText((Join-Path $projectDir 'backend/pom.xml'))
$jarName = "$($backendPom.project.artifactId)-$($backendPom.project.parent.version).jar"
$jarPath = Join-Path $projectDir "backend/target/$jarName"
Add-Type -AssemblyName System.IO.Compression.FileSystem
$jar = [IO.Compression.ZipFile]::OpenRead($jarPath)
try {
    foreach ($build in $builds) {
        $entry = $jar.GetEntry("BOOT-INF/classes/desktop-downloads/$($build.Filename)")
        if ($null -eq $entry) { throw "The packaged JAR is missing $($build.Filename)." }
        $stream = $entry.Open()
        try {
            $packedHash = (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash
        } finally {
            $stream.Dispose()
        }
        if ($packedHash -ne (Get-FileHash -LiteralPath $build.BinaryPath -Algorithm SHA256).Hash) {
            throw "The packaged $($build.Filename) differs from the Cargo release build."
        }
    }
} finally {
    $jar.Dispose()
}

Write-Output "Release JAR with both Windows downloads: $jarPath"
