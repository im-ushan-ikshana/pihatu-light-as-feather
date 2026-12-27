<div align="center">

<img src="assets/pihatu.svg" width="112" alt="Pihatu logo">

# Pihatu · පිහාටු

**Type Sinhala the way it sounds, in any Windows app.**<br>
`oyaata kohomadha` → **ඔයාට කොහොමද**

[![License: MIT](https://img.shields.io/badge/license-MIT-2ea043)](LICENSE)
[![Windows 10 and 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4)](#installation)
[![Network: none](https://img.shields.io/badge/network-none-2ea043)](#privacy-and-security)
[![Telemetry: none](https://img.shields.io/badge/telemetry-none-2ea043)](#privacy-and-security)
[![Contributions welcome](https://img.shields.io/badge/contributions-welcome-99184a)](CONTRIBUTING.md)

[![Rust](https://img.shields.io/badge/Rust-1.88%2B-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Text Services Framework](https://img.shields.io/badge/Windows-Text%20Services%20Framework-0078d4)](https://learn.microsoft.com/windows/win32/tsf/text-services-framework)
[![GPUI](https://img.shields.io/badge/GPUI-0.3-18181b?logo=zedindustries&logoColor=white)](https://gpui.rs)
[![WiX Toolset](https://img.shields.io/badge/WiX%205-MSI-512bd4?logo=dotnet&logoColor=white)](https://wixtoolset.org)
[![HTML](https://img.shields.io/badge/HTML-no%20scripts-e34f26?logo=html5&logoColor=white)](assets/guide.html)
[![Unicode](https://img.shields.io/badge/Unicode-U%2B0D80%E2%80%930DFF-5b21b6?logo=unicode&logoColor=white)](https://www.unicode.org/charts/PDF/U0D80.pdf)

[**Download**](https://im-ushan-ikshana.github.io/pihatu-light-as-feather/#download) ·
[**Website**](https://im-ushan-ikshana.github.io/pihatu-light-as-feather/) ·
[**Online editor**](https://im-ushan-ikshana.github.io/pihatu-light-as-feather/editor.html) ·
[**Typing guide**](https://im-ushan-ikshana.github.io/pihatu-light-as-feather/guide.html) ·
[**Report an issue**](../../issues/new/choose) ·
[**Contributing**](CONTRIBUTING.md) ·
[**Contact**](mailto:ushan.ikshana.here@gmail.com) ·
[**Changelog**](CHANGELOG.md)

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/studio-practice.png">
  <img src="assets/screenshots/studio-practice-light.png" width="860" alt="Pihatu Studio converting Singlish input to Sinhala">
</picture>

</div>

Pihatu (පිහාටු, "feather") is a phonetic Sinhala keyboard for Windows. You type Singlish, which is Sinhala written in
Latin letters, and Pihatu produces Unicode Sinhala in any application. It works entirely offline and never stores what
you type.

- **Phonetic input.** `t` is ට, `th` is ත, `d` is ඩ and `dh` is ද. There is no new layout to learn.
- **Correct Unicode.** Rakaransaya, yansaya, repaya, conjuncts and prenasalised letters are composed automatically.
- **Private.** No network access, no telemetry and no typing history. Password fields are excluded.
- **Lightweight.** The keyboard is a 360 KB library that uses about 50 KB of memory per application and has no
  background process.

## Table of contents

- [Installation](#installation)
  - [Editions](#editions)
  - [Updating and uninstalling](#updating-and-uninstalling)
  - [Troubleshooting](#troubleshooting)
- [Typing](#typing)
  - [Letters](#letters)
  - [Conjuncts](#conjuncts)
- [Components](#components)
- [Architecture](#architecture)
  - [Crates](#crates)
  - [Input processing](#input-processing)
  - [Process lifecycle](#process-lifecycle)
  - [Studio sandbox](#studio-sandbox)
- [Performance and size](#performance-and-size)
- [Privacy and security](#privacy-and-security)
  - [Protection against malicious input](#protection-against-malicious-input)
- [Error handling](#error-handling)
- [Building from source](#building-from-source)
  - [Linux](#linux)
- [Testing](#testing)
- [Project status](#project-status)
- [Contributing](#contributing)
- [Legal](#legal)
- [Acknowledgements](#acknowledgements)

## Installation

**Requirements:** Windows 10 or 11, 64-bit (x64).

1. Download the installer from the [website](https://im-ushan-ikshana.github.io/pihatu-light-as-feather/#download).
2. Run it, choose **Next**, then **Install**, and confirm the Windows permission prompt.
3. Press <kbd>Win</kbd> + <kbd>Space</kbd>, select Pihatu, and start typing.

> [!NOTE]
> The installer is not code-signed yet, so Windows may show an "unknown publisher" warning. The website lists the
> SHA-256 checksum of each file. Applications that were already open may need to be restarted.

### Editions

| | **Pihatu** | **Pihatu Mini** |
| --- | :---: | :---: |
| Keyboard (64-bit and 32-bit applications) | ✓ | ✓ |
| Tray icon with quick settings and typing guide | ✓ | ✓ |
| Pihatu Studio: practice, key map, settings | ✓ | – |
| Download size | 5.3 MB | 1.1 MB |
| Installed size | 15.8 MB | 1.2 MB |

Typing is identical in both editions. Installing one replaces the other and keeps your settings.

### Updating and uninstalling

| Task | How |
| --- | --- |
| Update | Run the newer installer. Your settings are kept. Open applications use the new version after they have been restarted |
| Uninstall | **Settings → Apps → Installed apps → Pihatu**. This also removes your settings and the desktop shortcut. If Windows lists applications that are using the keyboard, choose **Ignore** |
| Silent installation | `msiexec /i Pihatu-<version>-x64.msi /qn` from an elevated prompt. Running applications are not closed |
| Additional Windows users | The keyboard is installed for all users. Each user enables it in Studio under **Settings**, or in Pihatu Mini through the tray icon |

### Troubleshooting

The [troubleshooting guide](https://im-ushan-ikshana.github.io/pihatu-light-as-feather/troubleshooting.html) shows each step with pictures.

| Problem | Solution |
| --- | --- |
| Keys type the wrong letters, or only a sign | The Sinhala keyboard of Windows is selected. Press <kbd>Win</kbd> + <kbd>Space</kbd> and choose Pihatu |
| Pihatu is not listed under <kbd>Win</kbd> + <kbd>Space</kbd> | In Studio, open **Settings** and choose **Switch on**. In Pihatu Mini, open the tray menu and choose **Switch on or repair the keyboard** |
| Sinhala is listed twice, or punctuation keys type letters | In Studio, open **Settings** and choose **Repair**. In Pihatu Mini, use the same tray menu entry as above |
| Pihatu does not work in an application that was already open | Restart the application |

For anything else, see [SUPPORT.md](SUPPORT.md).

## Typing

Letters are typed by sound. A plain `t` or `d` is the retroflex ට or ඩ, and adding `h` gives the dental ත or ද. Capital
letters select a related letter, such as `n` for න and `N` for ණ. Caps Lock is ignored.

| You type | You get | | You type | You get |
| --- | --- | --- | --- | --- |
| `mata` | මට | | `kohomadha` | කොහොමද |
| `katha` | කත | | `shrii laxkaa` | ශ්‍රී ලංකා |
| `ammaa` | අම්මා | | `gnaanaya` | ඥානය |

The [typing guide](https://im-ushan-ikshana.github.io/pihatu-light-as-feather/guide.html) lists every letter. It is also
available offline from the tray icon and from Studio. To type without installing anything, use the
[online editor](https://im-ushan-ikshana.github.io/pihatu-light-as-feather/editor.html).

### Letters

| Group | Keys |
| --- | --- |
| Vowels | `a` අ · `aa` ආ · `A` `ae` ඇ · `AA` `Aa` `aee` ඈ · `i` ඉ · `ii` `ee` `I` ඊ · `u` උ · `uu` `oo` `U` ඌ · `e` එ · `E` `ea` ඒ · `ai` ඓ · `o` ඔ · `O` `oe` ඕ · `au` ඖ · `R` `Ru` ඍ · `RR` `Ruu` ඎ |
| Retroflex | `t` ට · `T` ඨ · `d` ඩ · `D` ඪ · `N` ණ |
| Dental | `th` ත · `Th` `TH` ථ · `dh` ද · `Dh` `DH` ධ · `n` න |
| Velar | `k` ක · `kh` ඛ · `g` ග · `gh` ඝ · `X` ඞ |
| Palatal | `c` `ch` `C` ච · `Ch` `chh` ඡ · `j` ජ · `jh` ඣ · `kn` ඤ · `gn` ඥ |
| Labial | `p` ප · `ph` ඵ · `b` බ · `bh` භ · `m` ම · `f` ෆ |
| Others | `y` ය · `r` ර · `l` ල · `L` ළ · `v` `w` ව · `sh` ශ · `S` `Sh` `SH` ෂ · `s` ස · `h` හ |
| Prenasalised | `ng` `ndg` ඟ · `nj` ඦ · `nd` `Nd` ඬ · `ndh` ඳ · `mb` `B` ඹ |
| Signs | `x` ං · `H` ඃ · `Q` ෴ |

<details>
<summary>Key map in Pihatu Studio</summary>
<br>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/studio-key-map.png">
  <img src="assets/screenshots/studio-key-map-light.png" width="860" alt="Key map in Pihatu Studio, listing every letter and its keys">
</picture>
</details>

### Conjuncts

| Form | Rule | Example |
| --- | --- | --- |
| Rakaransaya | `r` after a consonant | `kra` ක්‍ර |
| Yansaya | `y` after a consonant | `kya` ක්‍ය |
| Repaya | `r` before a consonant. The modern spelling කර්ම is available as a setting | `karma` කර්‍ම |
| Conjunct letters | Composed automatically | `ksha` ක්‍ෂ · `thva` ත්‍ව · `dhva` ද්‍ව |
| Prenasalised letters | Composed automatically, unless another consonant follows | `kandha` කඳ · `chandhra` චන්ද්‍ර · `ingreesi` ඉංග්‍රීසි |
| Separate letters | Insert `q` to prevent two letters from combining | `kanqdha` කන්ද · `agqni` අග්නි |

## Components

| Component | File | Purpose |
| --- | --- | --- |
| Keyboard | `pihatu.dll` | Text service that converts input inside the active application. Installed in 64-bit and 32-bit versions |
| Tray app | `pihatu-tray.exe` | Optional notification area icon with quick settings. Does not start with Windows unless enabled |
| Pihatu Studio | `pihatu-studio.exe` | Practice area, key map and settings. Runs only while it is open |
| Typing guide | `guide.html` | Printable reference of all letters. Embedded in the tray app and in Studio |

## Architecture

All knowledge of the Sinhala script is in a single crate, `pihatu-core`. The keyboard, Studio, the typing guide and the
website use the same engine and therefore always produce the same result.

```mermaid
flowchart LR
    user(["User"])
    subgraph app["Any application"]
        dll["<b>pihatu.dll</b><br/>keyboard"]
    end
    windows["<b>Windows</b><br/>Text Services Framework"]
    tray["<b>pihatu-tray.exe</b><br/>tray app"]
    studio["<b>pihatu-studio.exe</b><br/>Studio (sandboxed)"]
    registry[("Settings<br/>(registry)")]
    guide["<b>Typing guide</b><br/>(browser)"]

    user -->|keys| windows
    windows <-->|"keys / Sinhala text"| dll
    user -->|menu| tray
    tray -->|opens| studio
    tray -->|opens| guide
    studio -->|opens| guide
    tray --> registry
    studio --> registry
    registry -.->|"read on focus"| dll
```

### Crates

```mermaid
flowchart TB
    subgraph portable["Any platform"]
        core["<b>pihatu-core</b><br/>engine<br/><i>no_std, no unsafe, no allocation</i>"]
        ffi["<b>pihatu-ffi</b><br/>C interface"]
    end
    subgraph win["Windows"]
        settings["<b>pihatu-settings</b><br/>settings and Windows integration"]
        pwin["<b>pihatu-win</b><br/>text service and tray app"]
        subgraph own["Separate workspace"]
            pstudio["<b>pihatu-studio</b>"]
            gpui["GPUI<br/><i>about 250 crates</i>"]
        end
        msi["<b>installer</b><br/>Pihatu and Pihatu Mini"]
    end
    adapters["<b>pihatu-linux</b><br/>IBus engine, Fcitx5 addon<br/><i>experimental</i>"]
    core --> ffi --> adapters
    core --> settings
    core --> pwin
    core --> pstudio
    settings --> pwin
    settings --> pstudio
    gpui --> pstudio
    pwin --> msi
    pstudio --> msi
```

| Crate | Description | Third-party crates |
| --- | --- | ---: |
| [`pihatu-core`](pihatu-core) | Transliteration engine: `no_std`, no allocation, no `unsafe` | 1 |
| [`pihatu-ffi`](pihatu-ffi) | C ABI for the engine, with a generated header | 1 |
| [`pihatu-win`](pihatu-win) | Windows text service (TSF) and tray app | 19 |
| [`pihatu-settings`](pihatu-settings) | User settings and Windows integration, shared by all Windows programs | |
| [`pihatu-studio`](pihatu-studio) | Studio, built with GPUI. A separate workspace, so that its dependencies cannot reach the keyboard | 259 |
| [`pihatu-linux`](pihatu-linux) | IBus engine and Fcitx5 addon (experimental) | |

<details>
<summary><b>Repository layout</b></summary>

```text
.github/workflows/     build and website deployment
assets/                icon, typing guide, screenshots
installer/             WiX sources and build script for both installers
pihatu-core/           engine: key map, composition, state machine
pihatu-ffi/            C interface and generated header
pihatu-linux/          IBus engine, Fcitx5 addon
pihatu-settings/       settings, keyboard registration per user, legal texts
pihatu-studio/         Studio: sandbox, protocol, user interface
pihatu-win/            text service and tray app
tools/                 website build script, image renderer
web/                   website
```

</details>

### Input processing

```mermaid
sequenceDiagram
    actor User
    participant App as Application
    participant TSF as Windows (TSF)
    participant P as pihatu.dll
    participant E as Engine
    User->>App: presses K
    App->>TSF: key K
    TSF->>P: OnTestKeyDown
    P->>P: password field or shortcut?
    P-->>TSF: handled
    TSF->>P: OnKeyDown
    P->>E: process key "k"
    E->>E: recompose the word
    E-->>P: ක්
    P->>App: update the composition
    App-->>User: ක්
```

The engine stores the **keys** of the current word (up to 32) and recomposes the complete word after every key press.
There is no incremental patching, so Backspace and corrections need no special handling:

| Key | Buffer | Output | Explanation |
| --- | --- | --- | --- |
| <kbd>k</kbd> | `k` | ක් | A consonant without a vowel carries an al-lakuna |
| <kbd>r</kbd> | `kr` | ක්‍ර් | Conjunct, joined with a zero-width joiner |
| <kbd>i</kbd> <kbd>i</kbd> | `krii` | ක්‍රී | The vowel sign replaces the al-lakuna |
| <kbd>Backspace</kbd> | `kri` | ක්‍රි | The last key is removed and the word is recomposed |
| <kbd>Space</kbd> | – | ක්‍රි | The word is committed and the buffer is erased |

```mermaid
stateDiagram-v2
    direction LR
    [*] --> Idle
    Idle --> Composing: letter
    Composing --> Composing: letter or Backspace
    Composing --> Idle: Backspace on the last remaining key
    Composing --> Committed: Space, Enter, punctuation,<br/>navigation, click, focus change
    Committed --> Idle: buffer erased
    note right of Composing: The word is shown underlined
```

1. **Tokenisation.** A trie, generated at compile time, finds the longest matching key sequence (`aa` before `a`).
2. **Composition.** Tokens are combined into well-formed Unicode in logical order.
3. **Commit.** The word is a TSF composition, shown underlined in the document until it is finished. No key strokes are
   simulated.

Words longer than 32 keys are committed up to the last syllable, so the buffer cannot grow without bound.

<details>
<summary><b>Digits and punctuation</b></summary>
<br>

Digits and punctuation end the current word and are handled by the keyboard layout that Windows keeps beneath the input
method. If that is the Windows Sinhala layout, some punctuation keys would produce letters. Pihatu detects this and
inserts the character printed on the key.

</details>

### Process lifecycle

| Event | Behaviour |
| --- | --- |
| Installation | Files are copied to `C:\Program Files\Pihatu` and the text service is registered. Failed installations are rolled back |
| Sign-in | Nothing starts, unless the tray icon is enabled |
| Switching to Pihatu | Windows loads `pihatu.dll` into the active application |
| Typing | Handled within the application's process. No other process is involved |
| Switching applications | The current word is committed and the buffer is erased |
| Opening Studio | A helper process and a sandboxed window process start |
| Closing Studio | Both processes exit and the sandbox profile is deleted |

Settings are stored in `HKEY_CURRENT_USER\Software\Pihatu` and read when a text field receives focus.

### Studio sandbox

Studio separates its user interface, which includes a large number of third-party dependencies, from everything that
needs access to the system:

```mermaid
flowchart LR
    user(["User"]) -->|opens Studio| helper
    subgraph outside["User account"]
        helper["<b>Helper</b><br/>no window"]
        reg[("Settings, startup,<br/>shortcut, typing guide")]
    end
    subgraph sandbox["AppContainer without capabilities"]
        window["<b>Window</b><br/>user interface (GPUI)"]
    end
    net(["Network"])
    files(["Files, registry,<br/>other programs"])
    helper -->|starts and monitors| window
    window -->|"1-byte request"| helper
    helper -->|"state or error"| window
    helper --> reg
    window -. blocked .-x net
    window -. blocked .-x files
```

- The **window process** runs in an AppContainer without capabilities. Windows denies it access to the network, the file
  system and the registry. A job object prevents it from starting other processes.
- The **helper process** performs the few privileged operations. Requests consist of a single byte from a fixed list of
  nine. Any other input closes the connection.
- If the sandbox cannot be created, Studio reports the reason and does not start.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/studio-status.png">
  <img src="assets/screenshots/studio-status-light.png" width="860" alt="Status panel in Studio: network blocked, running in a sandbox, keyboard installed">
</picture>

The interface supports light and dark mode, reduced motion, keyboard navigation and screen readers.

## Performance and size

| Component | On disk | Private memory | Threads | Idle CPU |
| --- | ---: | ---: | ---: | ---: |
| Keyboard, per application | 0.36 MB | 0.05 MB | 0 | none |
| Tray app | 0.46 MB | 3.6 MB | 1 | none |
| Studio, window | 14.1 MB | 75 MB | 26 | about 1 % of one core |
| Studio, helper | *(same file)* | 4.5 MB | 1 | none |

<sub>Release builds, measured on one Windows 11 computer in December 2026.</sub>

- **Latency:** about 45 ns per key for typical words and 0.7 µs in the worst case.
- **Engine state:** 640 bytes, fixed size, no heap allocation.
- **While typing:** no file, registry or network access.
- **Dependencies:** the C++ runtime is linked statically. Nothing needs to be installed separately.

About 90 % of the installed size is Studio, which uses GPU rendering through [GPUI](https://gpui.rs):

```mermaid
pie showData
    title Studio executable by content (MB)
    "GPUI (layout, Direct3D)" : 2.9
    "Image decoders (GPUI dependency)" : 2.9
    "Tables and constants" : 1.8
    "SVG rendering" : 1.2
    "Text shaping" : 1.1
    "Regular expressions" : 0.9
    "Accessibility" : 0.3
    "Studio" : 0.5
    "Other" : 1.9
```

Windows loads only the parts of a program that are used, so the size of Studio does not affect the memory use or speed
of the keyboard. [Pihatu Mini](#editions) leaves Studio out.

## Privacy and security

- **No network access.** There are no update checks, telemetry, crash reports or accounts. An automated test keeps
  networking crates out of the keyboard, and Windows blocks network access for Studio.
- **No typing history.** What you type is never logged or written to disk. Only settings are stored.
- **Buffers are erased** after every commit, reset, focus change and exit.
- **Password fields are excluded**, as are fields that disable input methods and the secure desktop (UAC and sign-in).
- **No administrator rights** are needed at run time, only to install, update and uninstall.
- **Input is treated as untrusted.** See [below](#protection-against-malicious-input).
- **`unsafe` code** is limited to the COM, Win32 and C interfaces, and every use is documented.

> [!WARNING]
> Pihatu cannot recognise a password field if the application does not mark it as one. Text that has been passed to an
> application or to Windows is outside Pihatu's control.

### Protection against malicious input

| Input | Handling |
| --- | --- |
| Key presses | The engine accepts only the letters `A` to `Z` and `a` to `z`. All output comes from fixed tables: Sinhala letters, the zero-width joiner, and Latin letters without a Sinhala equivalent |
| Emoji and other Unicode characters | Complete the current word and are passed to the application unchanged. Pihatu does not process them |
| Length | All buffers have a fixed size. A word is limited to 32 keys |
| Text in Studio, the typing demo and the online editor | Invisible characters are removed: control characters, bidirectional overrides ("Trojan Source"), zero-width characters, tag characters and excessive combining marks |
| Text on the website | Inserted as text, never as HTML. A content security policy blocks inline scripts and all other origins |
| Messages between the processes of Studio | Requests are one byte from a fixed list. Replies are limited in length and must be valid UTF-8 |

The tests feed every Unicode character and 300,000 random key events to the engine and check its output. Characters that
merely look alike, such as Latin and Cyrillic letters, are not filtered.

Please report vulnerabilities by email to [ushan.ikshana.here@gmail.com](mailto:ushan.ikshana.here@gmail.com), as described in [SECURITY.md](SECURITY.md).

## Error handling

| Situation | Behaviour |
| --- | --- |
| Internal error in the keyboard | Contained within the text service. The key is passed to the application unchanged |
| The application rejects a text change | The word is committed as it is, and the key is passed on |
| A setting cannot be saved | Studio shows the cause and offers to retry. Controls always show the actual state |
| A program file is missing | The error message names the file and its expected location |
| The Studio window crashes | The helper reports it. The keyboard is not affected |

## Building from source

**Prerequisites:** [Rust](https://rustup.rs) 1.88 or later, Visual Studio Build Tools with a Windows SDK, and the
[.NET SDK](https://dotnet.microsoft.com/download) 6 or later. Administrator rights are not required.

```powershell
powershell -ExecutionPolicy Bypass -File installer\build.ps1
```

The script creates both installers and `SHA256SUMS.txt` in `dist`. [WiX](https://wixtoolset.org) is restored from NuGet
automatically.

```mermaid
flowchart LR
    src["Source code"] --> x64["Keyboard and tray app<br/>(64-bit)"]
    src --> x86["Keyboard<br/>(32-bit)"]
    src --> st["Studio"]
    lock["Lockfiles"] --> notices["Third-party<br/>notices"]
    x64 & x86 & st & notices --> wix["WiX"]
    wix --> ice{"MSI validation"}
    ice -->|passed| msi["Pihatu, Pihatu Mini,<br/>SHA256SUMS.txt"]
    ice -->|failed| stop["Build error"]
```

To build individual components:

```powershell
cargo build --release -p pihatu-win                  # keyboard and tray app
cd pihatu-studio; cargo build --release; cd ..       # Studio
```

Releases are built by [GitHub Actions](.github/workflows/build.yml) from version tags on `master`. See
[CONTRIBUTING.md](CONTRIBUTING.md#release-process) for the release process.

### Linux

Support for Linux is experimental. The IBus engine and the Fcitx5 addon compile but have not been tested, and no
packages are available.

<details>
<summary><b>IBus</b></summary>
<br>

Requires the libibus development files (`libibus-1.0-dev` on Debian).

```sh
cargo build --release -p pihatu-linux --features ibus
sudo install -D target/release/ibus-engine-pihatu /usr/libexec/ibus-engine-pihatu
sudo install -Dm644 pihatu-linux/ibus/pihatu.xml /usr/share/ibus/component/pihatu.xml
sudo install -Dm644 assets/pihatu.svg /usr/share/icons/hicolor/scalable/apps/pihatu.svg
ibus restart
```

</details>

<details>
<summary><b>Fcitx5</b></summary>
<br>

Requires CMake and the Fcitx5 development files (`libfcitx5core-dev` on Debian).

```sh
cargo build --release -p pihatu-ffi
cmake -S pihatu-linux/fcitx5 -B build -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX=/usr
cmake --build build && sudo cmake --install build
fcitx5 -rd
```

</details>

## Testing

```sh
cargo test --workspace                 # all crates except Studio
cd pihatu-studio && cargo test         # Studio (Windows only)
```

The test suite covers, among other things:

- well-formed Unicode output for every sequence of up to three letters
- Backspace after every key of a word
- erasure of buffers in memory
- the text service running against the Windows Text Services Framework, including password fields
- attempts to escape the Studio sandbox through the network, files, the registry and other processes
- hostile input: every Unicode character, random key events, and texts with hidden characters
- consistency of the key map, the typing guide, the website and all examples with the engine

## Project status

Current version: **0.1.7** ([changelog](CHANGELOG.md))

- [x] Keyboard for 64-bit and 32-bit Windows applications
- [x] Pihatu Studio
- [x] Installers with update and uninstall support
- [ ] Compatibility testing with a wider range of applications
- [ ] Code-signed installers
- [ ] Linux packages

## Contributing

Bug reports, compatibility reports and pull requests are welcome.

| Topic | Where |
| --- | --- |
| Incorrect transliteration, bugs, ideas | [Open an issue](../../issues/new/choose) |
| Security vulnerabilities | [SECURITY.md](SECURITY.md) |
| Development and pull requests | [CONTRIBUTING.md](CONTRIBUTING.md) |
| Help and questions | [SUPPORT.md](SUPPORT.md) |

This project follows the [Contributor Covenant](CODE_OF_CONDUCT.md).

## Legal

Pihatu is open source software, released under the [MIT licence](LICENSE). It is provided "as is", without warranty. To
the extent permitted by law, the contributors and code owners are not liable for errors or damage caused by the software.
See also the [terms of use](TERMS.md) and the
[privacy policy](PRIVACY.md).

The licences of third-party components, including GPUI (Apache-2.0), are installed with Pihatu as
`THIRD-PARTY-NOTICES.txt`.

## Acknowledgements

- [GPUI](https://gpui.rs) by Zed Industries, the UI framework of Pihatu Studio
- [windows-rs](https://github.com/microsoft/windows-rs) by Microsoft, the Rust bindings for Windows
- [WiX Toolset](https://wixtoolset.org), used to build the installers
- [Newsreader](https://github.com/productiontype/Newsreader) by Production Type, and
  [Abhaya Libre](https://github.com/mooniak/abhaya-libre-font) and [Yaldevi](https://github.com/mooniak/yaldevi-font) by
  Mooniak, the typefaces of the website
- The [m17n project](https://www.nongnu.org/m17n/), whose Singlish input methods informed the key map
- [Marc Durdin](https://marc.durdin.net/2017/07/substituted-layouts-in-text-services-framework/), for documenting
  substitute layouts in the Text Services Framework
