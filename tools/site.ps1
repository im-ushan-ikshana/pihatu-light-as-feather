<#
.SYNOPSIS
    Brings up to date what the website takes from elsewhere: the engine, the installer, and its own
    address.

.DESCRIPTION
    The website is the folder web, just as it is. This puts into it:

    * assets\engine.js: the engine, compiled for browsers, for trying Pihatu on the front page
    * download: both installers of the current version from dist, with their sizes and checksums on
      the front page
    * everything that repeats what is on the pages, for search engines, answer engines and
      messengers: see pihatu-settings\tests\site.rs

    installer\build.ps1 runs this at the end.

.EXAMPLE
    tools\site.ps1 -Address https://pihatu.example -Repository https://github.com/someone/pihatu

    Once, when these are known or change. They are kept in pihatu-studio\Cargo.toml. Studio shows the
    repository, too, so build the installer again afterwards. With -RememberOnly, nothing else is done.
#>
param([uri] $Address, [uri] $Repository, [switch] $RememberOnly)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)

$manifest = "$PWD\pihatu-studio\Cargo.toml"
foreach ($setting in @(@('homepage', $Address), @('repository', $Repository))) {
    $name, $value = $setting
    if (-not $value) { continue }
    if ($value.Scheme -ne 'https' -or $value.Query -or $value.Fragment) { throw "$value should look like https://pihatu.example" }
    $text = [IO.File]::ReadAllText($manifest)
    $line = "(?m)^(# )?$name = `".*`""
    if ($text -notmatch $line) { throw "There is no line for $name in $manifest" }
    [IO.File]::WriteAllText($manifest, ($text -replace $line, "$name = `"$($value.AbsoluteUri.TrimEnd('/'))`""))
}
if ($RememberOnly) { return }

rustup target add wasm32-unknown-unknown
$env:CARGO_PROFILE_RELEASE_OPT_LEVEL = 's' # small, for once, rather than fast
try { cargo build --release --locked -p pihatu-ffi --lib --target wasm32-unknown-unknown }
finally { Remove-Item Env:\CARGO_PROFILE_RELEASE_OPT_LEVEL }
if ($LASTEXITCODE) { throw "The engine couldn't be compiled for browsers (exit code $LASTEXITCODE)" }

$folder = (Get-Location).Path
$engine = [IO.File]::ReadAllBytes("$folder\target\wasm32-unknown-unknown\release\pihatu_ffi.wasm")
$script = "// Pihatu's engine as WebAssembly, from pihatu-core and pihatu-ffi. Written by tools/site.ps1.`n" +
    "// In here rather than in a file of its own, so that the page also works straight from a folder.`n" +
    "const PIHATU_ENGINE = `"$([Convert]::ToBase64String($engine))`";`n"
[IO.File]::WriteAllText("$folder\web\assets\engine.js", $script)
Write-Host ('Engine: {0:N0} KB' -f ($engine.Length / 1KB))

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
# One version at a time. The others are where they have always been, with the releases.
New-Item web\download -ItemType Directory -Force | Out-Null
Get-ChildItem web\download -Filter 'Pihatu-*.msi' | Remove-Item

$page = "$folder\web\index.html"
$html = [IO.File]::ReadAllText($page)
# Both editions, and by which name the front page calls what it says about them.
foreach ($edition in @(@('Pihatu-', 'data'), @('Pihatu-Mini-', 'data-mini'))) {
    $prefix, $data = $edition
    $name = "$prefix$version-x64.msi"
    $msi = "dist\$name"
    if (-not (Test-Path $msi)) { throw "There is no $msi. Run installer\build.ps1, which also does all of this." }
    Copy-Item $msi web\download
    $size = ((Get-Item $msi).Length / 1e6).ToString('0.0', [Globalization.CultureInfo]::InvariantCulture)
    foreach ($change in @(
            @("download/$prefix\d[\d.]*-x64\.msi", "download/$name"),
            @("(?<=<span $data-size>)[^<]*", $size),
            @("(?<=<code $data-hash>)[^<]*", (Get-FileHash $msi).Hash))) {
        if ($html -notmatch $change[0]) { throw "Nothing on the front page looks like $($change[0])" }
        $html = $html -replace $change[0], $change[1]
    }
    Write-Host "Download: $name, $size MB"
}
$html = $html -replace '(?<=<span data-version>)[^<]*', $version
[IO.File]::WriteAllText($page, $html)

$env:PIHATU_BLESS = '1'
try { cargo test --quiet --locked -p pihatu-settings --test site } finally { Remove-Item Env:\PIHATU_BLESS }
if ($LASTEXITCODE) { throw 'The website is not in order; see above.' }

# Where to report a hole, for those who look for it in the usual place: https://securitytxt.org. It has
# to expire, so it is written anew with every version.
$source = Select-String -Path $manifest -Pattern '^repository = "(.+)"'
$site = Select-String -Path $manifest -Pattern '^homepage = "(.+)"'
if ($source -and $site) {
    New-Item web\.well-known -ItemType Directory -Force | Out-Null
    $source, $site = $source.Matches[0].Groups[1].Value, $site.Matches[0].Groups[1].Value
    $expires = (Get-Date).ToUniversalTime().AddMonths(11).ToString('yyyy-MM-ddT00:00:00Z')
    [IO.File]::WriteAllText("$folder\web\.well-known\security.txt", ("Contact: $source/security/advisories/new",
            "Expires: $expires", "Policy: $site/security.html", 'Preferred-Languages: en, si', "Canonical: $site/.well-known/security.txt", '') -join "`n")
}
if (-not $site) { Write-Host 'The website has no address yet. Give it one with -Address, or search engines and messengers get only half of it.' }
if (-not $source) { Write-Host 'The website does not link to the source, since it does not know where that is, or that is private. See -Repository.' }
