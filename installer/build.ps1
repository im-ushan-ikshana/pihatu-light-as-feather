<#
.SYNOPSIS
    Builds everything and packs it into dist: Pihatu-<version>-x64.msi, Pihatu-Mini-<version>-x64.msi,
    which is the same without Studio, and SHA256SUMS.txt

.DESCRIPTION
    Needs Rust, the Visual Studio build tools with a Windows SDK, and the .NET SDK (6 or later).
    Does not need administrator rights. The first time takes several minutes.
#>
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
Set-Location $root

function Step([string] $what, [scriptblock] $work) {
    Write-Host "== $what"
    & $work
    if ($LASTEXITCODE) { throw "That didn't work: $what (exit code $LASTEXITCODE)" }
}
function Get-Version([string] $manifest) {
    $match = Select-String -Path $manifest -Pattern '^version = "(\d+\.\d+\.\d+)"' | Select-Object -First 1
    if (-not $match) { throw "No version of the form 1.2.3 in $manifest" }
    $match.Matches[0].Groups[1].Value
}

$version = Get-Version 'Cargo.toml'
$studio = Get-Version 'pihatu-studio\Cargo.toml'
if ($version -ne $studio) { throw "Pihatu is at $version, but Studio at $studio. They ship together, so make them the same." }

Step 'Keyboard and tray app' { cargo build --release --locked -p pihatu-win }
Step 'Keyboard for 32-bit applications' {
    rustup target add i686-pc-windows-msvc
    cargo build --release --locked -p pihatu-win --lib --target i686-pc-windows-msvc
}
Step 'Studio' {
    Push-Location pihatu-studio
    try { cargo build --release --locked } finally { Pop-Location }
}

# Each edition is a folder of files that becomes an MSI. Mini is the same without Studio.
$editions = @(
    @{ Edition = 'Full'; Name = 'Pihatu'; File = "Pihatu-$version-x64" }
    @{ Edition = 'Mini'; Name = 'Pihatu Mini'; File = "Pihatu-Mini-$version-x64" }
)
New-Item dist -ItemType Directory -Force | Out-Null
$sums = foreach ($one in $editions) {
    $name, $mini = $one.Name, ($one.Edition -eq 'Mini')
    $files = "$root\target\installer\$($one.Edition)"
    if (Test-Path $files) { Remove-Item $files -Recurse }
    New-Item "$files\x86" -ItemType Directory | Out-Null
    Copy-Item 'target\release\pihatu.dll', 'target\release\pihatu-tray.exe' $files
    if (-not $mini) { Copy-Item 'pihatu-studio\target\release\pihatu-studio.exe' $files }
    Copy-Item 'target\i686-pc-windows-msvc\release\pihatu.dll' "$files\x86"
    Copy-Item 'LICENSE' "$files\LICENSE.txt"
    Copy-Item 'TERMS.md' "$files\TERMS.txt"
    Copy-Item 'PRIVACY.md' "$files\PRIVACY.txt"
    Step "Licences of third-party code in $name" { & "$PSScriptRoot\notices.ps1" -OutFile "$files\THIRD-PARTY-NOTICES.txt" -Mini:$mini } | Out-Host

    Step "MSI of $name" {
        dotnet build installer\Pihatu.wixproj --nologo -v quiet -c Release -o "target\installer\out\$($one.Edition)" `
            "-p:PihatuVersion=$version" "-p:PihatuFiles=$files" "-p:PihatuEdition=$($one.Edition)" "-p:PihatuName=$name" `
            "-p:PihatuFile=$($one.File)" "-p:BaseIntermediateOutputPath=$root\target\installer\obj\$($one.Edition)\"
    } | Out-Host
    $msi = "dist\$($one.File).msi"
    Copy-Item "target\installer\out\$($one.Edition)\en-US\$($one.File).msi" $msi # by language, of which there is one
    Write-Host ('== {0}: {1:N1} MB' -f $msi, ((Get-Item $msi).Length / 1e6))
    # The way sha256sum writes it, and can check it.
    '{0}  {1}' -f (Get-FileHash $msi).Hash.ToLowerInvariant(), "$($one.File).msi"
}
[IO.File]::WriteAllText("$root\dist\SHA256SUMS.txt", ($sums -join "`n") + "`n")

Step 'Website' { & "$root\tools\site.ps1" }

Write-Host '== SHA-256'
$sums | Write-Host
