<#
.SYNOPSIS
    Writes the licences of all third-party code in Pihatu's programs to one file, which has to go
    wherever the programs go. With -Mini, only of those that Pihatu Mini consists of.
#>
param([Parameter(Mandatory)] [string] $OutFile, [switch] $Mini)
$ErrorActionPreference = 'Stop'
$target = 'x86_64-pc-windows-msvc'
$root = Split-Path $PSScriptRoot

# Every crate that ends up in one of the programs: what they depend on, and what that depends on,
# but not what is only needed for building or testing.
$packages = @{}
$manifests = @("$root\Cargo.toml")
if (-not $Mini) { $manifests += "$root\pihatu-studio\Cargo.toml" }
foreach ($manifest in $manifests) {
    $json = cargo metadata --format-version 1 --locked --filter-platform $target --manifest-path $manifest
    if ($LASTEXITCODE -ne 0) { throw "cargo metadata failed for $manifest" }
    $metadata = $json | ConvertFrom-Json
    $byId = @{}; foreach ($package in $metadata.packages) { $byId[$package.id] = $package }
    $nodes = @{}; foreach ($node in $metadata.resolve.nodes) { $nodes[$node.id] = $node }
    $seen = @{}
    $queue = [Collections.Generic.Queue[string]]::new()
    foreach ($member in $metadata.workspace_members) { $queue.Enqueue($member) }
    while ($queue.Count) {
        $id = $queue.Dequeue()
        if ($seen[$id]) { continue }
        $seen[$id] = $true
        if ($byId[$id].source) { $packages["$($byId[$id].name) $($byId[$id].version)"] = $byId[$id] }
        foreach ($dependency in $nodes[$id].deps) {
            if ($dependency.dep_kinds | Where-Object { $null -eq $_.kind }) { $queue.Enqueue($dependency.pkg) }
        }
    }
}

# Many crates share the same text to the letter, so each text is listed once.
$texts = [ordered]@{}
$without = @()
foreach ($name in $packages.Keys | Sort-Object) {
    $folder = Split-Path $packages[$name].manifest_path
    $files = Get-ChildItem $folder -File | Where-Object Name -Match '^(licen[sc]e|copying|notice|copyright|unlicense)' | Sort-Object Name
    if (-not $files) { $without += $name }
    foreach ($file in $files) {
        $text = ([IO.File]::ReadAllText($file.FullName) -replace "`r`n?", "`n").Trim()
        if (-not $texts.Contains($text)) { $texts[$text] = @() }
        $texts[$text] += $name
    }
}

$line = '=' * 80
$out = [Text.StringBuilder]::new()
[void] $out.AppendLine("Pihatu is under the MIT licence; see LICENSE.txt. Its programs contain the third-party code`nlisted here, and parts of the Rust standard library (MIT OR Apache-2.0,`nhttps://github.com/rust-lang/rust).`n")
foreach ($name in $packages.Keys | Sort-Object) {
    $package = $packages[$name]
    $license = if ($package.license) { $package.license } else { 'see its licence text' }
    [void] $out.AppendLine("$name`n    $license`n    $($package.repository)")
}
if ($without) {
    [void] $out.AppendLine("`nThese come without a licence text of their own. The licences named above apply; their texts are`namong those below: $($without -join ', ').")
}
foreach ($text in $texts.Keys) {
    [void] $out.AppendLine("`n$line`n$($texts[$text] -join ', ')`n$line`n`n$text")
}
[IO.File]::WriteAllText($OutFile, ($out.ToString() -replace "`r`n?", "`n" -replace "`n", "`r`n"), [Text.UTF8Encoding]::new($true))
"  $($packages.Count) crates, $($texts.Count) different texts, $($without.Count) without one"
